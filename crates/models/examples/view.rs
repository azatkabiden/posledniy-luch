//! Model viewer: a sheet of angles in sunset light, with shadows and snow underfoot. `./x run -p models --example view
//! -- rider tree props ...` -> shots/models/*.png `name!air` leaves out the snow under the model. Also:
//! `name@az,el,dist[,y,x,z of the target][;another angle]` for close-ups; `name!night` is an evening with lamps,
//! `name!day` an overcast day. `bear-quest` shows poses from the real gait in `quest`, `bear-q0` is one of them.
use core3d::{actors::*, atmosphere::*, level::*, mesh::*, rig::*, scene::*};
use glam::{Mat4, Quat, Vec3, Vec4};
use gpu::{Gpu, mtl::*, *};
use models::SkiGear;

const SRC: &str = r#"
struct U { float4x4 vp, light; float4 eye, sun, sunc, up, down, lamp, misc, zen, hor; };
struct V { float4 pos [[position]]; float3 n; float3 a; float4 p; float3 w; float2 uv; float r; float sss; uint fl [[flat]]; };
vertex V vs(uint i [[vertex_id]], device const VertexIn *vb [[buffer(0)]], constant U &u [[buffer(1)]]) {
    VertexIn v = vb[i]; V o; o.w = float3(v.pos); o.pos = u.vp * float4(o.w, 1); o.n = float3(char3(v.normal[0], v.normal[1], v.normal[2])) / 127.;
    o.a = sq(float3(uchar3(v.albedo[0], v.albedo[1], v.albedo[2])) / 255.); o.r = float(v.albedo[3]) / 255.; o.p = float4(uchar4(v.params)) / 255.; o.uv = float2(half2(v.uv)); o.sss = float(v.normal[3]) / 127.; o.fl = v.wind[3]; return o;
}
struct SV { float4 pos [[position]]; float2 uv; uint fl [[flat]]; };
vertex SV svs(uint i [[vertex_id]], device const VertexIn *vb [[buffer(0)]], constant U &u [[buffer(1)]]) {
    VertexIn v = vb[i]; SV o; o.pos = u.light * float4(float3(v.pos), 1); o.uv = float2(half2(v.uv)); o.fl = v.wind[3]; return o; }
fragment void sfs(SV v [[stage_in]], texture2d<float> atlas [[texture(1)]]) { constexpr sampler s(filter::linear, mip_filter::linear, address::clamp_to_edge); if (v.fl & 4 || (v.fl & 1 && atlas.sample(s, v.uv).a < .5)) discard_fragment(); }
static float3 skyc(constant U &u, float3 d) { float e = max(d.y, 0.); return mix(u.hor.rgb, u.zen.rgb, smoothstep(0., .6, e)); }
// Glass: a tint of what is behind it, a Fresnel reflection of the sky and frost, as glass_fs does in the game.
fragment float4 gs(V v [[stage_in]], float4 under [[color(0)]], constant U &u [[buffer(1)]]) {
    if (!(v.fl & 4)) discard_fragment();
    float3 n = normalize(v.n), e = normalize(u.eye.xyz - v.w); if (dot(n, e) < 0.) n = -n;
    float nv = max(dot(n, e), 0.), fr = .04 + .96 * pow(1. - nv, 5.); float3 r = reflect(-e, n); r.y = abs(r.y);
    float3 c = under.rgb * pow(v.a, float3(1. / max(nv, .35))) * (1. - fr); float frost = saturate(v.r * 1.1);
    c = mix(c, grade(float3(.9, .93, .97) * u.up.rgb * u.misc.z), frost * .45) + grade(skyc(u, r) * fr * u.misc.z) * (1. - frost * .7); return float4(c, 1);
}
fragment float4 fs(V v [[stage_in]], bool front [[front_facing]], constant U &u [[buffer(1)]], depth2d<float> sm [[texture(0)]], texture2d<float> atlas [[texture(1)]]) {
    if (v.fl & 4) discard_fragment();
    constexpr sampler s(filter::linear, mip_filter::linear, address::clamp_to_edge); constexpr sampler sc(filter::linear, compare_func::less_equal, address::clamp_to_edge);
    float3 a = v.a; if (v.fl & 1) { float4 t = atlas.sample(s, v.uv); if (t.a < .5) discard_fragment(); a *= t.rgb; }
    float3 n = normalize(v.n), e = normalize(u.eye.xyz - v.w); if (!front) { if (!(v.fl & 2)) return float4(1, 0, 1, 1); if (!(v.fl & 1)) n = -n; }
    float3 l = u.sun.xyz; float nl = dot(n, l); float w = mix(max(nl, 0.), max((nl + .28) / 1.28, 0.), v.sss);
    float4 lp = u.light * float4(v.w + normalize(v.n) * u.misc.y, 1); float sh = 0.;
    float2 suv = lp.xy * float2(.5, -.5) + .5; for (int i = 0; i < 16; i++) { float an = i * 2.4 + 6.28 * ign(v.pos.xy, 0.); sh += sm.sample_compare(sc, suv + sqrt((i + .5) / 16.) * float2(cos(an), sin(an)) * 1.6 / 2048., lp.z - .0006); } sh /= 16.;
    float3 c = a * mix(u.down.rgb, u.up.rgb, n.y * .5 + .5) * v.p.a * 1.05;
    float3 h = normalize(e + l); float nh = max(dot(n, h), 0.), al = v.r * v.r, a2 = al * al; float D = a2 / (M_PI_F * pow(nh * nh * (a2 - 1.) + 1., 2.)); float F = .03 + .97 * pow(1. - max(dot(e, h), 0.), 5.);
    float fr = pow(1. - max(dot(n, e), 0.), 3.);
    c += u.sunc.rgb * sh * (a / M_PI_F * w + D * F * .25 * max(nl, 0.) + v.p.b * fr * .35 * sqrt(a)) * mix(1., v.p.a, .4);
    float3 dl = u.lamp.xyz - v.w; float r2 = dot(dl, dl) + .02; c += a / M_PI_F * float3(1., .5, .18) * u.lamp.w * max(dot(n, dl) / sqrt(r2), 0.) / r2 * v.p.a;
    if (v.r < .2) { float3 rf = reflect(-e, n); c += skyc(u, float3(rf.x, abs(rf.y), rf.z)) * mix(a, float3(1), .2) * (.55 + fr); }
    if (v.fl & 1 && u.misc.w > 0.) { // fur lit through against the sun and the sky catching the edge, as in mesh.metal
        float b = max(dot(-e, l), 0.), k = 1. - abs(dot(n, e)); c += u.sunc.rgb * sh * k * k * (.07 + 1.05 * b * b * b) * float3(.54, .32, .16) + skyc(u, n) * k * k * k * .42 * sqrt(a); }
    c += a * v.p.g * 16. * u.misc.x;
    return float4(grade(c * u.misc.z), 1);
}
"#;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct U {
    vp: [f32; 16],
    light: [f32; 16],
    v: [[f32; 4]; 9],
}

