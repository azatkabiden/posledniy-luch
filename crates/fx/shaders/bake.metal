// One-time preparation of textures at launch.

inline float vnoise3(float3 p, int per) {
    int3 i = int3(floor(p)); float3 f = fract(p); f = f * f * (3. - 2. * f);
    float r[8];
    for (int k = 0; k < 8; k++) { int3 c = ((i + int3(k & 1, (k >> 1) & 1, k >> 2)) % per + per) % per; r[k] = hash31(float3(c) + .5); }
    return mix(mix(mix(r[0], r[1], f.x), mix(r[2], r[3], f.x), f.y), mix(mix(r[4], r[5], f.x), mix(r[6], r[7], f.x), f.y), f.z);
}
// The octaves are rotated relative to each other: otherwise the puffs come out square, along the axes of the
// noise lattice.
constant float3x3 TURN = float3x3(float3(.00, .80, .60), float3(-.80, .36, -.48), float3(-.60, -.48, .64));
inline float bfbm3(float3 p, int oct) { float s = 0., a = .5; for (int i = 0; i < oct; i++) { p = TURN * p; s += a * vnoise3(p + 300., 1024); p = p * 2.03 + 11.7; a *= .5; } return s; }

constant int PUFF_GRID = 4;
constant int PUFF_RES = 64;

// Density of 16 puffs: 64³ each, stacked along z.
kernel void bake_puff(uint3 gid [[thread_position_in_grid]], texture3d<float, access::write> o [[texture(0)]]) {
    int k = int(gid.z) / PUFF_RES; float3 v = (float3(float2(gid.xy), float(int(gid.z) % PUFF_RES)) + .5) / float(PUFF_RES) * 1.8 - .9;
    float3 s = float3(k * 13.1 + 40., k * 7.7 + 80., k * 3.3 + 20.);
    // A swirled base plus feathery fine octaves: the puff tears into fibres, not into balls.
    float3 w = v + .42 * (float3(bfbm3(v * 1.7 + s, 3), bfbm3(v * 1.7 + s.yzx + 9., 3), bfbm3(v * 1.7 + s.zxy + 21., 3)) - .44);
    float big = bfbm3(w * 2.3 + s * 1.3, 3), fine = bfbm3(w * 7.5 + s * 2.1, 4);
    float r = length(v * float3(1., 1.08, 1.));
    float body = .92 - r * 1.18 + (big - .44) * 2.3;
    float d = smoothstep(0., .95, body) * saturate(.15 + 2.1 * (fine - .27));
    d *= smoothstep(.90, .55, r) * 1.3;
    o.write(float4(d), gid);
}
constexpr sampler vol(filter::linear, address::clamp_to_zero);
// Light through a puff from six sides: a.rgb = from the left (+x), above (+y), behind; b.rgb = from the right
// (-x), below (-y), in front; a.a is density.
inline float puff_at(texture3d<float> vd, float3 q, int k) { // q in [0,1]³
    if (any(q <= .5 / 64.) || any(q >= 1. - .5 / 64.)) return 0.;
    return vd.sample(vol, float3(q.xy, (float(k) + clamp(q.z, .008, .992)) / 16.)).r;
}
kernel void bake_light(uint2 gid [[thread_position_in_grid]], texture3d<float> vd [[texture(0)]],
                       texture2d<float, access::write> oa [[texture(1)]], texture2d<float, access::write> ob [[texture(2)]]) {
    int tile = int(oa.get_width()) / PUFF_GRID; int2 c = int2(gid) / tile; int k = c.y * PUFF_GRID + c.x;
    float2 uv = (float2(int2(gid) % tile) + .5) / float(tile); uv.y = 1. - uv.y;
    const int N = 40, M = 9; float T = 1.; float3 A = 0., B = 0.; float od = 0., wsum = 0.;
    float3 dirs[6] = { float3(1, 0, 0), float3(0, 1, 0), float3(0, 0, -1), float3(-1, 0, 0), float3(0, -1, 0), float3(0, 0, 1) };
    for (int i = 0; i < N; i++) {
        float3 q = float3(uv, 1. - (float(i) + .5) / float(N)); // z = 1 towards the viewer
        float d = puff_at(vd, q, k); if (d < .002) continue;
        float a = 1. - exp(-d * 7.5 / float(N) * 2.); od += d / float(N);
        float L[6];
        for (int j = 0; j < 6; j++) { float s = 0.; for (int m = 0; m < M; m++) s += puff_at(vd, q + dirs[j] * (float(m) + .6) * .055, k); 
            // Two exponentials: multiple scattering in the snow keeps the shadows from going black.
            s *= .055 * 7.5; L[j] = .62 * exp(-s) + .38 * exp(-s * .28); }
        A += T * a * float3(L[0], L[1], L[2]); B += T * a * float3(L[3], L[4], L[5]); wsum += T * a; T *= 1. - a;
    }
    float iw = 1. / max(wsum, 1e-3);
    oa.write(float4(A * iw, saturate(od * 2.6)), gid); ob.write(float4(B * iw, 1. - T), gid);
}
// Seamless swirling noise (the curl of a vector potential), 32³.
inline float pot(float3 g, int c) { float3 p = g / 32. * 4. + float(c) * 64.; return vnoise3(p + 512., 4) + .5 * vnoise3(p * 2. + 512., 8); }
kernel void bake_curl(uint3 gid [[thread_position_in_grid]], texture3d<float, access::write> o [[texture(0)]]) {
    float3 g = float3(gid); const float e = 1.; float3 x = float3(e, 0, 0), y = float3(0, e, 0), z = float3(0, 0, e);
    float3 v = float3(pot(g + y, 2) - pot(g - y, 2) - pot(g + z, 1) + pot(g - z, 1),
                      pot(g + z, 0) - pot(g - z, 0) - pot(g + x, 2) + pot(g - x, 2),
                      pot(g + x, 1) - pot(g - x, 1) - pot(g + y, 0) + pot(g - y, 0));
    o.write(float4(v * 1.6, 0), gid);
}
// Seamless 2D noise: r coarse, g medium, b fine, a feathery (ridges).
inline float tile_fbm(float2 s, int per, float z) { float r = 0., a = .5; for (int i = 0; i < 4; i++) { r += a * vnoise3(float3(s * float(per), z + .5), per); per *= 2; a *= .5; } return r / .9375; }
kernel void bake_noise(uint2 gid [[thread_position_in_grid]], texture2d<float, access::write> o [[texture(0)]]) {
    float2 uv = (float2(gid) + .5) / float(o.get_width());
    float r = tile_fbm(uv, 4, 3.), g = tile_fbm(uv, 8, 19.), b = tile_fbm(uv, 24, 37.), w = tile_fbm(uv, 6, 51.);
    o.write(float4(r, g, b, 1. - abs(w * 2. - 1.) * 1.6), gid);
}
