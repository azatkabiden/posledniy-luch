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
    @location(1) c_0 : vec4<f32>,
    @location(2) asp_0 : f32,
    @location(3) shape_0 : vec4<f32>,
    @location(4) light_0 : vec3<f32>,
};

@fragment
fn grain_fs( _S1 : pixelInput_0, @builtin(position) pos_0 : vec4<f32>) -> Out_0
{
    var _S2 : f32 = _S1.q_0.x;
    var _S3 : f32 = max(abs(_S2) - (_S1.asp_0 - 1.0f), 0.0f) * f32((i32(sign((_S2)))));
    var _S4 : f32 = _S1.q_0.y;
    var p_0 : vec2<f32> = vec2<f32>(_S3, _S4);
    var r_0 : f32 = length(p_0);
    var c_1 : vec3<f32> = _S1.c_0.xyz;
    var _S5 : f32 = _S1.shape_0.y;
    var r_1 : f32;
    var c_2 : vec3<f32>;
    if((_S5 > 0.0200042724609375f))
    {
        var th_0 : f32 = atan2(_S4, _S3);
        var ph_0 : f32 = _S1.shape_0.x;
        var r_2 : f32 = r_0 / (1.0f - _S5 * (0.25999999046325684f + 0.15000000596046448f * sin(2.0f * th_0 + ph_0) + 0.10999999940395355f * sin(3.0f * th_0 - ph_0 * 2.7000000476837158f) + 0.070000000298023224f * sin(7.0f * th_0 + ph_0 * 5.0f)));
        var c_3 : vec3<f32> = c_1 * vec3<f32>(mix(1.0f, 0.419921875f + saturate((dot(vec3<f32>(p_0, sqrt(max(1.0f - r_2 * r_2, 0.0f))), _S1.light_0) + 0.219970703125f * (sin(_S3 * 5.0f + ph_0 * 3.0f) * sin(_S4 * 6.0f - ph_0))) * 0.6201171875f + 0.449951171875f), _S1.shape_0.w));
        r_1 = r_2;
        c_2 = c_3;
    }
    else
    {
        r_1 = r_0;
        c_2 = c_1;
    }
    var a_1 : f32 = _S1.c_0.w * (1.0f - smooth_step_0(0.44999998807907104f - 0.44999998807907104f * _S1.shape_0.z, 1.0f, r_1));
    var o_0 : Out_0;
    o_0.color_0 = vec4<f32>(c_2 * vec3<f32>(a_1), a_1);
    o_0.motion_0 = vec4<f32>(20000.0f, 20000.0f, 0.0f, 1.0f);
    return o_0;
}