#[derive(Clone, Copy, PartialEq)]
enum Light {
    Sunset,
    Night,
    Day,
}
struct Viewer {
    g: Gpu,
    pso: RenderPso,
    glass: RenderPso,
    spso: RenderPso,
    ds: DepthState,
    gds: DepthState,
    sds: DepthState,
    atlas: Texture,
}
#[derive(Clone, Copy)]
struct Shot {
    eye: Vec3,
    target: Vec3,
    fov: f32,
}
impl Viewer {
    fn new() -> Self {
        let g = Gpu::new();
        let lib = g.library("view", SRC);
        let mk = |vs: &str, fs: &str, color: bool| {
            let d = MTLRenderPipelineDescriptor::new();
            d.setVertexFunction(Some(&g.function(&lib, vs)));
            d.setFragmentFunction(Some(&g.function(&lib, fs)));
            if color {
                d.setRasterSampleCount(4);
                unsafe { d.colorAttachments().objectAtIndexedSubscript(0) }.setPixelFormat(MTLPixelFormat::RGBA8Unorm);
            }
            d.setDepthAttachmentPixelFormat(MTLPixelFormat::Depth32Float);
            g.render_pipeline(&d)
        };
        let (pso, glass, spso) = (mk("vs", "fs", true), mk("vs", "gs", true), mk("svs", "sfs", false));
        let depth = |f, w| {
            let d = MTLDepthStencilDescriptor::new();
            d.setDepthCompareFunction(f);
            d.setDepthWriteEnabled(w);
            g.device.newDepthStencilStateWithDescriptor(&d).unwrap()
        };
        let (ds, gds, sds) = (depth(MTLCompareFunction::Greater, true), depth(MTLCompareFunction::Greater, false), depth(MTLCompareFunction::Less, true));
        let a = models::needle_atlas();
        let atlas = g.texture(MTLPixelFormat::RGBA8Unorm, a.w as usize, a.h as usize, MTLTextureUsage::ShaderRead, MTLStorageMode::Shared, true);
        for (i, m) in a.levels().enumerate() {
            let (w, h) = ((a.w as usize >> i).max(1), (a.h as usize >> i).max(1));
            unsafe { atlas.replaceRegion_mipmapLevel_withBytes_bytesPerRow(region(w, h), i, std::ptr::NonNull::new(m.as_ptr() as *mut _).unwrap(), w * 4) };
        }
        Self { g, pso, glass, spso, ds, gds, sds, atlas }
    }
    /// Draws a cols×rows sheet of angles of one model on snow.
    fn sheet(&self, path: &str, meshes: &[&MeshData], casters: &[&MeshData], shots: &[Shot], cols: usize, tw: usize, th: usize, light: Light, ground: bool) {
        let night = light == Light::Night;
        let day = light == Light::Day;
        let g = &self.g;
        let rows = shots.len().div_ceil(cols);
        let (w, h) = (tw * cols, th * rows);
        let at = Atmosphere::at(if night { 1.0 } else { 0.0 });
        let sun = if day { Vec3::new(-0.35, 1.0, 0.45) } else if night { Vec3::new(-0.5, 0.35, -0.8) } else { Vec3::new(-0.75, 0.42, 0.55) }.normalize();
        let msaa = |f| {
            let t = unsafe { MTLTextureDescriptor::texture2DDescriptorWithPixelFormat_width_height_mipmapped(f, w, h, false) };
            t.setTextureType(MTLTextureType::Type2DMultisample);
            #[allow(unused_unsafe)]
            unsafe {
                t.setSampleCount(4)
            };
            t.setUsage(MTLTextureUsage::RenderTarget);
            t.setStorageMode(MTLStorageMode::Private);
            g.device.newTextureWithDescriptor(&t).unwrap()
        };
        let (color, depth) = (msaa(MTLPixelFormat::RGBA8Unorm), msaa(MTLPixelFormat::Depth32Float));
        let out = g.texture(MTLPixelFormat::RGBA8Unorm, w, h, MTLTextureUsage::RenderTarget, MTLStorageMode::Shared, false);
        let sm = g.texture(MTLPixelFormat::Depth32Float, 2048, 2048, MTLTextureUsage::RenderTarget | MTLTextureUsage::ShaderRead, MTLStorageMode::Private, false);
        let cb = g.queue.commandBuffer().unwrap();
        for (si, s) in shots.iter().enumerate() {
            let mesh = meshes[si.min(meshes.len() - 1)];
            // The animal's shadow is cast by a simplified mesh, as in the game.
            let caster = if casters.is_empty() { mesh } else { casters[si.min(casters.len() - 1)] };
            let (lo, hi) = mesh.bounds();
            let (c, r) = ((lo + hi) * 0.5, (hi - lo).length() * 0.5);
            let mut all = mesh.clone();
            if ground {
                let mut m = Material::SNOW;
                m.albedo *= 0.8;
                let b = all.vertices.len() as u32;
                let q = r * 14.0;
                for p in [Vec3::new(-q, 0., -q), Vec3::new(-q, 0., q), Vec3::new(q, 0., q), Vec3::new(q, 0., -q)] {
                    all.vertices.push(Vertex::new(p + Vec3::new(c.x, 0., c.z), Vec3::Y, &m, 1.0));
                }
                all.indices.extend([b, b + 1, b + 2, b, b + 2, b + 3]);
            }
            let lv = glam::camera::rh::view::look_to_mat4(c + sun * r * 2.0, -sun, Vec3::Y);
            let q = r * 1.05;
            let lproj = Mat4::from_cols(Vec4::new(1.0 / q, 0., 0., 0.), Vec4::new(0., 1.0 / q, 0., 0.), Vec4::new(0., 0., -1.0 / (r * 4.0), 0.), Vec4::new(0., 0., 0., 1.));
            let view = glam::camera::rh::view::look_to_mat4(s.eye, (s.target - s.eye).normalize(), Vec3::Y);
            let vp = projection(s.fov, tw as f32 / th as f32, 0.02 * r) * view;
            let x = |v: Vec3, w: f32| v.extend(w).to_array();
            let u = U {
                vp: vp.to_cols_array(),
                light: (lproj * lv).to_cols_array(),
                v: [
                    x(s.eye, 0.),
                    x(sun, 0.),
                    if night { [0.05, 0.06, 0.12, 0.] } else if day { [2.3, 2.2, 2.05, 0.] } else { x(at.sun_color, 0.) },
                    if day { [1.55, 1.62, 1.70, 0.] } else { x(at.amb_up, 0.) },
                    if day { [0.80, 0.86, 0.66, 0.] } else { x(at.amb_down, 0.) },
                    x(Vec3::new(lo.x - r * 0.9, r * 1.1, lo.z - r * 0.8), if night { 5.0 * r * r } else { 0.0 }),
                    [if night { 1.0 } else { 0.12 }, r * 0.003, if day { 1.0 } else { at.exposure }, mesh.vertices.iter().any(|v| v.wind[3] & 1 != 0) as i32 as f32],
                    x(at.zenith, 0.),
                    x(at.horizon.lerp(at.mid, 0.6), 0.),
                ],
            };
            let (vb, ub, ib) = (g.buffer(&all.vertices), g.buffer(&[u]), g.buffer(&all.indices));
            let (cvb, cib) = (g.buffer(&caster.vertices), g.buffer(&caster.indices));
            let sp = MTLRenderPassDescriptor::new();
            let da = sp.depthAttachment();
            da.setTexture(Some(&sm));
            da.setLoadAction(MTLLoadAction::Clear);
            da.setStoreAction(MTLStoreAction::Store);
            da.setClearDepth(1.0);
            let e = cb.renderCommandEncoderWithDescriptor(&sp).unwrap();
            e.setRenderPipelineState(&self.spso);
            e.setDepthStencilState(Some(&self.sds));
            let draw = |e: &RenderEncoder, n: usize, vb: &Buffer, ib: &Buffer| unsafe {
                e.setVertexBuffer_offset_atIndex(Some(vb), 0, 0);
                e.setVertexBuffer_offset_atIndex(Some(&ub), 0, 1);
                e.setFragmentBuffer_offset_atIndex(Some(&ub), 0, 1);
                e.setFragmentTexture_atIndex(Some(&self.atlas), 1);
                e.drawIndexedPrimitives_indexCount_indexType_indexBuffer_indexBufferOffset(MTLPrimitiveType::Triangle, n, MTLIndexType::UInt32, ib, 0);
            };
            draw(&e, caster.indices.len(), &cvb, &cib);
            e.endEncoding();
            let rp = MTLRenderPassDescriptor::new();
            let c0 = unsafe { rp.colorAttachments().objectAtIndexedSubscript(0) };
            c0.setTexture(Some(&color));
            c0.setResolveTexture(Some(&out));
            c0.setLoadAction(if si == 0 { MTLLoadAction::Clear } else { MTLLoadAction::Load });
            c0.setStoreAction(MTLStoreAction::StoreAndMultisampleResolve);
            c0.setClearColor(if night { MTLClearColor { red: 0.16, green: 0.15, blue: 0.27, alpha: 1.0 } } else if day { MTLClearColor { red: 0.55, green: 0.66, blue: 0.48, alpha: 1.0 } } else { MTLClearColor { red: 0.70, green: 0.55, blue: 0.56, alpha: 1.0 } });
            let da = rp.depthAttachment();
            da.setTexture(Some(&depth));
            da.setLoadAction(MTLLoadAction::Clear);
            da.setClearDepth(0.0);
            let e = cb.renderCommandEncoderWithDescriptor(&rp).unwrap();
            e.setRenderPipelineState(&self.pso);
            e.setDepthStencilState(Some(&self.ds));
            e.setFrontFacingWinding(MTLWinding::CounterClockwise);
            let (ox, oy) = (si % cols * tw, si / cols * th);
            e.setViewport(MTLViewport { originX: ox as f64, originY: oy as f64, width: tw as f64, height: th as f64, znear: 0.0, zfar: 1.0 });
            e.setScissorRect(MTLScissorRect { x: ox, y: oy, width: tw, height: th });
            unsafe { e.setFragmentTexture_atIndex(Some(&sm), 0) };
            draw(&e, all.indices.len(), &vb, &ib);
            if mesh.vertices.iter().any(|v| v.wind[3] & FLAG_GLASS != 0) {
                e.setRenderPipelineState(&self.glass);
                e.setDepthStencilState(Some(&self.gds));
                draw(&e, all.indices.len(), &vb, &ib);
            }
            e.endEncoding();
        }
        cb.commit();
        cb.waitUntilCompleted();
        let px = g.read_rgba8(&out);
        core3d::image::save_rgba8(path, w as u32, h as u32, &px).unwrap();
        // Back faces render magenta: count them and show where they are in the model.
        let mut spots: std::collections::BTreeMap<String, usize> = Default::default();
        let mut alike = 0;
        for (i, _) in px.as_chunks::<4>().0.iter().enumerate().filter(|(_, c)| c[0].min(c[2]) as i32 - c[1] as i32 > 30) {
            let (x, y) = (i % w, i / w);
            let (si, u, t) = (y / th * cols + x / tw, (x % tw) as f32 + 0.5, (y % th) as f32 + 0.5);
            let (s, m) = (&shots[si], meshes[si.min(meshes.len() - 1)]);
            let f = (s.target - s.eye).normalize();
            let right = f.cross(Vec3::Y).normalize();
            let k = (s.fov * 0.5).tan();
            let ray = |u: f32, t: f32| f + right * ((2.0 * u / tw as f32 - 1.0) * k * tw as f32 / th as f32) + right.cross(f) * ((1.0 - 2.0 * t / th as f32) * k);
            // Antialiasing touches thin faces with the edge of a pixel: look for back faces in its
            // samples.
            let mut best = (f32::MAX, [0u8; 4], true);
            let mut d = f;
            for (du, dt) in [(0.0, 0.0), (-0.125, -0.375), (0.375, -0.125), (-0.375, 0.125), (0.125, 0.375), (0.45, 0.45), (-0.45, 0.45), (0.45, -0.45), (-0.45, -0.45)] {
                if !best.2 {
                    break;
                }
                d = ray(u + du, t + dt);
                best = (f32::MAX, [0u8; 4], true);
                for tri in m.indices.as_chunks::<3>().0 {
                    let [a, b, c] = tri.map(|i| Vec3::from(m.vertices[i as usize].pos));
                    let n = (b - a).cross(c - a);
                    let q = (a - s.eye).dot(n) / d.dot(n);
                    let p = s.eye + d * q;
                    if q > 0.0 && q < best.0 && [(a, b), (b, c), (c, a)].iter().all(|(a, b)| (*b - *a).cross(p - *a).dot(n) >= 0.0) {
                        best = (q, m.vertices[tri[0] as usize].albedo, d.dot(n) < 0.0 || m.vertices[tri[0] as usize].wind[3] != 0);
                    }
                }
            }
            // Front faces in every sample: the pixel is just lilac (a lens glint, sunset sky on an edge).
            if best.2 {
                alike += 1;
                continue;
            }
            let p = ((s.eye + d * best.0) * 5.0).round() / 5.0;
            let key = format!("({:.1} {:.1} {:.1}) {:?}", p.x, p.y, p.z, best.1);
            *spots.entry(format!("frame {} {key}", si + 1)).or_default() += 1;
        }
        let total: usize = spots.values().sum();
        println!("BACK FACES {path}: {total}, similar in colour {alike}");
        let mut spots: Vec<_> = spots.into_iter().collect();
        spots.sort_by_key(|s| std::cmp::Reverse(s.1));
        spots.iter().take(12).for_each(|(k, n)| println!("    {n:4} {k}"));
        println!("{path}");
    }
}

