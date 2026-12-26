@binding(60) @group(0) var<uniform> grid_size_0 : vec4<u32>;
@binding(16) @group(0) var o_0 : texture_storage_2d<rgba8unorm, write>;

fn hu_0( x_0 : u32) -> u32
{
    var _S1 : u32 = ((x_0 ^ (((x_0 >> (u32(16))))))) * u32(2146121005);
    var _S2 : u32 = ((_S1 ^ (((_S1 >> (u32(15))))))) * u32(2221713035);
    return (_S2 ^ (((_S2 >> (u32(16))))));
}

fn hash31_0( p_0 : vec3<f32>) -> f32
{
    var _S3 : vec3<i32> = vec3<i32>(floor(p_0));
    return f32(hu_0(((u32(_S3.x) * u32(1597334673)) ^ ((hu_0(((u32(_S3.y) * u32(3812015801)) ^ ((hu_0(u32(_S3.z) * u32(2798796415))))))))))) * 2.32830643653869629e-10f;
}

fn vnoise3_0( p_1 : vec3<f32>,  per_0 : i32) -> f32
{
    var _S4 : vec3<i32> = vec3<i32>(floor(p_1));
    var f_0 : vec3<f32> = fract(p_1);
    var f_1 : vec3<f32> = f_0 * f_0 * (vec3<f32>(3.0f) - vec3<f32>(2.0f) * f_0);
    var r_0 : array<f32, i32(8)>;
    var k_0 : i32 = i32(0);
    loop
    {
        if((k_0 < i32(8)))
        {
        }
        else
        {
            break;
        }
        var _S5 : vec3<i32> = vec3<i32>(per_0);
        var _S6 : vec3<i32> = (_S4 + vec3<i32>((k_0 & (i32(1))), (((k_0 >> (u32(1)))) & (i32(1))), (k_0 >> (u32(2))))) % _S5;
        var c_0 : vec3<i32> = (_S6 + _S5) % _S5;
        r_0[k_0] = hash31_0(vec3<f32>(c_0) + vec3<f32>(0.5f));
        k_0 = k_0 + i32(1);
    }
    var _S7 : f32 = f_1.x;
    var _S8 : f32 = f_1.y;
    return mix(mix(mix(r_0[i32(0)], r_0[i32(1)], _S7), mix(r_0[i32(2)], r_0[i32(3)], _S7), _S8), mix(mix(r_0[i32(4)], r_0[i32(5)], _S7), mix(r_0[i32(6)], r_0[i32(7)], _S7), _S8), f_1.z);
}

fn tile_fbm_0( s_0 : vec2<f32>,  per_1 : i32,  z_0 : f32) -> f32
{
    var i_0 : i32 = i32(0);
    var a_0 : f32 = 0.5f;
    var _S9 : i32 = per_1;
    var r_1 : f32 = 0.0f;
    loop
    {
        if((i_0 < i32(4)))
        {
        }
        else
        {
            break;
        }
        var _S10 : f32 = vnoise3_0(vec3<f32>(s_0 * vec2<f32>(f32(_S9)), z_0 + 0.5f), _S9);
        var r_2 : f32 = r_1 + a_0 * _S10;
        var _S11 : i32 = _S9 * i32(2);
        var a_1 : f32 = a_0 * 0.5f;
        i_0 = i_0 + i32(1);
        a_0 = a_1;
        _S9 = _S11;
        r_1 = r_2;
    }
    return r_1 / 0.9375f;
}

fn _Texture_get_width_0() -> u32
{
    var w_0 : u32;
    var h_0 : u32;
    {var dim = textureDimensions((o_0));((w_0)) = dim.x;((h_0)) = dim.y;};
    return w_0;
}

@compute
@workgroup_size(8, 8, 1)
fn bake_noise(@builtin(global_invocation_id) thread_id_0 : vec3<u32>)
{
    if((any(((thread_id_0 >= (grid_size_0.xyz))))))
    {
        return;
    }
    var gid_0 : vec2<u32> = thread_id_0.xy;
    var uv_0 : vec2<f32> = (vec2<f32>(gid_0) + vec2<f32>(0.5f)) / vec2<f32>(f32(_Texture_get_width_0()));
    var r_3 : f32 = tile_fbm_0(uv_0, i32(4), 3.0f);
    var g_0 : f32 = tile_fbm_0(uv_0, i32(8), 19.0f);
    var b_0 : f32 = tile_fbm_0(uv_0, i32(24), 37.0f);
    var w_1 : f32 = tile_fbm_0(uv_0, i32(6), 51.0f);
    textureStore((o_0), (gid_0), (vec4<f32>(r_3, g_0, b_0, 1.0f - abs(w_1 * 2.0f - 1.0f) * 1.6000000238418579f)));
    return;
}

