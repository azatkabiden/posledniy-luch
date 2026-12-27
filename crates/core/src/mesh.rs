//! Единый формат вершин для всех моделей. Материал лежит в вершинах: меньше текстур и смен состояния.
use bytemuck::{Pod, Zeroable};
use glam::{Vec2, Vec3};

/// 32 байта. Совпадает с `struct VertexIn` в common.metal.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug, PartialEq)]
pub struct Vertex {
    pub pos: [f32; 3],
    /// xyz нормаль snorm8, w запас на SSS (0..127).
    pub normal: [i8; 4],
    /// Линейный RGB, закодированный как sqrt(c) (гамма 2.0), a = шероховатость.
    pub albedo: [u8; 4],
    /// r снег 0..1 (искры, SSS), g свечение (x16 от albedo), b sheen (ткань, хвоя), a запечённое AO.
    pub params: [u8; 4],
    /// uv в half; для карточек хвои атлас, иначе 0.
    pub uv: [u16; 2],
    /// Качание на ветру: r ствол, g ветка, b фаза, a флаги (`FLAG_*`). У героев r размах ткани, g краска (`Dye`).
    pub wind: [u8; 4],
}

/// Какой краской выкрашена вершина героя: наряд меняет краски, а не модель (`outfits`). Ноль наряд не трогает.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[repr(u8)]
pub enum Dye {
    #[default]
    None,
    Jacket,
    JacketTrim,
    Yoke,
    Band,
    Pants,
    Hat,
    HatTrim,
    Pom,
    Scarf,
    ScarfStripe,
    Pack,
    // Рисунок доски и лыж.
    Sun,
    Ring,
    Stripe,
    Rock,
    Snow,
    WaveDark,
    Wave,
    Tail,
    Sky,
    Side,
    Letters,
    Rays,
    Base,
}
/// Длина таблицы красок в шейдере, `struct SkinU` в mesh.metal.
pub const DYES: usize = 32;

pub const FLAG_ALPHA_TEST: u8 = 1;
pub const FLAG_TWO_SIDED: u8 = 2;
/// Прозрачное стекло: рисуется после непрозрачного, глубину не пишет, тень не бросает.
/// albedo = оттенок и доля поглощения (1 = чистое), roughness = иней/грязь, отражение неба по Френелю.
/// Треугольники стекла целиком помечены этим флагом.
pub const FLAG_GLASS: u8 = 4;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Material {
    pub albedo: Vec3,
    pub roughness: f32,
    pub snow: f32,
    pub emissive: f32,
    pub sheen: f32,
    pub sss: f32,
}
impl Material {
    pub const fn new(r: f32, g: f32, b: f32, roughness: f32) -> Self {
        Self { albedo: Vec3::new(r, g, b), roughness, snow: 0.0, emissive: 0.0, sheen: 0.0, sss: 0.0 }
    }
    pub const SNOW: Self = Self { albedo: Vec3::new(0.90, 0.925, 0.96), roughness: 0.6, snow: 1.0, emissive: 0.0, sheen: 0.0, sss: 0.35 };
}

#[inline]
pub fn unorm(v: f32) -> u8 {
    (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8
}

impl Vertex {
    pub fn new(pos: Vec3, n: Vec3, m: &Material, ao: f32) -> Self {
        let s = |v: f32| (v.clamp(-1.0, 1.0) * 127.0).round() as i8;
        Self {
            pos: pos.to_array(),
            normal: [s(n.x), s(n.y), s(n.z), s(m.sss)],
            albedo: [unorm(m.albedo.x.max(0.0).sqrt()), unorm(m.albedo.y.max(0.0).sqrt()), unorm(m.albedo.z.max(0.0).sqrt()), unorm(m.roughness)],
            params: [unorm(m.snow), unorm(m.emissive / 16.0), unorm(m.sheen), unorm(ao)],
            uv: [0; 2],
            wind: [0; 4],
        }
    }
    pub fn with_uv(mut self, uv: Vec2) -> Self {
        self.uv = [f16(uv.x), f16(uv.y)];
        self
    }
}

/// f32 -> IEEE half (денормали обнуляются, этого достаточно для uv).
pub fn f16(v: f32) -> u16 {
    let b = v.to_bits();
    let s = ((b >> 16) & 0x8000) as u16;
    let e = ((b >> 23) & 0xff) as i32 - 112;
    if e <= 0 {
        s
    } else if e >= 31 {
        s | 0x7bff
    } else {
        s | ((((e as u32) << 10) | ((b >> 13) & 0x3ff)) as u16)
    }
}

#[derive(Clone, Default)]
pub struct MeshData {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
}
impl MeshData {
    pub fn append(&mut self, o: &MeshData) {
        let b = self.vertices.len() as u32;
        self.vertices.extend_from_slice(&o.vertices);
        self.indices.extend(o.indices.iter().map(|i| i + b));
    }
    pub fn bounds(&self) -> (Vec3, Vec3) {
        self.vertices.iter().fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(a, b), v| (a.min(v.pos.into()), b.max(v.pos.into())))
    }
    pub fn triangles(&self) -> usize {
        self.indices.len() / 3
    }
}

#[derive(Clone, Copy, Pod, Zeroable, Debug, PartialEq)]
#[repr(C)]
pub struct SkinWeights {
    pub joints: [u8; 4],
    /// unorm8, сумма ровно 255.
    pub weights: [u8; 4],
}
#[derive(Clone, Default)]
pub struct SkinnedMesh {
    pub mesh: MeshData,
    pub skin: Vec<SkinWeights>,
}
