//! Measurements instead of ears: loudness, spectrum, clicks, pictures.
#![allow(dead_code)]
use std::f64::consts::TAU;
use std::path::Path;

pub const SR: f64 = 48_000.0;

/// An in-place complex FFT, the length is a power of two.
pub fn fft(re: &mut [f64], im: &mut [f64]) {
    let n = re.len();
    let mut j = 0;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j |= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut len = 2;
    while len <= n {
        for k in 0..len / 2 {
            let (s, c) = (-TAU * k as f64 / len as f64).sin_cos();
            for i in (0..n).step_by(len) {
                let (a, b) = (i + k, i + k + len / 2);
                let (x, y) = (re[b] * c - im[b] * s, re[b] * s + im[b] * c);
                (re[b], im[b]) = (re[a] - x, im[a] - y);
                re[a] += x;
                im[a] += y;
            }
        }
        len *= 2;
    }
}
/// Power by frequency, Hann window, normalised so that a sine of amplitude 1 gives 1.
pub fn power(x: &[f64]) -> Vec<f64> {
    let n = x.len();
    let mut re: Vec<f64> = x.iter().enumerate().map(|(i, v)| v * (0.5 - 0.5 * (TAU * i as f64 / n as f64).cos())).collect();
    let mut im = vec![0.0; n];
    fft(&mut re, &mut im);
    (0..n / 2).map(|i| (re[i] * re[i] + im[i] * im[i]) * 16.0 / (n * n) as f64).collect()
}
/// CPU time of this thread, s: other builds on the machine do not spoil it.
#[cfg(unix)]
pub fn cpu() -> f64 {
    #[repr(C)]
    struct Spec(i64, i64);
    unsafe extern "C" {
        fn clock_gettime(id: i32, t: *mut Spec) -> i32;
    }
    let mut t = Spec(0, 0);
    let id = if cfg!(target_os = "macos") { 16 } else { 3 };
    // SAFETY: this is CLOCK_THREAD_CPUTIME_ID, and the structure matches the system one.
    unsafe { clock_gettime(id, &mut t) };
    t.0 as f64 + t.1 as f64 * 1e-9
}
#[cfg(not(unix))]
pub fn cpu() -> f64 {
    static START: std::sync::LazyLock<std::time::Instant> = std::sync::LazyLock::new(std::time::Instant::now);
    START.elapsed().as_secs_f64()
}
pub fn db(p: f64) -> f64 {
    10.0 * p.max(1e-14).log10()
}
pub fn mono(x: &[f32]) -> Vec<f64> {
    x.chunks_exact(2).map(|f| (f[0] + f[1]) as f64 * 0.5).collect()
}

