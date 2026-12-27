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
struct pixelOutput_0
{
    @location(0) output_0 : vec4<f32>,
};

struct pixelInput_0
{
    @location(0) ray_0 : vec3<f32>,
};

@fragment
fn ghost_glow_fs( _S1 : pixelInput_0, @builtin(position) pos_1 : vec4<f32>) -> pixelOutput_0
{
    var _S2 : vec3<i32> = vec3<i32>(vec2<i32>(pos_1.xy), i32(0));
    var depth_0 : f32 = (textureLoad((fetch2_0), ((_S2)).xy, ((_S2)).z)).x;
    if((depth_0 <= 0.0f))
    {
        discard;
    }
    var r_0 : f32 = saturate(1.0f - length(f_0.eye_0.xyz + _S1.ray_0 * vec3<f32>((depth_0 / dot(_S1.ray_0, f_0.fwd_0.xyz))) - k_0.foot_0.xyz) / 2.4000000953674316f);
    var _S3 : pixelOutput_0 = pixelOutput_0( vec4<f32>(k_0.tone_0.xyz * vec3<f32>((0.30000001192092896f * r_0 * r_0 * k_0.tone_0.w)), 0.0f) );
    return _S3;
}

