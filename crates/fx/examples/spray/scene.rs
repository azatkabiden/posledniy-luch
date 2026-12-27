//! A simplified scene with the same attachments as the real renderer.
use core3d::{
    frame::FrameState,
    glam::{UVec2, Vec2, Vec3, Vec4},
    grid::Grid,
    noise::{Rng, noise2},
    rig::{BONES, Bone, PARENT},
    scene::*,
};
use gpu::{Buffer, DepthState, Gpu, RenderPso, SceneEffects, Texture, mtl::*, targets};

pub fn world() -> World {
    let (w, h) = (321usize, 801usize);
    let origin = Vec2::new(-160.0, -40.0);
    let mut near = Grid::filled(origin, 1.0, w, h, 0.0f32);
    for j in 0..h {
        for i in 0..w {
            let p = near.node(i, j);
            let village = core3d::atmosphere::smooth((p.y - 420.0) / 40.0);
            let slope = if p.y < 420.0 { -0.30 * p.y } else { -126.0 - 0.21 * (p.y - 420.0) };
            let rough = 3.2 * (noise2(p * 0.028 + 4.0, 0) - 0.5) + 0.55 * (noise2(p * 0.13, 0) - 0.5);
            let shoulder = 0.9 * core3d::atmosphere::smooth((p.x.abs() - 5.4) / 3.1);
            near.data[j * w + i] = slope + rough * (1.0 - village) + shoulder * village;
        }
    }
    let ground = |x: f32, z: f32| Vec3::new(x, near.bspline(Vec2::new(x, z)).0, z);
    let mut rng = Rng(7);
    let mut trees = vec![];
    for _ in 0..260 {
        let (x, z) = (rng.range(-60.0, 60.0), rng.range(30.0, 760.0));
        if x.abs() > if z > 420.0 { 14.0 } else { 17.0 } {
            trees.push(TreeInstance { pos: ground(x, z), yaw: 0.0, height: rng.range(5.0, 11.0), variant: 0, snow: 0.9, lamp_dir: Vec3::Y, lamp: 0.0 });
        }
    }
    let mut lamps = vec![];
    let mut smoke = vec![];
    for i in 0..18 {
        let side = if i % 2 == 0 { -1.0 } else { 1.0 };
        let z = 470.0 + i as f32 * 14.0;
        lamps.push(Lamp { pos: ground(side * 6.0, z) + Vec3::Y * LAMP_GLASS_HEIGHT, color: Vec3::new(1.0, 0.5, 0.17), intensity: 17.0, on_at: 0.7 });
        if i % 3 == 0 {
            smoke.push(ground(side * 13.0, z) + Vec3::Y * 6.1);
        }
    }
    let fire = |x: f32, z: f32| PropInstance { kind: PropKind::FirePit, pos: ground(x, z), yaw: 0.0, scale: 1.0, lamp_dir: Vec3::Y, lamp: 0.0 };
    World {
        surface: Grid::filled(origin, 1.0, w, h, Surface { groomed: 0, powder: 115, rock: 0, sky: 255 }),
        far: Grid::filled(origin, 16.0, 2, 2, 0.0),
        sun_horizon: Grid::filled(origin, 2.0, 161, 401, -0.5),
        far_sun_horizon: Grid::filled(origin, 16.0, 2, 2, -0.5),
        lamp_map: Grid::filled(origin, 0.5, 1, 1, 0.0),
        trees,
        props: vec![fire(-3.0, 599.0), fire(2.6, 613.0)],
        lamps,
        garlands: vec![],
        cables: vec![],
        smoke,
        colliders: vec![],
        route: vec![],
        landmarks: vec![],
        spawn: Vec3::ZERO,
        spawn_yaw: 0.0,
        finish: Vec3::ZERO,
        near,
    }
}

