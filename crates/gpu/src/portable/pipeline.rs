//! Shaders and pipelines. A wgpu pipeline knows more than a Metal one (depth, primitive type, bias), so here
//! it is a description and a table of finished variants.
use super::{
    Core, Retained,
    bind::{self, Kind, Reflect, Slot},
    core::{id, small},
    desc::MTLRenderPipelineDescriptor,
    format::*,
    shaders::SHADERS,
};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

pub type Library = Retained<LibraryObj>;
pub type Function = Retained<FunctionObj>;
pub type RenderPso = Retained<RenderPsoObj>;
pub type ComputePso = Retained<ComputePsoObj>;
pub type DepthState = Retained<DepthStateObj>;

pub struct LibraryObj {
    pub(super) name: String,
}
pub struct Shader {
    pub(super) name: String,
    pub(super) entry: &'static str,
    pub(super) module: wgpu::ShaderModule,
    pub(super) reflect: Reflect,
}
pub struct FunctionObj {
    pub(super) shader: Arc<Shader>,
    pub(super) consts: Vec<bool>,
}
impl FunctionObj {
    /// Only the constants the shader reads: wgpu treats extra ones as an error.
    fn constants(&self) -> Vec<(String, f64)> {
        self.shader.reflect.consts.iter().map(|&i| (i.to_string(), *self.consts.get(i as usize).unwrap_or(&false) as u8 as f64)).collect()
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct DepthStateObj {
    pub(super) compare: MTLCompareFunction,
    pub(super) write: bool,
}

/// Built modules: dozens of variants need the same entry point.
#[derive(Default)]
pub struct Shaders(Mutex<HashMap<(String, String), Arc<std::sync::OnceLock<Arc<Shader>>>>>);
impl Shaders {
    pub(super) fn get(&self, core: &Core, lib: &str, name: &str) -> Arc<Shader> {
        let cell = self.0.lock().unwrap().entry((lib.into(), name.into())).or_default().clone();
        cell.get_or_init(|| {
            let (_, entry, src) = SHADERS.iter().find(|s| s.0 == lib && s.1 == name).unwrap_or_else(|| panic!("no shader {lib}: {name}"));
            let src = if small().packed { bind::packed(name, src) } else { (*src).into() };
            let (module, reflect) = bind::parse(name, &src);
            let checks = wgpu::ShaderRuntimeChecks { force_loop_bounding: false, ..wgpu::ShaderRuntimeChecks::checked() };
            // SAFETY: all loops in the shaders are finite, so forcing them to stop is unnecessary; bounds
            // checks stay.
            let module = unsafe {
                core.device.create_shader_module_trusted(wgpu::ShaderModuleDescriptor { label: Some(name), source: wgpu::ShaderSource::Naga(std::borrow::Cow::Owned(module)) }, checks)
            };
            Arc::new(Shader { name: name.into(), entry, module, reflect })
        })
        .clone()
    }
}

/// Binding layout of a pair of shaders.
pub struct Layout {
    pub(super) id: u64,
    pub(super) group: wgpu::BindGroupLayout,
    pub(super) pipeline: wgpu::PipelineLayout,
    pub(super) slots: Vec<Slot>,
}
impl Layout {
    fn new(core: &Core, stages: &[&Shader]) -> Self {
        let slots: Vec<Slot> = stages.iter().flat_map(|s| s.reflect.slots.iter().cloned()).collect();
        let entries: Vec<_> = slots.iter().map(|s| s.entry).collect();
        let label = stages[0].name.as_str();
        let group = core.device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some(label), entries: &entries });
        let pipeline = core.device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some(label), bind_group_layouts: &[Some(&group), Some(&core.samplers.0)], immediate_size: 0 });
        Self { id: id(), group, pipeline, slots }
    }
}

pub struct ComputePsoObj {
    pub(super) pipeline: wgpu::ComputePipeline,
    pub(super) layout: Layout,
    pub(super) group: [u32; 3],
}
impl ComputePsoObj {
    pub(super) fn new(core: &Core, f: &Function) -> ComputePso {
        crate::built();
        let s = &f.shader;
        let layout = Layout::new(core, &[s]);
        let c = f.constants();
        let constants: Vec<(&str, f64)> = c.iter().map(|c| (c.0.as_str(), c.1)).collect();
        let pipeline = core.device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some(&s.name),
            layout: Some(&layout.pipeline),
            module: &s.module,
            entry_point: Some(s.entry),
            compilation_options: wgpu::PipelineCompilationOptions { constants: &constants, zero_initialize_workgroup_memory: false },
            cache: None,
        });
        Retained::new(Self { pipeline, layout, group: s.reflect.group })
    }
}

