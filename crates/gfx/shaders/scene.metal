// The common part of the scene shaders: render data, shadows, light, terrain sampling. Layout =
// gfx::uniforms::Scene.
struct Scene {
    float4 sh[9];       // sky light and bounce, already convolved with the cosine and divided by pi (multiply by albedo)
    float4 near_grid;   // origin xz, 1/step, step
    float4 near_size;   // w h 1/w 1/h (nodes)
    float4 far_grid;
    float4 far_size;
    float4 sunh_grid;   // baked sun visibility on near
    float4 sunh_size;
    float4 tree_grid;   // shadows of individual trees (gfx, step ~1 m)
    float4 tree_size;
    float4 lamp_grid;
    float4 lamp_size;
    float4 fsun_grid;   // sun visibility on far
    float4 fsun_size;
    float4 lamp_color;  // average lamp colour, w = 1 if there is a map
    float4 alpen;       // alpenglow: rgb light on the peaks, w added to the sun's tan per 1 m^0.5 of height
    float4 valley;      // x valley floor, y haze thickness, z strength, w forest limit
    float4 focus;       // xyz centre of the dense mesh, w eye height above the snow
    float4 lod;         // x radius of level 0 (near), y the same for far, z mip bias, w 1 if there is a trail
    float4 shadow_p[3]; // x normal offset m, y cascade size m, z cascade depth m, w min blur m
    float4 volume;      // x near, y far, z ln(far/near), w ray strength (0 = no volume)
    float4 groom;       // x start of z, y 1/step, z number of points, w -
    float4 vol_size;    // volume size
    float4 extra;       // x previous frame time, y ln scale of glints, z strength of hollow fog, w how many of the last nearby lamps move
    float4 near_half;   // sizes of the maps that keep every other node: slope and surface of near
    float4 far_half;    // forest of far
    float4 far_range;   // x bottom, y span of the heights in far_h (16 bits)
    float4 clouds;      // sea of clouds: x top, y strength, z wave span, w edge thickness
    float4 bear;        // xyz place on the snow, w whether it is there
    float4 slide[3];    // avalanche: front and half-width; direction and height; strength
    float4 rails[6];    // rails: ends in plan; bow of the arc, half-width, strength
};

constexpr sampler s_rep(filter::linear, mip_filter::linear, address::repeat, max_anisotropy(4));
constexpr sampler s_two(filter::linear, mip_filter::linear, address::repeat, max_anisotropy(2)); // for patches and large relief
constexpr sampler s_rep0(filter::linear, address::repeat);
constexpr sampler s_cl(filter::linear, mip_filter::linear, address::clamp_to_edge, max_anisotropy(4));
constexpr sampler s_cl0(filter::linear, address::clamp_to_edge);
constexpr sampler s_cmp(compare_func::less_equal, filter::linear, address::clamp_to_edge);

// Output of the main pass (gpu::targets).
struct GOut { float4 color [[color(0)]]; float2 motion [[color(1)]]; float depth [[color(2)]]; };

inline float2 motion_px(constant Frame &f, float4 cur, float4 prev) {
    float2 a = cur.xy / cur.w, b = prev.xy / prev.w;
    return (b - a) * float2(.5, -.5) * f.viewport.xy;
}
inline float2 grid_uv(float4 g, float4 s, float2 p) { return ((p - g.xy) * g.z + .5) * s.zw; }

inline float2 half_uv(float4 g, float4 s, float2 p) { return ((p - g.xy) * g.z * .5 + .5) * s.zw; }

// ---- terrain: the same cubic B-spline as core3d::Grid::bspline ----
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

// ---- sky light ----
inline float3 sky_irr(constant Scene &s, float3 n) {
    float3 c = s.sh[0].rgb + s.sh[1].rgb * n.y + s.sh[2].rgb * n.z + s.sh[3].rgb * n.x
        + s.sh[4].rgb * (n.x * n.y) + s.sh[5].rgb * (n.y * n.z) + s.sh[6].rgb * (3. * n.z * n.z - 1.) + s.sh[7].rgb * (n.x * n.z) + s.sh[8].rgb * (n.x * n.x - n.y * n.y);
    return max(c, 0.);
}

