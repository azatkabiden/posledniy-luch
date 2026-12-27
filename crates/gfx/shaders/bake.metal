// Startup preparation: tiled noise and relief, baked tree shadows.
inline float ph(int2 c, int per, uint seed) { c = ((c % per) + per) % per; return float(hu(uint(c.x) * 1597334673u ^ hu(uint(c.y) * 3812015801u + 77u + seed * 7919u))) * 2.3283064e-10; }
inline float ph2(int2 c, int2 per, uint seed) { c = ((c % per) + per) % per; return float(hu(uint(c.x) * 1597334673u ^ hu(uint(c.y) * 3812015801u + 77u + seed * 7919u))) * 2.3283064e-10; }
inline float pn(float2 uv, int2 per, uint seed) { float2 p = uv * float2(per), i = floor(p), f = p - i; f = f * f * f * (f * (f * 6. - 15.) + 10.); int2 c = int2(i); return mix(mix(ph2(c, per, seed), ph2(c + int2(1, 0), per, seed), f.x), mix(ph2(c + int2(0, 1), per, seed), ph2(c + 1, per, seed), f.x), f.y); }
inline float3 pnd(float2 uv, int per, uint seed) {
    float2 p = uv * float(per), i = floor(p), f = p - i, u = f * f * f * (f * (f * 6. - 15.) + 10.), du = 30. * f * f * (f * (f - 2.) + 1.); int2 q = int2(i);
    float a = ph(q, per, seed), b = ph(q + int2(1, 0), per, seed), c = ph(q + int2(0, 1), per, seed), d = ph(q + 1, per, seed);
    return float3(a + (b - a) * u.x + (c - a) * u.y + (a - b - c + d) * u.x * u.y, du * (float2(b - a, c - a) + (a - b - c + d) * u.yx));
}
inline float pfbm(float2 uv, int per, int oct, uint seed) { float s = 0., a = .5; for (int i = 0; i < oct; i++) { s += a * pn(uv, int2(per), seed + uint(i)); per *= 2; a *= .5; } return s; }

// Sastrugi profile: a gentle windward slope, a short drop with a crisp edge.
inline float scarp(float x) { x = fract(x); return x < .68 ? x / .68 * (1.4 - .4 * x / .68) : 1. - smoothstep(0., 1., (x - .68) / .32); }
// Height of ripples and sastrugi in metres, 12.5 m tile. The crests run along u: the wind blows across them,
// so the pattern is directional rather than blotchy. Slopes stay around 0.05: with the sun at the horizon
// every hundredth of slope already shows.
kernel void tile_detail(uint2 id [[thread_position_in_grid]], texture2d<float, access::write> out [[texture(0)]]) {
    float2 uv = (float2(id) + .5) / float2(out.get_width(), out.get_height());
    float big = pfbm(uv, 4, 4, 9u), w1 = pfbm(uv, 3, 2, 40u) - .37, w2 = pn(uv, int2(11, 17), 50u) - .5, w3 = pn(uv, int2(31, 43), 52u) - .5;
    // The crest number hardly drifts along the wind, or the sastrugi would turn into loops. A mask breaks
    // them off: each crest has its own, about a metre long.
    float r1 = scarp(uv.y * 31. + w1 * 2.2 + w2 * .55 + w3 * .20), m1 = smoothstep(.44, .78, pn(uv, int2(12, 29), 21u) * .8 + big * .28);
    float r2 = scarp(uv.y * 83. + w1 * 5.0 + w2 * 1.3 + w3 * .9), m2 = smoothstep(.36, .76, pn(uv, int2(31, 71), 23u) * .8 + (1. - big) * .22);
    float g = pn(uv, int2(170, 256), 3u) * .6 + pn(uv, int2(400, 480), 4u) * .4;
    float h = .0095 * r1 * m1 + .0040 * r2 * m2 + .0026 * (g - .5) + .012 * (pn(uv, int2(5, 13), 1u) - .5);
    out.write(float4(h, saturate(big * 1.05), 0, 0), id);
}
// Mountain relief: noise with the slope subtracted gives ribs and couloirs (mountains() of the reference).
kernel void tile_mount(uint2 id [[thread_position_in_grid]], texture2d<float, access::write> out [[texture(0)]]) {
    float2 uv = (float2(id) + .5) / float2(out.get_width(), out.get_height()); float a = 0., b = 1., n = 0.; float2 d = 0.; int per = 3;
    for (int i = 0; i < 8; i++) { float3 v = pnd(uv + float2(.137, .713) * float(i), per, 60u + uint(i)); d += v.yz; a += b * v.x / (1. + dot(d, d)); n += b; b *= .53; per *= 2; }
    float r = a / n; out.write(float4(saturate(r * 1.55), saturate(r * 1.55), 0, 0), id);
}
// Height gradient with wrapping: rg = dh/duv * k, b = second channel.
kernel void tile_grad(uint2 id [[thread_position_in_grid]], texture2d<float> in [[texture(0)]], texture2d<float, access::write> out [[texture(1)]], constant float2 &k [[buffer(0)]]) {
    uint w = in.get_width(); uint2 m = uint2(w - 1); float x = in.read((id + uint2(1, 0)) & m).r - in.read((id - uint2(1, 0)) & m).r, y = in.read((id + uint2(0, 1)) & m).r - in.read((id - uint2(0, 1)) & m).r;
    out.write(float4(saturate(float2(x, y) * .5 * float(w) * k.x * k.y + 512. / 1023.), in.read(id).g, 1), id);
}
// r, g: two fbm for clouds and patches; b: cracks.
kernel void tile_noise(uint2 id [[thread_position_in_grid]], texture2d<float, access::write> out [[texture(0)]]) {
    float2 uv = (float2(id) + .5) / float2(out.get_width(), out.get_height()); float r = 0., a = .5, t = 0.; int per = 8;
    for (int i = 0; i < 5; i++) { r += a * (1. - abs(2. * pn(uv + .31 * float(i), int2(per), 80u + uint(i)) - 1.)); t += a; a *= .55; per *= 2; }
    out.write(float4(pfbm(uv, 16, 5, 100u), pfbm(uv, 16, 5, 120u), sq(r / t), 1), id);
}

