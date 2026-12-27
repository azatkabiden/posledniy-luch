//! Свет и цвет по времени суток. Ключевые кадры взяты из утверждённых референсов (references/src/scene.glsl).
use crate::ride::{Conditions, NIGHT, Weather};
use glam::Vec3;

/// Азимут солнца фиксирован: солнце впереди-справа по спуску. Меняется только высота.
/// Горизонтальное направление на солнце (единичное, y = 0).
pub fn sun_azimuth() -> Vec3 {
    Vec3::new(-0.55, 0.0, 1.0).normalize()
}

#[derive(Clone, Copy, Debug)]
pub struct Atmosphere {
    /// Тангенс угла места солнца (может быть < 0 после заката).
    pub sun_tan: f32,
    pub sun_color: Vec3,
    pub zenith: Vec3,
    pub mid: Vec3,
    pub horizon: Vec3,
    /// Сияние вокруг солнца.
    pub glow: Vec3,
    pub cloud_lit: Vec3,
    pub cloud_dark: Vec3,
    pub fog: Vec3,
    pub fog_sun: Vec3,
    /// Рассеянный свет сверху и снизу (отскок от снега).
    pub amb_up: Vec3,
    pub amb_down: Vec3,
    /// Плотность дымки, 1/м у дна долины.
    pub fog_density: f32,
    /// Плотность приземного тумана для солнечных лучей.
    pub shafts: f32,
    pub stars: f32,
    pub exposure: f32,
}

const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

#[rustfmt::skip]
const KEYS: [(f32, Atmosphere); 6] = [
    // Закат на хребте (A1)
    (0.0, Atmosphere { sun_tan: 0.135, sun_color: v(8.0, 4.0, 1.76), zenith: v(0.10, 0.19, 0.50), mid: v(0.72, 0.34, 0.42), horizon: v(1.55, 0.70, 0.28),
        glow: v(1.4, 0.55, 0.16), cloud_lit: v(2.1, 0.92, 0.42), cloud_dark: v(0.74, 0.36, 0.44), fog: v(0.45, 0.32, 0.42), fog_sun: v(1.10, 0.50, 0.26),
        amb_up: v(0.25, 0.28, 0.50), amb_down: v(0.36, 0.28, 0.38), fog_density: 0.000075, shafts: 0.0004, stars: 0.0, exposure: 0.80 }),
    // Золотой лес с лучами (композиция A2 в закатном свете)
    (0.36, Atmosphere { sun_tan: 0.085, sun_color: v(7.4, 3.3, 1.25), zenith: v(0.11, 0.17, 0.44), mid: v(0.74, 0.36, 0.42), horizon: v(1.60, 0.70, 0.30),
        glow: v(1.35, 0.52, 0.17), cloud_lit: v(2.1, 0.80, 0.38), cloud_dark: v(0.66, 0.31, 0.42), fog: v(0.47, 0.33, 0.43), fog_sun: v(1.12, 0.52, 0.28),
        amb_up: v(0.24, 0.26, 0.47), amb_down: v(0.34, 0.26, 0.36), fog_density: 0.00009, shafts: 0.0065, stars: 0.0, exposure: 0.82 }),
    // Солнце у самого края: свет алый, тени синеют, воздух уже без золотой пыли
    (0.51, Atmosphere { sun_tan: 0.026, sun_color: v(6.3, 2.35, 1.02), zenith: v(0.085, 0.125, 0.36), mid: v(0.58, 0.27, 0.40), horizon: v(1.42, 0.54, 0.30),
        glow: v(1.10, 0.40, 0.17), cloud_lit: v(1.70, 0.58, 0.36), cloud_dark: v(0.48, 0.23, 0.36), fog: v(0.32, 0.22, 0.36), fog_sun: v(0.92, 0.41, 0.31),
        amb_up: v(0.18, 0.19, 0.37), amb_down: v(0.25, 0.185, 0.28), fog_density: 0.0001, shafts: 0.0011, stars: 0.05, exposure: 0.95 }),
    // Солнце село, розовое послесвечение
    (0.64, Atmosphere { sun_tan: -0.03, sun_color: v(0.0, 0.0, 0.0), zenith: v(0.055, 0.085, 0.25), mid: v(0.34, 0.19, 0.31), horizon: v(1.05, 0.42, 0.25),
        glow: v(0.80, 0.27, 0.10), cloud_lit: v(1.05, 0.38, 0.28), cloud_dark: v(0.27, 0.16, 0.26), fog: v(0.19, 0.15, 0.25), fog_sun: v(0.62, 0.29, 0.24),
        amb_up: v(0.115, 0.125, 0.25), amb_down: v(0.15, 0.115, 0.18), fog_density: 0.00011, shafts: 0.0, stars: 0.25, exposure: 1.15 }),
    // Вечер с фонариками (A3)
    (1.0, Atmosphere { sun_tan: -0.12, sun_color: v(0.0, 0.0, 0.0), zenith: v(0.012, 0.022, 0.068), mid: v(0.055, 0.075, 0.19), horizon: v(0.55, 0.24, 0.17),
        glow: v(0.50, 0.17, 0.06), cloud_lit: v(0.50, 0.20, 0.16), cloud_dark: v(0.07, 0.07, 0.14), fog: v(0.050, 0.062, 0.150), fog_sun: v(0.26, 0.13, 0.16),
        amb_up: v(0.030, 0.038, 0.085), amb_down: v(0.050, 0.045, 0.070), fog_density: 0.000085, shafts: 0.0, stars: 1.0, exposure: 1.6 }),
    // Глубокая ночь. Вместо солнца здесь луна: она стоит там же, впереди-справа, светит только через рассеянный свет и теней не даёт
    (NIGHT, Atmosphere { sun_tan: 0.17, sun_color: v(0.0, 0.0, 0.0), zenith: v(0.007, 0.020, 0.076), mid: v(0.019, 0.045, 0.140), horizon: v(0.062, 0.082, 0.188),
        glow: v(0.085, 0.070, 0.066), cloud_lit: v(0.180, 0.150, 0.190), cloud_dark: v(0.034, 0.046, 0.105), fog: v(0.028, 0.045, 0.118), fog_sun: v(0.068, 0.074, 0.142),
        amb_up: v(0.030, 0.040, 0.092), amb_down: v(0.040, 0.042, 0.078), fog_density: 0.000075, shafts: 0.0, stars: 1.0, exposure: 1.75 }),
];

