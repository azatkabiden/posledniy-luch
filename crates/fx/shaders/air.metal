// Air without a simulation: snowfall, drifting snow, chimney smoke, the fire. Everything is computed in the
// vertex shader from the vertex number.

inline float4 rnd4(uint i, uint salt) { uint a = hu(i * 1597334673u + salt * 3812015801u + 77u), b = hu(a + 11u), c = hu(b + 11u), d = hu(c + 11u); return float4(a, b, c, d) * 2.3283064e-10; }
inline float2 corner(uint vid) { return float2(vid & 1u, (vid >> 1) & 1u) * 2. - 1.; }

struct AirU { float box; float amount; float sway; uint salt; uint count; uint kind; float streak; float _; }; // kind 0 snowfall, 1 drifting snow near the ground; streak: how far the blizzard stretches the flakes

vertex GrainV flake_vs(uint vid [[vertex_id]], constant Frame &f [[buffer(1)]], constant AirU &a [[buffer(2)]], constant FxU &u [[buffer(3)]],
                       texture2d<float> hz [[texture(0)]], texture2d<float> hm [[texture(1)]]) {
    GrainV o = {}; o.pos = DEAD; uint i = vid >> 2; float4 r = rnd4(i, a.salt), r2 = rnd4(i, a.salt + 7u);
    // The field of flakes is pinned to the world and repeats with the period of the box: the camera flies
    // through it, and nothing is simulated.
    float3 c0 = f.eye.xyz + f.fwd.xyz * a.box * .40; float sp = .65 + .7 * r.w; float time = u.wind.w, dt = u.drift_prev.w;
    float3 dr = a.kind ? u.ground.xyz : u.drift.xyz, dp = a.kind ? u.ground.xyz - u.wind.xyz * dt * 2.2 : u.drift_prev.xyz;
    float3 q = fract(r.xyz + (dr * sp - c0) / a.box) - .5; float3 p = c0 + q * a.box; float3 pp = p - (dr - dp) * sp;
    float3 ph = r2.xyz * 6.283, w = 1.1 + 2.3 * r2.yzx; p += a.sway * sin(time * w + ph); pp += a.sway * sin((time - dt) * w + ph);
    float al = 1.;
    if (a.kind) { // saltation: grains hop right above the snow
        float hop = abs(sin(time * (2. + 4. * r2.x) + ph.x)); float y = .015 + r2.w * r2.w * .30 * hop; float g = height_fast(u, hm, p.xz);
        p.y = g + y; pp.y = height_fast(u, hm, pp.xz) + y; q.y = 0.; al = .8 * (1. - r2.w * .6);
    }
    float4 cn = f.view_proj_nj * float4(p, 1); if (cn.w < .3) return o;
    float d = cn.w; float ppm = f.viewport.y * .5 / f.up.w; // pixels per radian
    float rad = (a.kind ? .0020 + .0025 * r.w : .0022 + .0060 * pow(r2.w, 5.)) + .0005 * d;
    // Out of focus away from the plane of the rider, like the lens of the reference.
    float fd = length(f.rider.xyz - f.eye.xyz); float coc = .0085 * ppm * abs(1. / d - 1. / max(fd, 2.));
    float rp = rad / d * ppm, R = max(sqrt(rp * rp + coc * coc), .75);
    half2 m = motion_px(f, cn, pp); float2 st = float2(m) * min(.0035 / max(dt, 1e-4), 1.); float sl = length(st); sl = min(sl * (1. + a.streak * .5), ((a.kind ? 1.3 : .55) + a.streak) * R); float hl = R + sl * .5;
    float spread = rp / R; al *= max(spread * spread, .07 * spread) * (.35 * R / hl + .65 * sqrt(R / hl));
    al *= .82 * (1. - smoothstep(.36, .5, max(abs(q.x), max(abs(q.y), abs(q.z))))) * smoothstep(.8, 2.6, d) * a.amount * (a.kind ? 1. : mix(1.15, .55, smoothstep(6., 34., d) * r.y)); // distant ones are dimmer and vary in brightness
    if (al < .012) return o;
    float2 gh = ghost_px(f, p, m); float back = length(gh); capsule(o, vid, f.view_proj * float4(p, 1), back > .01 ? gh / back : float2(1, 0), hl, R, back, f);
    o.shape = half4(half(r.x * 6.28), half(.45 * smoothstep(2., 4., rp)), half(a.kind ? 0. : mix(.35, 1., smoothstep(.8, 2.6, R))), 0.h);
    float3 e = p - f.eye.xyz; float dist = length(e); float3 rd = e / dist; float s = max(dot(rd, f.sun_dir.xyz), 0.);
    float vis = f.sun_color.r > .01 ? sun_visible(f, u, hz, p) : 0.;
    float tw = pow(.5 + .5 * sin(time * (3. + 9. * r2.x) + ph.y), 10.);
    float s8 = pow(s, 8.); float dusk = smoothstep(.55, .95, f.misc.x);
    float3 col = f.sun_color.rgb * vis * (.12 + .5 * s8 + tw * (.10 + .9 * s8)) + cloud_ambient(f) * mix(1.25, 2.6, dusk) + lamps_volume(f, p) * (.18 + .20 * tw);
    if (f.beam[0].w > 0.) { float4 b = beam_at(f, p); col += BEAM_COLOR * b.w * .30; }
    if (f.air.y > 0.) col *= 1. + .9 * f.air.y; // in a blizzard the flakes are lighter than the haze, or they could not be seen
    o.c = half4(half3(mix(col, fog_color(f, rd), fog_amount(f, rd, dist))), half(al)); return o;
}

