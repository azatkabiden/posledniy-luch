//! Живое и подвижное: медведь, падающие сосны, едущие предметы, огоньки, лавина.
//! `Actors` приходит от `quest` каждый кадр, здесь он превращается в экземпляры, лампы и параметры шейдеров.
use crate::{
    assets::MeshRef,
    cull::Frustum,
    level::{Kit, LevelScene, mesh_center, upright},
    scatter::GpuPoint,
    uniforms::Scene,
};
use bytemuck::{Pod, Zeroable};
use core3d::{
    actors::*,
    level::StageProp,
    scene::Lamp,
};
use glam::{Mat4, Vec3, Vec4, vec3};
use gpu::{Frame, GpuLamp, NEAR_LAMPS};

/// Раскладка = `struct ActorInst` в mesh.metal.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct ActorInst {
    pub cur: Mat4,
    pub prev: Mat4,
    /// x снеговая нагрузка дерева или метка из `scatter`, y угловая скорость, z высота модели в метрах, w свечение.
    pub p: Vec4,
}

pub struct Draw {
    pub mesh: MeshRef,
    pub shadow: MeshRef,
    pub c: Vec3,
    pub r: f32,
    pub seen: bool,
}

/// Матрицы медведя: этот кадр и прошлый.
pub type BearSkin = [[Mat4; BEAR_BONES]; 2];

pub const MAX_LIGHTS: usize = 64;
pub const MAX_INST: usize = MAX_FALLING + MAX_MOVING + MAX_LIGHTS;
/// Сколько подвижных огней могут одновременно светить на снег.
const LIT: usize = 3;
/// Дальше огонёк не виден.
const LIGHT_RANGE: f32 = 260.0;
const LIGHT_COLOR: Vec3 = vec3(1.0, 0.52, 0.16);

pub struct Cast {
    pub now: Box<Actors>,
    pub inst: Vec<ActorInst>,
    pub draws: Vec<Draw>,
    pub orbs: Vec<GpuPoint>,
    pub bear: Option<BearSkin>,
    /// Насколько сильна погоня, сглажено: от неё зависит размытие скорости.
    pub threat: f32,
    /// Кешированные тени устарели: что-то сдвинулось или остановилось.
    pub stirred: bool,
    trees: [Option<Mat4>; MAX_FALLING],
    moving: [Option<(StageProp, Mat4)>; MAX_MOVING],
    prev_bear: Option<[Mat4; BEAR_BONES]>,
    /// Огонёк гаснет плавно: 1 горит, 0 собран.
    glow: [f32; MAX_LIGHTS],
    slide: Option<Avalanche>,
    slide_k: f32,
    busy: bool,
}
impl Cast {
    pub fn new() -> Self {
        Self {
            now: Default::default(),
            inst: Vec::with_capacity(MAX_INST),
            draws: Vec::with_capacity(MAX_INST),
            orbs: Vec::with_capacity(MAX_LIGHTS),
            bear: None,
            threat: 0.0,
            stirred: false,
            trees: [None; MAX_FALLING],
            moving: [None; MAX_MOVING],
            prev_bear: None,
            glow: [1.0; MAX_LIGHTS],
            slide: None,
            slide_k: 0.0,
            busy: false,
        }
    }

