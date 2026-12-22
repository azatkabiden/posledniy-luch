// Брызги: излучение, движение, самозатенение и отрисовка частиц.

struct Particle {        // 64 байта
    packed_float3 pos; float age;
    packed_float3 vel; float life;
    float size, grow;    // радиус (м) и скорость роста
    float mass;          // непрозрачность при рождении
    uint seed;
    float sun, sky;      // сколько солнца и неба доходит сквозь соседние клубы
    float r0;            // радиус при рождении: по нему падает плотность
    uint kind;           // 0 снег, 1 дыхание, 2 снег с дерева
};
struct Emitter {
    float4 a0, b0, a1, b1; // линия канта (хвост, нос) в прошлом и этом кадре; a0.w смещение к хвосту, b0.w разброс точки
    float4 base;           // xyz общая скорость, w случайная добавка
    float4 out;            // xyz наружу (единичный), w скорость выброса
    float4 up;             // xyz нормаль снега, w кольцо (1 = во все стороны)
    float4 angle;          // углы вылета от/до, радиус от/до
    float4 life;           // жизнь от/до, непрозрачность, рост
    uint first, mask, seed, kind;
};
struct FxU {
    float4 hmap;      // начало сетки высот xz, 1/шаг, _
    int4 hsize;       // размер сетки, размер солнечной сетки
    float4 horizon;   // начало xz, 1/шаг, _
    float4 grid_prev; // начало решётки плотности прошлого кадра, шаг
    float4 grid_cur;
    float4 wind;      // сглаженный ветер, w время эффектов
    float4 drift;     // снос падающего снега, w сила снегопада
    float4 drift_prev;// w dt
    float4 ground;    // снос позёмки xyz, w сила
    float4 breath;    // запас
};

constant int3 GRID = int3(64, 20, 64);
inline float rnd(thread uint &s) { s = s * 747796405u + 2891336453u; uint w = ((s >> ((s >> 28u) + 4u)) ^ s) * 277803737u; return float((w >> 22u) ^ w) * 2.3283064e-10; }

// ---- высота снега ----
inline float height_at(constant FxU &u, texture2d<float> h, float2 p, thread float2 &grad) {
    float2 q = (p - u.hmap.xy) * u.hmap.z; float2 fl = floor(q), t = q - fl; int2 i = int2(fl);
    // Тот же кубический B-сплайн, что у физики: иначе крупинки садились бы мимо снега.
    float2 s = 1. - t;
    float2 w[4] = { s * s * s / 6., (3. * t * t * t - 6. * t * t + 4.) / 6., (3. * s * s * s - 6. * s * s + 4.) / 6., t * t * t / 6. };
    float2 d[4] = { -.5 * s * s, 1.5 * t * t - 2. * t, -1.5 * s * s + 2. * s, .5 * t * t };
    float r = 0.; float2 g = 0.; int2 hi = u.hsize.xy - 1;
    for (int b = 0; b < 4; b++) {
        float a = 0., ad = 0.;
        for (int c = 0; c < 4; c++) { float v = h.read(uint2(clamp(i + int2(c - 1, b - 1), int2(0), hi))).r; a += w[c].x * v; ad += d[c].x * v; }
        r += w[b].y * a; g.x += w[b].y * ad; g.y += d[b].y * a;
    }
    grad = g * u.hmap.z; return r;
}
constexpr sampler lin(filter::linear, address::clamp_to_edge);
constexpr sampler rep(filter::linear, mip_filter::linear, address::repeat);
inline float height_fast(constant FxU &u, texture2d<float> h, float2 p) {
    float2 q = (p - u.hmap.xy) * u.hmap.z; float2 fl = floor(q), t = q - fl; int2 i = int2(fl), hi = u.hsize.xy - 1;
    float a = h.read(uint2(clamp(i, int2(0), hi))).r, b = h.read(uint2(clamp(i + int2(1, 0), int2(0), hi))).r;
    float c = h.read(uint2(clamp(i + int2(0, 1), int2(0), hi))).r, d = h.read(uint2(clamp(i + int2(1, 1), int2(0), hi))).r;
    return mix(mix(a, b, t.x), mix(c, d, t.x), t.y);
}
// Видно ли солнце из точки: запечённый горизонт. Чем выше над снегом, тем раньше выходим из тени.
inline float sun_visible(constant Frame &f, constant FxU &u, texture2d<float> hz, float3 p) {
    float2 uv = ((p.xz - u.horizon.xy) * u.horizon.z + .5) / float2(u.hsize.zw);
    float h = hz.sample(lin, uv, level(0)).r;
    return smoothstep(h - .012, h + .012, f.sun_dir.w);
}

