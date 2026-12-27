// Bloom, our own temporal upscaler, the final frame.
constant bool ENCODED [[function_constant(0)]]; // the frame came from taa in compressed form, not from MetalFX
inline half3 decode(half3 c) { if (!ENCODED) return c; c *= c; return c / max(1.h - max(c.r, max(c.g, c.b)), .015h); }
kernel void bloom_down(uint2 id [[thread_position_in_grid]], texture2d<half> in [[texture(0)]], texture2d<half, access::write> out [[texture(1)]], constant float4 &k [[buffer(0)]]) {
    // k.x: sample step in input pixels, k.y: 1 at the first level (limit lone flashes).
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

// Rays through the crowns: gaps of sky are smeared across the screen away from the sun. The volume grid
// cannot resolve such thin streaks: at the distance of the spruces its cell is several metres. Two passes of
// 8 samples equal one of 64.
struct RayU { float2 sun, uv_scale; float aspect, reach, pad0, pad1; };
kernel void rays_near(uint2 id [[thread_position_in_grid]], constant RayU &u [[buffer(0)]], depth2d<float> dep [[texture(0)]], texture2d<half, access::write> out [[texture(1)]]) {
    float2 uv = (float2(id) + .5) / float2(out.get_width(), out.get_height()), d = (u.sun - uv) * (u.reach / 64.); float s = 0.;
    for (int i = 0; i < 8; i++) {
        float2 q = uv + d * float(i); if (any(q < 0.) || any(q > 1.)) break;
        float2 e = (q - u.sun) * float2(u.aspect, 1.); s += dot(step(dep.gather(s_cl0, q * u.uv_scale), float4(1e-7)), .25) * exp(-dot(e, e) * 3.);
    }
    out.write(half4(half(s / 8.)), id);
}
kernel void rays_far(uint2 id [[thread_position_in_grid]], constant RayU &u [[buffer(0)]], texture2d<half> in [[texture(0)]], texture2d<half, access::write> out [[texture(1)]]) {
    float2 uv = (float2(id) + .5) / float2(out.get_width(), out.get_height()), d = (u.sun - uv) * (u.reach / 8.); half s = 0.h;
    for (int i = 0; i < 8; i++) { float2 q = uv + d * float(i); if (any(q < 0.) || any(q > 1.)) break; s += in.sample(s_cl0, q).r * (1.h - .115h * half(i)); }
    // Squaring keeps only the streaks out of an even glow.
    s /= 4.78h; out.write(half4(s * s * 1.5h), id);
}

struct FV { float4 pos [[position]]; };
vertex FV full_vs(uint v [[vertex_id]]) { float2 p = float2((v << 1) & 2, v & 2); return { float4(p * 2. - 1., 0, 1) }; }
struct PostU { float exposure, bloom, vignette, grain; float2 size, uv_scale; float4 rays, blur, hero; }; // rays.w: frame number
fragment float4 final_fs(FV in [[stage_in]], constant PostU &u [[buffer(0)]], texture2d<half> src [[texture(0)]], texture2d<half> bloom [[texture(1)]], texture2d<half> rays [[texture(2)]], texture2d<float> bn [[texture(3)]]) {
    float2 uv = in.pos.xy / u.size; half3 e = src.read(uint2(in.pos.xy)).rgb;
    // Our own upscaler is softer than MetalFX: in motion, bilinear sampling blurs the history. Sharpness
    // comes back here, in compressed colour, where bright points give no halos.
    if (ENCODED) {
        float2 o = 1. / u.size; half3 a = src.sample(s_cl0, uv + float2(o.x, o.y * .5)).rgb, b = src.sample(s_cl0, uv + float2(-o.x * .5, o.y)).rgb, c = src.sample(s_cl0, uv + float2(-o.x, -o.y * .5)).rgb, g = src.sample(s_cl0, uv + float2(o.x * .5, -o.y)).rgb;
        half3 d = e - (a + b + c + g) * .25h, hi = max(max(a, b), max(c, g)), lo = min(min(a, b), min(c, g));
        // No further than the neighbours: otherwise a light fringe runs along silhouettes.
        e = clamp(e + sign(d) * max(abs(d) - .003h, 0.h) * .9h, min(lo, e) - .004h, max(hi, e) + .004h); e = max(e, 0.h);
    }
    // Speed: towards the edges the frame stretches away from the point the rider is heading for. The middle
    // and the rider stay sharp.
    float edge = 0.;
    if (u.blur.z > 0.) {
        float2 o = (uv - mix(float2(.5), u.blur.xy, .35)) * float2(u.blur.w, 1.), hd = (uv - u.hero.xy) * u.hero.zw; edge = smoothstep(.38, 1.0, length(o)) * u.blur.z;
        float m = edge * smoothstep(1., 1.7, dot(hd, hd));
        if (m > .025) {
            float2 d = (uv - u.blur.xy) * .032 * m; float j = blue(bn, in.pos.xy, u.rays.w); half3 a = 0.h, w = 0.h;
            for (int i = 0; i < 6; i++) {
                float k = (float(i) + j) / 6.; float2 q = uv - d * (k - .35), h = (q - u.hero.xy) * u.hero.zw;
                // A sample that hits the rider does not count, or the rider would smear over the snow. Red
                // reaches farther than blue.
                half g = half(smoothstep(.9, 1.2, dot(h, h))) + .001h, t = half(k - .5) * half(saturate(m * 1.6 - .5)) * 1.1h; half3 v = half3(1.h + t, 1.h, 1.h - t) * g; a += src.sample(s_cl0, q).rgb * v; w += v;
            }
            e = mix(e, a / w, half(saturate(m * 6. - .15)));
        }
    }
    float3 c = float3(decode(e)), b = float3(bloom.sample(s_cl0, uv).rgb);
    // The rays fall on dark areas: the sky near the sun is bright anyway, and adding there would only give a
    // whitish patch.
    if (u.rays.x > 0.) { float r = rays.sample(s_cl0, uv).r; c += u.rays.xyz * r / (1. + 1.6 * max(c.r, max(c.g, c.b))); }
    c = mix(c, b, u.bloom); float2 q = uv - .5; c *= 1. - dot(q, q) * (u.vignette + .32 * edge); c = grade(c * u.exposure);
    // The grain also hides the steps of 8-bit output. Two independent blue noise samples: gradient noise has
    // a lattice, which showed as fine dots on even dark rocks.
    float g = blue(bn, in.pos.xy, u.rays.w) + blue(bn, in.pos.yx + float2(23., 41.), u.rays.w + 37.) - 1.;
    return float4(saturate(c + g * u.grain * .35 + g / 255.), 1);
}

// Our own temporal upscaler. The history is kept in RGB10A2 as the root of compressed colour: half the memory
// of RGBA16F, and the steps are invisible. Neighbours are taken as a cross; the skipped corner matters only
// for reconstruction.
struct TaaU { float2 in_size, out_size, jitter, uv_scale; float reset, frame, pad1, pad2; float4x4 back; }; // back: place on screen with depth -> the same place of the static world in the previous frame
inline half3 squash(half3 c) { return c / (1.h + max(c.r, max(c.g, c.b))); }
inline half3 ycc(half3 c) { return half3(dot(c, half3(.25h, .5h, .25h)), c.r - c.b, c.g - .5h * (c.r + c.b)); }
inline half3 icc(half3 y) { half t = y.x - .5h * y.z; return half3(t + .5h * y.y, t + y.z, t - .5h * y.y); }
// The history is read bicubically (Catmull-Rom, five bilinear samples instead of nine): in motion bilinear
// reading blurs everything that moves across the screen.
inline half4 hist_cubic(texture2d<half> t, float2 uv, float2 size) {
    float2 p = uv * size, c = floor(p - .5) + .5, f = p - c, w0 = f * (-.5 + f * (1. - .5 * f)), w1 = 1. + f * f * (-2.5 + 1.5 * f), w2 = f * (.5 + f * (2. - 1.5 * f)), w3 = f * f * (-.5 + .5 * f), w12 = w1 + w2;
    float2 k = 1. / size, a = (c - 1.) * k, b = (c + w2 / w12) * k, d = (c + 2.) * k; float x0 = w0.x * w12.y, x1 = w12.x * w0.y, x2 = w12.x * w12.y, x3 = w3.x * w12.y, x4 = w12.x * w3.y;
    half4 mid = t.sample(s_cl0, b); half3 s0 = t.sample(s_cl0, float2(a.x, b.y)).rgb, s1 = t.sample(s_cl0, float2(b.x, a.y)).rgb, s2 = mid.rgb, s3 = t.sample(s_cl0, float2(d.x, b.y)).rgb, s4 = t.sample(s_cl0, float2(b.x, d.y)).rgb;
    half3 s = (s0 * half(x0) + s1 * half(x1) + s2 * half(x2) + s3 * half(x3) + s4 * half(x4)) / half(x0 + x1 + x2 + x3 + x4);
    // Negative weights draw dark rings around sparkles: the result stays within the range of the samples
    // themselves.
    return half4(clamp(s, min(min(min(s0, s1), min(s3, s4)), s2), max(max(max(s0, s1), max(s3, s4)), s2)), mid.a);
}
kernel void taa(uint2 id [[thread_position_in_grid]], constant TaaU &u [[buffer(0)]], texture2d<half> cur [[texture(0)]], texture2d<float> mot [[texture(1)]], texture2d<half> hist [[texture(2)]], depth2d<float> dep [[texture(3)]], texture2d<half, access::write> out [[texture(4)]], texture2d<float> bn [[texture(5)]]) {
    float2 uv = (float2(id) + .5) / u.out_size, sp = uv * u.in_size + u.jitter; int2 c = int2(floor(sp)), hi = int2(u.in_size) - 1;
    float2 fr = sp - float2(c) - .5; int2 sg = select(int2(-1), int2(1), fr >= 0.);
    const int2 of[6] = { int2(0), int2(-1, 0), int2(1, 0), int2(0, -1), int2(0, 1), sg };
    half3 m1 = 0.h, m2 = 0.h, acc = 0.h; half w = 0.h, wc = 0.h, wm = 0.h;
    for (int i = 0; i < 6; i++) {
        half3 s = ycc(squash(cur.read(uint2(clamp(c + of[i], int2(0), hi))).rgb)); half2 d = half2(float2(of[i]) - fr); half g = exp(-dot(d, d) * .75h), k = g * g * g; // weight for the history bounds too: otherwise a sparkle shows as a little cross
        acc += s * k; w += k; wc = max(wc, k); m1 += s * g; m2 += s * s * g; wm += g;
    }
    m1 /= wm; half3 sd = sqrt(max(m2 / wm - m1 * m1, 0.h)) * 1.45h; acc /= w;
    // The motion vector comes from the neighbour closest to the camera, otherwise the rider's edges double.
    // Two gathers cover seven neighbours out of nine.
    const int2 go[4] = { int2(0, 1), int2(1, 1), int2(1, 0), int2(0, 0) }; float best = -1.; int2 q = c; float2 ds = 1. / float2(dep.get_width(), dep.get_height());
    for (int j = 0; j < 2; j++) { int2 g = j ? -sg : sg; float4 z = dep.gather(s_cl0, (float2(c) + .5 + float2(g) * .5) * ds); for (int i = 0; i < 4; i++) if (z[i] > best) { best = z[i]; q = c + min(g, int2(0)) + go[i]; } }
    q = clamp(q, int2(0), hi); float2 hu_ = uv + mot.read(uint2(q)).rg / u.in_size;
    // A snowflake asks to forget the history along its whole path during the frame (a vector far off screen).
    // Taken literally, that leaves a raw frame with haze dither behind it, and trails of dots stretch over
    // even dark rock. The background behind a flake is static: depth gives its previous place, and only the
    // flake itself starts anew.
    bool flake = hu_.x > 4.;
    if (flake) { float4 b = u.back * float4((uv * 2. - 1.) * float2(1., -1.), best, 1.); hu_ = b.xy / b.w * float2(.5, -.5) + .5; }
    half3 r = acc; half age = 0.h;
    if (u.reset < .5 && all(hu_ > 0.) && all(hu_ < 1.)) { half4 past = hist_cubic(hist, hu_, u.out_size); half3 h = ycc(past.rgb * past.rgb); half3 hc = clamp(h, m1 - sd, m1 + sd);
        // Something noticeably closer stands where the history came from: the background has only just been
        // uncovered, and there is no point in accumulating a foreign colour. The check uses depth, not
        // brightness: otherwise bright edges of windows and lamps lost their history every frame and broke
        // into dashes.
        float zp = dep.read(uint2(clamp(int2(hu_ * u.in_size), int2(0), hi))); half off = zp > best * 1.3 + 1e-6 ? 1.h : 0.h;
        // An uncovered place gets a colour smoothed over its neighbours: a single jittered sample would leave
        // concentric bands around the rider. The two alpha bits hold the age of the history. Young history
        // accumulates fast and over neighbours: with the usual weight the first jittered sample would live
        // for dozens of frames.
        half n = round(past.a * 3.h), fresh = n > 2.5h ? 0.h : n > 1.5h ? .30h : n > .5h ? .50h : 1.h, core = flake ? smoothstep(.006h, .025h, acc.x - h.x) : 0.h;
        r = mix(hc, mix(acc, m1, max(off, step(.01h, fresh)) * .7h), max(mix(mix(.03h, .16h, wc), .55h, off), fresh)); r = mix(r, acc, core);
        age = core > .5h ? 0.h : off > 0.h ? 1.h : min(n + 1.h, 3.h); }
    // Dither one format step wide: without it the history gets stuck in rounding. The threshold must change
    // every frame: a constant one adds up with itself, grows to dozens of steps over thirty frames of history
    // and shows as dots.
    out.write(half4(sqrt(max(icc(r), 0.h)) + half(blue(bn, float2(id), u.frame) - .5) / 1023.h, age / 3.h), id);
}
