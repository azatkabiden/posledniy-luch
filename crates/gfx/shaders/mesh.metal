// Models: trees, props, the rider, bulbs; impostors and the far forest.
constant bool ALPHA [[function_constant(0)]];   // needle cards
constant bool DITHER [[function_constant(1)]];  // transition between levels
constant bool LAMPS [[function_constant(2)]];
constant bool SUN [[function_constant(3)]];
constant bool SKINNED [[function_constant(4)]];
constant bool ACTOR [[function_constant(5)]];   // moving: its own matrix, light from all nearby lamps
constant bool BEAM [[function_constant(6)]];    // the rider's torch beam
constant bool FUR = SKINNED && ACTOR;

// Layout = gfx::scatter::GpuInst.
struct Inst {
    packed_float3 pos; float scale;
    float2 rot;            // cos, sin
    float snow; float on_at;
    packed_float3 lamp_dir; float lamp;
};

constant float3 NEEDLE = float3(.034, .054, .036); // = models::tree::NEEDLE

struct MV {
    float4 pos [[position]];
    float3 w;
    half3 n;
    half3 albedo;
    half4 params;          // snow, glow, fur, AO
    half4 misc;            // roughness, sss, sun visibility from the map, lamp level
    half4 lamp;            // direction and irradiance
    float2 uv;
    float4 cur, prev;
    half fade;
    half load;             // snow load of a tree, -1 for other models, -3 ice, -4 glacier mass
};

inline float3 vn(VertexIn v) { return float3(char3(v.normal[0], v.normal[1], v.normal[2])) / 127.; }
inline float3 sway(float3 wind, float3 root, float time, float3 wd, float h) {
    // Slow sway of the trunk, fast tremble of the branches.
    float ph = dot(root.xz, float2(.13, .17)), sp = length(wind) + .15; float3 dir = wind / max(length(wind), 1e-3);
    float gust = .55 + .45 * sin(time * .7 + ph * .6);
    float a = wd.r * wd.r * (.010 * sp * gust + .006 * sin(time * 1.3 + ph)), b = wd.g * .012 * sp * sin(time * 3.1 + wd.b * 6.28 + ph);
    return h * (dir * (a + b * .5) + float3(0, b * .6, 0));
}

inline MV mesh_out(VertexIn v, Inst i, constant Frame &f, constant Scene &s, texture2d<float> sun_h, texture2d<float> lamp_map, texture2d<float> lamp_dir) {
    float3 l = float3(v.pos), n = vn(v); float c = i.rot.x, sn = i.rot.y;
    float3 r = float3(c * l.x + sn * l.z, l.y, -sn * l.x + c * l.z) * i.scale;
    float3 root = float3(i.pos), w = root + r, pw = w; float3 wd = float3(uchar3(v.wind[0], v.wind[1], v.wind[2])) / 255.;
    if (v.wind[0] + v.wind[1] > 0) { w += sway(f.wind.xyz, root, f.eye.w, wd, i.scale); pw += sway(f.wind.xyz, root, s.extra.x, wd, i.scale); }
    MV o; o.w = w; o.n = half3(c * n.x + sn * n.z, n.y, -sn * n.x + c * n.z);
    float4 al = float4(uchar4(v.albedo)) / 255., pr = float4(uchar4(v.params)) / 255.;
    // Snow load: on bare trees the snow at the vertices turns back into needles.
    o.albedo = half3(al.rgb * al.rgb); o.params = half4(pr);
    float on = i.on_at < -.5 ? f.misc.w : lamp_wave(f, i.on_at);
    float vis = 1.;
    if (SUN) { float h = sun_h.sample(s_cl0, grid_uv(s.sunh_grid, s.sunh_size, root.xz), level(0)).r; vis = horizon_vis(f.sun_dir.w + r.y * .0025, h, .02); }
    o.misc = half4(al.a, float(max(int(v.normal[3]), 0)) / 127., vis, on);
    o.lamp = half4(half3(float3(i.lamp_dir)), half(i.lamp * on));
    // Snow drifted around the base is lit by the same lamp map as the slope below it. One light for the whole
    // prop turned the mound under a post into a bright ellipse with a hard edge. Rails and the bridge are lit
    // by the map throughout: they are longer than a lamp's pool of light.
    bool mapped = i.snow < -1.5 && i.snow > -2.5;
    if (LAMPS && (mapped || (v.params[0] > 128 && v.wind[0] + v.wind[1] == 0))) {
        float k = mapped ? 1. : 1. - smoothstep(.20, .60, r.y); float2 lu = grid_uv(s.lamp_grid, s.lamp_size, w.xz);
        if (k > 0. && all(lu > 0.) && all(lu < 1.)) {
            float4 ld = lamp_dir.sample(s_cl0, lu, level(0)); float el = lamp_map.sample(s_cl0, lu, level(0)).r * lamp_wave(f, ld.w); float3 d = normalize(ld.xyz + float3(0, 1e-3, 0));
            // The map stores light already multiplied by the cosine of the slope: divide by it so as not to
            // count it twice. The light is almost diffuse, so its direction is softened towards the zenith.
            d = normalize(d + float3(0, 1.2, 0)); o.lamp = mix(o.lamp, half4(half3(d), half(el / max((d.y + .35) / 1.35, .3))), half(k)); if (!mapped) o.params.a = mix(o.params.a, 1.h, half(k));
        }
    }
    o.uv = float2(half2(v.uv));
    o.pos = f.view_proj * float4(w, 1); o.cur = f.view_proj_nj * float4(w, 1); o.prev = f.prev_view_proj_nj * float4(pw, 1);
    o.fade = 1.h; o.load = i.snow < -2.5 ? half(i.snow) : v.wind[0] + v.wind[1] > 0 ? half(max(i.snow, -1.)) : -1.h;
    return o;
}
vertex MV mesh_vs(uint vid [[vertex_id]], uint iid [[instance_id]], const device VertexIn *vb [[buffer(0)]], constant Frame &f [[buffer(1)]], constant Scene &s [[buffer(2)]],
    const device Inst *insts [[buffer(3)]], const device uint *list [[buffer(4)]], texture2d<float> sun_h [[texture(7)]], texture2d<float> lamp_map [[texture(11)]], texture2d<float> lamp_dir [[texture(12)]]) {
    uint e = list[iid]; MV o = mesh_out(vb[vid], insts[e & 0xffffffu], f, s, sun_h, lamp_map, lamp_dir);
    uint q = e >> 24; float fd = float(q & 127u) / 127.; o.fade = half(q & 128u ? -fd - .001 : fd); return o;
}
// Rails: their own geometry, so the instance is taken directly by index, without a visible list.
vertex MV rail_vs(uint vid [[vertex_id]], uint iid [[instance_id]], const device VertexIn *vb [[buffer(0)]], constant Frame &f [[buffer(1)]], constant Scene &s [[buffer(2)]],
    const device Inst *insts [[buffer(3)]], texture2d<float> sun_h [[texture(7)]], texture2d<float> lamp_map [[texture(11)]], texture2d<float> lamp_dir [[texture(12)]]) {
    return mesh_out(vb[vid], insts[iid], f, s, sun_h, lamp_map, lamp_dir);
}

