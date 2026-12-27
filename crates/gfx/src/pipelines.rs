//! Building shaders and pipeline states. Everything is built in parallel: this is the longest part of the
//! startup.
use core3d::{actors::BEAR_BONES, rig::BONES};
use gpu::{mtl::*, *};
use rayon::prelude::*;

const SCENE: &str = include_str!("../shaders/scene.metal");
const SOURCES: [(&str, &str); 6] = [
    ("terrain.metal", include_str!("../shaders/terrain.metal")),
    ("mesh.metal", include_str!("../shaders/mesh.metal")),
    ("sky.metal", include_str!("../shaders/sky.metal")),
    ("volume.metal", include_str!("../shaders/volume.metal")),
    ("post.metal", include_str!("../shaders/post.metal")),
    ("bake.metal", include_str!("../shaders/bake.metal")),
];
const TERRAIN: usize = 0;
const MESH: usize = 1;
const SKY: usize = 2;
const VOLUME: usize = 3;
const POST: usize = 4;
pub const BAKE: usize = 5;

/// Where the pipeline draws.
#[derive(Clone, Copy, PartialEq)]
pub enum Pass {
    /// Main pass, opaque.
    Main,
    /// Main pass, colour only, with blending; true = additive.
    Blend { add: bool, motion: bool },
    /// Main pass, depth only.
    Cover,
    /// Full-screen haze: reads and writes the colour itself.
    Fog,
    /// Reads the colour already drawn straight from the tile and writes only that.
    Glass,
    Shadow,
    Impostor,
    Horizon,
    Output,
}

#[derive(Clone, Copy)]
struct Spec {
    lib: usize,
    vs: &'static str,
    fs: Option<&'static str>,
    consts: [bool; 7],
    pass: Pass,
}

pub struct Libraries(pub Vec<Library>);

pub fn libraries(gpu: &Gpu) -> Libraries {
    Libraries(SOURCES.par_iter().map(|(n, s)| gpu.library(n, &format!("constant int BONES = {BONES}, BEAR_BONES = {BEAR_BONES};\n{SCENE}\n#line 1 \"{n}\"\n{s}"))).collect())
}

pub fn render(gpu: &Gpu, libs: &Libraries, lib: usize, vs: &str, fs: Option<&str>, consts: &[bool], pass: Pass) -> RenderPso {
    let l = &libs.0[lib];
    let d = MTLRenderPipelineDescriptor::new();
    d.setLabel(Some(&NSString::from_str(vs)));
    d.setVertexFunction(Some(&gpu.specialized(l, vs, consts)));
    if let Some(fs) = fs {
        d.setFragmentFunction(Some(&gpu.specialized(l, fs, consts)));
    }
    let ca = |i: usize| unsafe { d.colorAttachments().objectAtIndexedSubscript(i) };
    match pass {
        Pass::Main | Pass::Cover | Pass::Blend { .. } | Pass::Fog | Pass::Glass => {
            ca(0).setPixelFormat(targets::COLOR);
            ca(1).setPixelFormat(targets::MOTION);
            ca(2).setPixelFormat(targets::LINEAR_DEPTH);
            d.setDepthAttachmentPixelFormat(targets::DEPTH);
            if matches!(pass, Pass::Fog | Pass::Glass) {
                ca(1).setWriteMask(MTLColorWriteMask::None);
                ca(2).setWriteMask(MTLColorWriteMask::None);
            }
            if matches!(pass, Pass::Cover) {
                (0..3).for_each(|i| ca(i).setWriteMask(MTLColorWriteMask::None));
            }
            if let Pass::Blend { add, motion } = pass {
                let c = ca(0);
                c.setBlendingEnabled(true);
                c.setSourceRGBBlendFactor(if add { MTLBlendFactor::One } else { MTLBlendFactor::SourceAlpha });
                c.setDestinationRGBBlendFactor(if add { MTLBlendFactor::One } else { MTLBlendFactor::OneMinusSourceAlpha });
                if !motion {
                    ca(1).setWriteMask(MTLColorWriteMask::None);
                }
                ca(2).setWriteMask(MTLColorWriteMask::None);
            }
        }
        Pass::Shadow => d.setDepthAttachmentPixelFormat(MTLPixelFormat::Depth16Unorm),
        Pass::Impostor => {
            ca(0).setPixelFormat(MTLPixelFormat::RGBA8Unorm);
            ca(1).setPixelFormat(MTLPixelFormat::RGBA8Unorm);
            d.setDepthAttachmentPixelFormat(MTLPixelFormat::Depth32Float);
            d.setRasterSampleCount(4);
        }
        Pass::Horizon => {
            let c = ca(0);
            c.setPixelFormat(MTLPixelFormat::R16Float);
            c.setBlendingEnabled(true);
            c.setRgbBlendOperation(MTLBlendOperation::Max);
            c.setSourceRGBBlendFactor(MTLBlendFactor::One);
            c.setDestinationRGBBlendFactor(MTLBlendFactor::One);
        }
        Pass::Output => ca(0).setPixelFormat(MTLPixelFormat::BGRA8Unorm),
    }
    gpu.render_pipeline(&d)
}