/// Свет луны на снегу, как если бы она стояла прямо над ним. Чуть теплее неба: ночь синяя, но не ледяная.
pub const MOON: Vec3 = v(0.135, 0.146, 0.205);
/// Сколько в этом часу луны: до конца вечера её нет.
pub fn moon(tod: f32) -> f32 {
    smooth((tod - 1.0) / (NIGHT - 1.0))
}

/// Воздух в этом кадре: сколько в нём тумана и снега. По умолчанию его нет, и картинка остаётся прежней.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Air {
    /// Добавка к плотности дымки, 1/м.
    pub fog: f32,
    /// Сила метели 0..1 и порыв ветра 0..1.
    pub storm: f32,
    pub gust: f32,
}
/// Плотнее воздух не бывает: предмет в полутора секундах пути (40 м на самой большой скорости) сохраняет не меньше 42% контраста.
pub const THICKEST: f32 = 0.0215;
impl Air {
    /// `cloud`: насколько глаз внутри облака, 0..1. `calm`: игрок просил меньше движения, порывы не ходят.
    pub fn new(c: &Conditions, cloud: f32, time: f32, calm: bool) -> Self {
        let (fog, storm) = (c.amount(Weather::Fog), c.amount(Weather::Storm));
        let gust = if storm > 0.0 { gust(time, calm) } else { 0.0 };
        // Клочья внутри облака то гуще, то реже.
        let wisp = if calm { 0.85 } else { 0.82 + 0.18 * (time * 1.7).sin() * (time * 0.63 + 1.0).sin() };
        let snow = 0.0016 * c.amount(Weather::Snow);
        let d = 0.0165 * fog * (0.35 + 0.65 * fog) + 0.0165 * cloud * wisp + storm * (0.0095 + 0.0085 * gust) + snow;
        Self { fog: d.min(THICKEST), storm, gust }
    }
    /// Сколько неба и дали закрыто, 0..1.
    pub fn veil(&self) -> f32 {
        1.0 - (-self.fog * 330.0).exp()
    }
    /// Дальше этого расстояния в тумане ничего не разглядеть: рисовать там незачем.
    pub fn sight(&self) -> f32 {
        if self.fog > 0.004 { 5.2 / self.fog } else { f32::INFINITY }
    }
}
/// Насколько метель сильнее обычного ветра, м/с.
pub fn gale(c: &Conditions, time: f32, calm: bool) -> f32 {
    let storm = c.amount(Weather::Storm);
    if storm > 0.0 { storm * (4.0 + 7.0 * gust(time, calm)) } else { 0.0 }
}
/// Порыв метели 0..1: накатывает за пару секунд и отпускает. Одинаков для картинки, частиц и звука.
pub fn gust(time: f32, calm: bool) -> f32 {
    if calm {
        return 0.4;
    }
    let w = |f: f32, p: f32| (time * f + p).sin();
    smooth(0.5 + 0.30 * w(0.53, 0.0) + 0.22 * w(1.27, 1.9) + 0.12 * w(2.9, 0.7))
}

