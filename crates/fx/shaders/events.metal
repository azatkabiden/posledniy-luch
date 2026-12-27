// Level events: avalanche, fireworks, streaks of speed.

// ---- avalanche ----
// The cloud is drawn into its own reduced picture (colour and depth) and then laid over the frame with the
// depth of the scene in mind: soft snow does not need full resolution, and in it hundreds of large
// translucent puffs would not fit into the budget.
struct AvU {
    float4 front;  // middle of the front on the snow, w integer part of the puff counter
    float4 dir;    // heading (horizontal, unit length), w speed
    float4 size;   // half width, height, density 0..1, fractional part of the counter
    float4 view;   // x 1 = draw from old to new, y veil 0..1, z share of the picture in x, w in y
    float4 clock;  // x distance covered, y time, z number of puffs, w how far it has buried us (0..1)
    float4 more;   // x the edges run ahead 0..1, y length of the tail 0..1, z strength of the shadow ahead, w how far the crack has opened 0..1
    float4 crack;  // middle of the crack, w whether it is visible
    float4 slab;   // where the slab went (xz), half width, how far it has come
    float4 rock;   // rock map: origin xz, 1/step; w how far the camera is inside the cloud
};
struct AvV { float4 pos [[position]]; float2 uv, duv, duv2; float z; half4 amb; half3 ambdn, sun, wx, wy, haze; half fog, erode; };
struct AvOut { half4 color [[color(0)]]; float4 depth [[color(1)]]; };

inline float av_noise(float2 p) { return noise2(p) * .65 + noise2(p * 2.3 + 7.) * .35; }
// How far the tongues at the edges break ahead, m: the middle, where the rider is, stays clear.
inline float av_arm(constant AvU &a, float lat) {
    float s = abs(lat); if (a.more.x < .01) return 0.; float n = av_noise(float2(lat > 0. ? 3. : 17., a.clock.y * .55));
    return a.more.x * smoothstep(.30, .50, s) * (1. - smoothstep(.62, .98, s)) * (24. + 26. * n);
}
// Afterglow: warm light from the side of the sunset and slightly from above, even when the sun is already
// down.
inline float3 glow_dir(constant Frame &f) { return normalize(float3(f.sun_dir.x, .30, f.sun_dir.z)); }
inline float3 glow_color(constant Frame &f) { return f.horizon.rgb * .62 + f.glow.rgb * .55 + f.sun_color.rgb * .16; }

