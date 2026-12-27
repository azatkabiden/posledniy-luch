// Sky, haze in one full-screen pass, lamp halos, cables, valley lights.
constant bool VOLUME [[function_constant(0)]];
constant bool NIGHT [[function_constant(1)]]; // moon and aurora; for halos: fog and the lights under the aurora

struct FV { float4 pos [[position]]; };
vertex FV full_vs(uint v [[vertex_id]], constant float &z [[buffer(0)]]) { float2 p = float2((v << 1) & 2, v & 2); return { float4(p * 2. - 1., z, 1) }; }
inline float3 view_ray(constant Frame &f, float2 px) {
    float2 q = (px - f.jitter.xy) * f.viewport.zw * 2. - 1.;
    return normalize(f.fwd.xyz + f.right.xyz * (q.x * f.right.w) - f.up.xyz * (q.y * f.up.w));
}

// Height of the cloud top at a point, 0..1: large banks with billows on them. px: how many metres of cloud
// one pixel covers. x leaves out the smallest billows: enough to find the intersection and the side facing
// the sun; y includes them.
inline float2 cloud_top(texture2d<float> noise, float2 p, float2 drift, float px, bool fine) {
    float big = noise.sample(s_rep0, p / 9500. + drift, level(log2(max(px / 18.5, 1.)))).r;
    float mid = 1. - sqrt(noise.sample(s_rep0, float2(p.y, p.x) / 4300. - drift * 1.6 + big * .10, level(log2(max(px / 8.4, 1.)))).b);
    float k = smoothstep(.28, .72, big) * .50 + mid * .62; if (!fine) return saturate(k);
    float low = 1. - sqrt(noise.sample(s_rep0, float2(p.x + p.y, p.y - p.x) / 1500. + drift * 3. + mid * .08, level(log2(max(px / 2.9, 1.)))).b);
    return saturate(float2(k, k + low * .20 - .10));
}
// Sea of clouds in the valley: the ray meets the wavy top of the layer; near the mountains the edge dissolves
// by depth. Returns the colour multiplied by opacity, and the opacity itself. t: how far the ray travels, m.
inline float4 cloud_sea(constant Frame &f, constant Scene &s, texture2d<float> noise, float3 rd, float t) {
    float h = f.eye.y - s.clouds.x; if (s.clouds.y < .004 || h < 5. || rd.y > -1e-4) return 0.;
    float dn = -rd.y, tc = h / dn; if (tc > t || tc > 60000.) return 0.;
    // The shallower the ray, the smaller the banks look: their span shrinks, otherwise the intersection
    // search jumps.
    float2 drift = f.eye.w * float2(.00006, .00004), p, az = normalize(f.sun_dir.xz); float amp = s.clouds.z * saturate(dn * 7.), pix = f.up.w * 2. * f.viewport.w * rsqrt(max(dn, .012));
    p = f.eye.xz + rd.xz * tc; tc = max((h + amp * (1. - cloud_top(noise, p, drift, tc * pix, false).x)) / dn, 1.);
    p = f.eye.xz + rd.xz * tc; float2 m = cloud_top(noise, p, drift, tc * pix, true); float n = m.y; tc = max((h + amp * (1. - n)) / dn, 1.);
    // The billows are lit as a volume: warm on the side facing the sun, a soft lilac shadow behind the crest,
    // darker in the hollows.
    float slope = m.x - cloud_top(noise, p + az * 130., drift, tc * pix, false).x, lit = smoothstep(-.16, .20, slope) * (.55 + .45 * n);
    float a = (1. - exp(-max((t - tc) * dn, 0.) / s.clouds.w)) * s.clouds.y;
    float sd = max(dot(rd, f.sun_dir.xyz), 0.); float3 sun = f.sun_color.rgb * smoothstep(-.01, .06, f.sun_dir.w), sh = f.mid.rgb * .46 + f.zenith.rgb * .52;
    float3 c = sh * (.70 + .42 * n) + sun * (lit * (.050 + .060 * sd) + .085 * pow(sd, 9.) * (.5 + .5 * n));
    // Far away the layer blends into the haze at the horizon.
    float haze = 1. - exp(-f.fog.w * tc * .8 - tc * tc / 3.2e8); c = mix(c, mix(fog_color(f, rd), sky_base(f, float3(rd.x, 0., rd.z)), mix(.55, 1., smoothstep(9000., 32000., tc))), haze); return float4(c * a, a);
}

