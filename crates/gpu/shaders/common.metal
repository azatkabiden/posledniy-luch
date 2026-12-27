// The common header of all shaders. Added automatically (Gpu::library).
#include <metal_stdlib>
using namespace metal;

constant int NEAR_LAMPS = 12;

struct GpuLamp { float4 pos; float4 color; };

// Layout = gpu::Frame (uniforms.rs).
struct Frame {
    float4x4 view_proj, view_proj_nj, prev_view_proj_nj, inv_view_proj_nj;
    float4 eye;      // w time
    float4 right;    // w tan(fov/2)*aspect
    float4 up;       // w tan(fov/2)
    float4 fwd;      // w near
    float4 viewport; // w h 1/w 1/h
    float4 jitter;   // xy pixels, z frame number, w dt
    float4 sun_dir;  // w tan of the elevation
    float4 sun_color;// w ray density
    float4 zenith, mid, horizon, glow, cloud_lit, cloud_dark;
    float4 fog;      // w density
    float4 fog_sun, amb_up, amb_down;
    float4 misc;     // x tod, y stars, z exposure, w lamps are on
    float4 wind;     // w number of lamps
    float4 rider;
    float4x4 shadow[3];
    float4 splits;
    GpuLamp near_lamps[NEAR_LAMPS];
    float4 air;      // x added to haze density, y blizzard, z gust, w aurora strength
    float4 beam[2];  // torch beam: origin and strength (0 = off); direction (unit) and cosine of the edge
};

// Layout = core3d::mesh::Vertex (32 bytes).
struct VertexIn {
    packed_float3 pos;
    packed_char4 normal;   // xyz snorm8, w sss
    packed_uchar4 albedo;  // rgb sqrt-encoded, a roughness
    packed_uchar4 params;  // r snow, g glow/16, b sheen, a AO
    packed_half2 uv;
    packed_uchar4 wind;    // r trunk, g branch, b phase, a flags
};

inline float sq(float x) { return x * x; }
inline float3 sq(float3 x) { return x * x; }

// ---- hash and noise (match core3d::noise) ----
inline uint hu(uint x) { x ^= x >> 16; x *= 0x7feb352du; x ^= x >> 15; x *= 0x846ca68bu; x ^= x >> 16; return x; }
inline float hash21(float2 p) { int2 i = int2(floor(p)); return float(hu(uint(i.x) * 1597334673u ^ hu(uint(i.y) * 3812015801u + 77u))) * 2.3283064e-10; }
inline float4 hash24(float2 p) { int2 i = int2(floor(p)); uint a = hu(uint(i.x) * 1597334673u ^ hu(uint(i.y) * 3812015801u + 177u)); uint b = hu(a + 11u), c = hu(b + 11u), d = hu(c + 11u); return float4(a, b, c, d) * 2.3283064e-10; }
inline float hash31(float3 p) { int3 i = int3(floor(p)); return float(hu(uint(i.x) * 1597334673u ^ hu(uint(i.y) * 3812015801u ^ hu(uint(i.z) * 2798796415u)))) * 2.3283064e-10; }
inline float noise2(float2 p) { float2 i = floor(p), f = fract(p); f = f * f * (3. - 2. * f); return mix(mix(hash21(i), hash21(i + float2(1, 0)), f.x), mix(hash21(i + float2(0, 1)), hash21(i + float2(1, 1)), f.x), f.y); }
inline float fbm2(float2 p) { float s = 0., a = .5; for (int i = 0; i < 5; i++) { s += a * noise2(p); p = float2x2(float2(1.6, 1.2), float2(-1.2, 1.6)) * p + 3.1; a *= .5; } return s; }
// Gradient noise over the screen for jittering samples (changes every frame, damped by TAA).
inline float ign(float2 px, float frame) { px += 5.588238 * fmod(frame, 64.); return fract(52.9829189 * fract(dot(px, float2(.06711056, .00583715)))); }

