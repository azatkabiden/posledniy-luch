// Terrain: CDLOD (a quadtree with morphing), snow, rocks, far mountains.
constant bool FAR [[function_constant(0)]];
constant bool LAMPS [[function_constant(1)]];
constant bool SUN [[function_constant(2)]];
constant bool BEAM [[function_constant(3)]];
constant bool ICE [[function_constant(4)]]; // a world with ice: the other levels are drawn with the same code as before
constant float MOUNT_T = 1100., MOUNT_A = 95.; // period and span of the fine relief of the far mountains, m

struct TV {
    float4 pos [[position]];
    float3 w;
    float2 grad;
    float4 cur, prev;
    float near_edge;
};

vertex TV terrain_vs(uint vid [[vertex_id]], uint iid [[instance_id]], constant Frame &f [[buffer(1)]], constant Scene &s [[buffer(2)]],
    const device float4 *nodes [[buffer(3)]], texture2d<float> hn [[texture(0)]], texture2d<float> hf [[texture(1)]],
    texture2d<float> tr0 [[texture(9)]], texture2d<float> tr1 [[texture(10)]], texture2d<float> mount [[texture(19)]]) {
    float4 n = nodes[iid]; float2 g = float2(vid % 33, vid / 33), p = n.xy + g * n.z;
    // Distance to the eye or the rider: the mesh is dense around both.
    float2 a = p - f.eye.xz, b = p - s.focus.xz;
    float d = min(sqrt(dot(a, a) + sq(s.focus.w)), length(b) + 2.5);
    float r = (FAR ? s.lod.y : s.lod.x) * exp2(n.w), k = saturate((d - r * .82) / (r * .15));
    p -= fract(g * .5) * 2. * n.z * k;
    TV o; float3 h; o.near_edge = 1.;
    if (FAR) {
        h = bspline(hf, s.far_grid, p) * s.far_range.y; h.x += s.far_range.x;
        // Under the playable mountain the far mesh is lowered so that it does not poke through.
        float2 lo = s.near_grid.xy, hi = lo + (s.near_size.xy - 1.) * s.near_grid.w, e = min(p - lo, hi - p);
        float in_ = min(e.x, e.y); h.x -= .6 * smoothstep(2., 12., in_) + 14. * smoothstep(30., 90., in_);
        // Small ridges: the silhouette of the far mountains must not look smoothed.
        float3 nn = normalize(float3(-h.y, 1., -h.z)); float steep = smoothstep(.90, .60, nn.y);
        float hd = mount.sample(s_rep0, p / MOUNT_T, level(2.)).b;
        h.x += steep * (hd - .5) * MOUNT_A * smoothstep(20., 260., -in_);
    } else {
        float2 lo = s.near_grid.xy, hi = lo + (s.near_size.xy - 1.) * s.near_grid.w;
        p = clamp(p, lo, hi);
        h = bspline(hn, s.near_grid, p);
        float2 e2 = min(p - lo, hi - p); float e = min(e2.x, e2.y);
        o.near_edge = e;
        if (s.lod.w > 0. && n.z < .6) { float2 w = trail_w(f, p); h.x += trail_h(trail_at(tr0, tr1, w, p)); }
    }
    o.w = float3(p.x, h.x, p.y); o.grad = h.yz;
    o.pos = f.view_proj * float4(o.w, 1);
    o.cur = f.view_proj_nj * float4(o.w, 1); o.prev = f.prev_view_proj_nj * float4(o.w, 1);
    return o;
}

// Glints: a cell about a pixel in size, with one crystal and a soft spot inside. Two adjacent scales are
// blended, so nothing jumps in motion.
inline float glint_layer(float2 p, float cs, float3 v, float3 l, float px) {
    float2 g = p / cs; float4 h = hash24(g);
    if (h.x < .80) return 0.;
    float2 d = (fract(g) - .5 - (h.yz - .5) * .5) * cs; float r = max(px * .95, cs * .24);
    float spot = exp(-dot(d, d) / (r * r));
    float4 q = hash24(g + 711.);
    float3 fn = normalize(float3(q.x * 2. - 1., q.y * 1.4 + .15, q.z * 2. - 1.)), hv = normalize(v + l);
    float a = max(dot(fn, hv), 0.); a *= a; a *= a; a *= a; a *= a; a *= a; // ^32
    return spot * a * a * (.4 + 1.6 * q.w * q.w);
}
inline float glints(float2 p, float3 v, float3 l, float t) {
    float px = t * .0011, e = log2(max(px, .0012) * 2.6), lv = floor(e), k = e - lv;
    return glint_layer(p, exp2(lv), v, l, px) * (1. - k) + glint_layer(p + 37.7, exp2(lv + 1.), v, l, px) * k;
}

struct Maps {
    depth2d_array<float> shadow [[texture(2)]];
    texture2d<float> detail [[texture(3)]];
    texture2d<float> noise [[texture(4)]];
    texture2d<float> near_grad [[texture(5)]];
    texture2d<float> surface [[texture(6)]];
    texture2d<float> sun_h [[texture(7)]];
    texture2d<float> tree_h [[texture(8)]];
    texture2d<float> tr0 [[texture(9)]];
    texture2d<float> tr1 [[texture(10)]];
    texture2d<float> lamp_map [[texture(11)]];
    texture2d<float> lamp_dir [[texture(12)]];
    texture2d<float> far_grad [[texture(13)]];
    texture2d<float> far_sun [[texture(14)]];
    texture2d<float> cover [[texture(15)]];
    texture2d<float> mount [[texture(19)]];
    texture2d<float> blue [[texture(20)]];
};

