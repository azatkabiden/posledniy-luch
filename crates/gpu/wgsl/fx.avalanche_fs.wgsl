@binding(80) @group(0) var A_0 : texture_2d<f32>;

@binding(7) @group(1) var s_mip_0 : sampler;

@binding(82) @group(0) var N_0 : texture_2d<f32>;

@binding(8) @group(1) var s_rep_mip_0 : sampler;

@binding(81) @group(0) var B_0 : texture_2d<f32>;

fn _Texture_sample_0( this_0 : texture_2d<f32>,  s_0 : sampler,  p_0 : vec2<f32>) -> vec4<f32>
{
    return (textureSample((this_0), (s_0), (p_0)));
}

fn smooth_step_0( a_0 : f32,  b_0 : f32,  x_0 : f32) -> f32
{
    var t_0 : f32 = saturate((x_0 - a_0) / (b_0 - a_0));
    return t_0 * t_0 * (3.0f - 2.0f * t_0);
}

struct AvOut_0
{
    @location(0) color_0 : vec4<f32>,
    @location(1) depth_0 : vec4<f32>,
};

struct pixelInput_0
{
    @location(0) uv_0 : vec2<f32>,
    @location(1) duv_0 : vec2<f32>,
    @location(2) duv2_0 : vec2<f32>,
    @location(3) z_0 : f32,
    @location(4) amb_0 : vec4<f32>,
    @location(5) ambdn_0 : vec3<f32>,
    @location(6) sun_0 : vec3<f32>,
    @location(7) wx_0 : vec3<f32>,
    @location(8) wy_0 : vec3<f32>,
    @location(9) haze_0 : vec3<f32>,
    @location(10) fog_0 : f32,
    @location(11) erode_0 : f32,
};

@fragment
fn avalanche_fs( _S1 : pixelInput_0, @builtin(position) pos_0 : vec4<f32>) -> AvOut_0
{
    var a_1 : vec4<f32> = _Texture_sample_0(A_0, s_mip_0, _S1.uv_0);
    var _S2 : f32 = a_1.w;
    var _S3 : f32 = _Texture_sample_0(N_0, s_rep_mip_0, _S1.duv_0).y;
    var _S4 : f32 = _Texture_sample_0(N_0, s_rep_mip_0, _S1.duv2_0).z;
    var _S5 : f32 = _S1.erode_0 * 0.52001953125f;
    var al_0 : f32 = (1.0f - exp(- saturate((_S2 * (0.449951171875f + 0.85009765625f * _S3 + 0.5498046875f * _S4) - _S5) / (1.0f - _S5)) * 6.5f)) * _S1.amb_0.w * smooth_step_0(0.0f, 0.08001708984375f, _S2);
    if((al_0 < 0.004001617431640625f))
    {
        discard;
    }
    var b_1 : vec3<f32> = _Texture_sample_0(B_0, s_mip_0, _S1.uv_0).xyz;
    var o_0 : AvOut_0;
    o_0.color_0 = vec4<f32>(mix((_S1.sun_0 * vec3<f32>((dot(a_1.xyz, _S1.wx_0) + dot(b_1, _S1.wy_0))) * vec3<f32>(1.5f) + _S1.amb_0.xyz * vec3<f32>((0.39990234375f + 0.7998046875f * a_1.y))) * mix(vec3<f32>(0.419921875f, 0.5f, 0.68017578125f), vec3<f32>(1.0f), vec3<f32>((smooth_step_0(0.280029296875f, 0.72021484375f, _S3 * 0.60009765625f + _S4 * 0.5f) * smooth_step_0(0.0f, 0.75f, _S2)))) + _S1.ambdn_0 * vec3<f32>(b_1.y) * vec3<f32>(0.419921875f), _S1.haze_0, vec3<f32>(_S1.fog_0)) * vec3<f32>(al_0), al_0);
    o_0.depth_0 = vec4<f32>(_S1.z_0 * al_0, 0.0f, 0.0f, al_0);
    return o_0;
}

