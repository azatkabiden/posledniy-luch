//! Рельеф горы истории. Одна непрерывная форма от острия вершины до площади, уровни вырезают из неё окна,
//! поэтому конец одного уровня и начало следующего это один и тот же снег.
use super::plan::{LAST, SITES, END, GATE, LEN, Plan, STREET, TOP, start};
use crate::curve::{Table, bell, mix, smax, smooth};
use crate::layout::{House, LAMP_SIDE};
use crate::relief::vn;
use glam::{Vec2, vec2};
use std::f32::consts::PI;

pub struct Slope {
    pub plan: Plan,
    pads: Vec<(House, f32)>,
    /// Половина плоской спины у вершины.
    crest: Table,
}

/// Доли участков в точке Z; сумма единица, переходы растянуты вокруг границ.
pub fn weights(z: f32) -> [f32; SITES.len()] {
    let edge = [(-260.0, 120.0), (-60.0, 320.0), (-150.0, 260.0), (-120.0, 260.0)];
    let mut w = [0.0; SITES.len()];
    let mut left = 1.0;
    for k in 0..LAST {
        let s = start(k + 1);
        let on = smooth(s + edge[k].0, s + edge[k].1, z);
        w[k] = left * (1.0 - on);
        left *= on;
    }
    w[LAST] = left;
    w
}

/// Перед концом кулуара трасса выходит на гребень: справа вместо стены овраг, который уносит лавину.
fn shelter(z: f32) -> f32 {
    smooth(start(3) - 330.0, start(3) - 190.0, z) * (1.0 - smooth(start(3) - 20.0, start(3) + 420.0, z))
}

impl Slope {
    pub fn new(plan: Plan) -> Self {
        let crest = Table::ease(&[
            (TOP - 1800.0, 1.0), (TOP - 60.0, 1.5), (TOP - 12.0, 5.0), (TOP + 6.0, 11.0), (TOP + 90.0, 19.0), (TOP + 220.0, 40.0), (TOP + 430.0, 105.0), (TOP + 800.0, 150.0), (END, 150.0),
        ]);
        let mut r = Self { plan, pads: vec![], crest };
        r.pads = r.plan.l.houses.iter().map(|h| (*h, r.height(h.pos))).collect();
        r
    }

    /// Поперечный профиль крупной формы, `u` смещение от оси.
    fn cross(&self, u: f32, z: f32) -> f32 {
        let a = u.abs();
        let w = weights(z);
        let bent = z + 90.0 * (vn(vec2(u, z), 130.0, 13) - 0.5) - 0.35 * a;
        let n = vn(vec2(bent, u.signum() * 90.0), 170.0, 11);
        let n2 = vn(vec2(bent, u.signum() * 50.0 + 400.0), 95.0, 12);
        let mut h = 0.0;
        if w[0] > 0.0 {
            // У острия склоны падают на все стороны, ниже спина с чашами и скальным ребром по краям.
            let tip = 1.0 - smooth(TOP + 260.0, TOP + 900.0, z);
            let cone = -1.02 * smax(a - self.crest.at(z), 0.0, 10.0) + 0.42 * smax(a - 330.0, 0.0, 120.0);
            let lip = if u > 0.0 { 92.0 } else { 78.0 } + 24.0 * (n - 0.5);
            let bowl = -34.0 * smooth(lip, lip + 110.0, a) + (24.0 + 16.0 * (n2 - 0.5)) * smooth(220.0, 318.0, a) - 0.60 * smax(a - 335.0, 0.0, 60.0);
            h += w[0] * mix(bowl, cone, tip);
        }
        let wood = w[1] + 0.75 * w[3];
        if wood > 0.0 {
            let e = 225.0 + 60.0 * (n - 0.5);
            h += wood * (13.0 * smooth(30.0, 220.0, a) + (42.0 + 24.0 * (n2 - 0.5)) * smooth(e, e + 140.0, a) - 0.50 * smax(a - 520.0, 0.0, 160.0));
        }
        if w[2] > 0.0 {
            // Кулуар: дно, снежный вал, скальная стена. Перед убежищем правая стена обрывается в боковой овраг.
            let e = a - self.plan.half(z, u.signum()) - 1.0;
            let bank = (4.5 + 11.0 * n) * smooth(0.0, 13.0 + 10.0 * n2, e);
            let wall = (54.0 + 30.0 * (n2 - 0.5)) * smooth(10.0, 92.0, e);
            let shelter = shelter(z);
            let right = if u < 0.0 { shelter } else { 0.0 };
            let gully = -11.0 * smooth(16.0, 70.0, a);
            let left = mix(1.0, 0.45, shelter);
            h += w[2] * (mix((bank + wall) * left, gully, right) - 0.55 * smax(a - 300.0, 0.0, 120.0));
        }
        if w[4] > 0.0 {
            let open = 1.0 - 0.75 * smooth(END + 20.0, END + 360.0, z);
            h += w[4] * open * (0.055 * smax(a - 17.0, 0.0, 14.0) + (36.0 + 18.0 * (n2 - 0.5)) * smooth(125.0, 345.0, a) - 0.40 * smax(a - 760.0, 0.0, 200.0));
        }
        h
    }

