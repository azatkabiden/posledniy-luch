@binding(60) @group(0) var<uniform> grid_size_0 : vec4<u32>;
struct TrailWindow_std140_0
{
    @align(16) org_0 : vec2<i32>,
    @align(8) mask_0 : i32,
    @align(4) texel_0 : f32,
};

@binding(2) @group(0) var<uniform> w_0 : TrailWindow_std140_0;
struct Stroke_std140_0
{
    @align(16) foot0_0 : vec4<f32>,
    @align(16) foot1_0 : vec4<f32>,
    @align(16) edge0_0 : vec4<f32>,
    @align(16) edge1_0 : vec4<f32>,
    @align(16) cut_0 : vec4<f32>,
    @align(16) berm_0 : vec4<f32>,
    @align(16) look_0 : vec4<f32>,
};

@binding(3) @group(0) var<uniform> s_0 : Stroke_std140_0;
@binding(24) @group(0) var t_old_0 : texture_2d<f32>;

@binding(16) @group(0) var t_0 : texture_storage_2d<rgba8unorm, write>;

fn hu_0( x_0 : u32) -> u32
{
    var _S1 : u32 = ((x_0 ^ (((x_0 >> (u32(16))))))) * u32(2146121005);
    var _S2 : u32 = ((_S1 ^ (((_S1 >> (u32(15))))))) * u32(2221713035);
    return (_S2 ^ (((_S2 >> (u32(16))))));
}

fn hash21_0( p_0 : vec2<f32>) -> f32
{
    var _S3 : vec2<i32> = vec2<i32>(floor(p_0));
    return f32(hu_0(((u32(_S3.x) * u32(1597334673)) ^ ((hu_0(u32(_S3.y) * u32(3812015801) + u32(77))))))) * 2.32830643653869629e-10f;
}

fn noise2_0( p_1 : vec2<f32>) -> f32
{
    var i_0 : vec2<f32> = floor(p_1);
    var f_0 : vec2<f32> = fract(p_1);
    var f_1 : vec2<f32> = f_0 * f_0 * (vec2<f32>(3.0f) - vec2<f32>(2.0f) * f_0);
    var _S4 : f32 = f_1.x;
    return mix(mix(hash21_0(i_0), hash21_0(i_0 + vec2<f32>(1.0f, 0.0f)), _S4), mix(hash21_0(i_0 + vec2<f32>(0.0f, 1.0f)), hash21_0(i_0 + vec2<f32>(1.0f, 1.0f)), _S4), f_1.y);
}

fn smooth_step_0( a_0 : f32,  b_0 : f32,  x_1 : f32) -> f32
{
    var t_1 : f32 = saturate((x_1 - a_0) / (b_0 - a_0));
    return t_1 * t_1 * (3.0f - 2.0f * t_1);
}

fn in_tri_0( p_2 : vec2<f32>,  a_1 : vec2<f32>,  b_1 : vec2<f32>,  c_0 : vec2<f32>) -> bool
{
    var _S5 : f32 = b_1.x;
    var _S6 : f32 = a_1.x;
    var _S7 : f32 = _S5 - _S6;
    var _S8 : f32 = c_0.y;
    var _S9 : f32 = a_1.y;
    var _S10 : f32 = b_1.y;
    var _S11 : f32 = _S10 - _S9;
    var _S12 : f32 = c_0.x;
    if(((abs(_S7 * (_S8 - _S9) - _S11 * (_S12 - _S6))) < 9.99999997475242708e-07f))
    {
        return false;
    }
    var _S13 : f32 = p_2.y;
    var _S14 : f32 = p_2.x;
    var x_2 : f32 = _S7 * (_S13 - _S9) - _S11 * (_S14 - _S6);
    var y_0 : f32 = (_S12 - _S5) * (_S13 - _S10) - (_S8 - _S10) * (_S14 - _S5);
    var z_0 : f32 = (_S6 - _S12) * (_S13 - _S8) - (_S9 - _S8) * (_S14 - _S12);
    var _S15 : bool;
    if((x_2 >= 0.0f))
    {
        _S15 = (y_0 >= 0.0f);
    }
    else
    {
        _S15 = false;
    }
    if(_S15)
    {
        _S15 = (z_0 >= 0.0f);
    }
    else
    {
        _S15 = false;
    }
    if(_S15)
    {
        _S15 = true;
    }
    else
    {
        if((x_2 <= 0.0f))
        {
            _S15 = (y_0 <= 0.0f);
        }
        else
        {
            _S15 = false;
        }
        if(_S15)
        {
            _S15 = (z_0 <= 0.0f);
        }
        else
        {
            _S15 = false;
        }
    }
    return _S15;
}

fn seg_closest_0( p_3 : vec2<f32>,  a_2 : vec2<f32>,  b_2 : vec2<f32>,  q_0 : ptr<function, vec2<f32>>) -> f32
{
    var d_0 : vec2<f32> = b_2 - a_2;
    var _S16 : vec2<f32> = a_2 + d_0 * vec2<f32>(saturate(dot(p_3 - a_2, d_0) / max(dot(d_0, d_0), 9.99999993922529029e-09f)));
    (*q_0) = _S16;
    var _S17 : vec2<f32> = p_3 - _S16;
    return dot(_S17, _S17);
}