struct RibbonV { float4 pos [[position]]; float2 uv, nuv; float z; half4 c; half2 motion; };
// Ribbons of drifting snow: long sheets along the wind, pressed to the snow.
vertex RibbonV ribbon_vs(uint vid [[vertex_id]], constant Frame &f [[buffer(1)]], constant AirU &a [[buffer(2)]], constant FxU &u [[buffer(3)]],
                         texture2d<float> hz [[texture(0)]], texture2d<float> hm [[texture(1)]]) {
    RibbonV o = {}; o.pos = DEAD; uint i = vid >> 2; float4 r = rnd4(i, a.salt), r2 = rnd4(i, a.salt + 5u);
    float3 c0 = f.eye.xyz + f.fwd.xyz * a.box * .42; float sp = .5 + .35 * r.w;
    float2 q = fract(r.xy + (u.ground.xz * sp - c0.xz) / a.box) - .5; float2 c = c0.xz + q * a.box;
    float2 wd = normalize(u.wind.xz + float2(1e-3, 0)); float2 k = corner(vid); float len = mix(3.5, 8., r2.x), hgt = mix(.16, .42, r2.y);
    float2 e2 = c + wd * k.x * len * .5; float g = height_fast(u, hm, e2);
    float3 w = float3(e2.x, g + hgt * (.5 + k.y * .62), e2.y);
    float3 e = w - f.eye.xyz; float dist = length(e); float3 rd = e / dist; float z = dot(e, f.fwd.xyz); if (z < .5) return o;
    float side = 1. - abs(dot(normalize(float2(rd.x, rd.z)), wd));
    float al = a.amount * .42 * smoothstep(.05, .35, side) * smoothstep(2.5, 7., dist) * (1. - smoothstep(.3, .5, max(abs(q.x), abs(q.y))));
    al *= smoothstep(.25, .7, .5 + .5 * sin(u.wind.w * (.35 + .4 * r2.z) + r2.w * 6.28)); if (al < .004) return o;
    o.pos = f.view_proj * float4(w, 1); o.uv = k; o.z = z;
    o.nuv = float2((k.x * len * .5) * .16 - u.wind.w * .35 + r.z * 9., k.y * .5 * hgt * 1.1 + r.w * 5.);
    float vis = sun_visible(f, u, hz, w);
    float3 col = f.sun_color.rgb * vis * sun_phase(f, rd) + cloud_ambient(f) * 1.25 + lamps_volume(f, w) * .2;
    o.c = half4(half3(mix(col, fog_color(f, rd), fog_amount(f, rd, dist))), half(al));
    o.motion = motion_px(f, f.view_proj_nj * float4(w, 1), w - float3(wd.x, 0, wd.y) * length(u.wind.xz) * 1.1 * u.drift_prev.w); return o;
}
fragment Out ribbon_fs(RibbonV v [[stage_in]], Geo g, texture2d<half> N [[texture(2)]]) {
    half4 n = N.sample(rep, v.nuv); half2 u = half2(v.uv);
    half y = u.y * .5h + .5h; half body = (1.h - u.x * u.x) * smoothstep(0.h, .25h, y) * (1.h - y) * (1.h - y) * 2.2h;
    half a = body * smoothstep(.38h, .85h, n.r * .55h + n.g * .5h + n.a * .18h) * v.c.a;
    a *= g.ld > 0. ? half(saturate((g.ld - v.z) * 1.6 + .25)) : 1.h; if (a < .003h) discard_fragment();
    Out o; o.color = half4(v.c.rgb * a, a); o.motion = half4(v.motion * a, 0, a); return o;
}