// The aurora: two curtains all around, each at its own distance. The folds are the way that distance changes
// with azimuth, so the lower edge moves up and down by itself, and the rays converge towards the zenith. Five
// noise samples per sky pixel.
inline float3 aurora(constant Frame &f, texture2d<float> noise, float3 rd) {
    float flat_ = length(rd.xz), h = rd.y / max(flat_, .02); if (h < .03) return 0.;
    // A whole number of tiles around: at the back, where the azimuth wraps, the noise meets itself.
    float a = atan2(rd.x, rd.z) / 6.2831853, t = f.eye.w; float3 c = 0.;
    for (int i = 0; i < 2; i++) {
        float k = float(i), dir = i ? -1. : 1.;
        float2 w = noise.sample(s_rep0, float2(a * (2. + k) + t * .00055 * dir + k * .37, .21 + k * .43 + t * .0009), level(3.)).rg;
        float r = (i ? 7.4 : 4.7) * (1. + 2.3 * (w.x - .5) + .20 * (w.y - .5)), x = (h * r - .92) / 1.25; // height above the lower edge
        if (x < -.12 || x > 5.) continue;
        float2 q = noise.sample(s_rep0, float2(a * (9. + 4. * k) + w.x * .7 + t * .0016 * dir, .62 + k * .19 + t * .0021), level(1.)).rg;
        float ray = .30 + 1.15 * smoothstep(.30, .72, q.x) * (.55 + .9 * q.y);
        float patch_ = smoothstep(.30, .56, noise.sample(s_rep0, float2(a * 3. - t * .0011 * dir + k * .53, .87 - k * .31 + t * .0006), level(3.)).r + (i ? -.05 : .02));
        float edge = smoothstep(-.10, .06, x), up = exp(-max(x, 0.) * mix(1.75, .95, q.x));
        float3 tint = mix(float3(.14, 1., .36), float3(.62, .30, 1.25), smoothstep(.10, .78, x)); tint = mix(tint, float3(1., .26, .62), smoothstep(.10, -.06, x) * .75 + .30 * smoothstep(1.6, 3.4, x));
        c += tint * (edge * up * ray * patch_ * (i ? .55 : 1.));
    }
    return c * f.air.w * smoothstep(.03, .16, h);
}
// The moon low over the slope: a warm disc with dark seas and a soft halo.
inline float3 moon(constant Frame &f, texture2d<float> noise, float3 rd, float k) {
    float3 l = f.sun_dir.xyz; float c = dot(rd, l); if (c < .90) return 0.;
    float d = length(rd - l), R = .0135, aa = f.up.w * 2. * f.viewport.w; float3 o = float3(1., .80, .56) * (.050 * exp(-d * 26.) + .16 * exp(-d * 95.));
    if (d < R * 1.3) { float3 r = normalize(cross(l, float3(0, 1, 0))), u = cross(r, l); float2 q = float2(dot(rd, r), dot(rd, u)) / R; float m = noise.sample(s_rep0, q * .085 + float2(.31, .57), level(2.)).r;
        o += float3(1.9, 1.62, 1.20) * smoothstep(R + aa, R - aa, d) * (1. - .42 * smoothstep(.44, .60, m)) * (.80 + .20 * sqrt(max(1. - dot(q, q), 0.))); }
    return o * k;
}

