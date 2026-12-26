//! Мипы: каждый следующий уровень рисуется из предыдущего с линейным фильтром.
use super::TextureObj;
use std::{collections::HashMap, sync::Mutex};

const SRC: &str = "
@group(0) @binding(0) var t: texture_2d<f32>;
@group(0) @binding(1) var s: sampler;
struct V { @builtin(position) pos: vec4f, @location(0) uv: vec2f }
@vertex fn vs(@builtin(vertex_index) i: u32) -> V {
    let p = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
    return V(vec4f(p * vec2f(2., -2.) + vec2f(-1., 1.), 0., 1.), p);
}
@fragment fn fs(v: V) -> @location(0) vec4f { return textureSampleLevel(t, s, v.uv, 0.); }
";

pub struct Blitter {
    module: wgpu::ShaderModule,
    sampler: wgpu::Sampler,
    pipes: Mutex<HashMap<wgpu::TextureFormat, wgpu::RenderPipeline>>,
}
impl Blitter {
    pub fn new(d: &wgpu::Device) -> Self {
        Self {
            module: d.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("мипы"), source: wgpu::ShaderSource::Wgsl(SRC.into()) }),
            sampler: d.create_sampler(&wgpu::SamplerDescriptor { mag_filter: wgpu::FilterMode::Linear, min_filter: wgpu::FilterMode::Linear, ..Default::default() }),
            pipes: Default::default(),
        }
    }
    fn pipe(&self, d: &wgpu::Device, f: wgpu::TextureFormat) -> wgpu::RenderPipeline {
        let make = || {
            d.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("мипы"),
                layout: None,
                vertex: wgpu::VertexState { module: &self.module, entry_point: Some("vs"), compilation_options: Default::default(), buffers: &[] },
                fragment: Some(wgpu::FragmentState { module: &self.module, entry_point: Some("fs"), compilation_options: Default::default(), targets: &[Some(f.into())] }),
                primitive: Default::default(),
                depth_stencil: None,
                multisample: Default::default(),
                multiview_mask: None,
                cache: None,
            })
        };
        self.pipes.lock().unwrap().entry(f).or_insert_with(make).clone()
    }
    pub fn mips(&self, d: &wgpu::Device, e: &mut wgpu::CommandEncoder, t: &TextureObj) {
        let pipe = self.pipe(d, t.tex.format());
        for layer in 0..t.tex.depth_or_array_layers() {
            let view = |level| {
                t.tex.create_view(&wgpu::TextureViewDescriptor {
                    dimension: Some(wgpu::TextureViewDimension::D2),
                    base_mip_level: level,
                    mip_level_count: Some(1),
                    base_array_layer: layer,
                    array_layer_count: Some(1),
                    ..Default::default()
                })
            };
            for level in 1..t.tex.mip_level_count() {
                let (from, to) = (view(level - 1), view(level));
                self.pass(d, e, &pipe, &from, &to);
            }
        }
    }
    /// Перерисовать одну картинку в другую.
    pub fn copy(&self, d: &wgpu::Device, e: &mut wgpu::CommandEncoder, from: &wgpu::TextureView, to: &wgpu::TextureView, f: wgpu::TextureFormat) {
        self.pass(d, e, &self.pipe(d, f), from, to);
    }
    fn pass(&self, d: &wgpu::Device, e: &mut wgpu::CommandEncoder, pipe: &wgpu::RenderPipeline, from: &wgpu::TextureView, to: &wgpu::TextureView) {
        let group = d.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &pipe.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(from) },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&self.sampler) },
            ],
        });
        let mut p = e.begin_render_pass(&wgpu::RenderPassDescriptor {
            color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: to, depth_slice: None, resolve_target: None, ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Store } })],
            ..Default::default()
        });
        p.set_pipeline(pipe);
        p.set_bind_group(0, &group, &[]);
        p.draw(0..3, 0..1);
    }
}