vertex AvV avalanche_vs(uint vid [[vertex_id]], constant Frame &f [[buffer(1)]], constant AvU &a [[buffer(2)]], constant FxU &u [[buffer(3)]], texture2d<float> hm [[texture(1)]]) {
    AvV o = {}; o.pos = DEAD; int N = int(a.clock.z), j = int(vid >> 2); int k = a.view.x > .5 ? N - 1 - j : j; // order of birth = order by depth
    float t = (float(k) + a.size.w) / float(N); uint id = uint(int(a.front.w) - k); float4 r = rnd4(id, 71u), q2 = rnd4(id, 72u); float H = a.size.y, W = a.size.x;
    float lat = r.x * 2. - 1.; lat = sign(lat) * pow(abs(lat), .92); float3 fw = a.dir.xyz, side = float3(fw.z, 0, -fw.x);
    // The front advances in tongues: some break ahead, the edges lag behind.
    float lobe = av_noise(float2(lat * 3.1 + a.clock.x * .012, a.clock.y * .25)); float arm = av_arm(a, lat); float ahead = (lobe - .5) * 11. - lat * lat * 9. * (1. - a.more.x) + arm;
    float top = (1. - .35 * saturate(arm / 30.)) * H * (.20 + .80 * smoothstep(0., .42, t)) * (.62 + .62 * av_noise(float2(lat * 4.3 + 20., a.clock.x * .02 + t * 2.))) * (1. - .5 * lat * lat * lat * lat);
    bool burst = q2.w > .86; // a puff that has broken out above the edge
    float v = burst ? .85 + .45 * smoothstep(.1, .6, t) : pow(r.y, .75); float back = 3. - 30. * a.more.y * pow(t, 1.15) - arm * .35 * t + (burst ? 2.5 : 0.);
    float R = H * (.105 + .24 * t + .07 * r.z) * (burst ? .75 : 1.) + .5;
    float3 c = a.front.xyz + side * (lat * W) + fw * (back + ahead); float g = height_fast(u, hm, c.xz); c.y = g + max(top * v - R * .25, R * .35) + .6 * sin(a.clock.y * (.8 + r.w) + r.z * 6.);
    float3 e = c - f.eye.xyz; float dist = length(e), z = dot(e, f.fwd.xyz); if (z < .8) return o; float3 rd = e / dist;
    float al = a.size.z * smoothstep(0., .06, t) * (1. - smoothstep(.62, 1., t)) * smoothstep(1.5, 9., z) * (burst ? .75 : 1.); if (al < .01) return o;
    float3 sx = normalize(cross(rd, f.up.xyz)), sy = cross(sx, rd); float an = r.w * 6.283 + (q2.x - .5) * t * 5.; float2 ax = float2(cos(an), sin(an)), q = corner(vid);
    float2 l = ax * q.x + float2(-ax.y, ax.x) * q.y; float3 w = c + (sx * l.x + sy * l.y * .92) * R * 1.55; o.pos = f.view_proj_nj * float4(w, 1); o.pos.z = 0.;
    uint tile = uint(q2.y * 15.99); float2 tuv = q * .5 + .5; tuv.y = 1. - tuv.y; o.uv = (float2(tile & 3u, tile >> 2) + clamp(tuv, .012, .988)) / 4.;
    o.duv = l * R * .085 + float2(r.z * 7., r.x * 5. - t * .5); o.duv2 = l * R * .31 + float2(r.y * 3., r.w * 5. - t * 1.6); o.z = z; o.erode = half(.16 + .70 * t);
    float3 L = glow_dir(f); float3 ls = float3(dot(L, sx), dot(L, sy), dot(L, -rd)); float3 ww = float3(dot(ls.xy, ax), dot(ls.xy, float2(-ax.y, ax.x)), -ls.z); ww *= abs(ww); o.wx = half3(max(ww, 0.)); o.wy = half3(max(-ww, 0.));
    // The deeper in the wall and the lower, the darker and bluer: the core is dense, and light reaches only
    // the edge.
    float lift = saturate((c.y - g) / max(top, .1)); float open = mix(.05, 1., smoothstep(.10, 1.05, lift)) * mix(.40, 1.15, q2.z) * mix(1.15, .75, smoothstep(.0, .5, t)); float rim = pow(max(dot(rd, L), 0.), 4.);
    o.sun = half3(glow_color(f) * (.80 + 2.4 * rim) * open);
    float3 am = cloud_ambient(f); o.amb = half4(half3(am * mix(float3(.34, .40, .52), float3(1.02, 1.0, 1.0), lift) * mix(.62, 1., open)), half(al)); o.ambdn = half3(f.zenith.rgb * .9 + am * .30);
    o.fog = half(fog_amount(f, rd, dist)); o.haze = half3(fog_color(f, rd)); return o;
}
fragment AvOut avalanche_fs(AvV v [[stage_in]], texture2d<half> A [[texture(0)]], texture2d<half> B [[texture(1)]], texture2d<half> N [[texture(2)]]) {
    constexpr sampler sm(filter::linear, mip_filter::linear, address::clamp_to_edge);
    half4 a = A.sample(sm, v.uv); half4 n = N.sample(rep, v.duv), m = N.sample(rep, v.duv2);
    // Curls: the large shape comes from the atlas, and two octaves of noise tear its edge.
    half d = a.a * (.45h + .85h * n.g + .55h * m.b); d = saturate((d - v.erode * .52h) / (1.h - v.erode * .52h)); half al = (1.h - exp(-d * 6.5h)) * v.amb.a * smoothstep(0.h, .08h, a.a); if (al < .004h) discard_fragment();
    half3 b = B.sample(sm, v.uv).rgb; half sun = dot(a.rgb, v.wx) + dot(b, v.wy); half crease = smoothstep(.28h, .72h, n.g * .6h + m.b * .5h) * smoothstep(.0h, .75h, a.a);
    half3 c = (v.sun * sun * 1.5h + v.amb.rgb * (.40h + .80h * a.g)) * half3(mix(half3(.42h, .50h, .68h), half3(1.h), crease)) + v.ambdn * b.g * .42h; c = mix(c, v.haze, v.fog);
    AvOut o; o.color = half4(c * al, al); o.depth = float4(v.z * float(al), 0, 0, float(al)); return o;
}

