@binding(114) @group(0) var fetch2_0 : texture_2d<f32>;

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
fn sq_0( x_0 : f32) -> f32
{
    return x_0 * x_0;
}

struct pixelOutput_0
{
    @location(0) output_0 : vec4<f32>,
};

struct pixelInput_0
{
    @interpolate(flat) @location(0) lp_0 : vec3<f32>,
    @interpolate(flat) @location(1) c_0 : vec3<f32>,
};

fn view_ray_0( _S1 : vec2<f32>) -> vec3<f32>
{
    var q_0 : vec2<f32> = (_S1 - f_0.jitter_0.xy) * f_0.viewport_0.zw * vec2<f32>(2.0f) - vec2<f32>(1.0f);
    return normalize(f_0.fwd_0.xyz + f_0.right_0.xyz * vec3<f32>((q_0.x * f_0.right_0.w)) - f_0.up_0.xyz * vec3<f32>((q_0.y * f_0.up_0.w)));
}

@fragment
fn halo_fs( _S2 : pixelInput_0, @builtin(position) pos_1 : vec4<f32>) -> pixelOutput_0
{
    var _S3 : vec2<f32> = pos_1.xy;
    var _S4 : vec3<i32> = vec3<i32>(vec2<i32>(_S3), i32(0));
    var depth_0 : f32 = (textureLoad((fetch2_0), ((_S4)).xy, ((_S4)).z)).x;
    var _S5 : vec3<f32> = view_ray_0(_S3);
    var q_1 : vec3<f32> = f_0.eye_0.xyz - _S2.lp_0;
    var b_0 : f32 = dot(_S5, q_1);
    var r2_0 : f32 = dot(q_1, q_1) - b_0 * b_0;
    if((r2_0 >= 81.0f))
    {
        discard;
    }
    var T_0 : f32;
    if((depth_0 > 0.0f))
    {
        T_0 = depth_0 / dot(_S5, f_0.fwd_0.xyz);
    }
    else
    {
        T_0 = 300.0f;
    }
    var si_0 : f32 = inverseSqrt(max(r2_0, 0.0015999999595806003f));
    var _S6 : pixelOutput_0 = pixelOutput_0( vec4<f32>(_S2.c_0 * vec3<f32>(si_0) * vec3<f32>(max(atan((T_0 + b_0) * si_0) - atan(b_0 * si_0), 0.0f)) * vec3<f32>(sq_0(1.0f - r2_0 / 81.0f)), 0.0f) );
    return _S6;
}

