//! The clothes lie in layers: in the poses of a real run the vertices of the real model do not pass
//! through each other.
mod common;
use common::{SKI, TRICKS, Trick, cache, mine, rail, stunt};
use core3d::frame::FrameState;
use core3d::glam::{Mat4, Vec2, Vec3};
use core3d::mesh::SkinnedMesh;
use core3d::rig::{Bone, RiderPose};
use core3d::scene::World;
use models::Layer;
use sim::{Autopilot, Input, Sim};

struct Rng(u64);
impl Rng {
    fn f(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }
}

fn nearest_on(p: Vec3, a: Vec3, b: Vec3, c: Vec3) -> Vec3 {
    let (ab, ac, ap) = (b - a, c - a, p - a);
    let (d1, d2) = (ab.dot(ap), ac.dot(ap));
    if d1 <= 0.0 && d2 <= 0.0 {
        return a;
    }
    let bp = p - b;
    let (d3, d4) = (ab.dot(bp), ac.dot(bp));
    if d3 >= 0.0 && d4 <= d3 {
        return b;
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        return a + ab * (d1 / (d1 - d3));
    }
    let cp = p - c;
    let (d5, d6) = (ab.dot(cp), ac.dot(cp));
    if d6 >= 0.0 && d5 <= d6 {
        return c;
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        return a + ac * (d2 / (d2 - d6));
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && d4 - d3 >= 0.0 && d5 - d6 >= 0.0 {
        return b + (c - b) * ((d4 - d3) / ((d4 - d3) + (d5 - d6)));
    }
    let k = 1.0 / (va + vb + vc);
    a + ab * (vb * k) + ac * (vc * k)
}

/// A closed part with a tree of boxes over its triangles; there is one tree, and the boxes are
/// updated with the pose.
struct Body {
    mesh: SkinnedMesh,
    rigid: Option<Bone>,
    p: Vec<Vec3>,
    tri: Vec<[u32; 3]>,
    /// (from, to, left child or 0); the right one comes right after the left subtree.
    node: Vec<(u32, u32, u32)>,
    lo: Vec<Vec3>,
    hi: Vec<Vec3>,
}
impl Body {
    fn new(mesh: SkinnedMesh) -> Self {
        let p: Vec<Vec3> = mesh.mesh.vertices.iter().map(|v| v.pos.into()).collect();
        let mut tri: Vec<[u32; 3]> = mesh.mesh.indices.chunks(3).map(|t| [t[0], t[1], t[2]]).collect();
        let first = mesh.skin[0].joints[0];
        let rigid = mesh.skin.iter().all(|w| w.joints[0] == first && w.weights[0] == 255).then(|| Bone::ALL[first as usize]);
        let mut node = vec![(0, tri.len() as u32, 0)];
        let mut i = 0;
        while i < node.len() {
            let (a, b, _) = node[i];
            if b - a > 6 {
                let part = &mut tri[a as usize..b as usize];
                let mid = |t: &[u32; 3]| t.iter().map(|&i| p[i as usize]).sum::<Vec3>();
                let (lo, hi) = part.iter().fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(l, h), t| (l.min(mid(t)), h.max(mid(t))));
                let axis = (hi - lo).max_position();
                part.sort_by(|x, y| mid(x)[axis].total_cmp(&mid(y)[axis]));
                let m = (a + b) / 2;
                node[i].2 = node.len() as u32;
                node.push((a, m, 0));
                node.push((m, b, 0));
            }
            i += 1;
        }
        let n = node.len();
        let mut out = Self { mesh, rigid, p, tri, node, lo: vec![Vec3::ZERO; n], hi: vec![Vec3::ZERO; n] };
        out.fit();
        out
    }
    fn fit(&mut self) {
        for i in (0..self.node.len()).rev() {
            let (a, b, l) = self.node[i];
            (self.lo[i], self.hi[i]) = if l > 0 {
                let l = l as usize;
                (self.lo[l].min(self.lo[l + 1]), self.hi[l].max(self.hi[l + 1]))
            } else {
                self.tri[a as usize..b as usize].iter().flatten().fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(l, h), &v| (l.min(self.p[v as usize]), h.max(self.p[v as usize])))
            };
        }
    }
    fn pose(&mut self, skin: &[Mat4]) {
        if self.rigid.is_none() {
            for (p, (v, w)) in self.p.iter_mut().zip(self.mesh.mesh.vertices.iter().zip(&self.mesh.skin)) {
                *p = place(skin, v.pos.into(), w);
            }
            self.fit();
        }
    }
    /// The depth of a world point inside the part, 0 outside.
    fn depth(&self, skin: &[Mat4], p: Vec3) -> f32 {
        let p = self.rigid.map_or(p, |b| skin[b as usize].inverse().transform_point3(p));
        if (p.cmplt(self.lo[0]) | p.cmpgt(self.hi[0])).any() {
            return 0.0;
        }
        let (mut best, mut sign) = (f32::MAX, 0.0f32);
        let mut stack = [0u32; 64];
        let mut n = 1;
        while n > 0 {
            n -= 1;
            let i = stack[n] as usize;
            let far = |i: usize| (p - p.clamp(self.lo[i], self.hi[i])).length_squared();
            if far(i) > best + 1e-9 {
                continue;
            }
            let (a, b, l) = self.node[i];
            if l > 0 {
                let l = l as usize;
                let (x, y) = if far(l) < far(l + 1) { (l + 1, l) } else { (l, l + 1) };
                (stack[n], stack[n + 1]) = (x as u32, y as u32);
                n += 2;
                continue;
            }
            for t in &self.tri[a as usize..b as usize] {
                let [a, b, c] = t.map(|i| self.p[i as usize]);
                let q = p - nearest_on(p, a, b, c);
                let d = q.length_squared();
                let s = q.dot((b - a).cross(c - a).normalize_or_zero());
                // On an edge the face decides whose normal the point is closer to.
                if d < best - 1e-9 || (d < best + 1e-9 && s.abs() > sign.abs()) {
                    (best, sign) = (d.min(best), s);
                }
            }
        }
        // Faces twisted by folds lie about the side, so it is confirmed with rays.
        let inside = sign < 0.0 && [Vec3::new(0.31, 0.90, 0.29), Vec3::new(-0.70, 0.14, 0.70), Vec3::new(0.55, -0.62, -0.56)].iter().filter(|d| self.wraps(p, **d)).count() >= 2;
        if inside { best.sqrt() } else { 0.0 }
    }
    /// A ray from the point leaves the part one more time than it enters.
    fn wraps(&self, p: Vec3, d: Vec3) -> bool {
        self.ray(p, d).0 > 0
    }
    /// There is at least one face in the way of the ray.
    fn covers(&self, p: Vec3, d: Vec3) -> bool {
        self.ray(p, d).1
    }
    fn ray(&self, p: Vec3, d: Vec3) -> (i32, bool) {
        let inv = d.recip();
        let (mut stack, mut n, mut sum, mut any) = ([0u32; 64], 1, 0, false);
        while n > 0 {
            n -= 1;
            let i = stack[n] as usize;
            let (a, b) = ((self.lo[i] - p) * inv, (self.hi[i] - p) * inv);
            if a.max(b).min_element() < a.min(b).max_element().max(0.0) {
                continue;
            }
            let (a, b, l) = self.node[i];
            if l > 0 {
                (stack[n], stack[n + 1]) = (l, l + 1);
                n += 2;
                continue;
            }
            for t in &self.tri[a as usize..b as usize] {
                let [a, b, c] = t.map(|i| self.p[i as usize]);
                let (e, f) = (b - a, c - a);
                let h = d.cross(f);
                let det = e.dot(h);
                if det.abs() < 1e-14 {
                    continue;
                }
                let s = p - a;
                let u = s.dot(h) / det;
                let q = s.cross(e);
                let v = d.dot(q) / det;
                if u >= 0.0 && v >= 0.0 && u + v <= 1.0 && f.dot(q) / det > 0.0 {
                    sum += if det < 0.0 { 1 } else { -1 };
                    any = true;
                }
            }
        }
        (sum, any)
    }
}
fn place(skin: &[Mat4], p: Vec3, w: &core3d::mesh::SkinWeights) -> Vec3 {
    (0..4).filter(|&k| w.weights[k] > 0).map(|k| skin[w.joints[k] as usize].transform_point3(p) * (w.weights[k] as f32 / 255.0)).sum()
}

