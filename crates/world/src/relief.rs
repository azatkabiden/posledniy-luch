//! Terrain of the rideable mountain. `macro_height` is the broad shape without detail: the distant
//! mountains use it too, so the seam matches by itself. `height` adds everything you ride on.
use crate::curve::{Table, bell, mix, smax, smooth};
use crate::layout::{FINISH_Z, House, LAMPS_Z, Layout};
use core3d::noise::hash2i;
use glam::{Vec2, vec2};

/// Gradient noise 0..1 with a typical patch size of `cell`. The grid is rotated by its own angle for each
/// seed, so the compass directions do not show through in glades and rocks.
pub fn vn(p: Vec2, cell: f32, seed: u32) -> f32 {
    let (sn, cs) = (0.5 + seed as f32 * 2.399_963).sin_cos();
    let p = vec2(cs * p.x - sn * p.y, sn * p.x + cs * p.y) / cell;
    let (i, f) = (p.floor(), p - p.floor());
    let u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
    let g = |a: i32, b: i32| {
        let t = hash2i(i.x as i32 + a, i.y as i32 + b, seed) * std::f32::consts::TAU;
        t.cos() * (f.x - a as f32) + t.sin() * (f.y - b as f32)
    };
    let v = mix(mix(g(0, 0), g(1, 0), u.x), mix(g(0, 1), g(1, 1), u.x), u.y);
    0.5 + 0.85 * v
}

/// The terrain together with the computed pads for houses.
pub struct Relief {
    pub l: Layout,
    pads: Vec<(House, f32)>,
    /// Depth of the bowls on the sides of the ridge.
    bowls: Table,
}

pub struct Zones {
    pub ridge: f32,
    pub forest: f32,
    pub village: f32,
}
pub fn zones(z: f32) -> Zones {
    let ridge = 1.0 - smooth(750.0, 1290.0, z);
    let village = smooth(2400.0, 2620.0, z);
    Zones { ridge, village, forest: (1.0 - ridge - village).max(0.0) }
}

impl Relief {
    pub fn new(l: Layout) -> Self {
        let bowls = Table::ease(&[(-1500.0, 0.0), (-90.0, 0.0), (270.0, 1.0), (6000.0, 1.0)]);
        let mut r = Self { l, pads: vec![], bowls };
        r.pads = r.l.houses.iter().map(|h| (*h, r.height(h.pos))).collect();
        r
    }

    /// The cross profile: `u` is the offset from the route axis.
    fn cross(&self, u: f32, z: f32) -> f32 {
        // The gullies on the banks run down in a curve, not ruler-straight across the route.
        let bent = z + 90.0 * (vn(vec2(u, z), 130.0, 13) - 0.5) - 0.35 * u.abs();
        let a = u.abs();
        let zn = zones(z);
        let n = vn(vec2(bent, u.signum() * 90.0), 170.0, 11);
        let n2 = vn(vec2(bent, u.signum() * 50.0 + 400.0), 95.0, 12);
        // The ridge: a spine, bowls at the sides, low rocky ribs behind them and a drop into the
        // valley.
        let d = self.bowls.at(z);
        let ridge = if u > 0.0 {
            // The left side: a cornice and a steep wall.
            let lip = 84.0 + 22.0 * (n - 0.5);
            d * (-37.0 * smooth(lip, lip + 78.0, a) + 2.1 * bell((a - lip + 6.0) / 17.0) + (24.0 + 15.0 * (n2 - 0.5)) * smooth(208.0, 308.0, a))
        } else {
            // The right side: a gentle sunlit bowl.
            let lip = 62.0 + 26.0 * (n - 0.5);
            d * (-35.0 * smooth(lip, lip + 150.0, a) + (23.0 + 17.0 * (n2 - 0.5)) * smooth(238.0, 326.0, a))
        };
        let out = smax(a - 330.0, 0.0, 60.0);
        let ridge = ridge - 0.62 * out;
        // The forest: a wide bowl whose edges rise in steep banks.
        let e = 235.0 + 60.0 * (n - 0.5);
        let forest = 13.0 * smooth(30.0, 230.0, a) + (44.0 + 26.0 * (n2 - 0.5)) * smooth(e, e + 150.0, a) + 0.10 * smax(a - 400.0, 0.0, 60.0) - 0.42 * smax(a - 640.0, 0.0, 200.0);
        let village = 0.055 * smax(a - 14.0, 0.0, 14.0) + (36.0 + 18.0 * (n2 - 0.5)) * smooth(125.0, 345.0, a) + 0.08 * smax(a - 380.0, 0.0, 60.0) - 0.40 * smax(a - 760.0, 0.0, 200.0);
        // Past the square the banks part and open up the valley.
        let open = 1.0 - 0.75 * smooth(FINISH_Z + 20.0, 3960.0, z);
        zn.ridge * ridge + zn.forest * forest + zn.village * village * open
    }