// ---- sun shadows ----
// The cascade is chosen by whether the point falls into its square, not by distance: cascades 1-2 are cached
// and lag behind the camera.
inline float4 cascade_pos(constant Frame &f, constant Scene &s, float3 p, float3 n, float dither) {
    for (int c = 0; c < 3; c++) {
        float3 q = (f.shadow[c] * float4(p + n * s.shadow_p[c].x, 1)).xyz;
        float2 e = abs(q.xy - .5); float m = max(e.x, e.y);
        if (m < .495 - .05 * dither) return float4(q, c);
    }
    return float4(0, 0, 0, -1);
}
constant float2 DISC[8] = { float2(.0, .354), float2(-.451, -.413), float2(.044, .559)*1.05, float2(.541, -.705)*.8, float2(-.86, .27)*.9, float2(.88, .30)*.92, float2(-.20, -.93), float2(.33, .92) };
// Soft shadow: the average blocker depth first, then PCF with the penumbra width set by the distance to the
// blockers.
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

// Baked sun visibility: tan of the horizon's elevation against tan of the sun.
inline float horizon_vis(float sun_tan, float h, float w) { return smoothstep(-w, w, sun_tan - h); }

// ---- material and light ----
struct Surf { float3 albedo; float rough; float snow; float sheen; float sss; float ao; float3 emissive; };

inline float ggx(float nh, float r) { float a = r * r, a2 = a * a, d = nh * nh * (a2 - 1.) + 1.; return a2 / (3.14159265 * d * d); }
inline float pow5(float x) { float a = x * x; return a * a * x; }

// Sun by the reference formulas: softened terminator + broad highlight + fur rim light.
inline float3 sun_light(constant Frame &f, Surf m, float3 n, float3 v, float vis) {
    float3 l = f.sun_dir.xyz; float nl = dot(n, l), w = mix(max(nl, 0.), max((nl + .28) / 1.28, 0.), m.sss);
    float3 h = normalize(v + l); float nh = max(dot(n, h), 0.);
    float F = .03 + .97 * pow5(1. - max(dot(v, h), 0.));
    float fr = 1. - max(dot(n, v), 0.); fr = fr * fr * fr;
    return f.sun_color.rgb * vis * (m.albedo * (w / 3.14159265) + ggx(nh, m.rough) * F * .25 * max(nl, 0.) + m.sheen * fr * .35 * sqrt(m.albedo));
}
// A lamp with a known direction and irradiance.
inline float3 lamp_light(Surf m, float3 n, float3 dir, float3 e) {
    float nl = dot(n, dir); nl = mix(max(nl, 0.), max((nl + .35) / 1.35, 0.), m.sss);
    return m.albedo * e * (nl / 3.14159265) + m.sheen * e * nl * .05;
}
// The beam skims the snow: a softened cosine keeps the way visible and the bumps in relief.
inline float beam_nl(float3 n, float3 d) { return max((dot(n, d) + .34) / 1.34, 0.); }
// Switch-on wave: the lamps come on one after another.
inline float lamp_wave(constant Frame &f, float on_at) { return smoothstep(0., .02, f.misc.x - on_at); }

// Lights lit by the aurora: on_at below -9 is the distance at which they wake up, negated.
inline float aurora_wave(constant Frame &f, float on_at, float dist) { return smoothstep(-on_at, -on_at - 14., dist) * smoothstep(.05, .30, f.air.w); }

// Blue noise shifted by the golden ratio every frame: what remains after temporal smoothing does not form a
// pattern.
inline float blue(texture2d<float> bn, float2 px, float frame) { return fract(bn.read(uint2(px) & 63u).r + fmod(frame, 128.) * .61803399); }

// ---- board trail ----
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
