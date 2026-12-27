@binding(4) @group(0) var<storage, read> list_0 : array<u32>;

struct PF3_std430_0
{
    @align(4) x_0 : f32,
    @align(4) y_0 : f32,
    @align(4) z_0 : f32,
};

struct Bulb_std430_0
{
    @align(4) pos_0 : PF3_std430_0,
    @align(4) on_at_0 : f32,
    @align(4) color_0 : PF3_std430_0,
    @align(4) phase_0 : f32,
};

@binding(3) @group(0) var<storage, read> bulbs_0 : array<Bulb_std430_0>;

struct VertexIn_std430_0
{
    @align(4) pos_1 : PF3_std430_0,
    @align(4) normal_0 : u32,
    @align(4) albedo_0 : u32,
    @align(4) params_0 : u32,
    @align(4) uv_0 : u32,
    @align(4) wind_0 : u32,
};

@binding(0) @group(0) var<storage, read> vb_0 : array<VertexIn_std430_0>;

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
    @align(16) pos_2 : vec4<f32>,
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
    @align(16) wind_1 : vec4<f32>,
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

fn smooth_step_0( a_0 : f32,  b_0 : f32,  x_1 : f32) -> f32
{
    var t_0 : f32 = saturate((x_1 - a_0) / (b_0 - a_0));
    return t_0 * t_0 * (3.0f - 2.0f * t_0);
}

fn u8_0( w_0 : u32,  i_0 : i32) -> u32
{
    return (((w_0 >> ((u32(i_0) * u32(8))))) & (u32(255)));
}

fn x2A_0( m_0 : mat4x4<f32>,  v_0 : vec4<f32>) -> vec4<f32>
{
    return (((m_0) * (v_0)));
}