impl Atmosphere {
    pub fn at(tod: f32) -> Self {
        let t = tod.clamp(0.0, NIGHT);
        let i = KEYS.windows(2).position(|w| t <= w[1].0).unwrap_or(KEYS.len() - 2);
        let ((t0, a), (t1, b)) = (KEYS[i], KEYS[i + 1]);
        let k = (t - t0) / (t1 - t0);
        let f = |a: f32, b: f32| a + (b - a) * k;
        // Солнце гаснет ровно к моменту касания горизонта, а не линейно до следующего ключа.
        let sun_tan = f(a.sun_tan, b.sun_tan);
        let sun_color = if b.sun_color == Vec3::ZERO && a.sun_color != Vec3::ZERO {
            a.sun_color * v(1.0, 0.86, 0.72).lerp(Vec3::ONE, (sun_tan / a.sun_tan).clamp(0.0, 1.0)) * smooth((sun_tan + 0.004) / 0.03)
        } else {
            a.sun_color.lerp(b.sun_color, k)
        };
        Self {
            sun_tan,
            sun_color,
            zenith: a.zenith.lerp(b.zenith, k),
            mid: a.mid.lerp(b.mid, k),
            horizon: a.horizon.lerp(b.horizon, k),
            glow: a.glow.lerp(b.glow, k),
            cloud_lit: a.cloud_lit.lerp(b.cloud_lit, k),
            cloud_dark: a.cloud_dark.lerp(b.cloud_dark, k),
            fog: a.fog.lerp(b.fog, k),
            fog_sun: a.fog_sun.lerp(b.fog_sun, k),
            amb_up: a.amb_up.lerp(b.amb_up, k),
            amb_down: a.amb_down.lerp(b.amb_down, k),
            fog_density: f(a.fog_density, b.fog_density),
            shafts: f(a.shafts, b.shafts),
            stars: f(a.stars, b.stars),
            exposure: f(a.exposure, b.exposure),
        }
    }
    /// Тот же час сквозь туман, облако или метель. Прямой свет гаснет, а небо и даль сходятся к одному цвету воздуха.
    pub fn through(mut self, air: &Air, tod: f32) -> Self {
        let k = air.veil();
        if k <= 0.0 {
            return self;
        }
        // Воздух светится светом всего неба. Потолок бережёт глаза: белая мгла не должна слепить.
        let sky = self.mid * 0.42 + self.horizon * 0.16 + self.amb_up * 0.65;
        let mut own = self.fog.lerp(sky, 0.75);
        // Днём мгла белая, с намёком на закат; ночью она остаётся синей.
        let grey = own.dot(v(0.30, 0.55, 0.15));
        own = own.lerp(v(1.0, 0.97, 1.05) * grey, 0.40 * (1.0 - moon(tod))) * 1.15;
        own *= (0.50 / (own.max_element() * self.exposure)).min(1.0);
        let l = |a: Vec3, b: Vec3| a.lerp(b, k);
        // В сумерках небо напротив заката светлее на этот множитель (sky_base): без поправки мгла и небо за ней разошлись бы.
        let anti = Vec3::ONE.lerp(v(1.6, 1.25, 1.1), smooth((tod - 0.45) / 0.45));
        self.fog = l(self.fog, own);
        // Со стороны солнца мгла чуть теплее: где закат, понятно и в тумане.
        self.fog_sun = l(self.fog_sun, own * v(1.16, 1.08, 1.02).lerp(v(1.38, 1.14, 0.94), 1.0 - moon(tod)));
        self.horizon = l(self.horizon, own);
        self.mid = l(self.mid, own / anti);
        self.zenith = l(self.zenith, own * 0.66);
        self.cloud_lit = l(self.cloud_lit, own);
        self.cloud_dark = l(self.cloud_dark, own * 0.82);
        // Рассеянный свет в тумане того же цвета, что сам туман: ни синих теней, ни лиловой пыли.
        let tint = own / own.dot(v(0.30, 0.55, 0.15)).max(1e-4);
        for a in [&mut self.amb_up, &mut self.amb_down] {
            *a = l(*a, tint * a.dot(v(0.30, 0.55, 0.15)) * 1.15);
        }
        self.glow *= 1.0 - 0.94 * k;
        self.sun_color *= (1.0 - k * 1.12).max(0.0);
        self.shafts *= 1.0 - smooth(k * 1.6);
        self.stars *= 1.0 - k;
        self.fog_density += air.fog;
        self
    }
    /// Внутри облака, `k` насколько глубоко: закат пропитывает его насквозь, а на месте солнца стоит мягкое золотое пятно.
    /// Небо и даль получают один и тот же свет, поэтому шва между ними нет. `clear` это тот же час при ясном небе.
    pub fn inside(mut self, k: f32, clear: &Self) -> Self {
        if k <= 0.0 {
            return self;
        }
        let w = v(0.30, 0.55, 0.15);
        let tint = |c: Vec3| c / c.dot(w).max(1e-4);
        let warm = |c: Vec3, by: Vec3, a: f32| c.lerp(tint(by) * c.dot(w), a * k);
        let sun = clear.fog_sun.lerp(clear.horizon, 0.5);
        for c in [&mut self.fog, &mut self.mid, &mut self.zenith, &mut self.cloud_lit, &mut self.cloud_dark, &mut self.amb_up, &mut self.amb_down] {
            *c = warm(*c, sun, 0.17);
        }
        self.horizon = warm(self.horizon, sun, 0.30) * (1.0 + 0.10 * k);
        self.fog_sun = warm(self.fog_sun, sun, 0.62) * (1.0 + 0.55 * k);
        self.glow = self.glow.lerp(tint(sun) * self.fog.dot(w) * 1.7, k);
        self
    }
    /// Под сплошным слоем облаков: солнца и звёзд нет, купол ровный, даль тонет раньше.
    pub fn under(mut self, k: f32) -> Self {
        if k <= 0.0 {
            return self;
        }
        let w = v(0.30, 0.55, 0.15);
        let lid = self.mid * 0.45 + self.cloud_dark * 0.35 + self.horizon * 0.10;
        // Сквозь слой закат просвечивает слабо: остаётся спокойный сизый свет, а у самого горизонта тёплая полоса.
        let lid = lid.lerp(v(0.92, 0.98, 1.22) * lid.dot(w), 0.38);
        let l = |a: Vec3, b: Vec3| a.lerp(b, k * 0.85);
        let tint = lid / lid.dot(w).max(1e-4);
        for a in [&mut self.amb_up, &mut self.amb_down] {
            *a = l(*a, tint * a.dot(w));
        }
        self.fog = l(self.fog, lid);
        self.fog_sun = l(self.fog_sun, lid * v(1.25, 1.10, 1.0));
        self.zenith = l(self.zenith, lid * 0.80);
        self.mid = l(self.mid, lid);
        self.horizon = l(self.horizon, (lid * 1.25).lerp(self.horizon, 0.20));
        self.cloud_lit = l(self.cloud_lit, lid * 1.35);
        self.cloud_dark = l(self.cloud_dark, lid * 0.75);
        self.glow *= 1.0 - 0.9 * k;
        self.sun_color *= 1.0 - k;
        self.shafts *= 1.0 - k;
        self.stars *= 1.0 - k;
        self.fog_density += 0.0005 * k;
        self
    }
    pub fn sun_dir(&self) -> Vec3 {
        (sun_azimuth() + Vec3::Y * self.sun_tan).normalize()
    }
}

