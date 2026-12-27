//! Всё, что рендер строит из одного уровня. Меняется целиком, поэтому живёт отдельно от конвейеров и моделей.
use crate::{
    assets::{MeshRef, Span},
    bake,
    scatter::{self, GpuCable, GpuInst, GpuPoint, Group, Scatter},
    terrain::{self, FOREST_RANGE, Far, Terrain, grid_u},
    uniforms::Scene,
};
use core3d::{
    grid::Grid,
    level::*,
    mesh::{MeshData, Vertex},
    scene::*,
};
use glam::{Mat4, Vec2, Vec3, Vec4, vec2, vec4};
use gpu::{mtl::*, *};
use rayon::prelude::*;
use std::sync::Arc;

/// Модели в общем буфере: какая группа чему соответствует. Одинаковы для всех уровней.
pub struct Kit {
    pub groups: Vec<Group>,
    pub trees: usize,
    pub props: Vec<PropKind>,
    pub stage: Vec<StageProp>,
    pub rail: Option<fn(&Rail) -> MeshData>,
}
impl Kit {
    fn prop(&self, k: PropKind) -> Option<u16> {
        self.props.iter().position(|x| *x == k).map(|i| (self.trees + i) as u16)
    }
    pub fn stage(&self, k: StageProp) -> Option<u16> {
        self.stage.iter().position(|x| *x == k).map(|i| (self.trees + self.props.len() + i) as u16)
    }
}

/// Перила уровня: своя геометрия, у каждой свой экземпляр.
pub struct Rails {
    pub vertices: Buffer,
    pub indices: Buffer,
    pub inst: Buffer,
    /// Середина, радиус, треугольники.
    pub list: Vec<(Vec3, f32, Span)>,
    /// Дуги в плане для тени от неба, вид как в `Scene::rails`.
    pub arcs: Vec<[Vec4; 2]>,
}

/// Сосна, которая может упасть. Пока стоит, рисуется вместе с лесом.
pub struct Loose {
    /// Её место среди экземпляров леса.
    pub item: u32,
    pub group: u16,
    pub snow: f32,
    pub height: f32,
}

/// Готовый к рисованию уровень. Собирает `LevelBuilder`, принимает `Renderer::install`.
pub struct LevelScene {
    pub(crate) terrain: Terrain,
    pub(crate) tree_h: Texture,
    pub(crate) scatter: Scatter,
    pub(crate) inst: Buffer,
    pub(crate) bulbs: (Buffer, Vec<GpuPoint>),
    pub(crate) halos: (Buffer, Vec<GpuPoint>),
    /// Сколько первых лампочек и ореолов горят сами; остальные зажигает только сияние.
    pub(crate) plain: [usize; 2],
    /// Верх и толщина слоя облаков для погоды «море облаков», м.
    pub(crate) bank: Vec2,
    pub(crate) cables: (Buffer, Vec<GpuCable>),
    pub(crate) lamps: Vec<Lamp>,
    /// Прореженная высота склона: нужна только для высоты глаза над снегом.
    pub(crate) near: Grid<f32>,
    pub(crate) base: Scene,
    pub(crate) rails: Rails,
    pub(crate) loose: Vec<Loose>,
    pub(crate) lights: Vec<Vec3>,
    /// На сколько дымка долины ещё не дошла до своей высоты после прошлого участка, м.
    pub(crate) haze: f32,
}
// Объекты Metal можно передавать между потоками; objc2 просто не объявляет этого для ресурсов.
unsafe impl Send for LevelScene {}

/// Строит уровень в любом потоке, пока рендер рисует. Берётся у рендера один раз и дёшево клонируется.
#[derive(Clone)]
pub struct LevelBuilder {
    pub(crate) gpu: Gpu,
    pub(crate) horizon: RenderPso,
    pub(crate) kit: Arc<Kit>,
}
unsafe impl Send for LevelBuilder {}
unsafe impl Sync for LevelBuilder {}