fn orbit(target: Vec3, az: f32, el: f32, dist: f32, fov: f32) -> Shot {
    let (a, e) = (az.to_radians(), el.to_radians());
    Shot { eye: target + Vec3::new(a.sin() * e.cos(), e.sin(), a.cos() * e.cos()) * dist, target, fov }
}

/// Applies a pose to the model on the CPU (the vertex shader does the same).
fn skin(m: &SkinnedMesh, pose: &RiderPose) -> MeshData {
    let s = pose.skin_matrices();
    let mut o = m.mesh.clone();
    for (v, w) in o.vertices.iter_mut().zip(&m.skin) {
        let mut x = Mat4::ZERO;
        for k in 0..4 {
            x += s[w.joints[k] as usize] * (w.weights[k] as f32 / 255.0);
        }
        v.pos = x.transform_point3(v.pos.into()).to_array();
        let n = x.transform_vector3(Vec3::new(v.normal[0] as f32, v.normal[1] as f32, v.normal[2] as f32)).normalize_or(Vec3::Y) * 127.0;
        v.normal[..3].copy_from_slice(&[n.x as i8, n.y as i8, n.z as i8]);
    }
    o
}
/// A pose from local rotations about the joints and a shift of the pelvis.
fn pose(root: Vec3, rots: &[(Bone, Quat)]) -> RiderPose {
    let mut p = RiderPose::bind(Mat4::IDENTITY);
    for (i, &b) in Bone::ALL.iter().enumerate() {
        let par = PARENT[i] as usize;
        let r = Mat4::from_quat(rots.iter().find(|x| x.0 == b).map_or(Quat::IDENTITY, |x| x.1));
        p.bones[i] = if par == i { Mat4::from_translation(BIND[i] + if b == Bone::Pelvis { root } else { Vec3::ZERO }) * r } else { p.bones[par] * Mat4::from_translation(BIND[i] - BIND[par]) * r };
    }
    p
}
fn poses() -> Vec<(&'static str, RiderPose)> {
    use Bone::*;
    let z = |a: f32| Quat::from_rotation_z(a.to_radians());
    let x = |a: f32| Quat::from_rotation_x(a.to_radians());
    let y = |a: f32| Quat::from_rotation_y(a.to_radians());
    // The feet stand on the board apart from the legs: the shins in these poses are tuned to meet the
    // boots.
    vec![
        ("bind", RiderPose::bind(Mat4::IDENTITY)),
        ("squat", pose(Vec3::new(0.10, -0.30, 0.0), &[(Pelvis, z(18.)), (Spine, z(14.)), (Chest, z(8.)), (Head, y(-55.)), (Neck, y(-20.)), (ThighF, z(-82.)), (ShinF, z(92.)), (ThighB, z(-82.)), (ShinB, z(92.)), (UpperArmF, x(-55.) * z(-10.)), (ForeArmF, x(-15.)), (UpperArmB, x(50.)), (ForeArmB, x(25.))])),
        ("up", pose(Vec3::ZERO, &[(Spine, z(-10.)), (Chest, y(-25.)), (Head, y(-60.)), (UpperArmF, x(-125.)), (ForeArmF, x(-20.)), (UpperArmB, x(120.)), (ForeArmB, x(35.) * y(20.)), (ShoulderF, x(-20.)), (ShoulderB, x(20.))])),
        ("carve", pose(Vec3::new(0.06, -0.20, 0.06), &[(Pelvis, y(-20.) * z(12.)), (Spine, y(-15.) * z(18.)), (Chest, y(-18.) * z(10.)), (Head, y(-30.)), (ThighF, z(-62.)), (ShinF, z(72.)), (ThighB, z(-70.)), (ShinB, z(80.)), (UpperArmF, x(-62.) * y(30.)), (ForeArmF, y(40.)), (UpperArmB, x(58.) * y(-20.)), (ForeArmB, y(-50.)), (Scarf0, y(10.)), (Scarf2, y(20.)), (Scarf4, y(-25.))])),
    ]
}

