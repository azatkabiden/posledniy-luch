//! Привязки шейдера: что и под каким номером он ждёт. Номера раздаёт tools/shaders.py.
//!
//! Группа 0: 0.. буферы, 16.. текстуры, 60 размер вычислительной сетки; у фрагментного этапа всё со сдвигом 64;
//! 112.. уже нарисованное во вложения прохода. Группа 1: сэмплеры, одинаковые для всех.
use std::num::NonZeroU64;

pub const GRID: u32 = 60;
pub const FRAGMENT: u32 = 64;
pub const FETCH: u32 = 112;
const TEXTURE: u32 = 16;
const OLD: u32 = 8;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// Номер буфера и размер данных, если это uniform.
    Buffer(usize, Option<NonZeroU64>),
    Texture(usize),
    /// Снимок текстуры, которую этот же шейдер переписывает.
    Old(usize),
    /// Нарисованное раньше в этом же проходе.
    Fetch(usize),
    Grid,
}
#[derive(Clone, Debug)]
pub struct Slot {
    pub kind: Kind,
    pub fragment: bool,
    pub entry: wgpu::BindGroupLayoutEntry,
}

/// Разобранный шейдер одной точки входа.
pub struct Reflect {
    pub slots: Vec<Slot>,
    /// Номера констант специализации, которые он на самом деле читает.
    pub consts: Vec<u16>,
    pub group: [u32; 3],
    /// Номера вложений, в которые пишет фрагментный шейдер.
    pub outputs: Vec<u32>,
}

/// Эти шейдеры на Metal пишут в RGB10A2. Перевод рассчитан на любую видеокарту и пишет в RGBA16F,
/// а там, где упакованный формат доступен, берётся он: история кадра и плитки снега становятся вдвое легче.
const PACKED: [&str; 3] = ["taa", "tile_grad", "tile_noise"];
pub fn packed(name: &str, src: &'static str) -> std::borrow::Cow<'static, str> {
    if PACKED.contains(&name) { src.replace("rgba16float", "rgb10a2unorm").into() } else { src.into() }
}

pub fn parse(name: &str, src: &str) -> (naga::Module, Reflect) {
    let module = naga::front::wgsl::parse_str(src).unwrap_or_else(|e| panic!("шейдер {name}: {}", e.emit_to_string(src)));
    let caps = naga::valid::Capabilities::all();
    let info = naga::valid::Validator::new(naga::valid::ValidationFlags::all(), caps).validate(&module).unwrap_or_else(|e| panic!("шейдер {name}: {}", e.emit_to_string(src)));
    let entry = info.get_entry_point(0);
    let stage = match module.entry_points[0].stage {
        naga::ShaderStage::Vertex => wgpu::ShaderStages::VERTEX,
        naga::ShaderStage::Fragment => wgpu::ShaderStages::FRAGMENT,
        _ => wgpu::ShaderStages::COMPUTE,
    };
    let mut slots = vec![];
    for (h, v) in module.global_variables.iter() {
        let Some(b) = &v.binding else { continue };
        if b.group != 0 || entry[h].is_empty() {
            continue;
        }
        let fragment = (FRAGMENT..FETCH).contains(&b.binding);
        let n = b.binding - if fragment { FRAGMENT } else { 0 };
        let ty = &module.types[v.ty].inner;
        let binding = match (v.space, ty) {
            (naga::AddressSpace::Uniform, _) => wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: true, min_binding_size: None },
            (naga::AddressSpace::Storage { access }, _) => wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Storage { read_only: !access.contains(naga::StorageAccess::STORE) },
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            (_, naga::TypeInner::Image { dim, arrayed, class }) => {
                let dim = match (dim, arrayed) {
                    (naga::ImageDimension::D3, _) => wgpu::TextureViewDimension::D3,
                    (_, true) => wgpu::TextureViewDimension::D2Array,
                    _ => wgpu::TextureViewDimension::D2,
                };
                match class {
                    naga::ImageClass::Depth { .. } => wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Depth, view_dimension: dim, multisampled: false },
                    naga::ImageClass::Storage { format, .. } => wgpu::BindingType::StorageTexture { access: wgpu::StorageTextureAccess::WriteOnly, format: storage(*format), view_dimension: dim },
                    _ => {
                        // Фильтр нужен только там, где текстуру читают сэмплером.
                        let filterable = entry.sampling_set.iter().any(|k| k.image == h);
                        wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable }, view_dimension: dim, multisampled: false }
                    }
                }
            }
            _ => panic!("шейдер {name}: непонятная привязка {}", b.binding),
        };
        let kind = match b.binding {
            n if n >= FETCH => Kind::Fetch((n - FETCH) as usize),
            GRID => Kind::Grid,
            _ if n < TEXTURE => {
                let size = matches!(v.space, naga::AddressSpace::Uniform).then(|| NonZeroU64::new(ty.size(module.to_ctx()) as u64).unwrap());
                Kind::Buffer(n as usize, size)
            }
            _ if name.contains("trail_stroke") && n == TEXTURE + OLD => Kind::Old(0),
            _ => Kind::Texture((n - TEXTURE) as usize),
        };
        slots.push(Slot { kind, fragment, entry: wgpu::BindGroupLayoutEntry { binding: b.binding, visibility: stage, ty: binding, count: None } });
    }
    slots.sort_by_key(|s| s.entry.binding);
    let consts = module.overrides.iter().filter_map(|(_, o)| o.id).collect();
    let group = module.entry_points[0].workgroup_size;
    let place = |b: &Option<naga::Binding>| if let Some(naga::Binding::Location { location, .. }) = b { Some(*location) } else { None };
    let outputs = module.entry_points[0].function.result.iter().flat_map(|r| match &module.types[r.ty].inner {
        naga::TypeInner::Struct { members, .. } => members.iter().filter_map(|m| place(&m.binding)).collect::<Vec<_>>(),
        _ => place(&r.binding).into_iter().collect(),
    });
    let outputs = outputs.collect();
    (module, Reflect { slots, consts, group, outputs })
}