const SRC: &str = r#"
struct Geo2 { float4 color [[color(0)]]; float4 motion [[color(1)]]; float ld [[color(2)]]; };
struct T { float4 pos [[position]]; float3 w; };
struct Cap { float4 a, b, c; };
constexpr sampler wrap(filter::linear, address::repeat);
inline float hgt(texture2d<float> h, float2 p, float4 o) { // B-spline
    float2 q = (p - o.xy) / o.z; int2 i = int2(floor(q)); float2 t = q - floor(q), s = 1. - t;
    float2 w[4] = { s * s * s / 6., (3. * t * t * t - 6. * t * t + 4.) / 6., (3. * s * s * s - 6. * s * s + 4.) / 6., t * t * t / 6. }; float r = 0.;
    int2 hi = int2(h.get_width(), h.get_height()) - 1;
    for (int b = 0; b < 4; b++) for (int a = 0; a < 4; a++) r += w[a].x * w[b].y * h.read(uint2(clamp(i + int2(a - 1, b - 1), int2(0), hi))).r; return r; }
inline float2 trailh(texture2d<float> n, texture2d<float> f, float2 p, float2 c) {
    float2 a = abs(p - c); float k = 1. - smoothstep(17., 20., max(a.x, a.y)), k2 = 1. - smoothstep(150., 163., max(a.x, a.y));
    float4 s = mix(f.sample(wrap, p / 327.68, level(0)) * k2, n.sample(wrap, p / 40.96, level(0)), k); return float2(-s.r * .35 + s.g * .20, s.b); }
inline float detail(float2 p, float tod) {
    if (tod > .5 && abs(p.x) < 5.) return .012 * sin(p.x * 6.2832 / .17);
    float2 w = float2(.9 * p.x + .42 * p.y, -.42 * p.x + .9 * p.y);
    return .045 * (noise2(w * float2(.7, 2.4)) - .5) + .018 * (noise2(w * float2(3., 9.)) - .5) + .007 * (noise2(p * 23.) - .5); }
vertex T terrain_vs(uint vid [[vertex_id]], constant Frame &f [[buffer(1)]], constant float4 &org [[buffer(2)]], texture2d<float> h [[texture(0)]], texture2d<float> tn [[texture(1)]], texture2d<float> tf [[texture(2)]]) {
    const int N = 640; int q = vid / 6; int2 c = int2(q % N, q / N) + int2((0x32 >> (vid % 6)) & 1, (0x2c >> (vid % 6)) & 1); float2 u = (float2(c) / float(N)) * 2. - 1.;
    float2 p = f.rider.xz + sign(u) * (11. * abs(u) + 260. * pow(abs(u), 5.)); T o; float2 t = trailh(tn, tf, p, f.rider.xz);
    o.w = float3(p.x, hgt(h, p, org) + t.x, p.y); o.pos = f.view_proj * float4(o.w, 1); return o; }
inline float cap(float3 ro, float3 rd, float3 pa, float3 pb, float r) { float3 ba = pb - pa, oa = ro - pa; float baba = dot(ba, ba), bard = dot(ba, rd), baoa = dot(ba, oa), rdoa = dot(rd, oa), oaoa = dot(oa, oa);
    float a = baba - bard * bard, b = baba * rdoa - baoa * bard, c = baba * oaoa - baoa * baoa - r * r * baba, h = b * b - a * c; if (h < 0.) return 0.; float t = (-b - sqrt(h)) / a; float y = baoa + t * bard; if (y > 0. && y < baba) return step(0., t);
    float3 oc = y <= 0. ? oa : ro - pb; b = dot(rd, oc); c = dot(oc, oc) - r * r; h = b * b - c; return h > 0. ? step(0., -b - sqrt(h)) : 0.; }