struct FullV { float4 pos [[position]]; float2 ndc; };
vertex FullV over_vs(uint vid [[vertex_id]]) { FullV o; o.ndc = float2(vid == 1 ? 3. : -1., vid == 2 ? 3. : -1.); o.pos = float4(o.ndc, 1, 1); return o; }
fragment Out over_fs(FullV v [[stage_in]], constant Frame &f [[buffer(1)]], constant AvU &a [[buffer(2)]], constant FxU &u [[buffer(3)]], Geo g, texture2d<float> C [[texture(3)]], texture2d<float> D [[texture(4)]], texture2d<half> N [[texture(2)]], texture2d<float> K [[texture(5)]]) {
    float2 uv = v.ndc * float2(.5, -.5) + .5; float3 ray = f.fwd.xyz + f.right.xyz * v.ndc.x * f.right.w + f.up.xyz * v.ndc.y * f.up.w; Out o; o.color = 0.h; o.motion = 0.h;
    if (a.clock.z > 0. && g.ld > 0. && g.ld < 260.) {
        float3 p = f.eye.xyz + ray * g.ld; float3 fw = normalize(float3(a.dir.x, 0., a.dir.z)), sd = float3(fw.z, 0., -fw.x); float3 q = p - a.front.xyz; float along = dot(q, fw), lat = dot(q, sd) / a.size.x;
        // The shadow of the wall rolls over the snow ahead of it.
        float edge = along - av_arm(a, lat) * .8 - (av_noise(float2(lat * 3.1 + a.clock.x * .012, a.clock.y * .25)) - .5) * 14.; float sh = a.more.z * smoothstep(26., 2., edge) * (1. - smoothstep(.75, 1.15, abs(lat))) * smoothstep(-40., -20., along) * saturate(1. - (p.y - a.front.y - a.size.y) * .2);
        half4 dark = half4(half3(f.zenith.rgb * .9 + cloud_ambient(f) * float3(.10, .13, .20)) * half(sh), half(sh)); o.color = dark;
        if (a.crack.w > .01) { // the slab: a ragged step at the fracture, a bare bed below it, and lower still the creeping and cracking plates
            float2 d = a.slab.xy, r = p.xz - a.crack.xz; float x = dot(r, float2(d.y, -d.x)), y = dot(r, d), ran = a.slab.w, W = a.slab.z * a.more.w; float px = g.ld * f.up.w * 2. / f.viewport.y;
            // The fracture is always an arc: its middle is higher, its ends bend down the slope.
            float zig = x * x / (a.slab.z * 2.6) + (noise2(float2(x * .14, 3.)) - .5) * 5. + (noise2(float2(x * .6, 9.)) - .5) * 2.6; float v = y - zig, in = 1. - smoothstep(W * .90, W, abs(x) + (noise2(float2(v * .25, 5.)) - .5) * 5.);
            float open = max(.8 + 1.8 * a.more.w + .22 * min(ran, 10.), px * 3.4) * smoothstep(0., .25, 1. - abs(x) / max(W, .1)) * (.65 + .7 * noise2(float2(x * .5, 21.))); // from afar no thinner than a few pixels
            float line = in * smoothstep(-px, 0., v) * (1. - smoothstep(open, open + px, v));
            float bed = in * step(0., v) * (1. - smoothstep(ran + open - 1., ran + open, v)) * (.34 + .22 * noise2(float2(x * .9, v * .07)));
            float t = v - ran - open, L = 9. + 24. * smoothstep(.1, 2.2, a.clock.y); float2 b = float2(x * .17, t * .21) + (noise2(float2(x, t) * .12) - .5) * 1.4; b.x += .5 * fmod(abs(floor(b.y)), 2.); float2 q2 = abs(fract(b) - .5);
            float gap = max(px * 1.9, .35 + .05 * min(ran, 14.)); float seam = max(smoothstep(.5 - gap * .17 - .03, .5, q2.x), smoothstep(.5 - gap * .21 - .03, .5, q2.y)); float tilt = hash21(floor(b)) * smoothstep(0., 6., ran);
            float slabs = in * step(0., t) * (1. - smoothstep(L * .55, L, t)) * max(seam * .90, tilt * .42) * smoothstep(.1, .9, a.clock.y);
            float bare = K.sample(lin, ((p.xz - a.rock.xy) * a.rock.z + .5) / float2(K.get_width(), K.get_height())).r;
            float k = a.crack.w * saturate(1. - abs(p.y - a.crack.y) / 90.) * (1. - .85 * smoothstep(.35, .65, bare)) * max(line * .90, max(bed, slabs)); half4 m = half4(half3(mix(f.zenith.rgb * .55 + f.amb_up.rgb * .10, f.zenith.rgb * .42, line)) * half(k), half(k)); o.color = m + o.color * (1.h - m.a);
        }
    }
    float4 c = C.sample(lin, uv * a.view.zw);
    if (a.clock.z > 0. && c.a > .004) {
        float z = D.sample(lin, uv * a.view.zw).r / c.a; float k = g.ld > 0. ? saturate((g.ld - z) / (1.6 + .20 * z) + .9) : 1.;
        k = max(k, smoothstep(.45, .90, a.rock.w) * smoothstep(9., 20., g.ld)); c *= k; // the camera is inside the cloud: a distant crest no longer cuts it with its edge
        float3 p = f.eye.xyz + ray * z; half2 m = motion_px(f, f.view_proj_nj * float4(p, 1), p - a.dir.xyz * a.dir.w * .55 * u.drift_prev.w); o.color = half4(c) + o.color * half(1. - c.a); o.motion = half4(m * half(c.a), 0, half(c.a));
    }
    float w = a.view.y;
    if (w > .004) { // the veil right before the eyes: at the edges first, buried means everywhere
        float r2 = dot(v.ndc * float2(.85, 1.), v.ndc * float2(.85, 1.)); float2 q = v.ndc * float2(1.6, 1.) / (1. + .35 * r2); float t = u.wind.w;
        float n = float(N.sample(rep, q * .16 + float2(t * .22, t * .05)).g) * .6 + float(N.sample(rep, q * .37 - float2(t * .55, -t * .12)).b) * .6;
        float al = saturate(w * (.10 + .75 * r2) * (.45 + 1.1 * n) + smoothstep(.55, 1., a.clock.w) * 1.2 + a.clock.w * (.35 + .5 * n)); al = min(al, .985);
        float3 col = cloud_ambient(f) * (1.15 + .5 * n) + glow_color(f) * (.12 + .25 * n * saturate(v.ndc.y * .5 + .5)); half4 s = half4(half3(col * al), half(al));
        o.color = s + o.color * (1.h - s.a); o.motion *= 1.h - s.a * .7h;
    }
    if (o.color.a < .002h) discard_fragment(); return o;
}