fn bear_skin(m: &SkinnedMesh, s: &[Mat4; BEAR_BONES]) -> MeshData {
    let mut o = m.mesh.clone();
    for (v, w) in o.vertices.iter_mut().zip(&m.skin) {
        let x = (0..4).fold(Mat4::ZERO, |x, k| x + s[w.joints[k] as usize] * (w.weights[k] as f32 / 255.0));
        v.pos = x.transform_point3(v.pos.into()).to_array();
        let n = x.transform_vector3(Vec3::new(v.normal[0] as f32, v.normal[1] as f32, v.normal[2] as f32)).normalize_or(Vec3::Y) * 127.0;
        v.normal[..3].copy_from_slice(&[n.x as i8, n.y as i8, n.z as i8]);
    }
    o
}
/// Bear poses: degrees around X (positive tilts forward and down) or Y for each bone.
fn bear_poses() -> Vec<(&'static str, [Mat4; BEAR_BONES])> {
    use BearBone::*;
    let x = |a: f32| Quat::from_rotation_x(a.to_radians());
    let y = |a: f32| Quat::from_rotation_y(a.to_radians());
    let make = |up: f32, rots: &[(BearBone, Quat)]| {
        let mut b = [Mat4::IDENTITY; BEAR_BONES];
        for (i, &bone) in BearBone::ALL.iter().enumerate() {
            let par = BEAR_PARENT[i] as usize;
            let r = Mat4::from_quat(rots.iter().find(|x| x.0 == bone).map_or(Quat::IDENTITY, |x| x.1));
            b[i] = if par == i { Mat4::from_translation(BEAR_BIND[i] + Vec3::Y * up) * r } else { b[par] * Mat4::from_translation(BEAR_BIND[i] - BEAR_BIND[par]) * r };
        }
        std::array::from_fn(|i| b[i] * Mat4::from_translation(-BEAR_BIND[i]))
    };
    vec![
        ("bind", make(0.0, &[])),
        ("gather", make(0.05, &[(Hips, x(18.)), (Spine, x(14.)), (Chest, x(-6.)), (Neck, x(-22.)), (ShoulderL, x(48.)), (ElbowL, x(-55.)), (WristL, x(60.)), (ShoulderR, x(30.)), (ElbowR, x(-30.)), (WristR, x(50.)), (ThighL, x(-62.)), (KneeL, x(20.)), (HockL, x(18.)), (ThighR, x(-50.)), (KneeR, x(12.)), (HockR, x(20.))])),
        ("extend", make(0.12, &[(Hips, x(-10.)), (Spine, x(-10.)), (Neck, x(12.)), (Head, x(8.)), (ShoulderL, x(-58.)), (ElbowL, x(-12.)), (WristL, x(20.)), (ShoulderR, x(-42.)), (ElbowR, x(-18.)), (WristR, x(35.)), (ThighL, x(52.)), (KneeL, x(-14.)), (HockL, x(30.)), (ThighR, x(38.)), (KneeR, x(-8.)), (HockR, x(30.))])),
        ("roar", make(0.0, &[(Chest, x(-10.)), (Neck, x(-18.) * y(12.)), (Head, x(-6.)), (Jaw, x(34.)), (EarL, x(-35.)), (EarR, x(-35.)), (ShoulderL, x(8.)), (ShoulderR, x(8.))])),
        ("turn", make(0.0, &[(Spine, y(16.)), (Chest, y(18.)), (Neck, y(26.)), (Head, y(24.)), (ShoulderL, x(-24.)), (ElbowL, x(-16.)), (WristL, x(24.)), (ShoulderR, x(20.)), (ThighL, x(-22.)), (ThighR, x(24.))])),
    ]
}