fn biquad(x: &mut [f64], b: [f64; 3], a: [f64; 2]) {
    let (mut x1, mut x2, mut y1, mut y2) = (0.0, 0.0, 0.0, 0.0);
    for v in x {
        let y = b[0] * *v + b[1] * x1 + b[2] * x2 - a[0] * y1 - a[1] * y2;
        (x2, x1, y2, y1) = (x1, *v, y1, y);
        *v = y;
    }
}
/// Power after the K-filter in chunks of 0.1 s.
fn weighted(x: &[f32]) -> Vec<f64> {
    let hop = 4800;
    let mut blocks = vec![0.0; x.len() / 2 / hop];
    for ch in 0..2 {
        let mut y: Vec<f64> = x.iter().skip(ch).step_by(2).map(|v| *v as f64).collect();
        biquad(&mut y, [1.535_124_859_586_97, -2.691_696_189_406_38, 1.198_392_810_852_85], [-1.690_659_293_182_41, 0.732_480_774_215_85]);
        biquad(&mut y, [1.0, -2.0, 1.0], [-1.990_047_454_833_98, 0.990_072_250_366_21]);
        for (b, c) in blocks.iter_mut().zip(y.chunks_exact(hop)) {
            *b += c.iter().map(|v| v * v).sum::<f64>() / hop as f64;
        }
    }
    blocks
}
/// Loudness in chunks of `sec` seconds.
pub fn profile(x: &[f32], sec: usize) -> Vec<f64> {
    weighted(x).chunks(sec * 10).map(|c| -0.691 + 10.0 * (c.iter().sum::<f64>() / c.len() as f64).max(1e-14).log10()).collect()
}
/// How much the loudness breathes: the difference between the 90th and the 10th percentile of the
/// level over 0.5 s.
pub fn swing(x: &[f32]) -> f64 {
    let mut v: Vec<f64> = weighted(x).chunks_exact(5).map(|c| db(c.iter().sum::<f64>() / 5.0)).filter(|v| *v > -60.0).collect();
    v.sort_by(f64::total_cmp);
    if v.is_empty() { 0.0 } else { v[v.len() * 9 / 10] - v[v.len() / 10] }
}
/// Kurtosis in 60 ms windows: 3 for steady noise, more for a scatter of grains.
pub fn grit(x: &[f32]) -> f64 {
    let m = mono(x);
    let v = m.chunks_exact(2880).filter_map(|c| {
        let p = c.iter().map(|v| v * v).sum::<f64>() / c.len() as f64;
        (p > 1e-9).then(|| c.iter().map(|v| v.powi(4)).sum::<f64>() / c.len() as f64 / (p * p))
    });
    let v: Vec<f64> = v.collect();
    v.iter().sum::<f64>() / v.len().max(1) as f64
}
/// Graininess of the 1–4 kHz band and the share of its envelope that sways at 4–30 Hz (the rhythm
/// of breaking snow).
pub fn crunch(x: &[f32]) -> (f64, f64) {
    let mut m = mono(x);
    // A band from two RBJ biquads: a 1 kHz high-pass and a 4 kHz low-pass.
    for (f, high) in [(1000.0, true), (4000.0, false)] {
        let (s, c) = (TAU * f / SR).sin_cos();
        let a = s / 1.414;
        let k = if high { [(1.0 + c) / 2.0, -(1.0 + c), (1.0 + c) / 2.0] } else { [(1.0 - c) / 2.0, 1.0 - c, (1.0 - c) / 2.0] };
        biquad(&mut m, k.map(|v| v / (1.0 + a)), [-2.0 * c / (1.0 + a), (1.0 - a) / (1.0 + a)]);
    }
    let two: Vec<f32> = m.iter().flat_map(|v| [*v as f32; 2]).collect();
    // A 480 Hz envelope, then the spectrum of its chunks.
    let env: Vec<f64> = m.chunks_exact(100).map(|c| (c.iter().map(|v| v * v).sum::<f64>() / 100.0).sqrt()).collect();
    let (mut beat, mut n) = (0.0f64, 0.0f64);
    for c in env.chunks_exact(512) {
        let dc = c.iter().sum::<f64>() / 512.0;
        if dc < 1e-5 {
            continue;
        }
        let p = power(&c.iter().map(|v| v / dc - 1.0).collect::<Vec<_>>());
        beat += p.iter().enumerate().filter(|(i, _)| (4.0..30.0).contains(&(*i as f64 * 480.0 / 512.0))).map(|(_, v)| v).sum::<f64>() / 3.0;
        n += 1.0;
    }
    (grit(&two), (beat / n.max(1.0)).sqrt())
}
/// Integrated loudness by BS.1770-4.
pub fn lufs(x: &[f32]) -> f64 {
    let blocks = weighted(x);
    let win: Vec<f64> = blocks.windows(4).map(|w| w.iter().sum::<f64>() / 4.0).collect();
    let l = |p: f64| -0.691 + 10.0 * p.max(1e-14).log10();
    let mean = |f: &dyn Fn(f64) -> bool| {
        let v: Vec<f64> = win.iter().copied().filter(|p| f(l(*p))).collect();
        v.iter().sum::<f64>() / v.len().max(1) as f64
    };
    let gate = l(mean(&|q| q > -70.0)) - 10.0;
    l(mean(&|q| q > gate && q > -70.0))
}