    pub fn macro_height(&self, p: Vec2) -> f32 {
        let (x, z) = (p.x, p.y);
        let l = &self.plan.l;
        let (u, s) = (x - l.route.x.at(z), l.route.x.slope(z));
        let near = 1.0 - smooth(18.0, 95.0, u.abs());
        let calm = smooth(TOP + 40.0, TOP + 300.0, z);
        let ze = z + (u * s / (1.0 + s * s)).clamp(-30.0, 30.0) * near + (1.0 - near) * calm * 22.0 * (vn(p, 105.0, 21) - 0.5);
        l.profile.at(ze) + self.cross(u, z)
    }

    /// Тело горы за пределами сетки уровней: то же, но рёбра и ложбины раскачаны шумом, а внизу всё уходит в долину.
    pub fn body(&self, p: Vec2) -> f32 {
        let a = (p.x.abs() - 448.0).max(TOP - 160.0 - p.y).max(0.0);
        let far = smooth(200.0, 1800.0, a);
        let warp = vec2(vn(p, 1500.0, 171), vn(p, 1500.0, 172)) - 0.5;
        // Отроги отходят назад стрелой: линия гребня не стоит поперёк хребта, а ниспадает от вершины.
        let q = p + warp * vec2(900.0, 1700.0) * far + vec2(0.0, 0.55 * a * far);
        // Рёбра звездой от вершины и ёлочкой вниз по хребту.
        let rib = 1.0 - (2.0 * vn(vec2(q.y + 0.6 * q.x.abs(), q.x.signum() * 700.0 + 0.25 * q.x), 1050.0, 173) - 1.0).abs();
        self.macro_height(q) + far * (420.0 * (rib - 0.55) - 0.10 * a) - 900.0 * smooth(END + 300.0, END + 2200.0, p.y)
    }