inline float2 mpx(constant Frame &f, float3 w) { float4 a = f.view_proj_nj * float4(w, 1), b = f.prev_view_proj_nj * float4(w, 1); return (b.xy / b.w - a.xy / a.w) * float2(.5, -.5) * f.viewport.xy; }
fragment Geo2 terrain_fs(T v [[stage_in]], constant Frame &f [[buffer(1)]], constant float4 &org [[buffer(2)]], constant Cap *caps [[buffer(3)]], constant int &nc [[buffer(4)]],
                         texture2d<float> h [[texture(0)]], texture2d<float> tn [[texture(1)]], texture2d<float> tf [[texture(2)]]) {
    float2 p = v.w.xz; float dist = length(v.w - f.eye.xyz); float e = max(.02, dist * .0012); float2 c = f.rider.xz;
    #define H(q) (hgt(h, (q), org) + trailh(tn, tf, (q), c).x + detail((q), f.misc.x) * (1. - smoothstep(20., 90., dist)))
    float h0 = H(p); float3 n = normalize(float3(h0 - H(p + float2(e, 0)), e, h0 - H(p + float2(0, e)))); float3 rd = (v.w - f.eye.xyz) / dist;
    float3 L = f.sun_dir.xyz; float sh = 1.; float2 tr = trailh(tn, tf, p, c);
    if (f.sun_color.r > .01) { if (dist < 30.) for (int i = 0; i < 12; i++) { float s = .03 + .11 * float(i); float hh = H(p + L.xz * s); sh = min(sh, saturate(1. - (hh - (h0 + L.y * s)) * 40.)); }
        for (int i = 0; i < nc; i++) sh *= 1. - cap(v.w, L, caps[i].a.xyz, caps[i].b.xyz, caps[i].a.w); }
    float nl = dot(n, L); float w = max((nl + .25) / 1.25, 0.) * mix(max(nl, 0.), 1., .35); float3 alb = float3(.90, .925, .96);
    float3 col = alb * ambient(f, n) + f.sun_color.rgb * sh * alb / 3.14159 * w + alb / 3.14159 * lamps_diffuse(f, v.w, n, .35);
    Geo2 o; o.color = float4(apply_fog(f, col, rd, dist), 1); o.motion = float4(mpx(f, v.w), 0, 0); o.ld = dot(v.w - f.eye.xyz, f.fwd.xyz); return o; }
struct C { float4 pos [[position]]; float3 w, n; float3 col; };
vertex C cap_vs(uint vid [[vertex_id]], uint iid [[instance_id]], constant Frame &f [[buffer(1)]], constant Cap *caps [[buffer(3)]]) {
    const int U = 20, W = 16; int q = vid / 6; int2 c = int2(q % U, q / U) + int2((0x32 >> (vid % 6)) & 1, (0x2c >> (vid % 6)) & 1); Cap k = caps[iid];
    float a = float(c.x) / U * 6.2832, b = float(c.y) / W * 3.14159; float3 l = float3(sin(b) * cos(a), cos(b), sin(b) * sin(a));
    float3 ax = k.b.xyz - k.a.xyz; float3 y = normalize(ax + float3(0, 1e-5, 0)), x = normalize(cross(y, abs(y.y) < .9 ? float3(0, 1, 0) : float3(1, 0, 0))), z = cross(x, y);
    float3 n = x * l.x + y * l.y + z * l.z; C o; o.w = (l.y > 0. ? k.b.xyz : k.a.xyz) + n * mix(k.a.w, k.b.w, step(0., l.y)); o.n = n; o.col = k.c.rgb; o.pos = f.view_proj * float4(o.w, 1); return o; }
fragment Geo2 cap_fs(C v [[stage_in]], constant Frame &f [[buffer(1)]]) { float3 n = normalize(v.n); float d = length(v.w - f.eye.xyz); float3 rd = (v.w - f.eye.xyz) / d; float3 L = f.sun_dir.xyz;
    float3 c = v.col * (ambient(f, n) + f.sun_color.rgb / 3.14159 * max(dot(n, L), 0.) + lamps_diffuse(f, v.w, n, .2) / 3.14159) + v.col * f.sun_color.rgb * pow(1. - max(-dot(n, rd), 0.), 4.) * max(dot(rd, L), 0.) * .25;
    Geo2 o; o.color = float4(apply_fog(f, c, rd, d), 1); o.motion = float4(mpx(f, v.w), 0, 0); o.ld = dot(v.w - f.eye.xyz, f.fwd.xyz); return o; }
struct S { float4 pos [[position]]; float2 q; };
vertex S full_vs(uint i [[vertex_id]]) { S o; o.q = float2(i == 1 ? 3. : -1., i == 2 ? 3. : -1.); o.pos = float4(o.q, 0, 1); return o; }
fragment Geo2 sky_fs(S v [[stage_in]], constant Frame &f [[buffer(1)]]) { float3 rd = normalize(f.fwd.xyz + f.right.xyz * v.q.x * f.right.w + f.up.xyz * v.q.y * f.up.w); float3 c = sky_base(f, rd);
    float s = dot(rd, f.sun_dir.xyz); c += f.sun_color.rgb * 3. * smoothstep(.99986, .99992, s);
    Geo2 o; o.color = float4(mix(c, fog_color(f, rd), exp(-max(rd.y, 0.) * 22.) * .6), 1); o.motion = 0; o.ld = 1e5; return o; }
