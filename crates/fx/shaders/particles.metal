// Spray: emission, motion, self-shadowing and drawing of the particles.

struct Particle {        // 64 bytes
    packed_float3 pos; float age;
    packed_float3 vel; float life;
    float size, grow;    // radius (m) and rate of growth
    float mass;          // opacity at birth
    uint seed;
    float sun, sky;      // how much of the sun and the sky gets through the neighbouring puffs
    float r0;            // radius at birth: the density falls by it
    uint kind;           // see SNOW..BARK
};
// Roles of the particles, they match `kind` in spray.rs.
constant uint BREATH = 1, EVENT = 3, CHIP = 4, NEEDLE = 5, SPARK = 6, ICE = 7, BARK = 8;
struct Emitter {
    float4 a0, b0, a1, b1; // the line of the edge (tail, nose) in the previous and this frame; a0.w bias towards the tail, b0.w scatter of the point
    float4 base;           // xyz common velocity, w random addition
    float4 out;            // xyz outwards (unit length), w speed of the throw
    float4 up;             // xyz normal of the snow, w ring (1 = in all directions)
    float4 angle;          // launch angles from/to, radius from/to
    float4 life;           // life from/to, opacity, growth
    uint first, mask, seed, kind;
};
struct FxU {
    float4 hmap;      // origin of the height grid xz, 1/step, _
    int4 hsize;       // size of the grid, size of the sun grid
    float4 horizon;   // origin xz, 1/step, _
    float4 grid_prev; // origin of the previous frame's density grid, step
    float4 grid_cur;
    float4 wind;      // smoothed wind, w time of the effects
    float4 drift;     // drift of the falling snow, w strength of the snowfall
    float4 drift_prev;// w dt
    float4 ground;    // drift of the blowing snow xyz, w strength
    float4 board0;    // tail of the board, w spare
    float4 board1;    // nose of the board, w spare
};

constant int3 GRID = int3(64, 20, 64);
inline float rnd(thread uint &s) { s = s * 747796405u + 2891336453u; uint w = ((s >> ((s >> 28u) + 4u)) ^ s) * 277803737u; return float((w >> 22u) ^ w) * 2.3283064e-10; }

