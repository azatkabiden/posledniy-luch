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

@binding(65) @group(0) var<uniform> f_0 : Frame_std140_0;
struct _Array_std140_matrixx3Cfloatx2C4x2C4x3E56_0
{
    @align(16) data_3 : array<_MatrixStorage_float4x4std140_0, i32(56)>,
};

struct GhostU_std140_0
{
    @align(16) cur_0 : _Array_std140_matrixx3Cfloatx2C4x2C4x3E56_0,
    @align(16) prev_0 : _Array_std140_matrixx3Cfloatx2C4x2C4x3E56_0,
    @align(16) dye_0 : array<vec4<f32>, i32(32)>,
    @align(16) tone_0 : vec4<f32>,
    @align(16) foot_0 : vec4<f32>,
};

@binding(67) @group(0) var<uniform> k_0 : GhostU_std140_0;
fn smooth_step_0( a_0 : f32,  b_0 : f32,  x_0 : f32) -> f32
{
    var t_0 : f32 = saturate((x_0 - a_0) / (b_0 - a_0));
    return t_0 * t_0 * (3.0f - 2.0f * t_0);
}

struct GhostOut_0
{
    @location(0) color_1 : vec4<f32>,
    @location(1) motion_0 : vec2<f32>,
};

struct pixelInput_0
{
    @location(0) cur_1 : vec4<f32>,
    @location(1) prev_1 : vec4<f32>,
    @location(2) w_0 : vec3<f32>,
    @location(3) n_0 : vec3<f32>,
    @location(4) tint_0 : vec3<f32>,
};

fn fog_amount_0( _S1 : vec3<f32>,  _S2 : f32) -> f32
{
    var _S3 : f32 = max(_S1.y * _S2 * 0.002099999925121665f, -1.8999999761581421f);
    var g_0 : f32;
    if(((abs(_S3)) > 0.0010000000474974513f))
    {
        g_0 = (1.0f - exp(- _S3)) / _S3;
    }
    else
    {
        g_0 = 1.0f - 0.5f * _S3;
    }
    return 1.0f - exp(- f_0.fog_0.w * _S2 * g_0);
}

fn motion_px_0( _S4 : vec4<f32>,  _S5 : vec4<f32>) -> vec2<f32>
{
    return (_S5.xy / vec2<f32>(_S5.w) - _S4.xy / vec2<f32>(_S4.w)) * vec2<f32>(0.5f, -0.5f) * f_0.viewport_0.xy;
}

@fragment
fn ghost_fs( _S6 : pixelInput_0, @builtin(position) pos_1 : vec4<f32>) -> GhostOut_0
{
    var ev_0 : vec3<f32> = _S6.w_0 - f_0.eye_0.xyz;
    var t_1 : f32 = length(ev_0);
    var _S7 : vec3<f32> = vec3<f32>(t_1);
    var edge_0 : f32 = smooth_step_0(0.0f, 0.75f, 1.0f - abs(dot(normalize(_S6.n_0), ev_0 / _S7)));
    var o_0 : GhostOut_0;
    o_0.color_1 = vec4<f32>(k_0.tone_0.xyz * (vec3<f32>(0.75f) + vec3<f32>(0.5f) * sqrt(_S6.tint_0)) * vec3<f32>((0.60000002384185791f + 0.55000001192092896f * edge_0)), (mix(0.23999999463558197f, 0.5f, k_0.foot_0.w) + mix(0.68000000715255737f, 0.46000000834465027f, k_0.foot_0.w) * edge_0) * k_0.tone_0.w * (1.0f - fog_amount_0(ev_0 / _S7, t_1)));
    o_0.motion_0 = motion_px_0(_S6.cur_1, _S6.prev_1);
    return o_0;
}