// ---- решётка плотности: самозатенение шлейфа ----
inline float grid_read(const device atomic_uint *g, float3 q) {
    int3 i = int3(floor(q)); float3 t = q - float3(i); float r = 0.;
    if (any(i < 0) || any(i >= GRID - 1)) return 0.;
    for (int k = 0; k < 8; k++) { int3 c = int3(k & 1, (k >> 1) & 1, k >> 2); int3 j = i + c; float3 w = mix(1. - t, t, float3(c));
        r += w.x * w.y * w.z * float(atomic_load_explicit(&g[(j.y * GRID.z + j.z) * GRID.x + j.x], memory_order_relaxed)); }
    return r * (1. / 4096.);
}
inline void grid_add(device atomic_uint *g, float3 q, float v) {
    int3 i = int3(floor(q)); float3 t = q - float3(i); if (any(i < 0) || any(i >= GRID - 1)) return;
    for (int k = 0; k < 8; k++) { int3 c = int3(k & 1, (k >> 1) & 1, k >> 2); int3 j = i + c; float3 w = mix(1. - t, t, float3(c)); uint n = uint(v * w.x * w.y * w.z * 4096.);
        if (n) atomic_fetch_add_explicit(&g[(j.y * GRID.z + j.z) * GRID.x + j.x], n, memory_order_relaxed); }
}
inline float2 occlusion(const device atomic_uint *g, float4 org, float3 p, float3 sun, float jit) {
    float3 q = (p - org.xyz) / org.w - .5; float s = 0., k = 0.; float t = .55 + .5 * jit, dt = .75;
    for (int i = 0; i < 6; i++) { s += grid_read(g, q + sun * t) * dt; t += dt; dt *= 1.35; }
    t = .6 + .4 * jit; dt = .9;
    for (int i = 0; i < 3; i++) { k += grid_read(g, q + float3(0, 1, 0) * t) * dt; t += dt; dt *= 1.4; }
    return float2(.62 * exp(-s * 1.0) + .38 * exp(-s * .22), .65 * exp(-k * .8) + .35);
}

// ---- рождение ----
kernel void fx_emit(uint id [[thread_position_in_grid]], uint n [[threads_per_grid]], constant Emitter &e [[buffer(2)]], constant FxU &u [[buffer(3)]],
                    constant Frame &f [[buffer(1)]], device Particle *ps [[buffer(4)]], const device atomic_uint *grid [[buffer(5)]]) {
    uint seq = e.first + id; uint s = hu(seq * 2654435769u + e.seed); rnd(s);
    // Момент рождения внутри кадра: поток не дробится на пачки при любом dt.
    float when = (float(id) + rnd(s)) / float(n); float along = pow(rnd(s), e.a0.w);
    float3 a = mix(e.a0.xyz, e.a1.xyz, when), b = mix(e.b0.xyz, e.b1.xyz, when);
    float3 p = mix(a, b, along);
    // Снег сходит с канта струями, а не ровной завесой.
    float jet = noise2(float2(along * 5. + float(e.seed & 7u) * 9., (u.wind.w - (1. - when) * u.drift_prev.w) * 13.));
    float tk = pow(rnd(s), 1.25), th = mix(e.angle.x, e.angle.y, tk); float sp = e.out.w * (.40 + .45 * rnd(s) + .50 * jet) * (1. - .35 * tk); // круто вверх уходит только медленное
    float3 o = e.out.xyz;
    float3 rv = float3(rnd(s), rnd(s), rnd(s)) * 2. - 1.; rv += float3(rnd(s), rnd(s), rnd(s)) - .5;
    if (e.up.w > .5) { float an = 6.2831853 * (float(id) + rnd(s)) / float(n); float3 t = normalize(cross(e.up.xyz, float3(1, 0, .01))); o = t * cos(an) + cross(e.up.xyz, t) * sin(an); p += o * e.b0.w * (.6 + rnd(s)); }
    else p += rv * e.b0.w * .6;
    float3 v = e.base.xyz + (o * cos(th) + e.up.xyz * sin(th)) * sp + rv * e.base.w;
    float dt = (1. - when) * u.drift_prev.w; float rr = rnd(s);
    Particle q; q.age = dt; q.pos = p + v * dt; q.vel = v; q.size = mix(e.angle.z, e.angle.w, rr * rr); q.r0 = q.size;
    q.life = mix(e.life.x, e.life.y, rnd(s)); q.mass = e.life.z * (.6 + .8 * rnd(s)); q.grow = e.life.w * (.6 + .8 * rnd(s)); q.seed = s; q.kind = e.kind;
    float2 oc = occlusion(grid, u.grid_prev, p, f.sun_dir.xyz, rnd(s)); q.sun = oc.x; q.sky = oc.y;
    ps[seq & e.mask] = q;
}

