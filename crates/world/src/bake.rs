//! Light that does not change: sun horizon, sky openness, the lamp map.
use crate::curve::{mix, smooth};
use crate::dims::*;
use crate::layout::House;
use crate::scatter::Scatter;
use core3d::atmosphere::sun_azimuth;
use core3d::grid::Grid;
use core3d::scene::*;
use glam::{Vec2, Vec3, vec2, vec3};
use rayon::prelude::*;

fn fill(origin: Vec2, cell: f32, w: usize, h: usize, f: impl Fn(Vec2) -> f32 + Sync) -> Grid<f32> {
    let data = (0..w * h).into_par_iter().map(|k| f(origin + vec2((k % w) as f32, (k / w) as f32) * cell)).collect();
    Grid { origin, cell, w, h, data }
}

/// Height of the closed canopy above the snow, 2 m step. Lone firs blur to almost zero: the shadow
/// map draws their shadows, and only the walls of the forest matter here.
fn canopy(near: &Grid<f32>, trees: &[TreeInstance]) -> Grid<f32> {
    let cell = 2.0;
    let (w, h) = ((near.size().x / cell) as usize + 1, (near.size().y / cell) as usize + 1);
    let mut g = Grid::filled(near.origin, cell, w, h, 0.0f32);
    for t in trees {
        let r = 0.24 * t.height + 1.0;
        let c = (vec2(t.pos.x, t.pos.z) - g.origin) / cell;
        let k = (r / cell).ceil() as i32;
        for j in -k..=k {
            for i in -k..=k {
                let (x, y) = (c.x.round() as i32 + i, c.y.round() as i32 + j);
                if x < 0 || y < 0 || x >= w as i32 || y >= h as i32 {
                    continue;
                }
                let d = (vec2(x as f32, y as f32) - c).length() * cell / r;
                let v = t.height * (1.0 - d).max(0.0).sqrt();
                let q = &mut g.data[y as usize * w + x as usize];
                *q = q.max(v);
            }
        }
    }
    blur(&g, 2)
}

fn blur(g: &Grid<f32>, r: i32) -> Grid<f32> {
    let pass = |g: &Grid<f32>, dx: i32, dy: i32| {
        let data = (0..g.data.len())
            .into_par_iter()
            .map(|k| {
                let (i, j) = ((k % g.w) as i32, (k / g.w) as i32);
                (-r..=r).map(|o| g.at(i + o * dx, j + o * dy)).sum::<f32>() / (2 * r + 1) as f32
            })
            .collect();
        Grid { data, ..Grid::filled(g.origin, g.cell, 0, 0, 0.0) }
    };
    let mut a = pass(g, 1, 0);
    (a.w, a.h) = (g.w, g.h);
    let mut b = pass(&a, 0, 1);
    (b.w, b.h) = (g.w, g.h);
    b
}

/// Tracing steps grow with distance, so the angular error stays roughly the same.
fn march(from: f32, to: f32, first: f32, grow: f32) -> Vec<f32> {
    let (mut v, mut d, mut s) = (vec![], from, first);
    while d < to {
        v.push(d);
        d += s;
        s = (s * grow).min(260.0);
    }
    v
}
fn azimuth() -> Vec2 {
    let az = sun_azimuth();
    vec2(az.x, az.z)
}

