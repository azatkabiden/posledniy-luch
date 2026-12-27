struct PF3_std430_0
{
    @align(4) x_0 : f32,
    @align(4) y_0 : f32,
    @align(4) z_0 : f32,
};

struct GpuHalo_std430_0
{
    @align(4) pos_0 : PF3_std430_0,
    @align(4) on_at_0 : f32,
    @align(4) color_0 : PF3_std430_0,
    @align(4) power_0 : f32,
};

@binding(3) @group(0) var<storage, read> l_0 : array<GpuHalo_std430_0>;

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
    @align(16) pos_1 : vec4<f32>,
    @align(16) color_1 : vec4<f32>,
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
fn vector_x24init_0( p_0 : PF3_std430_0) -> vec3<f32>
{
    return vec3<f32>(p_0.x_0, p_0.y_0, p_0.z_0);
}

fn x2A_0( m_0 : mat4x4<f32>,  v_0 : vec4<f32>) -> vec4<f32>
{
    return (((m_0) * (v_0)));
}

struct OV_0
{
    @builtin(position) pos_2 : vec4<f32>,
    @location(0) q_0 : vec2<f32>,
    @interpolate(flat) @location(1) c_0 : vec3<f32>,
    @interpolate(flat) @location(2) k_0 : vec2<f32>,
    @interpolate(flat) @location(3) z_1 : f32,
};

@vertex
fn orb_vs(@builtin(vertex_index) vid_0 : u32, @builtin(instance_index) iid_0 : u32) -> OV_0
{
    var _S1 : GpuHalo_std430_0 = l_0[iid_0];
    var _S2 : vec3<f32> = vector_x24init_0((_S1.pos_0));
    var d_0 : vec3<f32> = _S2 - f_0.eye_0.xyz;
    var dist_0 : f32 = length(d_0);
    var px_0 : f32 = dist_0 * 2.0f * f_0.up_0.w * f_0.viewport_0.w;
    var r_0 : f32 = max(1.1499999761581421f, 7.0f * px_0) * (1.0f + 1.6000000238418579f * (1.0f - _S1.power_0));
    var q_1 : vec2<f32> = vec2<f32>(f32((vid_0 & (u32(1)))), f32((vid_0 >> (u32(1))))) * vec2<f32>(2.0f) - vec2<f32>(1.0f);
    var o_0 : OV_0;
    o_0.q_0 = q_1;
    var _S3 : vec3<f32> = vector_x24init_0((_S1.color_0));
    o_0.c_0 = _S3 * vec3<f32>(_S1.power_0) * vec3<f32>(exp(- dist_0 * 0.0040000001899898052f));
    o_0.k_0 = vec2<f32>(_S1.on_at_0 + f_0.eye_0.w * 0.69999998807907104f, max(0.045000001788139343f, 1.2999999523162842f * px_0) / r_0);
    o_0.pos_2 = x2A_0(mat4x4<f32>(f_0.view_proj_0.data_0[i32(0)][i32(0)], f_0.view_proj_0.data_0[i32(0)][i32(1)], f_0.view_proj_0.data_0[i32(0)][i32(2)], f_0.view_proj_0.data_0[i32(0)][i32(3)], f_0.view_proj_0.data_0[i32(1)][i32(0)], f_0.view_proj_0.data_0[i32(1)][i32(1)], f_0.view_proj_0.data_0[i32(1)][i32(2)], f_0.view_proj_0.data_0[i32(1)][i32(3)], f_0.view_proj_0.data_0[i32(2)][i32(0)], f_0.view_proj_0.data_0[i32(2)][i32(1)], f_0.view_proj_0.data_0[i32(2)][i32(2)], f_0.view_proj_0.data_0[i32(2)][i32(3)], f_0.view_proj_0.data_0[i32(3)][i32(0)], f_0.view_proj_0.data_0[i32(3)][i32(1)], f_0.view_proj_0.data_0[i32(3)][i32(2)], f_0.view_proj_0.data_0[i32(3)][i32(3)]), vec4<f32>(_S2 + (f_0.right_0.xyz * vec3<f32>(q_1.x) + f_0.up_0.xyz * vec3<f32>(q_1.y)) * vec3<f32>(r_0), 1.0f));
    o_0.z_1 = dot(d_0, f_0.fwd_0.xyz);
    return o_0;
}