// Ice from the inside: r and g are the distance to the nearest crack (coarse and fine network, 1 is a quarter
// of a cell), b air bubbles, a cloudiness. The distance is stored rather than the line itself: the shader
// cuts it at any thickness, and it stays sharp up close. Neighbours are walked in a single loop with an
// unsigned remainder: nested loops with a signed remainder crash the DirectX compiler.
inline float cell(uint2 m, uint seed) { return float(hu(m.x * 1597334673u ^ hu(m.y * 3812015801u + 77u + seed * 7919u))) * 2.3283064e-10; }
inline float2 spot(int2 c, int per, uint seed) { uint2 m = uint2(c + 2 * per) % uint(per); return float2(cell(m, seed), cell(m, seed + 1u)); }
inline float shard(float2 uv, int per, uint seed) {
    float2 p = uv * float(per); int2 c = int2(floor(p)); float2 f = p - float2(c), near = 0.; float best = 1e9, edge = 1e9;
    for (uint k = 0; k < 9; k++) { int2 o = int2(int(k % 3u), int(k / 3u)) - 1; float2 r = float2(o) + spot(c + o, per, seed) * .92 + .04 - f; float d = dot(r, r); if (d < best) { best = d; near = r; } }
    for (uint k = 0; k < 25; k++) { int2 o = int2(int(k % 5u), int(k / 5u)) - 2; float2 r = float2(o) + spot(c + o, per, seed) * .92 + .04 - f, e = r - near; if (dot(e, e) > 1e-5) edge = min(edge, dot(.5 * (near + r), normalize(e))); }
    return edge;
}
kernel void tile_ice(uint2 id [[thread_position_in_grid]], texture2d<float, access::write> out [[texture(0)]]) {
    float2 uv = (float2(id) + .5) / float2(out.get_width(), out.get_height());
    float2 w = float2(pfbm(uv, 6, 4, 201u), pfbm(uv, 6, 4, 217u)) - .47, z = float2(pfbm(uv, 24, 3, 231u), pfbm(uv, 24, 3, 239u)) - .44;
    float big = shard(uv + w * .050 + z * .010, 4, 251u), fine = shard(uv + w * .040 + z * .018, 11, 257u);
    // Bubbles come in stacks: each cell has its own circle, half of the cells have none.
    float2 q = uv * 34.; int2 c = int2(floor(q)); float air = 0.;
    for (uint k = 0; k < 9; k++) {
        int2 o = int2(int(k % 3u), int(k / 3u)) - 1; uint2 m = uint2(c + o + 34) % 34u; float h = cell(m, 263u), t = cell(m, 277u);
        float2 r = float2(o) + float2(cell(m, 269u), cell(m, 271u)) - (q - float2(c)); float s = .07 + .36 * t * t * t;
        if (h >= .66) air = max(air, smoothstep(s, s * .72, length(r + z * .25)) * (.2 + .8 * cell(m, 283u)));
    }
    out.write(saturate(float4(big * 4., fine * 4., air, pfbm(uv + w * .10, 5, 5, 281u) * 1.05)), id);
}

// Shadows of individual trees: the sun's azimuth is constant, so for each point of the snow it is enough to
// store the tan of the elevation at which the crown top is seen. Comparing it with the sun's height settles
// the rest.
struct TS { float4 pos [[position]]; float2 q [[center_no_perspective]]; float3 base [[flat]]; float2 dims [[flat]]; float2 w; };
vertex TS treeshadow_vs(uint vid [[vertex_id]], uint iid [[instance_id]], const device float4 *trees [[buffer(0)]], constant float4 *u [[buffer(1)]], constant float &rad [[buffer(2)]]) {
    float4 t = trees[iid]; float2 az = u[1].xy, sd = float2(-az.y, az.x); float H = t.w, R = H * rad, L = min(H / .05, 170.);
    float2 q = float2(vid & 1 ? 1. : -1., vid >> 1); float2 p = t.xz + sd * (q.x * R) - az * (q.y * (L + R) - R);
    TS o; o.q = float2(q.x, q.y * (L + R) - R); o.base = t.xyz; o.dims = float2(H, R); o.w = p; float2 n = ((p - u[0].xy) * u[0].z + .5) * u[0].w; n.y *= u[1].z; o.pos = float4(n.x * 2. - 1., 1. - n.y * 2., 0, 1); return o;
}
fragment float4 treeshadow_fs(TS in [[stage_in]], constant float4 *u [[buffer(1)]], texture2d<float> hn [[texture(0)]], constant float4 &ng [[buffer(2)]]) {
    float2 uv = ((in.w - ng.xy) * ng.z + .5) / float2(hn.get_width(), hn.get_height()); int2 q = clamp(int2(uv * float2(hn.get_width(), hn.get_height())), int2(0), int2(hn.get_width(), hn.get_height()) - 1); float h = hn.read(uint2(q)).r;
    float lat = abs(in.q.x), top = in.base.y + in.dims.x * (1. - lat) * .97, s = max(in.q.y, in.dims.y * .35); return float4((top - h) / s);
}
