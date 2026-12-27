//! The icon: the last ray of the sun from behind the ridge and the track of a board on the snow. It is drawn
//! in code, so there is no picture to store.
use core3d::{
    atmosphere::smooth,
    glam::{Vec2, Vec3, vec2, vec3},
    noise::fbm2,
};

fn mix(a: Vec3, b: Vec3, k: f32) -> Vec3 {
    a + (b - a) * k.clamp(0.0, 1.0)
}
fn hex(c: u32) -> Vec3 {
    vec3((c >> 16 & 255) as f32, (c >> 8 & 255) as f32, (c & 255) as f32) / 255.0
}
fn ridge(x: f32) -> f32 {
    // A sharp peak on the left and the saddle the sun goes down behind.
    let peak = 0.27 - 0.34 * (1.0 - ((x - 0.30) / 0.36).abs()).max(0.0).powf(1.25);
    let side = 0.27 - 0.13 * (1.0 - ((x - 0.95) / 0.34).abs()).max(0.0);
    0.36 + peak.min(side) + 0.035 * (fbm2(vec2(x * 9.0, 3.0), 4, 7) - 0.5) * 2.0
}

/// The colour inside the tile; coordinates 0..1, Y down.
fn scene(p: Vec2) -> Vec3 {
    let sun = vec2(0.665, 0.545);
    let d = p.distance(sun);
    let mut c = mix(hex(0x2b2453), hex(0x8b4a72), p.y / 0.36);
    c = mix(c, hex(0xf08a4c), smooth((p.y - 0.22) / 0.36));
    c += vec3(1.0, 0.62, 0.28) * (0.55 * (-d * 6.5).exp());
    // The ray itself: narrow and soft, it goes up to the right.
    let dir = vec2(0.44, -0.90).normalize();
    let (along, across) = ((p - sun).dot(dir), (p - sun).perp_dot(dir));
    if along > 0.0 {
        let k = (-(across / (0.016 + along * 0.15)).powi(2)).exp() * (1.0 - smooth(along / 0.72)) * 0.62;
        // A "screen" blend: the ray lightens but does not burn out to yellow.
        c = Vec3::ONE - (Vec3::ONE - c) * (Vec3::ONE - vec3(1.0, 0.80, 0.56) * k);
    }
    c = mix(c, vec3(1.0, 0.93, 0.76), smooth((0.074 - d) / 0.006));

    let r = ridge(p.x);
    if p.y > r {
        let lit = smooth((fbm2(vec2(p.x * 13.0 + p.y * 7.0, p.y * 10.0), 4, 21) - 0.45) * 5.0);
        c = mix(hex(0x3a2c5c), hex(0x8a5c86), lit * (1.0 - (p.y - r) * 3.0).max(0.0));
        c = mix(c, hex(0x9a5a74), smooth((p.y - 0.50) / 0.2) * 0.6);
        c += vec3(1.0, 0.55, 0.25) * (0.28 * (-d * 9.0).exp());
    }
    // The near slope.
    let snow = 0.665 + 0.055 * (p.x * 3.4 + 0.5).sin() - 0.05 * p.x;
    if p.y > snow {
        let t = (p.y - snow) / (1.0 - snow);
        c = mix(hex(0xffd9b4), hex(0xb58bb4), smooth(t * 1.15));
        c += vec3(1.0, 0.6, 0.3) * (0.30 * (-d * 5.0).exp());
        // The track: an arc from the sun to the viewer, the nearer the wider.
        let track = 0.60 + 0.155 * (t * 5.0 + 0.35).sin() * (0.30 + t * 0.95) - 0.10 * t;
        let w = 0.006 + 0.034 * t;
        let q = (p.x - track) / w;
        c = mix(c, hex(0x6d4b86), smooth((1.0 - q.abs()) / 0.35) * 0.85);
        c = mix(c, hex(0xfff0dc), smooth((1.0 - (q - 1.45).abs() / 0.45) / 0.5) * 0.9);
    }
    c
}

/// An RGBA square with margins and rounding by the macOS icon grid.
pub fn draw(size: usize) -> Vec<u8> {
    const SS: usize = 3;
    let mut out = Vec::with_capacity(size * size * 4);
    let (half, radius) = (824.0 / 2048.0, 186.0 / 1024.0);
    for y in 0..size {
        for x in 0..size {
            let (mut sum, mut cover) = (Vec3::ZERO, 0.0);
            for s in 0..SS * SS {
                let o = (vec2((s % SS) as f32, (s / SS) as f32) + 0.5) / SS as f32;
                let p = (vec2(x as f32, y as f32) + o) / size as f32 - 0.5;
                let q = p.abs() - half + radius;
                if q.max(Vec2::ZERO).length() + q.max_element().min(0.0) < radius {
                    sum += scene(p / (2.0 * half) + 0.5).clamp(Vec3::ZERO, Vec3::ONE);
                    cover += 1.0;
                }
            }
            let c = sum / f32::max(cover, 1.0) * 255.0 + 0.5;
            out.extend([c.x as u8, c.y as u8, c.z as u8, (cover / (SS * SS) as f32 * 255.0 + 0.5) as u8]);
        }
    }
    out
}

fn png(size: usize) -> Vec<u8> {
    let mut out = Vec::new();
    let mut e = png::Encoder::new(&mut out, size as u32, size as u32);
    e.set_color(png::ColorType::Rgba);
    e.set_depth(png::BitDepth::Eight);
    e.write_header().unwrap().write_image_data(&draw(size)).unwrap();
    out
}

/// An icon file by extension: .icns for Mac, .ico for Windows, .png for Linux.
pub fn file(out: &std::path::Path) -> Vec<u8> {
    match out.extension().and_then(|e| e.to_str()) {
        Some("ico") => ico(),
        Some("png") => png(512),
        _ => icns(),
    }
}
fn ico() -> Vec<u8> {
    let sizes = [16, 24, 32, 48, 64, 256];
    let pngs = sizes.map(png);
    let mut out = [0u16, 1, sizes.len() as u16].map(u16::to_le_bytes).concat();
    let mut at = 6 + 16 * sizes.len() as u32;
    for (size, data) in sizes.iter().zip(&pngs) {
        // 256 is written as zero.
        out.extend([*size as u8, *size as u8, 0, 0, 1, 0, 32, 0]);
        out.extend((data.len() as u32).to_le_bytes());
        out.extend(at.to_le_bytes());
        at += data.len() as u32;
    }
    out.extend(pngs.concat());
    out
}

/// An .icns file: a header and PNGs of all sizes in a row.
fn icns() -> Vec<u8> {
    let kinds: [(&[u8; 4], usize); 8] = [(b"ic11", 32), (b"ic12", 64), (b"ic07", 128), (b"ic13", 256), (b"ic08", 256), (b"ic14", 512), (b"ic09", 512), (b"ic10", 1024)];
    let pngs = [32, 64, 128, 256, 512, 1024].map(|s| (s, png(s)));
    let mut body = Vec::new();
    for (kind, size) in kinds {
        let data = &pngs.iter().find(|p| p.0 == size).unwrap().1;
        body.extend(kind);
        body.extend((data.len() as u32 + 8).to_be_bytes());
        body.extend(data);
    }
    let mut out = b"icns".to_vec();
    out.extend((body.len() as u32 + 8).to_be_bytes());
    out.extend(body);
    out
}