/// The sun horizon for the rideable grid: terrain, forest walls, distant mountains.
pub fn sun_near(near: &Grid<f32>, far: &Grid<f32>, trees: &[TreeInstance]) -> Grid<f32> {
    let az = azimuth();
    let canopy = canopy(near, trees);
    // One coarse height map for the near range: 4 m terrain is kinder to the CPU cache.
    let c4 = 4.0;
    let coarse = fill(near.origin, c4, (near.size().x / c4) as usize + 1, (near.size().y / c4) as usize + 1, |p| near.bspline(p).0);
    let close = march(3.0, 48.0, 2.0, 1.10);
    let mid = march(48.0, 1500.0, 6.0, 1.05);
    let long = march(200.0, 24000.0, 24.0, 1.035);
    fill(near.origin, 2.0, (near.size().x / 2.0) as usize + 1, (near.size().y / 2.0) as usize + 1, |p| {
        let h0 = near.bspline(p).0 + 0.25;
        let mut t = -1.0f32;
        for &d in &close {
            let q = p + az * d;
            if near.contains(q) {
                t = t.max((near.bilinear(q) - h0) / d);
            }
        }
        let mut exit = 0.0;
        for &d in &mid {
            let q = p + az * d;
            if !near.contains(q) {
                break;
            }
            exit = d;
            let tree = canopy.bilinear(q) * smooth(45.0, 95.0, d);
            t = t.max((coarse.bilinear(q) + tree - h0) / d);
        }
        for &d in &long {
            if d > exit {
                let q = p + az * d;
                if !far.contains(q) {
                    break;
                }
                t = t.max((far.bilinear(q) - h0) / d);
            }
        }
        t
    })
}

/// The sun horizon for the distant mountains.
pub fn sun_far(far: &Grid<f32>) -> Grid<f32> {
    let az = azimuth();
    let step = far.cell * 2.0;
    let mfar = march(28.0, 24000.0, 18.0, 1.045);
    let n = (far.size() / step).as_uvec2() + 1;
    fill(far.origin, step, n.x as usize, n.y as usize, |p| {
        let h0 = far.bilinear(p) + 3.0;
        let mut t = -1.0f32;
        for &d in &mfar {
            let q = p + az * d;
            if !far.contains(q) {
                break;
            }
            t = t.max((far.bilinear(q) - h0) / d);
        }
        t
    })
}

/// The share of open sky: terrain in 12 directions plus forest and houses.
pub fn sky(near: &Grid<f32>, trees: &[TreeInstance], houses: &[House]) -> Grid<f32> {
    let canopy = canopy(near, trees);
    let dirs: Vec<Vec2> = (0..12).map(|k| Vec2::from_angle(k as f32 * std::f32::consts::TAU / 12.0 + 0.2)).collect();
    let steps = [2.5f32, 5.0, 9.0, 15.0, 25.0, 42.0, 70.0, 115.0];
    let cell = 2.0;
    let mut g = fill(near.origin, cell, (near.size().x / cell) as usize + 1, (near.size().y / cell) as usize + 1, |p| {
        let h0 = near.bilinear(p) + 0.05;
        let mut s = 0.0;
        for d in &dirs {
            let (mut land, mut wood) = (0.0f32, 0.0f32);
            for &r in &steps {
                let q = p + *d * r;
                let h = near.bilinear(q);
                land = land.max((h - h0) / r);
                wood = wood.max((h + 0.8 * canopy.bilinear(q) - h0) / r);
            }
            // The cosine-weighted share of sky above the horizon: cos² of the elevation. A crown
            // lets some light through.
            let open = |t: f32| 1.0 / (1.0 + t * t);
            s += open(land) * mix(1.0, open(wood) / open(land), 0.62);
        }
        s / dirs.len() as f32
    });
    // Darker right under a crown, and by the walls of houses too.
    let (w, h, origin) = (g.w, g.h, g.origin);
    let mut spot = |c: Vec2, r: f32, f: &dyn Fn(Vec2) -> f32| {
        let (a, b) = ((c - r - origin) / cell, (c + r - origin) / cell);
        for j in a.y.max(0.0) as usize..=(b.y.max(0.0) as usize).min(h - 1) {
            for i in a.x.max(0.0) as usize..=(b.x.max(0.0) as usize).min(w - 1) {
                g.data[j * w + i] *= f(origin + vec2(i as f32, j as f32) * cell);
            }
        }
    };
    for t in trees {
        let c = vec2(t.pos.x, t.pos.z);
        let r = 0.26 * t.height + 0.6;
        spot(c, r, &|p| mix(0.62, 1.0, smooth(0.15 * r, r, (p - c).length())));
    }
    for hs in houses {
        spot(hs.pos, 11.0, &|p| mix(0.45, 1.0, smooth(0.0, 4.5, hs.distance(p))));
    }
    g
}

