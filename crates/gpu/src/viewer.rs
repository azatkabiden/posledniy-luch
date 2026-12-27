//! A simple model viewer that writes a PNG: check geometry without the rest of the renderer.
use crate::{mtl::*, *};
use core3d::mesh::MeshData;
use glam::{Mat4, Vec3};

const SRC: &str = r#"
struct V { float4 pos [[position]]; float3 n; float3 a; float4 p; float3 w; float2 uv; };
struct U { float4x4 vp; float4 eye; };
vertex V vs(uint i [[vertex_id]], device const VertexIn *vb [[buffer(0)]], constant U &u [[buffer(1)]]) {
    VertexIn v = vb[i]; V o; o.w = float3(v.pos); o.pos = u.vp * float4(o.w, 1); o.n = float3(char3(v.normal[0], v.normal[1], v.normal[2])) / 127.;
    o.a = sq(float3(uchar3(v.albedo[0], v.albedo[1], v.albedo[2])) / 255.); o.p = float4(uchar4(v.params)) / 255.; o.uv = float2(half2(v.uv)); return o;
}
fragment float4 fs(V v [[stage_in]], constant U &u [[buffer(1)]]) {
    float3 n = normalize(v.n), e = normalize(u.eye.xyz - v.w); if (dot(n, e) < 0.) n = -n;
    float3 l = normalize(float3(-.5, .55, .6)); float d = max(dot(n, l), 0.);
    float3 c = v.a * (float3(1.9, 1.6, 1.25) * d + mix(float3(.42, .36, .36), float3(.40, .46, .62), n.y * .5 + .5) * v.p.a);
    c += v.a * pow(1. - max(dot(n, e), 0.), 3.) * v.p.b; c += v.a * v.p.g * 16.;
    return float4(grade(c), 1);
}
"#;

/// Draw a model: the camera at `eye` looks at `target`.
pub fn render_mesh(gpu: &Gpu, mesh: &MeshData, eye: Vec3, target: Vec3, fov_y: f32, w: usize, h: usize) -> Vec<u8> {
    let lib = gpu.library("viewer", SRC);
    let d = MTLRenderPipelineDescriptor::new();
    d.setVertexFunction(Some(&gpu.function(&lib, "vs")));
    d.setFragmentFunction(Some(&gpu.function(&lib, "fs")));
    d.setRasterSampleCount(4);
    unsafe { d.colorAttachments().objectAtIndexedSubscript(0) }.setPixelFormat(MTLPixelFormat::RGBA8Unorm);
    d.setDepthAttachmentPixelFormat(MTLPixelFormat::Depth32Float);
    let pso = gpu.render_pipeline(&d);
    let dd = MTLDepthStencilDescriptor::new();
    dd.setDepthCompareFunction(MTLCompareFunction::Greater);
    dd.setDepthWriteEnabled(true);
    let ds = gpu.device.newDepthStencilStateWithDescriptor(&dd).unwrap();

    let msaa = |f| {
        let t = unsafe { MTLTextureDescriptor::texture2DDescriptorWithPixelFormat_width_height_mipmapped(f, w, h, false) };
        t.setTextureType(MTLTextureType::Type2DMultisample);
        unsafe { t.setSampleCount(4) };
        t.setUsage(MTLTextureUsage::RenderTarget);
        t.setStorageMode(MTLStorageMode::Memoryless);
        gpu.device.newTextureWithDescriptor(&t).unwrap()
    };
    let (color, depth) = (msaa(MTLPixelFormat::RGBA8Unorm), msaa(MTLPixelFormat::Depth32Float));
    let out = gpu.texture(MTLPixelFormat::RGBA8Unorm, w, h, MTLTextureUsage::RenderTarget, MTLStorageMode::Shared, false);

    let rp = MTLRenderPassDescriptor::new();
    let c0 = unsafe { rp.colorAttachments().objectAtIndexedSubscript(0) };
    c0.setTexture(Some(&color));
    c0.setResolveTexture(Some(&out));
    c0.setLoadAction(MTLLoadAction::Clear);
    c0.setStoreAction(MTLStoreAction::MultisampleResolve);
    c0.setClearColor(MTLClearColor { red: 0.42, green: 0.40, blue: 0.47, alpha: 1.0 });
    let da = rp.depthAttachment();
    da.setTexture(Some(&depth));
    da.setLoadAction(MTLLoadAction::Clear);
    da.setClearDepth(0.0);

    let view = glam::camera::rh::view::look_to_mat4(eye, (target - eye).normalize(), Vec3::Y);
    let vp: Mat4 = projection(fov_y, w as f32 / h as f32, 0.02) * view;
    let mut u = [0f32; 20];
    u[..16].copy_from_slice(&vp.to_cols_array());
    u[16..19].copy_from_slice(&eye.to_array());
    let (vb, ub, ib) = (gpu.buffer(&mesh.vertices), gpu.buffer(&u), gpu.buffer(&mesh.indices));
    let cb = gpu.queue.commandBuffer().unwrap();
    let e = cb.renderCommandEncoderWithDescriptor(&rp).unwrap();
    e.setRenderPipelineState(&pso);
    e.setDepthStencilState(Some(&ds));
    unsafe {
        e.setVertexBuffer_offset_atIndex(Some(&vb), 0, 0);
        e.setVertexBuffer_offset_atIndex(Some(&ub), 0, 1);
        e.setFragmentBuffer_offset_atIndex(Some(&ub), 0, 1);
        e.drawIndexedPrimitives_indexCount_indexType_indexBuffer_indexBufferOffset(MTLPrimitiveType::Triangle, mesh.indices.len(), MTLIndexType::UInt32, &ib, 0);
    }
    e.endEncoding();
    cb.commit();
    cb.waitUntilCompleted();
    gpu.read_rgba8(&out)
}