struct LV_0
{
    @builtin(position) pos_3 : vec4<f32>,
    @location(0) c_0 : vec3<f32>,
    @location(1) cur_0 : vec4<f32>,
    @location(2) prev_0 : vec4<f32>,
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
fn bulb_vs(@builtin(vertex_index) vid_0 : u32, @builtin(instance_index) iid_0 : u32) -> LV_0
{
    var _S5 : Bulb_std430_0 = bulbs_0[list_0[iid_0]];
    var _S6 : vec3<f32> = vector_x24init_0((_S5.pos_0));
    var _S7 : VertexIn_std430_0 = vb_0[vid_0];
    var _S8 : vec3<f32> = vector_x24init_0((_S7.pos_1));
    var dist_0 : f32 = distance(_S6, f_0.eye_0.xyz);
    var _S9 : f32 = max(1.0f, 0.85000002384185791f * (dist_0 * 2.0f * f_0.up_0.w * f_0.viewport_0.w) / 0.039999999105930328f);
    var w_1 : vec3<f32> = _S6 + _S8 * vec3<f32>(_S9);
    var o_0 : LV_0;
    var _S10 : f32 = _S5.on_at_0;
    var on_0 : f32;
    if(((_S5.on_at_0) < -9.0f))
    {
        on_0 = aurora_wave_0(_S10, dist_0);
    }
    else
    {
        on_0 = lamp_wave_0(_S10);
    }
    var v_1 : VertexIn_std430_0 = vb_0[vid_0];
    var al_0 : vec3<f32> = vec3<f32>(vec3<u32>(u8_0(v_1.albedo_0, i32(0)), u8_0(v_1.albedo_0, i32(1)), u8_0(v_1.albedo_0, i32(2)))) / vec3<f32>(255.0f);
    var al_1 : vec3<f32> = al_0 * al_0;
    var tw_0 : f32 = 1.0f + 0.05000000074505806f * sin(f_0.eye_0.w * 2.2999999523162842f + _S5.phase_0 * 40.0f);
    var _S11 : vec3<f32>;
    if(((f32(u8_0(v_1.params_0, i32(1))) / 255.0f) > 0.0099999997764825821f))
    {
        const _S12 : vec3<f32> = vec3<f32>(0.05000000074505806f, 0.035000000149011612f, 0.02500000037252903f);
        var _S13 : vec3<f32> = vector_x24init_0((_S5.color_0));
        _S11 = mix(_S12, _S13 * vec3<f32>(9.0f) * vec3<f32>(tw_0) / vec3<f32>(min(_S9 * _S9, 9.0f)), vec3<f32>(on_0));
    }
    else
    {
        _S11 = al_1 * vec3<f32>(0.20000000298023224f);
    }
    o_0.c_0 = _S11;
    var _S14 : vec4<f32> = vec4<f32>(w_1, 1.0f);
    o_0.pos_3 = x2A_0(mat4x4<f32>(f_0.view_proj_0.data_0[i32(0)][i32(0)], f_0.view_proj_0.data_0[i32(0)][i32(1)], f_0.view_proj_0.data_0[i32(0)][i32(2)], f_0.view_proj_0.data_0[i32(0)][i32(3)], f_0.view_proj_0.data_0[i32(1)][i32(0)], f_0.view_proj_0.data_0[i32(1)][i32(1)], f_0.view_proj_0.data_0[i32(1)][i32(2)], f_0.view_proj_0.data_0[i32(1)][i32(3)], f_0.view_proj_0.data_0[i32(2)][i32(0)], f_0.view_proj_0.data_0[i32(2)][i32(1)], f_0.view_proj_0.data_0[i32(2)][i32(2)], f_0.view_proj_0.data_0[i32(2)][i32(3)], f_0.view_proj_0.data_0[i32(3)][i32(0)], f_0.view_proj_0.data_0[i32(3)][i32(1)], f_0.view_proj_0.data_0[i32(3)][i32(2)], f_0.view_proj_0.data_0[i32(3)][i32(3)]), _S14);
    o_0.cur_0 = x2A_0(mat4x4<f32>(f_0.view_proj_nj_0.data_0[i32(0)][i32(0)], f_0.view_proj_nj_0.data_0[i32(0)][i32(1)], f_0.view_proj_nj_0.data_0[i32(0)][i32(2)], f_0.view_proj_nj_0.data_0[i32(0)][i32(3)], f_0.view_proj_nj_0.data_0[i32(1)][i32(0)], f_0.view_proj_nj_0.data_0[i32(1)][i32(1)], f_0.view_proj_nj_0.data_0[i32(1)][i32(2)], f_0.view_proj_nj_0.data_0[i32(1)][i32(3)], f_0.view_proj_nj_0.data_0[i32(2)][i32(0)], f_0.view_proj_nj_0.data_0[i32(2)][i32(1)], f_0.view_proj_nj_0.data_0[i32(2)][i32(2)], f_0.view_proj_nj_0.data_0[i32(2)][i32(3)], f_0.view_proj_nj_0.data_0[i32(3)][i32(0)], f_0.view_proj_nj_0.data_0[i32(3)][i32(1)], f_0.view_proj_nj_0.data_0[i32(3)][i32(2)], f_0.view_proj_nj_0.data_0[i32(3)][i32(3)]), _S14);
    o_0.prev_0 = x2A_0(mat4x4<f32>(f_0.prev_view_proj_nj_0.data_0[i32(0)][i32(0)], f_0.prev_view_proj_nj_0.data_0[i32(0)][i32(1)], f_0.prev_view_proj_nj_0.data_0[i32(0)][i32(2)], f_0.prev_view_proj_nj_0.data_0[i32(0)][i32(3)], f_0.prev_view_proj_nj_0.data_0[i32(1)][i32(0)], f_0.prev_view_proj_nj_0.data_0[i32(1)][i32(1)], f_0.prev_view_proj_nj_0.data_0[i32(1)][i32(2)], f_0.prev_view_proj_nj_0.data_0[i32(1)][i32(3)], f_0.prev_view_proj_nj_0.data_0[i32(2)][i32(0)], f_0.prev_view_proj_nj_0.data_0[i32(2)][i32(1)], f_0.prev_view_proj_nj_0.data_0[i32(2)][i32(2)], f_0.prev_view_proj_nj_0.data_0[i32(2)][i32(3)], f_0.prev_view_proj_nj_0.data_0[i32(3)][i32(0)], f_0.prev_view_proj_nj_0.data_0[i32(3)][i32(1)], f_0.prev_view_proj_nj_0.data_0[i32(3)][i32(2)], f_0.prev_view_proj_nj_0.data_0[i32(3)][i32(3)]), _S14);
    return o_0;
}

