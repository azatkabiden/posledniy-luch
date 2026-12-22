//! Просмотр моделей: лист ракурсов со светом заката, тенями и снегом под ногами.
//! `./x run -p models --example view -- rider tree props ...` -> shots/models/*.png
//! Дополнительно: `имя@az,el,dist[,y,x,z цели][;ещё ракурс]` крупные кадры; `имя!night` вечер с лампами.
use core3d::{atmosphere::*, mesh::*, rig::*, scene::*};
use glam::{Mat4, Quat, Vec3, Vec4};
use gpu::{Gpu, mtl::*, *};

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
fragment void sfs(SV v [[stage_in]], texture2d<float> atlas [[texture(1)]]) { constexpr sampler s(filter::linear, mip_filter::linear, address::clamp_to_edge); if (v.fl & 1 && atlas.sample(s, v.uv).a < .5) discard_fragment(); }
static float3 skyc(constant U &u, float3 d) { float e = max(d.y, 0.); return mix(u.hor.rgb, u.zen.rgb, smoothstep(0., .6, e)); }
fragment float4 fs(V v [[stage_in]], bool front [[front_facing]], constant U &u [[buffer(1)]], depth2d<float> sm [[texture(0)]], texture2d<float> atlas [[texture(1)]]) {
    constexpr sampler s(filter::linear, mip_filter::linear, address::clamp_to_edge); constexpr sampler sc(filter::linear, compare_func::less_equal, address::clamp_to_edge);
    float3 a = v.a; if (v.fl & 1) { float4 t = atlas.sample(s, v.uv); if (t.a < .5) discard_fragment(); a *= t.rgb; }
    float3 n = normalize(v.n), e = normalize(u.eye.xyz - v.w); float3 bad = 0.; if (!front && !(v.fl & 2)) bad = float3(1, 0, 1);
    float3 l = u.sun.xyz; float nl = dot(n, l); float w = mix(max(nl, 0.), max((nl + .28) / 1.28, 0.), v.sss);
    float4 lp = u.light * float4(v.w + normalize(v.n) * u.misc.y, 1); float sh = 0.;
    float2 suv = lp.xy * float2(.5, -.5) + .5; for (int i = 0; i < 16; i++) { float an = i * 2.4 + 6.28 * ign(v.pos.xy, 0.); sh += sm.sample_compare(sc, suv + sqrt((i + .5) / 16.) * float2(cos(an), sin(an)) * 1.6 / 2048., lp.z - .0006); } sh /= 16.;
    float3 c = a * mix(u.down.rgb, u.up.rgb, n.y * .5 + .5) * v.p.a * 1.05;
    float3 h = normalize(e + l); float nh = max(dot(n, h), 0.), al = v.r * v.r, a2 = al * al; float D = a2 / (M_PI_F * pow(nh * nh * (a2 - 1.) + 1., 2.)); float F = .03 + .97 * pow(1. - max(dot(e, h), 0.), 5.);
    float fr = pow(1. - max(dot(n, e), 0.), 3.);
    c += u.sunc.rgb * sh * (a / M_PI_F * w + D * F * .25 * max(nl, 0.) + v.p.b * fr * .35 * sqrt(a)) * mix(1., v.p.a, .4);
    float3 dl = u.lamp.xyz - v.w; float r2 = dot(dl, dl) + .02; c += a / M_PI_F * float3(1., .5, .18) * u.lamp.w * max(dot(n, dl) / sqrt(r2), 0.) / r2 * v.p.a;
    if (v.r < .2) { float3 rf = reflect(-e, n); c += skyc(u, float3(rf.x, abs(rf.y), rf.z)) * mix(a, float3(1), .2) * (.55 + fr); }
    c += a * v.p.g * 16. * u.misc.x + bad;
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

struct Viewer {
    g: Gpu,
    pso: RenderPso,
    spso: RenderPso,
    ds: DepthState,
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
        let (pso, spso) = (mk("vs", "fs", true), mk("svs", "sfs", false));
        let depth = |f| {
            let d = MTLDepthStencilDescriptor::new();
            d.setDepthCompareFunction(f);
            d.setDepthWriteEnabled(true);
            g.device.newDepthStencilStateWithDescriptor(&d).unwrap()
        };
        let (ds, sds) = (depth(MTLCompareFunction::Greater), depth(MTLCompareFunction::Less));
        let a = models::needle_atlas();
        let atlas = g.texture(MTLPixelFormat::RGBA8Unorm, a.w as usize, a.h as usize, MTLTextureUsage::ShaderRead, MTLStorageMode::Shared, true);
        for (i, m) in a.levels().enumerate() {
            let (w, h) = ((a.w as usize >> i).max(1), (a.h as usize >> i).max(1));
            unsafe { atlas.replaceRegion_mipmapLevel_withBytes_bytesPerRow(region(w, h), i, std::ptr::NonNull::new(m.as_ptr() as *mut _).unwrap(), w * 4) };
        }
        Self { g, pso, spso, ds, sds, atlas }
    }
    /// Нарисовать лист cols×rows ракурсов одной модели на снегу.
    fn sheet(&self, path: &str, meshes: &[&MeshData], shots: &[Shot], cols: usize, tw: usize, th: usize, night: bool, ground: bool) {
        let g = &self.g;
        let rows = shots.len().div_ceil(cols);
        let (w, h) = (tw * cols, th * rows);
        let at = Atmosphere::at(if night { 1.0 } else { 0.0 });
        let sun = if night { Vec3::new(-0.5, 0.35, -0.8) } else { Vec3::new(-0.75, 0.42, 0.55) }.normalize();
        let msaa = |f| {
            let t = unsafe { MTLTextureDescriptor::texture2DDescriptorWithPixelFormat_width_height_mipmapped(f, w, h, false) };
            t.setTextureType(MTLTextureType::Type2DMultisample);
            unsafe { t.setSampleCount(4) };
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
                    if night { [0.05, 0.06, 0.12, 0.] } else { x(at.sun_color, 0.) },
                    x(at.amb_up, 0.),
                    x(at.amb_down, 0.),
                    x(Vec3::new(lo.x - r * 0.9, r * 1.1, lo.z - r * 0.8), if night { 5.0 * r * r } else { 0.0 }),
                    [if night { 1.0 } else { 0.12 }, r * 0.003, at.exposure, 0.],
                    x(at.zenith, 0.),
                    x(at.horizon.lerp(at.mid, 0.6), 0.),
                ],
            };
            let (vb, ub, ib) = (g.buffer(&all.vertices), g.buffer(&[u]), g.buffer(&all.indices));
            let sp = MTLRenderPassDescriptor::new();
            let da = sp.depthAttachment();
            da.setTexture(Some(&sm));
            da.setLoadAction(MTLLoadAction::Clear);
            da.setStoreAction(MTLStoreAction::Store);
            da.setClearDepth(1.0);
            let e = cb.renderCommandEncoderWithDescriptor(&sp).unwrap();
            e.setRenderPipelineState(&self.spso);
            e.setDepthStencilState(Some(&self.sds));
            let draw = |e: &RenderEncoder, n: usize| unsafe {
                e.setVertexBuffer_offset_atIndex(Some(&vb), 0, 0);
                e.setVertexBuffer_offset_atIndex(Some(&ub), 0, 1);
                e.setFragmentBuffer_offset_atIndex(Some(&ub), 0, 1);
                e.setFragmentTexture_atIndex(Some(&self.atlas), 1);
                e.drawIndexedPrimitives_indexCount_indexType_indexBuffer_indexBufferOffset(MTLPrimitiveType::Triangle, n, MTLIndexType::UInt32, &ib, 0);
            };
            draw(&e, mesh.indices.len());
            e.endEncoding();
            let rp = MTLRenderPassDescriptor::new();
            let c0 = unsafe { rp.colorAttachments().objectAtIndexedSubscript(0) };
            c0.setTexture(Some(&color));
            c0.setResolveTexture(Some(&out));
            c0.setLoadAction(if si == 0 { MTLLoadAction::Clear } else { MTLLoadAction::Load });
            c0.setStoreAction(MTLStoreAction::StoreAndMultisampleResolve);
            c0.setClearColor(if night { MTLClearColor { red: 0.16, green: 0.15, blue: 0.27, alpha: 1.0 } } else { MTLClearColor { red: 0.70, green: 0.55, blue: 0.56, alpha: 1.0 } });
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
            draw(&e, all.indices.len());
            e.endEncoding();
        }
        cb.commit();
        cb.waitUntilCompleted();
        core3d::image::save_rgba8(path, w as u32, h as u32, &g.read_rgba8(&out)).unwrap();
        println!("{path}");
    }
}

