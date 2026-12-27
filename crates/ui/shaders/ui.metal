// The whole interface in one call: every instance is a glyph, a distance field shape or a backing.
// The colour of the frame is read right from the tile ([[color(0)]]), so the shader does the
// blending itself, and the backing under text does not darken the picture blindly but only limits
// its brightness.
struct UiInst {
    float4 rect;       // x y width height, pixels
    float4 a;          // parameters of the kind
    uchar4 c0, c1;     // top and bottom of the gradient, straight alpha, screen gamma
    uint kind;
    float extra;
};
struct UiV { float4 pos [[position]]; float2 p; uint id [[flat]]; };

vertex UiV ui_vs(uint v [[vertex_id]], uint i [[instance_id]], device const UiInst *inst [[buffer(0)]], constant float2 &screen [[buffer(1)]]) {
    device const UiInst &s = inst[i];
    float2 c = float2(v & 1, v >> 1);
    UiV o;
    o.p = c * s.rect.zw;
    o.pos = float4((s.rect.xy + o.p) / screen * float2(2, -2) + float2(-1, 1), 0, 1);
    o.id = i;
    return o;
}

inline float ui_box(float2 p, float2 half_size, float r) {
    float2 q = abs(p) - half_size + r;
    return length(max(q, 0.)) + min(max(q.x, q.y), 0.) - r;
}

// Brightness no higher than c.a. Light areas go to the plum c.rgb rather than to grey; the brightest
// (lamps, the sun) are pulled towards embers: otherwise they look turquoise next to a reddish background.
inline float3 ui_dim(float3 bg, float4 c, float tint) {
    float3 lin = pow(bg, 2.2);
    float l = dot(lin, float3(.2126, .7152, .0722)) + 1e-5;
    float3 k = pow(lin * (c.a * (1. - exp(-l / c.a)) / l), 1. / 2.2);
    return mix(k, mix(c.rgb, c.rgb * float3(1.42, 1.28, .80), smoothstep(.25, .9, l)), tint);
}

// A glyph, a shape or a segment: straight alpha.
inline float4 ui_shape(UiInst s, float2 p, float2 pos, texture2d<float> atlas) {
    float4 c0 = float4(s.c0) / 255., c1 = float4(s.c1) / 255.;
    float4 c = c0;
    if (s.kind == 0) { // glyph
        c.a *= atlas.read(uint2(s.a.xy + p)).r;
    } else if (s.kind == 1) { // rounded rectangle: a = radius, softness, margins, outline width
        float2 h = s.rect.zw * .5;
        float d = ui_box(p - h, h - s.a.z, s.a.x);
        if (s.a.w > 0.) d = abs(d + s.a.w * .5) - s.a.w * .5;
        c = mix(c0, c1, saturate(p.y / s.rect.w));
        c.a *= s.a.y > 0. ? smoothstep(s.a.y, -s.a.y, d) : saturate(.5 - d);
        c.rgb += (ign(pos, 0.) - .5) / 255.;
    } else { // segment a.xy -> a.zw, extra wide
        float2 q = p + s.rect.xy, e = s.a.zw - s.a.xy, w = q - s.a.xy;
        float d = length(w - e * saturate(dot(w, e) / max(dot(e, e), 1e-6))) - s.extra * .5;
        c.a *= saturate(.5 - d);
    }
    return c;
}

// Glow: added to the light of the frame.
inline float3 ui_glow(UiInst s, float2 p, float2 pos) {
    float r = length(p / s.rect.zw * 2. - 1.);
    float g = saturate(1. - r); g = g * g * (.35 + .65 * g);
    return float4(s.c0).rgb / 255. * (g * float4(s.c0).a / 255.) + (ign(pos, 0.) - .5) / 255. * g;
}

// Backing: the brightness of the background is no higher than c0.a, the colour shifts slightly
// towards c0.rgb.
inline float3 ui_scrim(UiInst s, float2 p, float2 pos, float3 bg) {
    float m;
    if (s.kind == 2) {
        float2 h = s.rect.zw * .5;
        float d = ui_box(p - h, h - s.a.z, s.a.x);
        m = saturate(d / max(s.a.y, 1e-3));
        // A bell instead of a linear falloff: the edge of the backing does not read as a spot.
        m = (exp(-3.2 * m * m) - .0408) / .9592 * s.a.w;
    } else { // the same, but the falloff goes left to right: a = x where it starts, its width, -, strength
        m = smoothstep(0., 1., 1. - saturate((p.x - s.a.x) / s.a.y)) * s.a.w;
    }
    return mix(bg, ui_dim(bg, float4(s.c0) / 255., s.extra), m) + (ign(pos, 0.) - .5) / 255. * m;
}

fragment float4 ui_fs(UiV v [[stage_in]], float4 dst [[color(0)]], device const UiInst *inst [[buffer(0)]], texture2d<float> atlas [[texture(0)]]) {
    UiInst s = inst[v.id];
    float3 bg = dst.rgb;
    if (s.kind == 2 || s.kind == 5) return float4(ui_scrim(s, v.p, v.pos.xy, bg), 1.);
    if (s.kind == 3) return float4(bg + (1. - bg) * ui_glow(s, v.p, v.pos.xy), 1.);
    float4 c = ui_shape(s, v.p, v.pos.xy, atlas);
    return float4(mix(bg, c.rgb, c.a), 1.);
}

// The same in parts: where reading the colour underneath is expensive, the graphics card itself blends
// shapes and glow.
fragment float4 ui_shape_fs(UiV v [[stage_in]], device const UiInst *inst [[buffer(0)]], texture2d<float> atlas [[texture(0)]]) {
    float4 c = ui_shape(inst[v.id], v.p, v.pos.xy, atlas);
    return float4(c.rgb * c.a, c.a);
}
fragment float4 ui_glow_fs(UiV v [[stage_in]], device const UiInst *inst [[buffer(0)]]) {
    return float4(ui_glow(inst[v.id], v.p, v.pos.xy), 0.);
}
fragment float4 ui_scrim_fs(UiV v [[stage_in]], float4 dst [[color(0)]], device const UiInst *inst [[buffer(0)]]) {
    return float4(ui_scrim(inst[v.id], v.p, v.pos.xy, dst.rgb), 1.);
}
