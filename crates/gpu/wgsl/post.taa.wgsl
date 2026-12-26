@binding(60) @group(0) var<uniform> grid_size_0 : vec4<u32>;
struct _MatrixStorage_float4x4std140_0
{
    @align(16) data_0 : array<vec4<f32>, i32(4)>,
};

struct TaaU_std140_0
{
    @align(16) in_size_0 : vec2<f32>,
    @align(8) out_size_0 : vec2<f32>,
    @align(16) jitter_0 : vec2<f32>,
    @align(8) uv_scale_0 : vec2<f32>,
    @align(16) reset_0 : f32,
    @align(4) frame_0 : f32,
    @align(8) pad1_0 : f32,
    @align(4) pad2_0 : f32,
    @align(16) back_0 : _MatrixStorage_float4x4std140_0,
};

@binding(0) @group(0) var<uniform> u_0 : TaaU_std140_0;
@binding(16) @group(0) var cur_0 : texture_2d<f32>;

@binding(19) @group(0) var dep_0 : texture_depth_2d;

@binding(6) @group(1) var s_near_0 : sampler;

@binding(4) @group(1) var s_cl0_0 : sampler;

@binding(17) @group(0) var mot_0 : texture_2d<f32>;

@binding(18) @group(0) var hist_0 : texture_2d<f32>;

@binding(21) @group(0) var bn_0 : texture_2d<f32>;

@binding(20) @group(0) var out_v_0 : texture_storage_2d<rgba16float, write>;

fn _Texture_read_0( this_0 : texture_2d<f32>,  p_0 : vec2<u32>) -> vec4<f32>
{
    var _S1 : vec3<i32> = vec3<i32>(vec2<i32>(p_0), i32(0));
    return (textureLoad((this_0), ((_S1)).xy, ((_S1)).z));
}

fn squash_0( c_0 : vec3<f32>) -> vec3<f32>
{
    return c_0 / vec3<f32>((1.0f + max(c_0.x, max(c_0.y, c_0.z))));
}

fn ycc_0( c_1 : vec3<f32>) -> vec3<f32>
{
    var _S2 : f32 = c_1.x;
    var _S3 : f32 = c_1.z;
    return vec3<f32>(dot(c_1, vec3<f32>(0.25f, 0.5f, 0.25f)), _S2 - _S3, c_1.y - 0.5f * (_S2 + _S3));
}

fn _Texture_get_width_0( this_1 : texture_depth_2d) -> u32
{
    var w_0 : u32;
    var h_0 : u32;
    {var dim = textureDimensions((this_1));((w_0)) = dim.x;((h_0)) = dim.y;};
    return w_0;
}

fn _Texture_get_height_0( this_2 : texture_depth_2d) -> u32
{
    var w_1 : u32;
    var h_1 : u32;
    {var dim = textureDimensions((this_2));((w_1)) = dim.x;((h_1)) = dim.y;};
    return h_1;
}

fn _Texture_gather_0( this_3 : texture_depth_2d,  s_0 : sampler,  p_1 : vec2<f32>) -> vec4<f32>
{
    var _S4 : vec4<f32> = (textureGather((this_3), (s_near_0), (p_1)));
    return _S4;
}

fn x2A_0( m_0 : mat4x4<f32>,  v_0 : vec4<f32>) -> vec4<f32>
{
    return (((m_0) * (v_0)));
}

fn _Texture_sample_0( this_4 : texture_2d<f32>,  s_1 : sampler,  p_2 : vec2<f32>) -> vec4<f32>
{
    return (textureSampleLevel((this_4), (s_1), (p_2), 0.0));
}