// Slope from the tile: r, g are stored with an offset (see tile_grad).
inline float4 unpack(float4 t, float range) { return float4((t.rg - 512. / 1023.) * (2. * range), t.b, 0.); }

inline float3 rock_albedo(Maps m, float3 p, float bias_) {
    float2 q = float2(dot(p.xz, float2(.8, .6)), p.y);
    float st = m.noise.sample(s_two, float2(q.x * .010, q.y * .055), bias(bias_)).r;
    float cr = m.noise.sample(s_two, q * .11, bias(bias_)).b;
    return mix(float3(.13, .105, .11), float3(.27, .215, .20), saturate(st * 1.5 - .25)) * (.62 + .7 * cr);
}

// Soft shadow of the rider from the lamps: rays to the lamps are tested against three capsules.
inline float caps_occ(float3 p, float3 d, float len, float3 a, float3 b, float r) {
    // Closest distance between the ray and a body segment.
    float3 u = d, v = b - a, w = p - a; float bb = dot(u, v), c = dot(v, v), dd = dot(u, w), e = dot(v, w), D = c - bb * bb;
    float tc = clamp(D > 1e-4 ? (e - bb * dd) / D : 0., 0., 1.), sc = clamp(dot(a + v * tc - p, u), 0., len);
    float dist = length(p + u * sc - (a + v * tc)); float pen = .03 + sc * .05;
    return smoothstep(r - pen, r + pen, dist);
}

// The aurora deep in the ice: a curtain without thin rays, because ice blurs the reflection vertically
// anyway. One sample for the fold and one for brightness, no loop. The azimuth, the movement of the folds and
// the colours match the curtain in the sky (sky.metal, aurora), so the bands lie below their own rays.
inline float3 ice_aurora(texture2d<float> noise, constant Frame &f, float3 r) {
    float flat_ = max(length(r.xz), .02), h = r.y / flat_, a = atan2(r.x, r.z) / 6.2831853, t = f.eye.w;
    float2 w = noise.sample(s_rep0, float2(a * 2. + t * .00055, .21 + t * .0009), level(3.)).rg;
    float2 q = noise.sample(s_rep0, float2(a * 9. + w.x * .7 + t * .0016, .62 + t * .0021), level(2.)).rg;
    float x = (h * 4.7 * (1. + 2.3 * (w.x - .5) + .20 * (w.y - .5)) - .92) / 1.25;
    float up = smoothstep(-.55, .30, x) * exp(-max(x, 0.) * .75), ray = .20 + 1.35 * smoothstep(.32, .70, q.x);
    return mix(float3(.14, 1., .40), float3(.62, .34, 1.20), smoothstep(.15, 1.3, x)) * (up * ray * f.air.w);
}

