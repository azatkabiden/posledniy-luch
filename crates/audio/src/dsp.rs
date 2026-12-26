//! Кирпичики синтеза: шум, фильтры, сглаживание, линии задержки. Всё без выделений в обработке.

pub const SR: f32 = 48_000.0;
/// Управление обновляется раз в блок (1.3 мс), внутри блока громкости идут линейно.
pub const BLOCK: usize = 64;
pub const DT: f32 = BLOCK as f32 / SR;
pub type Buf = [f32; BLOCK];

/// xorshift: для звука важны скорость и отсутствие коротких циклов, а не качество.
#[derive(Clone)]
pub struct Rng(u32);
impl Rng {
    pub fn new(seed: u32) -> Self {
        Self(seed.wrapping_mul(0x9E37_79B9) | 1)
    }
    #[inline(always)]
    pub fn bits(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        x
    }
    /// [-1, 1)
    #[inline(always)]
    pub fn white(&mut self) -> f32 {
        self.bits() as i32 as f32 * (1.0 / 2_147_483_648.0)
    }
    /// [0, 1)
    #[inline(always)]
    pub fn unit(&mut self) -> f32 {
        (self.bits() >> 8) as f32 * (1.0 / 16_777_216.0)
    }
    #[inline]
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.unit()
    }
    #[inline]
    pub fn chance(&mut self, p: f32) -> bool {
        self.unit() < p
    }
    /// Колокол около нуля, [-1, 1]: человеческая неточность.
    #[inline]
    pub fn human(&mut self) -> f32 {
        (self.white() + self.white() + self.white()) * (1.0 / 3.0)
    }
}

/// Розовый шум (фильтр Келлета).
#[derive(Clone, Default)]
pub struct Pink([f32; 3]);
impl Pink {
    #[inline(always)]
    pub fn tick(&mut self, w: f32) -> f32 {
        let b = &mut self.0;
        b[0] = 0.99765 * b[0] + w * 0.099_046;
        b[1] = 0.963 * b[1] + w * 0.296_516_4;
        b[2] = 0.57 * b[2] + w * 1.052_691_3;
        (b[0] + b[1] + b[2] + w * 0.1848) * 0.22
    }
}