struct Span { uint first, mask; };

// Свет меняется медленно: каждая частица обновляет его раз в `every` кадров, по очереди.
inline void relight(thread Particle &p, uint id, uint every, float3 x, float dt, constant Frame &f, constant FxU &u, const device atomic_uint *grid) {
    if ((p.seed + uint(f.jitter.z)) % every) return;
    uint s = p.seed + uint(f.jitter.z) * 31u; float2 o = occlusion(grid, u.grid_prev, x, f.sun_dir.xyz, rnd(s));
    float m = 1. - exp(-dt * 13. * float(every)); p.sun = mix(p.sun, o.x, m); p.sky = mix(p.sky, o.y, m);
}

// ---- снежная пыль ----
kernel void fx_dust(uint id [[thread_position_in_grid]], constant Span &r [[buffer(2)]], constant FxU &u [[buffer(3)]], constant Frame &f [[buffer(1)]],
                    device Particle *ps [[buffer(4)]], const device atomic_uint *prev [[buffer(5)]], device atomic_uint *cur [[buffer(6)]],
                    texture2d<float> hm [[texture(0)]], texture3d<float> curl [[texture(1)]]) {
    device Particle &d = ps[(r.first + id) & r.mask]; Particle p = d; if (p.age >= p.life) return;
    float dt = u.drift_prev.w; float3 x = p.pos, v = p.vel; p.age += dt;
    float h = height_fast(u, hm, x.xz); float up = x.y - h;
    float3 c1 = curl.sample(rep, x * .23 + float3(0, u.wind.w * .10, 0)).xyz, c2 = curl.sample(rep, x * .85 + float3(p.seed & 3u) * .25 + u.wind.w * .07).xyz;
    // Завихрения сильны, пока облако несёт энергию выброса, и гаснут вместе с ней.
    float e = exp(-p.age * 1.6); float sp = length(v);
    float3 air = u.wind.xyz * mix(.25, 1., saturate(up * .5)) + (c1 * (.45 + .8 * e) + c2 * (.30 + 1.2 * e)) * (.5 + .09 * min(sp, 8.));
    air.y *= .45; // снег тяжелее дыма: облако стелется, а не всплывает
    float k = p.kind == 2u ? 2.2 : mix(1.5, 4.0, 1. - e); // плотная струя пробивает воздух, редкое облако он останавливает
    v = air + (v - air) * exp(-k * dt);
    v.y -= (p.kind == 1u ? -.10 : .62) * dt * k;
    x += v * dt;
    float lift = h + p.size * .32;
    if (x.y < lift) { x.y += (lift - x.y) * (1. - exp(-10. * dt)); v.y = max(v.y, 0.); }
    p.size += p.grow * dt * (.35 + .75 * exp(-p.age * 2.2) + .05 * sp);
    relight(p, id, 2u, x, dt, f, u, prev);
    p.pos = x; p.vel = v; d = p;
    float t = p.age / p.life; float a = p.mass * min(1., pow(p.r0 / p.size, 1.1)) * (1. - t);
    grid_add(cur, (x - u.grid_cur.xyz) / u.grid_cur.w - .5, a * 3.1 * p.size * p.size / (u.grid_cur.w * u.grid_cur.w));
}