constant uint SMOKE_PUFFS = 26;
vertex DustV smoke_vs(uint vid [[vertex_id]], constant Frame &f [[buffer(1)]], constant FxU &u [[buffer(3)]], constant float4 *src [[buffer(2)]], texture2d<float> hz [[texture(0)]]) {
    DustV o = {}; o.pos = DEAD; uint i = vid >> 2, ch = i / SMOKE_PUFFS, k = i % SMOKE_PUFFS; float3 b = src[ch].xyz; float hsh = src[ch].w;
    float T = 15. + 4. * hsh; float cyc = u.wind.w / T + float(k) / float(SMOKE_PUFFS) + hsh; float t = fract(cyc); float4 r = rnd4(uint(floor(cyc)) * 61u + i, 5u);
    float y = 12. * pow(t, 1.12); float2 wd = u.wind.xz + float2(.35, .15);
    // The column leans more and more, and the gusts run up it in a wave.
    float2 wn = normalize(wd), lean = wd / (1. + .12 * length(wd)) * (.030 * y * y) + float2(-wn.y, wn.x) * .11 * y * sin(y * .42 - u.wind.w * .34 + hsh * 6.28) + wn * .09 * y * sin(y * .27 - u.wind.w * .21 + hsh * 4.);
    float R = (.22 + .19 * y) * (.85 + .5 * r.x);
    float3 c = b + float3(lean.x + .22 * sin(y * 1.1 + hsh * 6.) * min(1., y), y, lean.y + .18 * sin(y * .8 + hsh * 9.) * min(1., y));
    c.xz += (r.yz - .5) * .35 * R;
    float3 e = c - f.eye.xyz; float dist = length(e), z = dot(e, f.fwd.xyz); if (z < 1. || dist > 420.) return o; float3 rd = e / dist;
    float al = .46 * smoothstep(0., .02, t) * pow(1. - t, 1.3) * smoothstep(1.5, 5., z) * (1. - smoothstep(280., 420., dist)); if (al < .004) return o;
    float3 sx = normalize(cross(rd, f.up.xyz)), sy = cross(sx, rd); float an = r.w * 6.283 + (r.x - .5) * t * 4.; float2 ax = float2(cos(an), sin(an)); float2 q = corner(vid);
    float2 l = ax * q.x + float2(-ax.y, ax.x) * q.y; float3 w = c + (sx * l.x + sy * l.y) * R * 1.5; o.pos = f.view_proj * float4(w, 1);
    uint tile = uint(r.y * 15.99); float2 tuv = q * .5 + .5; tuv.y = 1. - tuv.y; o.uv = (float2(tile & 3u, tile >> 2) + clamp(tuv, .01, .99)) / 4.;
    o.duv = l * R * .22 + float2(r.z * 7., r.x * 3. + t); o.z = z; o.soft = .8 / R; o.erode = half(.1 + .75 * t);
    float3 L = f.sun_dir.xyz; float3 ls = float3(dot(L, sx), dot(L, sy), dot(L, -rd)); float3 ww = float3(dot(ls.xy, ax), dot(ls.xy, float2(-ax.y, ax.x)), -ls.z); ww *= abs(ww);
    o.wx = half3(max(ww, 0.)); o.wy = half3(max(-ww, 0.));
    float vis = f.sun_color.r > .01 ? sun_visible(f, u, hz, c) : 0.;
    o.sun = half3(f.sun_color.rgb * sun_phase(f, rd) * vis * 1.25);
    // From below the smoke is lit by windows and lanterns, higher up it goes into the colour of dusk.
    float3 warm = float3(1., .52, .22) * f.misc.w * (.90 * exp(-y * .50) + .16 * exp(-y * .16));
    float3 am = cloud_ambient(f) * mix(1.3, 2.1, smoothstep(.55, .95, f.misc.x)); am = mix(am, float3(dot(am, float3(.3, .5, .2))) * float3(1.06, .98, .96), .55); /* the smoke is blue-grey, not blue */
    o.amb = half4(half3(am + warm * .5), half(al)); o.ambdn = half3(am * .4 + warm * 3.);
    o.fog = half(fog_amount(f, rd, dist)); o.haze = half3(fog_color(f, rd)); o.motion = motion_px(f, f.view_proj_nj * float4(w, 1), w - float3(wd.x * .3, .75, wd.y * .3) * u.drift_prev.w); return o;
}