/// A flat field with no obstacles.
fn flat() -> World {
    use glam::Vec2;
    let grid = |v: f32| core3d::grid::Grid::filled(Vec2::new(-400.0, -100.0), 100.0, 9, 9, v);
    World {
        surface: core3d::grid::Grid::filled(Vec2::new(-400.0, -100.0), 100.0, 9, 9, Surface { groomed: 60, powder: 60, rock: 0, sky: 255 }),
        near: grid(0.0), far: grid(0.0), sun_horizon: grid(0.0), far_sun_horizon: grid(0.0), lamp_map: grid(0.0),
        trees: vec![], props: vec![], lamps: vec![], garlands: vec![], cables: vec![], smoke: vec![], colliders: vec![], landmarks: vec![],
        spawn: Vec3::ZERO, spawn_yaw: 0.0, finish: Vec3::Z * 300.0, route: vec![Vec3::ZERO, Vec3::Z * 300.0],
    }
}

/// Poses from the real gait: gallop by phase, jump, turn, walk, roar, a look while standing.
fn quest_poses() -> Vec<[Mat4; BEAR_BONES]> {
    use glam::Vec2;
    use quest::gait::{Gait, Will};
    let world = flat();
    let mut out = Vec::new();
    let mut take = |g: &Gait| {
        let b = g.body;
        let home = Mat4::from_rotation_y(-b.yaw) * Mat4::from_translation(-Vec3::new(b.pos.x, 0.0, b.pos.z));
        let s = b.solve();
        out.push(std::array::from_fn(|i| home * s[i] * Mat4::from_translation(-BEAR_BIND[i])));
    };
    let dt = 1.0 / 240.0;
    let run = |g: &mut Gait, course: &mut f32, will: Will, secs: f32| {
        for _ in 0..(secs * 240.0) as usize {
            *course += will.rate * dt;
            let w = Will { course: *course, leap: None, ..will };
            g.step(&world, &w, dt);
        }
    };
    let to = |g: &mut Gait, c: &mut f32, will: Will, phase: f32| {
        while !((g.phase - phase).rem_euclid(1.0) < 0.02) {
            run(g, c, will, 1.01 / 240.0);
        }
    };
    // Stands and looks towards the three-quarter camera.
    let mut g = Gait::new(&world, Vec2::ZERO, 0.0);
    let mut c = 0.0;
    run(&mut g, &mut c, Will { gaze: Some(Vec3::new(-7.2, 1.8, 5.4)), ..Default::default() }, 2.0);
    take(&g);
    let chase = Will { speed: 13.0, ears: 1.0, jaw: 0.3, ..Default::default() };
    let mut g = Gait::new(&world, Vec2::ZERO, 0.0);
    run(&mut g, &mut c, Will { speed: 6.0, ..chase }, 1.0);
    run(&mut g, &mut c, chase, 2.0);
    for k in 0..5 {
        to(&mut g, &mut c, chase, k as f32 * 0.2);
        take(&g);
    }
    to(&mut g, &mut c, chase, quest::gait::TAKEOFF);
    g.step(&world, &Will { leap: Some(3.4), ..chase }, dt);
    for t in [0.12, 0.20, 0.20] {
        run(&mut g, &mut c, chase, t);
        take(&g);
    }
    let hard = Will { rate: 0.9, ..chase };
    run(&mut g, &mut c, hard, 2.0);
    take(&g);
    run(&mut g, &mut c, Will { speed: 1.4, ears: 0.1, ..Default::default() }, 4.0);
    take(&g);
    run(&mut g, &mut c, Will { rear: 1.0, jaw: 1.0, ears: 0.3, ..Default::default() }, 2.5);
    take(&g);
    run(&mut g, &mut c, Will { sit: 1.0, ..Default::default() }, 3.0);
    take(&g);
    out
}