// ---- height of the snow ----
inline float height_at(constant FxU &u, texture2d<float> h, float2 p, thread float2 &grad) {
    float2 q = (p - u.hmap.xy) * u.hmap.z; float2 fl = floor(q), t = q - fl; int2 i = int2(fl);
    // The same cubic B-spline as in the physics: otherwise the grains would settle off the snow.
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
// Whether the sun can be seen from a point: the baked horizon. The higher above the snow, the sooner a
// particle leaves the shadow.
inline float sun_visible(constant Frame &f, constant FxU &u, texture2d<float> hz, float3 p) {
    float2 uv = ((p.xz - u.horizon.xy) * u.horizon.z + .5) / float2(u.hsize.zw);
    float h = hz.sample(lin, uv, level(0)).r;
    return smoothstep(h - .012, h + .012, f.sun_dir.w);
}

// ---- density grid: self-shadowing of the plume ----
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

// An event may happen far from the grid, where nobody computes shadows: puffs of different brightness keep
// the volume of the cloud.
inline float2 self_shade(uint kind, uint seed, float t, float2 o) {
    if (kind != EVENT && kind != 2u) return o; float h = float((seed >> 4) & 255u) / 255.; t *= t;
    return min(o, float2(mix(mix(.10, .58, h * h), .75, t), mix(mix(.50, 1., h), 1., t)));
}

// ---- birth ----
kernel void fx_emit(uint id [[thread_position_in_grid]], uint n [[threads_per_grid]], constant Emitter &e [[buffer(2)]], constant FxU &u [[buffer(3)]],
                    constant Frame &f [[buffer(1)]], device Particle *ps [[buffer(4)]], const device atomic_uint *grid [[buffer(5)]]) {
    uint seq = e.first + id; uint s = hu(seq * 2654435769u + e.seed); rnd(s);
    // The moment of birth within the frame: the stream does not break into batches at any dt.
    float when = (float(id) + rnd(s)) / float(n); float along = pow(rnd(s), e.a0.w);
    float3 a = mix(e.a0.xyz, e.a1.xyz, when), b = mix(e.b0.xyz, e.b1.xyz, when);
    float3 p = mix(a, b, along);
    // The snow leaves the edge in jets, not in an even curtain.
    float jet = noise2(float2(along * 5. + float(e.seed & 7u) * 9., (u.wind.w - (1. - when) * u.drift_prev.w) * 13.));
    float tk = pow(rnd(s), 1.25), th = mix(e.angle.x, e.angle.y, tk); float sp = e.out.w * (.40 + .45 * rnd(s) + .50 * jet) * (1. - .35 * tk); // only the slow ones go steeply up
    float3 o = e.out.xyz;
    float3 rv = float3(rnd(s), rnd(s), rnd(s)) * 2. - 1.; rv += float3(rnd(s), rnd(s), rnd(s)) - .5;
    if (e.up.w > .5) { float an = 6.2831853 * (float(id) + rnd(s)) / float(n); float3 t = normalize(cross(e.up.xyz, float3(1, 0, .01))); o = t * cos(an) + cross(e.up.xyz, t) * sin(an); p += o * e.b0.w * (.6 + rnd(s)); }
    else p += rv * e.b0.w * .6;
    float3 v = e.base.xyz + (o * cos(th) + e.up.xyz * sin(th)) * sp + rv * e.base.w;
    float dt = (1. - when) * u.drift_prev.w; float rr = rnd(s);
    Particle q; q.age = dt; q.pos = p + v * dt; q.vel = v; q.size = mix(e.angle.z, e.angle.w, e.angle.w < .02 && e.kind < EVENT ? pow(rr, 6.) : rr * rr); /* a lump is rare */ q.r0 = q.size;
    q.life = mix(e.life.x, e.life.y, rnd(s)); q.mass = e.life.z * (.6 + .8 * rnd(s)); q.grow = e.life.w * (.6 + .8 * rnd(s)); q.seed = s; q.kind = e.kind;
    float2 oc = self_shade(e.kind, q.seed, 0., occlusion(grid, u.grid_prev, p, f.sun_dir.xyz, rnd(s))); q.sun = oc.x; q.sky = oc.y;
    ps[seq & e.mask] = q;
}

struct Span { uint first, mask; };

// Light changes slowly: each particle updates it once in `every` frames, by turns.
inline void relight(thread Particle &p, uint id, uint every, float3 x, float dt, constant Frame &f, constant FxU &u, const device atomic_uint *grid) {
    if ((p.seed + uint(f.jitter.z)) % every == 0u) {
        uint s = p.seed + uint(f.jitter.z) * 31u; float2 o = self_shade(p.kind, p.seed, p.age / p.life, occlusion(grid, u.grid_prev, x, f.sun_dir.xyz, rnd(s)));
        float m = 1. - exp(-dt * 13. * float(every)); p.sun = mix(p.sun, o.x, m); p.sky = mix(p.sky, o.y, m);
    }
}

// ---- snow dust ----
kernel void fx_dust(uint id [[thread_position_in_grid]], constant Span &r [[buffer(2)]], constant FxU &u [[buffer(3)]], constant Frame &f [[buffer(1)]],
                    device Particle *ps [[buffer(4)]], const device atomic_uint *prev [[buffer(5)]], device atomic_uint *cur [[buffer(6)]],
                    texture2d<float> hm [[texture(0)]], texture3d<float> curl [[texture(1)]]) {
    device Particle &d = ps[(r.first + id) & r.mask]; Particle p = d; if (p.age >= p.life) return;
    float dt = u.drift_prev.w; float3 x = p.pos, v = p.vel; p.age += dt;
    float h = height_fast(u, hm, x.xz); float up = x.y - h;
    float3 c1 = curl.sample(rep, x * .23 + float3(0, u.wind.w * .10, 0)).xyz, c2 = curl.sample(rep, x * .85 + float3(p.seed & 3u) * .25 + u.wind.w * .07).xyz;
    // The swirls are strong while the cloud carries the energy of the throw, and die down together with it.
    float e = exp(-p.age * 1.6); float sp = length(v);
    float3 air = u.wind.xyz * mix(.25, 1., saturate(up * .5)) + (c1 * (.45 + .8 * e) + c2 * (.30 + 1.2 * e)) * (.5 + .09 * min(sp, 8.));
    air.y *= .45; // snow is heavier than smoke: the cloud spreads low instead of rising
    float k = p.kind == 2u ? 2.2 : mix(1.5, 4.0, 1. - e); // a dense jet pierces the air, a thin cloud is stopped by it
    v = air + (v - air) * exp(-k * dt);
    v.y -= (p.kind == 1u ? -.10 : .62) * dt * k;
    x += v * dt;
    float lift = h + p.size * .32;
    if (x.y < lift) { x.y += (lift - x.y) * (1. - exp(-10. * dt)); v.y = max(v.y, 0.); }
    p.size += p.grow * dt * (.35 + .75 * exp(-p.age * 2.2) + .05 * sp);
    relight(p, id, 2u, x, dt, f, u, prev);
    p.pos = x; p.vel = v; d = p;
    float t = p.age / p.life; float a = p.mass * min(1., pow(p.r0 / p.size, 1.1)) * (1. - t);
    grid_add(cur, (x - u.grid_cur.xyz) / u.grid_cur.w - .5, a * 3.1 * min(p.size * p.size, .16) / (u.grid_cur.w * u.grid_cur.w));
}

// ---- grains ----
// Motion and light are two passes: together in one shader they crash software DirectX 12.
kernel void fx_grain(uint id [[thread_position_in_grid]], constant Span &r [[buffer(2)]], constant FxU &u [[buffer(3)]],
                     device Particle *ps [[buffer(4)]], texture2d<float> hm [[texture(0)]], texture3d<float> curl [[texture(1)]], texture2d<float> tr [[texture(2)]]) {
    device Particle &d = ps[(r.first + id) & r.mask]; Particle p = d; if (p.age >= p.life) return;
    float dt = u.drift_prev.w; float3 x = p.pos, v = p.vel; p.age += dt;
    if (p.grow >= 0.) { // still flying (settled ones have grow < 0)
        // The fine ones are slowed by the air almost like dust, the lumps fly ballistically.
        float k = p.kind == SPARK ? 1.1 : p.kind == NEEDLE ? 4.5 : p.kind == CHIP || p.kind == BARK ? 1.3 : mix(3.2, .35, smoothstep(.0012, .009, p.size));
        float3 air = u.wind.xyz * .7 + curl.sample(rep, x * .55 + u.wind.w * .05).xyz * 1.4;
        float ex = exp(-k * dt); v = air + (v - air) * ex; v.y -= 9.81 * (1. - ex) / k;
        x += v * dt;
        float2 g; float hf = height_fast(u, hm, x.xz);
        if (x.y < hf + .25) {
            float h = height_at(u, hm, x.xz, g); float4 t = tr.sample(rep, x.xz / 40.96, level(0)); h += .20 * t.g - .35 * t.r; // falls to the bottom of the track, not onto the air above it
            if (x.y < h) {
                float3 n = normalize(float3(-g.x, 1., -g.y)); float vn = dot(v, n);
                x.y = h + p.size * .4;
                // A spark bounces, splinters slide, the fine ones stay where they fell.
                float spark = float(p.kind == SPARK), chip = float((p.kind == CHIP) | (p.kind == NEEDLE) | (p.kind == BARK)), small = float(p.size < .004);
                float rest = (1. - spark) * max(float(vn > mix(-1.6, -1.2, chip)), small * (1. - chip));
                float2 keep = mix(mix(float2(.45, .22), float2(.4, .2), chip), float2(.6, .35), spark);
                float left = mix(mix(.05 + .30 * p.size / .01, 1.6, chip), .35, spark);
                v = ((v - n * vn) * keep.x - n * vn * keep.y) * (1. - rest);
                p.life = mix(p.life, min(p.life, p.age + left), max(spark, rest));
                p.sun *= 1. - .8 * saturate(t.r * 4.) * rest * (1. - chip);
                p.grow = mix(p.grow, -1., rest);
            }
        }
    }
    p.pos = x; p.vel = v; d = p;
}
kernel void fx_grain_light(uint id [[thread_position_in_grid]], constant Span &r [[buffer(2)]], constant FxU &u [[buffer(3)]], constant Frame &f [[buffer(1)]],
                           device Particle *ps [[buffer(4)]], const device atomic_uint *prev [[buffer(5)]]) {
    uint i = (r.first + id) & r.mask; Particle p = ps[i]; if (p.age >= p.life || p.grow < 0.) return;
    relight(p, id, 4u, p.pos, u.drift_prev.w, f, u, prev);
    ps[i].sun = p.sun; ps[i].sky = p.sky;
}

// ---- light in the snow cloud ----
// The coefficients of direct and ambient light are taken from the reference (the snow plume in trace()).
inline float3 cloud_ambient(constant Frame &f) { return f.amb_up.rgb * 1.0 + f.amb_down.rgb * .45 + f.horizon.rgb * .06; }
inline float sun_phase(constant Frame &f, float3 rd) { float s = max(dot(rd, f.sun_dir.xyz), 0.); float s2 = s * s; return .10 + .42 * s2 * s2 * s2; }

struct Out { half4 color [[color(0)]]; half4 motion [[color(1)]]; };
struct Geo { float ld [[color(2)]]; };
inline half2 motion_px(constant Frame &f, float4 cur_nj, float3 prev_p) {
    float4 q = f.prev_view_proj_nj * float4(prev_p, 1); if (q.w < .05) return 0.h;
    float2 a = cur_nj.xy / cur_nj.w, b = q.xy / q.w; return half2(clamp((b - a) * float2(.5, -.5) * f.viewport.xy, -400., 400.));
}
// How far the particle has moved relative to an infinitely distant background: there a ghost of it stays in
// the history.
inline float2 ghost_px(constant Frame &f, float3 p, half2 m) {
    float3 far = f.eye.xyz + (p - f.eye.xyz) * 1e4; return float2(m - motion_px(f, f.view_proj_nj * float4(far, 1), far));
}
constant float4 DEAD = float4(0, 0, -1, 0);
// A clearing around the board: over the first decimetres the jet is transparent, and in front of the board
// and shins the puffs thin out so that those stay readable.
inline float clearing(constant Frame &f, constant FxU &u, float3 c, float size) {
    float3 a = u.board0.xyz, d = u.board1.xyz - a; float3 q = a + d * saturate(dot(c - a, d) / max(dot(d, d), 1e-4));
    float near = smoothstep(.10, .55 + size * .5, distance(c, q));
    float3 m = a + d * .5 + float3(0, .22, 0), s = m - f.eye.xyz; float L = length(s); s /= L; float3 e = c - f.eye.xyz; float along = dot(e, s);
    float off = length((e - s * along) * float3(1., 1.25, 1.)); float front = (1. - smoothstep(.30, .95 + size, off)) * smoothstep(-.35, .25, L - along);
    return mix(.16, 1., near) * (1. - .80 * front);
}

struct DustV {
    float4 pos [[position]];
    float2 uv;            // in the atlas
    float2 duv;           // in the detail noise
    float z;              // linear depth of the centre
    float soft;           // 1/m
    half4 amb;            // rgb ambient, a opacity
    half3 ambdn;          // from below
    half3 sun;            // phase already applied
    half3 wx, wy;         // weights of the light: (x,y,z) for the first and second textures
    half3 haze; half fog;
    half2 motion; half erode;
    half3 low;            // a puff is never darker than this: the colour of the snow in the shade nearby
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
    // Near the camera the cloud is faded out: huge transparent quads both dazzle and cost the most. Distance
    // is measured rather than depth: the tongues of the avalanche at the sides of the frame stay dense.
    a *= smoothstep(1.1, 2.7, length(e)) * smoothstep(.35, .9, z) * (p.kind == EVENT ? 1. - smoothstep(170., 520., px) : 1. - smoothstep(100., 270., px)); if (a < .012) return o;
    if (p.kind == 0u) a *= clearing(f, u, c, p.size); if (a < .012) return o;
    float dist = length(e); float3 rd = e / dist;
    float3 sx = normalize(cross(rd, f.up.xyz)), sy = cross(sx, rd);
    // A fresh jet is stretched along its flight, then the puff spreads and turns lazily.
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
    // The direction to the sun in the axes of the sprite (with its rotation and mirroring).
    float3 L = f.sun_dir.xyz; float3 ls = float3(dot(L, sx), dot(L, sy), dot(L, -rd));
    float2 lr = float2(dot(ls.xy, ax), dot(ls.xy, float2(-ax.y, ax.x))); if (flip) lr.x = -lr.x;
    // a.rgb = +x, +y, behind; b.rgb = -x, -y, in front
    float3 ww = float3(lr, -ls.z); ww *= abs(ww);
    o.wx = half3(max(ww, 0.)); o.wy = half3(max(-ww, 0.));
    float vis = sun_visible(f, u, hz, c);
    o.sun = half3(f.sun_color.rgb * sun_phase(f, rd) * vis * p.sun * 3.5);
    float3 am = cloud_ambient(f) * 1.2, lam = min(lamps_volume(f, c), 9.) * .42;
    if (f.beam[0].w > 0.) { lam = dot(lam, float3(.4, .45, .15)) * float3(1.0, .80, .62); am *= 1.4; } /* in the dark the snow near a lantern is cream, not rusty */
    o.amb = half4(half3(am * p.sky + lam), half(a)); o.ambdn = half3((f.amb_down.rgb * .9 + am * .25) * p.sky + lam * .8);
    o.fog = half(fog_amount(f, rd, dist)); o.haze = half3(fog_color(f, rd));
    float4 cn = f.view_proj_nj * float4(w, 1); o.motion = motion_px(f, cn, w - v * u.drift_prev.w);
    o.low = half3(f.amb_up.rgb * .62 + lam * .5);
    if (p.kind == 1u) o.soft = 8.;
    return o;
}
fragment Out dust_fs(DustV v [[stage_in]], Geo g, texture2d<half> A [[texture(0)]], texture2d<half> B [[texture(1)]], texture2d<half> N [[texture(2)]]) {
    constexpr sampler sm(filter::linear, mip_filter::linear, address::clamp_to_edge);
    half4 a = A.sample(sm, v.uv); half3 n = N.sample(rep, v.duv).rgb;
    // Erosion by age: the puff does not fade evenly but tears into feathers and holes.
    half d = a.a * (.08h + 1.05h * n.g + 1.0h * n.b);
    d = saturate((d - v.erode * .55h) / (1.h - v.erode * .55h));
    half ld = g.ld > 0. ? half(saturate((g.ld - v.z) * v.soft + .15)) : 1.h;
    half al = (1.h - exp(-d * 3.4h * v.amb.a)) * ld * smoothstep(0.h, .06h, a.a);
    if (al < .002h) discard_fragment();
    half3 b = B.sample(sm, v.uv).rgb;
    half sun = dot(a.rgb, v.wx) + dot(b, v.wy);
    half top = a.g, bot = b.g;
    half3 c = v.sun * sun * (.8h + .4h * n.b) + v.amb.rgb * (.35h + .75h * top) + v.ambdn * bot * .35h;
    c = max(c, v.low * (.80h + .40h * top));
    c = mix(c, v.haze, v.fog);
    Out o; o.color = half4(c * al, al); o.motion = half4(v.motion * al, 0, al); return o;
}

struct GrainV {
    float4 pos [[position]]; float2 q; half4 c; half asp;
    half4 shape; // phase and strength of the uneven edge, softness of the edge, strength of the shading
    half3 light; // direction to the light in the axes of the quad, z towards the viewer
};
// To the temporal upscaler a grain smaller than a pixel is invisible as an object: a ghost would stay in its
// previous place. So the quad stretches to the previous position and tells the upscaler to forget the history
// there: the motion vector leads off the screen.
constant half FORGET = 20000.h;
// dir points to the previous position, half_len is half of the visible capsule, r its radius, back the
// distance per frame (all in pixels).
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
    float rp = p.size * s / (cn.w * f.up.w) * f.viewport.y * .5;   // radius in pixels
    half2 m = motion_px(f, cn, c - float3(p.vel) * u.drift_prev.w);
    // Stretching over an exposure of 1/250 s comes only from its own flight: the snow under the camera is not
    // blurred either.
    float4 pn = f.view_proj_nj * float4(c - float3(p.vel) * u.drift_prev.w, 1); float2 own = (cn.xy / cn.w - pn.xy / max(pn.w, .1)) * float2(.5, -.5) * f.viewport.xy;
    float2 st = own * min(.004 / max(u.drift_prev.w, 1e-4), 1.); float R = max(rp, .62); bool spark = p.kind == SPARK; if (spark) { R = max(rp, .8); st *= 3.5; } float sl = min(length(st), (spark ? 12. : 2.2) * R);
    float cov = min(rp * rp / (R * R), 1.); float hl = R + sl * .5; cov *= R / hl * .5 + .5 * sqrt(R / hl);
    float a = p.mass * cov * smoothstep(0., .02, p.age) * (p.grow < 0. ? 1. : 1. - smoothstep(.7, 1., t)) * smoothstep(1., 3.4, cn.w) * (p.kind >= CHIP ? 1. : 1. - .85 * smoothstep(2., 4.5, rp));
    if (a < .01) return o;
    float2 gh = ghost_px(f, c, m); float back = length(gh); float2 dir = back > .01 ? gh / back : float2(1, 0); capsule(o, vid, f.view_proj * float4(c, 1), dir, hl, R, back, f);
    float3 e = c - f.eye.xyz; float dist = length(e); float3 rd = e / dist;
    float vis = sun_visible(f, u, hz, c); uint sd = p.seed;
    // Facets of the crystals: a rare grain flashes as it turns to the sun.
    float tw = fract(float(sd >> 8) * 1.7e-5 + p.age * (2. + 5. * float(sd & 255u) / 255.)); float gl = pow(1. - abs(tw * 2. - 1.), 14.);
    float ph = sun_phase(f, rd);
    float3 col = f.sun_color.rgb * vis * p.sun * (ph * 1.45 + .02 + gl * .9 * ph) + cloud_ambient(f) * 1.35 * p.sky + lamps_volume(f, c) * (.26 + .5 * gl);
    if (p.kind == CHIP) col *= float3(.62, .38, .18); else if (p.kind == NEEDLE) col *= float3(.055, .10, .045); else if (p.kind == BARK) col *= float3(.13, .07, .04); else if (p.kind == ICE) col = col * 1.25 + lamps_volume(f, c) * gl;
    col = mix(col, fog_color(f, rd), fog_amount(f, rd, dist));
    if (spark) { float hot = (1. - t) * (1. - t); col = mix(float3(6., 1.1, .10), float3(18., 10., 4.), hot); a *= 1. - t * t; }
    o.c = half4(half3(col), half(min(a, 1.)));
    float3 L = f.sun_color.r * vis * p.sun > .05 ? f.sun_dir.xyz : float3(0, 1, 0); float2 lp = float2(dot(L, f.right.xyz), -dot(L, f.up.xyz));
    o.light = half3(half(dot(lp, dir)), half(dot(lp, float2(-dir.y, dir.x))), half(-dot(L, rd)));
    float big = smoothstep(.9, 2.4, rp); o.shape = half4(half(float(sd & 1023u) * .0061), half((spark ? 0. : .75) * big), 0.h, half(big)); return o;
}
fragment Out grain_fs(GrainV v [[stage_in]]) {
    float2 q = v.q; float k = max(abs(q.x) - (float(v.asp) - 1.), 0.); float2 p = float2(k * sign(q.x), q.y); float r = length(p); half3 c = v.c.rgb;
    if (v.shape.y > .02h) { // a lump: grains stuck together, with a lit side and a shaded one
        float th = atan2(p.y, p.x); float ph = float(v.shape.x);
        r /= 1. - float(v.shape.y) * (.26 + .15 * sin(2. * th + ph) + .11 * sin(3. * th - ph * 2.7) + .07 * sin(7. * th + ph * 5.));
        half3 n = half3(half2(p), half(sqrt(max(1. - r * r, 0.)))); half lit = dot(n, v.light) + .22h * half(sin(p.x * 5. + ph * 3.) * sin(p.y * 6. - ph));
        c *= mix(1.h, .42h + 1.0h * saturate(lit * .62h + .45h), v.shape.w);
    }
    half a = v.c.a * half(1. - smoothstep(.45 - .45 * float(v.shape.z), 1., r));
    Out o; o.color = half4(c * a, a); o.motion = half4(FORGET, FORGET, 0, 1); return o;
}

