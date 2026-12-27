// Sun rays and hollow fog: a volume grid along the view frustum.
inline float3 cell_pos(constant Frame &f, constant Scene &s, float3 g, thread float3 &rd, thread float &z) {
    float2 q = (g.xy * 2. - 1.) * float2(1, -1); z = s.volume.x * exp(g.z * s.volume.z);
    float3 d = f.fwd.xyz + f.right.xyz * (q.x * f.right.w) + f.up.xyz * (q.y * f.up.w); rd = normalize(d); return f.eye.xyz + d * z;
}
kernel void vol_scatter(uint3 id [[thread_position_in_grid]], constant Frame &f [[buffer(1)]], constant Scene &s [[buffer(2)]], texture3d<float, access::write> out [[texture(0)]], texture3d<float> hist [[texture(1)]],
    depth2d_array<float> sm [[texture(2)]], texture2d<float> hollow [[texture(3)]], texture2d<float> noise [[texture(4)]], texture2d<float> bn [[texture(5)]]) {
    float3 sz = s.vol_size.xyz; float j = blue(bn, float2(id.xy + id.z * uint2(17, 31)), f.jitter.z); float3 rd; float z;
    float3 p = cell_pos(f, s, (float3(id) + float3(.5, .5, j)) / sz, rd, z);
    float4 hm = hollow.sample(s_cl0, grid_uv(s.near_grid, s.near_size, p.xz)); // r snow height, g hollow
    float above = p.y - hm.r, dens = 0.;
    float shafts = f.sun_color.w * exp(-max(above, 0.) * .050); // the same fog both glows and dims: otherwise a milky haze builds up near the sun
    if (hm.g > .01 && above < 14.) { float n = noise.sample(s_rep0, p.xz * .012 + f.eye.w * float2(.0011, .0007), level(0)).r; dens = s.extra.z * hm.g * smoothstep(.25, .75, n) * exp(-max(above, 0.) * .30); }
    float mu = dot(rd, f.sun_dir.xyz); const float g = .58; float ph = (1. - g * g) / (12.566371 * pow(1. + g * g - 2. * g * mu, 1.5));
    float vis = 0.;
    if (f.sun_color.r > .01 && above > -1.) {
        vis = 1.;
        for (int c = (z < 14. ? 0 : 1); c < 3; c++) { float3 q = (f.shadow[c] * float4(p, 1)).xyz; float2 e = abs(q.xy - .5); if (max(e.x, e.y) < .49) { vis = sm.sample_compare(s_cmp, q.xy, c, q.z); break; } }
    }
    ph = min(ph, .24) * 1.25 + .012; float3 amb = f.fog.rgb * .75 + sky_irr(s, float3(0, 1, 0)) * .35;
    float3 L = f.sun_color.rgb * vis * (ph * shafts + dens * (ph * .35 + .045)) + dens * amb + shafts * amb * .22;
    float4 r = float4(L, dens + shafts);
    // Temporal accumulation: each cell remembers past jitters.
    float3 rc; float zc; float3 pc = cell_pos(f, s, (float3(id) + .5) / sz, rc, zc); float4 q = f.prev_view_proj_nj * float4(pc, 1);
    float2 uv = q.xy / q.w * float2(.5, -.5) + .5; float w = log(max(q.w, 1e-3) / s.volume.x) / s.volume.z;
    if (s.vol_size.w > 0. && all(uv > 0.) && all(uv < 1.) && w > 0. && w < 1.) r = mix(hist.sample(s_cl0, float3(uv, w)), r, .10);
    out.write(r, id);
}
kernel void vol_integrate(uint2 id [[thread_position_in_grid]], constant Frame &f [[buffer(1)]], constant Scene &s [[buffer(2)]], texture3d<float> in [[texture(0)]], texture3d<float, access::write> out [[texture(1)]]) {
    uint n = in.get_depth(); float3 acc = 0.; float tr = 1.; float2 q = ((float2(id) + .5) / s.vol_size.xy * 2. - 1.); float len = length(float3(q.x * f.right.w, q.y * f.up.w, 1.)), za = s.volume.x;
    for (uint k = 0; k < n; k++) {
        float zb = s.volume.x * exp(float(k + 1) / float(n) * s.volume.z), ds = (zb - (k == 0 ? 0. : za)) * len; za = zb; float4 v = in.read(uint3(id, k));
        float a = exp(-v.a * ds); acc += v.rgb * tr * (v.a > 1e-5 ? (1. - a) / v.a : ds); tr *= a; out.write(float4(acc, tr), uint3(id, k));
    }
}
