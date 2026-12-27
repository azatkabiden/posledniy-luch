@binding(60) @group(0) var<uniform> grid_size_0 : vec4<u32>;
@binding(16) @group(0) var out_v_0 : texture_storage_2d<rgba8unorm, write>;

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

fn ph_0( c_1 : vec2<i32>,  per_3 : i32,  seed_3 : u32) -> f32
{
    var _S15 : vec2<i32> = vec2<i32>(per_3);
    var _S16 : vec2<i32> = c_1 % _S15;
    var _S17 : vec2<i32> = (_S16 + _S15) % _S15;
    return f32(hu_0(((u32(_S17.x) * u32(1597334673)) ^ ((hu_0(u32(_S17.y) * u32(3812015801) + u32(77) + seed_3 * u32(7919))))))) * 2.32830643653869629e-10f;
}

fn shard_0( uv_2 : vec2<f32>,  per_4 : i32,  seed_4 : u32,  one_0 : i32) -> f32
{
    var best_0 : f32;
    var i_2 : i32;
    var p_1 : vec2<f32> = uv_2 * vec2<f32>(f32(per_4));
    var _S18 : vec2<i32> = vec2<i32>(floor(p_1));
    var _S19 : vec2<f32> = p_1 - vec2<f32>(_S18);
    var _S20 : vec2<f32> = vec2<f32>(0.0f);
    var _S21 : i32 = - one_0;
    var best_1 : f32 = 1.0e+09f;
    var near_0 : vec2<f32> = _S20;
    var j_0 : i32 = _S21;
    loop
    {
        if((j_0 <= one_0))
        {
        }
        else
        {
            break;
        }
        best_0 = best_1;
        var near_1 : vec2<f32> = near_0;
        i_2 = _S21;
        loop
        {
            if((i_2 <= one_0))
            {
            }
            else
            {
                break;
            }
            var o_0 : vec2<i32> = vec2<i32>(i_2, j_0);
            var _S22 : vec2<f32> = vec2<f32>(o_0);
            var _S23 : vec2<i32> = _S18 + o_0;
            var _S24 : f32 = ph_0(_S23, per_4, seed_4);
            var _S25 : f32 = ph_0(_S23, per_4, seed_4 + u32(1));
            var r_0 : vec2<f32> = _S22 + vec2<f32>(_S24, _S25) * vec2<f32>(0.92000001668930054f) + vec2<f32>(0.039999999105930328f) - _S19;
            var d_0 : f32 = dot(r_0, r_0);
            if((d_0 < best_0))
            {
                best_0 = d_0;
                near_1 = r_0;
            }
            i_2 = i_2 + i32(1);
        }
        var _S26 : i32 = j_0 + i32(1);
        best_1 = best_0;
        near_0 = near_1;
        j_0 = _S26;
    }
    var _S27 : i32 = i32(-2) * one_0;
    best_0 = 1.0e+09f;
    j_0 = _S27;
    loop
    {
        var _S28 : i32 = i32(2) * one_0;
        if((j_0 <= _S28))
        {
        }
        else
        {
            break;
        }
        var edge_0 : f32 = best_0;
        i_2 = _S27;
        loop
        {
            if((i_2 <= _S28))
            {
            }
            else
            {
                break;
            }
            var o_1 : vec2<i32> = vec2<i32>(i_2, j_0);
            var _S29 : vec2<f32> = vec2<f32>(o_1);
            var _S30 : vec2<i32> = _S18 + o_1;
            var _S31 : f32 = ph_0(_S30, per_4, seed_4);
            var _S32 : f32 = ph_0(_S30, per_4, seed_4 + u32(1));
            var r_1 : vec2<f32> = _S29 + vec2<f32>(_S31, _S32) * vec2<f32>(0.92000001668930054f) + vec2<f32>(0.039999999105930328f) - _S19;
            var e_0 : vec2<f32> = r_1 - near_0;
            if(((dot(e_0, e_0)) > 9.9999997473787516e-06f))
            {
                edge_0 = min(edge_0, dot(vec2<f32>(0.5f) * (near_0 + r_1), normalize(e_0)));
            }
            i_2 = i_2 + i32(1);
        }
        var _S33 : i32 = j_0 + i32(1);
        best_0 = edge_0;
        j_0 = _S33;
    }
    return best_0;
}