fn swept_0( p_4 : vec2<f32>,  a_3 : vec4<f32>,  b_3 : vec4<f32>,  q_1 : ptr<function, vec2<f32>>) -> f32
{
    var q1_0 : vec2<f32>;
    var q2_0 : vec2<f32>;
    var q3_0 : vec2<f32>;
    (*q_1) = p_4;
    var _S18 : vec2<f32> = a_3.xy;
    var _S19 : vec2<f32> = a_3.zw;
    var _S20 : vec2<f32> = b_3.zw;
    var _S21 : bool;
    if(in_tri_0(p_4, _S18, _S19, _S20))
    {
        _S21 = true;
    }
    else
    {
        _S21 = in_tri_0(p_4, _S18, _S20, b_3.xy);
    }
    if(_S21)
    {
        return 0.0f;
    }
    var d_1 : f32 = seg_closest_0(p_4, _S18, _S19, &((*q_1)));
    var _S22 : vec2<f32> = b_3.xy;
    var e_0 : f32 = seg_closest_0(p_4, _S22, _S20, &(q1_0));
    var d_2 : f32;
    if((e_0 < d_1))
    {
        (*q_1) = q1_0;
        d_2 = e_0;
    }
    else
    {
        d_2 = d_1;
    }
    var e_1 : f32 = seg_closest_0(p_4, _S18, _S22, &(q2_0));
    if((e_1 < d_2))
    {
        (*q_1) = q2_0;
        d_2 = e_1;
    }
    var e_2 : f32 = seg_closest_0(p_4, _S19, _S20, &(q3_0));
    if((e_2 < d_2))
    {
        (*q_1) = q3_0;
        d_2 = e_2;
    }
    return sqrt(d_2);
}

fn sq_0( x_3 : f32) -> f32
{
    return x_3 * x_3;
}

fn _Texture_read_0( this_0 : texture_2d<f32>,  p_5 : vec2<u32>) -> vec4<f32>
{
    var _S23 : vec3<i32> = vec3<i32>(vec2<i32>(p_5), i32(0));
    return (textureLoad((this_0), ((_S23)).xy, ((_S23)).z));
}

