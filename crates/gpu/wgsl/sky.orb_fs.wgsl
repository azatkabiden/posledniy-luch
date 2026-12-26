@binding(114) @group(0) var fetch2_0 : texture_2d<f32>;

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
    @location(0) q_0 : vec2<f32>,
    @interpolate(flat) @location(1) c_0 : vec3<f32>,
    @interpolate(flat) @location(2) k_0 : vec2<f32>,
    @interpolate(flat) @location(3) z_0 : f32,
};

@fragment
fn orb_fs( _S1 : pixelInput_0, @builtin(position) pos_0 : vec4<f32>) -> pixelOutput_0
{
    var _S2 : vec3<i32> = vec3<i32>(vec2<i32>(pos_0.xy), i32(0));
    var depth_0 : f32 = (textureLoad((fetch2_0), ((_S2)).xy, ((_S2)).z)).x;
    var r_0 : f32 = length(_S1.q_0);
    if((r_0 > 1.0f))
    {
        discard;
    }
    var e_0 : f32 = sq_0(1.0f - r_0);
    var a_0 : f32 = atan2(_S1.q_0.y, _S1.q_0.x);
    var _S3 : f32 = _S1.k_0.x;
    var c_1 : vec3<f32> = _S1.c_0 * (vec3<f32>((e_0 * e_0 * (0.41999998688697815f + (pow(abs(cos(a_0 * 2.0f + _S3)), 24.0f) * 0.5f + pow(abs(cos(a_0 * 3.0f - _S3 * 0.69999998807907104f)), 40.0f) * 0.25f) * 0.55000001192092896f))) + vec3<f32>(exp(- sq_0(r_0 / _S1.k_0.y))) * vec3<f32>(26.0f, 24.0f, 20.0f) * vec3<f32>(0.55000001192092896f) + vec3<f32>((0.10000000149011612f * e_0 * exp(- sq_0((r_0 - 0.41999998688697815f) * 9.0f)))));
    var soft_0 : f32;
    if((depth_0 > 0.0f))
    {
        soft_0 = saturate((depth_0 - _S1.z_0) * 2.5f + 1.0f);
    }
    else
    {
        soft_0 = 1.0f;
    }
    var _S4 : pixelOutput_0 = pixelOutput_0( vec4<f32>(c_1 * vec3<f32>(soft_0), 0.0f) );
    return _S4;
}