pub struct Report {
    pub peak: f64,
    pub rms: f64,
    pub lufs: f64,
    pub dc: f64,
    /// The sharpest kink relative to its surroundings and its time, s.
    pub click: (f64, f64),
    pub bands: Vec<(f64, f64)>,
    pub corr: f64,
}
pub const BANDS: [f64; 10] = [20.0, 60.0, 120.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0, 16000.0];
pub fn report(x: &[f32]) -> Report {
    let m = mono(x);
    let peak = x.iter().fold(0.0f32, |a, b| a.max(b.abs())) as f64;
    let rms = (x.iter().map(|v| (*v as f64).powi(2)).sum::<f64>() / x.len() as f64).sqrt();
    let dc = m.iter().sum::<f64>() / m.len() as f64;
    // A click: a second difference of a single sample that stands far out from its neighbours
    // within 10 ms.
    let d: Vec<f64> = m.windows(3).map(|w| (w[2] - 2.0 * w[1] + w[0]).abs()).collect();
    let mut click = (0.0, 0.0);
    let w = 240;
    for c in (w..d.len().saturating_sub(w)).step_by(64) {
        let near = d[c - w..c + w].iter().sum::<f64>() / (2 * w) as f64;
        let top = d[c..c + 64].iter().fold(0.0f64, |a, b| a.max(*b));
        let v = top / (near + 1e-4);
        if v > click.0 {
            click = (v, c as f64 / SR);
        }
    }
    let n = 8192;
    let mut acc = vec![0.0; n / 2];
    let mut k = 0;
    for c in m.chunks_exact(n) {
        for (a, p) in acc.iter_mut().zip(power(c)) {
            *a += p;
        }
        k += 1;
    }
    let hz = SR / n as f64;
    let bands = BANDS.windows(2).map(|b| {
        let s: f64 = acc.iter().enumerate().filter(|(i, _)| (*i as f64 * hz) >= b[0] && (*i as f64 * hz) < b[1]).map(|(_, p)| p).sum();
        (b[0], db(s / k.max(1) as f64 / 3.0))
    });
    let bands = bands.collect();
    let (mut a, mut b, mut ab) = (1e-12, 1e-12, 0.0);
    for f in x.chunks_exact(2) {
        a += (f[0] as f64).powi(2);
        b += (f[1] as f64).powi(2);
        ab += f[0] as f64 * f[1] as f64;
    }
    Report { peak, rms, lufs: lufs(x), dc, click, bands, corr: ab / (a * b).sqrt() }
}
impl std::fmt::Display for Report {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "peak {:6.2} dB  rms {:6.2}  LUFS {:6.2}  DC {:+.5}  click {:5.1}@{:5.2}s  corr {:+.2}\n   bands", 2.0 * db(self.peak), 2.0 * db(self.rms), self.lufs, self.dc, self.click.0, self.click.1, self.corr)?;
        for (hz, v) in &self.bands {
            write!(f, " {hz:.0}:{v:.0}")?;
        }
        Ok(())
    }
}

pub fn wav(path: &Path, x: &[f32]) {
    let n = x.len() as u32 * 2;
    let mut o = Vec::with_capacity(44 + n as usize);
    o.extend(b"RIFF");
    o.extend((36 + n).to_le_bytes());
    o.extend(b"WAVEfmt ");
    o.extend(16u32.to_le_bytes());
    o.extend([1u8, 0, 2, 0]);
    o.extend(48_000u32.to_le_bytes());
    o.extend(192_000u32.to_le_bytes());
    o.extend([4u8, 0, 16, 0]);
    o.extend(b"data");
    o.extend(n.to_le_bytes());
    for v in x {
        o.extend(((v.clamp(-1.0, 1.0) * 32767.0).round() as i16).to_le_bytes());
    }
    std::fs::write(path, o).expect("cannot write the WAV");
}