    /// Разложить `Actors` по спискам. Дерево, которое ещё стоит, остаётся в лесу.
    #[allow(clippy::too_many_arguments)]
    pub fn gather(&mut self, lv: &mut LevelScene, kit: &Kit, orb: &MeshRef, fr: &Frustum, eye: Vec3, lod: f32, time: f32, dt: f32, cut: bool) {
        self.inst.clear();
        self.draws.clear();
        self.orbs.clear();
        let a = &*self.now;
        let (mut busy, mut changed) = (false, false);

        for t in a.trees.iter() {
            let i = t.index as usize;
            let Some(l) = lv.loose.get(i) else { continue };
            let still = upright(&t.transform) && t.spin.abs() < 1e-3;
            changed |= lv.scatter.hide(l.item, !still);
            if still {
                continue;
            }
            busy |= t.spin.abs() > 1e-3;
            let g = &kit.groups[l.group as usize];
            let (c, r) = mesh_center(&g.lods[0], &t.transform);
            let d = c.distance(eye) / (l.height.max(1.0) * lod);
            if d > g.limit {
                continue;
            }
            let last = g.lods.len() - 1;
            // Лежащее дерево импостером не заменить: вдали вместо него третий, самый простой меш.
            let k = if d < g.steps[0] { 0 } else if d < g.steps[1] { 1 } else { 2 };
            let slot = self.trees.get_mut(i);
            let prev = slot.map_or(t.transform, |s| s.replace(t.transform).filter(|_| !cut).unwrap_or(t.transform));
            self.inst.push(ActorInst { cur: t.transform, prev, p: Vec4::new(l.snow, t.spin, l.height, 1.0) });
            self.draws.push(Draw { mesh: g.lods[k.min(last)], shadow: g.lods[1.min(last)], c, r, seen: fr.sphere(c, r) });
        }
        for (i, m) in a.moving.iter().enumerate() {
            let slot = &mut self.moving[i];
            let old = slot.replace((m.prop, m.transform));
            let Some(g) = kit.stage(m.prop) else { continue };
            let g = &kit.groups[g as usize];
            let at = m.transform.w_axis.truncate();
            // Список мог сдвинуться, и на этом месте стоит другой предмет: тогда вектор движения считается по скорости.
            let same = old.filter(|(p, o)| *p == m.prop && !cut && o.w_axis.truncate().distance(at) < 1.0 + m.vel.length() * dt * 3.0);
            let prev = same.map_or(Mat4::from_translation(-m.vel * if cut { 0.0 } else { dt }) * m.transform, |(_, o)| o);
            busy |= m.vel.length_squared() > 0.01;
            let (c, r) = mesh_center(&g.lods[0], &m.transform);
            let d = c.distance(eye) / lod;
            let last = g.lods.len() - 1;
            let k = if d < g.steps[0] { 0 } else { 1.min(last) };
            self.inst.push(ActorInst { cur: m.transform, prev, p: Vec4::new(if m.prop == StageProp::IceBlock { crate::scatter::ICE } else { crate::scatter::PLAIN }, 0.0, 1.0, 1.0) });
            self.draws.push(Draw { mesh: g.lods[k], shadow: g.lods[1.min(last)], c, r, seen: fr.sphere(c, r) });
        }
        self.moving[a.moving.len()..].fill(None);

        for (i, p) in lv.lights.iter().enumerate() {
            let on = &mut self.glow[i];
            let taken = a.lights_taken >> i & 1 == 1;
            // Собранный вспыхивает и гаснет; при возврате к контрольной точке загорается снова.
            *on = if taken { (*on - dt * 2.6).max(0.0) } else if cut { 1.0 } else { (*on + dt * 1.5).min(1.0) };
            if *on <= 0.0 {
                continue;
            }
            let (s, d) = (i as f32 * 2.39, p.distance(eye));
            let mut at = *p + vec3((time * 0.61 + s).sin() * 0.16, (time * 1.13 + s * 1.7).sin() * 0.13, (time * 0.47 + s * 0.6).cos() * 0.14);
            at.y += (1.0 - *on) * 1.2;
            if d > LIGHT_RANGE || !fr.sphere(at, 4.0) {
                continue;
            }
            let breath = 0.86 + 0.14 * (time * 2.1 + s * 3.0).sin();
            self.orbs.push(GpuPoint { pos: at.to_array(), on_at: s, color: (LIGHT_COLOR * breath * (1.0 - d / LIGHT_RANGE).min(0.25) * 4.0).to_array(), power: *on });
            if d < 45.0 && orb.solid.count > 0 {
                let m = Mat4::from_scale_rotation_translation(Vec3::splat(0.3 + 0.7 * *on), glam::Quat::from_rotation_y(time * 0.8 + s), at);
                self.inst.push(ActorInst { cur: m, prev: m, p: Vec4::new(crate::scatter::PLAIN, 0.0, 1.0, breath * *on) });
                self.draws.push(Draw { mesh: *orb, shadow: MeshRef::default(), c: at, r: 0.4, seen: true });
            }
        }

        self.bear = a.bear.as_ref().map(|b| {
            let cur: [Mat4; BEAR_BONES] = std::array::from_fn(|i| b.bones[i] * Mat4::from_translation(-BEAR_BIND[i]));
            let near = |p: &[Mat4; BEAR_BONES]| p[0].w_axis.distance(cur[0].w_axis) < 3.0;
            [cur, self.prev_bear.filter(|p| !cut && near(p)).unwrap_or(cur)]
        });
        self.prev_bear = self.bear.map(|b| b[0]);
        busy |= a.bear.is_some();

        let threat = a.bear.map_or(0.0, |b| b.threat).max(a.avalanche.map_or(0.0, |v| v.threat));
        self.threat += (threat - self.threat) * (1.0 - (-dt * 3.0).exp());
        self.slide_k = if let Some(v) = a.avalanche {
            self.slide = Some(v);
            (self.slide_k + dt * 0.7).min(1.0)
        } else {
            (self.slide_k - dt * 0.35).max(0.0)
        };
        // Последний кадр движения тоже должен попасть в кешированные каскады.
        self.stirred = changed || self.busy && !busy;
        self.busy = busy;
    }
    /// Что-то движется прямо сейчас: ближний кешированный каскад надо обновлять чаще.
    pub fn busy(&self) -> bool {
        self.busy
    }

