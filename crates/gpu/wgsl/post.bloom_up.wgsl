@binding(60) @group(0) var<uniform> grid_size_0 : vec4<u32>;
@binding(16) @group(0) var low_0 : texture_2d<f32>;

@binding(17) @group(0) var out_v_0 : texture_storage_2d<rgba16float, write>;

@binding(4) @group(1) var s_cl0_0 : sampler;

@binding(0) @group(0) var<uniform> k_0 : vec4<f32>;
@binding(18) @group(0) var cur_0 : texture_2d<f32>;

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

fn _Texture_sample_0( this_2 : texture_2d<f32>,  s_0 : sampler,  p_0 : vec2<f32>) -> vec4<f32>
{
    return (textureSampleLevel((this_2), (s_0), (p_0), 0.0));
}

fn _Texture_get_width_1() -> u32
{
    var w_2 : u32;
    var h_2 : u32;
    {var dim = textureDimensions((out_v_0));((w_2)) = dim.x;((h_2)) = dim.y;};
    return w_2;
}

fn _Texture_get_height_1() -> u32
{
    var w_3 : u32;
    var h_3 : u32;
    {var dim = textureDimensions((out_v_0));((w_3)) = dim.x;((h_3)) = dim.y;};
    return h_3;
}

@compute
@workgroup_size(8, 8, 1)
fn bloom_up(@builtin(global_invocation_id) thread_id_0 : vec3<u32>)
{
    if((any(((thread_id_0 >= (grid_size_0.xyz))))))
    {
        return;
    }
    var id_0 : vec2<u32> = thread_id_0.xy;
    var px_0 : vec2<f32> = vec2<f32>(1.0f) / vec2<f32>(f32(_Texture_get_width_0(low_0)), f32(_Texture_get_height_0(low_0)));
    var uv_0 : vec2<f32> = (vec2<f32>(id_0) + vec2<f32>(0.5f)) / vec2<f32>(f32(_Texture_get_width_1()), f32(_Texture_get_height_1()));
    var _S1 : vec3<f32> = vec3<f32>(0.0f);
    var j_0 : i32 = i32(0);
    var c_0 : vec3<f32> = _S1;
    loop
    {
        if((j_0 < i32(4)))
        {
        }
        else
        {
            break;
        }
        var _S2 : f32;
        if(bool((j_0 & (i32(1)))))
        {
            _S2 = 0.5f;
        }
        else
        {
            _S2 = -0.5f;
        }
        var _S3 : f32;
        if(bool((j_0 & (i32(2)))))
        {
            _S3 = 0.5f;
        }
        else
        {
            _S3 = -0.5f;
        }
        var c_1 : vec3<f32> = c_0 + _Texture_sample_0(low_0, s_cl0_0, uv_0 + vec2<f32>(_S2, _S3) * px_0 * vec2<f32>(1.6000000238418579f)).xyz * vec3<f32>(2.0f);
        j_0 = j_0 + i32(1);
        c_0 = c_1;
    }
    var _S4 : vec2<f32> = vec2<f32>(px_0.x * 1.7999999523162842f, 0.0f);
    var _S5 : vec2<f32> = vec2<f32>(0.0f, px_0.y * 1.7999999523162842f);
    textureStore((out_v_0), (id_0), (vec4<f32>((c_0 + (_Texture_sample_0(low_0, s_cl0_0, uv_0 + _S4).xyz + _Texture_sample_0(low_0, s_cl0_0, uv_0 - _S4).xyz + _Texture_sample_0(low_0, s_cl0_0, uv_0 + _S5).xyz + _Texture_sample_0(low_0, s_cl0_0, uv_0 - _S5).xyz)) / vec3<f32>(12.0f) * vec3<f32>(k_0.y) + _Texture_sample_0(cur_0, s_cl0_0, uv_0).xyz * vec3<f32>(k_0.x), 1.0f)));
    return;
}