// Layout = gfx::actors::ActorInst.
struct ActorInst { float4x4 cur, prev; float4 p; }; // x snow or a tag, y angular velocity, z model height, w glow
// A falling pine: the branches lag behind the trunk and tremble; once down, the wind hardly moves it.
inline float3 actor_pos(ActorInst i, VertexIn v, constant Frame &f, float time, thread float3 &pw) {
    float4 l = float4(float3(v.pos), 1); float3 w = (i.cur * l).xyz; pw = (i.prev * l).xyz;
    if (v.wind[0] + v.wind[1] > 0) {
        float3 wd = float3(uchar3(v.wind[0], v.wind[1], v.wind[2])) / 255., root = i.cur[3].xyz, lag = (w - pw) / max(f.jitter.w, .004); float up = saturate(normalize(i.cur[1].xyz).y), sp = min(abs(i.p.y), 1.5);
        lag *= min(.055, .9 / max(length(lag), 1e-3)) * wd.g; float3 shake = float3(sin(time * 23. + wd.b * 40.), sin(time * 29. + wd.b * 25.), cos(time * 19. + wd.b * 33.)) * (wd.g * sp * .05);
        float3 d = sway(f.wind.xyz, root, time, wd, i.p.z) * mix(.15, 1., up * up) - lag + shake; w += d; pw += d;
    }
    return w;
}
vertex MV actor_vs(uint vid [[vertex_id]], uint iid [[instance_id]], const device VertexIn *vb [[buffer(0)]], constant Frame &f [[buffer(1)]], constant Scene &s [[buffer(2)]], const device ActorInst *insts [[buffer(3)]], texture2d<float> sun_h [[texture(7)]]) {
    ActorInst i = insts[iid]; VertexIn v = vb[vid]; float3 pw, w = actor_pos(i, v, f, f.eye.w, pw);
    MV o; o.w = w; o.n = half3(normalize((i.cur * float4(vn(v), 0)).xyz)); float4 al = float4(uchar4(v.albedo)) / 255.; o.albedo = half3(al.rgb * al.rgb); o.params = half4(float4(uchar4(v.params)) / 255.);
    float vis = 1.; if (SUN) vis = horizon_vis(f.sun_dir.w + max(w.y - i.cur[3].y, 0.) * .0025, sun_h.sample(s_cl0, grid_uv(s.sunh_grid, s.sunh_size, i.cur[3].xz), level(0)).r, .02);
    o.misc = half4(al.a, float(max(int(v.normal[3]), 0)) / 127., vis, i.p.w); o.lamp = 0.; o.uv = float2(half2(v.uv));
    o.pos = f.view_proj * float4(w, 1); o.cur = f.view_proj_nj * float4(w, 1); o.prev = f.prev_view_proj_nj * float4(pw, 1); o.fade = 1.; o.load = i.p.x < -2.5 ? -3.h : v.wind[0] + v.wind[1] > 0 ? half(i.p.x) : -1.h; return o;
}

struct BearU { float4x4 cur[BEAR_BONES], prev[BEAR_BONES]; };
inline float3 bear_pos(constant BearU &k, bool old, float4 l, uchar4 j, float4 wt) { float3 w = 0.; for (int a = 0; a < 4; a++) if (wt[a] > 0.) w += wt[a] * ((old ? k.prev[j[a]] : k.cur[j[a]]) * l).xyz; return w; }
vertex MV bear_vs(uint vid [[vertex_id]], const device VertexIn *vb [[buffer(0)]], constant Frame &f [[buffer(1)]], constant Scene &s [[buffer(2)]], constant BearU &k [[buffer(3)]], const device uchar4 *skin [[buffer(4)]], texture2d<float> sun_h [[texture(7)]]) {
    VertexIn v = vb[vid]; float4 l = float4(float3(v.pos), 1); uchar4 j = skin[vid * 2]; float4 wt = float4(skin[vid * 2 + 1]) / 255.;
    float3 w = bear_pos(k, false, l, j, wt), pw = bear_pos(k, true, l, j, wt), n = normalize(bear_pos(k, false, float4(vn(v), 0), j, wt));
    MV o; o.w = w; o.n = half3(n); float4 al = float4(uchar4(v.albedo)) / 255.; o.albedo = half3(al.rgb * al.rgb); o.params = half4(float4(uchar4(v.params)) / 255.);
    float vis = 1.; if (SUN) vis = horizon_vis(f.sun_dir.w, sun_h.sample(s_cl0, grid_uv(s.sunh_grid, s.sunh_size, s.bear.xz), level(0)).r, .014);
    o.misc = half4(al.a, float(max(int(v.normal[3]), 0)) / 127., vis, 1.); o.lamp = 0.; o.uv = float2(half2(v.uv));
    o.pos = f.view_proj * float4(w, 1); o.cur = f.view_proj_nj * float4(w, 1); o.prev = f.prev_view_proj_nj * float4(pw, 1); o.fade = 1.; o.load = -1.; return o;
}

