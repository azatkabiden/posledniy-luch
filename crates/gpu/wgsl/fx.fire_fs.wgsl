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
    @location(4) kind_0 : f32,
};

struct Geo_0
{
     ld_0 : f32,
};

@fragment
fn fire_fs( _S1 : pixelInput_0, @builtin(position) pos_0 : vec4<f32>) -> Out_0
{
    var g_0 : Geo_0;
    var _S2 : vec3<i32> = vec3<i32>(vec2<i32>(pos_0.xy), i32(0));
    var _S3 : f32 = (textureLoad((fetch2_0), ((_S2)).xy, ((_S2)).z)).x;
    g_0.ld_0 = _S3;
    var o_0 : Out_0;
    o_0.motion_0 = vec4<f32>(0.0f);
    var soft_0 : f32;
    if((_S3 > 0.0f))
    {
        soft_0 = saturate((g_0.ld_0 - _S1.z_0) * 3.0f + 0.5f);
    }
    else
    {
        soft_0 = 1.0f;
    }
    if(((_S1.kind_0) < 0.5f))
    {
        var s_1 : f32 = saturate(1.0f - dot(_S1.uv_0, _S1.uv_0));
        var s_2 : f32 = s_1 * s_1 * s_1 * 0.35009765625f + pow(s_1, 14.0f) * 0.64990234375f;
        var s_3 : f32;
        if(((g_0.ld_0) > 0.0f))
        {
            s_3 = s_2 * saturate((g_0.ld_0 - _S1.z_0) * 0.5f + 0.80000001192092896f);
        }
        else
        {
            s_3 = s_2;
        }
        o_0.color_0 = vec4<f32>(_S1.c_0.xyz * vec3<f32>(s_3), 0.0f);
        return o_0;
    }
    var h_0 : f32 = _S1.uv_0.y;
    var n2_0 : vec4<f32> = _Texture_sample_0(N_0, s_rep_mip_0, _S1.nuv_0 * vec2<f32>(2.2999999523162842f, 1.6000000238418579f) + vec2<f32>(0.37000000476837158f, 0.0f));
    var d_0 : f32 = saturate((1.0f - abs(_S1.uv_0.x + ((_Texture_sample_0(N_0, s_rep_mip_0, _S1.nuv_0).x - 0.5f) * 1.900390625f + (n2_0.y - 0.5f) * 0.7998046875f) * smooth_step_0(0.0f, 0.60009765625f, h_0)) / max(1.5498046875f * pow(h_0 + 0.029998779296875f, 0.3798828125f) * pow(max(1.0f - h_0, 0.0f), 0.9501953125f), 0.0200042724609375f)) * 1.150390625f - (n2_0.x - 0.300048828125f) * (0.39990234375f + 1.2998046875f * h_0)) * smooth_step_0(0.0f, 0.07000732421875f, h_0) * soft_0;
    if((d_0 < 0.01000213623046875f))
    {
        discard;
    }
    var t_1 : f32 = d_0 * (1.150390625f - 0.5498046875f * h_0);
    var a_1 : f32 = smooth_step_0(0.0f, 0.35009765625f, d_0);
    var _S4 : f32 = a_1 * 0.60009765625f;
    o_0.color_0 = vec4<f32>((vec3<f32>(1.5498046875f, 0.300048828125f, 0.024993896484375f) * vec3<f32>(smooth_step_0(0.0200042724609375f, 0.39990234375f, t_1)) + vec3<f32>(1.7001953125f, 0.9501953125f, 0.1400146484375f) * vec3<f32>(smooth_step_0(0.35009765625f, 1.0f, t_1))) * vec3<f32>(a_1) * vec3<f32>(_S1.c_0.x), _S4);
    o_0.motion_0 = vec4<f32>(0.0f, 0.0f, 0.0f, _S4);
    return o_0;
}

