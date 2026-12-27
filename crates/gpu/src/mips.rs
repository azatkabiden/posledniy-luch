//! Reduced copies of a texture on the CPU, by the same rule as on the GPU: a point of the smaller level is a
//! bilinear sample of the larger one. They differ only by rounding. Needed while the GPU is busy with the
//! game (`set_aside`).
use crate::{Texture, mtl::*};
use std::{ffi::c_void, ptr::NonNull};

/// Half-precision floating-point numbers, rounded to nearest.
fn half(v: f32) -> u16 {
    let a = v.abs();
    let sign = if v.is_sign_negative() { 0x8000 } else { 0 };
    if a >= 65504.0 {
        return sign | 0x7bff;
    }
    // Below 2^-14 the numbers go in even steps of 2^-24.
    if a < 6.103_515_6e-5 {
        return sign | (a * 16_777_216.0).round_ties_even() as u16;
    }
    let b = a.to_bits() - (112 << 23);
    sign | ((b + 0x0fff + (b >> 13 & 1)) >> 13) as u16
}
fn full(h: u16) -> f32 {
    let (e, m) = ((h >> 10 & 31) as i32, (h & 1023) as f32);
    let v = if e == 0 { m / 16_777_216.0 } else { (1.0 + m / 1024.0) * 2f32.powi(e - 15) };
    if h >> 15 == 1 { -v } else { v }
}

/// Bytes per point and how many of them one number takes.
fn layout(f: MTLPixelFormat) -> (usize, usize) {
    match f {
        MTLPixelFormat::R8Unorm => (1, 1),
        MTLPixelFormat::RGBA8Unorm => (4, 1),
        MTLPixelFormat::RG16Float => (4, 2),
        _ => panic!("reducing {f:?} on the CPU has not been needed so far"),
    }
}

pub fn fill(t: &Texture) {
    /// Rows at a time: a second copy of the whole large texture would not fit in memory.
    const ROWS: usize = 64;
    let (texel, wide) = layout(t.pixelFormat());
    for level in 1..t.mipmapLevelCount() {
        let of = |n: usize, l: usize| (n >> l).max(1);
        let (sw, sh) = (of(t.width(), level - 1), of(t.height(), level - 1));
        let (w, h) = (of(t.width(), level), of(t.height(), level));
        // Where point `i` comes from: two neighbours and the share of the second.
        let pick = |i: usize, n: usize, s: usize| {
            let x = ((i as f32 + 0.5) * s as f32 / n as f32 - 0.5).max(0.0);
            let a = (x as usize).min(s - 1);
            (a, (a + 1).min(s - 1), x - a as f32)
        };
        let xs: Vec<_> = (0..w).map(|i| pick(i, w, sw)).collect();
        for y0 in (0..h).step_by(ROWS) {
            let rows = (h - y0).min(ROWS);
            let (from, to) = (pick(y0, h, sh).0, pick(y0 + rows - 1, h, sh).1 + 1);
            let mut src = vec![0u8; sw * (to - from) * texel];
            let part = |y: usize, w: usize, h: usize| MTLRegion { origin: MTLOrigin { x: 0, y, z: 0 }, size: MTLSize { width: w, height: h, depth: 1 } };
            unsafe { t.getBytes_bytesPerRow_fromRegion_mipmapLevel(NonNull::new(src.as_mut_ptr() as *mut c_void).unwrap(), sw * texel, part(from, sw, to - from), level - 1) };
            let at = |x: usize, y: usize, c: usize| {
                let k = ((y - from) * sw + x) * texel + c * wide;
                if wide == 1 { src[k] as f32 } else { full(u16::from_le_bytes([src[k], src[k + 1]])) }
            };
            let mut out = Vec::with_capacity(w * rows * texel);
            for j in 0..rows {
                let (c, d, v) = pick(y0 + j, h, sh);
                for &(a, b, u) in &xs {
                    for k in 0..texel / wide {
                        let mix = |y| at(a, y, k) * (1.0 - u) + at(b, y, k) * u;
                        let m = mix(c) * (1.0 - v) + mix(d) * v;
                        if wide == 1 { out.push((m + 0.5) as u8) } else { out.extend(half(m).to_le_bytes()) }
                    }
                }
            }
            unsafe { t.replaceRegion_mipmapLevel_withBytes_bytesPerRow(part(y0, w, rows), level, NonNull::new(out.as_ptr() as *mut c_void).unwrap(), w * texel) };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Gpu;

    fn noise(n: usize) -> impl Iterator<Item = u32> {
        (0..n as u32).map(|i| (i ^ 0x9e37).wrapping_mul(0x85eb_ca6b).rotate_left(13).wrapping_mul(0xc2b2_ae35) >> 7)
    }
    /// The largest difference from the GPU over all levels.
    fn apart(f: MTLPixelFormat, w: usize, h: usize, data: &[u8]) -> f32 {
        let gpu = Gpu::new();
        let (texel, wide) = layout(f);
        let [a, b] = [0, 1].map(|_| gpu.texture(f, w, h, MTLTextureUsage::ShaderRead, MTLStorageMode::Shared, true));
        [&a, &b].iter().for_each(|t| crate::upload(t, w, h, texel, data));
        fill(&a);
        let cb = gpu.queue.commandBuffer().unwrap();
        let e = cb.blitCommandEncoder().unwrap();
        e.generateMipmapsForTexture(&b);
        e.endEncoding();
        crate::finish(&cb);
        let mut worst = 0f32;
        for l in 1..a.mipmapLevelCount() {
            let (w, h) = ((w >> l).max(1), (h >> l).max(1));
            let read = |t: &Texture| {
                let mut v = vec![0u8; w * h * texel];
                let r = MTLRegion { origin: MTLOrigin { x: 0, y: 0, z: 0 }, size: MTLSize { width: w, height: h, depth: 1 } };
                unsafe { t.getBytes_bytesPerRow_fromRegion_mipmapLevel(NonNull::new(v.as_mut_ptr() as *mut c_void).unwrap(), w * texel, r, l) };
                v.chunks_exact(wide).map(|c| if wide == 1 { c[0] as f32 } else { full(u16::from_le_bytes([c[0], c[1]])) }).collect::<Vec<_>>()
            };
            let d = read(&a).iter().zip(read(&b)).map(|(a, b)| (a - b).abs()).fold(0.0, f32::max);
            worst = worst.max(d);
        }
        worst
    }

    /// The GPU takes the neighbour's share with a precision of 1/256: hence up to two units in bytes and
    /// 4/256 for numbers from -2 to 2.
    #[test]
    fn same_as_the_gpu_makes() {
        for (w, h) in [(256, 128), (225, 637), (501, 334)] {
            let bytes: Vec<u8> = noise(w * h * 4).map(|v| v as u8).collect();
            assert!(apart(MTLPixelFormat::RGBA8Unorm, w, h, &bytes) <= 2.0);
            assert!(apart(MTLPixelFormat::R8Unorm, w, h, &bytes[..w * h]) <= 2.0);
            let slopes: Vec<u8> = noise(w * h * 2).flat_map(|v| half((v as u8) as f32 / 64.0 - 2.0).to_le_bytes()).collect();
            assert!(apart(MTLPixelFormat::RG16Float, w, h, &slopes) <= 0.02);
        }
    }
}
