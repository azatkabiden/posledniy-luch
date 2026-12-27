//! Everything the renderer builds from one level. It is replaced as a whole, so it lives apart from the
//! pipelines and models.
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
use std::sync::Arc;

/// Models in the shared buffer: which group stands for what. The same for all levels.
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

/// The level's rails: their own geometry, one instance each.
pub struct Rails {
    pub vertices: Buffer,
    pub indices: Buffer,
    pub inst: Buffer,
    /// Centre, radius, triangles.
    pub list: Vec<(Vec3, f32, Span)>,
    /// Arcs in plan for the shadow from the sky, in the form of `Scene::rails`.
    pub arcs: Vec<[Vec4; 2]>,
}

/// A pine that may fall. While it stands it is drawn with the forest.
pub struct Loose {
    /// Its place among the forest instances.
    pub item: u32,
    pub group: u16,
    pub snow: f32,
    pub height: f32,
}

/// A level ready to draw. `LevelBuilder` builds it, `Renderer::install` accepts it.
pub struct LevelScene {
    pub(crate) terrain: Terrain,
    pub(crate) tree_h: Texture,
    pub(crate) scatter: Scatter,
    pub(crate) inst: Buffer,
    pub(crate) bulbs: (Buffer, Vec<GpuPoint>),
    pub(crate) halos: (Buffer, Vec<GpuPoint>),
    /// How many of the first bulbs and halos are lit on their own; only the aurora lights the rest.
    pub(crate) plain: [usize; 2],
    /// Top and thickness of the cloud layer for the "sea of clouds" weather, m.
    pub(crate) bank: Vec2,
    pub(crate) cables: (Buffer, Vec<GpuCable>),
    pub(crate) lamps: Vec<Lamp>,
    /// Thinned slope height: needed only for the eye's height above the snow.
    pub(crate) near: Grid<f32>,
    pub(crate) base: Scene,
    pub(crate) rails: Rails,
    pub(crate) loose: Vec<Loose>,
    pub(crate) lights: Vec<Vec3>,
    /// How far the valley haze still is from its height after the previous section, m.
    pub(crate) haze: f32,
}
// Metal objects may be moved between threads; objc2 just does not declare it for resources.
unsafe impl Send for LevelScene {}

/// Builds a level on any thread while the renderer draws. Taken from the renderer once, cheap to clone.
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
    /// A section of the long way down. `homes`: where all its sections end. The far forest and the valley
    /// lights are then the same for all of them: each slope is forested by the valley below it rather than
    /// below the current level, and nothing changes at the border.
    pub fn build_part(&self, world: &World, data: &LevelData, homes: &[Vec2]) -> LevelScene {
        self.build_on(self.far(world, data, homes), world, data)
    }
    /// The section's far mountains: after this the build no longer needs the world's `far` and
    /// `far_sun_horizon`.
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
                eprintln!("gfx level, {s}: {:.0} ms, GPU memory {} MB", clock.elapsed().as_secs_f32() * 1000.0, gpu.device.currentAllocatedSize() >> 20);
            }
        };
        let clouds = far.clouds;
        let terrain = Terrain::new(gpu, world, far);
        lap("terrain");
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
        lap("done");
        out
    }
}

/// A cloud layer across the run: top and thickness, m. The place is chosen so that the rider comes out of it
/// above the lights, and the terrain is left alone. Thickness is measured along the slope: wherever the layer
/// lies, the ride inside is the same hundred and fifty metres, about six seconds.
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

/// Sea of clouds in the valley: x top height, y whether it is there, z wave span, w thickness of the soft
/// edge near the mountains.
fn cloud_sea(w: &World, id: LevelId) -> Vec4 {
    // The level table says where it belongs: in Free Ride there is an open forest valley below. The clouds
    // lie lower than anything the rider reaches.
    let low = w.route.iter().map(|p| p.y).fold(f32::MAX, f32::min);
    if !id.info().cloud_sea || low == f32::MAX {
        return Vec4::ZERO;
    }
    // Peaks around must rise above the layer: without them it is just a flat horizon.
    let home = w.route[w.route.len() / 2];
    let mut h: Vec<f32> = (0..w.far.data.len()).step_by(5).filter(|&k| (w.far.node(k % w.far.w, k / w.far.w) - vec2(home.x, home.z)).length() < 9000.0).map(|k| w.far.data[k]).collect();
    h.sort_unstable_by(f32::total_cmp);
    vec4((low - 60.0).min(h[h.len() * 88 / 100]), 1.0, 170.0, 60.0)
}

fn rails(gpu: &Gpu, kit: &Kit, w: &World, data: &LevelData) -> Rails {
    let (mut vs, mut ix, mut inst, mut list): (Vec<Vertex>, Vec<u32>, Vec<GpuInst>, Vec<_>) = Default::default();
    let mut arcs = vec![];
    for r in &data.rails {
        let Some(make) = kit.rail else { break };
        let m = make(r);
        if m.indices.is_empty() {
            continue;
        }
        let (a, b) = m.bounds();
        let c = (a + b) * 0.5;
        let base = vs.len() as u32;
        // Vertices relative to the centre: at coordinates of kilometres f32 is not precise enough for a
        // smooth pipe.
        vs.extend(m.vertices.iter().map(|v| Vertex { pos: (Vec3::from(v.pos) - c).to_array(), ..*v }));
        let first = ix.len();
        ix.extend(m.indices.iter().map(|i| i + base));
        inst.push(GpuInst { pos: c.to_array(), scale: 1.0, rot: [1.0, 0.0], snow: scatter::BY_LAMP_MAP, on_at: scatter::on_at(w, c), lamp_dir: Vec3::Y.to_array(), lamp: 0.0 });
        list.push((c, (b - a).length() * 0.5, Span { first, count: m.indices.len() }));
        let (p, q, mid) = (r.points[0], r.points[r.points.len() - 1], r.points[r.points.len() / 2]);
        let side = vec2(-(q - p).z, (q - p).x).normalize_or_zero();
        let bulge = (vec2(mid.x, mid.z) - vec2(p.x + q.x, p.z + q.z) * 0.5).dot(side);
        // A pipe on posts hides almost none of the sky; a box and a log lie right on the snow.
        let power = if r.kind == RailKind::Steel { 0.22 } else { 0.70 };
        arcs.push([vec4(p.x, p.z, q.x, q.z), vec4(bulge, r.width * 0.5, power, 0.0)]);
    }
    Rails { vertices: gpu.buffer(&vs), indices: gpu.buffer(&ix), inst: gpu.buffer(&inst), list, arcs }
}

/// A placeholder instead of an empty map, if the level did not bring one.
pub fn blank(gpu: &Gpu) -> Texture {
    gpu.texture_from(MTLPixelFormat::RGBA8Unorm, 1, 1, 4, &[0; 4], false)
}

/// Matrix of a standing tree: `quest` gives the same one for trees that have not fallen yet.
pub fn upright(m: &Mat4) -> bool {
    m.y_axis.truncate().normalize_or_zero().y > 0.99995
}
pub fn mesh_center(m: &MeshRef, t: &Mat4) -> (Vec3, f32) {
    let k = t.x_axis.truncate().length();
    (t.transform_point3(Vec3::Y * m.mid), m.radius * k)
}