const DIGITS: [u16; 12] = [0b111_101_101_101_111, 0b010_110_010_010_111, 0b111_001_111_100_111, 0b111_001_111_001_111, 0b101_101_111_001_001, 0b111_100_111_001_111, 0b111_100_111_101_111, 0b111_001_010_010_010, 0b111_101_111_101_111, 0b111_101_111_001_111, 0b101_110_100_110_101, 0b000_000_000_000_000];
struct Img {
    w: usize,
    h: usize,
    px: Vec<u8>,
}
impl Img {
    fn set(&mut self, x: usize, y: usize, c: [u8; 3]) {
        if x < self.w && y < self.h {
            self.px[(y * self.w + x) * 3..][..3].copy_from_slice(&c);
        }
    }
    fn text(&mut self, x: usize, y: usize, s: &str) {
        for (i, ch) in s.chars().enumerate() {
            let g = DIGITS[match ch {
                '0'..='9' => ch as usize - 48,
                'k' => 10,
                _ => 11,
            }];
            for r in 0..10 {
                for c in 0..6 {
                    if g >> (14 - (r / 2 * 3 + c / 2)) & 1 == 1 {
                        self.set(x + i * 8 + c, y + r, [255, 255, 255]);
                    }
                }
            }
        }
    }
}
/// A spectrogram (30 Hz..16 kHz, logarithmic) above the envelope.
pub fn picture(path: &Path, x: &[f32]) {
    let m = mono(x);
    let (w, sh, eh, left) = (1400usize, 520usize, 150usize, 40usize);
    let mut im = Img { w: w + left, h: sh + eh, px: vec![12; (w + left) * (sh + eh) * 3] };
    let n = 4096;
    let secs = m.len() as f64 / SR;
    let y_of = |hz: f64| ((1.0 - (hz / 30.0).ln() / (16_000.0f64 / 30.0).ln()) * (sh - 1) as f64) as usize;
    for c in 0..w {
        let at = (c as f64 / w as f64 * m.len() as f64) as usize;
        let s: Vec<f64> = (0..n).map(|i| m.get((at + i).wrapping_sub(n / 2)).copied().unwrap_or(0.0)).collect();
        let p = power(&s);
        for y in 0..sh {
            let f = |y: f64| 30.0 * (16_000.0f64 / 30.0).powf(1.0 - y / sh as f64) / SR * n as f64;
            let (lo, hi) = (f(y as f64 + 1.0), f(y as f64));
            let (i0, i1) = (lo.floor() as usize, (hi.ceil() as usize).min(n / 2 - 1));
            let v = p[i0.min(n / 2 - 1)..=i1].iter().fold(0.0f64, |a, b| a.max(*b));
            let t = ((db(v) + 110.0) / 90.0).clamp(0.0, 1.0);
            let col = [(255.0 * (t * 1.6).min(1.0).powf(1.2)) as u8, (255.0 * (t * 1.5 - 0.5).clamp(0.0, 1.0)) as u8, (255.0 * ((t * 3.0).min(1.0) * (1.0 - t) * 0.9 + (t * 4.0 - 3.0).max(0.0))).min(255.0) as u8];
            im.set(left + c, y, col);
        }
        let a = &m[at..(at + m.len() / w).min(m.len())];
        let pk = a.iter().fold(0.0f64, |a, b| a.max(b.abs()));
        let rms = (a.iter().map(|v| v * v).sum::<f64>() / a.len().max(1) as f64).sqrt();
        let mid = sh + eh / 2;
        for d in 0..(pk * eh as f64 * 0.5) as usize {
            let c2 = if (d as f64) < rms * eh as f64 * 0.5 { [255, 190, 90] } else { [150, 90, 60] };
            im.set(left + c, mid + d, c2);
            im.set(left + c, mid - d, c2);
        }
    }
    for (hz, s) in [(60.0, "60"), (125.0, "125"), (250.0, "250"), (500.0, "500"), (1000.0, "1k"), (2000.0, "2k"), (4000.0, "4k"), (8000.0, "8k")] {
        let y = y_of(hz);
        im.text(2, y.saturating_sub(5), s);
        for c in (0..w).step_by(6) {
            im.set(left + c, y, [90, 90, 110]);
        }
    }
    let every = if secs > 20.0 { 5.0 } else { 1.0 };
    let mut t = 0.0;
    while t < secs {
        let c = left + (t / secs * w as f64) as usize;
        im.text(c + 2, sh + 2, &format!("{t:.0}"));
        for y in (0..sh + eh).step_by(8) {
            im.set(c, y, [90, 90, 110]);
        }
        t += every;
    }
    let file = std::fs::File::create(path).expect("cannot create the PNG");
    let mut e = png::Encoder::new(std::io::BufWriter::new(file), im.w as u32, im.h as u32);
    e.set_color(png::ColorType::Rgb);
    e.set_depth(png::BitDepth::Eight);
    e.write_header().unwrap().write_image_data(&im.px).unwrap();
}