// Layout = gfx::uniforms::ClothU: this frame and the previous one.
struct Cloth { float4 flow; float4 root; }; // xyz direction of the air flow relative to the rider, w strength 0..1; xyz pelvis, w phase in periods
struct SkinU { float4x4 cur[BONES], prev[BONES]; Cloth cloth, cloth_prev; float4 dye[32]; }; // dye: multipliers of the outfit colours, core3d::outfits::dyes
// Cloth flutter: folds run along the clothes with the wind, and on the lee side they also billow. The
// frequencies relate as 8 : 13 : 21, so the phase can wrap every 8 periods without a jump. At speed that is
// 4, 7 and 11 Hz.
inline float3 flutter(Cloth c, VertexIn v, float3 w, thread float3 &n) {
    if (v.wind[0] == 0 || c.flow.w < .001) return w;
    float amp = float(v.wind[0]) / 255. * .025 * c.flow.w, s = dot(w - c.root.xyz, c.flow.xyz), ph = float(v.wind[2]) / 255. + dot(float3(v.pos), float3(1.1, .7, .9));
    float3 k = float3(1.9, 3.1, 5.2), a = 6.2831853 * (k * s + float3(ph, ph * 1.7, ph * 2.3) - c.root.w * float3(1., 1.625, 2.625)), m = float3(.58, .30, .12);
    float lee = dot(n, c.flow.xyz), d = dot(sin(a), m) + .45 * lee, slope = 6.2831853 * dot(cos(a), m * k) * amp;
    w += n * (d * amp); n = normalize(n - (c.flow.xyz - n * lee) * slope); return w; // turning the normal: a fold catches the light even when it moves by less than a pixel
}
vertex MV rider_vs(uint vid [[vertex_id]], const device VertexIn *vb [[buffer(0)]], constant Frame &f [[buffer(1)]], constant Scene &s [[buffer(2)]],
    constant SkinU &k [[buffer(3)]], const device uchar4 *skin [[buffer(4)]], texture2d<float> sun_h [[texture(7)]]) {
    VertexIn v = vb[vid]; float4 l = float4(float3(v.pos), 1); uchar4 j = skin[vid * 2]; float4 wt = float4(skin[vid * 2 + 1]) / 255.;
    float3 w = 0., pw = 0., n = 0., ln = vn(v);
    for (int a = 0; a < 4; a++) { if (wt[a] == 0.) continue; float4x4 m = k.cur[j[a]]; w += wt[a] * (m * l).xyz; pw += wt[a] * (k.prev[j[a]] * l).xyz; n += wt[a] * (m * float4(ln, 0)).xyz; }
    float3 pn_ = n = normalize(n); w = flutter(k.cloth, v, w, n); pw = flutter(k.cloth_prev, v, pw, pn_);
    MV o; o.w = w; o.n = half3(n); float4 al = float4(uchar4(v.albedo)) / 255.; o.albedo = half3(al.rgb * al.rgb * k.dye[v.wind[1] & 31].rgb); o.params = half4(float4(uchar4(v.params)) / 255.);
    float vis = 1.;
    if (SUN) vis = horizon_vis(f.sun_dir.w, sun_h.sample(s_cl0, grid_uv(s.sunh_grid, s.sunh_size, f.rider.xz), level(0)).r, .014);
    o.misc = half4(al.a, float(max(int(v.normal[3]), 0)) / 127., vis, 1.); o.lamp = 0.; o.uv = 0.;
    o.pos = f.view_proj * float4(w, 1); o.cur = f.view_proj_nj * float4(w, 1); o.prev = f.prev_view_proj_nj * float4(pw, 1); o.fade = 1.; o.load = -1.;
    return o;
}

