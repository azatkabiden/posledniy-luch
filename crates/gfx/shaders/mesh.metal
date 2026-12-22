// Модели: деревья, предметы, райдер, лампочки; импостеры и дальний лес.
constant bool ALPHA [[function_constant(0)]];   // карточки хвои
constant bool DITHER [[function_constant(1)]];  // переход между уровнями
constant bool LAMPS [[function_constant(2)]];
constant bool SUN [[function_constant(3)]];
constant bool SKINNED [[function_constant(4)]];
constant bool NEEDS_DISCARD = ALPHA || DITHER;

// Раскладка = gfx::scatter::GpuInst.
struct Inst {
    packed_float3 pos; float scale;
    float2 rot;            // cos, sin
    float snow; float on_at;
    packed_float3 lamp_dir; float lamp;
};

constant float3 NEEDLE = float3(.034, .054, .036); // = models::tree::NEEDLE

struct MV {
    float4 pos [[position]];
    float3 w;
    half3 n;
    half3 albedo;
    half4 params;          // снег, свечение, ворс, AO
    half4 misc;            // шероховатость, sss, видимость солнца по карте, уровень лампы
    half4 lamp;            // направление и освещённость
    float2 uv;
    float4 cur, prev;
    half fade;
    half load;             // снеговая нагрузка дерева, < 0 у остальных моделей
};

inline float3 vn(VertexIn v) { return float3(char3(v.normal[0], v.normal[1], v.normal[2])) / 127.; }
inline float3 sway(float3 wind, float3 root, float time, float3 wd, float h) {
    // Медленный наклон ствола, быстрое дрожание веток.
    float ph = dot(root.xz, float2(.13, .17)), sp = length(wind) + .15; float3 dir = wind / max(length(wind), 1e-3);
    float gust = .55 + .45 * sin(time * .7 + ph * .6);
    float a = wd.r * wd.r * (.010 * sp * gust + .006 * sin(time * 1.3 + ph)), b = wd.g * .012 * sp * sin(time * 3.1 + wd.b * 6.28 + ph);
    return h * (dir * (a + b * .5) + float3(0, b * .6, 0));
}

vertex MV mesh_vs(uint vid [[vertex_id]], uint iid [[instance_id]], const device VertexIn *vb [[buffer(0)]], constant Frame &f [[buffer(1)]], constant Scene &s [[buffer(2)]],
    const device Inst *insts [[buffer(3)]], const device uint *list [[buffer(4)]], texture2d<float> sun_h [[texture(7)]]) {
    VertexIn v = vb[vid]; uint e = list[iid]; Inst i = insts[e & 0xffffffu];
    float3 l = float3(v.pos), n = vn(v); float c = i.rot.x, sn = i.rot.y;
    float3 r = float3(c * l.x + sn * l.z, l.y, -sn * l.x + c * l.z) * i.scale;
    float3 root = float3(i.pos), w = root + r, pw = w; float3 wd = float3(uchar3(v.wind[0], v.wind[1], v.wind[2])) / 255.;
    if (v.wind[0] + v.wind[1] > 0) { w += sway(f.wind.xyz, root, f.eye.w, wd, i.scale); pw += sway(f.wind.xyz, root, s.extra.x, wd, i.scale); }
    MV o; o.w = w; o.n = half3(c * n.x + sn * n.z, n.y, -sn * n.x + c * n.z);
    float4 al = float4(uchar4(v.albedo)) / 255., pr = float4(uchar4(v.params)) / 255.;
    // Снеговая нагрузка: у голых деревьев снег на вершинах превращается обратно в хвою.
    o.albedo = half3(al.rgb * al.rgb); o.params = half4(pr);
    float on = i.on_at < -.5 ? f.misc.w : lamp_wave(f, i.on_at);
    float vis = 1.;
    if (SUN) { float h = sun_h.sample(s_cl0, grid_uv(s.sunh_grid, s.sunh_size, root.xz), level(0)).r; vis = horizon_vis(f.sun_dir.w + r.y * .0025, h, .02); }
    o.misc = half4(al.a, float(max(int(v.normal[3]), 0)) / 127., vis, on);
    o.lamp = half4(half3(float3(i.lamp_dir)), half(i.lamp * on));
    o.uv = float2(half2(v.uv));
    o.pos = f.view_proj * float4(w, 1); o.cur = f.view_proj_nj * float4(w, 1); o.prev = f.prev_view_proj_nj * float4(pw, 1);
    uint q = e >> 24; float fd = float(q & 127u) / 127.; o.fade = half(q & 128u ? -fd - .001 : fd);
    o.load = v.wind[0] + v.wind[1] > 0 ? half(i.snow) : -1.h;
    return o;
}

