// Общая часть шейдеров сцены: данные рендера, тени, свет, выборки рельефа.
// Раскладка = gfx::uniforms::Scene.
struct Scene {
    float4 sh[9];       // свет неба и отскок, уже свёрнутые с косинусом и делённые на pi (умножать на альбедо)
    float4 near_grid;   // начало xz, 1/шаг, шаг
    float4 near_size;   // w h 1/w 1/h (узлы)
    float4 far_grid;
    float4 far_size;
    float4 sunh_grid;   // запечённая видимость солнца на near
    float4 sunh_size;
    float4 tree_grid;   // тени отдельных деревьев (gfx, шаг ~1 м)
    float4 tree_size;
    float4 lamp_grid;
    float4 lamp_size;
    float4 fsun_grid;   // видимость солнца на far
    float4 fsun_size;
    float4 lamp_color;  // средний цвет ламп, w = 1 если карта есть
    float4 alpen;       // альпенглоу: rgb свет на вершинах, w добавка к tan солнца на 1 м^0.5 высоты
    float4 valley;      // x дно долины, y толщина дымки, z сила, w граница леса
    float4 focus;       // xyz центр плотной сетки, w высота глаза над снегом
    float4 lod;         // x радиус уровня 0 (near), y то же для far, z сдвиг мипа, w 1 если след есть
    float4 shadow_p[3]; // x сдвиг по нормали м, y размер каскада м, z глубина каскада м, w мин. размытие м
    float4 volume;      // x ближняя, y дальняя, z ln(far/near), w сила лучей (0 = объёма нет)
    float4 groom;       // x начало z, y 1/шаг, z число точек, w -
    float4 vol_size;    // размер объёма
    float4 extra;       // x время прошлого кадра, y ln-масштаб искр, z сила низинного тумана, w сколько последних ближних ламп подвижны
    float4 near_half;   // размеры карт, где взят каждый второй узел: уклон и поверхность near
    float4 far_half;    // лес far
    float4 far_range;   // x низ, y размах высот в far_h (16 бит)
    float4 clouds;      // море облаков: x верх, y сила, z размах волн, w толщина края
    float4 bear;        // xyz место на снегу, w есть ли
    float4 slide[3];    // лавина: фронт и полуширина; направление и высота; сила
    float4 rails[6];    // перила: концы в плане; прогиб дуги, полуширина, сила
};

constexpr sampler s_rep(filter::linear, mip_filter::linear, address::repeat, max_anisotropy(4));
constexpr sampler s_two(filter::linear, mip_filter::linear, address::repeat, max_anisotropy(2)); // для пятен и крупного рельефа
constexpr sampler s_rep0(filter::linear, address::repeat);
constexpr sampler s_cl(filter::linear, mip_filter::linear, address::clamp_to_edge, max_anisotropy(4));
constexpr sampler s_cl0(filter::linear, address::clamp_to_edge);
constexpr sampler s_cmp(compare_func::less_equal, filter::linear, address::clamp_to_edge);

// Выход основного прохода (gpu::targets).
struct GOut { float4 color [[color(0)]]; float2 motion [[color(1)]]; float depth [[color(2)]]; };

inline float2 motion_px(constant Frame &f, float4 cur, float4 prev) {
    float2 a = cur.xy / cur.w, b = prev.xy / prev.w;
    return (b - a) * float2(.5, -.5) * f.viewport.xy;
}
inline float2 grid_uv(float4 g, float4 s, float2 p) { return ((p - g.xy) * g.z + .5) * s.zw; }

inline float2 half_uv(float4 g, float4 s, float2 p) { return ((p - g.xy) * g.z * .5 + .5) * s.zw; }