fn smooth_step_0( a_2 : f32,  b_0 : f32,  x_1 : f32) -> f32
{
    var t_0 : f32 = saturate((x_1 - a_2) / (b_0 - a_2));
    return t_0 * t_0 * (3.0f - 2.0f * t_0);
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
fn tile_ice(@builtin(global_invocation_id) thread_id_0 : vec3<u32>)
{
    if((any(((thread_id_0 >= (grid_size_0.xyz))))))
    {
        return;
    }
    var id_0 : vec2<u32> = thread_id_0.xy;
    var _S34 : u32 = _Texture_get_width_0();
    var uv_3 : vec2<f32> = (vec2<f32>(id_0) + vec2<f32>(0.5f)) / vec2<f32>(f32(_S34), f32(_Texture_get_height_0()));
    var _S35 : f32 = pfbm_0(uv_3, i32(6), i32(4), u32(201));
    var _S36 : f32 = pfbm_0(uv_3, i32(6), i32(4), u32(217));
    var w_2 : vec2<f32> = vec2<f32>(_S35, _S36) - vec2<f32>(0.4699999988079071f);
    var _S37 : f32 = pfbm_0(uv_3, i32(24), i32(3), u32(231));
    var _S38 : f32 = pfbm_0(uv_3, i32(24), i32(3), u32(239));
    var z_0 : vec2<f32> = vec2<f32>(_S37, _S38) - vec2<f32>(0.43999999761581421f);
    var one_1 : i32 = i32(min(_S34, u32(1)));
    var big_0 : f32 = shard_0(uv_3 + w_2 * vec2<f32>(0.05000000074505806f) + z_0 * vec2<f32>(0.0099999997764825821f), i32(4), u32(251), one_1);
    var fine_0 : f32 = shard_0(uv_3 + w_2 * vec2<f32>(0.039999999105930328f) + z_0 * vec2<f32>(0.017999999225139618f), i32(11), u32(257), one_1);
    var q_0 : vec2<f32> = uv_3 * vec2<f32>(34.0f);
    var _S39 : vec2<i32> = vec2<i32>(floor(q_0));
    var _S40 : i32 = - one_1;
    var air_0 : f32 = 0.0f;
    var j_1 : i32 = _S40;
    loop
    {
        if((j_1 <= one_1))
        {
        }
        else
        {
            break;
        }
        var air_1 : f32 = air_0;
        var i_3 : i32 = _S40;
        loop
        {
            if((i_3 <= one_1))
            {
            }
            else
            {
                break;
            }
            var _S41 : vec2<i32> = vec2<i32>(i_3, j_1);
            var o_2 : vec2<i32> = _S39 + _S41;
            var h_2 : f32 = ph_0(o_2, i32(34), u32(263));
            if((h_2 < 0.6600000262260437f))
            {
                i_3 = i_3 + i32(1);
                continue;
            }
            var _S42 : vec2<f32> = vec2<f32>(_S41);
            var _S43 : f32 = ph_0(o_2, i32(34), u32(269));
            var _S44 : f32 = ph_0(o_2, i32(34), u32(271));
            var r_2 : vec2<f32> = _S42 + vec2<f32>(_S43, _S44) - (q_0 - vec2<f32>(_S39));
            var _S45 : f32 = ph_0(o_2, i32(34), u32(277));
            var s_2 : f32 = 0.070000000298023224f + 0.36000001430511475f * pow(_S45, 3.0f);
            var _S46 : f32 = smooth_step_0(s_2, s_2 * 0.72000002861022949f, length(r_2 + z_0 * vec2<f32>(0.25f)));
            var _S47 : f32 = ph_0(o_2, i32(34), u32(283));
            air_1 = max(air_1, _S46 * (0.20000000298023224f + 0.80000001192092896f * _S47));
            i_3 = i_3 + i32(1);
        }
        var _S48 : i32 = j_1 + i32(1);
        air_0 = air_1;
        j_1 = _S48;
    }
    var _S49 : f32 = big_0 * 4.0f;
    var _S50 : f32 = fine_0 * 4.0f;
    var _S51 : f32 = pfbm_0(uv_3 + w_2 * vec2<f32>(0.10000000149011612f), i32(5), i32(5), u32(281));
    textureStore((out_v_0), (id_0), (saturate(vec4<f32>(_S49, _S50, air_0, _S51 * 1.0499999523162842f))));
    return;
}