fragment float4 post_fs(S v [[stage_in]], constant Frame &f [[buffer(1)]], texture2d<float> t [[texture(0)]]) { constexpr sampler s(filter::linear, mip_filter::linear); float2 uv = v.q * float2(.5, -.5) + .5;
    float3 c = t.sample(s, uv, level(0)).rgb, b = 0.; for (int i = 3; i < 8; i++) { float2 px = f.viewport.zw * float(1 << i) * .5; for (int k = 0; k < 4; k++) b += t.sample(s, uv + px * (float2(k & 1, k >> 1) * 2. - 1.), level(i)).rgb * .25; } c = mix(c, b / 5., .09);
    c = grade(c * f.misc.z); float2 q = v.q; return float4(c * (1. - .10 * dot(q, q)), 1); }
"#;

pub struct Stage {
    color: Texture,
    motion: Texture,
    linear: Texture,
    depth: Texture,
    out: Texture,
    pub height: Texture,
    org: Vec4,
    trees: Vec<[Vec4; 3]>,
    /// The capsules of this frame's events.
    pub extra: Vec<[Vec4; 3]>,
    psos: [RenderPso; 3],
    post: RenderPso,
    write: DepthState,
}

impl Stage {
    pub fn new(gpu: &Gpu, world: &World, size: UVec2) -> Self {
        let lib = gpu.library("stage", SRC);
        let pipe = |vs, fs| {
            let d = MTLRenderPipelineDescriptor::new();
            d.setVertexFunction(Some(&gpu.function(&lib, vs)));
            d.setFragmentFunction(Some(&gpu.function(&lib, fs)));
            for (i, f) in [targets::COLOR, targets::MOTION, targets::LINEAR_DEPTH].into_iter().enumerate() {
                unsafe { d.colorAttachments().objectAtIndexedSubscript(i) }.setPixelFormat(f);
            }
            d.setDepthAttachmentPixelFormat(targets::DEPTH);
            gpu.render_pipeline(&d)
        };
        let post = {
            let d = MTLRenderPipelineDescriptor::new();
            d.setVertexFunction(Some(&gpu.function(&lib, "full_vs")));
            d.setFragmentFunction(Some(&gpu.function(&lib, "post_fs")));
            unsafe { d.colorAttachments().objectAtIndexedSubscript(0) }.setPixelFormat(MTLPixelFormat::RGBA8Unorm);
            gpu.render_pipeline(&d)
        };
        let dd = MTLDepthStencilDescriptor::new();
        dd.setDepthCompareFunction(MTLCompareFunction::GreaterEqual);
        dd.setDepthWriteEnabled(true);
        let (w, h) = (size.x as usize, size.y as usize);
        let rt = MTLTextureUsage::RenderTarget;
        let g = &world.near;
        let mut trees = vec![];
        for t in &world.trees {
            for k in 0..5 {
                let y = t.height * (0.12 + 0.17 * k as f32);
                let r = t.height * 0.15 * (1.0 - 0.17 * k as f32);
                trees.push([(t.pos + Vec3::Y * y).extend(r), (t.pos + Vec3::Y * (y + 0.12 * t.height)).extend(r * 0.45), if k % 2 == 0 { Vec4::new(0.03, 0.05, 0.03, 0.0) } else { Vec4::new(0.5, 0.52, 0.55, 0.0) }]);
            }
        }
        for l in &world.lamps {
            let foot = l.pos - Vec3::Y * LAMP_GLASS_HEIGHT;
            trees.push([foot.extend(0.05), l.pos.extend(0.05), Vec4::new(0.2, 0.08, 0.03, 0.0)]);
            trees.push([l.pos.extend(0.12), l.pos.extend(0.12), Vec4::new(6.0, 3.2, 1.2, 0.0)]);
        }
        Self {
            color: gpu.texture(targets::COLOR, w, h, rt | MTLTextureUsage::ShaderRead, MTLStorageMode::Private, true),
            motion: gpu.texture(targets::MOTION, w, h, rt, MTLStorageMode::Private, false),
            linear: gpu.texture(targets::LINEAR_DEPTH, w, h, rt, MTLStorageMode::Memoryless, false),
            depth: gpu.texture(targets::DEPTH, w, h, rt, MTLStorageMode::Memoryless, false),
            out: gpu.texture(MTLPixelFormat::RGBA8Unorm, w, h, rt, MTLStorageMode::Shared, false),
            height: gpu.texture_from(MTLPixelFormat::R32Float, g.w, g.h, 4, bytemuck::cast_slice(&g.data), false),
            org: Vec4::new(g.origin.x, g.origin.y, g.cell, 0.0),
            trees,
            extra: vec![],
            psos: [pipe("full_vs", "sky_fs"), pipe("terrain_vs", "terrain_fs"), pipe("cap_vs", "cap_fs")],
            post,
            write: gpu.device.newDepthStencilStateWithDescriptor(&dd).unwrap(),
        }
    }