// Terrain ice. The surface is smooth and reflects only the sky; all the depth is faked: the view is refracted
// and reads the crack tile at several depths, so a crack shows as a wall going down. The ice tile sits in the
// place of mount, which the near terrain does not need.
inline float3 ice_ground(Maps m, constant Frame &f, constant Scene &s, float3 p, float2 g, float3 v, float t, float noise, float sky, float scratch) {
    float mb = s.lod.z; float3 ng = normalize(float3(-g.x, 1., -g.y)), a = abs(ng); bool wall = a.y < .74; bool side = a.x > a.z;
    // A wall is seen from the side, the lake and the trough floor from above.
    float2 uv = wall ? float2(side ? p.z : p.x, p.y) : p.xz;
    float3 e1 = wall ? (side ? float3(0, 0, 1) : float3(1, 0, 0)) : float3(1, 0, 0), e2 = wall ? float3(0, 1, 0) : float3(0, 0, 1);
    float near_ = 1. - smoothstep(60., 160., t), nz = m.noise.sample(s_two, uv * .011, bias(mb)).r, nz2 = m.noise.sample(s_two, uv.yx * .047 + .3, bias(mb)).g;
    // Fine relief: a barely visible wave on the lake, washed-out grooves on the wall.
    float2 b1 = unpack(m.detail.sample(s_two, wall ? float2(uv.x * .21, uv.y * .05) : uv * .021, bias(mb)), 2.).rg, b2 = unpack(m.detail.sample(s_two, uv.yx * .16, bias(mb)), 2.).rg;
    float2 bump = wall ? b1 * 1.5 + b2 * .55 : b1 * .10 + b2 * .035; float3 n = normalize(ng + (e1 * bump.x + e2 * bump.y) * -1.);
    float nv = dot(n, v); if (nv < .03) { n = normalize(n + v * (.03 - nv)); nv = .03; }
    // The refracted view in surface axes: metres sideways per metre of depth.
    float3 in_ = refract(-v, n, .763); float down = max(-dot(in_, ng), .35); float2 dir = float2(dot(in_, e1), dot(in_, e2)) / down;
    float crack = 0., fine = 0., air = 0.; float2x2 turn = float2x2(float2(.83, .56), float2(-.56, .83));
    float broken = smoothstep(.36, .56, nz2); // the crack network is patchy: in places the ice is clear for many metres
    float2 net = wall ? float2(9., 34.) : float2(16.); float open = net.x * .0625, px = max(t * .0011 / clamp(nv, .14, 1.), .007), bevel = 0.;
    if (near_ > 0.) {
        // Four depth slices shifted by noise: smoothing over frames merges them into a solid wall.
        for (int i = 0; i < 4; i++) {
            float d = (float(i) + noise) * .11, w = .022 + .045 * d; float r = m.mount.sample(s_two, (uv + dir * d) / net, bias(mb - 1.)).r * open; // metres to the crack
            crack = max(crack, saturate((w + px - r) / px * .5) * exp(-d * 4.6) * saturate(w / px));
        }
        float2 q = turn * uv; float2 qd = turn * dir;
        float r2 = m.mount.sample(s_two, (q + qd * .05) / 9.4, bias(mb)).g * .214; fine = saturate(1. - r2 / max(t * .0011, .007)) * broken * saturate(9. / t);
        // A wall splits in columns: each crack has a bevelled edge.
        if (wall) { float o = .012; bevel = (m.mount.sample(s_two, uv / net + float2(o, 0), bias(mb)).r - m.mount.sample(s_two, uv / net - float2(o, 0), bias(mb)).r) * near_; n = normalize(n - e1 * bevel * 1.1); }
        air = m.mount.sample(s_two, (q + qd * .30) / 6.7 + .4, bias(mb)).b * smoothstep(.52, .66, nz) * near_ * (wall ? 0. : .38);
    }
    crack *= mix(.55, 1., broken) * near_ * (1. - smoothstep(.06, .22, px));
    float milk = m.mount.sample(s_two, (uv + dir * .9) / 33., bias(mb)).a; milk = smoothstep(.34, .74, milk + .35 * (nz - .5));
    // Annual layers of the wall: bands of clear and bubbly ice.
    float band = 0.; if (wall) { float y = p.y * .62 + 3.5 * nz + .06 * (p.x + p.z); band = smoothstep(.15, .95, sin(y * 2.1) * .5 + sin(y * 5.3 + 1.7) * .3 + .4 * (nz2 - .3)); milk = max(milk * .8, band * .75); }
    float3 deep = wall ? float3(.004, .130, .290) : float3(.006, .070, .115), pale = wall ? float3(.110, .470, .680) : float3(.060, .290, .390);
    // The trough floor is not a lake: it is the same glacier, only polished, so it is bluer and reflects
    // less.
    float bed = wall ? 0. : smoothstep(.992, .974, a.y); deep = mix(deep, float3(.008, .150, .290), bed); pale = mix(pale, float3(.130, .460, .640), bed);
    float3 body = mix(deep, pale, milk);
    float3 up = sky_irr(s, wall ? normalize(n + float3(0, .4, 0)) : n), c = body * up * sky;
    if (wall) c *= 1. - .55 * crack; // no light in a wall crack, the deepest blue is there
    // Under the grotto's vault the floor is lit by sun that has passed through the ice.
    if (SUN) c += f.sun_color.rgb * float3(.012, .045, .060) * (.35 + milk) * (1. - smoothstep(.50, .75, sky));
    // Cracks and bubbles are white but seen through the bulk, so they are colder than snow.
    float white = saturate(crack * (wall ? 0. : 1.1) + fine * .30 + air * .55 + scratch * .35);
    c = mix(c, float3(.60, .78, .86) * up * sky, white * .72);
    float sun_vis = 0.; float3 l = f.sun_dir.xyz;
    if (SUN) {
        float hz = m.sun_h.sample(s_cl0, grid_uv(s.sunh_grid, s.sunh_size, p.xz)).r, over = hz - f.sun_dir.w; float vis = 1. - smoothstep(-.014, .014, over);
        if (vis > .003) {
            float4 q = cascade_pos(f, s, p, ng, noise); float far_t = 1.;
            if (q.w < 0. || q.w > 1.5) { float th = m.tree_h.sample(s_cl0, grid_uv(s.tree_grid, s.tree_size, p.xz)).r; far_t = horizon_vis(f.sun_dir.w, th, .018); if (q.w > 1.5) far_t = mix(1., far_t, smoothstep(.36, .46, max(abs(q.x - .5), abs(q.y - .5)))); }
            sun_vis = vis * far_t * (q.w < 0. ? 1. : shadow_soft(s, m.shadow, q, noise, 5));
        }
        float nl = dot(n, l), wrap = max((nl + .30) / 1.30, 0.);
        c += f.sun_color.rgb * sun_vis * (mix(body, float3(.60, .78, .86), white * .6) * wrap / 3.14159265);
        // The low sun shines through the crest: the thinner the ice between it and the eye, the warmer and
        // brighter. The blue stays at the foot.
        if (wall) {
            float thin = exp(-max(over, 0.) * 3.0) * smoothstep(-.35, .25, dot(-v, l) + .35 * (1. - abs(dot(ng, l)))) * (1. - vis);
            float3 tint = mix(float3(.012, .36, .60), float3(.90, .74, .46), exp(-max(over, 0.) * 26.));
            c += f.sun_color.rgb * tint * thin * (.10 + .16 * milk + .10 * crack + .16 * exp(-max(over, 0.) * 26.));
        }
    }
    // The sky in the reflection, or the ice itself under the vault: near the horizon the ice becomes a mirror
    // of the sunset.
    float3 r = reflect(-v, n); r.y = abs(r.y); float fr = .022 + .978 * pow5(1. - max(nv, 0.)); if (wall) fr *= .60 * smoothstep(.05, .55, r.y); fr *= 1. - .55 * bed;
    c = c * (1. - fr) + mix(float3(.030, .150, .210), sky_base(f, r), smoothstep(.40, .85, sky)) * fr;
    // At night the lake holds the aurora and the moon's path. Ice catches them more weakly than the sunset,
    // so the reflection is slightly boosted, or it would not show.
    if (f.misc.x > 1. || f.air.w > 0.) {
        float open = smoothstep(.40, .85, sky) * (1. - .7 * white) * (wall ? .35 : 1.); float3 night = 0.;
        if (f.air.w > 0.) night += ice_aurora(m.noise, f, r) * (.04 + .34 * fr);
        float3 h = normalize(v + l); float glint = min(ggx(max(dot(n, h), 0.), .13), 30.) * (.022 + .978 * pow5(1. - max(dot(v, h), 0.)));
        night += float3(1., .82, .58) * (glint * .11 * smoothstep(1., 1.5, f.misc.x) * f.misc.y); c += night * open;
    }
    if (SUN && sun_vis > .003) { float3 h = normalize(v + l); float rough = wall ? .26 : .15 + .10 * milk; c += f.sun_color.rgb * sun_vis * min(ggx(max(dot(n, h), 0.), rough), 30.) * (.022 + .978 * pow5(1. - max(dot(v, h), 0.))) * .25 * max(dot(n, l), 0.); }
    if (LAMPS && s.lamp_color.w > 0.) {
        float2 lu = grid_uv(s.lamp_grid, s.lamp_size, p.xz);
        if (all(lu > 0.) && all(lu < 1.)) {
            float e = m.lamp_map.sample(s_cl0, lu).r; float4 ld = m.lamp_dir.sample(s_cl0, lu); e *= lamp_wave(f, ld.w);
            // Lamp light spreads through the bulk, and on the surface it stretches towards the eye as a path.
            if (e > .002) { float3 d = normalize(ld.xyz + float3(0, 1e-3, 0)), h = normalize(v + d); c += s.lamp_color.rgb * e * (mix(body, float3(.7, .8, .85), max(white, .12)) / 3.14159265 + min(ggx(max(dot(n, h), 0.), .24), 12.) * (.03 + .97 * pow5(1. - max(dot(v, h), 0.))) * .25); }
        }
    }
    for (int i = 0; i < int(f.wind.w); i++) {
        if (i == 1) i = max(int(f.wind.w) - int(s.extra.w), 1); if (i >= int(f.wind.w)) break;
        float3 d = f.near_lamps[i].pos.xyz - p; float d2 = dot(d, d) + .02; if (d2 > 400.) continue;
        c += body * f.near_lamps[i].color.rgb * f.near_lamps[i].pos.w * max(dot(n, d) * rsqrt(d2) + .12, 0.) / d2 * (1. - smoothstep(200., 400., d2)) / 3.14159265;
    }
    // The rider hides the sky from the ice below.
    float3 rd = p - f.rider.xyz; float r2 = dot(rd.xz, rd.xz);
    if (r2 < 9.) { float hgt = max(-rd.y - .55, 0.); c *= 1. - .50 * exp(-r2 / (.10 + .22 * hgt * hgt + .12)) / (1. + 1.6 * hgt * hgt); }
    return c;
}

