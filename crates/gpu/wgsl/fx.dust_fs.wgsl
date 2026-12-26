@binding(114) @group(0) var fetch2_0 : texture_2d<f32>;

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

struct Out_0
{
    @location(0) color_0 : vec4<f32>,
    @location(1) motion_0 : vec4<f32>,
};

struct pixelInput_0
{
    @location(0) uv_0 : vec2<f32>,
    @location(1) duv_0 : vec2<f32>,
    @location(2) z_0 : f32,
    @location(3) soft_0 : f32,
    @location(4) amb_0 : vec4<f32>,
    @location(5) ambdn_0 : vec3<f32>,
    @location(6) sun_0 : vec3<f32>,
    @location(7) wx_0 : vec3<f32>,
    @location(8) wy_0 : vec3<f32>,
    @location(9) haze_0 : vec3<f32>,
    @location(10) fog_0 : f32,
    @location(11) motion_1 : vec2<f32>,
    @location(12) erode_0 : f32,
    @location(13) low_0 : vec3<f32>,
};

struct Geo_0
{
     ld_0 : f32,
};

@fragment
fn dust_fs( _S1 : pixelInput_0, @builtin(position) pos_0 : vec4<f32>) -> Out_0
{
    var g_0 : Geo_0;
    var _S2 : vec3<i32> = vec3<i32>(vec2<i32>(pos_0.xy), i32(0));
    var _S3 : f32 = (textureLoad((fetch2_0), ((_S2)).xy, ((_S2)).z)).x;
    g_0.ld_0 = _S3;
    var a_1 : vec4<f32> = _Texture_sample_0(A_0, s_mip_0, _S1.uv_0);
    var n_0 : vec3<f32> = _Texture_sample_0(N_0, s_rep_mip_0, _S1.duv_0).xyz;
    var _S4 : f32 = a_1.w;
    var _S5 : f32 = n_0.z;
    var _S6 : f32 = _S1.erode_0 * 0.5498046875f;
    var d_0 : f32 = saturate((_S4 * (0.08001708984375f + 1.0498046875f * n_0.y + _S5) - _S6) / (1.0f - _S6));
    var ld_1 : f32;
    if((_S3 > 0.0f))
    {
        ld_1 = saturate((g_0.ld_0 - _S1.z_0) * _S1.soft_0 + 0.15000000596046448f);
    }
    else
    {
        ld_1 = 1.0f;
    }
    var al_0 : f32 = (1.0f - exp(- d_0 * 3.400390625f * _S1.amb_0.w)) * ld_1 * smooth_step_0(0.0f, 0.05999755859375f, _S4);
    if((al_0 < 0.0020008087158203125f))
    {
        discard;
    }
    var b_1 : vec3<f32> = _Texture_sample_0(B_0, s_mip_0, _S1.uv_0).xyz;
    var top_0 : f32 = a_1.y;
    var o_0 : Out_0;
    o_0.color_0 = vec4<f32>(mix(max(_S1.sun_0 * vec3<f32>((dot(a_1.xyz, _S1.wx_0) + dot(b_1, _S1.wy_0))) * vec3<f32>((0.7998046875f + 0.39990234375f * _S5)) + _S1.amb_0.xyz * vec3<f32>((0.35009765625f + 0.75f * top_0)) + _S1.ambdn_0 * vec3<f32>(b_1.y) * vec3<f32>(0.35009765625f), _S1.low_0 * vec3<f32>((0.7998046875f + 0.39990234375f * top_0))), _S1.haze_0, vec3<f32>(_S1.fog_0)) * vec3<f32>(al_0), al_0);
    o_0.motion_0 = vec4<f32>(_S1.motion_1 * vec2<f32>(al_0), 0.0f, al_0);
    return o_0;
}

