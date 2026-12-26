@binding(66) @group(0) var<uniform> ng_0 : vec4<f32>;
@binding(80) @group(0) var hn_0 : texture_2d<f32>;

fn _Texture_get_width_0( this_0 : texture_2d<f32>) -> u32
{
    var w_0 : u32;
    var h_0 : u32;
    {var dim = textureDimensions((this_0));((w_0)) = dim.x;((h_0)) = dim.y;};
    return w_0;
}

fn _Texture_get_height_0( this_1 : texture_2d<f32>) -> u32
{
    var w_1 : u32;
    var h_1 : u32;
    {var dim = textureDimensions((this_1));((w_1)) = dim.x;((h_1)) = dim.y;};
    return h_1;
}

fn _Texture_read_0( this_2 : texture_2d<f32>,  p_0 : vec2<u32>) -> vec4<f32>
{
    var _S1 : vec3<i32> = vec3<i32>(vec2<i32>(p_0), i32(0));
    return (textureLoad((this_2), ((_S1)).xy, ((_S1)).z));
}

struct pixelOutput_0
{
    @location(0) output_0 : vec4<f32>,
};

struct pixelInput_0
{
    @interpolate(linear) @location(0) q_0 : vec2<f32>,
    @interpolate(flat) @location(1) base_0 : vec3<f32>,
    @interpolate(flat) @location(2) dims_0 : vec2<f32>,
    @location(3) w_2 : vec2<f32>,
};

@fragment
fn treeshadow_fs( _S2 : pixelInput_0, @builtin(position) pos_0 : vec4<f32>) -> pixelOutput_0
{
    var _S3 : u32 = _Texture_get_width_0(hn_0);
    var _S4 : u32 = _Texture_get_height_0(hn_0);
    var _S5 : vec2<f32> = vec2<f32>(f32(_S3), f32(_S4));
    var _S6 : pixelOutput_0 = pixelOutput_0( vec4<f32>(((_S2.base_0.y + _S2.dims_0.x * (1.0f - abs(_S2.q_0.x)) * 0.97000002861022949f - _Texture_read_0(hn_0, vec2<u32>(clamp(vec2<i32>(((_S2.w_2 - ng_0.xy) * vec2<f32>(ng_0.z) + vec2<f32>(0.5f)) / _S5 * _S5), vec2<i32>(i32(0)), vec2<i32>(i32(_S3), i32(_S4)) - vec2<i32>(i32(1))))).x) / max(_S2.q_0.y, _S2.dims_0.y * 0.34999999403953552f))) );
    return _S6;
}