struct SkyOut { float4 color [[color(0)]]; float2 motion [[color(1)]]; };
fragment SkyOut sky_fs(FV in [[stage_in]], constant Frame &f [[buffer(1)]], constant Scene &s [[buffer(2)]], texture2d<float> noise [[texture(4)]], texture3d<float> vol [[texture(1)]], texture2d<float> bn [[texture(20)]]) {
    float3 rd = view_ray(f, in.pos.xy); float3 c = sky_base(f, rd); float e = max(rd.y, 0.);
    float sd = max(dot(rd, normalize(float3(f.sun_dir.x, max(f.sun_dir.y, 0.), f.sun_dir.z))), 0.);
    // Clouds of the reference: stretched fbm on a dome, with the noise written to a texture beforehand.
    float2 uv = rd.xz / (e + .10) + f.eye.w * float2(.0016, .0009);
    float dusk = smoothstep(.45, .9, f.misc.x);
    float n = noise.sample(s_rep, (uv * float2(.55, 1.5) + float2(3., 1.7)) / 16., bias(-.5)).r;
    n += .35 * (noise.sample(s_rep, (uv * 2.3 + n * 1.5) / 16., bias(-.5)).g - .5);
    float cd = smoothstep(.46, .80, n) * smoothstep(.015, .12, e) * mix(.85, .55, dusk);
    c = mix(c, mix(f.cloud_dark.rgb, f.cloud_lit.rgb, sd * sd * sd), cd * .75);
    if (f.misc.y > .01) {
        float2 a = float2(atan2(rd.x, rd.z), asin(rd.y)); a.x *= max(cos(a.y), .2); float3 st = 0.;
        for (int i = 0; i < 2; i++) {
            float2 g = a * (i == 0 ? 95. : 210.) + float(i) * 37. + 500.; float4 h = hash24(g); float2 d = fract(g) - .5 - (h.yz - .5) * .6;
            float px = f.up.w * 2. * f.viewport.w * (i == 0 ? 95. : 210.), r = max(i == 0 ? .048 : .09, px * .72);
            float tw = .82 + .18 * sin(f.eye.w * (1.5 + 2. * h.y) + h.z * 40.);
            st += step(i == 0 ? .968 : .95, h.x) * exp(-dot(d, d) / (r * r)) * sq(h.w * h.w) * (i == 0 ? 2.4 : 1.3) * tw * mix(float3(1., .86, .70), float3(.80, .90, 1.), h.y);
        }
        c += st * (1. - cd) * smoothstep(.04, .30, e) * f.misc.y;
    }
    if (NIGHT) { float open = 1. - cd * .7; c += moon(f, noise, rd, open * smoothstep(1., 1.5, f.misc.x) * f.misc.y); if (f.air.w > 0.) c += aurora(f, noise, rd) * open * .27; }
    float disc = smoothstep(.99985, .99990, dot(rd, f.sun_dir.xyz)); c += disc * float3(26., 13., 4.8) * (1. - cd * .8) * saturate(f.sun_color.r * .2);
    float4 cs = cloud_sea(f, s, noise, rd, 1e6); c = c * (1. - cs.a) + cs.rgb;
    if (VOLUME) { float2 q = in.pos.xy * f.viewport.zw; float4 v = vol.sample(s_cl0, float3(q, 1.)); c = c * v.a + v.rgb; }
    // Dither before writing to RG11B10: the format has a 6-bit mantissa, and without dither the sunset breaks
    // into bands.
    float dz = blue(bn, in.pos.xy, f.jitter.z) - .5; c *= 1. + dz * float3(.016, .016, .032);
    float4 w = float4(rd, 0); SkyOut o; o.color = float4(max(c, 0.), 1); o.motion = motion_px(f, f.view_proj_nj * w, f.prev_view_proj_nj * w); return o;
}