// Blocks and clods the front hurls ahead of itself.
struct ClodV { float4 pos [[position]]; float2 q, nuv; half3 lit, amb; half3 light; half4 k; half2 motion; };
vertex ClodV clod_vs(uint vid [[vertex_id]], constant Frame &f [[buffer(1)]], constant AvU &a [[buffer(2)]], constant FxU &u [[buffer(3)]], texture2d<float> hm [[texture(1)]]) {
    ClodV o = {}; o.pos = DEAD; uint i = vid >> 2; float4 r = rnd4(i, 81u); float T = .9 + 1.3 * r.x; float cyc = a.clock.y / T + r.y; float s = fract(cyc); float4 q = rnd4(i + 977u * uint(floor(cyc)), 82u);
    float lat = q.x * 2. - 1.; float3 fw = a.dir.xyz, side = float3(fw.z, 0, -fw.x); float lobe = av_noise(float2(lat * 3.1 + a.clock.x * .012, a.clock.y * .25));
    float hop = (1.2 + 5.5 * q.y * q.y) * saturate(a.size.y / 9.); float rel = av_arm(a, lat) + (lobe - .5) * 11. - lat * lat * 9. * (1. - a.more.x) - 3. + (4. + 11. * q.z) * s; // flies away from the front until it catches up
    float3 c = a.front.xyz + side * (lat * a.size.x + (q.w - .5) * 5. * s) + fw * rel; float g = height_fast(u, hm, c.xz); float rad = mix(.035, .42, pow(q.w, 7.)) * mix(.6, 1., a.size.z); c.y = g + rad * .6 + 4. * hop * s * (1. - s);
    float3 e = c - f.eye.xyz; float z = dot(e, f.fwd.xyz), dist = length(e); if (z < .6 || a.size.z < .15) return o; float3 rd = e / dist; float3 sx = normalize(cross(rd, f.up.xyz)), sy = cross(sx, rd);
    float px = rad / (z * f.up.w) * f.viewport.y * .5; float al = min(px * px * 1.6, 1.) * smoothstep(0., .1, s) * (1. - smoothstep(.93, 1., s)) * smoothstep(2., 6., z) * smoothstep(.15, .5, a.size.z) * (1. - smoothstep(26., 60., px)); if (al < .02) return o; float R = max(px, .8) / px * rad;
    float2 k = corner(vid); o.q = k; float3 w = c + (sx * k.x + sy * k.y) * R * 1.12; o.pos = f.view_proj * float4(w, 1); float an = q.z * 6.28 + s * (q.x - .5) * 9.; o.nuv = float2x2(float2(cos(an), sin(an)), float2(-sin(an), cos(an))) * k * .10 + q.xy * 5.;
    float3 L = glow_dir(f); o.light = half3(half(dot(L, sx)), half(dot(L, sy)), half(-dot(L, rd))); float fa = fog_amount(f, rd, dist); o.lit = half3(glow_color(f) * .34 * (1. - fa)); o.amb = half3(mix(cloud_ambient(f) * float3(.80, .86, 1.), fog_color(f, rd), fa) + glow_color(f) * .55 * pow(max(dot(rd, L), 0.), 3.) * (1. - fa));
    o.k = half4(half(q.y * 6.28), half(al), 0, 0); o.motion = motion_px(f, f.view_proj_nj * float4(w, 1), w - (fw * (a.dir.w + (4. + 11. * q.z) / T) + float3(0, 4. * hop * (1. - 2. * s) / T, 0)) * u.drift_prev.w); return o;
}
fragment Out clod_fs(ClodV v [[stage_in]], texture2d<half> N [[texture(2)]]) {
    half4 n = N.sample(rep, v.nuv); float th = atan2(v.q.y, v.q.x); half2 p = half2(v.q) * (1.12h / (1.h - .12h * half(sin(2. * th + float(v.k.x))) - .05h * half(sin(3. * th - float(v.k.x) * 3.)) - .50h * (n.g - .5h) - .30h * (n.b - .5h) + .06h)); half r2 = dot(p, p); if (r2 > 1.h) discard_fragment();
    half3 nn = normalize(half3(p * .9h + (n.rb - .5h) * 1.1h, sqrt(1.h - r2) + .15h)); half l = saturate(dot(nn, v.light) * .85h + .15h);
    half3 c = v.lit * (l + .35h) + v.amb * (.62h + .50h * saturate(nn.y * .5h + .5h)) * (.65h + .5h * n.g); half a = v.k.y * smoothstep(1.h, .62h, r2); Out o; o.color = half4(c * a, a); o.motion = half4(v.motion * a, 0, a); return o;
}