// Ice: light enters, turns blue with thickness and leaves on the other side; on top there is a smooth crust
// reflecting the sky and the sun.
inline float3 ice(constant Frame &f, constant Scene &s, depth2d_array<float> sm, Surf u, float3 p, float3 n, float3 v, float hvis, float4 lamp, float noise, texture2d<float> noise_t) {
    // Frosty veins and cracks inside: the noise is seen through the surface, so it is shifted inwards along
    // the refracted ray.
    float3 in_ = refract(-v, n, .76), q = p + in_ * .35; float3 a = abs(n); float2 uv = a.y > max(a.x, a.z) ? q.xz : a.x > a.z ? q.zy : q.xy;
    float n1 = noise_t.sample(s_rep, uv * .21).r, n2 = noise_t.sample(s_rep, uv * .83 + .3).g, crack = smoothstep(.055, .0, abs(n1 - .5)) * .7 + smoothstep(.035, .0, abs(n2 - .5)) * .4, milk = saturate(.25 + (n1 - .4) * 1.3 + crack * .6);
    float nv = max(dot(n, v), 0.), path = mix(.45, 2.1, nv) * (1.25 - .7 * milk); float3 T = exp(-path * float3(1.02, .42, .22)), body = mix(T, float3(.62, .80, .92), milk * .42);
    float3 c = body * (sky_irr(s, n) * .55 + sky_irr(s, normalize(in_ + float3(0, .5, 0))) * .55) * u.ao;
    float3 r = reflect(-v, n); r.y = abs(r.y); float fr = .035 + .965 * pow5(1. - nv); c = c * (1. - fr) + sky_base(f, r) * fr * .9 * u.ao;
    if (SUN && hvis > .003) {
        float4 cp = cascade_pos(f, s, p, n, noise); float vis = hvis * (cp.w < 0. ? 1. : shadow_soft(s, sm, cp, noise, 4)); float3 l = f.sun_dir.xyz, h = normalize(v + l); float nh = max(dot(n, h), 0.), th = max(dot(-v, normalize(l + n * .35)), 0.); th *= th;
        // Through the block the sun is visible even where the surface is in its own shadow.
        c += f.sun_color.rgb * hvis * T * (.05 + .55 * th * th) * mix(.35, 1., vis) * (.7 + .6 * milk);
        c += f.sun_color.rgb * vis * (body * max(dot(n, l), 0.) * .16 + min(ggx(nh, .16), 24.) * (.03 + .97 * pow5(1. - max(dot(v, h), 0.))) * .25 * max(dot(n, l), 0.));
    }
    if (LAMPS && lamp.w > .001) { float3 d = normalize(lamp.xyz + float3(0, 1e-3, 0)), h = normalize(v + d); c += s.lamp_color.rgb * lamp.w * (body * (.35 + .65 * max(dot(n, d), 0.)) / 3.14159 + min(ggx(max(dot(n, h), 0.), .2), 12.) * .02); }
    int cnt = int(f.wind.w), first = max(cnt - int(s.extra.w), 1);
    for (int i = first; i < cnt; i++) { float3 d = f.near_lamps[i].pos.xyz - p; float r2 = dot(d, d) + .05; if (r2 < 200.) c += f.near_lamps[i].color.rgb * f.near_lamps[i].pos.w / r2 * body * .3; }
    return c;
}
// Glacier mass: seracs and the grotto. The same blue as in the terrain walls (ice_ground): this ice is
// cloudier than a block, the sun gets lost in it, and only thin places light up.
inline float3 ice_deep(constant Frame &f, constant Scene &s, depth2d_array<float> sm, Surf u, float3 p, float3 n, float3 v, float hvis, float4 lamp, float noise, texture2d<float> noise_t) {
    float3 in_ = refract(-v, n, .763), q = p + in_ * .5, a = abs(n); float2 uv = a.y > max(a.x, a.z) ? q.xz : a.x > a.z ? q.zy : q.xy;
    float n1 = noise_t.sample(s_two, uv * .052).r, n2 = noise_t.sample(s_two, uv * .21 + .3).g, vein = smoothstep(.030, .0, abs(n2 - .47));
    float thin = saturate(dot(u.albedo, float3(.33)) * 1.9 - .12), milk = smoothstep(.36, .62, n1) * .65 + thin * .35, nv = max(dot(n, v), 0.);
    float3 body = mix(float3(.004, .125, .290), float3(.100, .450, .670), milk) + vein * float3(.05, .10, .11);
    float3 c = body * (sky_irr(s, n) * .7 + sky_irr(s, normalize(in_ + float3(0, .5, 0))) * .4) * u.ao;
    float3 r = reflect(-v, n); float fr = (.022 + .978 * pow5(1. - nv)) * .60 * smoothstep(.0, .5, r.y); c = c * (1. - fr) + sky_base(f, r) * fr * u.ao * u.ao;
    if (SUN && hvis > .003) {
        float4 cp = cascade_pos(f, s, p, n, noise); float vis = hvis * (cp.w < 0. ? 1. : shadow_soft(s, sm, cp, noise, 4)); float3 l = f.sun_dir.xyz, h = normalize(v + l); float nl = dot(n, l), th = saturate(.35 + .65 * dot(-v, l)) * saturate(.45 - .75 * nl);
        c += f.sun_color.rgb * vis * (body * max((nl + .3) / 1.3, 0.) / 3.14159265 + min(ggx(max(dot(n, h), 0.), .24), 16.) * (.022 + .978 * pow5(1. - max(dot(v, h), 0.))) * .25 * max(nl, 0.));
        // The sun on the far side: turquoise in the bulk, a warm edge where the ice is thin.
        c += f.sun_color.rgb * hvis * th * (mix(float3(.012, .33, .52), float3(.55, .62, .48), thin * thin * .8) * (.05 + .17 * milk + .10 * thin));
    }
    if (LAMPS && lamp.w > .001) { float3 d = normalize(lamp.xyz + float3(0, 1e-3, 0)); c += s.lamp_color.rgb * lamp.w * body * (.35 + .65 * max(dot(n, d), 0.)) / 3.14159265; }
    int cnt = int(f.wind.w), first = max(cnt - int(s.extra.w), 1);
    for (int i = first; i < cnt; i++) { float3 d = f.near_lamps[i].pos.xyz - p; float r2 = dot(d, d) + .05; if (r2 < 200.) c += f.near_lamps[i].color.rgb * f.near_lamps[i].pos.w / r2 * body * .3; }
    return c;
}
inline float3 light_all(constant Frame &f, constant Scene &s, depth2d_array<float> sm, Surf u, float3 p, float3 n, float3 v, float hvis, float4 lamp, float needle, float noise, bool lamps, bool sun, bool dyn) {
    float3 rad = u.albedo * sky_irr(s, n) * u.ao + u.emissive;
    if (sun && hvis > .003) {
        float4 q = cascade_pos(f, s, p, n, noise);
        float vis = hvis * (q.w < 0. ? 1. : shadow_soft(s, sm, q, noise, 4));
        rad += sun_light(f, u, n, v, vis);
        // Translucent needles and a halo of snow against the sun.
        float b = max(dot(-v, f.sun_dir.xyz), 0.); float b2 = b * b; float fr = 1. - abs(dot(n, v));
        rad += f.sun_color.rgb * vis * (u.albedo * needle * (.10 + .55 * b2 * b2) + u.snow * u.albedo * .10 * b2 * b2 * fr);
        // Fur is translucent against the sun: the animal's outline glows, as real fur does.
        if (FUR) { float e = fr * fr * (1. - .6 * u.snow); rad += f.sun_color.rgb * vis * e * (.07 + 1.05 * b2 * b) * float3(.54, .32, .16); }
    }
    if (FUR) { float e = 1. - abs(dot(n, v)); rad += sky_irr(s, normalize(n - v * .4)) * e * e * e * .42 * sqrt(u.albedo); }
    if (lamps && lamp.w > .001) rad += lamp_light(u, n, normalize(lamp.xyz + float3(0, 1e-3, 0)), s.lamp_color.rgb * lamp.w) * (.4 + .6 * u.ao);
    // Needles are loose: light gets inside a branch, so a tree in the beam is not flat but glows along the
    // edges of its boughs.
    if (BEAM) { float4 b = beam_at(f, p); if (b.w > .002) rad += BEAM_COLOR * b.w * (u.albedo * mix(max(dot(n, b.xyz), 0.), .55, needle * .6) / 3.14159265 + u.sheen * .02) * (.4 + .6 * u.ao); }
    // Dynamic lamps: the torch always, the others only for moving objects.
    int cnt = dyn ? int(f.wind.w) : 1;
    for (int i = 0; i < cnt; i++) {
        float3 d = f.near_lamps[i].pos.xyz - p; float r2 = dot(d, d) + .02; if (r2 > (i == 0 ? 40. : 900.)) continue;
        d *= rsqrt(r2); rad += lamp_light(u, n, d, f.near_lamps[i].color.rgb * (f.near_lamps[i].pos.w / r2));
    }
    return rad;
}

// Visibility of a branch up close: 0 right at the eye and on the line of sight to the rider, 1 farther away.
inline float near_fade(constant Frame &f, float3 p) {
    float3 a = p - f.eye.xyz, d = f.rider.xyz - f.eye.xyz; float L = length(d), s = clamp(dot(a, d) / L, 0., L);
    float side = length(a - d / L * s) + max(s - L + .8, 0.);
    return smoothstep(1.7, 3.1, length(a)) * smoothstep(.75, 1.7, side);
}