// Snow dust around the avalanche: it spreads ahead of the front and thickens towards it. The cloud itself is
// drawn by the effects.
inline float3 slide_dust(constant Frame &f, constant Scene &s, texture2d<float> noise, float3 rd, float t, float j, float3 c) {
    float3 dir = s.slide[1].xyz, side = normalize(cross(dir, float3(0, 1, 0))); float H = s.slide[1].w, W = s.slide[0].w, end = min(t, 260.), od = 0.;
    for (int i = 0; i < 3; i++) {
        float u = (float(i) + j) / 3., z = end * u * u, ds = end * (2. * u) / 3.; float3 p = f.eye.xyz + rd * z, q = p - s.slide[0].xyz;
        float ahead = dot(q, dir), above = max(q.y - ahead * dir.y / max(dot(dir.xz, dir.xz), .05), 0.); float n = noise.sample(s_rep0, p.xz * .008 - dir.xz * f.eye.w * .05 + p.y * .01, level(1.)).r;
        od += ds * exp(-max(ahead, 0.) / 42. - above / (H * .7)) * smoothstep(W * 1.6, W * .7, abs(dot(q, side))) * smoothstep(.15, .75, n);
    }
    float a = 1. - exp(-od * .030 * s.slide[2].x); float3 l = f.fog.rgb * .9 + sky_irr(s, float3(0, 1, 0)) * .55 + f.sun_color.rgb * .05 * (.3 + 2. * pow(max(dot(rd, f.sun_dir.xyz), 0.), 6.)); return mix(c, l, a);
}
// All the haze at once: depth and colour are read from tile memory, and materials need not know about the
// air.
fragment float4 fog_fs(FV in [[stage_in]], float4 dst [[color(0)]], float depth [[color(2)]], constant Frame &f [[buffer(1)]], constant Scene &s [[buffer(2)]], texture3d<float> vol [[texture(1)]], texture2d<float> noise [[texture(4)]], texture2d<float> bn [[texture(20)]]) {
    float3 rd = view_ray(f, in.pos.xy); float t = depth / dot(rd, f.fwd.xyz); float3 c = dst.rgb;
    float od = -log(max(1. - fog_amount(f, rd, t), 1e-4)); od = mix(od, min(od, f.fog.w * t * 1.2), s.clouds.y); // the air is clearer above the clouds
    // Haze on the valley floor.
    float y = f.eye.y + rd.y * t; od += smoothstep(500., 2600., t) * saturate(1. - (y - s.valley.x) / s.valley.y) * s.valley.z;
    float fa = 1. - exp(-od); c = mix(c, fog_color(f, rd), fa);
    float4 cs = cloud_sea(f, s, noise, rd, t); c = c * (1. - cs.a) + cs.rgb;
    if (s.slide[2].x > .003) c = slide_dust(f, s, noise, rd, t, blue(bn, in.pos.xy, f.jitter.z), c);
    if (VOLUME) { float2 q = in.pos.xy * f.viewport.zw; float w = saturate(log(max(depth, s.volume.x) / s.volume.x) / s.volume.z); float4 v = vol.sample(s_cl0, float3(q, w)); c = c * v.a + v.rgb; }
    float dz = blue(bn, in.pos.xy, f.jitter.z) - .5; c *= 1. + dz * float3(.016, .016, .032);
    return float4(max(c, 0.), 1);
}