// ---- крупинки ----
kernel void fx_grain(uint id [[thread_position_in_grid]], constant Span &r [[buffer(2)]], constant FxU &u [[buffer(3)]], constant Frame &f [[buffer(1)]],
                     device Particle *ps [[buffer(4)]], const device atomic_uint *prev [[buffer(5)]], texture2d<float> hm [[texture(0)]], texture3d<float> curl [[texture(1)]]) {
    device Particle &d = ps[(r.first + id) & r.mask]; Particle p = d; if (p.age >= p.life) return;
    float dt = u.drift_prev.w; float3 x = p.pos, v = p.vel; p.age += dt;
    if (p.grow >= 0.) { // ещё летит (у осевших grow < 0)
        // Мелочь тормозится воздухом почти как пыль, комочки летят по баллистике.
        float k = mix(3.2, .35, smoothstep(.0012, .009, p.size));
        float3 air = u.wind.xyz * .7 + curl.sample(rep, x * .55 + u.wind.w * .05).xyz * 1.4;
        float ex = exp(-k * dt); v = air + (v - air) * ex; v.y -= 9.81 * (1. - ex) / k;
        x += v * dt;
        float2 g; float hf = height_fast(u, hm, x.xz);
        if (x.y < hf + .25) {
            float h = height_at(u, hm, x.xz, g);
            if (x.y < h) {
                float3 n = normalize(float3(-g.x, 1., -g.y)); float vn = dot(v, n);
                x.y = h + p.size * .4;
                if (vn > -1.6 || p.size < .004) { p.grow = -1.; p.life = min(p.life, p.age + .18 + .5 * p.size / .01); v = 0.; }
                else { float3 vt = v - n * vn; v = vt * .45 - n * vn * .22; }
            }
        }
    }
    relight(p, id, 4u, x, dt, f, u, prev);
    p.pos = x; p.vel = v; d = p;
}

// ---- свет в снежном облаке ----
// Коэффициенты прямого и рассеянного света взяты из референса (снежный шлейф в trace()).
inline float3 cloud_ambient(constant Frame &f) { return f.amb_up.rgb * 1.0 + f.amb_down.rgb * .45 + f.horizon.rgb * .06; }
inline float sun_phase(constant Frame &f, float3 rd) { float s = max(dot(rd, f.sun_dir.xyz), 0.); float s2 = s * s; return .10 + .42 * s2 * s2 * s2; }

struct Out { half4 color [[color(0)]]; half4 motion [[color(1)]]; };
struct Geo { float ld [[color(2)]]; };
inline half2 motion_px(constant Frame &f, float4 cur_nj, float3 prev_p) {
    float4 q = f.prev_view_proj_nj * float4(prev_p, 1); if (q.w < .05) return 0.h;
    float2 a = cur_nj.xy / cur_nj.w, b = q.xy / q.w; return half2(clamp((b - a) * float2(.5, -.5) * f.viewport.xy, -400., 400.));
}
// Насколько частица сместилась относительно бесконечно далёкого фона: там на ней остаётся призрак в истории.
inline float2 ghost_px(constant Frame &f, float3 p, half2 m) {
    float3 far = f.eye.xyz + (p - f.eye.xyz) * 1e4; return float2(m - motion_px(f, f.view_proj_nj * float4(far, 1), far));
}
constant float4 DEAD = float4(0, 0, -1, 0);

struct DustV {
    float4 pos [[position]];
    float2 uv;            // в атласе
    float2 duv;           // в шуме деталей
    float z;              // линейная глубина центра
    float soft;           // 1/м
    half4 amb;            // rgb рассеянный, a непрозрачность
    half3 ambdn;          // снизу
    half3 sun;            // уже с фазой
    half3 wx, wy;         // веса света: (x,y,z) для первой и второй текстур
    half3 haze; half fog;
    half2 motion; half erode;
};
struct DrawU { uint first; int step; uint mask; uint count; };