// ---- fireworks ----
struct Shell { float4 pos; /* point of the burst, w seconds since the launch */ float4 from; /* where it was launched from, w time of flight */ float4 a; /* colour, w kind */ float4 b; /* second colour, w seed */ float4 k; /* radius, life, _, _ */ };
constant uint STARS = 240;
inline float3 star_at(constant Shell &s, float3 d, float t, float spread) { // braking in the air and sagging
    float drag = s.a.w == 2. ? 1.5 : 2.4; float3 p = s.pos.xyz + d * s.k.x * spread * (1. - exp(-drag * t)); p.y -= (s.a.w == 2. ? 1.9 : 1.25) * t * t; return p;
}
vertex GrainV star_vs(uint vid [[vertex_id]], constant Frame &f [[buffer(1)]], constant Shell *shells [[buffer(2)]]) {
    GrainV o = {}; o.pos = DEAD; uint i = vid >> 2; constant Shell &s = shells[i / STARS]; uint k = i % STARS; float4 r = rnd4(k, uint(s.b.w)); float t = s.pos.w - s.from.w; float3 p, q; float3 col; float al, size = .085;
    if (t < 0.) { // the tail of the rocket
        if (k >= 40u) return o; float h = float(k) / 40.; float x = saturate(s.pos.w / s.from.w) - h * .20; if (x < 0.) return o; float y = 1. - (1. - x) * (1. - x);
        p = mix(s.from.xyz, s.pos.xyz, float3(x, y, x)) + (r.xyz - .5) * (.05 + .8 * h); q = p - float3(0, .35 * (1. - h), 0); col = mix(float3(16., 9., 4.), float3(5., 1.4, .3), h); al = (1. - h) * (1. - h); size = .05;
    } else {
        float life = s.k.y * (.75 + .35 * r.w), kind = s.a.w; if (t > life) return o; float cz = (float(k) + .5) / float(STARS) * 2. - 1., an = float(k) * 2.39996; float3 d = float3(sqrt(1. - cz * cz) * float2(cos(an), sin(an)), cz).xzy; float spread = .94 + .12 * r.x, back = .10; col = s.a.rgb;
        if (kind == 1.) { if (k < 150u) { float w = float(k) / 150. * 6.2832; float3 ax = normalize(float3(fract(s.b.w * .37) - .5, 1.1, fract(s.b.w * .73) - .5)), u1 = normalize(cross(ax, float3(1, 0, .1))), u2 = cross(ax, u1); d = u1 * cos(w) + u2 * sin(w); spread = 1.; } else { spread = .42; col = s.b.rgb; } }
        else if (kind == 2.) { back = .42; d.y = d.y * .7 + .25; } // willow
        else if (kind == 3.) { if (k & 1u) { spread *= .55; col = s.b.rgb; } }
        else if (kind == 4.) { d = normalize(d + (r.xyz - .5) * .6); spread = .5 + .6 * r.y; }
        else if (kind == 5.) { uint arm = k % 12u; float w = float(arm) * .5236; d = normalize(float3(cos(w), .55 + .25 * sin(w * 2.), sin(w))) + (r.xyz - .5) * .07; spread = .35 + .65 * float(k / 12u) / 20.; back = .22; } // palm
        p = star_at(s, d, t, spread); q = star_at(s, d, max(t - back, 0.), spread); float x = t / life; al = 1. - x * x; float birth = exp(-t * 15.);
        col = mix(col * col * 3.0 + col * .10, float3(14., 12., 9.), birth); if (kind == 2.) col = mix(float3(6.5, 3.0, .75), float3(1.9, .5, .07), x) * (1. + birth); if (kind == 4. || x > .72) { float tw = step(.55, fract(sin(floor(s.pos.w * 24. + r.z * 40.) * 12.9 + r.w * 78.) * 4375.)); al *= mix(.25, 1.8, tw); if (kind == 4.) col = mix(col, float3(9., 7.5, 5.5), tw); }
    }
    float4 c0 = f.view_proj_nj * float4(p, 1), c1 = f.view_proj_nj * float4(q, 1); if (c0.w < 1. || c1.w < 1.) return o; float2 st = (c1.xy / c1.w - c0.xy / c0.w) * float2(.5, -.5) * f.viewport.xy; float len = length(st);
    float rp = size / (c0.w * f.up.w) * f.viewport.y * .5, R = max(rp, .85); float hl = R + len * .5; capsule(o, vid, f.view_proj * float4((p + q) * .5, 1), len > .01 ? st / len : float2(1, 0), hl, R, 0., f); o.c = half4(half3(col), half(min(al, 1.) * mix(1., .55, smoothstep(2., 14., len)) * min(1., .35 + rp))); return o;
}
constant uint SHELL_PUFFS = 7;
vertex DustV shell_vs(uint vid [[vertex_id]], constant Frame &f [[buffer(1)]], constant Shell *shells [[buffer(2)]], constant FxU &u [[buffer(3)]]) {
    DustV o = {}; o.pos = DEAD; uint i = vid >> 2; constant Shell &s = shells[i / SHELL_PUFFS]; float t = s.pos.w - s.from.w; if (t < 0.) return o; float4 r = rnd4(i, uint(s.b.w) + 9u); float R = s.k.x * (.16 + .20 * (1. - exp(-t * 1.6))) * (.7 + .6 * r.w);
    float3 c = s.pos.xyz + (r.xyz - .5) * s.k.x * (1. - exp(-t * 2.)) * 1.1 + u.wind.xyz * t * .35; float3 e = c - f.eye.xyz; float dist = length(e), z = dot(e, f.fwd.xyz); if (z < 2.) return o; float3 rd = e / dist; float x = t / (s.k.y * 1.25); if (x > 1.) return o;
    float3 sx = normalize(cross(rd, f.up.xyz)), sy = cross(sx, rd); float an = r.x * 6.28; float2 ax = float2(cos(an), sin(an)), q = corner(vid), l = ax * q.x + float2(-ax.y, ax.x) * q.y; float3 w = c + (sx * l.x + sy * l.y) * R * 1.4; o.pos = f.view_proj * float4(w, 1); uint tile = uint(r.y * 15.99); float2 tuv = q * .5 + .5; tuv.y = 1. - tuv.y; o.uv = (float2(tile & 3u, tile >> 2) + clamp(tuv, .01, .99)) / 4.;
    o.duv = l * R * .10 + r.zw * 5.; o.z = z; o.soft = .3; o.erode = half(.2 + .6 * x); float3 L = normalize(s.pos.xyz + float3(0, 1, 0) - c); float3 ls = float3(dot(L, sx), dot(L, sy), dot(L, -rd)), ww = float3(dot(ls.xy, ax), dot(ls.xy, float2(-ax.y, ax.x)), -ls.z); ww *= abs(ww); o.wx = half3(max(ww, 0.)); o.wy = half3(max(-ww, 0.));
    float3 lit = mix(s.a.rgb, float3(1., .9, .75), exp(-t * 6.)) * exp(-t * 2.6); o.sun = half3(lit * 1.6); float3 am = cloud_ambient(f) * 1.2; o.amb = half4(half3(am + lit * .35), half(.24 * smoothstep(.05, .7, t) * (1. - x) * (1. - x))); o.ambdn = half3(am * .4 + lit * .25); o.fog = half(fog_amount(f, rd, dist)); o.haze = half3(fog_color(f, rd)); o.motion = motion_px(f, f.view_proj_nj * float4(w, 1), w); return o;
}