struct SkinU { float4x4 cur[36], prev[36]; };
vertex MV rider_vs(uint vid [[vertex_id]], const device VertexIn *vb [[buffer(0)]], constant Frame &f [[buffer(1)]], constant Scene &s [[buffer(2)]],
    constant SkinU &k [[buffer(3)]], const device uchar4 *skin [[buffer(4)]], texture2d<float> sun_h [[texture(7)]]) {
    VertexIn v = vb[vid]; float4 l = float4(float3(v.pos), 1); uchar4 j = skin[vid * 2]; float4 wt = float4(skin[vid * 2 + 1]) / 255.;
    float3 w = 0., pw = 0., n = 0., ln = vn(v);
    for (int a = 0; a < 4; a++) { if (wt[a] == 0.) continue; float4x4 m = k.cur[j[a]]; w += wt[a] * (m * l).xyz; pw += wt[a] * (k.prev[j[a]] * l).xyz; n += wt[a] * (m * float4(ln, 0)).xyz; }
    MV o; o.w = w; o.n = half3(normalize(n)); float4 al = float4(uchar4(v.albedo)) / 255.; o.albedo = half3(al.rgb * al.rgb); o.params = half4(float4(uchar4(v.params)) / 255.);
    float vis = 1.;
    if (SUN) vis = horizon_vis(f.sun_dir.w, sun_h.sample(s_cl0, grid_uv(s.sunh_grid, s.sunh_size, f.rider.xz), level(0)).r, .014);
    o.misc = half4(al.a, float(max(int(v.normal[3]), 0)) / 127., vis, 1.); o.lamp = 0.; o.uv = 0.;
    o.pos = f.view_proj * float4(w, 1); o.cur = f.view_proj_nj * float4(w, 1); o.prev = f.prev_view_proj_nj * float4(pw, 1); o.fade = 1.; o.load = -1.;
    return o;
}

struct Lit { float3 rad; };
inline float3 light_all(constant Frame &f, constant Scene &s, depth2d_array<float> sm, Surf u, float3 p, float3 n, float3 v, float hvis, float4 lamp, float needle, float noise, bool lamps, bool sun, bool dyn) {
    float3 rad = u.albedo * sky_irr(s, n) * u.ao + u.emissive;
    if (sun && hvis > .003) {
        float4 q = cascade_pos(f, s, p, n, noise);
        float vis = hvis * (q.w < 0. ? 1. : shadow_soft(s, sm, q, noise, 4));
        rad += sun_light(f, u, n, v, vis);
        // Просвет хвои и ореол снега против солнца.
        float b = max(dot(-v, f.sun_dir.xyz), 0.); float b2 = b * b; float fr = 1. - abs(dot(n, v));
        rad += f.sun_color.rgb * vis * (u.albedo * needle * (.10 + .55 * b2 * b2) + u.snow * u.albedo * .10 * b2 * b2 * fr);
    }
    if (lamps && lamp.w > .001) rad += lamp_light(u, n, normalize(lamp.xyz + float3(0, 1e-3, 0)), s.lamp_color.rgb * lamp.w) * (.4 + .6 * u.ao);
    // Динамические лампы: фонарик всегда, остальные только для движущихся объектов.
    int cnt = dyn && lamps ? int(f.wind.w) : 1;
    for (int i = 0; i < cnt; i++) {
        float3 d = f.near_lamps[i].pos.xyz - p; float r2 = dot(d, d) + .02; if (r2 > (i == 0 ? 40. : 900.)) continue;
        d *= rsqrt(r2); rad += lamp_light(u, n, d, f.near_lamps[i].color.rgb * (f.near_lamps[i].pos.w / r2));
    }
    return rad;
}

