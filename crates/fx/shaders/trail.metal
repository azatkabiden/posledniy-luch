// The trail map: strokes of the board into toroidal textures. Channels (see gpu::TRAIL_EXTENT): r depth/0.35
// m, g berm/0.20 m, b looseness, a freshness.

struct TrailWindow {
    int2 org;    // lower corner of the rectangle in world cells
    int mask;    // texture size - 1
    float texel; // metres per cell
};
struct Stroke {
    float4 foot0, foot1; // base: xz of the tail and the nose in the previous and this frame
    float4 edge0, edge1; // the line of the edge, in the same way
    float4 cut;          // half width, softness of the walls, depth of the base, depth of the edge (m)
    float4 berm;         // outwards.xz, berm on the outside and the inside (m)
    float4 look;         // width of the berm, unevenness of the edges, looseness of the bottom, kind (0 stroke, 1 crater)
};

inline float seg_closest(float2 p, float2 a, float2 b, thread float2 &q) {
    float2 d = b - a;
    q = a + d * saturate(dot(p - a, d) / max(dot(d, d), 1e-8));
    return distance_squared(p, q);
}
inline bool in_tri(float2 p, float2 a, float2 b, float2 c) {
    // A degenerate triangle (the track of a point, not of a segment) has no area: otherwise it would cover
    // everything.
    if (abs((b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)) < 1e-6) return false;
    float x = (b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x);
    float y = (c.x - b.x) * (p.y - b.y) - (c.y - b.y) * (p.x - b.x);
    float z = (a.x - c.x) * (p.y - c.y) - (a.y - c.y) * (p.x - c.x);
    return (x >= 0. && y >= 0. && z >= 0.) || (x <= 0. && y <= 0. && z <= 0.);
}
// The distance to the area swept by a segment (a.xy, a.zw) -> (b.xy, b.zw) in a frame. 0 inside. Neighbouring
// frames share a common segment, so the union of the strokes is continuous at any dt.
inline float swept(float2 p, float4 a, float4 b, thread float2 &q) {
    float2 q1, q2, q3; q = p;
    if (in_tri(p, a.xy, a.zw, b.zw) || in_tri(p, a.xy, b.zw, b.xy)) return 0.;
    float d = seg_closest(p, a.xy, a.zw, q);
    float e = seg_closest(p, b.xy, b.zw, q1); if (e < d) { d = e; q = q1; }
    e = seg_closest(p, a.xy, b.xy, q2); if (e < d) { d = e; q = q2; }
    e = seg_closest(p, a.zw, b.zw, q3); if (e < d) { d = e; q = q3; }
    return sqrt(d);
}

kernel void trail_clear(uint2 gid [[thread_position_in_grid]], constant TrailWindow &w [[buffer(2)]], texture2d<float, access::write> t [[texture(0)]]) {
    t.write(float4(0), uint2((w.org + int2(gid)) & w.mask));
}

kernel void trail_stroke(uint2 gid [[thread_position_in_grid]], constant TrailWindow &w [[buffer(2)]], constant Stroke &s [[buffer(3)]],
                         texture2d<float, access::read_write> t [[texture(0)]]) {
    int2 cell = w.org + int2(gid);
    uint2 px = uint2(cell & w.mask);
    float2 p = (float2(cell) + .5) * w.texel;
    float hw = s.cut.x, sg = max(s.look.x, w.texel * .6), rough = s.look.y;
    // The softness is at least a cell and a half: it smooths the stroke. A line narrower than a cell loses
    // depth instead of breaking.
    float soft = max(s.cut.y, w.texel * 1.5);
    float n2 = noise2(p * 6.3 + 7.), n1 = .5, n3 = .5;
    if (w.texel < .08) { n1 = noise2(p * 15.); n3 = noise2(p * 23. + 3.); } // finer than a cell of the far map the noise would give ripples
    float jag = rough * ((n2 - .5) * .11 + (n1 - .5) * .06);

    float2 q; float d, cov, depth, side = 1., ray = 1.;
    if (s.look.w > .5) {
        // A landing crater: an uneven oval with rays of ejected snow.
        float2 v = p - s.foot0.xy; float2 ax = s.foot0.zw - s.foot0.xy; float al = max(length(ax), 1e-3); ax /= al;
        float2 u = float2(dot(v, ax), dot(v, float2(-ax.y, ax.x)));
        u.x = sign(u.x) * max(abs(u.x) - al, 0.);
        d = length(u) + jag;
        float ang = atan2(v.y, v.x);
        ray = .45 + 1.1 * noise2(float2(ang * 5., 3.7)) * noise2(float2(ang * 13., 9.1)) * 2.;
        cov = 1. - smoothstep(hw * .35, hw + soft, d);
        depth = s.cut.z * cov * (1. - .2 * n1);
        side = 1.;
    } else {
        d = swept(p, s.foot0, s.foot1, q);
        float2 out = d > 1e-4 ? (p - q) / d : float2(0);
        side = smoothstep(-.7, .7, dot(out, s.berm.xy));
        d += jag;
        cov = (1. - smoothstep(hw - soft * .4, hw + soft * .6, d)) * min(1., (hw * 2. + soft) / (w.texel * 1.2));
        depth = s.cut.z * cov * (1. - rough * .22 * n1);
        float2 qe; float de = swept(p, s.edge0, s.edge1, qe);
        float es = w.texel * 1.2;
        depth = max(depth, s.cut.w * (1. - smoothstep(0., es, de)) * min(1., .05 / w.texel + .15));
    }
    // The berm: a crest right behind the wall and lumps that rolled farther.
    float x = d - hw - soft * .45 - sg * .75;
    float hgt = mix(s.berm.w, s.berm.z, side);
    float lump = .50 + .55 * n1 + .28 * n2 + .22 * n3;
    float berm = hgt * lump * exp(-sq(x / (x < 0. ? sg * .8 : sg)));
    float crumb = smoothstep(.60, .85, n3 * .55 + n1 * .5) * exp(-sq((x - sg * 1.6) / (sg * 2.6))) * step(0., x + sg);
    berm = max(berm, hgt * .55 * crumb) * ray;

    float4 c = t.read(px);
    // No berm is piled into a track already cut: otherwise the track behind the tail would fill itself in.
    berm = min(berm, hgt * 1.4 * (1. - smoothstep(.02, .30, c.r * .35 / max(s.cut.z, .02))));
    float dith = (hash21(float2(cell)) - .5) / 255.;
    float4 o;
    o.r = max(c.r, saturate(depth / .35 + dith * step(.0015, depth)));
    o.g = min(max(c.g, saturate(berm / .20 + dith * step(.0015, berm))), 1. - cov * .97);
    float loose = max(cov * s.look.z * (.5 + .7 * n3), saturate(berm / max(hgt, .004)) * (.55 + .45 * n1) * min(1., hgt / .02));
    o.b = max(c.b, saturate(loose));
    o.a = max(c.a, saturate(max(cov, berm / max(hgt, .004) * 1.5)));
    t.write(o, px);
}