    fn capsules(&self, s: &FrameState) -> (Vec<[Vec4; 3]>, i32) {
        let p = &s.pose;
        let mut v = vec![];
        let (orange, dark, red, green) = (Vec4::new(0.6, 0.145, 0.045, 0.0), Vec4::new(0.035, 0.037, 0.05, 0.0), Vec4::new(0.5, 0.05, 0.04, 0.0), Vec4::new(0.05, 0.07, 0.04, 0.0));
        let at = |b: Bone, d: Vec3| p.bones[b as usize].transform_point3(d);
        for i in 0..BONES {
            let b = Bone::ALL[i];
            let par = PARENT[i];
            let (r, c) = match b {
                Bone::Spine | Bone::Chest => (0.17, orange),
                Bone::Neck => (0.12, orange),
                Bone::ShinF | Bone::ShinB => (0.095, dark),
                Bone::FootF | Bone::FootB => continue,
                Bone::ForeArmF | Bone::ForeArmB | Bone::HandF | Bone::HandB => (0.062, orange),
                Bone::ThighF | Bone::ThighB => (0.12, dark),
                Bone::Head => (0.13, red),
                _ => continue,
            };
            let from = if matches!(b, Bone::HandF | Bone::HandB | Bone::ForeArmF | Bone::ForeArmB | Bone::ShinF | Bone::ShinB | Bone::Spine | Bone::Chest | Bone::Neck) { p.pos(par) } else { p.pos(b) };
            v.push([from.extend(r), p.pos(b).extend(r), c]);
        }
        for (shin, foot) in [(Bone::ShinF, Bone::FootF), (Bone::ShinB, Bone::FootB)] {
            v.push([p.pos(shin).extend(0.085), p.pos(foot).extend(0.08), dark]);
        }
        v.push([at(Bone::Head, Vec3::Y * 0.02).extend(0.135), at(Bone::Head, Vec3::Y * 0.10).extend(0.13), red]);
        v.push([at(Bone::Pack, Vec3::Y * -0.12).extend(0.14), at(Bone::Pack, Vec3::Y * 0.12).extend(0.14), green]);
        v.push([p.pos(Bone::Lantern).extend(0.05), (p.pos(Bone::Lantern) - Vec3::Y * 0.08).extend(0.05), Vec4::new(8.0, 4.2, 1.6, 0.0)]);
        for k in [-0.11f32, -0.04, 0.04, 0.11] {
            let e = 0.76 - k.abs() * 0.6;
            v.push([at(Bone::Board, Vec3::new(k, 0.0, -e)).extend(0.022), at(Bone::Board, Vec3::new(k, 0.0, e)).extend(0.022), Vec4::new(0.05, 0.12, 0.16, 0.0)]);
        }
        v.extend_from_slice(&self.extra);
        let n = v.len() as i32;
        v.extend_from_slice(&self.trees);
        (v, n)
    }