struct Occluders<'a> {
    houses: &'a [(House, f32, f32)],
    posts: &'a [Vec2],
    near: &'a Grid<f32>,
}

impl Occluders<'_> {
    /// Transmission between a lamp and a point: houses, posts, snow banks.
    fn light(&self, lamp: Vec3, p: Vec3, ground: bool) -> f32 {
        let (a, b) = (vec2(lamp.x, lamp.z), vec2(p.x, p.z));
        let ab = b - a;
        let len = ab.length().max(1e-3);
        for (h, base, top) in self.houses {
            let (q, r) = (h.local(a), h.local(b));
            let d = r - q;
            // The segment against the house box; the height of the ray is compared with the ridge.
            let (mut t0, mut t1) = (0.0f32, 1.0f32);
            for (o, v, e) in [(q.x, d.x, h.half.x), (q.y, d.y, h.half.y)] {
                if v.abs() < 1e-5 {
                    if o.abs() > e {
                        t1 = -1.0;
                    }
                    continue;
                }
                let (u, w) = ((-e - o) / v, (e - o) / v);
                t0 = t0.max(u.min(w));
                t1 = t1.min(u.max(w));
            }
            if t0 < t1 {
                let y = mix(lamp.y, p.y, 0.5 * (t0 + t1));
                if y < *top && y > *base - 1.0 {
                    return 0.0;
                }
            }
        }
        let mut k = 1.0f32;
        for c in self.posts {
            let t = (*c - a).dot(ab) / (len * len);
            if t <= 0.0 || t >= 1.0 {
                continue;
            }
            let miss = (a + ab * t - *c).length();
            // Penumbra: a lantern is a pane of glass 0.2 m wide, not a point.
            let pen = 0.11 * (1.0 - t) + 0.02;
            if miss < POST_RADIUS + pen {
                let full = (POST_RADIUS / (0.11 * (1.0 - t)).max(1e-3)).min(1.0);
                k *= 1.0 - full * (1.0 - smooth((POST_RADIUS - pen).max(0.0), POST_RADIUS + pen, miss));
            }
        }
        if ground && len > 4.0 {
            let n = ((len / 1.6) as usize).clamp(4, 14);
            for i in 1..n {
                let t = i as f32 / n as f32;
                let q = a + ab * t;
                let gap = mix(lamp.y, p.y, t) - self.near.bilinear(q);
                k *= smooth(-0.10, 0.12, gap);
            }
        }
        k
    }
}