vertex DustV dust_vs(uint vid [[vertex_id]], constant Frame &f [[buffer(1)]], constant DrawU &r [[buffer(2)]], constant FxU &u [[buffer(3)]],
                     const device Particle *ps [[buffer(4)]], texture2d<float> hz [[texture(0)]]) {
    DustV o = {}; o.pos = DEAD; const device Particle &p = ps[uint(int(r.first) + int(vid >> 2) * r.step) & r.mask];
    if (p.age >= p.life) return o;
    float3 c = p.pos, v = p.vel; float3 e = c - f.eye.xyz; float z = dot(e, f.fwd.xyz); float R = p.size * 1.16;
    if (z < .35) return o;
    float px = R / (z * f.up.w) * f.viewport.y * .5;
    float t = p.age / p.life;
    float a = p.mass * min(1., pow(p.r0 / p.size, 1.1)) * smoothstep(0., .05, p.age) * (1. - t) * (1. - t * t);
    // Вблизи камеры облако гасим: огромные прозрачные квадраты и слепят, и стоят дороже всего.
    a *= smoothstep(.6, 2.4, z) * (1. - smoothstep(130., 330., px)); if (a < .012) return o;
    float dist = length(e); float3 rd = e / dist;
    float3 sx = normalize(cross(rd, f.up.xyz)), sy = cross(sx, rd);
    // Свежая струя вытянута вдоль полёта, потом клуб расплывается и лениво вращается.
    float2 vs = float2(dot(v, sx), dot(v, sy)); float vl = length(vs); float h0 = float(p.seed & 1023u) / 1023.;
    float an = h0 * 6.2831853 + (h0 - .5) * p.age * .9; float2 ax = float2(cos(an), sin(an));
    float str = 1. + min(vl * .10, .9) * exp(-p.age * 2.4);
    float2 q = float2(vid & 1u, (vid >> 1) & 1u) * 2. - 1.; q = q.yx;
    float2 l = ax * q.x + float2(-ax.y, ax.x) * q.y;
    if (vl > .01) { float2 d = vs / vl; l += d * dot(l, d) * (str - 1.); }
    float3 w = c + (sx * l.x + sy * l.y) * R;
    o.pos = f.view_proj * float4(w, 1);
    uint tile = (p.seed >> 10) & 15u; bool flip = (p.seed >> 14) & 1u; float2 tuv = q * .5 + .5; if (flip) tuv.x = 1. - tuv.x; tuv.y = 1. - tuv.y;
    o.uv = (float2(tile & 3u, tile >> 2) + clamp(tuv, .01, .99)) / 4.;
    o.duv = (float2(dot(w, sx), dot(w, sy)) - float2(dot(c, sx), dot(c, sy))) * .75 + float2(h0 * 7.3, h0 * 3.1) + p.age * .05;
    o.z = z; o.soft = 1. / max(p.size * .8, .06);
    o.erode = half(.10 + .55 * t);
    // Направление на солнце в осях спрайта (с учётом поворота и отражения).
    float3 L = f.sun_dir.xyz; float3 ls = float3(dot(L, sx), dot(L, sy), dot(L, -rd));
    float2 lr = float2(dot(ls.xy, ax), dot(ls.xy, float2(-ax.y, ax.x))); if (flip) lr.x = -lr.x;
    // a.rgb = +x, +y, сзади; b.rgb = -x, -y, спереди
    float3 ww = float3(lr, -ls.z); ww *= abs(ww);
    o.wx = half3(max(ww, 0.)); o.wy = half3(max(-ww, 0.));
    float vis = sun_visible(f, u, hz, c);
    o.sun = half3(f.sun_color.rgb * sun_phase(f, rd) * vis * p.sun * 3.5);
    float3 am = cloud_ambient(f) * 1.2, lam = lamps_volume(f, c) * .26;
    o.amb = half4(half3(am * p.sky + lam), half(a)); o.ambdn = half3((f.amb_down.rgb * .9 + am * .25) * p.sky + lam * .8);
    o.fog = half(fog_amount(f, rd, dist)); o.haze = half3(fog_color(f, rd));
    float4 cn = f.view_proj_nj * float4(w, 1); o.motion = motion_px(f, cn, w - v * u.drift_prev.w);
    if (p.kind == 1u) o.soft = 8.;
    return o;
}
fragment Out dust_fs(DustV v [[stage_in]], Geo g, texture2d<half> A [[texture(0)]], texture2d<half> B [[texture(1)]], texture2d<half> N [[texture(2)]]) {
    constexpr sampler sm(filter::linear, mip_filter::linear, address::clamp_to_edge);
    half4 a = A.sample(sm, v.uv); half3 n = N.sample(rep, v.duv).rgb;
    // Эрозия по возрасту: клуб не гаснет ровно, а рвётся на перья и дыры.
    half d = a.a * (.08h + 1.05h * n.g + 1.0h * n.b);
    d = saturate((d - v.erode * .55h) / (1.h - v.erode * .55h));
    half ld = g.ld > 0. ? half(saturate((g.ld - v.z) * v.soft + .15)) : 1.h;
    half al = (1.h - exp(-d * 3.4h * v.amb.a)) * ld * smoothstep(0.h, .06h, a.a);
    if (al < .002h) discard_fragment();
    half3 b = B.sample(sm, v.uv).rgb;
    half sun = dot(a.rgb, v.wx) + dot(b, v.wy);
    half top = a.g, bot = b.g;
    half3 c = v.sun * sun * (.8h + .4h * n.b) + v.amb.rgb * (.35h + .75h * top) + v.ambdn * bot * .35h;
    c = mix(c, v.haze, v.fog);
    Out o; o.color = half4(c * al, al); o.motion = half4(v.motion * al, 0, al); return o;
}