impl LevelBuilder {
    pub fn build(&self, world: &World, data: &LevelData) -> LevelScene {
        self.build_part(world, data, &[])
    }
    /// Участок долгого спуска. `homes`: где кончаются все его участки. Дальний лес и огни долины тогда у всех одни и те
    /// же: каждый склон зарастает по долине под ним, а не под нынешним уровнем, и на границе ничего не меняется.
    pub fn build_part(&self, world: &World, data: &LevelData, homes: &[Vec2]) -> LevelScene {
        self.build_on(self.far(world, data, homes), world, data)
    }
    /// Дальние горы участка: после этого `far` и `far_sun_horizon` мира сборке уже не нужны.
    pub fn far(&self, world: &World, data: &LevelData, homes: &[Vec2]) -> Far {
        gpu::pool(|| Far::new(&self.gpu, world, homes, cloud_sea(world, data.id)))
    }
    pub fn build_on(&self, far: Far, world: &World, data: &LevelData) -> LevelScene {
        gpu::pool(|| self.make(far, world, data))
    }
    fn make(&self, far: Far, world: &World, data: &LevelData) -> LevelScene {
        let (gpu, kit) = (&self.gpu, &*self.kit);
        let clock = std::time::Instant::now();
        let lap = |s: &str| {
            if std::env::var_os("GFX_TIMING").is_some() {
                eprintln!("gfx уровень, {s}: {:.0} мс, память видеокарты {} МБ", clock.elapsed().as_secs_f32() * 1000.0, gpu.device.currentAllocatedSize() >> 20);
            }
        };
        let clouds = far.clouds;
        let terrain = Terrain::new(gpu, world, far);
        lap("рельеф");
        let (tree_h, tg, ts) = bake::tree_horizon(gpu, &self.horizon, &world.near, &world.trees, &terrain.near_h);
        let mut raw: Vec<(u16, GpuInst)> = vec![];
        let mut fallers = vec![];
        if kit.trees > 0 {
            let group = |t: &TreeInstance| (t.variant as usize % kit.trees) as u16;
            raw.extend(world.trees.iter().map(|t| (group(t), scatter::tree_inst(world, t))));
            for t in &data.loose_trees {
                fallers.push((raw.len() as u32, group(t), t.snow, t.height));
                raw.push((group(t), scatter::tree_inst(world, t)));
            }
        }
        raw.extend(world.props.iter().filter_map(|i| Some((kit.prop(i.kind)?, scatter::prop_inst(world, i)))));
        raw.extend(data.stage.iter().filter_map(|i| Some((kit.stage(i.kind)?, scatter::stage_inst(world, i)))));
        let (scatter, place) = Scatter::new(&kit.groups, raw);
        let loose = fallers.into_iter().map(|(n, group, snow, height)| Loose { item: place[n as usize], group, snow, height }).collect();

        let (cables, mut bulbs, mut halos) = (scatter::cables(world), scatter::bulbs(world), scatter::halos(world));
        let plain = [bulbs.len(), halos.len()];
        let [mut more, mut glow] = scatter::festive(world);
        bulbs.append(&mut more);
        halos.append(&mut glow);
        let mut base: Scene = bytemuck::Zeroable::zeroed();
        (base.near_grid, base.near_size) = grid_u(&world.near);
        (base.far_grid, base.far_size) = grid_u(&world.far);
        let half = |w: usize, h: usize| vec4(w as f32, h as f32, 1.0 / w as f32, 1.0 / h as f32);
        base.near_half = half(terrain.near_grad.width(), terrain.near_grad.height());
        base.far_half = half(terrain.cover.width(), terrain.cover.height());
        base.far_range = vec4(terrain.far_range.x, terrain.far_range.y, 0.0, 0.0);
        (base.sunh_grid, base.sunh_size) = grid_u(&world.sun_horizon);
        (base.fsun_grid, base.fsun_size) = grid_u(&world.far_sun_horizon);
        (base.lamp_grid, base.lamp_size) = grid_u(&world.lamp_map);
        (base.tree_grid, base.tree_size) = (tg, ts);
        base.lamp_color = terrain.lamp_color;
        base.valley = vec4(terrain.valley_y, 260.0, 0.78, FOREST_RANGE);
        base.groom = terrain.groom_u;
        base.extra.y = 1.0;
        base.extra.z = 0.022;
        base.clouds = clouds;

        let out = LevelScene {
            tree_h,
            inst: gpu.buffer(&scatter.inst),
            scatter,
            plain,
            bank: bank(world, data.id),
            bulbs: (gpu.buffer(&bulbs), bulbs),
            halos: (gpu.buffer(&halos), halos),
            cables: (gpu.buffer(&cables), cables),
            lamps: world.lamps.clone(),
            near: terrain::thin(&world.near, 4),
            base,
            rails: rails(gpu, kit, world, data),
            loose,
            haze: 0.0,
            lights: data.lights.iter().take(64).copied().collect(),
            terrain,
        };
        lap("готово");
        out
    }
}