// ---- lamp halos: an analytic integral of scattering along the ray ----
struct GpuHalo { packed_float3 pos; float on_at; packed_float3 color; float power; };
struct HV { float4 pos [[position]]; float3 lp [[flat]]; float3 c [[flat]]; };
constant float HALO_R = 9.;
vertex HV halo_vs(uint vid [[vertex_id]], uint iid [[instance_id]], constant Frame &f [[buffer(1)]], const device GpuHalo *l [[buffer(3)]], const device uint *list [[buffer(4)]]) {
    GpuHalo h = l[list[iid]]; float3 p = float3(h.pos), d = p - f.eye.xyz; float dist = length(d); HV o; o.lp = p; float on = NIGHT && h.on_at < -9. ? aurora_wave(f, h.on_at, dist) : lamp_wave(f, h.on_at);
    o.c = float3(h.color) * h.power * on * exp(-.012 * dist) * .0075 * .17;
    if (NIGHT) o.c *= (1. + 150. * f.air.x) * exp(-f.air.x * .8 * dist); // in fog the light is trapped around the lamp
    // If the eye is inside the sphere, the card covers the whole screen.
    float2 q = float2(vid & 1, vid >> 1) * 2. - 1.;
    if (dist < HALO_R * 1.25) { o.pos = float4(q, f.fwd.w / .3, 1); return o; }
    float3 w = d / dist, r = normalize(cross(w, float3(0, 1, 0))), u = cross(r, w); float k = HALO_R * dist / sqrt(dist * dist - HALO_R * HALO_R);
    float4 c = f.view_proj * float4(p + (r * q.x + u * q.y) * k, 1); c.z = f.fwd.w; o.pos = c; // the integral itself checks the depth
    float zc = dot(d, f.fwd.xyz) - HALO_R; if (zc > .5) o.pos.z = f.fwd.w / zc * c.w; else o.pos.z = c.w * .3;
    return o;
}
fragment float4 halo_fs(HV in [[stage_in]], float depth [[color(2)]], constant Frame &f [[buffer(1)]]) {
    float3 rd = view_ray(f, in.pos.xy), q = f.eye.xyz - in.lp; float b = dot(rd, q), cc = dot(q, q), r2 = cc - b * b; float R2 = HALO_R * HALO_R; if (r2 >= R2) discard_fragment();
    float T = depth > 0. ? depth / dot(rd, f.fwd.xyz) : 300.; float si = rsqrt(max(r2, .0016)); float w = sq(1. - r2 / R2);
    return float4(in.c * si * max(atan((T + b) * si) - atan(b * si), 0.) * w, 0);
}

// ---- cables and fairy light wires ----
struct GpuCable { packed_float3 a; float sag; packed_float3 b; float radius; };
struct CV { float4 pos [[position]]; float3 w; float side; half alpha; half shade; float4 cur, prev; };
vertex CV cable_vs(uint vid [[vertex_id]], uint iid [[instance_id]], constant Frame &f [[buffer(1)]], const device GpuCable *cs [[buffer(3)]], const device uint *list [[buffer(4)]]) {
    GpuCable c = cs[list[iid]]; float u = float(vid >> 1) / 24.; float3 a = float3(c.a), b = float3(c.b);
    float3 p = mix(a, b, u); p.y -= c.sag * 4. * u * (1. - u); float3 tg = b - a; tg.y -= c.sag * 4. * (1. - 2. * u);
    float dist = distance(p, f.eye.xyz); float px = dist * 2. * f.up.w * f.viewport.w;
    // No thinner than a pixel: beyond that, thickness turns into transparency.
    float half_w = max(c.radius, .75 * px); float3 s = normalize(cross(tg, f.eye.xyz - p)); float sd = vid & 1 ? 1. : -1.; p += s * (half_w * sd);
    CV o; o.w = p; o.side = sd; o.alpha = half(saturate(c.radius / half_w * 1.25)); o.shade = half(.5 + .5 * s.y * sd);
    o.pos = f.view_proj * float4(p, 1); o.cur = f.view_proj_nj * float4(p, 1); o.prev = f.prev_view_proj_nj * float4(p, 1); return o;
}
struct CO { float4 color [[color(0)]]; float2 motion [[color(1)]]; };
fragment CO cable_fs(CV in [[stage_in]], constant Frame &f [[buffer(1)]], constant Scene &s [[buffer(2)]]) {
    float3 ev = in.w - f.eye.xyz; float t = length(ev); float3 c = float3(.035, .030, .032) * (sky_irr(s, float3(0, 1, 0)) * float(in.shade) * 2. + f.sun_color.rgb * .12);
    c += float3(.03, .025, .022) * lamps_volume(f, in.w) * .3;
    CO o; o.color = float4(apply_fog(f, c, ev / t, t), in.alpha); o.motion = motion_px(f, in.cur, in.prev); return o;
}