fn orbit(target: Vec3, az: f32, el: f32, dist: f32, fov: f32) -> Shot {
    let (a, e) = (az.to_radians(), el.to_radians());
    Shot { eye: target + Vec3::new(a.sin() * e.cos(), e.sin(), a.cos() * e.cos()) * dist, target, fov }
}

/// Применить позу к модели на процессоре (то же делает вершинный шейдер).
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
/// Поза из локальных поворотов вокруг суставов и сдвига таза.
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
    // Стопы стоят на доске отдельно от ног: голени в позах подобраны так, чтобы приходить к ботинкам.
    vec![
        ("bind", RiderPose::bind(Mat4::IDENTITY)),
        ("squat", pose(Vec3::new(0.10, -0.30, 0.0), &[(Pelvis, z(18.)), (Spine, z(14.)), (Chest, z(8.)), (Head, y(-55.)), (Neck, y(-20.)), (ThighF, z(-82.)), (ShinF, z(92.)), (ThighB, z(-82.)), (ShinB, z(92.)), (UpperArmF, x(-55.) * z(-10.)), (ForeArmF, x(-15.)), (UpperArmB, x(50.)), (ForeArmB, x(25.))])),
        ("up", pose(Vec3::ZERO, &[(Spine, z(-10.)), (Chest, y(-25.)), (Head, y(-60.)), (UpperArmF, x(-125.)), (ForeArmF, x(-20.)), (UpperArmB, x(120.)), (ForeArmB, x(35.) * y(20.)), (ShoulderF, x(-20.)), (ShoulderB, x(20.))])),
        ("carve", pose(Vec3::new(0.06, -0.20, 0.06), &[(Pelvis, y(-20.) * z(12.)), (Spine, y(-15.) * z(18.)), (Chest, y(-18.) * z(10.)), (Head, y(-30.)), (ThighF, z(-62.)), (ShinF, z(72.)), (ThighB, z(-70.)), (ShinB, z(80.)), (UpperArmF, x(-62.) * y(30.)), (ForeArmF, y(40.)), (UpperArmB, x(58.) * y(-20.)), (ForeArmB, y(-50.)), (Scarf0, y(10.)), (Scarf2, y(20.)), (Scarf4, y(-25.))])),
    ]
}