pub fn lamps(near: &Grid<f32>, houses: &[House], s: &mut Scatter) -> Grid<f32> {
    const REACH: f32 = 34.0;
    let boxes: Vec<(House, f32, f32)> = houses
        .iter()
        .map(|h| {
            let y = near.bspline(h.pos).0;
            let top = match h.kind {
                PropKind::CabinSmall => CABIN_SMALL.y * 0.8,
                PropKind::CabinLarge => CABIN_LARGE.y * 0.8,
                _ => 6.5,
            };
            (*h, y, y + top)
        })
        .collect();
    let posts: Vec<Vec2> = s
        .props
        .iter()
        .filter(|p| p.kind == PropKind::LampPost)
        .map(|p| {
            let o = crate::scatter::rotate(p.yaw, Vec3::X * LAMP_POLE_OFFSET);
            vec2(p.pos.x + o.x, p.pos.z + o.z)
        })
        .collect();
    // Neighbours are picked for each lamp in advance: no shadow reaches beyond its radius.
    struct Near {
        lamp: Lamp,
        houses: Vec<(House, f32, f32)>,
        posts: Vec<Vec2>,
    }
    let list: Vec<Near> = s
        .lamps
        .iter()
        .map(|l| {
            let c = vec2(l.pos.x, l.pos.z);
            Near {
                lamp: *l,
                houses: boxes.iter().filter(|h| (h.0.pos - c).length() < REACH + 7.0).copied().collect(),
                posts: posts.iter().filter(|p| (**p - c).length() < REACH).copied().collect(),
            }
        })
        .collect();
    let fade = |r: f32| 1.0 - smooth(REACH * 0.6, REACH, r);

    let mut lo = Vec2::MAX;
    let mut hi = Vec2::MIN;
    for l in &s.lamps {
        lo = lo.min(vec2(l.pos.x, l.pos.z));
        hi = hi.max(vec2(l.pos.x, l.pos.z));
    }
    let cell = 0.5;
    let lo = ((lo - REACH) / 2.0).floor() * 2.0;
    let size = ((hi + REACH - lo) / cell).ceil();
    let (w, h) = (size.x as usize + 1, size.y as usize + 1);
    let mut data = vec![0.0f32; w * h];
    data.par_chunks_mut(w).enumerate().for_each(|(j, row)| {
        let z = lo.y + j as f32 * cell;
        let hot: Vec<&Near> = list.iter().filter(|l| (l.lamp.pos.z - z).abs() < REACH).collect();
        for (i, out) in row.iter_mut().enumerate() {
            let x = lo.x + i as f32 * cell;
            let mut ground: Option<(Vec3, Vec3)> = None;
            for l in &hot {
                let d2 = vec2(l.lamp.pos.x - x, l.lamp.pos.z - z).length_squared();
                if d2 > REACH * REACH {
                    continue;
                }
                let (p, n) = *ground.get_or_insert_with(|| {
                    let (y, g) = near.bspline(vec2(x, z));
                    (vec3(x, y, z), vec3(-g.x, 1.0, -g.y).normalize())
                });
                let v = l.lamp.pos - p;
                let r2 = v.length_squared().max(0.05);
                let r = r2.sqrt();
                // Snow scatters light below the surface, so the cosine is softer than Lambert's (like sss in
                // the reference).
                let nl = n.dot(v) / r;
                let wrap = mix(nl.max(0.0), ((nl + 0.28) / 1.28).max(0.0), 0.35);
                let e = l.lamp.intensity * wrap / r2 * fade(r);
                if e < 0.002 {
                    continue;
                }
                *out += e * Occluders { houses: &l.houses, posts: &l.posts, near }.light(l.lamp.pos, p, true);
            }
        }
    });

    // Light on trees and props: the sum of the vectors gives the average direction.
    let gather = |p: Vec3| -> (Vec3, f32) {
        let (mut dir, mut sum) = (Vec3::ZERO, 0.0);
        for l in &list {
            let v = l.lamp.pos - p;
            // A prop's own lamp almost touches it: clamp from below, or it would burn out.
            let r2 = v.length_squared();
            if r2 > REACH * REACH {
                continue;
            }
            let e = l.lamp.intensity / r2.max(6.0) * fade(r2.sqrt());
            let e = e * Occluders { houses: &l.houses, posts: &[], near }.light(l.lamp.pos, p, false);
            dir += v.normalize_or(Vec3::Y) * e;
            sum += e;
        }
        (dir.normalize_or(Vec3::Y), sum)
    };
    s.trees.par_iter_mut().filter(|t| t.pos.z > lo.y).for_each(|t| {
        (t.lamp_dir, t.lamp) = gather(t.pos + Vec3::Y * t.height * 0.4);
    });
    s.props.par_iter_mut().filter(|t| t.pos.z > lo.y).for_each(|t| {
        let up = match t.kind {
            // A house lights itself through its windows; the point is taken in front of the facade so
            // that it does not shade itself.
            PropKind::CabinSmall => crate::scatter::rotate(t.yaw, vec3(0.0, 1.8, -CABIN_SMALL.z - 0.4)),
            PropKind::CabinLarge => crate::scatter::rotate(t.yaw, vec3(0.0, 2.0, -CABIN_LARGE.z - 0.4)),
            PropKind::Chapel => crate::scatter::rotate(t.yaw, vec3(0.0, 2.5, -CHAPEL.z - 0.4)),
            PropKind::LiftPylon => Vec3::Y * 4.0,
            _ => Vec3::Y * 0.8,
        };
        (t.lamp_dir, t.lamp) = gather(t.pos + up);
    });
    Grid { origin: lo, cell, w, h, data }
}