// ---- speed ----
struct RushU { float4 v; /* direction of flight, w speed */ float4 k; /* distance covered, strength, count, _ */ };
constant float RUSH_L = 20.;
vertex GrainV rush_vs(uint vid [[vertex_id]], constant Frame &f [[buffer(1)]], constant RushU &a [[buffer(2)]], constant FxU &u [[buffer(3)]]) {
    GrainV o = {}; o.pos = DEAD; uint i = vid >> 2; float4 r = rnd4(i, 61u); float x = a.k.x / RUSH_L * (.92 + .16 * r.w) + r.x; float4 q = rnd4(i + 613u * uint(floor(x)), 62u); float s = (1. - fract(x)) * RUSH_L - 2.;
    float3 d = a.v.xyz, s1 = normalize(cross(d, float3(0, 1, .01))), s2 = cross(s1, d); float an = q.x * 6.2832, rad = mix(1.1, 5.5, sqrt(q.y)); float3 p = f.eye.xyz + d * s + (s1 * cos(an) + s2 * sin(an)) * rad, b = p + d * a.v.w * mix(.018, .050, q.z);
    float4 c0 = f.view_proj_nj * float4(p, 1), c1 = f.view_proj_nj * float4(b, 1); if (c0.w < .35 || c1.w < .35) return o; float2 n0 = c0.xy / c0.w, n1 = c1.xy / c1.w; float2 mid = (n0 + n1) * .5;
    float edge = smoothstep(.34, .85, length(mid * float2(.92, 1.))); float al = a.k.y * edge * (.25 + .75 * q.w * q.w) * smoothstep(RUSH_L - 2., RUSH_L - 7., s) * smoothstep(.35, 1.4, c0.w); if (al < .01) return o; // the centre of the frame is clear
    float2 st = (n1 - n0) * float2(.5, -.5) * f.viewport.xy; float len = min(length(st), 260.); float rp = .0042 / (c0.w * f.up.w) * f.viewport.y * .5, R = clamp(rp, .75, 2.2);
    capsule(o, vid, f.view_proj * float4((p + b) * .5, 1), st / max(length(st), .01), R + len * .5, R, 0., f); o.shape.z = .8h;
    float3 rd = normalize(p - f.eye.xyz); float ph = pow(max(dot(rd, f.sun_dir.xyz), 0.), 6.); float3 col = cloud_ambient(f) * 2.2 + f.horizon.rgb * .35 + f.sun_color.rgb * (.05 + .22 * ph) + min(lamps_volume(f, p), 6.) * .12; o.c = half4(half3(col), half(al * .66 * min(1., .6 + rp))); return o;
}