/// A pair "vertices of one layer inside another".
struct Pair {
    name: &'static str,
    /// The allowed depth, m, the share of frames where it may be greater, and the limit even for
    /// those.
    limit: f32,
    rare: f32,
    most: f32,
    who: Vec<(Vec3, core3d::mesh::SkinWeights)>,
    into: Vec<usize>,
    bare: bool,
    worst: f32,
    when: String,
    bad: u32,
    deep: Vec<f32>,
}
struct Wardrobe {
    body: Vec<Body>,
    pairs: Vec<Pair>,
    frames: u32,
}
impl Wardrobe {
    fn new() -> Self {
        let parts = if SKI { models::skier_parts() } else { models::rider_parts() };
        let mut pairs = vec![];
        let mut body = vec![];
        let mut layer = vec![];
        // The first part of the scarf is the loop on the neck, the rest hangs down.
        let mut scarf = vec![];
        for (l, m) in &parts {
            if *l == Layer::Scarf {
                scarf.push(m);
            } else if !matches!(l, Layer::Board | Layer::Boots | Layer::Pole) {
                layer.push(*l);
                body.push(Body::new(m.clone()));
            }
        }
        let verts = |m: &SkinnedMesh| -> Vec<_> { m.mesh.vertices.iter().zip(&m.skin).map(|(v, w)| (Vec3::from(v.pos), *w)).collect() };
        let is_tail = |w: &core3d::mesh::SkinWeights| w.joints[0] >= Bone::Scarf0 as u8 && format!("{:?}", Bone::ALL[w.joints[0] as usize]).starts_with("S");
        // The start of the tails is hidden in the knot and under the loop.
        let knot = |p: Vec3| [Bone::Scarf0, Bone::ScarfB0].iter().any(|&b| p.distance(core3d::rig::BIND[b as usize]) < 0.08);
        let tail: Vec<_> = scarf.iter().flat_map(|m| verts(m)).filter(|v| is_tail(&v.1) && !knot(v.0)).collect();
        let of = |want: Layer, keep: &dyn Fn(Vec3) -> bool| -> Vec<_> { parts.iter().filter(|p| p.0 == want).flat_map(|p| verts(&p.1)).filter(|v| keep(v.0)).collect() };
        let into = |want: &[Layer]| -> Vec<usize> { (0..layer.len()).filter(|&i| want.contains(&layer[i])).collect() };
        let mut add = |name, (limit, rare, most): (f32, f32, f32), who, l: &[Layer]| pairs.push(Pair { name, limit, rare, most, who, into: into(l), bare: false, worst: 0.0, when: String::new(), bad: 0, deep: vec![] });
        add("scarf in the backpack", (0.003, 0.002, 0.030), tail.clone(), &[Layer::Pack]);
        add("scarf in the jacket", (0.003, 0.002, 0.045), tail.clone(), &[Layer::Jacket]);
        add("scarf in the straps", (0.003, 0.002, 0.030), tail.clone(), &[Layer::Straps]);
        add("scarf in the head", (0.003, 0.002, 0.030), tail.clone(), &[Layer::Head]);
        add("scarf in the gloves", (0.003, 0.002, 0.030), tail.clone(), &[Layer::Hands]);
        add("backpack in the jacket (no back)", (0.012, 0.004, 0.040), of(Layer::Pack, &|p| p.x > 0.205), &[Layer::Jacket]);
        add("backpack in the head", (0.003, 0.001, 0.010), of(Layer::Pack, &|p| p.y > 1.3), &[Layer::Head]);
        // Only the outer side: the inside of the hem is within anyway.
        add("jacket skirts in the trousers, front", (0.003, 0.004, 0.035), of(Layer::Jacket, &|p| p.y < 0.86 && p.x < -0.04 && p.z.abs() < 0.17 && Vec2::new(p.x - 0.045, (p.z.abs() - 0.075).max(0.0)).length() > 0.142), &[Layer::Pants]);
        add("lantern in the trousers", (0.003, 0.001, 0.010), of(Layer::Lantern, &|_| true), &[Layer::Pants]);
        add("lantern in the jacket", (0.003, 0.001, 0.010), of(Layer::Lantern, &|_| true), &[Layer::Jacket]);
        add("lantern in the backpack", (0.012, 0.001, 0.020), of(Layer::Lantern, &|p| p.y < 0.98), &[Layer::Pack]);
        // In a grab the knees are pressed to the chest and to the arm that reaches past them.
        add("knees in the torso", (0.012, 0.015, 0.075), of(Layer::Pants, &|p| p.y < 0.54 && p.y > 0.3 && p.x < -0.06), &[Layer::Jacket]);
        if SKI {
            // The fist holds the grip and the strap lies on the cuff: look below the hand.
            let pole = |p: Vec3| [Bone::PoleL, Bone::PoleR].iter().all(|&b| p.distance(core3d::rig::BIND[b as usize]) > 0.16);
            add("poles in the trousers", (0.015, 0.01, 0.040), of(Layer::Pole, &pole), &[Layer::Pants]);
            add("poles in the jacket", (0.006, 0.01, 0.040), of(Layer::Pole, &pole), &[Layer::Jacket]);
            add("poles in the backpack", (0.006, 0.01, 0.040), of(Layer::Pole, &pole), &[Layer::Pack]);
            add("poles in the head", (0.003, 0.002, 0.020), of(Layer::Pole, &pole), &[Layer::Head]);
            add("skis in the trousers", (0.003, 0.002, 0.020), of(Layer::Board, &|_| true), &[Layer::Pants]);
            add("skis in the jacket", (0.003, 0.002, 0.020), of(Layer::Board, &|_| true), &[Layer::Jacket]);
            add("skis in the backpack", (0.003, 0.002, 0.020), of(Layer::Board, &|_| true), &[Layer::Pack]);
        }
        // The waistband of the trousers must be covered by the jacket in any pose.
        add("waistband from under the jacket", (0.003, 0.04, 0.011), of(Layer::Pants, &|p| p.y > 0.86 && Vec2::new(p.x - 0.045, (p.z.abs() - 0.075).max(0.0)).length() > 0.09), &[Layer::Jacket]);
        let jacket = body.iter().position(|b| b.mesh.mesh.triangles() > 6000 && b.rigid.is_none()).unwrap();
        let q = pairs.last_mut().unwrap();
        q.bare = true;
        q.into = vec![jacket];
        Self { body, pairs, frames: 0 }
    }
    fn look(&mut self, pose: &RiderPose, tag: impl Fn() -> String) {
        let skin = pose.skin_matrices();
        for b in &mut self.body {
            b.pose(&skin);
        }
        self.frames += 1;
        for q in &mut self.pairs {
            let (mut deep, mut at, mut on) = (0.0f32, Vec3::ZERO, String::new());
            for (p, w) in &q.who {
                let x = place(&skin, *p, w);
                for &i in &q.into {
                    // A bare spot is seen from outside: there is no cloth outwards of it.
                    let d = if q.bare { 0.01 * !self.body[i].covers(x, skin[Bone::Pelvis as usize].transform_vector3(Vec3::new(p.x - 0.045, 0.0, p.z - p.z.clamp(-0.075, 0.075)).normalize())) as u8 as f32 } else { self.body[i].depth(&skin, x) };
                    if d > deep {
                        (deep, at) = (d, *p);
                        if deep > q.worst {
                            // The place on the item that was touched, in its bind pose.
                            on = [Bone::Pack, Bone::Chest, Bone::Pelvis, Bone::UpperArmB, Bone::ForeArmB].map(|b| format!("{b:?} {:.2}", skin[b as usize].inverse().transform_point3(x))).join(" ");
                        }
                    }
                }
            }
            if deep > q.worst {
                q.when = format!("{} at {at:.2} on {on}", tag());
            }
            q.worst = q.worst.max(deep);
            q.bad += (deep > q.limit) as u32;
            q.deep.push(deep);
        }
    }
    fn join(&mut self, o: Self) {
        self.frames += o.frames;
        for (a, b) in self.pairs.iter_mut().zip(o.pairs) {
            if b.worst > a.worst {
                a.when = b.when;
            }
            a.worst = a.worst.max(b.worst);
            a.bad += b.bad;
            a.deep.extend(b.deep);
        }
    }
    fn show(&mut self) -> bool {
        println!("frames {}", self.frames);
        let mut ok = true;
        for q in &mut self.pairs {
            q.deep.sort_by(f32::total_cmp);
            // The eye will not notice a single frame deeper than the ceiling, and whether it happens at all
            // depends on the processor's rounding.
            let over = q.deep.iter().filter(|d| **d > q.most).count() as u32;
            let fine = q.bad as f32 <= q.rare * self.frames as f32 && over <= self.frames / 1500;
            println!("{:30} worst {:5.1} mm, 99% of frames {:5.1} mm, deeper than {:.0} mm in {:.2}% of frames{}; {}", q.name, q.worst * 1e3, q.deep[q.deep.len() * 99 / 100] * 1e3, q.limit * 1e3, 100.0 * q.bad as f32 / self.frames as f32, if fine { "" } else { " BAD" }, q.when);
            ok &= fine;
        }
        ok
    }
}