// ---- shadow of the cloud on the snow ----
// A 64x64 map over the density grid: how much of the sun the cloud eats on the way to each point of the snow.
kernel void fx_shade(uint2 id [[thread_position_in_grid]], constant Frame &f [[buffer(1)]], constant FxU &u [[buffer(3)]], const device atomic_uint *cur [[buffer(6)]],
                     texture2d<float> hm [[texture(0)]], texture2d<float, access::write> o [[texture(3)]]) {
    float3 p; p.xz = u.grid_cur.xz + (float2(id) + .5) * u.grid_cur.w; p.y = height_fast(u, hm, p.xz) + .05;
    float3 q = (p - u.grid_cur.xyz) / u.grid_cur.w - .5, d = f.sun_dir.xyz; float s = 0., t = .4 + .5 * hash21(float2(id)), dt = .8;
    if (f.sun_color.r > .01) for (int i = 0; i < 12; i++) { float3 x = q + d * t; if (x.y > float(GRID.y) || any(x.xz < 0.) || any(x.xz > float2(GRID.xz))) break; s += grid_read(cur, x) * dt; t += dt; dt *= 1.16; }
    float2 e = abs(float2(id) / 63. - .5); o.write(float4((1. - exp(-s * .55)) * (1. - smoothstep(.40, .49, max(e.x, e.y)))), id);
}
struct ShadeV { float4 pos [[position]]; float3 ray; float2 ew; float z; float a; };
// The 32x32 mesh over the snow only outlines the pixels: the point itself is taken from the depth of the
// frame.
vertex ShadeV shade_vs(uint vid [[vertex_id]], constant Frame &f [[buffer(1)]], constant FxU &u [[buffer(3)]], texture2d<float> hz [[texture(0)]], texture2d<float> hm [[texture(1)]], texture2d<float> sh [[texture(2)]]) {
    ShadeV o = {}; o.pos = DEAD; uint i = vid >> 2; int2 c = int2(i & 31u, i >> 5) * 2; float m = 0.;
    for (int y = -1; y < 3; y++) for (int x = -1; x < 3; x++) m = max(m, sh.read(uint2(clamp(c + int2(x, y), 0, 63))).r);
    if (m < .07) return o;
    float2 g = float2(c) + float2(vid & 1u, (vid >> 1) & 1u) * 2.; float3 w; w.xz = u.grid_cur.xz + g * u.grid_cur.w; w.y = height_fast(u, hm, w.xz);
    o.a = sun_visible(f, u, hz, w); o.ray = w - f.eye.xyz; o.z = dot(o.ray, f.fwd.xyz); if (o.z < .3) { o.pos = DEAD; return o; }
    o.pos = f.view_proj * float4(w, 1); return o;
}
fragment Out shade_fs(ShadeV v [[stage_in]], constant Frame &f [[buffer(1)]], constant FxU &u [[buffer(3)]], Geo g, texture2d<float> sh [[texture(3)]]) {
    Out o; o.color = 0.h; o.motion = 0.h; if (g.ld <= 0. || abs(g.ld - v.z) > .5 + .06 * v.z) return o;
    float2 p = f.eye.xz + v.ray.xz * (g.ld / v.z); float a = sh.sample(lin, (p - u.grid_cur.xz) / (64. * u.grid_cur.w)).r; a = max(a - .06, 0.) * v.a * .53;
    // The shadow is not black: the sky fills it in.
    o.color = half4(half3(f.amb_up.rgb * .55 * a), half(a)); return o;
}