fragment GOut terrain_fs(TV in [[stage_in]], constant Frame &f [[buffer(1)]], constant Scene &s [[buffer(2)]], constant float4 *body [[buffer(4)]], const device float2 *groom [[buffer(5)]], Maps m) {
    float3 p = in.w, ev = f.eye.xyz - p; float t = length(ev); float3 v = ev / t;
    float noise = blue(m.blue, in.pos.xy, f.jitter.z), mb = s.lod.z;
    float3 rad; float alt = p.y - s.valley.x;
    if (FAR) {
        float2 uv = grid_uv(s.far_grid, s.far_size, p.xz);
        float2 g = m.far_grad.sample(s_cl, uv, bias(mb)).rg;
        float steep = smoothstep(.90, .60, rsqrt(1. + dot(g, g)));
        // Couloirs and ribs: the same relief that displaces the vertices, but accurate to the pixel.
        float3 d1 = unpack(m.mount.sample(s_two, p.xz / MOUNT_T, bias(mb)), 32.).rgb, d2 = unpack(m.mount.sample(s_two, p.zx / 230. + .37, bias(mb)), 32.).rgb;
        g += d1.rg * (MOUNT_A / MOUNT_T) * (.12 + .88 * steep) + float2(d2.g, d2.r) * (14. / 230.) * (.20 + .80 * steep);
        float3 n = normalize(float3(-g.x, 1., -g.y));
        float nz = m.noise.sample(s_two, p.xz * .0016, bias(mb)).r, nz2 = m.noise.sample(s_two, p.zx * .0075, bias(mb)).r;
        float rk = smoothstep(.70, .55, n.y + .20 * (nz - .5) + .16 * (nz2 - .5));
        if (rk > .01) {
            // On a wall snow holds on ledges (a pattern projected from the side, stretched along the layers)
            // and in couloirs, where the relief is concave.
            float side = dot(p.xz, float2(.8, .6)); float sh = m.noise.sample(s_two, float2(side * .0021 + p.y * .0011, p.y * .0050 - side * .0007), bias(mb)).r, sh2 = m.noise.sample(s_two, float2(side * .0105 - p.y * .003, p.y * .0170 + side * .002), bias(mb)).r;
            float hold = smoothstep(.44, .60, sh * .55 + sh2 * .45 + (.50 - d1.b) * .80 + (.45 - d2.b) * .45) * smoothstep(.16, .40, n.y); rk *= 1. - .92 * hold;
        }
        Surf u; u.albedo = float3(.9, .925, .96); u.sss = .35 * (1. - rk); u.rough = .62; u.sheen = 0.; u.ao = 1.; u.emissive = 0.; u.snow = 1. - rk;
        if (rk > .01) u.albedo = mix(u.albedo, rock_albedo(m, p * .12, mb), rk);
        // Forest: nearby it is drawn by tree cards, far away it turns into the slope's tone with a pattern of
        // crowns.
        float cov = m.cover.sample(s_cl, half_uv(s.far_grid, s.far_half, p.xz)).r * smoothstep(900., 2100., t);
        if (cov > .01) {
            float2 c = p.xz / 13. + float2(nz, nz2) * 11.; float4 h = hash24(c); float fw = max(length(fwidth(c)), 1e-3);
            float dotp = smoothstep(.55, .18, length((fract(c) - .5 - (h.yz - .5) * .4) * float2(1., .55)));
            float tr = mix(step(h.x, cov) * dotp, cov * .62, saturate(fw * 1.3 - .25));
            u.albedo = mix(u.albedo, float3(.075, .085, .10), tr * .92); u.sss *= 1. - tr;
        }
        float fh = m.far_sun.sample(s_cl0, grid_uv(s.fsun_grid, s.fsun_size, p.xz)).r;
        float3 irr = sky_irr(s, n);
        rad = u.albedo * irr;
        float lift = s.alpen.w * sqrt(max(alt, 0.));
        float vis = horizon_vis(f.sun_dir.w + lift * .35, fh, .02);
        if (SUN) rad += sun_light(f, u, n, v, vis);
        // Alpenglow: the peaks still see the sun when the valley is already in shadow.
        float nl = max((dot(n, normalize(float3(f.sun_dir.x, .10, f.sun_dir.z))) + .25) / 1.25, 0.);
        rad += u.albedo * s.alpen.rgb * nl * smoothstep(-.02, .03, f.sun_dir.w + lift - max(fh, -.02)) * smoothstep(250., 1000., alt);
    } else {
        float2 uv = half_uv(s.near_grid, s.near_half, p.xz);
        float2 g = mix(in.grad, m.near_grad.sample(s_cl, uv, bias(mb)).rg, smoothstep(16., 40., t));
        float4 sf = m.surface.sample(s_cl, uv);
        float groomed = smoothstep(.25, .75, sf.r), rock = sf.b, sky = sf.a;
        float nyb = rsqrt(1. + dot(g, g));
        float ic = 0.;
        if (ICE && sf.g > .01) {
            // The border with the snow is ragged: drifting snow lies in tongues, not along the map's cells.
            float i1 = m.noise.sample(s_two, float2(p.x * .094 + p.z * .02, p.z * .041), bias(mb)).r, i2 = m.noise.sample(s_two, p.xz * .43, bias(mb)).g;
            ic = smoothstep(.44, .56, sf.g + .62 * (i1 - .47) + .30 * (i2 - .47));
        }
        float3 frozen = 0.;
        if (ICE && ic > .004) {
            float2 iw = trail_w(f, p.xz); float cut = 0.; if (s.lod.w > 0. && iw.y > 0. && t < 80.) cut = .45 * smoothstep(.03, .22, trail_at(m.tr0, m.tr1, iw, p.xz).r);
            frozen = ice_ground(m, f, s, p, g, v, t, noise, sky, cut);
            if (ic > .996) { GOut o; o.color = float4(frozen, 1); o.motion = motion_px(f, in.cur, in.prev); o.depth = 1. / in.pos.w; return o; }
        }
        // Micro-relief: two rotations of one tile with incommensurate scales and a mask, so the repeat does
        // not show.
        float2 a1 = float2x2(float2(.9, -.42), float2(.42, .9)) * p.xz, a2 = float2x2(float2(.73, .68), float2(-.68, .73)) * p.xz;
        float mask = m.noise.sample(s_two, p.xz * .0065).r;
        float4 da = unpack(m.detail.sample(s_rep, a1 * .080, bias(mb)), 2.), db = unpack(m.detail.sample(s_two, a2 * .0233, bias(mb)), 2.);
        float2 dg = float2(.9 * da.r + .42 * -da.g, .42 * da.r + .9 * da.g) * mix(1.7, 1.0, mask);
        dg += float2(.73 * db.r + .68 * db.g, .73 * db.g - .68 * db.r) * .16 * mix(.4, 1.2, mask);
        // Grain: centimetre-scale roughness that mips average out far away.
        float2 gr = m.noise.sample(s_two, p.xz * 1.93, bias(mb)).rg - .485; dg += gr * .40;
        float rough = .6, cav = 1. - .12 * saturate(.5 - da.b);
        // Corduroy: ridges along the course. The amplitude fades when a stripe is thinner than a pixel.
        if (groomed > .01) {
            float gz = clamp((p.z - s.groom.x) * s.groom.y, 0., s.groom.z - 1.01); uint gi = uint(gz); float2 ga = mix(groom[gi], groom[gi + 1], gz - float(gi));
            float cs = rsqrt(1. + ga.y * ga.y); float c = (p.x - ga.x) * cs;
            float lane = c / 5.2 + .013 * sin(p.z * .21), li = floor(lane), lf = lane - li;
            float cc = c + .035 * sin(p.z * .37 + li * 2.1) + li * .07;
            float ph = cc * (6.2831853 / .135), fw = length(float2(dfdx(ph), dfdy(ph)));
            float am = exp(-sq(fw * .60)) * (.75 + .5 * da.b) * mix(1., .55, smoothstep(6., 45., t));
            float sl = .50 * am * (cos(ph) + .28 * cos(2. * ph));
            float seam = (exp(-sq((lf - .03) / .012)) - exp(-sq((lf - .055) / .012))) * .28 * (1. - smoothstep(20., 70., t));
            dg = mix(dg, dg * .30, groomed);
            dg += float2(cs, -cs * ga.y) * (sl + seam) * groomed;
            // Corduroy grooves see less of the sky: without this it vanishes in diffuse light.
            cav = 1. - (.22 - .22 * sin(ph)) * am * groomed;
        }
        float2 tw = trail_w(f, p.xz); float ts = 1., tao = 1., fresh = 0.; float4 tc = 0.;
        if (s.lod.w > 0. && tw.y > 0. && t < 120.) {
            tc = trail_at(m.tr0, m.tr1, tw, p.xz); fresh = tc.a;
            float e = tw.x > .5 ? .04 : .16;
            float hx = trail_h(trail_at(m.tr0, m.tr1, tw, p.xz + float2(e, 0))) - trail_h(trail_at(m.tr0, m.tr1, tw, p.xz - float2(e, 0)));
            float hz = trail_h(trail_at(m.tr0, m.tr1, tw, p.xz + float2(0, e))) - trail_h(trail_at(m.tr0, m.tr1, tw, p.xz - float2(0, e)));
            float2 tg = clamp(float2(hx, hz) / (2. * e), -1.6, 1.6);
            float used = saturate(tc.r * 6. + tc.g * 3.);
            // Inside the track the snow is pressed by the board, with clumps along the edges.
            dg = mix(dg, dg * .35, saturate(tc.r * 5.));
            float2 lump = unpack(m.detail.sample(s_two, p.xz * .43, bias(mb)), 2.).rg;
            dg += tg + lump * tc.b * 2.6;
            tao = 1. - .62 * smoothstep(.05, .60, tc.r);
            // Self-shadowing of the groove: a short march over the trail height towards the sun.
            if (SUN && used + tw.x > .02 && t < 60.) {
                float2 az = normalize(f.sun_dir.xz); float rel = f.sun_dir.w - dot(g, az), h0 = trail_h(tc) + .010; float occ = 0., q = .050;
                // The steps grow, and the contribution fades out towards the end of the ray: a cut-off
                // exactly at its length drew teeth along the shadow's edge and rings around the clumps.
                for (int i = 0; i < 8; i++, q *= 1.5) { float hq = trail_h(trail_at(m.tr0, m.tr1, tw, p.xz + az * q)); occ = max(occ, saturate((hq - h0 - rel * q) / (.018 + .09 * q)) * (1. - smoothstep(.25, 1.1, q))); }
                ts = 1. - saturate(occ);
            }
        }
        float2 gd = g + dg;
        // Rocks: exposed rock from the world's map and on steep slopes.
        float rk = 0.;
        if (rock > .02 || nyb < .80) { // clean gentle snow does not need the rock noise
            float rn = m.noise.sample(s_two, p.xz * .071, bias(mb)).r, rn2 = m.noise.sample(s_two, p.zx * .31, bias(mb)).b;
            rk = saturate(smoothstep(.30, .55, rock + .55 * (rn - .5) + .20 * (rn2 - .5)) + smoothstep(.66, .52, nyb + .16 * (rn - .5) + .10 * (rn2 - .5)));
            rk *= 1. - smoothstep(.35, .75, da.b * .6 + rn * .5) * .55 * smoothstep(.45, .8, nyb);
            if (ICE) rk *= smoothstep(.02, .20, rock) * (1. - smoothstep(.05, .30, sf.g)); // on the glacier steepness means ice, not rock
            if (rk > .01) { float2 r2 = unpack(m.detail.sample(s_two, float2(p.x + p.z, p.y * 1.7) * .11, bias(mb)), 2.).rg; gd = mix(gd, g * 1.05 + r2 * 2.4, rk); }
        }
        float3 n = normalize(float3(-gd.x, 1., -gd.y)), ng = normalize(float3(-g.x, 1., -g.y));
        // Microfacets tilted away from the view are not visible: otherwise snow turns black at grazing
        // angles.
        float nv = dot(n, v); if (nv < .04) n = normalize(n + v * (.04 - nv));
        Surf u; u.albedo = float3(.9, .925, .96); u.rough = rough; u.sss = .35; u.sheen = 0.; u.emissive = 0.; u.snow = 1.; u.ao = sky;
        u.albedo = mix(u.albedo, float3(.87, .90, .95), saturate(fresh * tc.b));
        if (rk > .01) { u.albedo = mix(u.albedo, rock_albedo(m, p, mb), rk); u.sss *= 1. - rk; u.rough = mix(u.rough, .8, rk); u.snow = 1. - rk; }

        // The rider's contact shadow from the sky.
        float3 rd = p - f.rider.xyz; float ao = u.ao * tao * cav, shade = 1.; float r2 = dot(rd.xz, rd.xz);
        for (int i = max(int(f.wind.w) - int(s.extra.w), 1); i < int(f.wind.w); i++) {
            int k = int(f.near_lamps[i].color.w); if (k == 0) continue;
            float3 q = p - body[k].xyz; float c = dot(q.xz, q.xz); if (c < 4.) ao *= 1. - .55 * exp(-c / .16);
        }
        if (r2 < 9.) { float hgt = max(-rd.y - .55, 0.); ao *= 1. - .55 * exp(-r2 / (.10 + .22 * hgt * hgt + .12)) / (1. + 1.6 * hgt * hgt); }
        if (s.bear.w > 0.) { float3 bd = p - s.bear.xyz; float b2 = dot(bd.xz, bd.xz); if (b2 < 17.) { float up = max(-bd.y - .1, 0.); ao *= 1. - .60 * exp(-b2 / 1.6) / (1. + 1.6 * up * up); } }
        // Low rails hide the sky from the snow below them: without this they seem to float in the dark.
        if (t < 80.) for (int i = 0; i < 6 && s.rails[i + 1].z > 0.; i += 2) {
            float2 ra = s.rails[i].xy, rb = s.rails[i].zw - ra, rq = p.xz - ra; float rl2 = dot(rb, rb), ru = dot(rq, rb) / rl2, rc = saturate(ru);
            float ril = rsqrt(rl2), across = dot(rq, float2(-rb.y, rb.x)) * ril - s.rails[i + 1].x * 4. * rc * (1. - rc), along = (ru - rc) * rl2 * ril;
            float rx = max(abs(across) - s.rails[i + 1].y, 0.); shade *= 1. - s.rails[i + 1].z * exp(-(rx * rx + along * along) / .15) * (1. - smoothstep(55., 80., t));
        }
        ao *= shade;
        // The avalanche wall hides half the sky: the snow in front of it turns darker and bluer.
        if (s.slide[2].x > .003) { float3 q = p - s.slide[0].xyz; float ah = dot(q, s.slide[1].xyz), lat = abs(dot(q.xz, float2(-s.slide[1].z, s.slide[1].x))); float k = exp(-max(ah, 0.) / (s.slide[1].w * 1.3)) * smoothstep(s.slide[0].w * 1.7, s.slide[0].w * .8, lat) * s.slide[2].x; ao *= 1. - .55 * k; }
        float3 irr = sky_irr(s, n);
        rad = u.albedo * irr * ao * mix(float3(1.), mix(float3(.95, .99, 1.05), float3(.70, .95, 1.16), saturate(f.sun_color.r * .25)), u.snow);
        float vis = 0.;
        if (SUN) {
            float hz = m.sun_h.sample(s_cl0, grid_uv(s.sunh_grid, s.sunh_size, p.xz)).r;
            vis = horizon_vis(f.sun_dir.w, hz, .014);
            if (vis > .003) {
                float4 q = cascade_pos(f, s, p, ng, noise);
                float far_t = 1.;
                if (q.w < 0. || q.w > 1.5) { // beyond the cascades tree shadows come from the baked map
                    float th = m.tree_h.sample(s_cl0, grid_uv(s.tree_grid, s.tree_size, p.xz)).r;
                    far_t = horizon_vis(f.sun_dir.w, th, .018);
                    if (q.w > 1.5) far_t = mix(1., far_t, smoothstep(.36, .46, max(abs(q.x - .5), abs(q.y - .5))));
                }
                vis *= far_t * (q.w < 0. ? 1. : shadow_soft(s, m.shadow, q, noise, 5)) * ts;
            }
            // The world's slopes are steeper than in the reference and almost face the sun: without a
            // correction the snow burns out.
            rad += sun_light(f, u, n, v, vis) * mix(float3(1.), float3(.93, .87, .74), u.snow);
            // Light that has passed through the top layer: a shadow on the snow warms softly at its border.
            if (t < 90. && vis > .01) rad += f.sun_color.rgb * vis * u.snow * (1. - .6 * saturate(tc.r * 4.)) * glints(p.xz, v, f.sun_dir.xyz, t) * s.extra.y * (1. - smoothstep(45., 90., t)) * 3.;
        }
        if (LAMPS && s.lamp_color.w > 0.) {
            float2 lu = grid_uv(s.lamp_grid, s.lamp_size, p.xz);
            if (all(lu > 0.) && all(lu < 1.)) {
                float e = m.lamp_map.sample(s_cl0, lu).r; float4 ld = m.lamp_dir.sample(s_cl0, lu);
                e *= lamp_wave(f, ld.w);
                if (e > .002) {
                    float3 dir = normalize(ld.xyz + float3(0, 1e-3, 0)); float k0 = max((dot(ng, dir) + .12) / 1.12, .05), k1 = max((dot(n, dir) + .12) / 1.12, 0.);
                    float ratio = mix(1., min(k1 / k0, 2.6), saturate(length(ld.xyz) * 1.15));
                    // The rider's shadow from the nearest lamps.
                    if (r2 < 100.) {
                        float ws = 0., wv = 0.; int cnt = min(int(f.wind.w) - int(s.extra.w), 5);
                        for (int i = 1; i < cnt; i++) {
                            float3 dl = f.near_lamps[i].pos.xyz - p; float d2 = dot(dl, dl), L = sqrt(d2); dl /= L; float w = f.near_lamps[i].pos.w * max(dot(ng, dl), 0.) / d2;
                            float o = min(caps_occ(p + ng * .02, dl, L, body[0].xyz, body[1].xyz, body[0].w), min(caps_occ(p + ng * .02, dl, L, body[2].xyz, body[3].xyz, body[2].w), caps_occ(p + ng * .02, dl, L, body[4].xyz, body[5].xyz, body[4].w)));
                            ws += w; wv += w * o;
                        }
                        if (ws > 0.) ratio *= mix(1., wv / ws, saturate(ws / max(e, 1e-3)));
                    }
                    float3 E = s.lamp_color.rgb * e * ratio;
                    rad += u.albedo * E / 3.14159265 * tao * shade * mix(1., cav, .7);
                    if (t < 40.) rad += E * u.snow * glints(p.xz, v, dir, t) * .9;
                }
            }
        }
        // Small lights and the headlights of a moving vehicle: the last of the nearby lamps, they cannot be
        // baked into the light map.
        for (int i = max(int(f.wind.w) - int(s.extra.w), 1); i < int(f.wind.w); i++) {
            float3 d = f.near_lamps[i].pos.xyz - p; float d2 = dot(d, d) + .02; if (d2 > 900.) continue;
            float nl = max((dot(n, d) * rsqrt(d2) + .12) / 1.12, 0.);
            // A torch: the number of the body carrying it. It casts that body's shadow and the rider's,
            // otherwise both float above the snow.
            int k = int(f.near_lamps[i].color.w);
            if (k > 0 && d2 < 160.) {
                float L = sqrt(d2); float3 dl = d / L, q = p + ng * .02; float o = caps_occ(q, dl, L, body[k].xyz, body[k + 1].xyz, body[k].w);
                if (r2 < 100.) o = min(o, min(caps_occ(q, dl, L, body[0].xyz, body[1].xyz, body[0].w), min(caps_occ(q, dl, L, body[2].xyz, body[3].xyz, body[2].w), caps_occ(q, dl, L, body[4].xyz, body[5].xyz, body[4].w))));
                nl *= mix(1., o, 1. - smoothstep(60., 160., d2));
            }
            rad += u.albedo * f.near_lamps[i].color.rgb * f.near_lamps[i].pos.w * nl / d2 * (1. - smoothstep(300., 900., d2)) / 3.14159265 * tao;
        }
        if (BEAM) {
            float4 b = beam_at(f, p);
            if (b.w > .002) {
                float3 E = BEAM_COLOR * b.w; rad += u.albedo * E * (beam_nl(n, b.xyz) / 3.14159265) * mix(1., cav, .8) * tao;
                if (t < 45.) rad += E * u.snow * glints(p.xz, v, b.xyz, t) * .35 * (1. - smoothstep(25., 45., t));
            }
        }
        // The torch on the backpack.
        {
            float3 d = f.near_lamps[0].pos.xyz - p; float d2 = dot(d, d) + .02;
            if (d2 < 60.) { float nl = dot(n, d) * rsqrt(d2); nl = max((nl + .12) / 1.12, 0.); rad += u.albedo * f.near_lamps[0].color.rgb * f.near_lamps[0].pos.w * nl / d2 * (1. - smoothstep(30., 60., d2)) / 3.14159265 * mix(.35, 1., smoothstep(.2, 1.4, sqrt(r2))); }
        }
        if (ICE) rad = mix(rad, frozen, ic);
    }
    GOut o; o.color = float4(rad, 1); o.motion = motion_px(f, in.cur, in.prev); o.depth = 1. / in.pos.w; return o;
}
