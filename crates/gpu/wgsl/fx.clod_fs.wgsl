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
    @location(0) q_0 : vec2<f32>,
    @location(1) nuv_0 : vec2<f32>,
    @location(2) lit_0 : vec3<f32>,
    @location(3) amb_0 : vec3<f32>,
    @location(4) light_0 : vec3<f32>,
    @location(5) k_0 : vec4<f32>,
    @location(6) motion_1 : vec2<f32>,
};

@fragment
fn clod_fs( _S1 : pixelInput_0, @builtin(position) pos_0 : vec4<f32>) -> Out_0
{
    var n_0 : vec4<f32> = _Texture_sample_0(N_0, s_rep_mip_0, _S1.nuv_0);
    var th_0 : f32 = atan2(_S1.q_0.y, _S1.q_0.x);
    var _S2 : f32 = _S1.k_0.x;
    var _S3 : f32 = n_0.y;
    var p_1 : vec2<f32> = _S1.q_0 * vec2<f32>((1.1201171875f / (1.0f - 0.1199951171875f * sin(2.0f * th_0 + _S2) - 0.04998779296875f * sin(3.0f * th_0 - _S2 * 3.0f) - 0.5f * (_S3 - 0.5f) - 0.300048828125f * (n_0.z - 0.5f) + 0.05999755859375f)));
    var r2_0 : f32 = dot(p_1, p_1);
    if((r2_0 > 1.0f))
    {
        discard;
    }
    var nn_0 : vec3<f32> = normalize(vec3<f32>(p_1 * vec2<f32>(0.89990234375f) + (n_0.xz - vec2<f32>(0.5f)) * vec2<f32>(1.099609375f), sqrt(1.0f - r2_0) + 0.1500244140625f));
    var a_1 : f32 = _S1.k_0.y * smooth_step_0(1.0f, 0.6201171875f, r2_0);
    var o_0 : Out_0;
    o_0.color_0 = vec4<f32>((_S1.lit_0 * vec3<f32>((saturate(dot(nn_0, _S1.light_0) * 0.85009765625f + 0.1500244140625f) + 0.35009765625f)) + _S1.amb_0 * vec3<f32>((0.6201171875f + 0.5f * saturate(nn_0.y * 0.5f + 0.5f))) * vec3<f32>((0.64990234375f + 0.5f * _S3))) * vec3<f32>(a_1), a_1);
    o_0.motion_0 = vec4<f32>(_S1.motion_1 * vec2<f32>(a_1), 0.0f, a_1);
    return o_0;
}