/// Плавное включение лампы, загорающейся при `on_at`.
pub fn lamp_level(tod: f32, on_at: f32) -> f32 {
    smooth((tod - on_at) / 0.02)
}
pub fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sun_is_continuous_and_dark_after_sunset() {
        let mut prev = Atmosphere::at(0.0).sun_color;
        for i in 1..=1000 {
            let a = Atmosphere::at(i as f32 / 1000.0);
            assert!((a.sun_color - prev).length() < 0.6, "скачок света на {i}");
            prev = a.sun_color;
        }
        assert_eq!(Atmosphere::at(0.7).sun_color, Vec3::ZERO);
        assert_eq!((Atmosphere::at(NIGHT).sun_color, moon(1.0), moon(NIGHT)), (Vec3::ZERO, 0.0, 1.0));
        assert_eq!(Atmosphere::at(0.0).sun_color, KEYS[0].1.sun_color);
    }

    /// Предмет в полутора секундах пути виден в любую погоду, а обычный воздух ничего не меняет.
    #[test]
    fn weather_keeps_the_way_readable() {
        let plain = Air::new(&Conditions::default(), 0.0, 5.0, false);
        assert_eq!((plain, plain.sight()), (Air::default(), f32::INFINITY));
        assert_eq!(format!("{:?}", Atmosphere::at(0.3).through(&plain, 0.3)), format!("{:?}", Atmosphere::at(0.3)));
        for weather in Weather::ALL {
            for i in 0..600 {
                let c = Conditions { weather, power: 1.0, ..Default::default() };
                let a = Air::new(&c, (weather == Weather::Clouds) as u8 as f32, i as f32 * 0.1, false);
                assert!((-a.fog * 40.0).exp() > 0.42, "{weather:?}: {}", a.fog);
                let t = Atmosphere::at(0.0).through(&a, 0.0);
                assert!(a.fog < 0.01 || (t.fog * t.exposure).max_element() < 0.53, "{weather:?}: мгла слепит");
            }
        }
        assert_eq!(gust(3.0, true), gust(9.0, true));
    }
}