fragment GOut mesh_fs(MV in [[stage_in]], constant Frame &f [[buffer(1)]], constant Scene &s [[buffer(2)]], depth2d_array<float> sm [[texture(2)]], texture2d<float> noise_t [[texture(4)]], texture2d<float> atlas [[texture(16)]], texture2d<float> bn [[texture(20)]], bool front [[front_facing]]) {
    if (DITHER) { float nz = blue(bn, in.pos.xy, f.jitter.z), fd = float(in.fade); if (fd < 0. ? nz < -fd : nz >= fd) discard_fragment(); }
    float3 alb = float3(in.albedo); float needle = 0.;
    if (ALPHA) {
        float4 a = atlas.sample(s_cl, in.uv, bias(s.lod.z)); float2 sz = float2(atlas.get_width(), atlas.get_height());
        // Мипы размывают покрытие: порог подтягивается к полупикселю, чтобы хвоя вдали не редела.
        float2 dx = dfdx(in.uv * sz), dy = dfdy(in.uv * sz); float lodv = max(0., .5 * log2(max(dot(dx, dx), dot(dy, dy))));
        if (a.a * (1. + lodv * .22) < .42) discard_fragment();
        alb *= a.rgb; needle = 1.;
    }
    float3 n = normalize(float3(in.n)), ev = f.eye.xyz - in.w; float t = length(ev); float3 v = ev / t;
    if (!ALPHA && !front) n = -n;
    // Граница снега на лапе рваная: шум сдвигает порог, а бедная снегом ель обнажает хвою.
    if (in.load >= 0.h && in.params.r > .02h) {
        float nz = noise_t.sample(s_rep, float2(in.w.x + in.w.z, in.w.y * 1.3 + in.w.x * .4) * .55).r;
        float k = smoothstep(-.06, .10, float(in.params.r) - .62 + (nz - .5) * .9 - (1. - float(in.load)) * .55);
        alb = mix(NEEDLE, float3(.88, .91, .95), k); in.params.r = half(k); in.params.b = half(.15 * (1. - k)); in.misc.y = half(.3 * k); needle = 1.;
    }
    Surf u; u.albedo = alb; u.rough = max(float(in.misc.x), .08); u.snow = in.params.r; u.sheen = in.params.b; u.sss = max(float(in.misc.y), .3 * u.snow); u.ao = in.params.a;
    needle *= 1. - u.snow;
    u.emissive = alb * float(in.params.g) * 16. * (SKINNED ? 1. : float(in.misc.w));
    float3 rad = light_all(f, s, sm, u, in.w, n, v, in.misc.z, float4(in.lamp), needle, blue(bn, in.pos.xy, f.jitter.z), LAMPS, SUN, SKINNED);
    // Гладкое стекло и лак отражают небо.
    if (u.rough < .3) { float3 r = reflect(-v, n); r.y = abs(r.y); float fr = .04 + .96 * pow5(1. - max(dot(n, v), 0.)); rad += sky_base(f, r) * (SKINNED && u.rough < .16 ? float3(1., .62, .36) * .55 : float3(fr) * .8) * (1. - u.rough * 2.); }
    GOut o; o.color = float4(rad, 1); o.motion = motion_px(f, in.cur, in.prev); o.depth = 1. / in.pos.w; return o;
}