fn hist_cubic_0( t_0 : texture_2d<f32>,  uv_0 : vec2<f32>,  size_0 : vec2<f32>) -> vec4<f32>
{
    var p_3 : vec2<f32> = uv_0 * size_0;
    var _S5 : vec2<f32> = vec2<f32>(0.5f);
    var c_2 : vec2<f32> = floor(p_3 - _S5) + _S5;
    var f_0 : vec2<f32> = p_3 - c_2;
    var _S6 : vec2<f32> = _S5 * f_0;
    var _S7 : vec2<f32> = vec2<f32>(1.0f);
    var _S8 : vec2<f32> = vec2<f32>(-0.5f);
    var w0_0 : vec2<f32> = f_0 * (_S8 + f_0 * (_S7 - _S6));
    var _S9 : vec2<f32> = f_0 * f_0;
    var _S10 : vec2<f32> = vec2<f32>(1.5f) * f_0;
    var _S11 : vec2<f32> = vec2<f32>(2.0f);
    var w2_0 : vec2<f32> = f_0 * (_S5 + f_0 * (_S11 - _S10));
    var w3_0 : vec2<f32> = _S9 * (_S8 + _S6);
    var w12_0 : vec2<f32> = _S7 + _S9 * (vec2<f32>(-2.5f) + _S10) + w2_0;
    var k_0 : vec2<f32> = _S7 / size_0;
    var a_0 : vec2<f32> = (c_2 - _S7) * k_0;
    var b_0 : vec2<f32> = (c_2 + w2_0 / w12_0) * k_0;
    var d_0 : vec2<f32> = (c_2 + _S11) * k_0;
    var _S12 : f32 = w12_0.y;
    var x0_0 : f32 = w0_0.x * _S12;
    var _S13 : f32 = w12_0.x;
    var x1_0 : f32 = _S13 * w0_0.y;
    var x2_0 : f32 = _S13 * _S12;
    var x3_0 : f32 = w3_0.x * _S12;
    var x4_0 : f32 = _S13 * w3_0.y;
    var mid_0 : vec4<f32> = _Texture_sample_0(t_0, s_cl0_0, b_0);
    var _S14 : f32 = b_0.y;
    var s0_0 : vec3<f32> = _Texture_sample_0(t_0, s_cl0_0, vec2<f32>(a_0.x, _S14)).xyz;
    var _S15 : f32 = b_0.x;
    var s1_0 : vec3<f32> = _Texture_sample_0(t_0, s_cl0_0, vec2<f32>(_S15, a_0.y)).xyz;
    var s2_0 : vec3<f32> = mid_0.xyz;
    var s3_0 : vec3<f32> = _Texture_sample_0(t_0, s_cl0_0, vec2<f32>(d_0.x, _S14)).xyz;
    var s4_0 : vec3<f32> = _Texture_sample_0(t_0, s_cl0_0, vec2<f32>(_S15, d_0.y)).xyz;
    return vec4<f32>(clamp((s0_0 * vec3<f32>(x0_0) + s1_0 * vec3<f32>(x1_0) + s2_0 * vec3<f32>(x2_0) + s3_0 * vec3<f32>(x3_0) + s4_0 * vec3<f32>(x4_0)) / vec3<f32>((x0_0 + x1_0 + x2_0 + x3_0 + x4_0)), min(min(min(s0_0, s1_0), min(s3_0, s4_0)), s2_0), max(max(max(s0_0, s1_0), max(s3_0, s4_0)), s2_0)), mid_0.w);
}

fn _Texture_read_1( this_5 : texture_depth_2d,  p_4 : vec2<u32>) -> f32
{
    var _S16 : vec3<i32> = vec3<i32>(vec2<i32>(p_4), i32(0));
    return (textureLoad((this_5), ((_S16)).xy, ((_S16)).z));
}

fn smooth_step_0( a_1 : f32,  b_1 : f32,  x_0 : f32) -> f32
{
    var t_1 : f32 = saturate((x_0 - a_1) / (b_1 - a_1));
    return t_1 * t_1 * (3.0f - 2.0f * t_1);
}

fn icc_0( y_0 : vec3<f32>) -> vec3<f32>
{
    var _S17 : f32 = y_0.z;
    var t_2 : f32 = y_0.x - 0.5f * _S17;
    var _S18 : f32 = 0.5f * y_0.y;
    return vec3<f32>(t_2 + _S18, t_2 + _S17, t_2 - _S18);
}

fn blue_0( bn_1 : texture_2d<f32>,  px_0 : vec2<f32>,  frame_1 : f32) -> f32
{
    return fract(_Texture_read_0(bn_1, (vec2<u32>(px_0) & (vec2<u32>(u32(63))))).x + ((((frame_1)) % ((128.0f)))) * 0.6180340051651001f);
}