    /// The broad shape of the mountain. Defined everywhere, but a kilometre from the course erosion
    /// takes over.
    pub fn macro_height(&self, p: Vec2) -> f32 {
        let (x, z) = (p.x, p.y);
        let u = x - self.l.route.x.at(z);
        let s = self.l.route.x.slope(z);
        let near = 1.0 - smooth(18.0, 95.0, u.abs());
        // Contour lines near the axis are perpendicular to the ride; further out the waves are bent
        // by noise.
        let ze = z + (u * s / (1.0 + s * s)).clamp(-30.0, 30.0) * near + (1.0 - near) * 22.0 * (vn(p, 105.0, 21) - 0.5);
        self.l.profile.at(ze) + self.cross(u, z)
    }

    /// The terrain with all its detail, before it is levelled for houses.
    pub fn height(&self, p: Vec2) -> f32 {
        let (x, z) = (p.x, p.y);
        let l = &self.l;
        let zn = zones(z);
        let (d, ..) = l.route.project(x, z);
        let a = d.abs();
        let mut h = self.macro_height(p);

        // How far we are from every trail: detail lives there, and the trails stay smooth.
        let mut off = smooth(5.0, 26.0, a);
        let mut aside = 1.0f32;
        let mut trough = -mix(1.5, 0.95, zn.forest) * bell(d / mix(24.0, 12.0, zn.forest)) * (1.0 - zn.village) * smooth(-30.0, 60.0, z);
        for t in &l.trails {
            if !t.covers(z) {
                continue;
            }
            let (q, ..) = t.project(x, z);
            // At forks a trail's gully merges with the route's without doubling the depth.
            let end = smooth(t.x.z0, t.x.z0 + 70.0, z) * (1.0 - smooth(t.x.z1() - 60.0, t.x.z1(), z));
            // A trail's influence grows from its start, otherwise a step is left in the snow.
            let calm = 1.0 - end * (1.0 - smooth(4.0, 20.0, q.abs()));
            (off, aside) = (off * calm, aside * calm);
            trough = trough.min(-0.95 * end * bell(q / 11.0));
        }
        // The floor of the gully is even too: noise along the stream would stop you at the bottom.
        if l.stream.covers(z) {
            let end = smooth(1150.0, 1260.0, z) * (1.0 - smooth(2420.0, 2520.0, z));
            off *= 1.0 - end * (1.0 - smooth(9.0, 26.0, l.stream.project(x, z).0.abs()));
        }
        h += trough;

        // Dividing ridges: an island grows between the route and a side trail.
        for t in &l.trails[..3] {
            if t.covers(z) {
                let (rx, du) = (l.route.x.at(z), t.x.at(z) - l.route.x.at(z));
                if du.abs() > 12.0 {
                    let k = (x - rx) / du;
                    if (0.0..1.0).contains(&k) {
                        let s = (std::f32::consts::PI * k).sin();
                        h += 6.0 * s * s * smooth(22.0, 84.0, du.abs()) * (0.75 + 0.5 * vn(p, 60.0, 31));
                    }
                }
            }
        }

        // Drifts on the ridge: dunes stretched along the wind with a sharp crest.
        let w = vec2(0.86 * x + 0.51 * z, -0.51 * x + 0.86 * z);
        let q = vn(vec2(w.x / 120.0, w.y / 46.0), 1.0, 41);
        let dune = 1.0 - smax((2.0 * q - 1.0).abs(), 0.0, 0.22);
        let open = zn.ridge * smooth(-20.0, 90.0, z);
        h += open * (3.4 * (dune - 0.55) * mix(0.16, 1.0, smooth(10.0, 60.0, a) * aside) + 1.6 * (vn(p, 31.0, 42) - 0.5) * off);

        // The forest: soft mounds, smaller right by the trunks.
        h += zn.forest * off * (3.4 * (vn(p, 42.0, 51) - 0.5) + 0.85 * (vn(p, 13.0, 52) - 0.5) + 0.30 * (vn(p, 5.6, 53) - 0.5));

        // The stream: a half-pipe with rounded edges.
        if l.stream.covers(z) {
            let (q, ..) = l.stream.project(x, z);
            let end = smooth(1150.0, 1330.0, z) * (1.0 - smooth(2390.0, 2510.0, z));
            let wide = 8.6 + 2.2 * (z * 0.021).sin() - 1.6 * bell((z - l.bridge_z) / 30.0);
            let wall = smooth(1.2, wide, q.abs());
            h += end * (-4.7 * (1.0 - wall) + 0.7 * bell((q.abs() - wide - 1.5) / 3.5));
        }
        h += l.kick(p);

        // The village: even corduroy, a snow bank behind the posts, yards beyond it.
        if zn.village > 0.0 {
            let lamps = smooth(LAMPS_Z.0 - 40.0, LAMPS_Z.0 + 10.0, z) * (1.0 - smooth(LAMPS_Z.1 - 10.0, LAMPS_Z.1 + 18.0, z));
            let bank = smooth(7.2, 13.4, a) * (0.95 + 0.6 * (vn(p, 14.0, 61) - 0.5));
            let plaza = smooth(27.0, 60.0, (p - l.finish()).length());
            h += zn.village * lamps * bank + zn.village * off * plaza * (1.8 * (vn(p, 36.0, 62) - 0.5) + 0.5 * (vn(p, 9.0, 63) - 0.5) * smooth(9.0, 16.0, a));
        }

        // Rocky ribs along the edges of the ridge: outcrops and ledges outside the riding area.
        let u = x - l.route.x.at(z);
        let rim = zn.ridge * smooth(60.0, 260.0, z) * smooth(262.0, 330.0, u.abs() + 26.0 * (vn(p, 55.0, 71) - 0.5));
        if rim > 0.0 {
            // Buttresses: the ribs run across the crest down the wall, with snowy couloirs between
            // them.
            let q = p + 26.0 * vec2(vn(p, 52.0, 76) - 0.5, vn(p, 52.0, 77) - 0.5) + 6.0 * vec2(vn(p, 17.0, 79) - 0.5, vn(p, 17.0, 80) - 0.5);
            let rib = 1.0 - (2.0 * vn(vec2(q.x / 78.0, q.y / 25.0), 1.0, 72) - 1.0).abs();
            let small = 1.0 - (2.0 * vn(vec2(q.x / 26.0, q.y / 11.0), 1.0, 73) - 1.0).abs();
            let mass = smooth(0.30, 0.62, vn(p, 85.0, 78));
            h += rim * mass * (12.0 * rib * rib + 3.0 * small * rib - 4.5);
        }
        // A rock band on the steep left side of the bowl: a couple of ledges with couloirs between
        // them.
        if u > 60.0 {
            let band = zn.ridge * smooth(230.0, 330.0, z) * bell((u - 128.0) / 26.0) * smooth(0.52, 0.72, vn(p, 48.0, 74));
            h += band * 5.0 * (vn(p, 11.0, 75) - 0.35);
        }
        h
    }

    /// The terrain with pads under the houses.
    pub fn padded(&self, p: Vec2) -> f32 {
        let mut h = self.height(p);
        for (house, y) in &self.pads {
            let d = house.distance(p);
            if d < 7.5 {
                h = mix(*y, h, smooth(1.2, 7.5, d));
            }
        }
        h
    }
}