// ---- village lights in the valley ----
struct Spark { packed_float3 pos; float on_at; packed_float3 color; float size; };
struct PV { float4 pos [[position]]; float2 q; float3 c; float4 cur, prev; };
vertex PV spark_vs(uint vid [[vertex_id]], uint iid [[instance_id]], constant Frame &f [[buffer(1)]], constant Scene &s [[buffer(2)]], const device Spark *l [[buffer(3)]]) {
    Spark k = l[iid]; float3 p = float3(k.pos), d = p - f.eye.xyz; float dist = length(d), px = dist * 2. * f.up.w * f.viewport.w; float r = max(k.size, 1.15 * px); float on = lamp_wave(f, k.on_at);
    float2 q = float2(vid & 1, vid >> 1) * 2. - 1.; float3 w = p + (f.right.xyz * q.x + f.up.xyz * q.y) * r * 1.6; PV o; o.q = q * 1.6;
    float od = -log(max(1. - fog_amount(f, d / dist, dist), 1e-4)) + smoothstep(500., 2600., dist) * saturate(1. - (p.y - s.valley.x) / s.valley.y) * s.valley.z * .55;
    o.c = float3(k.color) * on * exp(-od) * min(1., .30 + sq(k.size / r)) * (.93 + .07 * sin(f.eye.w * 1.7 + p.x));
    o.pos = on > 0. ? f.view_proj * float4(w, 1) : float4(0, 0, -1, 1); o.cur = f.view_proj_nj * float4(p, 1); o.prev = f.prev_view_proj_nj * float4(p, 1); return o;
}
fragment CO spark_fs(PV in [[stage_in]], constant Frame &f [[buffer(1)]]) { float a = exp(-dot(in.q, in.q) * 1.6); CO o; o.color = float4(in.c * a, 0); o.motion = motion_px(f, in.cur, in.prev); return o; }

// ---- lights to collect: a warm spark with a breathing halo ----
struct OV { float4 pos [[position]]; float2 q; float3 c [[flat]]; float2 k [[flat]]; float z [[flat]]; };
vertex OV orb_vs(uint vid [[vertex_id]], uint iid [[instance_id]], constant Frame &f [[buffer(1)]], const device GpuHalo *l [[buffer(3)]]) {
    GpuHalo h = l[iid]; float3 p = float3(h.pos), d = p - f.eye.xyz; float dist = length(d), px = dist * 2. * f.up.w * f.viewport.w, r = max(1.15, 7. * px) * (1. + 1.6 * (1. - h.power)); float2 q = float2(vid & 1, vid >> 1) * 2. - 1.; OV o; o.q = q;
    o.c = float3(h.color) * h.power * exp(-dist * .004); o.k = float2(h.on_at + f.eye.w * .7, max(.045, 1.3 * px) / r); float3 w = p + (f.right.xyz * q.x + f.up.xyz * q.y) * r; o.pos = f.view_proj * float4(w, 1); o.z = dot(d, f.fwd.xyz); return o;
}
fragment float4 orb_fs(OV in [[stage_in]], float depth [[color(2)]], constant Frame &f [[buffer(1)]]) {
    float r = length(in.q); if (r > 1.) discard_fragment(); float e = sq(1. - r); float a = atan2(in.q.y, in.q.x);
    // Thin rays turn slowly: a light can be recognised from afar, even when it is smaller than a pixel.
    float ray = pow(abs(cos(a * 2. + in.k.x)), 24.) * .5 + pow(abs(cos(a * 3. - in.k.x * .7)), 40.) * .25; float3 c = in.c * (e * e * (.42 + ray * .55) + exp(-sq(r / in.k.y)) * float3(26., 24., 20.) * .55 + .10 * e * exp(-sq((r - .42) * 9.)));
    float soft = depth > 0. ? saturate((depth - in.z) * 2.5 + 1.) : 1.; return float4(c * soft, 0);
}