struct GrainV { float4 pos [[position]]; float2 q; half4 c; half asp; };
// Крупинка мельче пикселя для временного апскейла невидима как предмет: на прошлом её месте остался бы призрак.
// Поэтому квадрат тянется до прошлого положения и велит забыть там историю: вектор движения ведёт за экран.
constant half FORGET = 20000.h;
// dir к прошлому положению, half_len половина видимой капсулы, r её радиус, back путь за кадр (всё в пикселях).
inline void capsule(thread GrainV &o, uint vid, float4 cj, float2 dir, float half_len, float r, float back, constant Frame &f) {
    float2 k = float2(vid & 1u, (vid >> 1) & 1u); float w = r + .75; float x = mix(-half_len - .5, max(half_len, min(back, 80.) + r) + .5, k.x), y = mix(-w, w, k.y);
    float2 off = dir * x + float2(-dir.y, dir.x) * y; cj.xy += off * float2(2, -2) * f.viewport.zw * cj.w;
    o.pos = cj; o.q = float2(x, y) / w; o.asp = half((half_len + .5) / w);
}

vertex GrainV grain_vs(uint vid [[vertex_id]], constant Frame &f [[buffer(1)]], constant DrawU &r [[buffer(2)]], constant FxU &u [[buffer(3)]],
                       const device Particle *ps [[buffer(4)]], texture2d<float> hz [[texture(0)]]) {
    GrainV o = {}; o.pos = DEAD; const device Particle &p = ps[(r.first + (vid >> 2)) & r.mask];
    if (p.age >= p.life) return o;
    float3 c = p.pos; float4 cn = f.view_proj_nj * float4(c, 1); if (cn.w < .25) return o;
    float t = p.age / p.life; float s = (p.grow < 0. ? 1. - t : 1.) ;
    float rp = p.size * s / (cn.w * f.up.w) * f.viewport.y * .5;   // радиус в пикселях
    half2 m = motion_px(f, cn, c - float3(p.vel) * u.drift_prev.w);
    // Вытягивание за выдержку 1/250 с, от частоты кадров не зависит.
    float2 st = float2(m) * min(.004 / max(u.drift_prev.w, 1e-4), 1.); float R = max(rp, .62); float sl = length(st); st *= min(1., 5. * R / max(sl, 1e-3)); sl = min(sl, 5. * R);
    float cov = min(rp * rp / (R * R), 1.); float hl = R + sl * .5; cov *= R / hl * .5 + .5 * sqrt(R / hl);
    float a = p.mass * cov * smoothstep(0., .02, p.age) * (p.grow < 0. ? 1. : 1. - smoothstep(.7, 1., t)) * smoothstep(.3, 1.1, cn.w);
    if (a < .01) return o;
    float2 gh = ghost_px(f, c, m); float back = length(gh); capsule(o, vid, f.view_proj * float4(c, 1), back > .01 ? gh / back : float2(1, 0), hl, R, back, f);
    float3 e = c - f.eye.xyz; float dist = length(e); float3 rd = e / dist;
    float vis = sun_visible(f, u, hz, c); uint sd = p.seed;
    // Грани кристаллов: редкая крупинка вспыхивает, поворачиваясь к солнцу.
    float tw = fract(float(sd >> 8) * 1.7e-5 + p.age * (2. + 5. * float(sd & 255u) / 255.)); float gl = pow(1. - abs(tw * 2. - 1.), 14.);
    float ph = sun_phase(f, rd);
    float3 col = f.sun_color.rgb * vis * p.sun * (ph * 1.75 + .02 + gl * .8 * ph) + cloud_ambient(f) * 1.35 * p.sky + lamps_volume(f, c) * (.26 + .5 * gl);
    col = mix(col, fog_color(f, rd), fog_amount(f, rd, dist));
    o.c = half4(half3(col), half(min(a, 1.))); return o;
}
fragment Out grain_fs(GrainV v [[stage_in]]) {
    float2 q = v.q; float k = max(abs(q.x) - (float(v.asp) - 1.), 0.); float r = length(float2(k, q.y));
    half a = v.c.a * half(1. - smoothstep(.45, 1., r));
    Out o; o.color = half4(v.c.rgb * a, a); o.motion = half4(FORGET, FORGET, 0, 1); return o;
}