@compute
@workgroup_size(8, 8, 1)
fn trail_stroke(@builtin(global_invocation_id) thread_id_0 : vec3<u32>)
{
    if((any(((thread_id_0 >= (grid_size_0.xyz))))))
    {
        return;
    }
    var cell_0 : vec2<i32> = w_0.org_0 + vec2<i32>(thread_id_0.xy);
    var _S24 : vec2<u32> = vec2<u32>((cell_0 & (vec2<i32>(w_0.mask_0))));
    var _S25 : vec2<f32> = vec2<f32>(cell_0);
    var p_6 : vec2<f32> = (_S25 + vec2<f32>(0.5f)) * vec2<f32>(w_0.texel_0);
    var hw_0 : f32 = s_0.cut_0.x;
    var _S26 : f32 = max(s_0.look_0.x, w_0.texel_0 * 0.60000002384185791f);
    var rough_0 : f32 = s_0.look_0.y;
    var _S27 : f32 = max(s_0.cut_0.y, w_0.texel_0 * 1.5f);
    var n2_0 : f32 = noise2_0(p_6 * vec2<f32>(6.3000001907348633f) + vec2<f32>(7.0f));
    var n1_0 : f32;
    var n3_0 : f32;
    if(((w_0.texel_0) < 0.079999998211860657f))
    {
        var _S28 : f32 = noise2_0(p_6 * vec2<f32>(23.0f) + vec2<f32>(3.0f));
        n1_0 = noise2_0(p_6 * vec2<f32>(15.0f));
        n3_0 = _S28;
    }
    else
    {
        n1_0 = 0.5f;
        n3_0 = 0.5f;
    }
    var jag_0 : f32 = rough_0 * ((n2_0 - 0.5f) * 0.10999999940395355f + (n1_0 - 0.5f) * 0.059999998658895493f);
    var q_2 : vec2<f32>;
    var side_0 : f32;
    var ray_0 : f32;
    var depth_0 : f32;
    var cov_0 : f32;
    var d_3 : f32;
    if(((s_0.look_0.w) > 0.5f))
    {
        var v_0 : vec2<f32> = p_6 - s_0.foot0_0.xy;
        var ax_0 : vec2<f32> = s_0.foot0_0.zw - s_0.foot0_0.xy;
        var _S29 : f32 = max(length(ax_0), 0.0010000000474974513f);
        var ax_1 : vec2<f32> = ax_0 / vec2<f32>(_S29);
        var _S30 : f32 = dot(v_0, ax_1);
        var u_0 : vec2<f32> = vec2<f32>(_S30, dot(v_0, vec2<f32>(- ax_1.y, ax_1.x)));
        u_0[i32(0)] = f32((i32(sign((_S30))))) * max(abs(_S30) - _S29, 0.0f);
        var d_4 : f32 = length(u_0) + jag_0;
        var ang_0 : f32 = atan2(v_0.y, v_0.x);
        var _S31 : f32 = 0.44999998807907104f + 1.1000000238418579f * noise2_0(vec2<f32>(ang_0 * 5.0f, 3.7000000476837158f)) * noise2_0(vec2<f32>(ang_0 * 13.0f, 9.1000003814697266f)) * 2.0f;
        var cov_1 : f32 = 1.0f - smooth_step_0(hw_0 * 0.34999999403953552f, hw_0 + _S27, d_4);
        var _S32 : f32 = s_0.cut_0.z * cov_1 * (1.0f - 0.20000000298023224f * n1_0);
        side_0 = 1.0f;
        ray_0 = _S31;
        depth_0 = _S32;
        cov_0 = cov_1;
        d_3 = d_4;
    }
    else
    {
        var d_5 : f32 = swept_0(p_6, s_0.foot0_0, s_0.foot1_0, &(q_2));
        var out_v_0 : vec2<f32>;
        if((d_5 > 9.9999997473787516e-05f))
        {
            out_v_0 = (p_6 - q_2) / vec2<f32>(d_5);
        }
        else
        {
            out_v_0 = vec2<f32>(vec2<i32>(i32(0)));
        }
        var _S33 : f32 = smooth_step_0(-0.69999998807907104f, 0.69999998807907104f, dot(out_v_0, s_0.berm_0.xy));
        var d_6 : f32 = d_5 + jag_0;
        var cov_2 : f32 = (1.0f - smooth_step_0(hw_0 - _S27 * 0.40000000596046448f, hw_0 + _S27 * 0.60000002384185791f, d_6)) * min(1.0f, (hw_0 * 2.0f + _S27) / (w_0.texel_0 * 1.2000000476837158f));
        var depth_1 : f32 = s_0.cut_0.z * cov_2 * (1.0f - rough_0 * 0.2199999988079071f * n1_0);
        var qe_0 : vec2<f32>;
        var de_0 : f32 = swept_0(p_6, s_0.edge0_0, s_0.edge1_0, &(qe_0));
        var _S34 : f32 = max(depth_1, s_0.cut_0.w * (1.0f - smooth_step_0(0.0f, w_0.texel_0 * 1.2000000476837158f, de_0)) * min(1.0f, 0.05000000074505806f / w_0.texel_0 + 0.15000000596046448f));
        side_0 = _S33;
        ray_0 = 1.0f;
        depth_0 = _S34;
        cov_0 = cov_2;
        d_3 = d_6;
    }
    var x_4 : f32 = d_3 - hw_0 - _S27 * 0.44999998807907104f - _S26 * 0.75f;
    var hgt_0 : f32 = mix(s_0.berm_0.w, s_0.berm_0.z, side_0);
    var _S35 : f32 = hgt_0 * (0.5f + 0.55000001192092896f * n1_0 + 0.2800000011920929f * n2_0 + 0.2199999988079071f * n3_0);
    if((x_4 < 0.0f))
    {
        side_0 = _S26 * 0.80000001192092896f;
    }
    else
    {
        side_0 = _S26;
    }
    var c_1 : vec4<f32> = _Texture_read_0(t_old_0, _S24);
    var _S36 : f32 = c_1.x;
    var _S37 : f32 = min(max(_S35 * exp(- sq_0(x_4 / side_0)), hgt_0 * 0.55000001192092896f * (smooth_step_0(0.60000002384185791f, 0.85000002384185791f, n3_0 * 0.55000001192092896f + n1_0 * 0.5f) * exp(- sq_0((x_4 - _S26 * 1.6000000238418579f) / (_S26 * 2.5999999046325684f))) * step(0.0f, x_4 + _S26))) * ray_0, hgt_0 * 1.3999999761581421f * (1.0f - smooth_step_0(0.019999999552965164f, 0.30000001192092896f, _S36 * 0.34999999403953552f / max(s_0.cut_0.z, 0.019999999552965164f))));
    var dith_0 : f32 = (hash21_0(_S25) - 0.5f) / 255.0f;
    var o_0 : vec4<f32>;
    o_0[i32(0)] = max(_S36, saturate(depth_0 / 0.34999999403953552f + dith_0 * step(0.001500000013038516f, depth_0)));
    o_0[i32(1)] = min(max(c_1.y, saturate(_S37 / 0.20000000298023224f + dith_0 * step(0.001500000013038516f, _S37))), 1.0f - cov_0 * 0.97000002861022949f);
    var _S38 : f32 = max(hgt_0, 0.0040000001899898052f);
    o_0[i32(2)] = max(c_1.z, saturate(max(cov_0 * s_0.look_0.z * (0.5f + 0.69999998807907104f * n3_0), saturate(_S37 / _S38) * (0.55000001192092896f + 0.44999998807907104f * n1_0) * min(1.0f, hgt_0 / 0.019999999552965164f))));
    o_0[i32(3)] = max(c_1.w, saturate(max(cov_0, _S37 / _S38 * 1.5f)));
    textureStore((t_0), (_S24), (o_0));
    return;
}