struct FireV { float4 pos [[position]]; float2 uv, nuv; float z; half4 c; float kind; };
// The fire: tongues of flame and a halo of heat. src: xyz the base, w the seed.
constant uint FLAMES = 10; // src.w size; negative: only a flash of light of this strength
vertex FireV fire_vs(uint vid [[vertex_id]], constant Frame &f [[buffer(1)]], constant FxU &u [[buffer(3)]], constant float4 *src [[buffer(2)]]) {
    FireV o = {}; o.pos = DEAD; uint i = vid >> 2, ch = i / FLAMES, k = i % FLAMES; float3 b = src[ch].xyz; float time = u.wind.w; float4 r = rnd4(k, 3u + ch);
    float2 q = corner(vid); float3 rt = normalize(cross(f.fwd.xyz, float3(0, 1, 0))); float fl = .85 + .15 * sin(time * 9.3 + ch * 2.) * sin(time * 5.7) + .10 * sin(time * 23.);
    float S = abs(src[ch].w); if (src[ch].w < 0. && k > 0u) return o;
    if (k == 0u) { // heat in the air
        if (src[ch].w < 0.) { fl = S * 2.2; S = .55 + .5 * (1. - S); }
        float3 c = b + float3(0, .45 * S, 0), w = c + (rt * q.x + f.up.xyz * q.y) * 2.6 * S; o.pos = f.view_proj * float4(w, 1); o.uv = q; o.z = dot(c - f.eye.xyz, f.fwd.xyz);
        o.c = half4(half3(float3(1., .40, .11) * .34 * fl), 0); o.kind = 0.; if (o.z < .4) o.pos = DEAD; return o; }
    float an = float(k) * 2.399, ra = .24 * sqrt(float(k - 1u) / float(FLAMES - 1u)); float hgt = mix(.60, 1.20, r.x) * (1. - ra * 1.9) * (.9 + .16 * sin(time * (4. + 5. * r.y) + r.z * 6.)); float wdt = mix(.20, .33, r.y) * S; hgt *= S; ra *= S;
    float3 c = b + float3(cos(an) * ra, .02, sin(an) * ra); float2 lean = u.wind.xz * .035;
    float h01 = q.y * .5 + .5; float3 w = c + rt * q.x * wdt + float3(lean.x * h01 * h01, h01 * hgt, lean.y * h01 * h01); o.pos = f.view_proj * float4(w, 1); o.z = dot(w - f.eye.xyz, f.fwd.xyz); if (o.z < .3) o.pos = DEAD;
    o.uv = float2(q.x, h01); o.nuv = float2(q.x * .11 + r.z * 4., h01 * hgt * .20 - time * (.42 + .16 * r.w) + r.w); o.c = half4(half3(1.) * half(fl), 1); o.kind = 1.; return o;
}
fragment Out fire_fs(FireV v [[stage_in]], Geo g, texture2d<half> N [[texture(2)]]) {
    Out o; o.motion = 0.h; half soft = g.ld > 0. ? half(saturate((g.ld - v.z) * 3. + .5)) : 1.h;
    if (v.kind < .5) { half r2 = half(dot(v.uv, v.uv)); half s = saturate(1.h - r2); s = s * s * s * .35h + pow(s, 14.h) * .65h; if (g.ld > 0.) s *= half(saturate((g.ld - v.z) * .5 + .8)); o.color = half4(v.c.rgb * s, 0); return o; }
    half h = half(v.uv.y); half4 n = N.sample(rep, v.nuv); half4 n2 = N.sample(rep, v.nuv * float2(2.3, 1.6) + float2(.37, 0));
    half x = half(v.uv.x) + ((n.r - .5h) * 1.9h + (n2.g - .5h) * .8h) * smoothstep(0.h, .6h, h);
    half w = 1.55h * pow(h + .03h, .38h) * pow(max(1.h - h, 0.h), .95h); // a drop: narrow base, belly low down, sharp top
    half d = 1.h - abs(x) / max(w, .02h); d = d * 1.15h - (n2.r - .30h) * (.4h + 1.3h * h); d = saturate(d) * smoothstep(0.h, .07h, h) * soft;
    if (d < .01h) discard_fragment();
    // Colour by "temperature": yellow-white in the middle, orange at the edges, dark red at the tips.
    half t = d * (1.15h - .55h * h); half3 c = half3(1.55h, .30h, .025h) * smoothstep(.02h, .40h, t) + half3(1.7h, .95h, .14h) * smoothstep(.35h, 1.0h, t);
    half a = smoothstep(0.h, .35h, d); o.color = half4(c * a * v.c.r, a * .60h); o.motion = half4(0, 0, 0, a * .60h); return o;
}
constant uint SPARKS = 36;
inline float3 spark_at(float time, float T, float off, uint k, uint salt, float3 base, float S, float3 wind, thread float &t, thread float4 &r) {
    float cyc = time / T + off; t = fract(cyc); r = rnd4(uint(floor(cyc)) * 97u + k, 41u + salt); float s = t * T, an = r.x * 6.283;
    float3 p = base + (float3(cos(an), 0, sin(an)) * .16 * r.y + float3(0, .25, 0)) * S; p.y += s * (.9 + 1.3 * r.z) * (1. - .12 * s); float sw = .06 + .16 * s;
    p.x += sin(s * (3. + 4. * r.w) + r.x * 9.) * sw + wind.x * .10 * s * s; p.z += cos(s * (2.6 + 4. * r.y) + r.z * 9.) * sw + wind.z * .10 * s * s; return p;
}
vertex GrainV spark_vs(uint vid [[vertex_id]], constant Frame &f [[buffer(1)]], constant FxU &u [[buffer(3)]], constant float4 *src [[buffer(2)]]) {
    GrainV o = {}; o.pos = DEAD; uint i = vid >> 2, ch = i / SPARKS, k = i % SPARKS; float S = src[ch].w; if (S <= 0. || float(k) > S * 40.) return o; float4 h = rnd4(k, 31u + ch); float T = 1.1 + 1.9 * h.x;
    float t, t0; float4 r, r0; float dt = u.drift_prev.w; float3 p = spark_at(u.wind.w, T, h.y, k, ch, src[ch].xyz, S, u.wind.xyz, t, r), pp = spark_at(u.wind.w - dt, T, h.y, k, ch, src[ch].xyz, S, u.wind.xyz, t0, r0); if (t0 > t) pp = p; if (r.w > .72) return o;
    float4 cn = f.view_proj_nj * float4(p, 1); if (cn.w < .3) return o; float ppm = f.viewport.y * .5 / f.up.w; float rp = (.0035 + .004 * r.x) * (1. - .6 * t) / cn.w * ppm, R = max(rp, .7);
    half2 m = motion_px(f, cn, pp); float2 st = float2(m) * min(.010 / max(dt, 1e-4), 1.2); float sl = length(st), hl = R + sl * .5; float al = min(1., rp * rp / (R * R)) * R / hl;
    float2 gh = ghost_px(f, p, m); float back = length(gh); capsule(o, vid, f.view_proj * float4(p, 1), back > .01 ? gh / back : float2(1, 0), hl, R, back, f);
    float fl = .6 + .4 * sin(u.wind.w * (20. + 30. * r.y) + r.z * 6.); o.c = half4(half3(mix(float3(14., 6.5, 1.8), float3(7., 1.3, .15), t) * fl), half(al * (1. - t * t))); return o;
}
