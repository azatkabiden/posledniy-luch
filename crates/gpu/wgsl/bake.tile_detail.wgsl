@binding(60) @group(0) var<uniform> grid_size_0 : vec4<u32>;
@binding(16) @group(0) var out_v_0 : texture_storage_2d<rg32float, write>;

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

fn smooth_step_0( a_2 : f32,  b_0 : f32,  x_1 : f32) -> f32
{
    var t_0 : f32 = saturate((x_1 - a_2) / (b_0 - a_2));
    return t_0 * t_0 * (3.0f - 2.0f * t_0);
}

fn scarp_0( x_2 : f32) -> f32
{
    var _S15 : f32 = fract(x_2);
    var _S16 : f32;
    if((_S15 < 0.68000000715255737f))
    {
        _S16 = _S15 / 0.68000000715255737f * (1.3999999761581421f - 0.40000000596046448f * _S15 / 0.68000000715255737f);
    }
    else
    {
        _S16 = 1.0f - smooth_step_0(0.0f, 1.0f, (_S15 - 0.68000000715255737f) / 0.31999999284744263f);
    }
    return _S16;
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
fn tile_detail(@builtin(global_invocation_id) thread_id_0 : vec3<u32>)
{
    if((any(((thread_id_0 >= (grid_size_0.xyz))))))
    {
        return;
    }
    var id_0 : vec2<u32> = thread_id_0.xy;
    var uv_2 : vec2<f32> = (vec2<f32>(id_0) + vec2<f32>(0.5f)) / vec2<f32>(f32(_Texture_get_width_0()), f32(_Texture_get_height_0()));
    var big_0 : f32 = pfbm_0(uv_2, i32(4), i32(4), u32(9));
    var _S17 : f32 = pfbm_0(uv_2, i32(3), i32(2), u32(40));
    var w1_0 : f32 = _S17 - 0.37000000476837158f;
    var _S18 : f32 = pn_0(uv_2, vec2<i32>(i32(11), i32(17)), u32(50));
    var w2_0 : f32 = _S18 - 0.5f;
    var _S19 : f32 = pn_0(uv_2, vec2<i32>(i32(31), i32(43)), u32(52));
    var w3_0 : f32 = _S19 - 0.5f;
    var _S20 : f32 = uv_2.y;
    var r1_0 : f32 = scarp_0(_S20 * 31.0f + w1_0 * 2.2000000476837158f + w2_0 * 0.55000001192092896f + w3_0 * 0.20000000298023224f);
    var _S21 : f32 = pn_0(uv_2, vec2<i32>(i32(12), i32(29)), u32(21));
    var m1_0 : f32 = smooth_step_0(0.43999999761581421f, 0.77999997138977051f, _S21 * 0.80000001192092896f + big_0 * 0.2800000011920929f);
    var r2_0 : f32 = scarp_0(_S20 * 83.0f + w1_0 * 5.0f + w2_0 * 1.2999999523162842f + w3_0 * 0.89999997615814209f);
    var _S22 : f32 = pn_0(uv_2, vec2<i32>(i32(31), i32(71)), u32(23));
    var m2_0 : f32 = smooth_step_0(0.36000001430511475f, 0.75999999046325684f, _S22 * 0.80000001192092896f + (1.0f - big_0) * 0.2199999988079071f);
    var _S23 : f32 = pn_0(uv_2, vec2<i32>(i32(170), i32(256)), u32(3));
    var _S24 : f32 = _S23 * 0.60000002384185791f;
    var _S25 : f32 = pn_0(uv_2, vec2<i32>(i32(400), i32(480)), u32(4));
    var _S26 : f32 = 0.0094999996945261955f * r1_0 * m1_0 + 0.0040000001899898052f * r2_0 * m2_0 + 0.0026000000070780516f * (_S24 + _S25 * 0.40000000596046448f - 0.5f);
    var _S27 : f32 = pn_0(uv_2, vec2<i32>(i32(5), i32(13)), u32(1));
    textureStore((out_v_0), (id_0), vec4<f32>((vec2<f32>(_S26 + 0.012000000104308128f * (_S27 - 0.5f), saturate(big_0 * 1.0499999523162842f))), 0, 1));
    return;
}