/// Слой облаков поперёк спуска: верх и толщина, м. Место выбрано так, чтобы выныривать над огнями, а рельеф не трогать.
/// Толщина считается по склону: где бы слой ни лежал, внутри едут одни и те же полторы сотни метров, секунд шесть.
fn bank(w: &World, id: LevelId) -> Vec2 {
    let at = match id {
        LevelId::Free => 0.635,
        LevelId::Village => 0.08,
        LevelId::Summit => 0.60,
        _ => 0.42,
    };
    let from = (w.route.len() as f32 * at) as usize;
    let Some(top) = w.route.get(from) else { return Vec2::ZERO };
    let low = w.route[from..].iter().find(|p| p.z - top.z > 105.0).map_or(top.y - 30.0, |p| p.y);
    vec2(top.y + 2.0, (top.y - low).clamp(12.0, 42.0))
}

/// Море облаков в долине: x высота верха, y есть ли оно, z размах волн, w толщина мягкого края у гор.
fn cloud_sea(w: &World, id: LevelId) -> Vec4 {
    // Где им быть, говорит таблица уровней: в свободном спуске внизу открытая лесная долина. Облака лежат ниже всего, куда доедет райдер.
    let low = w.route.iter().map(|p| p.y).fold(f32::MAX, f32::min);
    if !id.info().cloud_sea || low == f32::MAX {
        return Vec4::ZERO;
    }
    // Над слоем должны торчать вершины вокруг: без них это просто ровный горизонт.
    let home = w.route[w.route.len() / 2];
    let mut h: Vec<f32> = (0..w.far.data.len()).step_by(5).filter(|&k| (w.far.node(k % w.far.w, k / w.far.w) - vec2(home.x, home.z)).length() < 9000.0).map(|k| w.far.data[k]).collect();
    h.sort_unstable_by(f32::total_cmp);
    vec4((low - 60.0).min(h[h.len() * 88 / 100]), 1.0, 170.0, 60.0)
}

fn rails(gpu: &Gpu, kit: &Kit, w: &World, data: &LevelData) -> Rails {
    let (mut vs, mut ix, mut inst, mut list): (Vec<Vertex>, Vec<u32>, Vec<GpuInst>, Vec<_>) = Default::default();
    let mut arcs = vec![];
    let Some(make) = kit.rail else { return Rails { vertices: gpu.buffer(&vs), indices: gpu.buffer(&ix), inst: gpu.buffer(&inst), list, arcs } };
    // Меши перил это почти вся сборка уровня, а друг от друга они не зависят.
    let made: Vec<MeshData> = data.rails.par_iter().map(make).collect();
    for (r, m) in data.rails.iter().zip(made) {
        if m.indices.is_empty() {
            continue;
        }
        let (a, b) = m.bounds();
        let c = (a + b) * 0.5;
        let base = vs.len() as u32;
        // Вершины от середины: на координатах в километры у f32 не хватает точности для гладкой трубы.
        vs.extend(m.vertices.iter().map(|v| Vertex { pos: (Vec3::from(v.pos) - c).to_array(), ..*v }));
        let first = ix.len();
        ix.extend(m.indices.iter().map(|i| i + base));
        inst.push(GpuInst { pos: c.to_array(), scale: 1.0, rot: [1.0, 0.0], snow: scatter::BY_LAMP_MAP, on_at: scatter::on_at(w, c), lamp_dir: Vec3::Y.to_array(), lamp: 0.0 });
        list.push((c, (b - a).length() * 0.5, Span { first, count: m.indices.len() }));
        let (p, q, mid) = (r.points[0], r.points[r.points.len() - 1], r.points[r.points.len() / 2]);
        let side = vec2(-(q - p).z, (q - p).x).normalize_or_zero();
        let bulge = (vec2(mid.x, mid.z) - vec2(p.x + q.x, p.z + q.z) * 0.5).dot(side);
        // Труба на стойках почти не закрывает небо, бокс и ствол лежат у самого снега.
        let power = if r.kind == RailKind::Steel { 0.22 } else { 0.70 };
        arcs.push([vec4(p.x, p.z, q.x, q.z), vec4(bulge, r.width * 0.5, power, 0.0)]);
    }
    Rails { vertices: gpu.buffer(&vs), indices: gpu.buffer(&ix), inst: gpu.buffer(&inst), list, arcs }
}

/// Заглушка вместо пустой карты, если уровень её не принёс.
pub fn blank(gpu: &Gpu) -> Texture {
    gpu.texture_from(MTLPixelFormat::RGBA8Unorm, 1, 1, 4, &[0; 4], false)
}

/// Матрица стоящего дерева: такую же `quest` отдаёт для ещё не упавших.
pub fn upright(m: &Mat4) -> bool {
    m.y_axis.truncate().normalize_or_zero().y > 0.99995
}
pub fn mesh_center(m: &MeshRef, t: &Mat4) -> (Vec3, f32) {
    let k = t.x_axis.truncate().length();
    (t.transform_point3(Vec3::Y * m.mid), m.radius * k)
}
