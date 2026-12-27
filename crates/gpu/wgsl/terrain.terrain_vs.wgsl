@binding(3) @group(0) var<storage, read> nodes_0 : array<vec4<f32>>;

struct _MatrixStorage_float4x4std140_0
{
    @align(16) data_0 : array<vec4<f32>, i32(4)>,
};

struct _Array_std140_matrixx3Cfloatx2C4x2C4x3E3_0
{
    @align(16) data_1 : array<_MatrixStorage_float4x4std140_0, i32(3)>,
};

struct GpuLamp_std140_0
{
    @align(16) pos_0 : vec4<f32>,
    @align(16) color_0 : vec4<f32>,
};

struct _Array_std140_GpuLamp12_0
{
    @align(16) data_2 : array<GpuLamp_std140_0, i32(12)>,
};

struct Frame_std140_0
{
    @align(16) view_proj_0 : _MatrixStorage_float4x4std140_0,
    @align(16) view_proj_nj_0 : _MatrixStorage_float4x4std140_0,
    @align(16) prev_view_proj_nj_0 : _MatrixStorage_float4x4std140_0,
    @align(16) inv_view_proj_nj_0 : _MatrixStorage_float4x4std140_0,
    @align(16) eye_0 : vec4<f32>,
    @align(16) right_0 : vec4<f32>,
    @align(16) up_0 : vec4<f32>,
    @align(16) fwd_0 : vec4<f32>,
    @align(16) viewport_0 : vec4<f32>,
    @align(16) jitter_0 : vec4<f32>,
    @align(16) sun_dir_0 : vec4<f32>,
    @align(16) sun_color_0 : vec4<f32>,
    @align(16) zenith_0 : vec4<f32>,
    @align(16) mid_0 : vec4<f32>,
    @align(16) horizon_0 : vec4<f32>,
    @align(16) glow_0 : vec4<f32>,
    @align(16) cloud_lit_0 : vec4<f32>,
    @align(16) cloud_dark_0 : vec4<f32>,
    @align(16) fog_0 : vec4<f32>,
    @align(16) fog_sun_0 : vec4<f32>,
    @align(16) amb_up_0 : vec4<f32>,
    @align(16) amb_down_0 : vec4<f32>,
    @align(16) misc_0 : vec4<f32>,
    @align(16) wind_0 : vec4<f32>,
    @align(16) rider_0 : vec4<f32>,
    @align(16) shadow_0 : _Array_std140_matrixx3Cfloatx2C4x2C4x3E3_0,
    @align(16) splits_0 : vec4<f32>,
    @align(16) near_lamps_0 : _Array_std140_GpuLamp12_0,
    @align(16) air_0 : vec4<f32>,
    @align(16) beam_0 : array<vec4<f32>, i32(2)>,
};

@binding(1) @group(0) var<uniform> f_0 : Frame_std140_0;
struct Scene_std140_0
{
    @align(16) sh_0 : array<vec4<f32>, i32(9)>,
    @align(16) near_grid_0 : vec4<f32>,
    @align(16) near_size_0 : vec4<f32>,
    @align(16) far_grid_0 : vec4<f32>,
    @align(16) far_size_0 : vec4<f32>,
    @align(16) sunh_grid_0 : vec4<f32>,
    @align(16) sunh_size_0 : vec4<f32>,
    @align(16) tree_grid_0 : vec4<f32>,
    @align(16) tree_size_0 : vec4<f32>,
    @align(16) lamp_grid_0 : vec4<f32>,
    @align(16) lamp_size_0 : vec4<f32>,
    @align(16) fsun_grid_0 : vec4<f32>,
    @align(16) fsun_size_0 : vec4<f32>,
    @align(16) lamp_color_0 : vec4<f32>,
    @align(16) alpen_0 : vec4<f32>,
    @align(16) valley_0 : vec4<f32>,
    @align(16) focus_0 : vec4<f32>,
    @align(16) lod_0 : vec4<f32>,
    @align(16) shadow_p_0 : array<vec4<f32>, i32(3)>,
    @align(16) volume_0 : vec4<f32>,
    @align(16) groom_0 : vec4<f32>,
    @align(16) vol_size_0 : vec4<f32>,
    @align(16) extra_0 : vec4<f32>,
    @align(16) near_half_0 : vec4<f32>,
    @align(16) far_half_0 : vec4<f32>,
    @align(16) far_range_0 : vec4<f32>,
    @align(16) clouds_0 : vec4<f32>,
    @align(16) bear_0 : vec4<f32>,
    @align(16) slide_0 : array<vec4<f32>, i32(3)>,
    @align(16) rails_0 : array<vec4<f32>, i32(6)>,
};

