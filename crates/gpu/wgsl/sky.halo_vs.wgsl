@binding(4) @group(0) var<storage, read> list_0 : array<u32>;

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

@id(1) override NIGHT_0 : bool = false;

fn smooth_step_0( a_0 : f32,  b_0 : f32,  x_1 : f32) -> f32
{
    var t_0 : f32 = saturate((x_1 - a_0) / (b_0 - a_0));
    return t_0 * t_0 * (3.0f - 2.0f * t_0);
}

fn x2A_0( m_0 : mat4x4<f32>,  v_0 : vec4<f32>) -> vec4<f32>
{
    return (((m_0) * (v_0)));
}

struct HV_0
{
    @builtin(position) pos_2 : vec4<f32>,
    @interpolate(flat) @location(0) lp_0 : vec3<f32>,
    @interpolate(flat) @location(1) c_0 : vec3<f32>,
};

fn aurora_wave_0( _S1 : f32,  _S2 : f32) -> f32
{
    var _S3 : f32 = - _S1;
    return smooth_step_0(_S3, _S3 - 14.0f, _S2) * smooth_step_0(0.05000000074505806f, 0.30000001192092896f, f_0.air_0.w);
}

fn lamp_wave_0( _S4 : f32) -> f32
{
    return smooth_step_0(0.0f, 0.019999999552965164f, f_0.misc_0.x - _S4);
}

@vertex
fn halo_vs(@builtin(vertex_index) vid_0 : u32, @builtin(instance_index) iid_0 : u32) -> HV_0
{
    var _S5 : GpuHalo_std430_0 = l_0[list_0[iid_0]];
    var _S6 : vec3<f32> = vector_x24init_0((_S5.pos_0));
    var d_0 : vec3<f32> = _S6 - f_0.eye_0.xyz;
    var dist_0 : f32 = length(d_0);
    var o_0 : HV_0;
    o_0.lp_0 = _S6;
    var _S7 : bool;
    if(NIGHT_0)
    {
        _S7 = ((_S5.on_at_0) < -9.0f);
    }
    else
    {
        _S7 = false;
    }
    var on_0 : f32;
    if(_S7)
    {
        on_0 = aurora_wave_0(_S5.on_at_0, dist_0);
    }
    else
    {
        on_0 = lamp_wave_0(_S5.on_at_0);
    }
    var _S8 : vec3<f32> = vector_x24init_0((_S5.color_0));
    o_0.c_0 = _S8 * vec3<f32>(_S5.power_0) * vec3<f32>(on_0) * vec3<f32>(exp(-0.012000000104308128f * dist_0)) * vec3<f32>(0.0074999998323619366f) * vec3<f32>(0.17000000178813934f);
    if(NIGHT_0)
    {
        o_0.c_0 = o_0.c_0 * vec3<f32>(((1.0f + 150.0f * f_0.air_0.x) * exp(- f_0.air_0.x * 0.80000001192092896f * dist_0)));
    }
    var q_0 : vec2<f32> = vec2<f32>(f32((vid_0 & (u32(1)))), f32((vid_0 >> (u32(1))))) * vec2<f32>(2.0f) - vec2<f32>(1.0f);
    if((dist_0 < 11.25f))
    {
        o_0.pos_2 = vec4<f32>(q_0, f_0.fwd_0.w / 0.30000001192092896f, 1.0f);
        return o_0;
    }
    var w_0 : vec3<f32> = d_0 / vec3<f32>(dist_0);
    var r_0 : vec3<f32> = normalize(cross(w_0, vec3<f32>(0.0f, 1.0f, 0.0f)));
    var c_1 : vec4<f32> = x2A_0(mat4x4<f32>(f_0.view_proj_0.data_0[i32(0)][i32(0)], f_0.view_proj_0.data_0[i32(0)][i32(1)], f_0.view_proj_0.data_0[i32(0)][i32(2)], f_0.view_proj_0.data_0[i32(0)][i32(3)], f_0.view_proj_0.data_0[i32(1)][i32(0)], f_0.view_proj_0.data_0[i32(1)][i32(1)], f_0.view_proj_0.data_0[i32(1)][i32(2)], f_0.view_proj_0.data_0[i32(1)][i32(3)], f_0.view_proj_0.data_0[i32(2)][i32(0)], f_0.view_proj_0.data_0[i32(2)][i32(1)], f_0.view_proj_0.data_0[i32(2)][i32(2)], f_0.view_proj_0.data_0[i32(2)][i32(3)], f_0.view_proj_0.data_0[i32(3)][i32(0)], f_0.view_proj_0.data_0[i32(3)][i32(1)], f_0.view_proj_0.data_0[i32(3)][i32(2)], f_0.view_proj_0.data_0[i32(3)][i32(3)]), vec4<f32>(_S6 + (r_0 * vec3<f32>(q_0.x) + cross(r_0, w_0) * vec3<f32>(q_0.y)) * vec3<f32>((9.0f * dist_0 / sqrt(dist_0 * dist_0 - 81.0f))), 1.0f));
    c_1[i32(2)] = f_0.fwd_0.w;
    o_0.pos_2 = c_1;
    var zc_0 : f32 = dot(d_0, f_0.fwd_0.xyz) - 9.0f;
    if((zc_0 > 0.5f))
    {
        o_0.pos_2[i32(2)] = f_0.fwd_0.w / zc_0 * c_1.w;
    }
    else
    {
        o_0.pos_2[i32(2)] = c_1.w * 0.30000001192092896f;
    }
    return o_0;
}