/// Lighting variants: sun, sun with lamps, lamps only, lamps and the rider's torch beam.
pub const LIGHTS: [(bool, bool, bool); 4] = [(true, false, false), (true, true, false), (false, true, false), (false, true, true)];

pub struct Pipelines {
    /// [world with ice][light]
    pub near: [[RenderPso; 4]; 2],
    pub far: [RenderPso; 2],
    /// [needle cards][transition][light]
    pub mesh: [[[RenderPso; 4]; 2]; 2],
    pub rider: [RenderPso; 4],
    /// [cards][light]
    pub bear: [[RenderPso; 4]; 2],
    pub actor: [[RenderPso; 4]; 2],
    pub rail: [RenderPso; 4],
    pub impostor: [[RenderPso; 4]; 2],
    pub fartree: [RenderPso; 2],
    pub bulb: RenderPso,
    /// The last one is for the night, with the moon and the aurora.
    pub sky: [RenderPso; 3],
    pub fog: [RenderPso; 2],
    /// [fog or aurora]
    pub halo: [RenderPso; 2],
    pub cable: RenderPso,
    pub spark: RenderPso,
    pub shadow: RenderPso,
    pub shadow_alpha: RenderPso,
    pub shadow_rider: RenderPso,
    /// [alpha test]
    pub shadow_bear: [RenderPso; 2],
    pub shadow_rail: RenderPso,
    pub shadow_actor: [RenderPso; 2],
    pub orb: RenderPso,
    /// The ghost: depth without colour, the figure itself, the glow on the snow.
    pub ghost: [RenderPso; 3],
    /// Glass of static and moving props.
    pub glass: [RenderPso; 2],
    /// [frame from our own upscaler]
    pub output: [RenderPso; 2],
    pub vol_scatter: ComputePso,
    pub vol_integrate: ComputePso,
    pub bloom_down: [ComputePso; 2],
    pub bloom_up: ComputePso,
    pub taa: ComputePso,
    pub rays: [ComputePso; 2],
    pub ds_write: DepthState,
    pub ds_sky: DepthState,
    pub ds_fog: DepthState,
    pub ds_test: DepthState,
    pub ds_shadow: DepthState,
}

fn depth_state(gpu: &Gpu, f: MTLCompareFunction, write: bool) -> DepthState {
    let d = MTLDepthStencilDescriptor::new();
    d.setDepthCompareFunction(f);
    d.setDepthWriteEnabled(write);
    gpu.device.newDepthStencilStateWithDescriptor(&d).unwrap()
}