@binding(2) @group(0) var<uniform> s_0 : Scene_std140_0;
@binding(17) @group(0) var hf_0 : texture_2d<f32>;

@binding(35) @group(0) var mount_0 : texture_2d<f32>;

@binding(2) @group(1) var s_rep0_0 : sampler;

@binding(16) @group(0) var hn_0 : texture_2d<f32>;

@binding(25) @group(0) var tr0_0 : texture_2d<f32>;

@binding(26) @group(0) var tr1_0 : texture_2d<f32>;

fn sq_0( x_0 : f32) -> f32
{
    return x_0 * x_0;
}

@id(0) override FAR_0 : bool = false;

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

fn bs_at_0( t_0 : texture_2d<f32>,  q_0 : vec2<i32>,  hi_0 : vec2<i32>) -> f32
{
    return _Texture_read_0(t_0, vec2<u32>(clamp(q_0, vec2<i32>(i32(0)), hi_0))).x;
}

fn bspline_0( t_1 : texture_2d<f32>,  g_0 : vec4<f32>,  p_1 : vec2<f32>) -> vec3<f32>
{
    var _S2 : vec2<f32> = vec2<f32>(g_0.z);
    var q_1 : vec2<f32> = (p_1 - g_0.xy) * _S2;
    var fl_0 : vec2<f32> = floor(q_1);
    var u_0 : vec2<f32> = q_1 - fl_0;
    var _S3 : vec2<i32> = vec2<i32>(i32(1));
    var _S4 : vec2<i32> = vec2<i32>(fl_0) - _S3;
    var _S5 : vec2<i32> = vec2<i32>(i32(_Texture_get_width_0(t_1)), i32(_Texture_get_height_0(t_1))) - _S3;
    var s_1 : vec2<f32> = vec2<f32>(1.0f) - u_0;
    var u2_0 : vec2<f32> = u_0 * u_0;
    var s2_0 : vec2<f32> = s_1 * s_1;
    var _S6 : vec2<f32> = vec2<f32>(6.0f);
    var w0_0 : vec2<f32> = s2_0 * s_1 / _S6;
    var _S7 : vec2<f32> = vec2<f32>(3.0f);
    var _S8 : vec2<f32> = vec2<f32>(4.0f);
    var w1_0 : vec2<f32> = (_S7 * u2_0 * u_0 - _S6 * u2_0 + _S8) / _S6;
    var w2_0 : vec2<f32> = (_S7 * s2_0 * s_1 - _S6 * s2_0 + _S8) / _S6;
    var w3_0 : vec2<f32> = u2_0 * u_0 / _S6;
    var d0_0 : vec2<f32> = vec2<f32>(-0.5f) * s2_0;
    var _S9 : vec2<f32> = vec2<f32>(2.0f);
    var d1_0 : vec2<f32> = vec2<f32>(1.5f) * u2_0 - _S9 * u_0;
    var d2_0 : vec2<f32> = vec2<f32>(-1.5f) * s2_0 + _S9 * s_1;
    var d3_0 : vec2<f32> = vec2<f32>(0.5f) * u2_0;
    var _S10 : vec4<f32> = vec4<f32>(w0_0.x, w1_0.x, w2_0.x, w3_0.x);
    var _S11 : vec4<f32> = vec4<f32>(w0_0.y, w1_0.y, w2_0.y, w3_0.y);
    var _S12 : vec4<f32> = vec4<f32>(d0_0.x, d1_0.x, d2_0.x, d3_0.x);
    var _S13 : vec4<f32> = vec4<f32>(d0_0.y, d1_0.y, d2_0.y, d3_0.y);
    var _S14 : vec3<f32> = vec3<f32>(0.0f);
    var j_0 : i32 = i32(0);
    var r_0 : vec3<f32> = _S14;
    loop
    {
        if((j_0 < i32(4)))
        {
        }
        else
        {
            break;
        }
        var v_0 : vec4<f32> = vec4<f32>(bs_at_0(t_1, _S4 + vec2<i32>(i32(0), j_0), _S5), bs_at_0(t_1, _S4 + vec2<i32>(i32(1), j_0), _S5), bs_at_0(t_1, _S4 + vec2<i32>(i32(2), j_0), _S5), bs_at_0(t_1, _S4 + vec2<i32>(i32(3), j_0), _S5));
        var a_0 : f32 = dot(_S10, v_0);
        var r_1 : vec3<f32> = r_0 + vec3<f32>(_S11[j_0] * a_0, _S11[j_0] * dot(_S12, v_0), _S13[j_0] * a_0);
        j_0 = j_0 + i32(1);
        r_0 = r_1;
    }
    return vec3<f32>(r_0.x, r_0.yz * _S2);
}