fn main() {
    let v = Viewer::new();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let dir = "shots/models";
    for a in &args {
        let night = a.contains("!night");
        let a = a.replace("!night", "");
        let (name, cam) = a.split_once('@').map_or((a.as_str(), None), |(n, c)| (n, Some(c.split(';').map(|c| c.split(',').map(|x| x.parse::<f32>().unwrap()).collect()).collect::<Vec<Vec<f32>>>())));
        let suffix = if night { "-night" } else { "" };
        let one = |m: &MeshData, cam: &Option<Vec<Vec<f32>>>, base: Vec3, r: f32, file: &str, ground: bool| {
            println!("{file}: {} треугольников, {} вершин, {:?}", m.triangles(), m.vertices.len(), m.bounds());
            if let Some(c) = cam {
                let s: Vec<Shot> = c.iter().map(|c| orbit(Vec3::new(*c.get(4).unwrap_or(&base.x), *c.get(3).unwrap_or(&base.y), *c.get(5).unwrap_or(&base.z)), c[0], c[1], c[2], 0.6)).collect();
                let (cols, w, h) = if s.len() == 1 { (1, 1400, 1000) } else { (2, 960, 720) };
                v.sheet(&format!("{dir}/{file}-close{suffix}.png"), &[m], &s, cols, w, h, night, ground);
            } else {
                let s: Vec<Shot> = [(-135., 12.), (-90., 5.), (180., 8.), (-45., 15.), (45., 12.), (120., 35.)].iter().map(|&(a, e)| orbit(base, a, e, r, 0.6)).collect();
                v.sheet(&format!("{dir}/{file}{suffix}.png"), &[m], &s, 3, 640, 640, night, ground);
            }
        };
        if let Some(p) = name.strip_prefix("rider") {
            let r = if p.starts_with("1") { models::rider_lod1() } else { models::rider() };
            let want = p.trim_start_matches(['1', '-']);
            if want == "poses" {
                let ms: Vec<MeshData> = poses().iter().map(|p| skin(&r, &p.1)).collect();
                let views = [(-135., 8.), (-60., 5.), (60., 10.)];
                let shots: Vec<Shot> = views.iter().flat_map(|&(a, e)| ms.iter().map(move |_| orbit(Vec3::new(0., 0.85, 0.), a, e, 3.6, 0.6))).collect();
                let refs: Vec<&MeshData> = views.iter().flat_map(|_| ms.iter()).collect();
                v.sheet(&format!("{dir}/rider-poses{suffix}.png"), &refs, &shots, 4, 520, 560, night, false);
            } else {
                let ps = poses();
                let p = ps.iter().find(|p| p.0 == want).unwrap_or(&ps[0]);
                one(&skin(&r, &p.1), &cam, Vec3::new(0., 0.85, 0.), 3.4, &format!("rider-{}", p.0), false);
            }
        } else if let Some(t) = name.strip_prefix("tree") {
            if t.is_empty() {
                for lod in 0..3 {
                    let ms: Vec<MeshData> = (0..TREE_VARIANTS as u8).map(|i| models::tree(i, lod)).collect();
                    let shots: Vec<Shot> = ms.iter().map(|_| orbit(Vec3::new(0., 0.5, 0.), -40., 4., 2.0, 0.6)).collect();
                    println!("LOD{lod}: {:?}", ms.iter().map(|m| m.triangles()).collect::<Vec<_>>());
                    v.sheet(&format!("{dir}/trees-lod{lod}{suffix}.png"), &ms.iter().collect::<Vec<_>>(), &shots, 6, 330, 640, night, true);
                }
            } else {
                let mut c = t.chars();
                let (i, l) = (c.next().unwrap() as u8 - b'0', c.next().map_or(0, |c| c as u8 - b'0'));
                one(&models::tree(i, l), &cam, Vec3::new(0., 0.5, 0.), 1.9, &format!("tree{i}{l}"), true);
            }
        } else if name == "bulb" {
            let c = Garland { a: Vec3::new(0., 3., -5.), b: Vec3::new(0., 3., 5.), sag: 1.05, bulbs: 13 };
            one(&models::bulb(), &cam, Vec3::ZERO, 0.4, "bulb", false);
            one(&models::garland(&c), &cam, Vec3::new(0., 2.4, 0.), 12., "garland", true);
        } else if name == "atlas" {
            let a = models::needle_atlas();
            let mut px = a.rgba[..(a.w * a.h * 4) as usize].to_vec();
            px.as_chunks_mut::<4>().0.iter_mut().for_each(|p| { let k = p[3] as f32 / 255.; for c in 0..3 { p[c] = (p[c] as f32 * k + 200. * (1. - k)) as u8 } p[3] = 255; });
            core3d::image::save_rgba8(format!("{dir}/atlas.png"), a.w, a.h, &px).unwrap();
        } else {
            for &k in models::PROP_KINDS.iter().filter(|k| name == "props" || format!("{k:?}").eq_ignore_ascii_case(name.trim_end_matches("1").trim_end_matches('-'))) {
                let lod = name.ends_with("-1") as u8;
                let m = models::prop(k, lod);
                let (lo, hi) = m.bounds();
                let c = (lo + hi) * 0.5;
                one(&m, &cam, c, (hi - lo).length() * 1.75, &format!("{k:?}{}", if lod == 1 { "-1" } else { "" }), true);
            }
        }
    }
}
