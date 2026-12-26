@binding(114) @group(0) var fetch2_0 : texture_2d<f32>;

@binding(82) @group(0) var N_0 : texture_2d<f32>;

@binding(8) @group(1) var s_rep_mip_0 : sampler;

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
    @location(1) nuv_0 : vec2<f32>,
    @location(2) z_0 : f32,
    @location(3) c_0 : vec4<f32>,
    @location(4) motion_1 : vec2<f32>,
};

struct Geo_0
{
     ld_0 : f32,
};

@fragment
fn ribbon_fs( _S1 : pixelInput_0, @builtin(position) pos_0 : vec4<f32>) -> Out_0
{
    var g_0 : Geo_0;
    var _S2 : vec3<i32> = vec3<i32>(vec2<i32>(pos_0.xy), i32(0));
    var _S3 : f32 = (textureLoad((fetch2_0), ((_S2)).xy, ((_S2)).z)).x;
    g_0.ld_0 = _S3;
    var n_0 : vec4<f32> = _Texture_sample_0(N_0, s_rep_mip_0, _S1.nuv_0);
    var y_0 : f32 = _S1.uv_0.y * 0.5f + 0.5f;
    var _S4 : f32 = _S1.uv_0.x;
    var _S5 : f32 = 1.0f - y_0;
    var a_1 : f32 = (1.0f - _S4 * _S4) * smooth_step_0(0.0f, 0.25f, y_0) * _S5 * _S5 * 2.19921875f * smooth_step_0(0.3798828125f, 0.85009765625f, n_0.x * 0.5498046875f + n_0.y * 0.5f + n_0.w * 0.1800537109375f) * _S1.c_0.w;
    var _S6 : f32;
    if((_S3 > 0.0f))
    {
        _S6 = saturate((g_0.ld_0 - _S1.z_0) * 1.6000000238418579f + 0.25f);
    }
    else
    {
        _S6 = 1.0f;
    }
    var a_2 : f32 = a_1 * _S6;
    if((a_2 < 0.0030002593994140625f))
    {
        discard;
    }
    var o_0 : Out_0;
    o_0.color_0 = vec4<f32>(_S1.c_0.xyz * vec3<f32>(a_2), a_2);
    o_0.motion_0 = vec4<f32>(_S1.motion_1 * vec2<f32>(a_2), 0.0f, a_2);
    return o_0;
}