fragment GOut mesh_fs(MV in [[stage_in]], constant Frame &f [[buffer(1)]], constant Scene &s [[buffer(2)]], depth2d_array<float> sm [[texture(2)]], texture2d<float> noise_t [[texture(4)]], texture2d<float> atlas [[texture(16)]], texture2d<float> bn [[texture(20)]], bool front [[front_facing]]) {
    if (DITHER) {
        float nz = blue(bn, in.pos.xy, f.jitter.z), fd = float(in.fade); bool cut = fd < 0. ? nz < -fd : nz >= fd;
        // A tree right at the camera and the branches between it and the rider melt away. The shadow map is
        // not affected: the shadow on the snow stays whole. The edge tears along a pattern tied to the
        // branches, not to screen pixels, so nothing flickers or shimmers.
        if (in.load >= 0.h) {
            float k = near_fade(f, in.w);
            if (k < 1.) cut = cut || k * 1.12 < smoothstep(.30, .66, noise_t.sample(s_rep, float2(in.w.x + in.w.y * .7, in.w.z - in.w.y * .6) * .22).r) + nz * .12;
        }
        if (cut) discard_fragment();
    }
    float3 alb = float3(in.albedo); float needle = 0.;
    if (ALPHA) {
        float4 a = atlas.sample(s_cl, in.uv, bias(s.lod.z)); float2 sz = float2(atlas.get_width(), atlas.get_height());
        // Mips blur the coverage: the threshold is pulled towards half a pixel so that needles do not thin
        // out far away.
        float2 dx = dfdx(in.uv * sz), dy = dfdy(in.uv * sz); float lodv = max(0., .5 * log2(max(dot(dx, dx), dot(dy, dy))));
        if (a.a * (1. + lodv * .22) < .42) discard_fragment();
        alb *= a.rgb; needle = 1.;
    }
    float3 n = normalize(float3(in.n)), ev = f.eye.xyz - in.w; float t = length(ev); float3 v = ev / t;
    if (!ALPHA && !front) n = -n;
    // The edge of the snow on a bough is ragged: noise shifts the threshold, and a spruce low on snow shows
    // its needles.
    if (in.load >= 0.h && in.params.r > .02h) {
        float nz = noise_t.sample(s_rep, float2(in.w.x + in.w.z, in.w.y * 1.3 + in.w.x * .4) * .55).r;
        float k = smoothstep(-.06, .10, float(in.params.r) - .62 + (nz - .5) * .9 - (1. - float(in.load)) * .55);
        alb = mix(NEEDLE, float3(.88, .91, .95), k); in.params.r = half(k); in.params.b = half(.15 * (1. - k)); in.misc.y = half(.3 * k); needle = 1.;
    }
    Surf u; u.albedo = alb; u.rough = max(float(in.misc.x), .08); u.snow = in.params.r; u.sheen = in.params.b; u.sss = max(float(in.misc.y), .3 * u.snow); u.ao = in.params.a;
    needle *= 1. - u.snow;
    u.emissive = alb * float(in.params.g) * 16. * (SKINNED ? 1. : float(in.misc.w));
    float3 rad = light_all(f, s, sm, u, in.w, n, v, in.misc.z, float4(in.lamp), needle, blue(bn, in.pos.xy, f.jitter.z), LAMPS, SUN, SKINNED || ACTOR);
    if (in.load < -3.5h) rad = mix(ice_deep(f, s, sm, u, in.w, n, v, float(in.misc.z), float4(in.lamp), blue(bn, in.pos.xy, f.jitter.z), noise_t), rad, smoothstep(.25, .6, u.snow));
    else if (in.load < -1.5h) rad = mix(ice(f, s, sm, u, in.w, n, v, float(in.misc.z), float4(in.lamp), blue(bn, in.pos.xy, f.jitter.z), noise_t), rad, smoothstep(.25, .6, u.snow));
    // Smooth glass and varnish reflect the sky.
    if (u.rough < .3) { float3 r = reflect(-v, n); r.y = abs(r.y); float fr = .04 + .96 * pow5(1. - max(dot(n, v), 0.)); rad += sky_base(f, r) * (SKINNED && u.rough < .16 ? float3(1., .62, .36) * .55 : float3(fr) * .8) * (1. - u.rough * 2.); }
    GOut o; o.color = float4(rad, 1); o.motion = motion_px(f, in.cur, in.prev); o.depth = 1. / in.pos.w; return o;
}

// Glass: the scene behind it darkens slightly and takes its tint, with the sky reflected on top. The colour
// below comes from the tile, so each channel gets its own tint.
fragment float4 glass_fs(MV in [[stage_in]], float4 under [[color(0)]], constant Frame &f [[buffer(1)]], constant Scene &s [[buffer(2)]], texture2d<float> noise_t [[texture(4)]]) {
    float3 n = normalize(float3(in.n)), v = normalize(f.eye.xyz - in.w); if (dot(n, v) < 0.) n = -n;
    float nv = max(dot(n, v), 0.), fr = .04 + .96 * pow5(1. - nv), rough = float(in.misc.x); float3 r = reflect(-v, n); r.y = abs(r.y);
    // A slanting view travels farther through the glass.
    float3 c = under.rgb * pow(float3(in.albedo), float3(1. / max(nv, .35))) * (1. - fr);
    // Frost is matt and ragged: it glows with the sky and hides a little of what is behind the glass.
    float frost = saturate(rough * 1.6 * (.35 + 1.1 * smoothstep(.40, .68, noise_t.sample(s_rep, in.uv * .8).r)));
    c = mix(c, float3(.9, .93, .97) * sky_irr(s, n), frost * .45) + sky_base(f, r) * fr * (1. - frost * .7);
    float3 h = normalize(v + f.sun_dir.xyz); float a = max(rough, .05); c += f.sun_color.rgb * float(in.misc.z) * min(ggx(max(dot(n, h), 0.), a), 90.) * fr * .25 * max(dot(n, f.sun_dir.xyz), 0.);
    float k = in.fade < 0.h ? 1. + float(in.fade) : float(in.fade); return float4(mix(under.rgb, c, saturate(k)), 1);
}

