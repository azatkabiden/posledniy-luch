// Блум, собственный временной апскейл, финальный кадр.
constant bool ENCODED [[function_constant(0)]]; // кадр пришёл из taa в сжатом виде, а не из MetalFX
inline half3 decode(half3 c) { if (!ENCODED) return c; c *= c; return c / max(1.h - max(c.r, max(c.g, c.b)), .015h); }
kernel void bloom_down(uint2 id [[thread_position_in_grid]], texture2d<half> in [[texture(0)]], texture2d<half, access::write> out [[texture(1)]], constant float4 &k [[buffer(0)]]) {
    // k.x: шаг выборок в пикселях входа, k.y: 1 на первом уровне (ограничить одиночные вспышки).
    float2 px = 1. / float2(in.get_width(), in.get_height()), uv = (float2(id) + .5) / float2(out.get_width(), out.get_height()); half3 c = 0.h; half w = 0.h;
    for (int j = 0; j < 4; j++) { float2 o = float2(j & 1 ? 1. : -1., j & 2 ? 1. : -1.) * k.x; half3 s = in.sample(s_cl0, uv + o * px).rgb; if (k.y > 0.) s = decode(s); half g = k.y > 0. ? 1.h / (1.h + .12h * max(s.r, max(s.g, s.b))) : 1.h; c += s * g; w += g; }
    if (k.y == 0.) { c = c * .5h + in.sample(s_cl0, uv).rgb * 2.h; w = 4.h; }
    out.write(half4(c / w, 1.h), id);
}
kernel void bloom_up(uint2 id [[thread_position_in_grid]], texture2d<half> low [[texture(0)]], texture2d<half> cur [[texture(2)]], texture2d<half, access::write> out [[texture(1)]], constant float4 &k [[buffer(0)]]) {
    float2 px = 1. / float2(low.get_width(), low.get_height()), uv = (float2(id) + .5) / float2(out.get_width(), out.get_height()); half3 c = 0.h;
    for (int j = 0; j < 4; j++) { float2 d = float2(j & 1 ? .5 : -.5, j & 2 ? .5 : -.5) * px * 1.6; c += low.sample(s_cl0, uv + d).rgb * 2.h; }
    c += low.sample(s_cl0, uv + float2(px.x * 1.8, 0)).rgb + low.sample(s_cl0, uv - float2(px.x * 1.8, 0)).rgb + low.sample(s_cl0, uv + float2(0, px.y * 1.8)).rgb + low.sample(s_cl0, uv - float2(0, px.y * 1.8)).rgb;
    out.write(half4(c / 12.h * half(k.y) + cur.sample(s_cl0, uv).rgb * half(k.x), 1.h), id);
}

struct FV { float4 pos [[position]]; };
vertex FV full_vs(uint v [[vertex_id]]) { float2 p = float2((v << 1) & 2, v & 2); return { float4(p * 2. - 1., 0, 1) }; }
struct PostU { float exposure, bloom, vignette, grain; float2 size, uv_scale; float frame, pad0, pad1, pad2; };
fragment float4 final_fs(FV in [[stage_in]], constant PostU &u [[buffer(0)]], texture2d<half> src [[texture(0)]], texture2d<half> bloom [[texture(1)]]) {
    float2 uv = in.pos.xy / u.size; half3 e = src.read(uint2(in.pos.xy)).rgb;
    // Собственный апскейл мягче MetalFX: на ходу историю размывает билинейная выборка. Резкость возвращается здесь, в сжатом цвете, где яркие точки не дают ореолов.
    if (ENCODED) {
        float2 o = 1. / u.size; half3 a = src.sample(s_cl0, uv + float2(o.x, o.y * .5)).rgb, b = src.sample(s_cl0, uv + float2(-o.x * .5, o.y)).rgb, c = src.sample(s_cl0, uv + float2(-o.x, -o.y * .5)).rgb, g = src.sample(s_cl0, uv + float2(o.x * .5, -o.y)).rgb;
        half3 d = e - (a + b + c + g) * .25h, hi = max(max(a, b), max(c, g)), lo = min(min(a, b), min(c, g));
        // Не дальше соседей: по силуэтам иначе бежит светлая кайма.
        e = clamp(e + sign(d) * max(abs(d) - .003h, 0.h) * .9h, min(lo, e) - .004h, max(hi, e) + .004h); e = max(e, 0.h);
    }
    float3 c = float3(decode(e)), b = float3(bloom.sample(s_cl0, uv).rgb);
    c = mix(c, b, u.bloom); float2 q = uv - .5; c *= 1. - dot(q, q) * u.vignette; c = grade(c * u.exposure);
    // Зерно заодно прячет ступени 8-битного вывода.
    float2 px = in.pos.xy + 5.588238 * fmod(u.frame, 61.); float g = fract(52.9829189 * fract(dot(px, float2(.06711056, .00583715)))) - .5 + (hash21(px * 1.) - .5);
    return float4(saturate(c + g * u.grain * .5 + g / 255.), 1);
}