fn storage(f: naga::StorageFormat) -> wgpu::TextureFormat {
    match f {
        naga::StorageFormat::Rgba16Float => wgpu::TextureFormat::Rgba16Float,
        naga::StorageFormat::Rgb10a2Unorm => wgpu::TextureFormat::Rgb10a2Unorm,
        naga::StorageFormat::Rgba8Unorm => wgpu::TextureFormat::Rgba8Unorm,
        naga::StorageFormat::Rg32Float => wgpu::TextureFormat::Rg32Float,
        f => panic!("запись в {f:?} не предусмотрена"),
    }
}

/// Сэмплеры по порядку `SAMPLERS` из tools/shaders.py.
pub fn samplers(device: &wgpu::Device) -> (wgpu::BindGroupLayout, wgpu::BindGroup) {
    use wgpu::{AddressMode::*, FilterMode as M, MipmapFilterMode as Mip};
    let make = |label, address, filter, mip: bool, aniso: u16, compare| {
        device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some(label),
            address_mode_u: address,
            address_mode_v: address,
            address_mode_w: address,
            mag_filter: filter,
            min_filter: filter,
            mipmap_filter: if mip { Mip::Linear } else { Mip::Nearest },
            lod_max_clamp: if mip { 32.0 } else { 0.0 },
            anisotropy_clamp: aniso,
            compare,
            ..Default::default()
        })
    };
    let all = [
        make("s_rep", Repeat, M::Linear, true, 4, None),
        make("s_two", Repeat, M::Linear, true, 2, None),
        make("s_rep0", Repeat, M::Linear, false, 1, None),
        make("s_cl", ClampToEdge, M::Linear, true, 4, None),
        make("s_cl0", ClampToEdge, M::Linear, false, 1, None),
        make("s_cmp", ClampToEdge, M::Linear, false, 1, Some(wgpu::CompareFunction::LessEqual)),
        make("s_near", ClampToEdge, M::Nearest, false, 1, None),
        make("s_mip", ClampToEdge, M::Linear, true, 1, None),
        make("s_rep_mip", Repeat, M::Linear, true, 1, None),
    ];
    let ty = |i| match i {
        5 => wgpu::SamplerBindingType::Comparison,
        6 => wgpu::SamplerBindingType::NonFiltering,
        _ => wgpu::SamplerBindingType::Filtering,
    };
    let entries: Vec<_> = (0..all.len() as u32).map(|i| wgpu::BindGroupLayoutEntry { binding: i, visibility: wgpu::ShaderStages::VERTEX_FRAGMENT | wgpu::ShaderStages::COMPUTE, ty: wgpu::BindingType::Sampler(ty(i)), count: None }).collect();
    let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some("сэмплеры"), entries: &entries });
    let entries: Vec<_> = all.iter().enumerate().map(|(i, s)| wgpu::BindGroupEntry { binding: i as u32, resource: wgpu::BindingResource::Sampler(s) }).collect();
    let group = device.create_bind_group(&wgpu::BindGroupDescriptor { label: Some("сэмплеры"), layout: &layout, entries: &entries });
    (layout, group)
}