// ---- тени солнца ----
struct SV { float4 pos [[position]]; float2 uv; };
inline float4 shadow_clip(float4x4 m, float3 p) { float4 q = m * float4(p, 1); return float4(q.xy * float2(2, -2) + float2(-1, 1), q.z, 1); }
vertex SV mesh_shadow_vs(uint vid [[vertex_id]], uint iid [[instance_id]], const device VertexIn *vb [[buffer(0)]], constant Frame &f [[buffer(1)]],
    const device Inst *insts [[buffer(3)]], const device uint *list [[buffer(4)]], constant uint &cas [[buffer(5)]]) {
    VertexIn v = vb[vid]; Inst i = insts[list[iid] & 0xffffffu]; float3 l = float3(v.pos); float c = i.rot.x, sn = i.rot.y;
    float3 w = float3(i.pos) + float3(c * l.x + sn * l.z, l.y, -sn * l.x + c * l.z) * i.scale;
    if (cas == 0 && v.wind[0] + v.wind[1] > 0) w += sway(f.wind.xyz, float3(i.pos), f.eye.w, float3(uchar3(v.wind[0], v.wind[1], v.wind[2])) / 255., i.scale);
    SV o; o.pos = shadow_clip(f.shadow[cas], w); o.uv = float2(half2(v.uv)); return o;
}
vertex SV rider_shadow_vs(uint vid [[vertex_id]], const device VertexIn *vb [[buffer(0)]], constant Frame &f [[buffer(1)]], constant SkinU &k [[buffer(3)]], const device uchar4 *skin [[buffer(4)]], constant uint &cas [[buffer(5)]]) {
    float4 l = float4(float3(vb[vid].pos), 1); uchar4 j = skin[vid * 2]; float4 wt = float4(skin[vid * 2 + 1]) / 255.; float3 w = 0.;
    for (int a = 0; a < 4; a++) w += wt[a] * (k.cur[j[a]] * l).xyz;
    SV o; o.pos = shadow_clip(f.shadow[cas], w); o.uv = 0.; return o;
}
fragment void shadow_alpha_fs(SV in [[stage_in]], texture2d<float> atlas [[texture(16)]]) { if (atlas.sample(s_cl0, in.uv).a < .35) discard_fragment(); }

// ---- запекание импостеров ----
struct BakeU { float4 view; float4 box; }; // cos sin поворота; половина ширины, низ, верх, -
struct BV { float4 pos [[position]]; float3 l; float3 n; float3 a; float4 p; float2 uv; };
vertex BV bake_vs(uint vid [[vertex_id]], const device VertexIn *vb [[buffer(0)]], constant BakeU &b [[buffer(2)]]) {
    VertexIn v = vb[vid]; float3 l = float3(v.pos); float c = b.view.x, sn = b.view.y; BV o;
    // Ось взгляда лежит в горизонтальной плоскости дерева под углом поворота.
    float3 right = float3(c, 0, -sn), back = float3(sn, 0, c);
    o.pos = float4(dot(l, right) / b.box.x, (l.y - b.box.y) / (b.box.z - b.box.y) * 2. - 1., .5 + .4 * dot(l, back) / b.box.x, 1);
    o.l = l; o.n = vn(v); float4 al = float4(uchar4(v.albedo)) / 255.; o.a = al.rgb * al.rgb; o.p = float4(uchar4(v.params)) / 255.; o.uv = float2(half2(v.uv)); return o;
}
struct BO { float4 a [[color(0)]]; float4 n [[color(1)]]; };
fragment BO bake_fs(BV in [[stage_in]], texture2d<float> noise_t [[texture(4)]], texture2d<float> atlas [[texture(16)]], bool front [[front_facing]]) {
    float3 a = in.a; if (ALPHA) { float4 t = atlas.sample(s_cl, in.uv); if (t.a < .4) discard_fragment(); a *= t.rgb; }
    float3 n = normalize(in.n); if (!ALPHA && !front) n = -n;
    // Тот же рваный край снега, что в mesh_fs, для ели средней высоты и средней нагрузки.
    if (in.p.r > .02) { float3 w = in.l * 11.; float nz = noise_t.sample(s_rep, float2(w.x + w.z, w.y * 1.3 + w.x * .4) * .55, level(0)).r; in.p.r = smoothstep(-.06, .10, in.p.r - .62 + (nz - .5) * .9 - .14); a = mix(NEEDLE, float3(.88, .91, .95), in.p.r); }
    BO o; o.a = float4(sqrt(saturate(a)), 1); o.n = float4(n * .5 + .5, in.p.a * .5 + .5 * step(.5, in.p.r)); return o;
}