impl Pipelines {
    pub fn new(gpu: &Gpu, libs: &Libraries) -> Self {
        let mut s: Vec<Spec> = vec![];
        let mut add = |lib, vs, fs, consts: &[bool], pass| {
            let mut c = [false; 7];
            c[..consts.len()].copy_from_slice(consts);
            s.push(Spec { lib, vs, fs, consts: c, pass });
        };
        for ice in [false, true] {
            for (sun, lamps, beam) in LIGHTS {
                add(TERRAIN, "terrain_vs", Some("terrain_fs"), &[false, lamps, sun, beam, ice], Pass::Main);
            }
        }
        for sun in [true, false] {
            add(TERRAIN, "terrain_vs", Some("terrain_fs"), &[true, false, sun], Pass::Main);
        }
        for alpha in [false, true] {
            for dither in [false, true] {
                for (sun, lamps, beam) in LIGHTS {
                    add(MESH, "mesh_vs", Some("mesh_fs"), &[alpha, dither, lamps, sun, false, false, beam], Pass::Main);
                }
            }
        }
        for (sun, lamps, beam) in LIGHTS {
            add(MESH, "rider_vs", Some("mesh_fs"), &[false, false, lamps, sun, true, false, beam], Pass::Main);
        }
        for (vs, skin) in [("bear_vs", true), ("actor_vs", false)] {
            for alpha in [false, true] {
                for (sun, lamps, beam) in LIGHTS {
                    // A fallen pine at the camera melts away just like a standing one.
                    add(MESH, vs, Some("mesh_fs"), &[alpha, !skin, lamps, sun, skin, true, beam], Pass::Main);
                }
            }
        }
        for (sun, lamps, beam) in LIGHTS {
            add(MESH, "rail_vs", Some("mesh_fs"), &[false, false, lamps, sun, false, false, beam], Pass::Main);
        }
        for dither in [false, true] {
            for (sun, lamps, beam) in LIGHTS {
                add(MESH, "impostor_vs", Some("impostor_fs"), &[false, dither, lamps, sun, false, false, beam], Pass::Main);
            }
        }
        for sun in [true, false] {
            add(MESH, "fartree_vs", Some("impostor_fs"), &[false, false, false, sun, false], Pass::Main);
        }
        add(MESH, "bulb_vs", Some("bulb_fs"), &[false; 5], Pass::Main);
        for (vol, night) in [(false, false), (true, false), (false, true)] {
            add(SKY, "full_vs", Some("sky_fs"), &[vol, night], Pass::Main);
        }
        for vol in [false, true] {
            add(SKY, "full_vs", Some("fog_fs"), &[vol], Pass::Fog);
        }
        for weather in [false, true] {
            add(SKY, "halo_vs", Some("halo_fs"), &[false, weather], Pass::Blend { add: true, motion: false });
        }
        add(SKY, "cable_vs", Some("cable_fs"), &[false], Pass::Blend { add: false, motion: true });
        add(SKY, "spark_vs", Some("spark_fs"), &[false], Pass::Blend { add: true, motion: false });
        add(MESH, "mesh_shadow_vs", None, &[false; 5], Pass::Shadow);
        add(MESH, "mesh_shadow_vs", Some("shadow_alpha_fs"), &[false; 5], Pass::Shadow);
        add(MESH, "rider_shadow_vs", None, &[false; 5], Pass::Shadow);
        add(MESH, "bear_shadow_vs", None, &[false; 5], Pass::Shadow);
        add(MESH, "bear_shadow_vs", Some("shadow_alpha_fs"), &[false; 5], Pass::Shadow);
        add(MESH, "rail_shadow_vs", None, &[false; 5], Pass::Shadow);
        add(MESH, "actor_shadow_vs", None, &[false; 5], Pass::Shadow);
        add(MESH, "actor_shadow_vs", Some("shadow_alpha_fs"), &[false; 5], Pass::Shadow);
        add(SKY, "orb_vs", Some("orb_fs"), &[false], Pass::Blend { add: true, motion: false });
        add(MESH, "ghost_vs", Some("ghost_fs"), &[false; 5], Pass::Cover);
        add(MESH, "ghost_vs", Some("ghost_fs"), &[false; 5], Pass::Blend { add: false, motion: true });
        add(MESH, "ghost_glow_vs", Some("ghost_glow_fs"), &[false; 5], Pass::Blend { add: true, motion: false });
        for (vs, actor) in [("mesh_vs", false), ("actor_vs", true)] {
            add(MESH, vs, Some("glass_fs"), &[false, false, false, true, false, actor], Pass::Glass);
        }
        for own in [false, true] {
            add(POST, "full_vs", Some("final_fs"), &[own], Pass::Output);
        }

        let kernels = [(VOLUME, "vol_scatter"), (VOLUME, "vol_integrate"), (POST, "bloom_up"), (POST, "taa")];
        let (r, k) = rayon::join(
            || s.par_iter().map(|p| render(gpu, libs, p.lib, p.vs, p.fs, &p.consts, p.pass)).collect::<Vec<_>>(),
            || kernels.par_iter().map(|(l, n)| gpu.compute(&libs.0[*l], n)).collect::<Vec<_>>(),
        );
        let mut r = r.into_iter();
        let mut k = k.into_iter();
        let rays = ["rays_near", "rays_far"].map(|name| gpu.compute(&libs.0[POST], name));
        let bloom_down = [false, true].map(|own| gpu.compute_with(&gpu.specialized(&libs.0[POST], "bloom_down", &[own])));
        let mut n = || r.next().unwrap();
        let mut c = || k.next().unwrap();
        Self {
            near: [[n(), n(), n(), n()], [n(), n(), n(), n()]],
            far: [n(), n()],
            mesh: [[[n(), n(), n(), n()], [n(), n(), n(), n()]], [[n(), n(), n(), n()], [n(), n(), n(), n()]]],
            rider: [n(), n(), n(), n()],
            bear: [[n(), n(), n(), n()], [n(), n(), n(), n()]],
            actor: [[n(), n(), n(), n()], [n(), n(), n(), n()]],
            rail: [n(), n(), n(), n()],
            impostor: [[n(), n(), n(), n()], [n(), n(), n(), n()]],
            fartree: [n(), n()],
            bulb: n(),
            sky: [n(), n(), n()],
            fog: [n(), n()],
            halo: [n(), n()],
            cable: n(),
            spark: n(),
            shadow: n(),
            shadow_alpha: n(),
            shadow_rider: n(),
            shadow_bear: [n(), n()],
            shadow_rail: n(),
            shadow_actor: [n(), n()],
            orb: n(),
            ghost: [n(), n(), n()],
            glass: [n(), n()],
            output: [n(), n()],
            vol_scatter: c(),
            vol_integrate: c(),
            bloom_down,
            rays,
            bloom_up: c(),
            taa: c(),
            ds_write: depth_state(gpu, MTLCompareFunction::Greater, true),
            ds_sky: depth_state(gpu, MTLCompareFunction::GreaterEqual, false),
            ds_fog: depth_state(gpu, MTLCompareFunction::Less, false),
            ds_test: depth_state(gpu, MTLCompareFunction::GreaterEqual, false),
            ds_shadow: depth_state(gpu, MTLCompareFunction::LessEqual, true),
        }
    }
}