// ---- sun shadows ----
struct SV { float4 pos [[position]]; float2 uv; };
inline float4 shadow_clip(float4x4 m, float3 p) { float4 q = m * float4(p, 1); return float4(q.xy * float2(2, -2) + float2(-1, 1), q.z, 1); }
vertex SV mesh_shadow_vs(uint vid [[vertex_id]], uint iid [[instance_id]], const device VertexIn *vb [[buffer(0)]], constant Frame &f [[buffer(1)]],
    const device Inst *insts [[buffer(3)]], const device uint *list [[buffer(4)]], constant uint &cas [[buffer(5)]]) {
    VertexIn v = vb[vid]; Inst i = insts[list[iid] & 0xffffffu]; float3 l = float3(v.pos); float c = i.rot.x, sn = i.rot.y;
    float3 w = float3(i.pos) + float3(c * l.x + sn * l.z, l.y, -sn * l.x + c * l.z) * i.scale;
    if (cas == 0 && v.wind[0] + v.wind[1] > 0) w += sway(f.wind.xyz, float3(i.pos), f.eye.w, float3(uchar3(v.wind[0], v.wind[1], v.wind[2])) / 255., i.scale);
    SV o; o.pos = shadow_clip(f.shadow[cas], w); o.uv = float2(half2(v.uv)); return o;
}
vertex SV rider_shadow_vs(uint vid [[vertex_id]], const device VertexIn *vb [[buffer(0)]], constant Frame &f [[buffer(1)]], constant SkinU &k [[buffer(3)]], const device uchar4 *skin [[buffer(4)]], constant uint &cas [[buffer(5)]]) {
    VertexIn v = vb[vid]; float4 l = float4(float3(v.pos), 1), ln = float4(vn(v), 0); uchar4 j = skin[vid * 2]; float4 wt = float4(skin[vid * 2 + 1]) / 255.; float3 w = 0., n = 0.;
    for (int a = 0; a < 4; a++) { w += wt[a] * (k.cur[j[a]] * l).xyz; n += wt[a] * (k.cur[j[a]] * ln).xyz; }
    n = normalize(n); w = flutter(k.cloth, v, w, n);
    SV o; o.pos = shadow_clip(f.shadow[cas], w); o.uv = 0.; return o;
}
vertex SV bear_shadow_vs(uint vid [[vertex_id]], const device VertexIn *vb [[buffer(0)]], constant Frame &f [[buffer(1)]], constant BearU &k [[buffer(3)]], const device uchar4 *skin [[buffer(4)]], constant uint &cas [[buffer(5)]]) {
    SV o; o.pos = shadow_clip(f.shadow[cas], bear_pos(k, false, float4(float3(vb[vid].pos), 1), skin[vid * 2], float4(skin[vid * 2 + 1]) / 255.)); o.uv = float2(half2(vb[vid].uv)); return o;
}
vertex SV rail_shadow_vs(uint vid [[vertex_id]], uint iid [[instance_id]], const device VertexIn *vb [[buffer(0)]], constant Frame &f [[buffer(1)]], const device Inst *insts [[buffer(3)]], constant uint &cas [[buffer(5)]]) {
    SV o; o.pos = shadow_clip(f.shadow[cas], float3(insts[iid].pos) + float3(vb[vid].pos)); o.uv = 0.; return o;
}
vertex SV actor_shadow_vs(uint vid [[vertex_id]], uint iid [[instance_id]], const device VertexIn *vb [[buffer(0)]], constant Frame &f [[buffer(1)]], const device ActorInst *insts [[buffer(3)]], constant uint &cas [[buffer(5)]]) {
    float3 pw; VertexIn v = vb[vid]; SV o; o.pos = shadow_clip(f.shadow[cas], actor_pos(insts[iid], v, f, f.eye.w, pw)); o.uv = float2(half2(v.uv)); return o;
}
fragment void shadow_alpha_fs(SV in [[stage_in]], texture2d<float> atlas [[texture(16)]]) { if (atlas.sample(s_cl0, in.uv).a < .35) discard_fragment(); }

// ---- impostor baking ----
struct BakeU { float4 view; float4 box; }; // cos sin of the turn; half-width, bottom, top, -
struct BV { float4 pos [[position]]; float3 l; float3 n; float3 a; float4 p; float2 uv; };
vertex BV bake_vs(uint vid [[vertex_id]], const device VertexIn *vb [[buffer(0)]], constant BakeU &b [[buffer(2)]]) {
    VertexIn v = vb[vid]; float3 l = float3(v.pos); float c = b.view.x, sn = b.view.y; BV o;
    // The view axis lies in the tree's horizontal plane at the turn angle.
    float3 right = float3(c, 0, -sn), back = float3(sn, 0, c);
    o.pos = float4(dot(l, right) / b.box.x, (l.y - b.box.y) / (b.box.z - b.box.y) * 2. - 1., .5 + .4 * dot(l, back) / b.box.x, 1);
    o.l = l; o.n = vn(v); float4 al = float4(uchar4(v.albedo)) / 255.; o.a = al.rgb * al.rgb; o.p = float4(uchar4(v.params)) / 255.; o.uv = float2(half2(v.uv)); return o;
}
struct BO { float4 a [[color(0)]]; float4 n [[color(1)]]; };
fragment BO bake_fs(BV in [[stage_in]], texture2d<float> noise_t [[texture(4)]], texture2d<float> atlas [[texture(16)]], bool front [[front_facing]]) {
    float3 a = in.a; if (ALPHA) { float4 t = atlas.sample(s_cl, in.uv); if (t.a < .4) discard_fragment(); a *= t.rgb; }
    float3 n = normalize(in.n); if (!ALPHA && !front) n = -n;
    // The same ragged snow edge as in mesh_fs, for a spruce of average height and average load.
    if (in.p.r > .02) { float3 w = in.l * 11.; float nz = noise_t.sample(s_rep, float2(w.x + w.z, w.y * 1.3 + w.x * .4) * .55, level(0)).r; in.p.r = smoothstep(-.06, .10, in.p.r - .62 + (nz - .5) * .9 - .14); a = mix(NEEDLE, float3(.88, .91, .95), in.p.r); }
    BO o; o.a = float4(sqrt(saturate(a)), 1); o.n = float4(n * .5 + .5, in.p.a * .5 + .5 * step(.5, in.p.r)); return o;
}

// ---- impostors ----
struct IV {
    float4 pos [[position]]; float3 w; float2 uv; float4 cur, prev; float yaw [[flat]]; // view angle in fractions of a snapshot
    half4 rot; half4 lamp; half vis; half fade; ushort slice [[flat]]; ushort kind [[flat]]; half tint; half3 q; // place in the crown: across, radius at this height, thickness in metres
};
constant float VIEWS = 16.;

vertex IV impostor_vs(uint vid [[vertex_id]], uint iid [[instance_id]], constant Frame &f [[buffer(1)]], constant Scene &s [[buffer(2)]],
    const device Inst *insts [[buffer(3)]], const device uint *list [[buffer(4)]], constant float4 *box [[buffer(5)]], constant uint &variant [[buffer(6)]],
    texture2d<float> sun_h [[texture(7)]], texture2d<float> tree_h [[texture(8)]]) {
    uint e = list[iid]; Inst i = insts[e & 0xffffffu]; float4 b = box[variant]; float2 q = float2(vid & 1, vid >> 1);
    float3 root = float3(i.pos), d = f.eye.xyz - root; float2 dh = normalize(d.xz); float3 right = float3(dh.y, 0, -dh.x);
    float3 w = root + (right * ((q.x * 2. - 1.) * b.x) + float3(0, mix(b.y, b.z, q.y), 0)) * i.scale;
    IV o; o.w = w; float hash = fract(root.x * .371 + root.z * .713);
    float yaw = atan2(dh.x, dh.y) - atan2(i.rot.y, i.rot.x) + 6.2831853;
    o.uv = float2(q.x, 1. - q.y); o.yaw = yaw / 6.2831853 * VIEWS; o.slice = variant; o.kind = 0; o.tint = half(.85 + .3 * hash);
    o.rot = half4(i.rot.x, i.rot.y, half(i.snow), 1); // w: neighbours' shadow for places outside the cascades
    float on = lamp_wave(f, i.on_at); o.lamp = half4(half3(float3(i.lamp_dir)), half(i.lamp * on));
    float vis = 1.; if (SUN) {
        float h = sun_h.sample(s_cl0, grid_uv(s.sunh_grid, s.sunh_size, root.xz), level(0)).r; float up = q.y * i.scale;
        vis = horizon_vis(f.sun_dir.w + up * .0025, h, .02);
        // The forest shades the bottom of the crown: the neighbours' horizon drops as the point gets higher.
        float2 az = normalize(f.sun_dir.xz); float th = tree_h.sample(s_cl0, grid_uv(s.tree_grid, s.tree_size, root.xz + az * b.x * i.scale * 1.2), level(0)).r;
        o.rot.w = half(mix(.25, 1., horizon_vis(f.sun_dir.w + up * .035, th, .10)));
    }
    o.vis = half(vis); o.q = half3(q.x * 2. - 1., 1.08 - q.y, b.x * i.scale);
    o.pos = f.view_proj * float4(w, 1); o.cur = f.view_proj_nj * float4(w, 1); o.prev = f.prev_view_proj_nj * float4(w, 1);
    uint fq = e >> 24; float fd = float(fq & 127u) / 127.; o.fade = half(fq & 128u ? -fd - .001 : fd);
    return o;
}