// ---- импостеры ----
struct IV {
    float4 pos [[position]]; float3 w; float2 uv; float4 cur, prev; float yaw [[flat]]; // ракурс в долях снимка
    half4 rot; half4 lamp; half vis; half fade; ushort slice [[flat]]; ushort kind [[flat]]; half tint; half3 q; // место в кроне: поперёк, радиус на этой высоте, толщина в метрах
};
constant float VIEWS = 16.;

vertex IV impostor_vs(uint vid [[vertex_id]], uint iid [[instance_id]], constant Frame &f [[buffer(1)]], constant Scene &s [[buffer(2)]],
    const device Inst *insts [[buffer(3)]], const device uint *list [[buffer(4)]], constant float4 *box [[buffer(5)]], constant uint &variant [[buffer(6)]],
    texture2d<float> sun_h [[texture(7)]], texture2d<float> tree_h [[texture(8)]]) {
    uint e = list[iid]; Inst i = insts[e & 0xffffffu]; float4 b = box[variant]; float2 q = float2(vid & 1, vid >> 1);
    float3 root = float3(i.pos), d = f.eye.xyz - root; float2 dh = normalize(d.xz); float3 right = float3(dh.y, 0, -dh.x);
    float3 w = root + (right * ((q.x * 2. - 1.) * b.x) + float3(0, mix(b.y, b.z, q.y), 0)) * i.scale;
    IV o; o.w = w; float hash = fract(root.x * .371 + root.z * .713);
    float yaw = atan2(dh.x, dh.y) - atan2(i.rot.y, i.rot.x) + 6.2831853;
    o.uv = float2(q.x, 1. - q.y); o.yaw = yaw / 6.2831853 * VIEWS; o.slice = variant; o.kind = 0; o.tint = half(.85 + .3 * hash);
    o.rot = half4(i.rot.x, i.rot.y, half(i.snow), 1); // w: тень соседей для мест вне каскадов
    float on = lamp_wave(f, i.on_at); o.lamp = half4(half3(float3(i.lamp_dir)), half(i.lamp * on));
    float vis = 1.; if (SUN) {
        float h = sun_h.sample(s_cl0, grid_uv(s.sunh_grid, s.sunh_size, root.xz), level(0)).r; float up = q.y * i.scale;
        vis = horizon_vis(f.sun_dir.w + up * .0025, h, .02);
        // Лес затеняет низ кроны: горизонт соседей снижается с высотой точки.
        float2 az = normalize(f.sun_dir.xz); float th = tree_h.sample(s_cl0, grid_uv(s.tree_grid, s.tree_size, root.xz + az * b.x * i.scale * 1.2), level(0)).r;
        o.rot.w = half(mix(.25, 1., horizon_vis(f.sun_dir.w + up * .035, th, .10)));
    }
    o.vis = half(vis); o.q = half3(q.x * 2. - 1., 1.08 - q.y, b.x * i.scale);
    o.pos = f.view_proj * float4(w, 1); o.cur = f.view_proj_nj * float4(w, 1); o.prev = f.prev_view_proj_nj * float4(w, 1);
    uint fq = e >> 24; float fd = float(fq & 127u) / 127.; o.fade = half(fq & 128u ? -fd - .001 : fd);
    return o;
}