#[cfg(test)]
mod tests {
    /// Без видеокарты: все переведённые шейдеры понятны naga.
    #[test]
    fn every_shader_is_valid() {
        let mut bad = vec![];
        for (lib, name, src) in super::super::shaders::SHADERS {
            for src in [(*src).into(), super::packed(name, src)] {
                if let Err(e) = std::panic::catch_unwind(|| super::parse(name, &src)) {
                    bad.push(format!("{lib}: {}", e.downcast_ref::<String>().cloned().unwrap_or_default()));
                }
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }

    /// Настоящий компилятор DirectX есть только в Windows (и в Wine, если положить рядом его DLL: tools/check.sh shaders).
    /// Он бывает капризен: шейдер верный, а компилятор падает на нём, и игра не запускается.
    #[cfg(windows)]
    #[test]
    fn every_shader_compiles_for_dx12() {
        use naga::back;
        use std::ffi::{c_char, c_void, CString};
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn LoadLibraryA(name: *const c_char) -> *mut c_void;
            fn GetProcAddress(lib: *mut c_void, name: *const c_char) -> *mut c_void;
        }
        type Compile = unsafe extern "system" fn(*const u8, usize, *const c_char, *const c_void, *const c_void, *const c_char, *const c_char, u32, u32, *mut *mut c_void, *mut *mut c_void) -> i32;
        // SAFETY: имя и подпись функции из документации Direct3D, строки живут дольше вызова.
        let compile: Compile = unsafe {
            let f = GetProcAddress(LoadLibraryA(c"d3dcompiler_47.dll".as_ptr()), c"D3DCompile".as_ptr());
            assert!(!f.is_null(), "нет d3dcompiler_47.dll: {}", std::io::Error::last_os_error());
            std::mem::transmute(f)
        };
        // SAFETY: у ID3DBlob после трёх функций IUnknown идут указатель на данные и их размер.
        let text = |blob: *mut c_void| unsafe {
            if blob.is_null() {
                return String::new();
            }
            let table = *(blob as *const *const *const c_void);
            let data: unsafe extern "system" fn(*mut c_void) -> *const u8 = std::mem::transmute(*table.add(3));
            let size: unsafe extern "system" fn(*mut c_void) -> usize = std::mem::transmute(*table.add(4));
            String::from_utf8_lossy(std::slice::from_raw_parts(data(blob), size(blob))).into_owned()
        };
        let only = std::env::var("LUCH_SHADER").unwrap_or_default();
        let mut bad = vec![];
        for &(lib, name, src) in super::super::shaders::SHADERS.iter().filter(|s| s.1.contains(&only)) {
            let (module, reflect) = super::parse(name, src);
            let info = naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::all()).validate(&module).unwrap();
            let (stage, entry) = (module.entry_points[0].stage, module.entry_points[0].name.clone());
            let profile = match stage {
                naga::ShaderStage::Vertex => c"vs_5_1",
                naga::ShaderStage::Fragment => c"ps_5_1",
                _ => c"cs_5_1",
            };
            for on in if reflect.consts.is_empty() { &[0.0][..] } else { &[0.0, 1.0] } {
                let consts = reflect.consts.iter().map(|i| (i.to_string(), *on)).collect();
                let (module, info) = back::pipeline_constants::process_overrides(&module, &info, Some((stage, &entry)), &consts).unwrap();
                let options = back::hlsl::Options { shader_model: back::hlsl::ShaderModel::V5_1, force_loop_bounding: false, ..Default::default() };
                let pipeline = back::hlsl::PipelineOptions { entry_point: Some((stage, entry.clone())), multisampled: false };
                let mut hlsl = String::new();
                let names = back::hlsl::Writer::new(&mut hlsl, &options, &pipeline).write(&module, &info, None).unwrap().entry_point_names;
                let start = CString::new(names.into_iter().flatten().next().unwrap()).unwrap();
                let (mut code, mut errors) = (std::ptr::null_mut(), std::ptr::null_mut());
                let begun = std::time::Instant::now();
                // SAFETY: все указатели действительны на время вызова. 1 << 11 это D3DCOMPILE_ENABLE_STRICTNESS, как в wgpu.
                let r = unsafe { compile(hlsl.as_ptr(), hlsl.len(), std::ptr::null(), std::ptr::null(), std::ptr::null(), start.as_ptr(), profile.as_ptr(), 1 << 11, 0, &mut code, &mut errors) };
                println!("{lib}: {name} ({on}), {} мс, {r:x}", begun.elapsed().as_millis());
                if r < 0 {
                    bad.push(format!("{lib}: {name} ({on}): {}", text(errors)));
                }
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }

    /// Перевод в язык Vulkan и DirectX 12 обычно виден только на Linux и Windows, поэтому проверяется здесь.
    #[test]
    fn every_shader_translates_for_vulkan_and_dx12() {
        use naga::{back, proc::BoundsCheckPolicy as P};
        let mut bad = vec![];
        let all = super::super::shaders::SHADERS.iter();
        let thin = all.clone().filter(|s| super::PACKED.contains(&s.1)).map(|&(lib, name, src)| (lib, name, super::packed(name, src)));
        for (lib, name, src) in all.map(|&(lib, name, src)| (lib, name, src.into())).chain(thin) {
            let (module, reflect) = super::parse(name, &src);
            let info = naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::all()).validate(&module).unwrap();
            let (stage, entry) = (module.entry_points[0].stage, module.entry_points[0].name.clone());
            for on in [0.0, 1.0] {
                let consts = reflect.consts.iter().map(|i| (i.to_string(), on)).collect();
                let (module, info) = back::pipeline_constants::process_overrides(&module, &info, Some((stage, &entry)), &consts).unwrap();
                for (policy, version) in [(P::Restrict, (1, 0)), (P::Unchecked, (1, 6))] {
                    let bounds_check_policies = naga::proc::BoundsCheckPolicies { index: P::Restrict, buffer: policy, image_load: policy, binding_array: policy };
                    let options = back::spv::Options { lang_version: version, bounds_check_policies, ..Default::default() };
                    let pipeline = back::spv::PipelineOptions { shader_stage: stage, entry_point: entry.clone() };
                    let done = std::panic::catch_unwind(|| back::spv::write_vec(&module, &info, &options, Some(&pipeline)).map(|_| ()).map_err(|e| e.to_string()));
                    if !matches!(done, Ok(Ok(()))) {
                        bad.push(format!("{lib}: {name}, Vulkan: {done:?}"));
                    }
                }
                let done = std::panic::catch_unwind(|| {
                    let (options, pipeline) = (back::hlsl::Options { shader_model: back::hlsl::ShaderModel::V5_1, ..Default::default() }, back::hlsl::PipelineOptions { entry_point: Some((stage, entry.clone())), multisampled: false });
                    back::hlsl::Writer::new(String::new(), &options, &pipeline).write(&module, &info, None).map(|_| ()).map_err(|e| e.to_string())
                });
                if !matches!(done, Ok(Ok(()))) {
                    bad.push(format!("{lib}: {name}, DirectX 12: {done:?}"));
                }
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }
}