// ---- рельеф: тот же кубический B-сплайн, что core3d::Grid::bspline ----
inline float bs_at(texture2d<float> t, int2 q, int2 hi) { return t.read(uint2(clamp(q, int2(0), hi))).r; }
inline float3 bspline(texture2d<float> t, float4 g, float2 p) {
    float2 q = (p - g.xy) * g.z, fl = floor(q), u = q - fl; int2 b = int2(fl) - 1, hi = int2(t.get_width(), t.get_height()) - 1;
    float2 s = 1. - u, u2 = u * u, s2 = s * s;
    float2 w0 = s2 * s / 6., w1 = (3. * u2 * u - 6. * u2 + 4.) / 6., w2 = (3. * s2 * s - 6. * s2 + 4.) / 6., w3 = u2 * u / 6.;
    float2 d0 = -.5 * s2, d1 = 1.5 * u2 - 2. * u, d2 = -1.5 * s2 + 2. * s, d3 = .5 * u2;
    float4 wx = float4(w0.x, w1.x, w2.x, w3.x), wy = float4(w0.y, w1.y, w2.y, w3.y), dx = float4(d0.x, d1.x, d2.x, d3.x), dy = float4(d0.y, d1.y, d2.y, d3.y);
    float3 r = 0.;
    for (int j = 0; j < 4; j++) {
        float4 v = float4(bs_at(t, b + int2(0, j), hi), bs_at(t, b + int2(1, j), hi), bs_at(t, b + int2(2, j), hi), bs_at(t, b + int2(3, j), hi));
        float a = dot(wx, v);
        r += float3(wy[j] * a, wy[j] * dot(dx, v), dy[j] * a);
    }
    return float3(r.x, r.yz * g.z);
}

// ---- свет неба ----
inline float3 sky_irr(constant Scene &s, float3 n) {
    float3 c = s.sh[0].rgb + s.sh[1].rgb * n.y + s.sh[2].rgb * n.z + s.sh[3].rgb * n.x
        + s.sh[4].rgb * (n.x * n.y) + s.sh[5].rgb * (n.y * n.z) + s.sh[6].rgb * (3. * n.z * n.z - 1.) + s.sh[7].rgb * (n.x * n.z) + s.sh[8].rgb * (n.x * n.x - n.y * n.y);
    return max(c, 0.);
}

// ---- тени солнца ----
// Каскад выбирается по попаданию в его квадрат, а не по расстоянию: каскады 1-2 кешируются и отстают от камеры.
inline float4 cascade_pos(constant Frame &f, constant Scene &s, float3 p, float3 n, float dither) {
    for (int c = 0; c < 3; c++) {
        float3 q = (f.shadow[c] * float4(p + n * s.shadow_p[c].x, 1)).xyz;
        float2 e = abs(q.xy - .5); float m = max(e.x, e.y);
        if (m < .495 - .05 * dither) return float4(q, c);
    }
    return float4(0, 0, 0, -1);
}
constant float2 DISC[8] = { float2(.0, .354), float2(-.451, -.413), float2(.044, .559)*1.05, float2(.541, -.705)*.8, float2(-.86, .27)*.9, float2(.88, .30)*.92, float2(-.20, -.93), float2(.33, .92) };
// Мягкая тень: сначала средняя глубина заслонов, затем PCF с шириной полутени по расстоянию до них.
inline float shadow_soft(constant Scene &s, depth2d_array<float> sm, float4 q, float noise, int taps) {
    if (q.w < 0.) return 1.;
    uint c = uint(q.w); float4 sp = s.shadow_p[c]; float z = q.z;
    if (z >= 1.) return 1.;
    float a = noise * 6.2831853, sa = sin(a), ca = cos(a); float2x2 r = float2x2(float2(ca, sa), float2(-sa, ca));
    float2 sr = r * float2(max(sp.w * 2., .35) / sp.y, 0.);
    float4 zb = float4(sm.sample(s_cl0, q.xy + sr, c), sm.sample(s_cl0, q.xy - sr, c), sm.sample(s_cl0, q.xy + sr.yx * float2(-.5, .5), c), sm.sample(s_cl0, q.xy - sr.yx * float2(-.5, .5), c));
    float4 bl = step(zb, float4(z)); float nb = dot(bl, 1.);
    float gap = nb > 0. ? (z - dot(zb, bl) / nb) * sp.z : 0.;
    float rad = clamp(gap * .016, sp.w, .9) / sp.y;
    float v = 0.;
    for (int i = 0; i < taps; i++) v += sm.sample_compare(s_cmp, q.xy + r * DISC[i] * rad, c, z);
    return v / float(taps);
}
inline float shadow_hard(depth2d_array<float> sm, float4 q) { return q.w < 0. ? 1. : sm.sample_compare(s_cmp, q.xy, uint(q.w), q.z); }