@compute
@workgroup_size(8, 8, 1)
fn taa(@builtin(global_invocation_id) thread_id_0 : vec3<u32>)
{
    var best_0 : f32;
    if((any(((thread_id_0 >= (grid_size_0.xyz))))))
    {
        return;
    }
    var id_0 : vec2<u32> = thread_id_0.xy;
    var _S19 : vec2<f32> = vec2<f32>(id_0);
    var _S20 : vec2<f32> = vec2<f32>(0.5f);
    var uv_1 : vec2<f32> = (_S19 + _S20) / u_0.out_size_0;
    var sp_0 : vec2<f32> = uv_1 * u_0.in_size_0 + u_0.jitter_0;
    var _S21 : vec2<i32> = vec2<i32>(floor(sp_0));
    var hi_0 : vec2<i32> = vec2<i32>(u_0.in_size_0) - vec2<i32>(i32(1));
    var _S22 : vec2<f32> = vec2<f32>(_S21);
    var fr_0 : vec2<f32> = sp_0 - _S22 - _S20;
    var _S23 : vec2<f32> = vec2<f32>(0.0f);
    var sg_0 : vec2<i32> = select(select(vec2<i32>(0), vec2<i32>(1), (fr_0 >= _S23)), vec2<i32>(i32(1)), vec2<bool>(vec2<i32>(i32(-1))));
    var _S24 : vec2<i32> = vec2<i32>(i32(0));
    const _S25 : vec2<i32> = vec2<i32>(i32(1), i32(0));
    const _S26 : vec2<i32> = vec2<i32>(i32(0), i32(1));
    var _S27 : array<vec2<i32>, i32(6)> = array<vec2<i32>, i32(6)>( _S24, vec2<i32>(i32(-1), i32(0)), _S25, vec2<i32>(i32(0), i32(-1)), _S26, sg_0 );
    var _S28 : vec3<f32> = vec3<f32>(0.0f);
    var wc_0 : f32 = 0.0f;
    var i_0 : i32 = i32(0);
    var acc_0 : vec3<f32> = _S28;
    var w_2 : f32 = 0.0f;
    var m1_0 : vec3<f32> = _S28;
    var m2_0 : vec3<f32> = _S28;
    var wm_0 : f32 = 0.0f;
    loop
    {
        if((i_0 < i32(6)))
        {
        }
        else
        {
            break;
        }
        var s_2 : vec3<f32> = ycc_0(squash_0(_Texture_read_0(cur_0, vec2<u32>(clamp(_S21 + _S27[i_0], _S24, hi_0))).xyz));
        var d_1 : vec2<f32> = vec2<f32>(_S27[i_0]) - fr_0;
        var g_0 : f32 = exp(- dot(d_1, d_1) * 0.75f);
        var k_1 : f32 = g_0 * g_0 * g_0;
        var acc_1 : vec3<f32> = acc_0 + s_2 * vec3<f32>(k_1);
        var w_3 : f32 = w_2 + k_1;
        var _S29 : f32 = max(wc_0, k_1);
        var _S30 : vec3<f32> = vec3<f32>(g_0);
        var m1_1 : vec3<f32> = m1_0 + s_2 * _S30;
        var m2_1 : vec3<f32> = m2_0 + s_2 * s_2 * _S30;
        var wm_1 : f32 = wm_0 + g_0;
        var _S31 : i32 = i_0 + i32(1);
        wc_0 = _S29;
        i_0 = _S31;
        acc_0 = acc_1;
        w_2 = w_3;
        m1_0 = m1_1;
        m2_0 = m2_1;
        wm_0 = wm_1;
    }
    var m1_2 : vec3<f32> = m1_0 / vec3<f32>(wm_0);
    var sd_0 : vec3<f32> = sqrt(max(m2_0 / vec3<f32>(wm_0) - m1_2 * m1_2, _S28)) * vec3<f32>(1.4501953125f);
    var acc_2 : vec3<f32> = acc_0 / vec3<f32>(w_2);
    var _S32 : array<vec2<i32>, i32(4)> = array<vec2<i32>, i32(4)>( _S26, vec2<i32>(i32(1), i32(1)), _S25, vec2<i32>(i32(0), i32(0)) );
    var _S33 : vec2<f32> = vec2<f32>(1.0f);
    var _S34 : vec2<f32> = _S33 / vec2<f32>(f32(_Texture_get_width_0(dep_0)), f32(_Texture_get_height_0(dep_0)));
    var best_1 : f32 = -1.0f;
    var q_0 : vec2<i32> = _S21;
    var j_0 : i32 = i32(0);
    loop
    {
        if((j_0 < i32(2)))
        {
        }
        else
        {
            break;
        }
        var g_1 : vec2<i32>;
        if(bool(j_0))
        {
            g_1 = - sg_0;
        }
        else
        {
            g_1 = sg_0;
        }
        var _S35 : vec4<f32> = _Texture_gather_0(dep_0, s_cl0_0, (_S22 + _S20 + vec2<f32>(g_1) * _S20) * _S34);
        best_0 = best_1;
        var q_1 : vec2<i32> = q_0;
        i_0 = i32(0);
        loop
        {
            if((i_0 < i32(4)))
            {
            }
            else
            {
                break;
            }
            var _S36 : i32 = i_0;
            if(((_S35[i_0]) > best_0))
            {
                var _S37 : vec2<i32> = _S21 + min(g_1, _S24) + _S32[i_0];
                best_0 = _S35[_S36];
                q_1 = _S37;
            }
            i_0 = i_0 + i32(1);
        }
        var _S38 : i32 = j_0 + i32(1);
        best_1 = best_0;
        q_0 = q_1;
        j_0 = _S38;
    }
    var hu_0 : vec2<f32> = uv_1 + _Texture_read_0(mot_0, vec2<u32>(clamp(q_0, _S24, hi_0))).xy / u_0.in_size_0;
    var flake_0 : bool = ((hu_0.x) > 4.0f);
    var hu_1 : vec2<f32>;
    if(flake_0)
    {
        var b_2 : vec4<f32> = x2A_0(mat4x4<f32>(u_0.back_0.data_0[i32(0)][i32(0)], u_0.back_0.data_0[i32(0)][i32(1)], u_0.back_0.data_0[i32(0)][i32(2)], u_0.back_0.data_0[i32(0)][i32(3)], u_0.back_0.data_0[i32(1)][i32(0)], u_0.back_0.data_0[i32(1)][i32(1)], u_0.back_0.data_0[i32(1)][i32(2)], u_0.back_0.data_0[i32(1)][i32(3)], u_0.back_0.data_0[i32(2)][i32(0)], u_0.back_0.data_0[i32(2)][i32(1)], u_0.back_0.data_0[i32(2)][i32(2)], u_0.back_0.data_0[i32(2)][i32(3)], u_0.back_0.data_0[i32(3)][i32(0)], u_0.back_0.data_0[i32(3)][i32(1)], u_0.back_0.data_0[i32(3)][i32(2)], u_0.back_0.data_0[i32(3)][i32(3)]), vec4<f32>((uv_1 * vec2<f32>(2.0f) - _S33) * vec2<f32>(1.0f, -1.0f), best_1, 1.0f));
        hu_1 = b_2.xy / vec2<f32>(b_2.w) * vec2<f32>(0.5f, -0.5f) + _S20;
    }
    else
    {
        hu_1 = hu_0;
    }
    var _S39 : bool;
    if(((u_0.reset_0) < 0.5f))
    {
        _S39 = (all(((hu_1 > _S23))));
    }
    else
    {
        _S39 = false;
    }
    if(_S39)
    {
        _S39 = (all(((hu_1 < _S33))));
    }
    else
    {
        _S39 = false;
    }
    var r_0 : vec3<f32>;
    if(_S39)
    {
        var past_0 : vec4<f32> = hist_cubic_0(hist_0, hu_1, u_0.out_size_0);
        var _S40 : vec3<f32> = past_0.xyz;
        var h_2 : vec3<f32> = ycc_0(_S40 * _S40);
        var hc_0 : vec3<f32> = clamp(h_2, m1_2 - sd_0, m1_2 + sd_0);
        if(((_Texture_read_1(dep_0, vec2<u32>(clamp(vec2<i32>(hu_1 * u_0.in_size_0), _S24, hi_0)))) > (best_1 * 1.2999999523162842f + 9.99999997475242708e-07f)))
        {
            best_0 = 1.0f;
        }
        else
        {
            best_0 = 0.0f;
        }
        var n_0 : f32 = round(past_0.w * 3.0f);
        var fresh_0 : f32;
        if((n_0 > 2.5f))
        {
            fresh_0 = 0.0f;
        }
        else
        {
            if((n_0 > 1.5f))
            {
                w_2 = 0.300048828125f;
            }
            else
            {
                if((n_0 > 0.5f))
                {
                    w_2 = 0.5f;
                }
                else
                {
                    w_2 = 1.0f;
                }
            }
            fresh_0 = w_2;
        }
        var core_0 : f32;
        if(flake_0)
        {
            core_0 = smooth_step_0(0.006000518798828125f, 0.024993896484375f, acc_2.x - h_2.x);
        }
        else
        {
            core_0 = 0.0f;
        }
        var _S41 : vec3<f32> = mix(mix(hc_0, mix(acc_2, m1_2, vec3<f32>((max(best_0, step(0.01000213623046875f, fresh_0)) * 0.7001953125f))), vec3<f32>(max(mix(mix(0.029998779296875f, 0.1600341796875f, wc_0), 0.5498046875f, best_0), fresh_0))), acc_2, vec3<f32>(core_0));
        if((core_0 > 0.5f))
        {
            wc_0 = 0.0f;
        }
        else
        {
            if((best_0 > 0.0f))
            {
                wc_0 = 1.0f;
            }
            else
            {
                wc_0 = min(n_0 + 1.0f, 3.0f);
            }
        }
        r_0 = _S41;
        best_0 = wc_0;
    }
    else
    {
        r_0 = acc_2;
        best_0 = 0.0f;
    }
    textureStore((out_v_0), (id_0), (vec4<f32>(sqrt(max(icc_0(r_0), _S28)) + vec3<f32>(((blue_0(bn_0, _S19, u_0.frame_0) - 0.5f) / 1023.0f)), best_0 / 3.0f)));
    return;
}

