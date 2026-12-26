@binding(60) @group(0) var<uniform> grid_size_0 : vec4<u32>;
@binding(17) @group(0) var oa_0 : texture_storage_2d<rgba8unorm, write>;

@binding(4) @group(1) var s_cl0_0 : sampler;

@binding(16) @group(0) var vd_0 : texture_3d<f32>;

@binding(18) @group(0) var ob_0 : texture_storage_2d<rgba8unorm, write>;

fn sample_zero_0( t_0 : texture_3d<f32>,  p_0 : vec3<f32>) -> vec4<f32>
{
    var _S1 : bool;
    if((any(((p_0 < vec3<f32>(0.0f))))))
    {
        _S1 = true;
    }
    else
    {
        _S1 = (any(((p_0 > vec3<f32>(1.0f)))));
    }
    var _S2 : vec4<f32>;
    if(_S1)
    {
        _S2 = vec4<f32>(0.0f);
    }
    else
    {
        _S2 = (textureSampleLevel((t_0), (s_cl0_0), (p_0), (0.0f)));
    }
    return _S2;
}

fn puff_at_0( vd_1 : texture_3d<f32>,  q_0 : vec3<f32>,  k_0 : i32) -> f32
{
    var _S3 : bool;
    if((any(((q_0 <= vec3<f32>(0.0078125f))))))
    {
        _S3 = true;
    }
    else
    {
        _S3 = (any(((q_0 >= vec3<f32>(0.9921875f)))));
    }
    if(_S3)
    {
        return 0.0f;
    }
    return sample_zero_0(vd_1, vec3<f32>(q_0.xy, (f32(k_0) + clamp(q_0.z, 0.0080000003799796104f, 0.99199998378753662f)) / 16.0f)).x;
}

fn _Texture_get_width_0() -> u32
{
    var w_0 : u32;
    var h_0 : u32;
    {var dim = textureDimensions((oa_0));((w_0)) = dim.x;((h_0)) = dim.y;};
    return w_0;
}

@compute
@workgroup_size(8, 8, 1)
fn bake_light(@builtin(global_invocation_id) thread_id_0 : vec3<u32>)
{
    if((any(((thread_id_0 >= (grid_size_0.xyz))))))
    {
        return;
    }
    var gid_0 : vec2<u32> = thread_id_0.xy;
    var tile_0 : i32 = i32(_Texture_get_width_0()) / i32(4);
    var _S4 : vec2<i32> = vec2<i32>(gid_0);
    var _S5 : vec2<i32> = vec2<i32>(tile_0);
    var c_0 : vec2<i32> = _S4 / _S5;
    var _S6 : i32 = c_0.y * i32(4) + c_0.x;
    var _S7 : vec2<i32> = _S4 % _S5;
    var _S8 : vec2<f32> = (vec2<f32>(_S7) + vec2<f32>(0.5f)) / vec2<f32>(f32(tile_0));
    var uv_0 : vec2<f32> = _S8;
    uv_0[i32(1)] = 1.0f - _S8.y;
    var _S9 : vec3<f32> = vec3<f32>(0.0f);
    var _S10 : array<vec3<f32>, i32(6)> = array<vec3<f32>, i32(6)>( vec3<f32>(1.0f, 0.0f, 0.0f), vec3<f32>(0.0f, 1.0f, 0.0f), vec3<f32>(0.0f, 0.0f, -1.0f), vec3<f32>(-1.0f, 0.0f, 0.0f), vec3<f32>(0.0f, -1.0f, 0.0f), vec3<f32>(0.0f, 0.0f, 1.0f) );
    var i_0 : i32 = i32(0);
    var od_0 : f32 = 0.0f;
    var T_0 : f32 = 1.0f;
    var A_0 : vec3<f32> = _S9;
    var B_0 : vec3<f32> = _S9;
    var wsum_0 : f32 = 0.0f;
    loop
    {
        if((i_0 < i32(40)))
        {
        }
        else
        {
            break;
        }
        var q_1 : vec3<f32> = vec3<f32>(uv_0, 1.0f - (f32(i_0) + 0.5f) / 40.0f);
        var d_0 : f32 = puff_at_0(vd_0, q_1, _S6);
        if((d_0 < 0.0020000000949949026f))
        {
            i_0 = i_0 + i32(1);
            continue;
        }
        var a_0 : f32 = 1.0f - exp(- d_0 * 7.5f / 40.0f * 2.0f);
        var od_1 : f32 = od_0 + d_0 / 40.0f;
        var L_0 : array<f32, i32(6)>;
        var j_0 : i32 = i32(0);
        loop
        {
            if((j_0 < i32(6)))
            {
            }
            else
            {
                break;
            }
            var m_0 : i32 = i32(0);
            var s_0 : f32 = 0.0f;
            loop
            {
                if((m_0 < i32(9)))
                {
                }
                else
                {
                    break;
                }
                var s_1 : f32 = s_0 + puff_at_0(vd_0, q_1 + _S10[j_0] * vec3<f32>((f32(m_0) + 0.60000002384185791f)) * vec3<f32>(0.054999999701976776f), _S6);
                m_0 = m_0 + i32(1);
                s_0 = s_1;
            }
            var _S11 : f32 = - (s_0 * 0.41249999403953552f);
            L_0[j_0] = 0.62000000476837158f * exp(_S11) + 0.37999999523162842f * exp(_S11 * 0.2800000011920929f);
            j_0 = j_0 + i32(1);
        }
        var _S12 : f32 = T_0 * a_0;
        var _S13 : vec3<f32> = vec3<f32>(_S12);
        var A_1 : vec3<f32> = A_0 + _S13 * vec3<f32>(L_0[i32(0)], L_0[i32(1)], L_0[i32(2)]);
        var B_1 : vec3<f32> = B_0 + _S13 * vec3<f32>(L_0[i32(3)], L_0[i32(4)], L_0[i32(5)]);
        var wsum_1 : f32 = wsum_0 + _S12;
        var T_1 : f32 = T_0 * (1.0f - a_0);
        od_0 = od_1;
        T_0 = T_1;
        A_0 = A_1;
        B_0 = B_1;
        wsum_0 = wsum_1;
        i_0 = i_0 + i32(1);
    }
    var _S14 : vec3<f32> = vec3<f32>((1.0f / max(wsum_0, 0.0010000000474974513f)));
    textureStore((oa_0), (gid_0), (vec4<f32>(A_0 * _S14, saturate(od_0 * 2.5999999046325684f))));
    textureStore((ob_0), (gid_0), (vec4<f32>(B_0 * _S14, 1.0f - T_0)));
    return;
}

