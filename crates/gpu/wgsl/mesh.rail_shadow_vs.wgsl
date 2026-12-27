struct _MatrixStorage_float4x4std140_0
{
    @align(16) data_0 : array<vec4<f32>, i32(4)>,
};

struct _Array_std140_matrixx3Cfloatx2C4x2C4x3E3_0
{
    @align(16) data_1 : array<_MatrixStorage_float4x4std140_0, i32(3)>,
};

struct GpuLamp_std140_0
{
    @align(16) pos_0 : vec4<f32>,
    @align(16) color_0 : vec4<f32>,
};

struct _Array_std140_GpuLamp12_0
{
    @align(16) data_2 : array<GpuLamp_std140_0, i32(12)>,
};

struct Frame_std140_0
{
    @align(16) view_proj_0 : _MatrixStorage_float4x4std140_0,
    @align(16) view_proj_nj_0 : _MatrixStorage_float4x4std140_0,
    @align(16) prev_view_proj_nj_0 : _MatrixStorage_float4x4std140_0,
    @align(16) inv_view_proj_nj_0 : _MatrixStorage_float4x4std140_0,
    @align(16) eye_0 : vec4<f32>,
    @align(16) right_0 : vec4<f32>,
    @align(16) up_0 : vec4<f32>,
    @align(16) fwd_0 : vec4<f32>,
    @align(16) viewport_0 : vec4<f32>,
    @align(16) jitter_0 : vec4<f32>,
    @align(16) sun_dir_0 : vec4<f32>,
    @align(16) sun_color_0 : vec4<f32>,
    @align(16) zenith_0 : vec4<f32>,
    @align(16) mid_0 : vec4<f32>,
    @align(16) horizon_0 : vec4<f32>,
    @align(16) glow_0 : vec4<f32>,
    @align(16) cloud_lit_0 : vec4<f32>,
    @align(16) cloud_dark_0 : vec4<f32>,
    @align(16) fog_0 : vec4<f32>,
    @align(16) fog_sun_0 : vec4<f32>,
    @align(16) amb_up_0 : vec4<f32>,
    @align(16) amb_down_0 : vec4<f32>,
    @align(16) misc_0 : vec4<f32>,
    @align(16) wind_0 : vec4<f32>,
    @align(16) rider_0 : vec4<f32>,
    @align(16) shadow_0 : _Array_std140_matrixx3Cfloatx2C4x2C4x3E3_0,
    @align(16) splits_0 : vec4<f32>,
    @align(16) near_lamps_0 : _Array_std140_GpuLamp12_0,
    @align(16) air_0 : vec4<f32>,
    @align(16) beam_0 : array<vec4<f32>, i32(2)>,
};

@binding(1) @group(0) var<uniform> f_0 : Frame_std140_0;
@binding(5) @group(0) var<uniform> cas_0 : u32;
struct PF3_std430_0
{
    @align(4) x_0 : f32,
    @align(4) y_0 : f32,
    @align(4) z_0 : f32,
};

struct Inst_std430_0
{
    @align(8) pos_1 : PF3_std430_0,
    @align(4) scale_0 : f32,
    @align(8) rot_0 : vec2<f32>,
    @align(8) snow_0 : f32,
    @align(4) on_at_0 : f32,
    @align(8) lamp_dir_0 : PF3_std430_0,
    @align(4) lamp_0 : f32,
};

@binding(3) @group(0) var<storage, read> insts_0 : array<Inst_std430_0>;

struct VertexIn_std430_0
{
    @align(4) pos_2 : PF3_std430_0,
    @align(4) normal_0 : u32,
    @align(4) albedo_0 : u32,
    @align(4) params_0 : u32,
    @align(4) uv_0 : u32,
    @align(4) wind_1 : u32,
};

@binding(0) @group(0) var<storage, read> vb_0 : array<VertexIn_std430_0>;

fn vector_x24init_0( p_0 : PF3_std430_0) -> vec3<f32>
{
    return vec3<f32>(p_0.x_0, p_0.y_0, p_0.z_0);
}

fn x2A_0( m_0 : mat4x4<f32>,  v_0 : vec4<f32>) -> vec4<f32>
{
    return (((m_0) * (v_0)));
}

fn shadow_clip_0( m_1 : mat4x4<f32>,  p_1 : vec3<f32>) -> vec4<f32>
{
    var q_0 : vec4<f32> = x2A_0(m_1, vec4<f32>(p_1, 1.0f));
    return vec4<f32>(q_0.xy * vec2<f32>(2.0f, -2.0f) + vec2<f32>(-1.0f, 1.0f), q_0.z, 1.0f);
}

struct SV_0
{
    @builtin(position) pos_3 : vec4<f32>,
    @location(0) uv_1 : vec2<f32>,
};

@vertex
fn rail_shadow_vs(@builtin(vertex_index) vid_0 : u32, @builtin(instance_index) iid_0 : u32) -> SV_0
{
    var o_0 : SV_0;
    var _S1 : mat4x4<f32> = mat4x4<f32>(f_0.shadow_0.data_1[i32(cas_0)].data_0[i32(0)][i32(0)], f_0.shadow_0.data_1[i32(cas_0)].data_0[i32(0)][i32(1)], f_0.shadow_0.data_1[i32(cas_0)].data_0[i32(0)][i32(2)], f_0.shadow_0.data_1[i32(cas_0)].data_0[i32(0)][i32(3)], f_0.shadow_0.data_1[i32(cas_0)].data_0[i32(1)][i32(0)], f_0.shadow_0.data_1[i32(cas_0)].data_0[i32(1)][i32(1)], f_0.shadow_0.data_1[i32(cas_0)].data_0[i32(1)][i32(2)], f_0.shadow_0.data_1[i32(cas_0)].data_0[i32(1)][i32(3)], f_0.shadow_0.data_1[i32(cas_0)].data_0[i32(2)][i32(0)], f_0.shadow_0.data_1[i32(cas_0)].data_0[i32(2)][i32(1)], f_0.shadow_0.data_1[i32(cas_0)].data_0[i32(2)][i32(2)], f_0.shadow_0.data_1[i32(cas_0)].data_0[i32(2)][i32(3)], f_0.shadow_0.data_1[i32(cas_0)].data_0[i32(3)][i32(0)], f_0.shadow_0.data_1[i32(cas_0)].data_0[i32(3)][i32(1)], f_0.shadow_0.data_1[i32(cas_0)].data_0[i32(3)][i32(2)], f_0.shadow_0.data_1[i32(cas_0)].data_0[i32(3)][i32(3)]);
    var _S2 : Inst_std430_0 = insts_0[iid_0];
    var _S3 : vec3<f32> = vector_x24init_0((_S2.pos_1));
    var _S4 : VertexIn_std430_0 = vb_0[vid_0];
    var _S5 : vec3<f32> = vector_x24init_0((_S4.pos_2));
    o_0.pos_3 = shadow_clip_0(_S1, _S3 + _S5);
    o_0.uv_1 = vec2<f32>(0.0f);
    return o_0;
}