fn smooth_step_0( a_1 : f32,  b_0 : f32,  x_1 : f32) -> f32
{
    var t_2 : f32 = saturate((x_1 - a_1) / (b_0 - a_1));
    return t_2 * t_2 * (3.0f - 2.0f * t_2);
}

struct Level_0
{
     v_1 : f32,
};

fn level_0( v_2 : f32) -> Level_0
{
    var l_0 : Level_0;
    l_0.v_1 = v_2;
    return l_0;
}

fn _Texture_sample_0( this_3 : texture_2d<f32>,  s_2 : sampler,  p_2 : vec2<f32>,  l_1 : Level_0) -> vec4<f32>
{
    return (textureSampleLevel((this_3), (s_2), (p_2), (l_1.v_1)));
}

fn trail_at_0( t0_0 : texture_2d<f32>,  t1_0 : texture_2d<f32>,  w_2 : vec2<f32>,  p_3 : vec2<f32>) -> vec4<f32>
{
    var _S15 : f32 = w_2.x;
    if((_S15 >= 1.0f))
    {
        return _Texture_sample_0(t0_0, s_rep0_0, p_3 / vec2<f32>(40.959999084472656f), level_0(0.0f));
    }
    var _S16 : f32 = w_2.y;
    var c_0 : vec4<f32>;
    if((_S16 > 0.0f))
    {
        c_0 = _Texture_sample_0(t1_0, s_rep0_0, p_3 / vec2<f32>(327.67999267578125f), level_0(0.0f)) * vec4<f32>(_S16);
    }
    else
    {
        c_0 = vec4<f32>(0.0f);
    }
    if((_S15 > 0.0f))
    {
        c_0 = mix(c_0, _Texture_sample_0(t0_0, s_rep0_0, p_3 / vec2<f32>(40.959999084472656f), level_0(0.0f)), vec4<f32>(_S15));
    }
    return c_0;
}

fn trail_h_0( t_3 : vec4<f32>) -> f32
{
    return -0.34999999403953552f * t_3.x + 0.20000000298023224f * t_3.y;
}

fn x2A_0( m_0 : mat4x4<f32>,  v_3 : vec4<f32>) -> vec4<f32>
{
    return (((m_0) * (v_3)));
}

struct TV_0
{
    @builtin(position) pos_1 : vec4<f32>,
    @location(0) w_3 : vec3<f32>,
    @location(1) grad_0 : vec2<f32>,
    @location(2) cur_0 : vec4<f32>,
    @location(3) prev_0 : vec4<f32>,
    @location(4) near_edge_0 : f32,
};

fn trail_w_0( _S17 : vec2<f32>) -> vec2<f32>
{
    var d_0 : vec2<f32> = abs(_S17 - f_0.rider_0.xz);
    var _S18 : f32 = max(d_0.x, d_0.y);
    return vec2<f32>(1.0f - smooth_step_0(16.0f, 19.5f, _S18), 1.0f - smooth_step_0(135.0f, 158.0f, _S18));
}