// Far forest: 16 bytes per tree, positions baked at startup.
struct FarTree { packed_float3 pos; uint pack; }; // height/64 m 8 bits, variant 8, tone 8, threshold 8
vertex IV fartree_vs(uint vid [[vertex_id]], uint iid [[instance_id]], constant Frame &f [[buffer(1)]], constant Scene &s [[buffer(2)]], const device FarTree *trees [[buffer(3)]], constant float4 *box [[buffer(5)]], texture2d<float> far_sun [[texture(14)]]) {
    FarTree i = trees[iid]; uint variant = (i.pack >> 8) & 255u; float hgt = float(i.pack & 255u) * .0980392; float4 b = box[variant]; float2 q = float2(vid & 1, vid >> 1);
    float3 root = float3(i.pos), d = f.eye.xyz - root; float dist = length(d); float2 dh = normalize(d.xz); float3 right = float3(dh.y, 0, -dh.x);
    // Beyond the forest limit the cards collapse one by one; the slope is already coloured by the pattern.
    float thr = float(i.pack >> 24) / 255.; float keep = 1. - smoothstep(0., .12, dist / s.valley.w - .82 + .30 * thr - .15);
    hgt *= keep; float wpx = max(1., dist * f.right.w * 2. * f.viewport.z * 1.2 / max(b.x * hgt * 2., 1e-3));
    float3 w = root + (right * ((q.x * 2. - 1.) * b.x * wpx) + float3(0, mix(b.y, b.z, q.y), 0)) * hgt;
    IV o; o.w = w; o.uv = float2(q.x, 1. - q.y); o.yaw = floor(thr * 15.9); o.slice = variant; o.kind = 1; o.tint = half(.7 + .5 * float((i.pack >> 16) & 255u) / 255.);
    o.rot = half4(1, 0, .55, 1); o.lamp = 0.; o.fade = 1.; float vis = 1.;
    if (SUN) vis = horizon_vis(f.sun_dir.w + q.y * hgt * .002, far_sun.sample(s_cl0, grid_uv(s.fsun_grid, s.fsun_size, root.xz), level(0)).r, .02) * (.55 + .45 * q.y);
    o.vis = half(vis); o.q = half3(q.x * 2. - 1., 1.08 - q.y, b.x * hgt); o.pos = f.view_proj * float4(w, 1); o.cur = f.view_proj_nj * float4(w, 1); o.prev = f.prev_view_proj_nj * float4(w, 1); return o;
}

fragment GOut impostor_fs(IV in [[stage_in]], constant Frame &f [[buffer(1)]], constant Scene &s [[buffer(2)]], depth2d_array<float> sm [[texture(2)]], texture2d_array<float> ia [[texture(17)]], texture2d_array<float> in_ [[texture(18)]], texture2d<float> bn [[texture(20)]]) {
    constexpr sampler si(filter::linear, mip_filter::linear, address::clamp_to_edge, lod_clamp(0., 4.));
    if (DITHER) { float nz = blue(bn, in.pos.xy, f.jitter.z), fd = float(in.fade); if (fd < 0. ? nz < -fd : nz >= fd) discard_fragment(); }
    // Neighbouring view angles change by dissolving, otherwise spruces twitch as you ride past.
    float k = fmod(floor(in.yaw + .5 + (blue(bn, in.pos.xy + 23., f.jitter.z) - .5) * .5), VIEWS); float2 sx = float2(1. / VIEWS, 1.), uv = float2(k + clamp(in.uv.x, .01, .99), in.uv.y) * sx; float ms = exp2(s.lod.z); gradient2d gr(dfdx(in.uv) * sx * ms, dfdy(in.uv) * sx * ms);
    float4 a = ia.sample(si, uv, in.slice, gr); if (a.a < .45) discard_fragment();
    float4 g = in_.sample(si, uv, in.slice, gr) / a.a; float3 al = a.rgb / a.a; al *= al;
    float3 nl = normalize(g.xyz * 2. - 1.); float c = in.rot.x, sn = in.rot.y; float3 n = float3(c * nl.x + sn * nl.z, nl.y, -sn * nl.x + c * nl.z);
    float snow = smoothstep(.30, .60, dot(al, float3(.33)));
    Surf u; u.albedo = al * mix(1., float(in.tint), 1. - snow); u.snow = snow; u.rough = .85; u.sheen = .15 * (1. - snow); u.sss = .3 * snow; u.ao = saturate((g.w - .5 * step(.75, g.w)) * 2. * .5 + .45); u.emissive = 0.;
    float3 ev = f.eye.xyz - in.w; float3 v = normalize(ev);
    float3 rad = u.albedo * sky_irr(s, n) * u.ao;
    if (SUN) {
        float vis = in.vis;
        // The crown shades itself: the light's path through a cone from the visible side to the sun.
        float2 sh = normalize(f.sun_dir.xz), vh = normalize(v.xz); float qx = float(in.q.x), rr = max(float(in.q.y), abs(qx) + .02), qz = sqrt(max(rr * rr - qx * qx, 0.));
        // The card passes through the trunk, so the neighbours' shadow is looked up in front of the crown
        // rather than inside it.
        if (in.kind == 0) { float4 q = cascade_pos(f, s, in.w + float3(sh.x, 0, sh.y) * float(in.q.z) * (rr + .25), n, .5); vis *= q.w < 0. ? float(in.rot.w) : shadow_hard(sm, q); }
        float path = max(0., -2. * (qx * dot(sh, float2(vh.y, -vh.x)) + qz * dot(sh, vh))); vis *= exp(-path * float(in.q.z) * 1.1);
        rad += sun_light(f, u, n, v, vis);
        float b = max(dot(-v, f.sun_dir.xyz), 0.); b *= b; rad += f.sun_color.rgb * vis * u.albedo * (1. - snow) * (.06 + .35 * b * b);
    }
    if (LAMPS && in.lamp.w > .001h) rad += lamp_light(u, n, normalize(float3(in.lamp.xyz) + float3(0, 1e-3, 0)), s.lamp_color.rgb * float(in.lamp.w));
    if (BEAM && in.kind == 0) { float4 b = beam_at(f, in.w); if (b.w > .002) rad += BEAM_COLOR * b.w * u.albedo * mix(max(dot(n, b.xyz), 0.), .5, .4) / 3.14159265 * u.ao; }
    GOut o; o.color = float4(rad, 1); o.motion = motion_px(f, in.cur, in.prev); o.depth = 1. / in.pos.w; return o;
}

