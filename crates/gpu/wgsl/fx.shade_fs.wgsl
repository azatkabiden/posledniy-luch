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
struct FxU_std140_0
{
    @align(16) hmap_0 : vec4<f32>,
    @align(16) hsize_0 : vec4<i32>,
    @align(16) horizon_1 : vec4<f32>,
    @align(16) grid_prev_0 : vec4<f32>,
    @align(16) grid_cur_0 : vec4<f32>,
    @align(16) wind_1 : vec4<f32>,
    @align(16) drift_0 : vec4<f32>,
    @align(16) drift_prev_0 : vec4<f32>,
    @align(16) ground_0 : vec4<f32>,
    @align(16) board0_0 : vec4<f32>,
    @align(16) board1_0 : vec4<f32>,
};

@binding(67) @group(0) var<uniform> u_0 : FxU_std140_0;
@binding(83) @group(0) var sh_0 : texture_2d<f32>;

@binding(4) @group(1) var s_cl0_0 : sampler;

fn _Texture_sample_0( this_0 : texture_2d<f32>,  s_0 : sampler,  p_0 : vec2<f32>) -> vec4<f32>
{
    return (textureSample((this_0), (s_0), (p_0)));
}

struct Out_0
{
    @location(0) color_1 : vec4<f32>,
    @location(1) motion_0 : vec4<f32>,
};

struct pixelInput_0
{
    @location(0) ray_0 : vec3<f32>,
    @location(1) ew_0 : vec2<f32>,
    @location(2) z_0 : f32,
    @location(3) a_0 : f32,
};

struct Geo_0
{
     ld_0 : f32,
};

@fragment
fn shade_fs( _S1 : pixelInput_0, @builtin(position) pos_1 : vec4<f32>) -> Out_0
{
    var g_0 : Geo_0;
    var _S2 : vec3<i32> = vec3<i32>(vec2<i32>(pos_1.xy), i32(0));
    var _S3 : f32 = (textureLoad((fetch2_0), ((_S2)).xy, ((_S2)).z)).x;
    g_0.ld_0 = _S3;
    var o_0 : Out_0;
    var _S4 : vec4<f32> = vec4<f32>(0.0f);
    o_0.color_1 = _S4;
    o_0.motion_0 = _S4;
    var _S5 : bool;
    if((_S3 <= 0.0f))
    {
        _S5 = true;
    }
    else
    {
        _S5 = ((abs(g_0.ld_0 - _S1.z_0)) > (0.5f + 0.059999998658895493f * _S1.z_0));
    }
    if(_S5)
    {
        return o_0;
    }
    var a_1 : f32 = max(_Texture_sample_0(sh_0, s_cl0_0, (f_0.eye_0.xz + _S1.ray_0.xz * vec2<f32>((g_0.ld_0 / _S1.z_0)) - u_0.grid_cur_0.xz) / vec2<f32>((64.0f * u_0.grid_cur_0.w))).x - 0.059999998658895493f, 0.0f) * _S1.a_0 * 0.52999997138977051f;
    o_0.color_1 = vec4<f32>(f_0.amb_up_0.xyz * vec3<f32>(0.55000001192092896f) * vec3<f32>(a_1), a_1);
    return o_0;
}