@vertex
fn terrain_vs(@builtin(vertex_index) vid_0 : u32, @builtin(instance_index) iid_0 : u32) -> TV_0
{
    var n_0 : vec4<f32> = nodes_0[iid_0];
    var g_1 : vec2<f32> = vec2<f32>(f32(vid_0 % u32(33)), f32(vid_0 / u32(33)));
    var _S19 : f32 = n_0.z;
    var _S20 : vec2<f32> = vec2<f32>(_S19);
    var p_4 : vec2<f32> = n_0.xy + g_1 * _S20;
    var a_2 : vec2<f32> = p_4 - f_0.eye_0.xz;
    var _S21 : f32 = min(sqrt(dot(a_2, a_2) + sq_0(s_0.focus_0.w)), length(p_4 - s_0.focus_0.xz) + 2.5f);
    var _S22 : f32;
    if(FAR_0)
    {
        _S22 = s_0.lod_0.y;
    }
    else
    {
        _S22 = s_0.lod_0.x;
    }
    var r_2 : f32 = _S22 * exp2(n_0.w);
    var p_5 : vec2<f32> = p_4 - fract(g_1 * vec2<f32>(0.5f)) * vec2<f32>(2.0f) * _S20 * vec2<f32>(saturate((_S21 - r_2 * 0.81999999284744263f) / (r_2 * 0.15000000596046448f)));
    var h_2 : vec3<f32>;
    var o_0 : TV_0;
    o_0.near_edge_0 = 1.0f;
    var p_6 : vec2<f32>;
    if(FAR_0)
    {
        h_2 = bspline_0(hf_0, s_0.far_grid_0, p_5) * vec3<f32>(s_0.far_range_0.y);
        var lo_0 : vec2<f32> = s_0.near_grid_0.xy;
        var _S23 : vec2<f32> = min(p_5 - lo_0, lo_0 + (s_0.near_size_0.xy - vec2<f32>(1.0f)) * vec2<f32>(s_0.near_grid_0.w) - p_5);
        var _S24 : f32 = min(_S23.x, _S23.y);
        var _S25 : f32 = h_2[i32(0)] + s_0.far_range_0.x - (0.60000002384185791f * smooth_step_0(2.0f, 12.0f, _S24) + 14.0f * smooth_step_0(30.0f, 90.0f, _S24));
        h_2[i32(0)] = _S25;
        h_2[i32(0)] = _S25 + smooth_step_0(0.89999997615814209f, 0.60000002384185791f, normalize(vec3<f32>(- h_2.y, 1.0f, - h_2.z)).y) * (_Texture_sample_0(mount_0, s_rep0_0, p_5 / vec2<f32>(1100.0f), level_0(2.0f)).z - 0.5f) * 95.0f * smooth_step_0(20.0f, 260.0f, - _S24);
        p_6 = p_5;
    }
    else
    {
        var lo_1 : vec2<f32> = s_0.near_grid_0.xy;
        var hi_1 : vec2<f32> = lo_1 + (s_0.near_size_0.xy - vec2<f32>(1.0f)) * vec2<f32>(s_0.near_grid_0.w);
        var p_7 : vec2<f32> = clamp(p_5, lo_1, hi_1);
        h_2 = bspline_0(hn_0, s_0.near_grid_0, p_7);
        var _S26 : vec2<f32> = min(p_7 - lo_1, hi_1 - p_7);
        o_0.near_edge_0 = min(_S26.x, _S26.y);
        var _S27 : bool;
        if(((s_0.lod_0.w) > 0.0f))
        {
            _S27 = (_S19 < 0.60000002384185791f);
        }
        else
        {
            _S27 = false;
        }
        if(_S27)
        {
            h_2[i32(0)] = h_2[i32(0)] + trail_h_0(trail_at_0(tr0_0, tr1_0, trail_w_0(p_7), p_7));
        }
        p_6 = p_7;
    }
    var _S28 : vec3<f32> = vec3<f32>(p_6.x, h_2.x, p_6.y);
    o_0.w_3 = _S28;
    o_0.grad_0 = h_2.yz;
    var _S29 : vec4<f32> = vec4<f32>(_S28, 1.0f);
    o_0.pos_1 = x2A_0(mat4x4<f32>(f_0.view_proj_0.data_0[i32(0)][i32(0)], f_0.view_proj_0.data_0[i32(0)][i32(1)], f_0.view_proj_0.data_0[i32(0)][i32(2)], f_0.view_proj_0.data_0[i32(0)][i32(3)], f_0.view_proj_0.data_0[i32(1)][i32(0)], f_0.view_proj_0.data_0[i32(1)][i32(1)], f_0.view_proj_0.data_0[i32(1)][i32(2)], f_0.view_proj_0.data_0[i32(1)][i32(3)], f_0.view_proj_0.data_0[i32(2)][i32(0)], f_0.view_proj_0.data_0[i32(2)][i32(1)], f_0.view_proj_0.data_0[i32(2)][i32(2)], f_0.view_proj_0.data_0[i32(2)][i32(3)], f_0.view_proj_0.data_0[i32(3)][i32(0)], f_0.view_proj_0.data_0[i32(3)][i32(1)], f_0.view_proj_0.data_0[i32(3)][i32(2)], f_0.view_proj_0.data_0[i32(3)][i32(3)]), _S29);
    o_0.cur_0 = x2A_0(mat4x4<f32>(f_0.view_proj_nj_0.data_0[i32(0)][i32(0)], f_0.view_proj_nj_0.data_0[i32(0)][i32(1)], f_0.view_proj_nj_0.data_0[i32(0)][i32(2)], f_0.view_proj_nj_0.data_0[i32(0)][i32(3)], f_0.view_proj_nj_0.data_0[i32(1)][i32(0)], f_0.view_proj_nj_0.data_0[i32(1)][i32(1)], f_0.view_proj_nj_0.data_0[i32(1)][i32(2)], f_0.view_proj_nj_0.data_0[i32(1)][i32(3)], f_0.view_proj_nj_0.data_0[i32(2)][i32(0)], f_0.view_proj_nj_0.data_0[i32(2)][i32(1)], f_0.view_proj_nj_0.data_0[i32(2)][i32(2)], f_0.view_proj_nj_0.data_0[i32(2)][i32(3)], f_0.view_proj_nj_0.data_0[i32(3)][i32(0)], f_0.view_proj_nj_0.data_0[i32(3)][i32(1)], f_0.view_proj_nj_0.data_0[i32(3)][i32(2)], f_0.view_proj_nj_0.data_0[i32(3)][i32(3)]), _S29);
    o_0.prev_0 = x2A_0(mat4x4<f32>(f_0.prev_view_proj_nj_0.data_0[i32(0)][i32(0)], f_0.prev_view_proj_nj_0.data_0[i32(0)][i32(1)], f_0.prev_view_proj_nj_0.data_0[i32(0)][i32(2)], f_0.prev_view_proj_nj_0.data_0[i32(0)][i32(3)], f_0.prev_view_proj_nj_0.data_0[i32(1)][i32(0)], f_0.prev_view_proj_nj_0.data_0[i32(1)][i32(1)], f_0.prev_view_proj_nj_0.data_0[i32(1)][i32(2)], f_0.prev_view_proj_nj_0.data_0[i32(1)][i32(3)], f_0.prev_view_proj_nj_0.data_0[i32(2)][i32(0)], f_0.prev_view_proj_nj_0.data_0[i32(2)][i32(1)], f_0.prev_view_proj_nj_0.data_0[i32(2)][i32(2)], f_0.prev_view_proj_nj_0.data_0[i32(2)][i32(3)], f_0.prev_view_proj_nj_0.data_0[i32(3)][i32(0)], f_0.prev_view_proj_nj_0.data_0[i32(3)][i32(1)], f_0.prev_view_proj_nj_0.data_0[i32(3)][i32(2)], f_0.prev_view_proj_nj_0.data_0[i32(3)][i32(3)]), _S29);
    return o_0;
}

