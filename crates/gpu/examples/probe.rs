//! Проверка окружения: Metal, сборка шейдеров, чтение кадра. `./x run -p gpu --example probe`
use core3d::{glam::Vec3, mesh::*};
use gpu::{Gpu, mtl::*, viewer::render_mesh};
fn main() {
    let g = Gpu::new();
    println!("{} | Metal 4: {} | трассировка: {} | Apple9: {}", g.device.name(), g.device.supportsFamily(MTLGPUFamily::Metal4), g.device.supportsRaytracing(), g.device.supportsFamily(MTLGPUFamily::Apple9));
    let mut m = MeshData::default();
    let (nu, nv) = (48u32, 24u32);
    for j in 0..=nv {
        for i in 0..=nu {
            let (a, b) = (i as f32 / nu as f32 * std::f32::consts::TAU, j as f32 / nv as f32 * std::f32::consts::PI);
            let n = Vec3::new(b.sin() * a.cos(), b.cos(), b.sin() * a.sin());
            let mat = if n.y > 0.2 { Material::SNOW } else { Material::new(0.6, 0.145, 0.045, 0.7) };
            m.vertices.push(Vertex::new(n, n, &mat, 1.0));
        }
    }
    for j in 0..nv {
        for i in 0..nu {
            let a = j * (nu + 1) + i;
            m.indices.extend([a, a + 1, a + nu + 1, a + 1, a + nu + 2, a + nu + 1]);
        }
    }
    let px = render_mesh(&g, &m, Vec3::new(2.0, 1.2, -3.0), Vec3::ZERO, 0.7, 480, 360);
    core3d::image::save_rgba8("shots/probe.png", 480, 360, &px).unwrap();
}
