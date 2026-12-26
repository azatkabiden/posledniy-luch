@binding(60) @group(0) var<uniform> grid_size_0 : vec4<u32>;
@binding(16) @group(0) var out_v_0 : texture_storage_2d<rgba16float, write>;

fn hu_0( x_0 : u32) -> u32
{
    var _S1 : u32 = ((x_0 ^ (((x_0 >> (u32(16))))))) * u32(2146121005);
    var _S2 : u32 = ((_S1 ^ (((_S1 >> (u32(15))))))) * u32(2221713035);
    return (_S2 ^ (((_S2 >> (u32(16))))));
}

fn ph2_0( c_0 : vec2<i32>,  per_0 : vec2<i32>,  seed_0 : u32) -> f32
{
    var _S3 : vec2<i32> = c_0 % per_0;
    var _S4 : vec2<i32> = (_S3 + per_0) % per_0;
    return f32(hu_0(((u32(_S4.x) * u32(1597334673)) ^ ((hu_0(u32(_S4.y) * u32(3812015801) + u32(77) + seed_0 * u32(7919))))))) * 2.32830643653869629e-10f;
}

fn pn_0( uv_0 : vec2<f32>,  per_1 : vec2<i32>,  seed_1 : u32) -> f32
{
    var p_0 : vec2<f32> = uv_0 * vec2<f32>(per_1);
    var i_0 : vec2<f32> = floor(p_0);
    var f_0 : vec2<f32> = p_0 - i_0;
    var f_1 : vec2<f32> = f_0 * f_0 * f_0 * (f_0 * (f_0 * vec2<f32>(6.0f) - vec2<f32>(15.0f)) + vec2<f32>(10.0f));
    var _S5 : vec2<i32> = vec2<i32>(i_0);
    var _S6 : f32 = ph2_0(_S5, per_1, seed_1);
    var _S7 : f32 = ph2_0(_S5 + vec2<i32>(i32(1), i32(0)), per_1, seed_1);
    var _S8 : f32 = f_1.x;
    var _S9 : f32 = mix(_S6, _S7, _S8);
    var _S10 : f32 = ph2_0(_S5 + vec2<i32>(i32(0), i32(1)), per_1, seed_1);
    var _S11 : f32 = ph2_0(_S5 + vec2<i32>(i32(1)), per_1, seed_1);
    return mix(_S9, mix(_S10, _S11, _S8), f_1.y);
}

fn pfbm_0( uv_1 : vec2<f32>,  per_2 : i32,  oct_0 : i32,  seed_2 : u32) -> f32
{
    var i_1 : i32 = i32(0);
    var a_0 : f32 = 0.5f;
    var _S12 : i32 = per_2;
    var s_0 : f32 = 0.0f;
    loop
    {
        if((i_1 < oct_0))
        {
        }
        else
        {
            break;
        }
        var _S13 : f32 = pn_0(uv_1, vec2<i32>(_S12), seed_2 + u32(i_1));
        var s_1 : f32 = s_0 + a_0 * _S13;
        var _S14 : i32 = _S12 * i32(2);
        var a_1 : f32 = a_0 * 0.5f;
        i_1 = i_1 + i32(1);
        a_0 = a_1;
        _S12 = _S14;
        s_0 = s_1;
    }
    return s_0;
}

fn sq_0( x_1 : f32) -> f32
{
    return x_1 * x_1;
}

fn _Texture_get_width_0() -> u32
{
    var w_0 : u32;
    var h_0 : u32;
    {var dim = textureDimensions((out_v_0));((w_0)) = dim.x;((h_0)) = dim.y;};
    return w_0;
}

fn _Texture_get_height_0() -> u32
{
    var w_1 : u32;
    var h_1 : u32;
    {var dim = textureDimensions((out_v_0));((w_1)) = dim.x;((h_1)) = dim.y;};
    return h_1;
}

@compute
@workgroup_size(8, 8, 1)
fn tile_noise(@builtin(global_invocation_id) thread_id_0 : vec3<u32>)
{
    if((any(((thread_id_0 >= (grid_size_0.xyz))))))
    {
        return;
    }
    var id_0 : vec2<u32> = thread_id_0.xy;
    var uv_2 : vec2<f32> = (vec2<f32>(id_0) + vec2<f32>(0.5f)) / vec2<f32>(f32(_Texture_get_width_0()), f32(_Texture_get_height_0()));
    var i_2 : i32 = i32(0);
    var a_2 : f32 = 0.5f;
    var per_3 : i32 = i32(8);
    var r_0 : f32 = 0.0f;
    var t_0 : f32 = 0.0f;
    loop
    {
        if((i_2 < i32(5)))
        {
        }
        else
        {
            break;
        }
        var _S15 : f32 = pn_0(uv_2 + vec2<f32>((0.31000000238418579f * f32(i_2))), vec2<i32>(per_3), u32(80) + u32(i_2));
        var r_1 : f32 = r_0 + a_2 * (1.0f - abs(2.0f * _S15 - 1.0f));
        var t_1 : f32 = t_0 + a_2;
        var a_3 : f32 = a_2 * 0.55000001192092896f;
        var per_4 : i32 = per_3 * i32(2);
        i_2 = i_2 + i32(1);
        a_2 = a_3;
        per_3 = per_4;
        r_0 = r_1;
        t_0 = t_1;
    }
    var _S16 : f32 = pfbm_0(uv_2, i32(16), i32(5), u32(100));
    var _S17 : f32 = pfbm_0(uv_2, i32(16), i32(5), u32(120));
    textureStore((out_v_0), (id_0), (vec4<f32>(_S16, _S17, sq_0(r_0 / t_0), 1.0f)));
    return;
}