// ---- fairy light bulbs ----
struct Bulb { packed_float3 pos; float on_at; packed_float3 color; float phase; };
struct LV { float4 pos [[position]]; float3 c; float4 cur, prev; };
vertex LV bulb_vs(uint vid [[vertex_id]], uint iid [[instance_id]], const device VertexIn *vb [[buffer(0)]], constant Frame &f [[buffer(1)]], const device Bulb *bulbs [[buffer(3)]], const device uint *list [[buffer(4)]]) {
    Bulb b = bulbs[list[iid]]; float3 c = float3(b.pos); float3 l = float3(vb[vid].pos); float dist = distance(c, f.eye.xyz);
    // A bulb is never smaller than one and a half pixels: it dims instead of flickering.
    float px = dist * 2. * f.up.w * f.viewport.w, k = max(1., .85 * px / .040);
    float3 w = c + l * k; LV o; float on = b.on_at < -9. ? aurora_wave(f, b.on_at, dist) : lamp_wave(f, b.on_at); VertexIn v = vb[vid]; float em = float(v.params[1]) / 255.;
    float3 al = float3(uchar3(v.albedo[0], v.albedo[1], v.albedo[2])) / 255.; al *= al;
    float tw = 1. + .05 * sin(f.eye.w * 2.3 + b.phase * 40.);
    o.c = em > .01 ? mix(float3(.05, .035, .025), float3(b.color) * 9. * tw / min(k * k, 9.), on) : al * .2;
    o.pos = f.view_proj * float4(w, 1); o.cur = f.view_proj_nj * float4(w, 1); o.prev = f.prev_view_proj_nj * float4(w, 1); return o;
}
fragment GOut bulb_fs(LV in [[stage_in]], constant Frame &f [[buffer(1)]]) { GOut o; o.color = float4(in.c, 1); o.motion = motion_px(f, in.cur, in.prev); o.depth = 1. / in.pos.w; return o; }

// ---- ghost: the best run alongside. A soft outline glows, and the mountain shows through the middle ----
struct GhostU { float4x4 cur[BONES], prev[BONES]; float4 dye[32]; float4 tone, foot; }; // tone: colour of the light, w how visible it is; foot: place of the board, w whether it is sunny around
struct GV { float4 pos [[position]]; float4 cur, prev; float3 w; float3 n; float3 tint; };
vertex GV ghost_vs(uint vid [[vertex_id]], const device VertexIn *vb [[buffer(0)]], constant Frame &f [[buffer(1)]], constant GhostU &k [[buffer(3)]], const device uchar4 *skin [[buffer(4)]]) {
    VertexIn v = vb[vid]; float4 l = float4(float3(v.pos), 1); uchar4 j = skin[vid * 2]; float4 wt = float4(skin[vid * 2 + 1]) / 255.; float3 w = 0., p = 0., n = 0., ln = vn(v);
    for (int a = 0; a < 4; a++) { if (wt[a] == 0.) continue; float4x4 m = k.cur[j[a]]; w += wt[a] * (m * l).xyz; p += wt[a] * (k.prev[j[a]] * l).xyz; n += wt[a] * (m * float4(ln, 0)).xyz; }
    float4 al = float4(uchar4(v.albedo)) / 255.; GV o; o.w = w; o.n = n; o.tint = al.rgb * al.rgb * k.dye[v.wind[1] & 31].rgb;
    o.pos = f.view_proj * float4(w, 1); o.cur = f.view_proj_nj * float4(w, 1); o.prev = f.prev_view_proj_nj * float4(p, 1); return o;
}
struct GhostOut { float4 color [[color(0)]]; float2 motion [[color(1)]]; };
fragment GhostOut ghost_fs(GV in [[stage_in]], constant Frame &f [[buffer(1)]], constant GhostU &k [[buffer(3)]]) {
    float3 ev = in.w - f.eye.xyz; float t = length(ev), rim = 1. - abs(dot(normalize(in.n), ev / t));
    // The outfit only tints the light: you can tell it is your own run, but the colour stays that of a
    // lantern.
    float edge = smoothstep(.0, .75, rim); float3 c = k.tone.rgb * (.75 + .5 * sqrt(in.tint)) * (.6 + .55 * edge);
    GhostOut o; o.color = float4(c, (mix(.24, .50, k.foot.w) + mix(.68, .46, k.foot.w) * edge) * k.tone.w * (1. - fog_amount(f, ev / t, t))); o.motion = motion_px(f, in.cur, in.prev); return o;
}
// Glow under the ghost: light falls on whatever is already drawn around the board.
struct GlowV { float4 pos [[position]]; float3 ray; };
constant float GLOW_R = 2.4;
vertex GlowV ghost_glow_vs(uint vid [[vertex_id]], constant Frame &f [[buffer(1)]], constant GhostU &k [[buffer(3)]]) {
    // The sheet stands closer than the light, or the slope would cut off its lower half.
    float2 q = float2(vid & 1, vid >> 1) * 2. - 1.; float3 d = k.foot.xyz - f.eye.xyz; float3 c = k.foot.xyz - normalize(d) * min(GLOW_R, length(d) * .5); float3 w = c + (f.right.xyz * q.x + f.up.xyz * q.y) * GLOW_R;
    GlowV o; o.ray = w - f.eye.xyz; o.pos = f.view_proj * float4(w, 1); return o;
}
fragment float4 ghost_glow_fs(GlowV in [[stage_in]], float depth [[color(2)]], constant Frame &f [[buffer(1)]], constant GhostU &k [[buffer(3)]]) {
    if (depth <= 0.) discard_fragment();
    float3 p = f.eye.xyz + in.ray * (depth / dot(in.ray, f.fwd.xyz)); float r = saturate(1. - length(p - k.foot.xyz) / GLOW_R);
    return float4(k.tone.rgb * (.3 * r * r * k.tone.w), 0);
}