// Дальний лес: 16 байт на дерево, позиции запечены при старте.
struct FarTree { packed_float3 pos; uint pack; }; // высота/64 м 8 бит, вариант 8, тон 8, порог 8
vertex IV fartree_vs(uint vid [[vertex_id]], uint iid [[instance_id]], constant Frame &f [[buffer(1)]], constant Scene &s [[buffer(2)]], const device FarTree *trees [[buffer(3)]], constant float4 *box [[buffer(5)]], texture2d<float> far_sun [[texture(14)]]) {
    FarTree i = trees[iid]; uint variant = (i.pack >> 8) & 255u; float hgt = float(i.pack & 255u) * .0980392; float4 b = box[variant]; float2 q = float2(vid & 1, vid >> 1);
    float3 root = float3(i.pos), d = f.eye.xyz - root; float dist = length(d); float2 dh = normalize(d.xz); float3 right = float3(dh.y, 0, -dh.x);
    // За границей леса карточки схлопываются по одной, склон уже окрашен узором.
    float thr = float(i.pack >> 24) / 255.; float keep = 1. - smoothstep(0., .12, dist / s.valley.w - .82 + .30 * thr - .15);
    hgt *= keep; float wpx = max(1., dist * f.right.w * 2. * f.viewport.z * 1.2 / max(b.x * hgt * 2., 1e-3));
    float3 w = root + (right * ((q.x * 2. - 1.) * b.x * wpx) + float3(0, mix(b.y, b.z, q.y), 0)) * hgt;
    IV o; o.w = w; o.uv = float2(q.x, 1. - q.y); o.yaw = floor(thr * 15.9); o.slice = variant; o.kind = 1; o.tint = half(.7 + .5 * float((i.pack >> 16) & 255u) / 255.);
    o.rot = half4(1, 0, .55, 1); o.lamp = 0.; o.fade = 1.; float vis = 1.;
    if (SUN) vis = horizon_vis(f.sun_dir.w + q.y * hgt * .002, far_sun.sample(s_cl0, grid_uv(s.fsun_grid, s.fsun_size, root.xz), level(0)).r, .02) * (.55 + .45 * q.y);
    o.vis = half(vis); o.q = half3(q.x * 2. - 1., 1.08 - q.y, b.x * hgt); o.pos = f.view_proj * float4(w, 1); o.cur = f.view_proj_nj * float4(w, 1); o.prev = f.prev_view_proj_nj * float4(w, 1); return o;
}

