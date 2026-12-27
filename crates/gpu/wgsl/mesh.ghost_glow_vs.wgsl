struct _MatrixStorage_float4x4std140_0
{
    @align(16) data_0 : array<vec4<f32>, i32(4)>,
};

struct _Array_std140_matrixx3Cfloatx2C4x2C4x3E56_0
{
    @align(16) data_1 : array<_MatrixStorage_float4x4std140_0, i32(56)>,
};

struct GhostU_std140_0
{
    @align(16) cur_0 : _Array_std140_matrixx3Cfloatx2C4x2C4x3E56_0,
    @align(16) prev_0 : _Array_std140_matrixx3Cfloatx2C4x2C4x3E56_0,
    @align(16) dye_0 : array<vec4<f32>, i32(32)>,
    @align(16) tone_0 : vec4<f32>,
    @align(16) foot_0 : vec4<f32>,
};

@binding(3) @group(0) var<uniform> k_0 : GhostU_std140_0;
struct _Array_std140_matrixx3Cfloatx2C4x2C4x3E3_0
{
    @align(16) data_2 : array<_MatrixStorage_float4x4std140_0, i32(3)>,
};

struct GpuLamp_std140_0
{
    @align(16) pos_0 : vec4<f32>,
    @align(16) color_0 : vec4<f32>,
};

struct _Array_std140_GpuLamp12_0
{
    @align(16) data_3 : array<GpuLamp_std140_0, i32(12)>,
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
fn x2A_0( m_0 : mat4x4<f32>,  v_0 : vec4<f32>) -> vec4<f32>
{
    return (((m_0) * (v_0)));
}

struct GlowV_0
{
    @builtin(position) pos_1 : vec4<f32>,
    @location(0) ray_0 : vec3<f32>,
};

@vertex
fn ghost_glow_vs(@builtin(vertex_index) vid_0 : u32) -> GlowV_0
{
    var q_0 : vec2<f32> = vec2<f32>(f32((vid_0 & (u32(1)))), f32((vid_0 >> (u32(1))))) * vec2<f32>(2.0f) - vec2<f32>(1.0f);
    var d_0 : vec3<f32> = k_0.foot_0.xyz - f_0.eye_0.xyz;
    var w_0 : vec3<f32> = k_0.foot_0.xyz - normalize(d_0) * vec3<f32>(min(2.4000000953674316f, length(d_0) * 0.5f)) + (f_0.right_0.xyz * vec3<f32>(q_0.x) + f_0.up_0.xyz * vec3<f32>(q_0.y)) * vec3<f32>(2.4000000953674316f);
    var o_0 : GlowV_0;
    o_0.ray_0 = w_0 - f_0.eye_0.xyz;
    o_0.pos_1 = x2A_0(mat4x4<f32>(f_0.view_proj_0.data_0[i32(0)][i32(0)], f_0.view_proj_0.data_0[i32(0)][i32(1)], f_0.view_proj_0.data_0[i32(0)][i32(2)], f_0.view_proj_0.data_0[i32(0)][i32(3)], f_0.view_proj_0.data_0[i32(1)][i32(0)], f_0.view_proj_0.data_0[i32(1)][i32(1)], f_0.view_proj_0.data_0[i32(1)][i32(2)], f_0.view_proj_0.data_0[i32(1)][i32(3)], f_0.view_proj_0.data_0[i32(2)][i32(0)], f_0.view_proj_0.data_0[i32(2)][i32(1)], f_0.view_proj_0.data_0[i32(2)][i32(2)], f_0.view_proj_0.data_0[i32(2)][i32(3)], f_0.view_proj_0.data_0[i32(3)][i32(0)], f_0.view_proj_0.data_0[i32(3)][i32(1)], f_0.view_proj_0.data_0[i32(3)][i32(2)], f_0.view_proj_0.data_0[i32(3)][i32(3)]), vec4<f32>(w_0, 1.0f));
    return o_0;
}