    /// Returns the GPU time in ms.
    pub fn render(&self, gpu: &Gpu, s: &FrameState, fb: &Buffer, fx: &mut dyn SceneEffects, with_fx: bool) -> f64 {
        let (caps, n) = self.capsules(s);
        let caps_buf = gpu.buffer(&caps);
        let rp = MTLRenderPassDescriptor::new();
        for (i, (t, store)) in [(&self.color, true), (&self.motion, true), (&self.linear, false)].into_iter().enumerate() {
            let a = unsafe { rp.colorAttachments().objectAtIndexedSubscript(i) };
            a.setTexture(Some(t));
            a.setLoadAction(MTLLoadAction::DontCare);
            a.setStoreAction(if store { MTLStoreAction::Store } else { MTLStoreAction::DontCare });
        }
        let d = rp.depthAttachment();
        d.setTexture(Some(&self.depth));
        d.setLoadAction(MTLLoadAction::Clear);
        d.setClearDepth(0.0);
        d.setStoreAction(MTLStoreAction::DontCare);
        let cb = gpu.queue.commandBuffer().unwrap();
        let e = cb.renderCommandEncoderWithDescriptor(&rp).unwrap();
        e.setDepthStencilState(Some(&self.write));
        let org = gpu.buffer(&[self.org]);
        let nb = gpu.buffer(&[n]);
        let [near, far] = fx.trail();
        unsafe {
            e.setVertexBuffer_offset_atIndex(Some(fb), 0, 1);
            e.setFragmentBuffer_offset_atIndex(Some(fb), 0, 1);
            e.setVertexBuffer_offset_atIndex(Some(&org), 0, 2);
            e.setFragmentBuffer_offset_atIndex(Some(&org), 0, 2);
            e.setVertexBuffer_offset_atIndex(Some(&caps_buf), 0, 3);
            e.setFragmentBuffer_offset_atIndex(Some(&caps_buf), 0, 3);
            e.setFragmentBuffer_offset_atIndex(Some(&nb), 0, 4);
            for (i, t) in [&self.height, near, far].into_iter().enumerate() {
                e.setVertexTexture_atIndex(Some(t), i);
                e.setFragmentTexture_atIndex(Some(t), i);
            }
            e.setRenderPipelineState(&self.psos[0]);
            e.drawPrimitives_vertexStart_vertexCount(MTLPrimitiveType::Triangle, 0, 3);
            e.setRenderPipelineState(&self.psos[2]);
            e.drawPrimitives_vertexStart_vertexCount_instanceCount(MTLPrimitiveType::Triangle, 0, 20 * 16 * 6, caps.len());
            e.setRenderPipelineState(&self.psos[1]);
            e.drawPrimitives_vertexStart_vertexCount(MTLPrimitiveType::Triangle, 0, 640 * 640 * 6);
        }
        if with_fx {
            fx.draw(&e, fb);
        }
        e.endEncoding();
        finish_ms(&cb)
    }

    /// Bloom, exposure, tone mapping.
    pub fn finish(&self, gpu: &Gpu, fb: &Buffer) -> Vec<u8> {
        let cb = gpu.queue.commandBuffer().unwrap();
        let b = cb.blitCommandEncoder().unwrap();
        b.generateMipmapsForTexture(&self.color);
        b.endEncoding();
        let rp = MTLRenderPassDescriptor::new();
        let a = unsafe { rp.colorAttachments().objectAtIndexedSubscript(0) };
        a.setTexture(Some(&self.out));
        a.setStoreAction(MTLStoreAction::Store);
        let e = cb.renderCommandEncoderWithDescriptor(&rp).unwrap();
        e.setRenderPipelineState(&self.post);
        unsafe {
            e.setFragmentBuffer_offset_atIndex(Some(fb), 0, 1);
            e.setFragmentTexture_atIndex(Some(&self.color), 0);
            e.drawPrimitives_vertexStart_vertexCount(MTLPrimitiveType::Triangle, 0, 3);
        }
        e.endEncoding();
        cb.commit();
        cb.waitUntilCompleted();
        gpu.read_rgba8(&self.out)
    }
}

/// Commit, wait and return the graphics card time in milliseconds.
pub fn finish_ms(cb: &gpu::CommandBuffer) -> f64 {
    let (tx, rx) = std::sync::mpsc::channel();
    gpu::on_done(cb, move |ms| {
        tx.send(ms).ok();
    });
    gpu::finish(cb);
    rx.recv_timeout(std::time::Duration::from_secs(1)).unwrap_or(0.0) as f64
}