// Собственный временной апскейл. История лежит в RGB10A2 как корень из сжатого цвета: вдвое меньше памяти,
// чем RGBA16F, а ступени незаметны. Соседи берутся крестом, пропущенный угол нужен только для восстановления.
struct TaaU { float2 in_size, out_size, jitter, uv_scale; float reset, pad0, pad1, pad2; };
inline half3 squash(half3 c) { return c / (1.h + max(c.r, max(c.g, c.b))); }
inline half3 ycc(half3 c) { return half3(dot(c, half3(.25h, .5h, .25h)), c.r - c.b, c.g - .5h * (c.r + c.b)); }
inline half3 icc(half3 y) { half t = y.x - .5h * y.z; return half3(t + .5h * y.y, t + y.z, t - .5h * y.y); }
kernel void taa(uint2 id [[thread_position_in_grid]], constant TaaU &u [[buffer(0)]], texture2d<half> cur [[texture(0)]], texture2d<float> mot [[texture(1)]], texture2d<half> hist [[texture(2)]], depth2d<float> dep [[texture(3)]], texture2d<half, access::write> out [[texture(4)]]) {
    float2 uv = (float2(id) + .5) / u.out_size, sp = uv * u.in_size + u.jitter; int2 c = int2(floor(sp)), hi = int2(u.in_size) - 1;
    float2 fr = sp - float2(c) - .5; int2 sg = select(int2(-1), int2(1), fr >= 0.);
    const int2 of[6] = { int2(0), int2(-1, 0), int2(1, 0), int2(0, -1), int2(0, 1), sg };
    half3 m1 = 0.h, m2 = 0.h, acc = 0.h; half w = 0.h, wc = 0.h, wm = 0.h;
    for (int i = 0; i < 6; i++) {
        half3 s = ycc(squash(cur.read(uint2(clamp(c + of[i], int2(0), hi))).rgb)); half2 d = half2(float2(of[i]) - fr); half g = exp(-dot(d, d) * .75h), k = g * g * g; // вес и у границ истории: иначе искра видна крестиком
        acc += s * k; w += k; wc = max(wc, k); m1 += s * g; m2 += s * s * g; wm += g;
    }
    m1 /= wm; half3 sd = sqrt(max(m2 / wm - m1 * m1, 0.h)) * 1.45h; acc /= w;
    // Вектор движения берётся у ближайшего к камере соседа, иначе края райдера двоятся.
    // Две выборки gather накрывают семь соседей из девяти.
    const int2 go[4] = { int2(0, 1), int2(1, 1), int2(1, 0), int2(0, 0) }; float best = -1.; int2 q = c; float2 ds = 1. / float2(dep.get_width(), dep.get_height());
    for (int j = 0; j < 2; j++) { int2 g = j ? -sg : sg; float4 z = dep.gather(s_cl0, (float2(c) + .5 + float2(g) * .5) * ds); for (int i = 0; i < 4; i++) if (z[i] > best) { best = z[i]; q = c + min(g, int2(0)) + go[i]; } }
    q = clamp(q, int2(0), hi); float2 hu_ = uv + mot.read(uint2(q)).rg / u.in_size;
    half3 r = acc;
    if (u.reset < .5 && all(hu_ > 0.) && all(hu_ < 1.)) { half3 h = hist.sample(s_cl0, hu_).rgb; h = ycc(h * h); half3 hc = clamp(h, m1 - sd, m1 + sd);
        // История заметно темнее соседей: отсюда только что ушёл райдер или ствол, копить её незачем.
        // В обратную сторону правило не работает нарочно, иначе искры снега гасли бы через кадр.
        half off = smoothstep(.015h, .09h, hc.x - h.x); r = mix(hc, acc, mix(mix(.03h, .16h, wc), .75h, off)); }
    // Дизер шириной в ступень формата: без него история застревает в округлении.
    out.write(half4(sqrt(max(icc(r), 0.h)) + half(ign(float2(id), float(id.y & 7u) + u.pad0) - .5) / 1023.h, 1.h), id);
}