fragment GOut impostor_fs(IV in [[stage_in]], constant Frame &f [[buffer(1)]], constant Scene &s [[buffer(2)]], depth2d_array<float> sm [[texture(2)]], texture2d_array<float> ia [[texture(17)]], texture2d_array<float> in_ [[texture(18)]], texture2d<float> bn [[texture(20)]]) {
    constexpr sampler si(filter::linear, mip_filter::linear, address::clamp_to_edge, lod_clamp(0., 4.));
    if (DITHER) { float nz = blue(bn, in.pos.xy, f.jitter.z), fd = float(in.fade); if (fd < 0. ? nz < -fd : nz >= fd) discard_fragment(); }
    // Соседние ракурсы сменяются растворением, иначе ёлки вздрагивают, когда едешь мимо.
    float k = fmod(floor(in.yaw + .5 + (blue(bn, in.pos.xy + 23., f.jitter.z) - .5) * .5), VIEWS); float2 sx = float2(1. / VIEWS, 1.), uv = float2(k + clamp(in.uv.x, .01, .99), in.uv.y) * sx; float ms = exp2(s.lod.z); gradient2d gr(dfdx(in.uv) * sx * ms, dfdy(in.uv) * sx * ms);
    float4 a = ia.sample(si, uv, in.slice, gr); if (a.a < .45) discard_fragment();
    float4 g = in_.sample(si, uv, in.slice, gr) / a.a; float3 al = a.rgb / a.a; al *= al;
    float3 nl = normalize(g.xyz * 2. - 1.); float c = in.rot.x, sn = in.rot.y; float3 n = float3(c * nl.x + sn * nl.z, nl.y, -sn * nl.x + c * nl.z);
    float snow = smoothstep(.30, .60, dot(al, float3(.33)));
    Surf u; u.albedo = al * mix(1., float(in.tint), 1. - snow); u.snow = snow; u.rough = .85; u.sheen = .15 * (1. - snow); u.sss = .3 * snow; u.ao = saturate((g.w - .5 * step(.75, g.w)) * 2. * .5 + .45); u.emissive = 0.;
    float3 ev = f.eye.xyz - in.w; float3 v = normalize(ev);
    float3 rad = u.albedo * sky_irr(s, n) * u.ao;
    if (SUN) {
        float vis = in.vis;
        // Крона затеняет сама себя: путь света через конус от видимой стороны до солнца.
        float2 sh = normalize(f.sun_dir.xz), vh = normalize(v.xz); float qx = float(in.q.x), rr = max(float(in.q.y), abs(qx) + .02), qz = sqrt(max(rr * rr - qx * qx, 0.));
        // Карточка проходит через ствол, поэтому тень соседей ищется перед кроной, а не в ней самой.
        if (in.kind == 0) { float4 q = cascade_pos(f, s, in.w + float3(sh.x, 0, sh.y) * float(in.q.z) * (rr + .25), n, .5); vis *= q.w < 0. ? float(in.rot.w) : shadow_hard(sm, q); }
        float path = max(0., -2. * (qx * dot(sh, float2(vh.y, -vh.x)) + qz * dot(sh, vh))); vis *= exp(-path * float(in.q.z) * 1.1);
        rad += sun_light(f, u, n, v, vis);
        float b = max(dot(-v, f.sun_dir.xyz), 0.); b *= b; rad += f.sun_color.rgb * vis * u.albedo * (1. - snow) * (.06 + .35 * b * b);
    }
    if (LAMPS && in.lamp.w > .001h) rad += lamp_light(u, n, normalize(float3(in.lamp.xyz) + float3(0, 1e-3, 0)), s.lamp_color.rgb * float(in.lamp.w));
    GOut o; o.color = float4(rad, 1); o.motion = motion_px(f, in.cur, in.prev); o.depth = 1. / in.pos.w; return o;
}

// ---- лампочки гирлянд ----
struct Bulb { packed_float3 pos; float on_at; packed_float3 color; float phase; };
struct LV { float4 pos [[position]]; float3 c; float4 cur, prev; };
vertex LV bulb_vs(uint vid [[vertex_id]], uint iid [[instance_id]], const device VertexIn *vb [[buffer(0)]], constant Frame &f [[buffer(1)]], const device Bulb *bulbs [[buffer(3)]], const device uint *list [[buffer(4)]]) {
    Bulb b = bulbs[list[iid]]; float3 c = float3(b.pos); float3 l = float3(vb[vid].pos); float dist = distance(c, f.eye.xyz);
    // Лампочка не бывает меньше полутора пикселей: вместо мерцания она тускнеет.
    float px = dist * 2. * f.up.w * f.viewport.w, k = max(1., .85 * px / .040);
    float3 w = c + l * k; LV o; float on = lamp_wave(f, b.on_at); VertexIn v = vb[vid]; float em = float(v.params[1]) / 255.;
    float3 al = float3(uchar3(v.albedo[0], v.albedo[1], v.albedo[2])) / 255.; al *= al;
    float tw = 1. + .05 * sin(f.eye.w * 2.3 + b.phase * 40.);
    o.c = em > .01 ? mix(float3(.05, .035, .025), float3(b.color) * 9. * tw / min(k * k, 9.), on) : al * .2;
    o.pos = f.view_proj * float4(w, 1); o.cur = f.view_proj_nj * float4(w, 1); o.prev = f.prev_view_proj_nj * float4(w, 1); return o;
}
fragment GOut bulb_fs(LV in [[stage_in]], constant Frame &f [[buffer(1)]]) { GOut o; o.color = float4(in.c, 1); o.motion = motion_px(f, in.cur, in.prev); o.depth = 1. / in.pos.w; return o; }