    /// Лавина и медведь для шейдеров снега и дымки.
    pub fn shade(&self, s: &mut Scene) {
        if let Some(b) = &self.now.bear {
            s.bear = b.pos.extend(1.0);
        }
        if let Some(a) = self.slide.filter(|_| self.slide_k > 0.0) {
            s.slide = [a.front.extend(a.half_width), a.dir.extend(a.height.max(1.0)), Vec4::new(self.slide_k, 0.0, 0.0, 0.0)];
        }
    }

    /// Огоньки и фары рядом с камерой светят на снег: дописываются в конец ближних ламп кадра.
    pub fn light(&self, f: &mut Frame, eye: Vec3) -> usize {
        let mut best = [(f32::MAX, GpuLamp { pos: Vec4::ZERO, color: Vec4::ZERO }); LIT];
        let mut add = |d: f32, l: GpuLamp| {
            let at = best.partition_point(|b| b.0 <= d);
            if at < LIT {
                best[at..].rotate_right(1);
                best[at] = (d, l);
            }
        };
        for o in &self.orbs {
            let p = Vec3::from(o.pos);
            let d = p.distance(eye);
            if d < 34.0 {
                add(d, GpuLamp { pos: p.extend(3.2 * o.power * ((34.0 - d) / 10.0).min(1.0)), color: LIGHT_COLOR.extend(0.0) });
            }
        }
        for m in self.now.moving.iter() {
            let (d, t) = (m.transform.w_axis.truncate().distance(eye), &m.transform);
            let (at, power, color) = match m.prop {
                StageProp::Groomer => (vec3(0.0, 2.4, 4.6), 26.0, vec3(1.0, 0.84, 0.60)),
                StageProp::Sleigh => (vec3(0.0, 1.6, 1.4), 5.0, vec3(1.0, 0.55, 0.20)),
                _ => continue,
            };
            if d < 60.0 {
                add(d, GpuLamp { pos: t.transform_point3(at).extend(power * ((60.0 - d) / 15.0).min(1.0)), color: color.extend(0.0) });
            }
        }
        let n = best.iter().filter(|b| b.0 < f32::MAX).count();
        let have = (f.wind.w as usize).min(NEAR_LAMPS - n);
        for (k, (_, l)) in best.iter().take(n).enumerate() {
            f.near_lamps[have + k] = *l;
        }
        f.wind.w = (have + n) as f32;
        n
    }
    pub fn reset(&mut self) {
        let now = std::mem::take(&mut self.now);
        *self = Self::new();
        // Коробка уже есть, второй раз выделять незачем.
        self.now = now;
        *self.now = Actors::default();
    }
}

/// Горит ли хоть одна обычная лампа.
pub fn any_lit(lamps: &[Lamp], tod: f32) -> bool {
    lamps.iter().any(|l| tod > l.on_at)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn moving_lights_never_push_out_the_lantern() {
        let mut c = Cast::new();
        for i in 0..6 {
            c.orbs.push(GpuPoint { pos: [i as f32, 0.0, 0.0], on_at: 0.0, color: [1.0; 3], power: 1.0 });
        }
        let mut f: Frame = Zeroable::zeroed();
        f.near_lamps[0].pos.w = 7.0;
        f.wind.w = NEAR_LAMPS as f32;
        assert_eq!(c.light(&mut f, Vec3::ZERO), LIT);
        assert_eq!(f.wind.w as usize, NEAR_LAMPS);
        assert_eq!(f.near_lamps[0].pos.w, 7.0);
        assert_eq!(f.near_lamps[NEAR_LAMPS - LIT].pos.x, 0.0, "ближайший первым");
    }
}