fn state(name: &str, s: &Sim, f: &FrameState) -> String {
    format!("{name} t{:.2} {:.0} m/s air {:.2} fell {} stands {} grab {:.2} angles {:.1?}", f.time, f.contact.speed, s.air_time(), s.down(), s.parked(), s.grab(), s.turns())
}
fn descent(w: &World) -> Wardrobe {
    let mut o = Wardrobe::new();
    let (mut s, mut a) = (common::hero(w), Autopilot::new(w));
    let mut f = s.update(w, &Input::default(), 1.0 / 60.0);
    let mut n = 0;
    while !s.finished() && f.time < 330.0 {
        let i = a.input(w, &f);
        f = s.update(w, &i, 1.0 / 60.0);
        n += 1;
        if n % 9 == 0 {
            o.look(&f.pose, || state("run", &s, &f));
        }
    }
    // Stands and sits down in the square.
    for i in 0..600 {
        f = s.update(w, &Input::default(), 1.0 / 60.0);
        if i % 20 == 0 {
            o.look(&f.pose, || state("finish", &s, &f));
        }
    }
    o
}
fn keys(w: &World, seed: u64) -> Wardrobe {
    let mut o = Wardrobe::new();
    let (mut r, mut s) = (Rng(seed), common::hero(w));
    let (mut i, mut next, mut t, mut n) = (Input::default(), 0.0, 0.0, 0);
    while t < 150.0 {
        if t >= next {
            next = t + 0.15 + r.f() * 1.5;
            let mut axis = |k: f32| (r.f() * 2.0 * k - k).round().clamp(-1.0, 1.0);
            i = Input { steer: axis(1.5), pitch: axis(1.2), jump: axis(1.0) > 0.0, grab: axis(1.0) > 0.0, roll: if seed % 2 == 0 { axis(0.8) } else { 0.0 }, ..Default::default() };
        }
        let f = s.update(w, &i, 1.0 / 60.0);
        t += 1.0 / 60.0;
        n += 1;
        if n % 7 == 0 {
            o.look(&f.pose, || state(&format!("keys {seed}"), &s, &f));
        }
        if s.progress(w) > 0.97 {
            s.respawn(w);
        }
    }
    o
}