// Запечённая видимость солнца: tan угла места горизонта против tan солнца.
inline float horizon_vis(float sun_tan, float h, float w) { return smoothstep(-w, w, sun_tan - h); }

// ---- материал и свет ----
struct Surf { float3 albedo; float rough; float snow; float sheen; float sss; float ao; float3 emissive; };

inline float ggx(float nh, float r) { float a = r * r, a2 = a * a, d = nh * nh * (a2 - 1.) + 1.; return a2 / (3.14159265 * d * d); }
inline float pow5(float x) { float a = x * x; return a * a * x; }

// Солнце по формулам референса: смягчённый терминатор + широкий блик + контровой ворс.
inline float3 sun_light(constant Frame &f, Surf m, float3 n, float3 v, float vis) {
    float3 l = f.sun_dir.xyz; float nl = dot(n, l), w = mix(max(nl, 0.), max((nl + .28) / 1.28, 0.), m.sss);
    float3 h = normalize(v + l); float nh = max(dot(n, h), 0.);
    float F = .03 + .97 * pow5(1. - max(dot(v, h), 0.));
    float fr = 1. - max(dot(n, v), 0.); fr = fr * fr * fr;
    return f.sun_color.rgb * vis * (m.albedo * (w / 3.14159265) + ggx(nh, m.rough) * F * .25 * max(nl, 0.) + m.sheen * fr * .35 * sqrt(m.albedo));
}
// Лампа с известным направлением и освещённостью.
inline float3 lamp_light(Surf m, float3 n, float3 dir, float3 e) {
    float nl = dot(n, dir); nl = mix(max(nl, 0.), max((nl + .35) / 1.35, 0.), m.sss);
    return m.albedo * e * (nl / 3.14159265) + m.sheen * e * nl * .05;
}
// Луч скользит по снегу почти вдоль: смягчённый косинус оставляет дорогу видной, а бугры рельефными.
inline float beam_nl(float3 n, float3 d) { return max((dot(n, d) + .34) / 1.34, 0.); }
// Волна включения: лампы загораются по очереди.
inline float lamp_wave(constant Frame &f, float on_at) { return smoothstep(0., .02, f.misc.x - on_at); }

// Огни, которые зажигает сияние: on_at меньше -9 это расстояние, с которого они просыпаются, со знаком минус.
inline float aurora_wave(constant Frame &f, float on_at, float dist) { return smoothstep(-on_at, -on_at - 14., dist) * smoothstep(.05, .30, f.air.w); }

// Синий шум со сдвигом на золотое сечение каждый кадр: остаток после временного сглаживания не складывается в узор.
inline float blue(texture2d<float> bn, float2 px, float frame) { return fract(bn.read(uint2(px) & 63u).r + fmod(frame, 128.) * .61803399); }

// ---- след доски ----
inline float2 trail_w(constant Frame &f, float2 p) {
    float2 d = abs(p - f.rider.xz); float m = max(d.x, d.y);
    return float2(1. - smoothstep(16., 19.5, m), 1. - smoothstep(135., 158., m));
}
inline float trail_h(float4 t) { return -.35 * t.r + .20 * t.g; }
inline float4 trail_at(texture2d<float> t0, texture2d<float> t1, float2 w, float2 p) {
    if (w.x >= 1.) return t0.sample(s_rep0, p / 40.96, level(0));
    float4 c = w.y > 0. ? t1.sample(s_rep0, p / 327.68, level(0)) * w.y : float4(0.);
    if (w.x > 0.) c = mix(c, t0.sample(s_rep0, p / 40.96, level(0)), w.x);
    return c;
}
