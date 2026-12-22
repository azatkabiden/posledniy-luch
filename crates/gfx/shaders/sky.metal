// Небо, дымка одним полноэкранным проходом, ореолы ламп, кабели, огни долины.
constant bool VOLUME [[function_constant(0)]];

struct FV { float4 pos [[position]]; };
vertex FV full_vs(uint v [[vertex_id]], constant float &z [[buffer(0)]]) { float2 p = float2((v << 1) & 2, v & 2); return { float4(p * 2. - 1., z, 1) }; }
inline float3 view_ray(constant Frame &f, float2 px) {
    float2 q = (px - f.jitter.xy) * f.viewport.zw * 2. - 1.;
    return normalize(f.fwd.xyz + f.right.xyz * (q.x * f.right.w) - f.up.xyz * (q.y * f.up.w));
}

struct SkyOut { float4 color [[color(0)]]; float2 motion [[color(1)]]; };
fragment SkyOut sky_fs(FV in [[stage_in]], constant Frame &f [[buffer(1)]], constant Scene &s [[buffer(2)]], texture2d<float> noise [[texture(4)]], texture3d<float> vol [[texture(1)]]) {
    float3 rd = view_ray(f, in.pos.xy); float3 c = sky_base(f, rd); float e = max(rd.y, 0.);
    float sd = max(dot(rd, normalize(float3(f.sun_dir.x, max(f.sun_dir.y, 0.), f.sun_dir.z))), 0.);
    // Облака референса: растянутый fbm на куполе, шум заранее записан в текстуру.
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
    float disc = smoothstep(.99985, .99990, dot(rd, f.sun_dir.xyz)); c += disc * float3(40., 24., 11.) * (1. - cd * .8) * saturate(f.sun_color.r * .2);
    if (VOLUME) { float2 q = in.pos.xy * f.viewport.zw; float4 v = vol.sample(s_cl0, float3(q, 1.)); c = c * v.a + v.rgb; }
    // Дизер до записи в RG11B10: у формата 6 бит мантиссы, без него закат распадается на полосы.
    float dz = ign(in.pos.xy, f.jitter.z) - .5; c *= 1. + dz * float3(.016, .016, .032);
    float4 w = float4(rd, 0); SkyOut o; o.color = float4(max(c, 0.), 1); o.motion = motion_px(f, f.view_proj_nj * w, f.prev_view_proj_nj * w); return o;
}

// Вся дымка сразу: глубина и цвет читаются из тайловой памяти, материалам о воздухе знать не нужно.
fragment float4 fog_fs(FV in [[stage_in]], float4 dst [[color(0)]], float depth [[color(2)]], constant Frame &f [[buffer(1)]], constant Scene &s [[buffer(2)]], texture3d<float> vol [[texture(1)]], texture2d<float> noise [[texture(4)]]) {
    float3 rd = view_ray(f, in.pos.xy); float t = depth / dot(rd, f.fwd.xyz); float3 c = dst.rgb;
    float od = -log(max(1. - fog_amount(f, rd, t), 1e-4));
    // Дымка на дне долины.
    float y = f.eye.y + rd.y * t; od += smoothstep(500., 2600., t) * saturate(1. - (y - s.valley.x) / s.valley.y) * s.valley.z;
    float fa = 1. - exp(-od); c = mix(c, fog_color(f, rd), fa);
    if (VOLUME) { float2 q = in.pos.xy * f.viewport.zw; float w = saturate(log(max(depth, s.volume.x) / s.volume.x) / s.volume.z); float4 v = vol.sample(s_cl0, float3(q, w)); c = c * v.a + v.rgb; }
    float dz = ign(in.pos.xy, f.jitter.z) - .5; c *= 1. + dz * float3(.016, .016, .032);
    return float4(max(c, 0.), 1);
}

// ---- ореолы ламп: аналитический интеграл рассеяния вдоль луча ----
struct GpuHalo { packed_float3 pos; float on_at; packed_float3 color; float power; };
struct HV { float4 pos [[position]]; float3 lp [[flat]]; float3 c [[flat]]; };
constant float HALO_R = 9.;
vertex HV halo_vs(uint vid [[vertex_id]], uint iid [[instance_id]], constant Frame &f [[buffer(1)]], const device GpuHalo *l [[buffer(3)]], const device uint *list [[buffer(4)]]) {
    GpuHalo h = l[list[iid]]; float3 p = float3(h.pos), d = p - f.eye.xyz; float dist = length(d); HV o; o.lp = p; float on = lamp_wave(f, h.on_at);
    o.c = float3(h.color) * h.power * on * exp(-.012 * dist) * .0075 * .17;
    // Если глаз внутри шара, карточка закрывает весь экран.
    float2 q = float2(vid & 1, vid >> 1) * 2. - 1.;
    if (dist < HALO_R * 1.25) { o.pos = float4(q, f.fwd.w / .3, 1); return o; }
    float3 w = d / dist, r = normalize(cross(w, float3(0, 1, 0))), u = cross(r, w); float k = HALO_R * dist / sqrt(dist * dist - HALO_R * HALO_R);
    float4 c = f.view_proj * float4(p + (r * q.x + u * q.y) * k, 1); c.z = f.fwd.w; o.pos = c; // глубину проверяет сам интеграл
    float zc = dot(d, f.fwd.xyz) - HALO_R; if (zc > .5) o.pos.z = f.fwd.w / zc * c.w; else o.pos.z = c.w * .3;
    return o;
}
fragment float4 halo_fs(HV in [[stage_in]], float depth [[color(2)]], constant Frame &f [[buffer(1)]]) {
    float3 rd = view_ray(f, in.pos.xy), q = f.eye.xyz - in.lp; float b = dot(rd, q), cc = dot(q, q), r2 = cc - b * b; float R2 = HALO_R * HALO_R; if (r2 >= R2) discard_fragment();
    float T = depth > 0. ? depth / dot(rd, f.fwd.xyz) : 300.; float si = rsqrt(max(r2, .0016)); float w = sq(1. - r2 / R2);
    return float4(in.c * si * max(atan((T + b) * si) - atan(b * si), 0.) * w, 0);
}

// ---- кабели и провода гирлянд ----
struct GpuCable { packed_float3 a; float sag; packed_float3 b; float radius; };
struct CV { float4 pos [[position]]; float3 w; float side; half alpha; half shade; float4 cur, prev; };
vertex CV cable_vs(uint vid [[vertex_id]], uint iid [[instance_id]], constant Frame &f [[buffer(1)]], const device GpuCable *cs [[buffer(3)]], const device uint *list [[buffer(4)]]) {
    GpuCable c = cs[list[iid]]; float u = float(vid >> 1) / 24.; float3 a = float3(c.a), b = float3(c.b);
    float3 p = mix(a, b, u); p.y -= c.sag * 4. * u * (1. - u); float3 tg = b - a; tg.y -= c.sag * 4. * (1. - 2. * u);
    float dist = distance(p, f.eye.xyz); float px = dist * 2. * f.up.w * f.viewport.w;
    // Не тоньше пикселя: дальше толщина переходит в прозрачность.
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

// ---- огоньки деревни в долине ----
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
