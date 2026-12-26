@binding(60) @group(0) var<uniform> grid_size_0 : vec4<u32>;
@binding(16) @group(0) var in_v_0 : texture_2d<f32>;

@binding(17) @group(0) var out_v_0 : texture_storage_2d<rgba16float, write>;

@binding(0) @group(0) var<uniform> k_0 : vec4<f32>;
@binding(4) @group(1) var s_cl0_0 : sampler;

@id(0) override ENCODED_0 : bool = false;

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

fn decode_0( c_0 : vec3<f32>) -> vec3<f32>
{
    if(!ENCODED_0)
    {
        return c_0;
    }
    var _S1 : vec3<f32> = c_0 * c_0;
    return _S1 / vec3<f32>(max(1.0f - max(_S1.x, max(_S1.y, _S1.z)), 0.0149993896484375f));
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
fn bloom_down(@builtin(global_invocation_id) thread_id_0 : vec3<u32>)
{
    if((any(((thread_id_0 >= (grid_size_0.xyz))))))
    {
        return;
    }
    var id_0 : vec2<u32> = thread_id_0.xy;
    var _S2 : vec2<f32> = vec2<f32>(1.0f) / vec2<f32>(f32(_Texture_get_width_0(in_v_0)), f32(_Texture_get_height_0(in_v_0)));
    var uv_0 : vec2<f32> = (vec2<f32>(id_0) + vec2<f32>(0.5f)) / vec2<f32>(f32(_Texture_get_width_1()), f32(_Texture_get_height_1()));
    var _S3 : vec3<f32> = vec3<f32>(0.0f);
    var j_0 : i32 = i32(0);
    var c_1 : vec3<f32> = _S3;
    var w_4 : f32 = 0.0f;
    loop
    {
        if((j_0 < i32(4)))
        {
        }
        else
        {
            break;
        }
        var _S4 : f32;
        if(bool((j_0 & (i32(1)))))
        {
            _S4 = 1.0f;
        }
        else
        {
            _S4 = -1.0f;
        }
        var _S5 : f32;
        if(bool((j_0 & (i32(2)))))
        {
            _S5 = 1.0f;
        }
        else
        {
            _S5 = -1.0f;
        }
        var s_1 : vec3<f32> = _Texture_sample_0(in_v_0, s_cl0_0, uv_0 + vec2<f32>(_S4, _S5) * vec2<f32>(k_0.x) * _S2).xyz;
        var _S6 : bool = ((k_0.y) > 0.0f);
        var s_2 : vec3<f32>;
        if(_S6)
        {
            s_2 = decode_0(s_1);
        }
        else
        {
            s_2 = s_1;
        }
        var g_0 : f32;
        if(_S6)
        {
            g_0 = 1.0f / (1.0f + 0.1199951171875f * max(s_2.x, max(s_2.y, s_2.z)));
        }
        else
        {
            g_0 = 1.0f;
        }
        var c_2 : vec3<f32> = c_1 + s_2 * vec3<f32>(g_0);
        var w_5 : f32 = w_4 + g_0;
        j_0 = j_0 + i32(1);
        c_1 = c_2;
        w_4 = w_5;
    }
    if((k_0.y) == 0.0f)
    {
        c_1 = c_1 * vec3<f32>(0.5f) + _Texture_sample_0(in_v_0, s_cl0_0, uv_0).xyz * vec3<f32>(2.0f);
        w_4 = 4.0f;
    }
    else
    {
    }
    textureStore((out_v_0), (id_0), (vec4<f32>(c_1 / vec3<f32>(w_4), 1.0f)));
    return;
}