/// Синус от фазы в оборотах. Точности 1e-4 хватает для тембра, а стоит он в разы дешевле `f32::sin`.
#[inline(always)]
pub fn sin_turn(x: f32) -> f32 {
    let x = x - x.round();
    let y = x * (8.0 - 16.0 * x.abs());
    y * (0.775 + 0.225 * y.abs())
}
#[inline]
pub fn midi_hz(m: f32) -> f32 {
    440.0 * ((m - 69.0) * (1.0 / 12.0)).exp2()
}
#[inline]
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
#[inline]
pub fn step(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
/// Коэффициент однополюсного сглаживания с постоянной времени `t` секунд при шаге `dt`.
#[inline]
pub fn pole(t: f32, dt: f32) -> f32 {
    1.0 - (-dt / t.max(1e-5)).exp()
}
/// Равномощная панорама: x от -1 (слева) до 1 (справа).
#[inline]
pub fn pan(x: f32) -> (f32, f32) {
    let a = (x.clamp(-1.0, 1.0) + 1.0) * 0.125;
    (sin_turn(a + 0.25), sin_turn(a))
}
/// Мягкое насыщение, единичный наклон в нуле, предел ±1.
#[inline(always)]
pub fn soft(x: f32) -> f32 {
    let x = x.clamp(-3.0, 3.0);
    x * (27.0 + x * x) / (27.0 + 9.0 * x * x)
}

/// Линейный отрезок значения внутри блока.
#[derive(Clone, Copy)]
pub struct Ramp {
    a: f32,
    d: f32,
}
impl Ramp {
    #[inline(always)]
    pub fn at(self, i: usize) -> f32 {
        self.a + self.d * i as f32
    }
    pub fn end(self) -> f32 {
        self.a + self.d * BLOCK as f32
    }
    pub fn silent(self) -> bool {
        self.a.abs() < 1e-5 && self.end().abs() < 1e-5
    }
    pub fn line(a: f32, b: f32) -> Self {
        Self { a, d: (b - a) / BLOCK as f32 }
    }
}
/// Параметр, который не умеет прыгать: разные времена на рост и на спад.
#[derive(Clone)]
pub struct Glide {
    pub v: f32,
    up: f32,
    down: f32,
}
impl Glide {
    pub fn new(v: f32, up: f32, down: f32) -> Self {
        Self { v, up: pole(up, DT), down: pole(down, DT) }
    }
    #[inline]
    pub fn to(&mut self, target: f32) -> Ramp {
        let a = self.v;
        self.v += (target - a) * if target > a { self.up } else { self.down };
        if (target - self.v).abs() < 1e-7 {
            self.v = target;
        }
        Ramp::line(a, self.v)
    }
}

/// Медленное случайное блуждание [-1, 1]: сглаженный шум с заданной частотой.
#[derive(Clone)]
pub struct Drift {
    a: f32,
    b: f32,
    t: f32,
    rate: f32,
    rng: Rng,
}
impl Drift {
    pub fn new(seed: u32, hz: f32) -> Self {
        let mut rng = Rng::new(seed);
        rng.bits();
        let a = rng.white();
        Self { a, b: rng.white(), t: rng.unit(), rate: hz * DT, rng }
    }
    /// Один шаг на блок.
    pub fn next(&mut self) -> f32 {
        self.advance(self.rate)
    }
    pub fn advance(&mut self, d: f32) -> f32 {
        self.t += d;
        if self.t >= 1.0 {
            self.t = self.t.fract();
            self.a = self.b;
            self.b = self.rng.white();
        }
        lerp(self.a, self.b, self.t * self.t * (3.0 - 2.0 * self.t))
    }
}

/// Однополюсный ФНЧ.
#[derive(Clone, Copy, Default)]
pub struct Lp1 {
    pub z: f32,
    k: f32,
}
impl Lp1 {
    pub fn hz(f: f32) -> Self {
        let mut s = Self::default();
        s.set(f);
        s
    }
    pub fn set(&mut self, f: f32) {
        self.k = 1.0 - (-std::f32::consts::TAU * f / SR).exp();
    }
    #[inline(always)]
    pub fn lp(&mut self, x: f32) -> f32 {
        self.z += (x - self.z) * self.k;
        self.z
    }
    #[inline(always)]
    pub fn hp(&mut self, x: f32) -> f32 {
        x - self.lp(x)
    }
}

/// Фильтр переменных состояния (TPT): устойчив при любой скорости модуляции частоты.
#[derive(Clone, Copy, Default)]
pub struct Svf {
    s1: f32,
    s2: f32,
    a1: f32,
    a2: f32,
    a3: f32,
    k: f32,
}
impl Svf {
    pub fn new(f: f32, q: f32) -> Self {
        let mut s = Self::default();
        s.set(f, q);
        s
    }
    pub fn set(&mut self, f: f32, q: f32) {
        let g = (std::f32::consts::PI * f.clamp(10.0, 20_000.0) / SR).tan();
        self.k = 1.0 / q;
        self.a1 = 1.0 / (1.0 + g * (g + self.k));
        self.a2 = g * self.a1;
        self.a3 = g * self.a2;
    }
    /// (нижние, полоса до нормировки)
    #[inline(always)]
    fn run(&mut self, x: f32) -> (f32, f32) {
        let v3 = x - self.s2;
        let v1 = self.a1 * self.s1 + self.a2 * v3;
        let v2 = self.s2 + self.a2 * self.s1 + self.a3 * v3;
        self.s1 = 2.0 * v1 - self.s1;
        self.s2 = 2.0 * v2 - self.s2;
        (v2, v1)
    }
    #[inline(always)]
    pub fn lp(&mut self, x: f32) -> f32 {
        self.run(x).0
    }
    /// Полоса с единичным усилением в центре.
    #[inline(always)]
    pub fn bp(&mut self, x: f32) -> f32 {
        self.run(x).1 * self.k
    }
    #[inline(always)]
    pub fn hp(&mut self, x: f32) -> f32 {
        let (l, b) = self.run(x);
        x - self.k * b - l
    }
    /// Колокол: `g` линейное усиление в центре.
    #[inline(always)]
    pub fn bell(&mut self, x: f32, g: f32) -> f32 {
        x + self.bp(x) * (g - 1.0)
    }
}

/// Кольцевая задержка длиной в степень двойки.
#[derive(Clone)]
pub struct Delay {
    buf: Box<[f32]>,
    mask: usize,
    pos: usize,
}
impl Delay {
    pub fn new(min_len: usize) -> Self {
        let n = min_len.next_power_of_two();
        Self { buf: vec![0.0; n].into_boxed_slice(), mask: n - 1, pos: 0 }
    }
    #[inline(always)]
    pub fn push(&mut self, x: f32) {
        self.pos = (self.pos + 1) & self.mask;
        self.buf[self.pos & self.mask] = x;
    }
    /// Значение, записанное `d` тактов назад (0 = последнее).
    #[inline(always)]
    pub fn tap(&self, d: usize) -> f32 {
        self.buf[self.pos.wrapping_sub(d) & self.mask]
    }
    #[inline(always)]
    pub fn frac(&self, d: f32) -> f32 {
        let i = d as usize;
        let f = d - i as f32;
        let (a, b) = (self.tap(i), self.tap(i + 1));
        a + (b - a) * f
    }
}

/// Полюса с затуханием: удар по дереву, колокол, корпус доски.
#[derive(Clone, Copy)]
pub struct Modes<const N: usize> {
    c: [f32; N],
    s: [f32; N],
    x: [f32; N],
    y: [f32; N],
}
impl<const N: usize> Modes<N> {
    pub const SILENT: Self = Self { c: [0.0; N], s: [0.0; N], x: [0.0; N], y: [0.0; N] };
    /// `t60` время спада на 60 дБ, с.
    pub fn tune(&mut self, k: usize, hz: f32, t60: f32) {
        let r = (-6.908 / (t60.max(1e-3) * SR)).exp();
        let w = std::f32::consts::TAU * hz.min(SR * 0.45) / SR;
        self.c[k] = r * w.cos();
        self.s[k] = r * w.sin();
    }
    /// Толкнуть моду: выход стартует с нуля, щелчка нет.
    pub fn hit(&mut self, k: usize, a: f32) {
        self.x[k] += a;
    }
    pub fn energy(&self) -> f32 {
        self.x.iter().chain(&self.y).map(|v| v * v).sum()
    }
    #[inline(always)]
    pub fn tick(&mut self, drive: f32) -> f32 {
        let mut o = 0.0;
        for k in 0..N {
            let x = self.x[k] + drive;
            let nx = self.c[k] * x - self.s[k] * self.y[k];
            self.y[k] = self.s[k] * x + self.c[k] * self.y[k];
            self.x[k] = nx;
            o += self.y[k];
        }
        o
    }
}

/// Денормалы сбрасываются в ноль: хвосты фильтров не должны тормозить поток звука.
pub fn flush_denormals() {
    #[cfg(target_arch = "aarch64")]
    // SAFETY: меняется только бит FZ (24) режима округления текущего потока.
    unsafe {
        let mut f: u64;
        std::arch::asm!("mrs {}, fpcr", out(reg) f);
        f |= 1 << 24;
        std::arch::asm!("msr fpcr, {}", in(reg) f);
    }
    #[cfg(target_arch = "x86_64")]
    // SAFETY: регистр режима есть у каждого x86_64; биты 15 и 6 сбрасывают денормалы на выходе и входе.
    unsafe {
        let mut m = 0u32;
        std::arch::asm!("stmxcsr [{}]", in(reg) &mut m, options(nostack));
        m |= 1 << 15 | 1 << 6;
        std::arch::asm!("ldmxcsr [{}]", in(reg) &m, options(nostack));
    }
}