// ---- sky and haze ----
// The sky without the solar disc and clouds.
inline float3 sky_base(constant Frame &f, float3 rd) {
    float e = max(rd.y, 0.);
    float3 sh = normalize(float3(f.sun_dir.x, max(f.sun_dir.y, 0.), f.sun_dir.z));
    float s = max(dot(rd, sh), 0.);
    float dusk = smoothstep(.45, .9, f.misc.x);
    float az = mix(.35 + .65 * s * s, pow(s, 2.5), dusk);
    float3 anti = mix(f.mid.rgb, f.mid.rgb * float3(1.6, 1.25, 1.1), dusk);
    float3 c = mix(mix(anti, f.horizon.rgb, az), f.mid.rgb, smoothstep(0., mix(.17, .20, dusk), e));
    c = mix(c, f.zenith.rgb, smoothstep(.06, .62, e));
    c += f.glow.rgb * pow(s, mix(14., 10., dusk)) * mix(.34, exp(-e * 9.), dusk);
    c += float3(1.5, .62, .18) * pow(s, 160.) * saturate(f.sun_color.r * .15);
    return c;
}
// Haze colour in the view direction.
inline float3 fog_color(constant Frame &f, float3 rd) {
    float s = max(dot(rd, f.sun_dir.xyz), 0.);
    return mix(f.fog.rgb, f.fog_sun.rgb, s * s * s * s * mix(s, 1., smoothstep(.45, .9, f.misc.x)));
}
// Share of haze over a segment of length t from the eye along rd (exponential in height).
inline float fog_amount(constant Frame &f, float3 rd, float t) {
    const float k = .0021;
    // Below 900 m under the eye the haze stops thickening: otherwise, seen from a high peak, the whole valley
    // drowns in a solid wall.
    float y = max(rd.y * t * k, -1.9);
    float g = abs(y) > 1e-3 ? (1. - exp(-y)) / y : 1. - .5 * y;
    return 1. - exp(-f.fog.w * t * g);
}
inline float3 apply_fog(constant Frame &f, float3 c, float3 rd, float t) { return mix(c, fog_color(f, rd), fog_amount(f, rd, t)); }

// Diffuse light of the sky/snow by the normal.
inline float3 ambient(constant Frame &f, float3 n) { return mix(f.amb_down.rgb, f.amb_up.rgb, n.y * .5 + .5); }

// ---- lamps ----
// Light of the nearest lamps in a volume (for particles, no normal). Irradiance.
inline float3 lamps_volume(constant Frame &f, float3 p) {
    float3 c = 0.; int n = int(f.wind.w);
    for (int i = 0; i < n; i++) { float3 d = f.near_lamps[i].pos.xyz - p; c += f.near_lamps[i].color.rgb * f.near_lamps[i].pos.w / (dot(d, d) + .25); }
    return c;
}
// Diffuse light of the nearest lamps. sss softens the terminator.
inline float3 lamps_diffuse(constant Frame &f, float3 p, float3 n, float sss) {
    float3 c = 0.; int cnt = int(f.wind.w);
    for (int i = 0; i < cnt; i++) {
        float3 d = f.near_lamps[i].pos.xyz - p; float r2 = dot(d, d) + .02; float nl = dot(n, d) * rsqrt(r2);
        nl = mix(max(nl, 0.), max((nl + .35) / 1.35, 0.), sss);
        c += f.near_lamps[i].color.rgb * (f.near_lamps[i].pos.w * nl / r2);
    }
    return c;
}

// The torch beam on the rider's chest: direction to it and irradiance. A bright middle and a soft wide edge.
inline float4 beam_at(constant Frame &f, float3 p) {
    float3 d = f.beam[0].xyz - p; float r2 = dot(d, d) + .01, ir = rsqrt(r2); d *= ir;
    float c = dot(-d, f.beam[1].xyz), k = .20 * smoothstep(.72, .97, c) + .80 * smoothstep(f.beam[1].w, .994, c);
    return float4(d, f.beam[0].w * k / (1. + r2 / 484.) * (1. - smoothstep(4200., 9800., r2)));
}
constant float3 BEAM_COLOR = float3(1., .70, .40);

// ---- tone mapping: the same as in the references ----
inline float3 aces(float3 v) {
    v = float3x3(float3(.59719, .07600, .02840), float3(.35458, .90834, .13383), float3(.04823, .01566, .83777)) * v;
    float3 a = v * (v + .0245786) - .000090537, b = v * (.983729 * v + .4329510) + .238081;
    return saturate(float3x3(float3(1.60475, -.10208, -.00327), float3(-.53108, 1.10813, -.07276), float3(-.07367, -.00605, 1.07602)) * (a / b));
}
// Linear HDR (exposure already applied) -> gamma-encoded screen colour.
inline float3 grade(float3 c) {
    c = pow(aces(c), 1. / 2.2);
    c = mix(c, c * c * (3. - 2. * c), .28);
    float l = dot(c, float3(.3, .6, .1));
    return saturate(mix(float3(l), c, 1.06));
}