    pub fn height(&self, p: Vec2) -> f32 {
        let (x, z) = (p.x, p.y);
        let (plan, l) = (&self.plan, &self.plan.l);
        let w = weights(z);
        let wood = w[1] + w[3];
        let (d, zc, l2) = l.route.project(x, z);
        let a = d.abs();
        let mut h = self.macro_height(p);

        let flat = plan.flat.at(z);
        let mut off = smooth(flat, flat + 21.0, a);
        // Под перилами и на подъезде к ним снег ровный.
        let mut aside = plan.rails.iter().filter(|r| z > r.z - 40.0 && z < r.z + r.len + 40.0).fold(1.0f32, |m, r| {
            let past = (r.z - 14.0 - z).max(z - r.z - r.len - 8.0).max(0.0);
            m.min(smooth(1.0, 9.0, vec2(0.45 * past, ((d - r.off).abs() - 2.0).max(0.0)).length()))
        });
        off *= aside;
        let run = smooth(TOP - 6.0, TOP + 12.0, z);
        // У острия ложбина уже и чуть глубже: спина горы держит райдера, хотя склоны падают в двадцати метрах.
        let tip = 1.0 - smooth(TOP + 60.0, TOP + 260.0, z);
        let mut trough = -run * (w[0] * mix(1.4 * bell(d / 27.0), 1.7 * bell(d / 11.0), tip) + 0.95 * w[1] * bell(d / 12.0) + 0.40 * w[3] * bell(d / 27.0));
        for t in &l.trails {
            if !t.covers(z) {
                continue;
            }
            let (q, ..) = t.project(x, z);
            let end = smooth(t.x.z0, t.x.z0 + 70.0, z) * (1.0 - smooth(t.x.z1() - 60.0, t.x.z1(), z));
            let calm = 1.0 - end * (1.0 - smooth(4.0, 20.0, q.abs()));
            (off, aside) = (off * calm, aside * calm);
            trough = trough.min(-0.95 * end * bell(q / 11.0));
            // Между петлёй и трассой растёт лесной остров.
            let (rx, du) = (l.route.x.at(z), t.x.at(z) - l.route.x.at(z));
            if du.abs() > 12.0 {
                let k = (x - rx) / du;
                if (0.0..1.0).contains(&k) {
                    let s = (PI * k).sin();
                    h += 5.0 * s * s * smooth(22.0, 70.0, du.abs()) * (0.75 + 0.5 * vn(p, 60.0, 31));
                }
            }
        }
        h += trough;

        if w[0] > 0.0 {
            // Надувы: вытянутые по ветру дюны с острым гребнем.
            let q = vec2(0.86 * x + 0.51 * z, -0.51 * x + 0.86 * z);
            let q = vn(vec2(q.x / 120.0, q.y / 46.0), 1.0, 41);
            let dune = 1.0 - smax((2.0 * q - 1.0).abs(), 0.0, 0.22);
            let open = w[0] * smooth(TOP + 60.0, TOP + 260.0, z);
            h += open * (3.4 * (dune - 0.55) * mix(0.10, 1.0, smooth(16.0, 70.0, a) * aside) + 1.6 * (vn(p, 31.0, 42) - 0.5) * off);
        }
        h += wood * off * (3.2 * (vn(p, 42.0, 51) - 0.5) + 0.85 * (vn(p, 13.0, 52) - 0.5) + 0.30 * (vn(p, 5.6, 53) - 0.5));

        // Скалы: рёбра вокруг острия и по краям хребта, стены кулуара.
        let u = x - l.route.x.at(z);
        let cliff = w[0] * mix(smooth(262.0, 330.0, u.abs() + 26.0 * (vn(p, 55.0, 71) - 0.5)), smooth(8.0, 60.0, u.abs() - self.crest.at(z)), 1.0 - smooth(TOP + 260.0, TOP + 700.0, z));
        let walls = w[2] * smooth(14.0, 44.0, a - plan.half(z, d.signum())) * (1.0 - if d < 0.0 { 1.0 } else { 0.8 } * shelter(z));
        let rim = cliff.max(walls);
        if rim > 0.0 {
            // Контрфорсы: рёбра идут поперёк хода вниз по стенке, между ними снежные кулуары.
            let q = p + 26.0 * vec2(vn(p, 52.0, 76) - 0.5, vn(p, 52.0, 77) - 0.5) + 6.0 * vec2(vn(p, 17.0, 79) - 0.5, vn(p, 17.0, 80) - 0.5);
            let rib = 1.0 - (2.0 * vn(vec2(q.x / 78.0, q.y / 25.0), 1.0, 72) - 1.0).abs();
            let small = 1.0 - (2.0 * vn(vec2(q.x / 26.0, q.y / 11.0), 1.0, 73) - 1.0).abs();
            let mass = mix(smooth(0.30, 0.62, vn(p, 85.0, 78)), 1.0, 0.5 * walls);
            h += rim * mass * (11.0 * rib * rib + 3.0 * small * rib - 4.5);
        }
        for i in &plan.islands {
            // Скала делит кулуар на две полосы: крутой нос, длинный снежный хвост.
            let t = (zc - i.z) * l2;
            let e = vec2((d - i.off) / i.r, if t < 0.0 { t / (0.45 * i.long) } else { t / i.long }).length();
            if e < 1.6 {
                h += 6.5 * (1.0 - smooth(0.45, 1.45, e)) * (0.75 + 0.5 * vn(p, 7.0, 74));
            }
        }

        for b in &plan.bumps {
            if (z - b.z).abs() < 90.0 {
                h += b.at(d, (zc - b.z) * l2);
            }
        }

        if w[4] > 0.0 {
            // Деревня: ровный вельвет, за столбами снежный борт, дальше дворы.
            let lamps = smooth(STREET.lamps.0 - 40.0, STREET.lamps.0 + 10.0, z) * (1.0 - smooth(STREET.lamps.1 - 10.0, STREET.lamps.1 + 18.0, z));
            let e = a - (STREET.side - LAMP_SIDE);
            let bank = smooth(7.2, 13.4, e) * (0.95 + 0.6 * (vn(p, 14.0, 61) - 0.5));
            let plaza = smooth(27.0, 60.0, (p - l.finish()).length());
            h += w[4] * lamps * bank + w[4] * off * plaza * (1.8 * (vn(p, 36.0, 62) - 0.5) + 0.5 * (vn(p, 9.0, 63) - 0.5) * smooth(9.0, 16.0, a));
        }
        h
    }

    pub fn padded(&self, p: Vec2) -> f32 {
        let mut h = self.height(p);
        if p.y > END - LEN {
            for (house, y) in &self.pads {
                let d = house.distance(p);
                if d < 7.5 {
                    h = mix(*y, h, smooth(1.2, 7.5, d));
                }
            }
        }
        h
    }

    /// Привал между воротами: утоптанный снег вокруг границы уровней.
    pub fn rest(&self, p: Vec2) -> f32 {
        let (d, zc, _) = self.plan.l.route.project(p.x, p.y);
        let near = (0..5).map(|k| (zc - start(k)).abs()).fold(f32::MAX, f32::min);
        (1.0 - smooth(GATE - 2.0, GATE + 14.0, near)) * (1.0 - smooth(7.0, 12.0, d.abs()))
    }
}