/// What Metal sets on the fly and wgpu has to know in advance.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct State {
    pub depth: DepthStateObj,
    pub primitive: MTLPrimitiveType,
    pub cull: MTLCullMode,
    pub ccw: bool,
    pub clamp: bool,
    /// Depth bias: constant, by slope, limit (the bits of the numbers).
    pub bias: [u32; 3],
}
impl Default for State {
    fn default() -> Self {
        Self { depth: DepthStateObj { compare: MTLCompareFunction::Always, write: false }, primitive: MTLPrimitiveType::Triangle, cull: MTLCullMode::None, ccw: false, clamp: false, bias: [0; 3] }
    }
}
impl State {
    pub fn new(depth: &DepthState, primitive: MTLPrimitiveType) -> Self {
        Self { depth: **depth, primitive, ccw: true, ..Default::default() }
    }
    pub fn bias(self, constant: f32, slope: f32, clamp: f32) -> Self {
        Self { clamp: true, bias: [constant, slope, clamp].map(f32::to_bits), ..self }
    }
}

pub struct RenderPsoObj {
    pub(super) layout: Layout,
    vs: Function,
    fs: Option<Function>,
    targets: Vec<Option<wgpu::ColorTargetState>>,
    depth: Option<wgpu::TextureFormat>,
    samples: u32,
    /// Does not write linear depth: drawn in the second part of the pass, where it can be read as a texture.
    pub(super) late: bool,
    /// Reads the colour below it.
    pub(super) under: bool,
    /// Adjacent calls may read the same colour snapshot.
    pub(super) loose: bool,
    variants: Mutex<HashMap<State, wgpu::RenderPipeline>>,
}
impl RenderPsoObj {
    pub(super) fn new(core: &Core, d: &MTLRenderPipelineDescriptor) -> RenderPso {
        let vs = d.vs.borrow().clone().expect("vertex shader");
        let fs = d.fs.borrow().clone();
        let mut stages: Vec<&Shader> = vec![&vs.shader];
        stages.extend(fs.iter().map(|f| &*f.shader));
        let layout = Layout::new(core, &stages);
        let mut targets: Vec<Option<wgpu::ColorTargetState>> = d
            .colors
            .0
            .iter()
            .zip(0u32..)
            .map(|(c, i)| {
                let f = c.format.get();
                // Metal leaves an attachment untouched if the shader does not write to it.
                let silent = fs.as_ref().is_some_and(|f| !f.shader.reflect.outputs.contains(&i));
                (f != MTLPixelFormat::Invalid).then(|| {
                    let op = if c.op.get() == MTLBlendOperation::Max { wgpu::BlendOperation::Max } else { wgpu::BlendOperation::Add };
                    let part = |a: MTLBlendFactor, b: MTLBlendFactor, operation| wgpu::BlendComponent { src_factor: a.wgpu(), dst_factor: b.wgpu(), operation };
                    wgpu::ColorTargetState {
                        format: f.wgpu(false),
                        blend: c.blend.get().then(|| wgpu::BlendState { color: part(c.src.get(), c.dst.get(), op), alpha: part(c.src_a.get(), c.dst_a.get(), wgpu::BlendOperation::Add) }),
                        write_mask: if silent || c.mask.get().0 == 0 { wgpu::ColorWrites::empty() } else { wgpu::ColorWrites::ALL },
                    }
                })
            })
            .collect();
        while targets.last().is_some_and(Option::is_none) {
            targets.pop();
        }
        // The sky does not read the linear depth and is drawn right after the opaque part: it needs no part of the
        // pass of its own, and every part costs one more store and load of all attachments.
        let sky = fs.as_ref().is_some_and(|f| f.shader.name == "sky_fs");
        let late = !sky && targets.len() == 3 && targets[2].as_ref().is_some_and(|t| t.write_mask.is_empty());
        if late {
            targets.pop();
        }
        let fetch = |n| layout.slots.iter().any(|s| s.kind == Kind::Fetch(n));
        let depth = d.depth.get();
        let pso = Self {
            late,
            under: fetch(0),
            loose: fs.as_ref().is_some_and(|f| f.shader.name == "glass_fs"),
            depth: (depth != MTLPixelFormat::Invalid).then(|| depth.wgpu(false)),
            samples: d.samples.get() as u32,
            layout,
            vs,
            fs,
            targets,
            variants: Default::default(),
        };
        // Everything the game uses is built on loading: nothing stutters in the middle of a run.
        let name = pso.name();
        for (_, st) in super::variants::USED.iter().filter(|u| u.0 == name) {
            let p = pso.build(core, *st);
            pso.variants.lock().unwrap().insert(*st, p);
        }
        Retained::new(pso)
    }
    pub(super) fn variant(&self, core: &Core, s: State) -> wgpu::RenderPipeline {
        if let Some(p) = self.variants.lock().unwrap().get(&s) {
            return p.clone();
        }
        if std::env::var_os("LUCH_VARIANTS").is_some() {
            // A row for the table in variants.rs.
            eprintln!("VARIANT {}|{:?}|{}|{:?}|{:?}|{}|{}|{:?}", self.name(), s.depth.compare, s.depth.write, s.primitive, s.cull, s.ccw, s.clamp, s.bias);
        }
        let p = self.build(core, s);
        self.variants.lock().unwrap().insert(s, p.clone());
        p
    }
    fn name(&self) -> String {
        format!("{} {}", self.vs.shader.name, self.fs.as_ref().map_or("", |f| &f.shader.name))
    }
    fn build(&self, core: &Core, s: State) -> wgpu::RenderPipeline {
        crate::built();
        let (vc, fc) = (self.vs.constants(), self.fs.as_ref().map(|f| f.constants()).unwrap_or_default());
        let plain = |c: &'_ [(String, f64)]| -> Vec<(String, f64)> { c.to_vec() };
        let (vc, fc) = (plain(&vc), plain(&fc));
        let v: Vec<(&str, f64)> = vc.iter().map(|c| (c.0.as_str(), c.1)).collect();
        let f: Vec<(&str, f64)> = fc.iter().map(|c| (c.0.as_str(), c.1)).collect();
        let vs = &self.vs.shader;
        core.device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(&vs.name),
            layout: Some(&self.layout.pipeline),
            vertex: wgpu::VertexState { module: &vs.module, entry_point: Some(vs.entry), compilation_options: wgpu::PipelineCompilationOptions { constants: &v, ..Default::default() }, buffers: &[] },
            fragment: self.fs.as_ref().map(|x| wgpu::FragmentState {
                module: &x.shader.module,
                entry_point: Some(x.shader.entry),
                compilation_options: wgpu::PipelineCompilationOptions { constants: &f, ..Default::default() },
                targets: &self.targets,
            }),
            primitive: wgpu::PrimitiveState {
                topology: if s.primitive == MTLPrimitiveType::Triangle { wgpu::PrimitiveTopology::TriangleList } else { wgpu::PrimitiveTopology::TriangleStrip },
                front_face: if s.ccw { wgpu::FrontFace::Ccw } else { wgpu::FrontFace::Cw },
                cull_mode: match s.cull {
                    MTLCullMode::None => None,
                    MTLCullMode::Front => Some(wgpu::Face::Front),
                    MTLCullMode::Back => Some(wgpu::Face::Back),
                },
                unclipped_depth: s.clamp && core.features.contains(wgpu::Features::DEPTH_CLIP_CONTROL),
                ..Default::default()
            },
            depth_stencil: self.depth.map(|format| wgpu::DepthStencilState {
                format,
                depth_write_enabled: Some(s.depth.write),
                depth_compare: Some(s.depth.compare.wgpu()),
                stencil: Default::default(),
                bias: wgpu::DepthBiasState { constant: f32::from_bits(s.bias[0]) as i32, slope_scale: f32::from_bits(s.bias[1]), clamp: f32::from_bits(s.bias[2]) },
            }),
            multisample: wgpu::MultisampleState { count: self.samples, ..Default::default() },
            multiview_mask: None,
            cache: None,
        })
    }
}