#[test]
fn clothes_stay_in_layers() {
    let w = &world::load(&cache());
    let mut bind = Wardrobe::new();
    bind.look(&RiderPose::bind(Mat4::IDENTITY), || "bind".into());
    println!("- bind pose");
    bind.show();
    let mut all = std::thread::scope(|s| {
        let mut jobs = vec![s.spawn(move || descent(w))];
        jobs.extend((61..67).map(|seed| s.spawn(move || keys(w, seed))));
        let mut l = jobs.into_iter().map(|j| j.join().unwrap());
        let mut a = l.next().unwrap();
        println!("- autopilot run");
        assert!(a.show(), "the layers crossed on the run");
        l.for_each(|o| a.join(o));
        a
    });
    println!("- together with random play");
    assert!(all.show(), "the layers crossed");
}

/// Flips, rolls, grabs inside them and slides on rails.
#[test]
fn clothes_stay_in_layers_in_tricks_and_on_rails() {
    let mut all = Wardrobe::new();
    let mut per = std::thread::scope(|s| {
        let jobs: Vec<_> = core3d::level::STORY
            .into_iter()
            .map(|id| {
                s.spawn(move || {
                    let l = world::load_level(&cache(), id);
                    let (mut air, mut on) = (Wardrobe::new(), Wardrobe::new());
                    for j in world::level_jumps(id, &l.world).iter().filter(|j| j.on_route && j.height >= 1.2).take(2) {
                        for t in TRICKS.into_iter().flat_map(|t| [t, Trick { grab: true, ..t }]) {
                            let mut n = 0;
                            stunt(&l, j, t, |s, f| {
                                n += 1;
                                if n % 5 == 0 && !s.down() {
                                    air.look(&f.pose, || state(&format!("{id:?} {} grab {}", t.name, t.grab), s, f));
                                }
                            });
                        }
                    }
                    for (n, r) in l.data.rails.iter().enumerate().filter(|r| mine(&l.world, r.1)).take(5) {
                        for balance in [true, false] {
                            let mut k = 0;
                            rail(&l, r, (0.3, 13.0), balance, |s, f| {
                                k += 1;
                                if k % 7 == 0 && s.grind().is_some() {
                                    on.look(&f.pose, || state(&format!("{id:?} rail {n} {:?}", r.kind), s, f));
                                }
                            });
                        }
                    }
                    (air, on)
                })
            })
            .collect();
        jobs.into_iter().map(|j| j.join().unwrap()).collect::<Vec<_>>()
    });
    let mut on = Wardrobe::new();
    for (a, b) in per.drain(..) {
        all.join(a);
        on.join(b);
    }
    println!("- flips and rolls");
    let a = all.show();
    println!("- rails");
    let b = on.show();
    assert!(a && b, "the layers crossed");
}