/// A gallop on flat snow in twelfths of a stride: shows whether the paws sink into the fur.
fn gallop_poses() -> Vec<[Mat4; BEAR_BONES]> {
    use glam::Vec2;
    use quest::gait::{Gait, Will};
    let world = flat();
    let dt = 1.0 / 240.0;
    let mut g = Gait::new(&world, Vec2::ZERO, 0.0);
    for i in 0..960 {
        g.step(&world, &Will { speed: (i as f32 * 0.03).min(13.0), ears: 1.0, jaw: 0.3, ..Default::default() }, dt);
    }
    (0..12)
        .map(|k| {
            while (g.phase - k as f32 / 12.0).rem_euclid(1.0) > 0.02 {
                g.step(&world, &Will { speed: 13.0, ears: 1.0, jaw: 0.3, ..Default::default() }, dt);
            }
            let (b, s) = (g.body, g.body.solve());
            let home = Mat4::from_rotation_y(-b.yaw) * Mat4::from_translation(-Vec3::new(b.pos.x, 0.0, b.pos.z));
            std::array::from_fn(|i| home * s[i] * Mat4::from_translation(-BEAR_BIND[i]))
        })
        .collect()
}

fn main() {
    let v = Viewer::new();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let dir = "shots/models";
    for a in &args {
        let night = if a.contains("!night") { Light::Night } else if a.contains("!day") { Light::Day } else { Light::Sunset };
        let air = a.contains("!air");
        let a = a.replace("!night", "").replace("!day", "").replace("!air", "");
        let (name, cam) = a.split_once('@').map_or((a.as_str(), None), |(n, c)| (n, Some(c.split(';').map(|c| c.split(',').map(|x| x.parse::<f32>().unwrap()).collect()).collect::<Vec<Vec<f32>>>())));
        let suffix = match night { Light::Night => "-night", Light::Day => "-day", _ => "" };
        let one = |m: &MeshData, shade: Option<&MeshData>, cam: &Option<Vec<Vec<f32>>>, base: Vec3, r: f32, file: &str, ground: bool| {
            let ground = ground && !air;
            let shade: Vec<&MeshData> = shade.into_iter().collect();
            println!("{file}: {} triangles, {} vertices, {:?}", m.triangles(), m.vertices.len(), m.bounds());
            if let Some(c) = cam {
                let s: Vec<Shot> = c.iter().map(|c| orbit(Vec3::new(*c.get(4).unwrap_or(&base.x), *c.get(3).unwrap_or(&base.y), *c.get(5).unwrap_or(&base.z)), c[0], c[1], c[2], 0.6)).collect();
                let (cols, w, h) = if s.len() == 1 { (1, 1400, 1000) } else { (2, 960, 720) };
                v.sheet(&format!("{dir}/{file}-close{suffix}.png"), &[m], &shade, &s, cols, w, h, night, ground);
            } else {
                let s: Vec<Shot> = [(-135., 12.), (-90., 5.), (180., 8.), (-45., 15.), (45., 12.), (120., 35.)].iter().map(|&(a, e)| orbit(base, a, e, r, 0.6)).collect();
                v.sheet(&format!("{dir}/{file}{suffix}.png"), &[m], &shade, &s, 3, 640, 640, night, ground);
            }
        };
        if let Some(p) = name.strip_prefix("bear") {
            let r = if p.starts_with('1') { models::bear_lod1() } else { models::bear() };
            let want = p.trim_start_matches(['1', '-']);
            let ps = bear_poses();
            if want == "gallop" {
                let ms: Vec<MeshData> = gallop_poses().iter().map(|p| bear_skin(&r, p)).collect();
                let far = models::bear_lod1();
                let dark: Vec<MeshData> = gallop_poses().iter().map(|p| bear_skin(&far, p)).collect();
                let shots: Vec<Shot> = ms.iter().map(|_| orbit(Vec3::new(0., 0.8, 0.), -90., 4., 4.4, 0.6)).collect();
                v.sheet(&format!("{dir}/bear-gallop{suffix}.png"), &ms.iter().collect::<Vec<_>>(), &dark.iter().collect::<Vec<_>>(), &shots, 4, 480, 360, night, true);
            } else if want == "quest" {
                let ms: Vec<MeshData> = quest_poses().iter().map(|p| bear_skin(&r, p)).collect();
                let views = [(-90., 4.), (-40., 8.)];
                let shots: Vec<Shot> = views.iter().flat_map(|&(a, e)| ms.iter().map(move |m| { let (lo, hi) = m.bounds(); orbit(Vec3::new(0., (lo.y + hi.y).max(1.55) * 0.5, 0.), a, e, 6.0, 0.6) })).collect();
                let refs: Vec<&MeshData> = views.iter().flat_map(|_| ms.iter()).collect();
                let file = if p.starts_with('1') { "bear1-quest" } else { "bear-quest" };
                // Rows: a pose from the side, and below it the same pose in three-quarter front
                // view.
                let n = ms.len();
                let order: Vec<usize> = (0..n.div_ceil(4)).flat_map(|r| (0..2).flat_map(move |v| (0..4).map(move |c| v * n + (r * 4 + c).min(n - 1)))).collect();
                let far = models::bear_lod1();
                let dark: Vec<MeshData> = quest_poses().iter().map(|p| bear_skin(&far, p)).collect();
                v.sheet(&format!("{dir}/{file}{suffix}.png"), &order.iter().map(|&i| refs[i]).collect::<Vec<_>>(), &order.iter().map(|&i| &dark[i % n]).collect::<Vec<_>>(), &order.iter().map(|&i| shots[i]).collect::<Vec<_>>(), 4, 560, 440, night, true);
            } else if let Some(i) = want.strip_prefix('q').and_then(|i| i.parse::<usize>().ok()) {
                let s = &quest_poses()[i];
                let caster = bear_skin(&models::bear_lod1(), s);
                one(&bear_skin(&r, s), Some(&caster), &cam, Vec3::new(0., 0.78, 0.06), 4.8, &format!("bear-q{i}"), true);
            } else if want == "poses" {
                let ms: Vec<MeshData> = ps.iter().map(|p| bear_skin(&r, &p.1)).collect();
                let views = [(90., 5.), (35., 10.), (-140., 20.)];
                let shots: Vec<Shot> = views.iter().flat_map(|&(a, e)| ms.iter().map(move |_| orbit(Vec3::new(0., 0.84, 0.), a, e, 5.5, 0.6))).collect();
                let refs: Vec<&MeshData> = views.iter().flat_map(|_| ms.iter()).collect();
                v.sheet(&format!("{dir}/bear-poses{suffix}.png"), &refs, &[], &shots, ps.len(), 520, 420, night, false);
            } else {
                let p = ps.iter().find(|p| p.0 == want).unwrap_or(&ps[0]);
                let caster = bear_skin(&models::bear_lod1(), &p.1);
                one(&bear_skin(&r, &p.1), Some(&caster), &cam, Vec3::new(0., 0.78, 0.06), 4.8, &format!("bear-{}", p.0), true);
            }
        } else if let Some(p) = name.strip_prefix("skier") {
            let r = if p == "1" { models::skier_lod1() } else { models::skier() };
            println!("skier: {} triangles", r.mesh.triangles());
            one(&r.mesh, None, &cam, Vec3::new(0., 0.85, 0.), 3.4, if p == "1" { "skier-1" } else { "skier" }, false);
        } else if let Some(p) = name.strip_prefix("rider") {
            let r = if p.starts_with("1") { models::rider_lod1() } else { models::rider() };
            let want = p.trim_start_matches(['1', '-']);
            if want == "poses" {
                let ms: Vec<MeshData> = poses().iter().map(|p| skin(&r, &p.1)).collect();
                let views = [(-135., 8.), (-60., 5.), (60., 10.)];
                let shots: Vec<Shot> = views.iter().flat_map(|&(a, e)| ms.iter().map(move |_| orbit(Vec3::new(0., 0.85, 0.), a, e, 3.6, 0.6))).collect();
                let refs: Vec<&MeshData> = views.iter().flat_map(|_| ms.iter()).collect();
                v.sheet(&format!("{dir}/rider-poses{suffix}.png"), &refs, &[], &shots, 4, 520, 560, night, false);
            } else {
                let ps = poses();
                let p = ps.iter().find(|p| p.0 == want).unwrap_or(&ps[0]);
                one(&skin(&r, &p.1), None, &cam, Vec3::new(0., 0.85, 0.), 3.4, &format!("rider-{}", p.0), false);
            }
        } else if let Some(t) = name.strip_prefix("tree") {
            if t.is_empty() {
                for lod in 0..3 {
                    let ms: Vec<MeshData> = (0..TREE_VARIANTS as u8).map(|i| models::tree(i, lod)).collect();
                    let shots: Vec<Shot> = ms.iter().map(|_| orbit(Vec3::new(0., 0.5, 0.), -40., 4., 2.0, 0.6)).collect();
                    println!("LOD{lod}: {:?}", ms.iter().map(|m| m.triangles()).collect::<Vec<_>>());
                    v.sheet(&format!("{dir}/trees-lod{lod}{suffix}.png"), &ms.iter().collect::<Vec<_>>(), &[], &shots, 6, 330, 640, night, true);
                }
            } else {
                let mut c = t.chars();
                let (i, l) = (c.next().unwrap() as u8 - b'0', c.next().map_or(0, |c| c as u8 - b'0'));
                one(&models::tree(i, l), None, &cam, Vec3::new(0., 0.5, 0.), 1.9, &format!("tree{i}{l}"), true);
            }
        } else if name == "bulb" {
            let c = Garland { a: Vec3::new(0., 3., -5.), b: Vec3::new(0., 3., 5.), sag: 1.05, bulbs: 13 };
            one(&models::bulb(), None, &cam, Vec3::ZERO, 0.4, "bulb", false);
            one(&models::garland(&c), None, &cam, Vec3::new(0., 2.4, 0.), 12., "garland", true);
        } else if let Some(part) = name.strip_prefix("ski") {
            // `ski` is all the gear in place, `ski-PoleL` and `ski-Helmet-1` are parts.
            let lod1 = part.ends_with("-1");
            let part = part.trim_end_matches("-1").trim_start_matches('-');
            if part.is_empty() {
                let gear = models::ski_gear(lod1);
                use models::SkiPart::*;
                let mut all = SkinnedMesh::default();
                let at = |x: f32, y: f32, z: f32| glam::Affine3A::from_translation(Vec3::new(x, y, z));
                for (p, a) in [(SkiL, at(0.066, 0.015, 0.)), (SkiR, at(-0.066, 0.015, 0.)), (BootL, at(0.066, 0.015, 0.)), (BootR, at(-0.066, 0.015, 0.)), (PoleL, at(0.36, 1.1, 0.25)), (PoleR, at(-0.36, 1.1, 0.25)), (Helmet, at(0., 1.55, 0.))] {
                    gear.mount(&mut all, p, a, models::rigid(0));
                }
                SkiGear::seal(&mut all);
                one(&all.mesh, None, &cam, Vec3::new(0., 0.75, 0.05), 4.2, if lod1 { "ski-1" } else { "ski" }, true);
            } else {
                for &p in models::SKI_PARTS.iter().filter(|p| format!("{p:?}").eq_ignore_ascii_case(part)) {
                    let m = &models::ski_part(p, lod1);
                    let (lo, hi) = m.bounds();
                    one(m, None, &cam, (lo + hi) * 0.5, (hi - lo).length() * 1.75, &format!("ski-{p:?}{}", if lod1 { "-1" } else { "" }), false);
                }
            }
        } else if name == "orb" {
            one(&models::light_orb(), None, &cam, Vec3::ZERO, 0.42, "orb", false);
        } else if let Some(kind) = [("steel", RailKind::Steel, 0.08), ("box", RailKind::Box, 0.44), ("log", RailKind::Log, 0.36)].iter().find(|r| r.0 == name) {
            // A rail with a turn and a break in slope.
            let points = (0..10).map(|i| { let t = i as f32; Vec3::new(0.12 * (t * 0.5).sin() * t * 0.4, 1.5 - 0.10 * t - 0.012 * t * t, -5.0 + 1.15 * t) }).collect();
            one(&models::rail(&Rail { kind: kind.1, points, width: kind.2 }), None, &cam, Vec3::new(0.2, 0.6, 0.0), 9.0, name, true);
        } else if name == "atlas" {
            let a = models::needle_atlas();
            let mut px = a.rgba[..(a.w * a.h * 4) as usize].to_vec();
            px.as_chunks_mut::<4>().0.iter_mut().for_each(|p| { let k = p[3] as f32 / 255.; for c in 0..3 { p[c] = (p[c] as f32 * k + 200. * (1. - k)) as u8 } p[3] = 255; });
            core3d::image::save_rgba8(format!("{dir}/atlas.png"), a.w, a.h, &px).unwrap();
        } else {
            for &k in STAGE_PROPS.iter().filter(|k| name == "stage" || format!("{k:?}").eq_ignore_ascii_case(name.trim_end_matches("-1"))) {
                let lod = name.ends_with("-1") as u8;
                let m = models::stage_prop(k, lod);
                let (lo, hi) = m.bounds();
                one(&m, None, &cam, (lo + hi) * 0.5, (hi - lo).length() * 1.75, &format!("{k:?}{}", if lod == 1 { "-1" } else { "" }), true);
            }
            for &k in models::PROP_KINDS.iter().filter(|k| name == "props" || format!("{k:?}").eq_ignore_ascii_case(name.trim_end_matches("1").trim_end_matches('-'))) {
                let lod = name.ends_with("-1") as u8;
                let m = models::prop(k, lod);
                let (lo, hi) = m.bounds();
                let c = (lo + hi) * 0.5;
                one(&m, None, &cam, c, (hi - lo).length() * 1.75, &format!("{k:?}{}", if lod == 1 { "-1" } else { "" }), true);
            }
        }
    }
}
