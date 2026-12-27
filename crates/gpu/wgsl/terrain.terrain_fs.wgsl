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

@binding(65) @group(0) var<uniform> f_0 : Frame_std140_0;
@binding(100) @group(0) var Maps_blue_0 : texture_2d<f32>;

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

@binding(66) @group(0) var<uniform> s_0 : Scene_std140_0;
@binding(93) @group(0) var Maps_far_grad_0 : texture_2d<f32>;

@binding(3) @group(1) var s_cl_0 : sampler;

@binding(99) @group(0) var Maps_mount_0 : texture_2d<f32>;

@binding(1) @group(1) var s_two_0 : sampler;

@binding(84) @group(0) var Maps_noise_0 : texture_2d<f32>;

@binding(95) @group(0) var Maps_cover_0 : texture_2d<f32>;

@binding(94) @group(0) var Maps_far_sun_0 : texture_2d<f32>;

@binding(4) @group(1) var s_cl0_0 : sampler;

@binding(85) @group(0) var Maps_near_grad_0 : texture_2d<f32>;

@binding(86) @group(0) var Maps_surface_0 : texture_2d<f32>;

@binding(83) @group(0) var Maps_detail_0 : texture_2d<f32>;

@binding(0) @group(1) var s_rep_0 : sampler;

@binding(69) @group(0) var<storage, read> groom_1 : array<vec2<f32>>;

@binding(2) @group(1) var s_rep0_0 : sampler;

@binding(89) @group(0) var Maps_tr0_0 : texture_2d<f32>;

@binding(90) @group(0) var Maps_tr1_0 : texture_2d<f32>;

@binding(87) @group(0) var Maps_sun_h_0 : texture_2d<f32>;

@binding(88) @group(0) var Maps_tree_h_0 : texture_2d<f32>;

@binding(6) @group(1) var s_near_0 : sampler;

@binding(5) @group(1) var s_cmp_0 : sampler_comparison;

@binding(82) @group(0) var Maps_shadow_0 : texture_depth_2d_array;

@binding(91) @group(0) var Maps_lamp_map_0 : texture_2d<f32>;

@binding(92) @group(0) var Maps_lamp_dir_0 : texture_2d<f32>;

@binding(68) @group(0) var<storage, read> body_0 : array<vec4<f32>>;

fn _Texture_read_0( this_0 : texture_2d<f32>,  p_0 : vec2<u32>) -> vec4<f32>
{
    var _S1 : vec3<i32> = vec3<i32>(vec2<i32>(p_0), i32(0));
    return (textureLoad((this_0), ((_S1)).xy, ((_S1)).z));
}

fn blue_0( bn_0 : texture_2d<f32>,  px_0 : vec2<f32>,  frame_0 : f32) -> f32
{
    return fract(_Texture_read_0(bn_0, (vec2<u32>(px_0) & (vec2<u32>(u32(63))))).x + ((((frame_0)) % ((128.0f)))) * 0.6180340051651001f);
}

@id(0) override FAR_0 : bool = false;

fn grid_uv_0( g_0 : vec4<f32>,  s_1 : vec4<f32>,  p_1 : vec2<f32>) -> vec2<f32>
{
    return ((p_1 - g_0.xy) * vec2<f32>(g_0.z) + vec2<f32>(0.5f)) * s_1.zw;
}

struct Bias_0
{
     v_0 : f32,
};

fn bias_0( v_1 : f32) -> Bias_0
{
    var l_0 : Bias_0;
    l_0.v_0 = v_1;
    return l_0;
}

fn _Texture_sample_0( this_1 : texture_2d<f32>,  s_2 : sampler,  p_2 : vec2<f32>,  l_1 : Bias_0) -> vec4<f32>
{
    return (textureSampleBias((this_1), (s_2), (p_2), (l_1.v_0)));
}

fn smooth_step_0( a_0 : f32,  b_0 : f32,  x_0 : f32) -> f32
{
    var t_0 : f32 = saturate((x_0 - a_0) / (b_0 - a_0));
    return t_0 * t_0 * (3.0f - 2.0f * t_0);
}

fn unpack_0( t_1 : vec4<f32>,  range_0 : f32) -> vec4<f32>
{
    return vec4<f32>((t_1.xy - vec2<f32>(0.5004887580871582f)) * vec2<f32>((2.0f * range_0)), t_1.z, 0.0f);
}

fn rock_albedo_0( p_3 : vec3<f32>,  bias_1 : f32) -> vec3<f32>
{
    var _S2 : f32 = dot(p_3.xz, vec2<f32>(0.80000001192092896f, 0.60000002384185791f));
    var _S3 : f32 = p_3.y;
    var _S4 : Bias_0 = bias_0(bias_1);
    return mix(vec3<f32>(0.12999999523162842f, 0.10499999672174454f, 0.10999999940395355f), vec3<f32>(0.27000001072883606f, 0.21500000357627869f, 0.20000000298023224f), vec3<f32>(saturate(_Texture_sample_0(Maps_noise_0, s_two_0, vec2<f32>(_S2 * 0.0099999997764825821f, _S3 * 0.054999999701976776f), _S4).x * 1.5f - 0.25f))) * vec3<f32>((0.62000000476837158f + 0.69999998807907104f * _Texture_sample_0(Maps_noise_0, s_two_0, vec2<f32>(_S2, _S3) * vec2<f32>(0.10999999940395355f), _S4).z));
}

fn half_uv_0( g_1 : vec4<f32>,  s_3 : vec4<f32>,  p_4 : vec2<f32>) -> vec2<f32>
{
    var _S5 : vec2<f32> = vec2<f32>(0.5f);
    return ((p_4 - g_1.xy) * vec2<f32>(g_1.z) * _S5 + _S5) * s_3.zw;
}

fn _Texture_sample_1( this_2 : texture_2d<f32>,  s_4 : sampler,  p_5 : vec2<f32>) -> vec4<f32>
{
    return (textureSample((this_2), (s_4), (p_5)));
}

fn hu_0( x_1 : u32) -> u32
{
    var _S6 : u32 = ((x_1 ^ (((x_1 >> (u32(16))))))) * u32(2146121005);
    var _S7 : u32 = ((_S6 ^ (((_S6 >> (u32(15))))))) * u32(2221713035);
    return (_S7 ^ (((_S7 >> (u32(16))))));
}

fn hash24_0( p_6 : vec2<f32>) -> vec4<f32>
{
    var _S8 : vec2<i32> = vec2<i32>(floor(p_6));
    var a_1 : u32 = hu_0(((u32(_S8.x) * u32(1597334673)) ^ ((hu_0(u32(_S8.y) * u32(3812015801) + u32(177))))));
    var b_1 : u32 = hu_0(a_1 + u32(11));
    var c_0 : u32 = hu_0(b_1 + u32(11));
    return vec4<f32>(f32(a_1), f32(b_1), f32(c_0), f32(hu_0(c_0 + u32(11)))) * vec4<f32>(2.32830643653869629e-10f);
}

fn horizon_vis_0( sun_tan_0 : f32,  h_0 : f32,  w_0 : f32) -> f32
{
    return smooth_step_0(- w_0, w_0, sun_tan_0 - h_0);
}

@id(2) override SUN_0 : bool = false;

fn pow5_0( x_2 : f32) -> f32
{
    var a_2 : f32 = x_2 * x_2;
    return a_2 * a_2 * x_2;
}

fn ggx_0( nh_0 : f32,  r_0 : f32) -> f32
{
    var a_3 : f32 = r_0 * r_0;
    var a2_0 : f32 = a_3 * a_3;
    var d_0 : f32 = nh_0 * nh_0 * (a2_0 - 1.0f) + 1.0f;
    return a2_0 / (3.1415927410125732f * d_0 * d_0);
}

fn x2A_0( m_0 : mat2x2<f32>,  v_2 : vec2<f32>) -> vec2<f32>
{
    return (((m_0) * (v_2)));
}

fn sq_0( x_3 : f32) -> f32
{
    return x_3 * x_3;
}

struct Level_0
{
     v_3 : f32,
};

fn level_0( v_4 : f32) -> Level_0
{
    var l_2 : Level_0;
    l_2.v_3 = v_4;
    return l_2;
}

fn _Texture_sample_2( this_3 : texture_2d<f32>,  s_5 : sampler,  p_7 : vec2<f32>,  l_3 : Level_0) -> vec4<f32>
{
    return (textureSampleLevel((this_3), (s_5), (p_7), (l_3.v_3)));
}

fn trail_at_0( t0_0 : texture_2d<f32>,  t1_0 : texture_2d<f32>,  w_1 : vec2<f32>,  p_8 : vec2<f32>) -> vec4<f32>
{
    var _S9 : f32 = w_1.x;
    if((_S9 >= 1.0f))
    {
        return _Texture_sample_2(t0_0, s_rep0_0, p_8 / vec2<f32>(40.959999084472656f), level_0(0.0f));
    }
    var _S10 : f32 = w_1.y;
    var c_1 : vec4<f32>;
    if((_S10 > 0.0f))
    {
        c_1 = _Texture_sample_2(t1_0, s_rep0_0, p_8 / vec2<f32>(327.67999267578125f), level_0(0.0f)) * vec4<f32>(_S10);
    }
    else
    {
        c_1 = vec4<f32>(0.0f);
    }
    if((_S9 > 0.0f))
    {
        c_1 = mix(c_1, _Texture_sample_2(t0_0, s_rep0_0, p_8 / vec2<f32>(40.959999084472656f), level_0(0.0f)), vec4<f32>(_S9));
    }
    return c_1;
}

fn trail_h_0( t_2 : vec4<f32>) -> f32
{
    return -0.34999999403953552f * t_2.x + 0.20000000298023224f * t_2.y;
}

fn x2A_1( m_1 : mat4x4<f32>,  v_5 : vec4<f32>) -> vec4<f32>
{
    return (((m_1) * (v_5)));
}

fn _Texture_sample_3( this_4 : texture_depth_2d_array,  s_6 : sampler,  p_9 : vec2<f32>,  c_2 : u32) -> f32
{
    var _S11 : vec3<f32> = vec3<f32>(p_9, f32(c_2));
    return (textureSampleLevel((this_4), (s_near_0), ((_S11)).xy, i32(((_S11)).z),  0i));
}

fn _Texture_sample_compare_0( this_5 : texture_depth_2d_array,  s_7 : sampler_comparison,  p_10 : vec2<f32>,  c_3 : u32,  z_0 : f32) -> f32
{
    var _S12 : vec3<f32> = vec3<f32>(p_10, f32(c_3));
    return (textureSampleCompareLevel((this_5), (s_7), ((_S12)).xy, i32(((_S12)).z), (z_0)));
}

fn glint_layer_0( p_11 : vec2<f32>,  cs_0 : f32,  v_6 : vec3<f32>,  l_4 : vec3<f32>,  px_1 : f32) -> f32
{
    var _S13 : vec2<f32> = vec2<f32>(cs_0);
    var g_2 : vec2<f32> = p_11 / _S13;
    var h_1 : vec4<f32> = hash24_0(g_2);
    if(((h_1.x) < 0.80000001192092896f))
    {
        return 0.0f;
    }
    var _S14 : vec2<f32> = vec2<f32>(0.5f);
    var d_1 : vec2<f32> = (fract(g_2) - _S14 - (h_1.yz - _S14) * _S14) * _S13;
    var _S15 : f32 = max(px_1 * 0.94999998807907104f, cs_0 * 0.23999999463558197f);
    var q_0 : vec4<f32> = hash24_0(g_2 + vec2<f32>(711.0f));
    var _S16 : f32 = max(dot(normalize(vec3<f32>(q_0.x * 2.0f - 1.0f, q_0.y * 1.3999999761581421f + 0.15000000596046448f, q_0.z * 2.0f - 1.0f)), normalize(v_6 + l_4)), 0.0f);
    var a_4 : f32 = _S16 * _S16;
    var a_5 : f32 = a_4 * a_4;
    var a_6 : f32 = a_5 * a_5;
    var a_7 : f32 = a_6 * a_6;
    var a_8 : f32 = a_7 * a_7;
    var _S17 : f32 = q_0.w;
    return exp(- dot(d_1, d_1) / (_S15 * _S15)) * a_8 * a_8 * (0.40000000596046448f + 1.6000000238418579f * _S17 * _S17);
}

fn glints_0( p_12 : vec2<f32>,  v_7 : vec3<f32>,  l_5 : vec3<f32>,  t_3 : f32) -> f32
{
    var px_2 : f32 = t_3 * 0.0010999999940395355f;
    var e_0 : f32 = log2(max(px_2, 0.0012000000569969416f) * 2.5999999046325684f);
    var lv_0 : f32 = floor(e_0);
    var k_0 : f32 = e_0 - lv_0;
    return glint_layer_0(p_12, exp2(lv_0), v_7, l_5, px_2) * (1.0f - k_0) + glint_layer_0(p_12 + vec2<f32>(37.700000762939453f), exp2(lv_0 + 1.0f), v_7, l_5, px_2) * k_0;
}

@id(1) override LAMPS_0 : bool = false;

fn caps_occ_0( p_13 : vec3<f32>,  d_2 : vec3<f32>,  len_0 : f32,  a_9 : vec3<f32>,  b_2 : vec3<f32>,  r_1 : f32) -> f32
{
    var v_8 : vec3<f32> = b_2 - a_9;
    var w_2 : vec3<f32> = p_13 - a_9;
    var bb_0 : f32 = dot(d_2, v_8);
    var dd_0 : f32 = dot(d_2, w_2);
    var e_1 : f32 = dot(v_8, w_2);
    var D_0 : f32 = dot(v_8, v_8) - bb_0 * bb_0;
    var _S18 : f32;
    if((D_0 > 9.9999997473787516e-05f))
    {
        _S18 = (e_1 - bb_0 * dd_0) / D_0;
    }
    else
    {
        _S18 = 0.0f;
    }
    var _S19 : vec3<f32> = a_9 + v_8 * vec3<f32>(clamp(_S18, 0.0f, 1.0f));
    var sc_0 : f32 = clamp(dot(_S19 - p_13, d_2), 0.0f, len_0);
    var pen_0 : f32 = 0.029999999329447746f + sc_0 * 0.05000000074505806f;
    return smooth_step_0(r_1 - pen_0, r_1 + pen_0, length(p_13 + d_2 * vec3<f32>(sc_0) - _S19));
}

@id(3) override BEAM_0 : bool = false;

fn beam_nl_0( n_0 : vec3<f32>,  d_3 : vec3<f32>) -> f32
{
    return max((dot(n_0, d_3) + 0.34000000357627869f) / 1.3400000333786011f, 0.0f);
}

struct GOut_0
{
    @location(0) color_1 : vec4<f32>,
    @location(1) motion_0 : vec2<f32>,
    @location(2) depth_0 : f32,
};

struct pixelInput_0
{
    @location(0) w_3 : vec3<f32>,
    @location(1) grad_0 : vec2<f32>,
    @location(2) cur_0 : vec4<f32>,
    @location(3) prev_0 : vec4<f32>,
    @location(4) near_edge_0 : f32,
};

struct Surf_0
{
     albedo_0 : vec3<f32>,
     rough_0 : f32,
     snow_0 : f32,
     sheen_0 : f32,
     sss_0 : f32,
     ao_0 : f32,
     emissive_0 : vec3<f32>,
};

fn sky_irr_0( _S20 : vec3<f32>) -> vec3<f32>
{
    var _S21 : f32 = _S20.y;
    var _S22 : f32 = _S20.z;
    var _S23 : f32 = _S20.x;
    return max(s_0.sh_0[i32(0)].xyz + s_0.sh_0[i32(1)].xyz * vec3<f32>(_S21) + s_0.sh_0[i32(2)].xyz * vec3<f32>(_S22) + s_0.sh_0[i32(3)].xyz * vec3<f32>(_S23) + s_0.sh_0[i32(4)].xyz * vec3<f32>((_S23 * _S21)) + s_0.sh_0[i32(5)].xyz * vec3<f32>((_S21 * _S22)) + s_0.sh_0[i32(6)].xyz * vec3<f32>((3.0f * _S22 * _S22 - 1.0f)) + s_0.sh_0[i32(7)].xyz * vec3<f32>((_S23 * _S22)) + s_0.sh_0[i32(8)].xyz * vec3<f32>((_S23 * _S23 - _S21 * _S21)), vec3<f32>(0.0f));
}

fn sun_light_0( _S24 : Surf_0,  _S25 : vec3<f32>,  _S26 : vec3<f32>,  _S27 : f32) -> vec3<f32>
{
    var l_6 : vec3<f32> = f_0.sun_dir_0.xyz;
    var nl_0 : f32 = dot(_S25, l_6);
    var _S28 : f32 = max(nl_0, 0.0f);
    var h_2 : vec3<f32> = normalize(_S26 + l_6);
    var fr_0 : f32 = 1.0f - max(dot(_S25, _S26), 0.0f);
    return f_0.sun_color_0.xyz * vec3<f32>(_S27) * (_S24.albedo_0 * vec3<f32>((mix(_S28, max((nl_0 + 0.2800000011920929f) / 1.2799999713897705f, 0.0f), _S24.sss_0) / 3.1415927410125732f)) + vec3<f32>((ggx_0(max(dot(_S25, h_2), 0.0f), _S24.rough_0) * (0.029999999329447746f + 0.97000002861022949f * pow5_0(1.0f - max(dot(_S26, h_2), 0.0f))) * 0.25f * _S28)) + vec3<f32>((_S24.sheen_0 * (fr_0 * fr_0 * fr_0) * 0.34999999403953552f)) * sqrt(_S24.albedo_0));
}

fn trail_w_0( _S29 : vec2<f32>) -> vec2<f32>
{
    var d_4 : vec2<f32> = abs(_S29 - f_0.rider_0.xz);
    var _S30 : f32 = max(d_4.x, d_4.y);
    return vec2<f32>(1.0f - smooth_step_0(16.0f, 19.5f, _S30), 1.0f - smooth_step_0(135.0f, 158.0f, _S30));
}

fn cascade_pos_0( _S31 : vec3<f32>,  _S32 : vec3<f32>,  _S33 : f32) -> vec4<f32>
{
    var c_4 : i32 = i32(0);
    loop
    {
        if((c_4 < i32(3)))
        {
        }
        else
        {
            break;
        }
        var q_1 : vec3<f32> = x2A_1(mat4x4<f32>(f_0.shadow_0.data_1[c_4].data_0[i32(0)][i32(0)], f_0.shadow_0.data_1[c_4].data_0[i32(0)][i32(1)], f_0.shadow_0.data_1[c_4].data_0[i32(0)][i32(2)], f_0.shadow_0.data_1[c_4].data_0[i32(0)][i32(3)], f_0.shadow_0.data_1[c_4].data_0[i32(1)][i32(0)], f_0.shadow_0.data_1[c_4].data_0[i32(1)][i32(1)], f_0.shadow_0.data_1[c_4].data_0[i32(1)][i32(2)], f_0.shadow_0.data_1[c_4].data_0[i32(1)][i32(3)], f_0.shadow_0.data_1[c_4].data_0[i32(2)][i32(0)], f_0.shadow_0.data_1[c_4].data_0[i32(2)][i32(1)], f_0.shadow_0.data_1[c_4].data_0[i32(2)][i32(2)], f_0.shadow_0.data_1[c_4].data_0[i32(2)][i32(3)], f_0.shadow_0.data_1[c_4].data_0[i32(3)][i32(0)], f_0.shadow_0.data_1[c_4].data_0[i32(3)][i32(1)], f_0.shadow_0.data_1[c_4].data_0[i32(3)][i32(2)], f_0.shadow_0.data_1[c_4].data_0[i32(3)][i32(3)]), vec4<f32>(_S31 + _S32 * vec3<f32>(s_0.shadow_p_0[c_4].x), 1.0f)).xyz;
        var e_2 : vec2<f32> = abs(q_1.xy - vec2<f32>(0.5f));
        if(((max(e_2.x, e_2.y)) < (0.49500000476837158f - 0.05000000074505806f * _S33)))
        {
            return vec4<f32>(q_1, f32(c_4));
        }
        c_4 = c_4 + i32(1);
    }
    return vec4<f32>(0.0f, 0.0f, 0.0f, -1.0f);
}

fn shadow_soft_0( _S34 : texture_depth_2d_array,  _S35 : vec4<f32>,  _S36 : f32,  _S37 : i32) -> f32
{
    var _S38 : f32 = _S35.w;
    if((_S38 < 0.0f))
    {
        return 1.0f;
    }
    var c_5 : u32 = u32(_S38);
    var sp_0 : vec4<f32> = s_0.shadow_p_0[c_5];
    var z_1 : f32 = _S35.z;
    if((z_1 >= 1.0f))
    {
        return 1.0f;
    }
    var a_10 : f32 = _S36 * 6.2831854820251465f;
    var sa_0 : f32 = sin(a_10);
    var ca_0 : f32 = cos(a_10);
    var r_2 : mat2x2<f32> = mat2x2<f32>(vec2<f32>(ca_0, sa_0), vec2<f32>(- sa_0, ca_0));
    var _S39 : f32 = sp_0.w;
    var _S40 : f32 = sp_0.y;
    var sr_0 : vec2<f32> = x2A_0(r_2, vec2<f32>(max(_S39 * 2.0f, 0.34999999403953552f) / _S40, 0.0f));
    var _S41 : vec2<f32> = _S35.xy;
    var _S42 : vec2<f32> = sr_0.yx * vec2<f32>(-0.5f, 0.5f);
    var zb_0 : vec4<f32> = vec4<f32>(_Texture_sample_3(_S34, s_cl0_0, _S41 + sr_0, c_5), _Texture_sample_3(_S34, s_cl0_0, _S41 - sr_0, c_5), _Texture_sample_3(_S34, s_cl0_0, _S41 + _S42, c_5), _Texture_sample_3(_S34, s_cl0_0, _S41 - _S42, c_5));
    var bl_0 : vec4<f32> = step(zb_0, vec4<f32>(z_1));
    var nb_0 : f32 = dot(bl_0, vec4<f32>(1.0f));
    var gap_0 : f32;
    if((nb_0 > 0.0f))
    {
        gap_0 = (z_1 - dot(zb_0, bl_0) / nb_0) * sp_0.z;
    }
    else
    {
        gap_0 = 0.0f;
    }
    var _S43 : f32 = clamp(gap_0 * 0.016000000759959221f, _S39, 0.89999997615814209f) / _S40;
    var i_0 : i32 = i32(0);
    var v_9 : f32 = 0.0f;
    loop
    {
        if((i_0 < _S37))
        {
        }
        else
        {
            break;
        }
        var _S44 : vec2<f32> = vec2<f32>(0.0f, 0.35400000214576721f);
        var _S45 : vec2<f32> = vec2<f32>(-0.45100000500679016f, -0.41299998760223389f);
        var _S46 : vec2<f32> = vec2<f32>(0.043999999761581421f, 0.55900001525878906f) * vec2<f32>(1.0499999523162842f);
        var _S47 : vec2<f32> = vec2<f32>(0.54100000858306885f, -0.70499998331069946f) * vec2<f32>(0.80000001192092896f);
        var _S48 : vec2<f32> = vec2<f32>(-0.86000001430511475f, 0.27000001072883606f) * vec2<f32>(0.89999997615814209f);
        var _S49 : vec2<f32> = vec2<f32>(0.87999999523162842f, 0.30000001192092896f) * vec2<f32>(0.92000001668930054f);
        var _S50 : vec2<f32> = vec2<f32>(-0.20000000298023224f, -0.93000000715255737f);
        var _S51 : vec2<f32> = vec2<f32>(0.33000001311302185f, 0.92000001668930054f);
        var DISC_0 : array<vec2<f32>, i32(8)> = array<vec2<f32>, i32(8)>( _S44, _S45, _S46, _S47, _S48, _S49, _S50, _S51 );
        var v_10 : f32 = v_9 + _Texture_sample_compare_0(_S34, s_cmp_0, _S41 + x2A_0(r_2, DISC_0[i_0]) * vec2<f32>(_S43), c_5, z_1);
        i_0 = i_0 + i32(1);
        v_9 = v_10;
    }
    return v_9 / f32(_S37);
}

fn lamp_wave_0( _S52 : f32) -> f32
{
    return smooth_step_0(0.0f, 0.019999999552965164f, f_0.misc_0.x - _S52);
}

fn beam_at_0( _S53 : vec3<f32>) -> vec4<f32>
{
    var d_5 : vec3<f32> = f_0.beam_0[i32(0)].xyz - _S53;
    var r2_0 : f32 = dot(d_5, d_5) + 0.0099999997764825821f;
    var d_6 : vec3<f32> = d_5 * vec3<f32>(inverseSqrt(r2_0));
    var c_6 : f32 = dot(- d_6, f_0.beam_0[i32(1)].xyz);
    return vec4<f32>(d_6, f_0.beam_0[i32(0)].w * (0.20000000298023224f * smooth_step_0(0.72000002861022949f, 0.97000002861022949f, c_6) + 0.80000001192092896f * smooth_step_0(f_0.beam_0[i32(1)].w, 0.99400001764297485f, c_6)) / (1.0f + r2_0 / 484.0f) * (1.0f - smooth_step_0(4200.0f, 9800.0f, r2_0)));
}

fn motion_px_0( _S54 : vec4<f32>,  _S55 : vec4<f32>) -> vec2<f32>
{
    return (_S55.xy / vec2<f32>(_S55.w) - _S54.xy / vec2<f32>(_S54.w)) * vec2<f32>(0.5f, -0.5f) * f_0.viewport_0.xy;
}

@fragment
fn terrain_fs( _S56 : pixelInput_0, @builtin(position) pos_1 : vec4<f32>) -> GOut_0
{
    var ev_0 : vec3<f32> = f_0.eye_0.xyz - _S56.w_3;
    var t_4 : f32 = length(ev_0);
    var v_11 : vec3<f32> = ev_0 / vec3<f32>(t_4);
    var noise_0 : f32 = blue_0(Maps_blue_0, pos_1.xy, f_0.jitter_0.z);
    var mb_0 : f32 = s_0.lod_0.z;
    var _S57 : f32 = _S56.w_3.y;
    var alt_0 : f32 = _S57 - s_0.valley_0.x;
    var rk_0 : f32;
    var rad_0 : vec3<f32>;
    if(FAR_0)
    {
        var _S58 : vec2<f32> = _S56.w_3.xz;
        var _S59 : Bias_0 = bias_0(mb_0);
        var g_3 : vec2<f32> = _Texture_sample_0(Maps_far_grad_0, s_cl_0, grid_uv_0(s_0.far_grid_0, s_0.far_size_0, _S58), _S59).xy;
        var steep_0 : f32 = smooth_step_0(0.89999997615814209f, 0.60000002384185791f, inverseSqrt(1.0f + dot(g_3, g_3)));
        var d1_0 : vec3<f32> = unpack_0(_Texture_sample_0(Maps_mount_0, s_two_0, _S58 / vec2<f32>(1100.0f), _S59), 32.0f).xyz;
        var _S60 : vec2<f32> = _S56.w_3.zx;
        var d2_0 : vec3<f32> = unpack_0(_Texture_sample_0(Maps_mount_0, s_two_0, _S60 / vec2<f32>(230.0f) + vec2<f32>(0.37000000476837158f), _S59), 32.0f).xyz;
        var g_4 : vec2<f32> = g_3 + (d1_0.xy * vec2<f32>(0.086363635957241058f) * vec2<f32>((0.11999999731779099f + 0.87999999523162842f * steep_0)) + vec2<f32>(d2_0.y, d2_0.x) * vec2<f32>(0.060869563370943069f) * vec2<f32>((0.20000000298023224f + 0.80000001192092896f * steep_0)));
        var n_1 : vec3<f32> = normalize(vec3<f32>(- g_4.x, 1.0f, - g_4.y));
        var nz_0 : f32 = _Texture_sample_0(Maps_noise_0, s_two_0, _S58 * vec2<f32>(0.0015999999595806003f), _S59).x;
        var nz2_0 : f32 = _Texture_sample_0(Maps_noise_0, s_two_0, _S60 * vec2<f32>(0.0074999998323619366f), _S59).x;
        var _S61 : f32 = n_1.y;
        var rk_1 : f32 = smooth_step_0(0.69999998807907104f, 0.55000001192092896f, _S61 + 0.20000000298023224f * (nz_0 - 0.5f) + 0.15999999642372131f * (nz2_0 - 0.5f));
        if((rk_1 > 0.0099999997764825821f))
        {
            var side_0 : f32 = dot(_S58, vec2<f32>(0.80000001192092896f, 0.60000002384185791f));
            rk_0 = rk_1 * (1.0f - 0.92000001668930054f * (smooth_step_0(0.43999999761581421f, 0.60000002384185791f, _Texture_sample_0(Maps_noise_0, s_two_0, vec2<f32>(side_0 * 0.002099999925121665f + _S57 * 0.0010999999940395355f, _S57 * 0.004999999888241291f - side_0 * 0.000699999975040555f), _S59).x * 0.55000001192092896f + _Texture_sample_0(Maps_noise_0, s_two_0, vec2<f32>(side_0 * 0.010499999858438969f - _S57 * 0.0030000000260770321f, _S57 * 0.017000000923871994f + side_0 * 0.0020000000949949026f), _S59).x * 0.44999998807907104f + (0.5f - d1_0.z) * 0.80000001192092896f + (0.44999998807907104f - d2_0.z) * 0.44999998807907104f) * smooth_step_0(0.15999999642372131f, 0.40000000596046448f, _S61)));
        }
        else
        {
            rk_0 = rk_1;
        }
        var u_0 : Surf_0;
        u_0.albedo_0 = vec3<f32>(0.89999997615814209f, 0.92500001192092896f, 0.95999997854232788f);
        var _S62 : f32 = 1.0f - rk_0;
        u_0.sss_0 = 0.34999999403953552f * _S62;
        u_0.rough_0 = 0.62000000476837158f;
        u_0.sheen_0 = 0.0f;
        u_0.ao_0 = 1.0f;
        u_0.emissive_0 = vec3<f32>(0.0f);
        u_0.snow_0 = _S62;
        if((rk_0 > 0.0099999997764825821f))
        {
            u_0.albedo_0 = mix(u_0.albedo_0, rock_albedo_0(_S56.w_3 * vec3<f32>(0.11999999731779099f), mb_0), vec3<f32>(rk_0));
        }
        var cov_0 : f32 = _Texture_sample_1(Maps_cover_0, s_cl_0, half_uv_0(s_0.far_grid_0, s_0.far_half_0, _S58)).x * smooth_step_0(900.0f, 2100.0f, t_4);
        if((cov_0 > 0.0099999997764825821f))
        {
            var c_7 : vec2<f32> = _S58 / vec2<f32>(13.0f) + vec2<f32>(nz_0, nz2_0) * vec2<f32>(11.0f);
            var h_3 : vec4<f32> = hash24_0(c_7);
            var _S63 : vec2<f32> = vec2<f32>(0.5f);
            var tr_0 : f32 = mix(step(h_3.x, cov_0) * smooth_step_0(0.55000001192092896f, 0.18000000715255737f, length((fract(c_7) - _S63 - (h_3.yz - _S63) * vec2<f32>(0.40000000596046448f)) * vec2<f32>(1.0f, 0.55000001192092896f))), cov_0 * 0.62000000476837158f, saturate(max(length((fwidth((c_7)))), 0.0010000000474974513f) * 1.2999999523162842f - 0.25f));
            u_0.albedo_0 = mix(u_0.albedo_0, vec3<f32>(0.075000002980232239f, 0.085000000894069672f, 0.10000000149011612f), vec3<f32>((tr_0 * 0.92000001668930054f)));
            u_0.sss_0 = u_0.sss_0 * (1.0f - tr_0);
        }
        var fh_0 : f32 = _Texture_sample_1(Maps_far_sun_0, s_cl0_0, grid_uv_0(s_0.fsun_grid_0, s_0.fsun_size_0, _S58)).x;
        var rad_1 : vec3<f32> = u_0.albedo_0 * sky_irr_0(n_1);
        var lift_0 : f32 = s_0.alpen_0.w * sqrt(max(alt_0, 0.0f));
        var vis_0 : f32 = horizon_vis_0(f_0.sun_dir_0.w + lift_0 * 0.34999999403953552f, fh_0, 0.019999999552965164f);
        if(SUN_0)
        {
            rad_0 = rad_1 + sun_light_0(u_0, n_1, v_11, vis_0);
        }
        else
        {
            rad_0 = rad_1;
        }
        rad_0 = rad_0 + u_0.albedo_0 * s_0.alpen_0.xyz * vec3<f32>(max((dot(n_1, normalize(vec3<f32>(f_0.sun_dir_0.x, 0.10000000149011612f, f_0.sun_dir_0.z))) + 0.25f) / 1.25f, 0.0f)) * vec3<f32>(smooth_step_0(-0.019999999552965164f, 0.029999999329447746f, f_0.sun_dir_0.w + lift_0 - max(fh_0, -0.019999999552965164f))) * vec3<f32>(smooth_step_0(250.0f, 1000.0f, alt_0));
    }
    else
    {
        var _S64 : vec2<f32> = _S56.w_3.xz;
        var uv_0 : vec2<f32> = half_uv_0(s_0.near_grid_0, s_0.near_half_0, _S64);
        var _S65 : Bias_0 = bias_0(mb_0);
        var g_5 : vec2<f32> = mix(_S56.grad_0, _Texture_sample_0(Maps_near_grad_0, s_cl_0, uv_0, _S65).xy, vec2<f32>(smooth_step_0(16.0f, 40.0f, t_4)));
        var sf_0 : vec4<f32> = _Texture_sample_1(Maps_surface_0, s_cl_0, uv_0);
        var groomed_0 : f32 = smooth_step_0(0.25f, 0.75f, sf_0.x);
        var rock_0 : f32 = sf_0.z;
        var sky_0 : f32 = sf_0.w;
        var nyb_0 : f32 = inverseSqrt(1.0f + dot(g_5, g_5));
        var mask_0 : f32 = _Texture_sample_1(Maps_noise_0, s_two_0, _S64 * vec2<f32>(0.0065000001341104507f)).x;
        var da_0 : vec4<f32> = unpack_0(_Texture_sample_0(Maps_detail_0, s_rep_0, x2A_0(mat2x2<f32>(vec2<f32>(0.89999997615814209f, -0.41999998688697815f), vec2<f32>(0.41999998688697815f, 0.89999997615814209f)), _S64) * vec2<f32>(0.079999998211860657f), _S65), 2.0f);
        var db_0 : vec4<f32> = unpack_0(_Texture_sample_0(Maps_detail_0, s_two_0, x2A_0(mat2x2<f32>(vec2<f32>(0.73000001907348633f, 0.68000000715255737f), vec2<f32>(-0.68000000715255737f, 0.73000001907348633f)), _S64) * vec2<f32>(0.023299999535083771f), _S65), 2.0f);
        var _S66 : f32 = da_0.x;
        var _S67 : f32 = da_0.y;
        var _S68 : f32 = db_0.x;
        var _S69 : f32 = db_0.y;
        var dg_0 : vec2<f32> = vec2<f32>(0.89999997615814209f * _S66 + 0.41999998688697815f * - _S67, 0.41999998688697815f * _S66 + 0.89999997615814209f * _S67) * vec2<f32>(mix(1.7000000476837158f, 1.0f, mask_0)) + vec2<f32>(0.73000001907348633f * _S68 + 0.68000000715255737f * _S69, 0.73000001907348633f * _S69 - 0.68000000715255737f * _S68) * vec2<f32>(0.15999999642372131f) * vec2<f32>(mix(0.40000000596046448f, 1.2000000476837158f, mask_0)) + (_Texture_sample_0(Maps_noise_0, s_two_0, _S64 * vec2<f32>(1.9299999475479126f), _S65).xy - vec2<f32>(0.48500001430511475f)) * vec2<f32>(0.40000000596046448f);
        var _S70 : f32 = da_0.z;
        var _S71 : f32 = 1.0f - 0.11999999731779099f * saturate(0.5f - _S70);
        var cav_0 : f32;
        var dg_1 : vec2<f32>;
        if((groomed_0 > 0.0099999997764825821f))
        {
            var _S72 : f32 = _S56.w_3.z;
            var gz_0 : f32 = clamp((_S72 - s_0.groom_0.x) * s_0.groom_0.y, 0.0f, s_0.groom_0.z - 1.0099999904632568f);
            var gi_0 : u32 = u32(gz_0);
            var ga_0 : vec2<f32> = mix(groom_1[gi_0], groom_1[gi_0 + u32(1)], vec2<f32>((gz_0 - f32(gi_0))));
            var _S73 : f32 = ga_0.y;
            var cs_1 : f32 = inverseSqrt(1.0f + _S73 * _S73);
            var c_8 : f32 = (_S56.w_3.x - ga_0.x) * cs_1;
            var lane_0 : f32 = c_8 / 5.1999998092651367f + 0.013000000268220901f * sin(_S72 * 0.20999999344348907f);
            var li_0 : f32 = floor(lane_0);
            var lf_0 : f32 = lane_0 - li_0;
            var ph_0 : f32 = (c_8 + 0.035000000149011612f * sin(_S72 * 0.37000000476837158f + li_0 * 2.0999999046325684f) + li_0 * 0.070000000298023224f) * 46.5421142578125f;
            var am_0 : f32 = exp(- sq_0(length(vec2<f32>(dpdx(ph_0), dpdy(ph_0))) * 0.60000002384185791f)) * (0.75f + 0.5f * _S70) * mix(1.0f, 0.55000001192092896f, smooth_step_0(6.0f, 45.0f, t_4));
            var _S74 : vec2<f32> = vec2<f32>(groomed_0);
            var dg_2 : vec2<f32> = mix(dg_0, dg_0 * vec2<f32>(0.30000001192092896f), _S74) + vec2<f32>(cs_1, - cs_1 * _S73) * vec2<f32>((0.5f * am_0 * (cos(ph_0) + 0.2800000011920929f * cos(2.0f * ph_0)) + (exp(- sq_0((lf_0 - 0.029999999329447746f) / 0.012000000104308128f)) - exp(- sq_0((lf_0 - 0.054999999701976776f) / 0.012000000104308128f))) * 0.2800000011920929f * (1.0f - smooth_step_0(20.0f, 70.0f, t_4)))) * _S74;
            cav_0 = 1.0f - (0.2199999988079071f - 0.2199999988079071f * sin(ph_0)) * am_0 * groomed_0;
            dg_1 = dg_2;
        }
        else
        {
            cav_0 = _S71;
            dg_1 = dg_0;
        }
        var _S75 : vec2<f32> = trail_w_0(_S64);
        var _S76 : vec4<f32> = vec4<f32>(0.0f);
        var _S77 : bool;
        if(((s_0.lod_0.w) > 0.0f))
        {
            _S77 = ((_S75.y) > 0.0f);
        }
        else
        {
            _S77 = false;
        }
        if(_S77)
        {
            _S77 = (t_4 < 120.0f);
        }
        else
        {
            _S77 = false;
        }
        var fresh_0 : f32;
        var tao_0 : f32;
        var ts_0 : f32;
        var i_1 : i32;
        var tc_0 : vec4<f32>;
        if(_S77)
        {
            var tc_1 : vec4<f32> = trail_at_0(Maps_tr0_0, Maps_tr1_0, _S75, _S64);
            var _S78 : f32 = tc_1.w;
            var _S79 : f32 = _S75.x;
            if((_S79 > 0.5f))
            {
                fresh_0 = 0.039999999105930328f;
            }
            else
            {
                fresh_0 = 0.15999999642372131f;
            }
            var _S80 : vec2<f32> = vec2<f32>(fresh_0, 0.0f);
            var _S81 : vec2<f32> = vec2<f32>(0.0f, fresh_0);
            var _S82 : f32 = tc_1.x;
            var used_0 : f32 = saturate(_S82 * 6.0f + tc_1.y * 3.0f);
            var dg_3 : vec2<f32> = mix(dg_1, dg_1 * vec2<f32>(0.34999999403953552f), vec2<f32>(saturate(_S82 * 5.0f))) + (clamp(vec2<f32>(trail_h_0(trail_at_0(Maps_tr0_0, Maps_tr1_0, _S75, _S64 + _S80)) - trail_h_0(trail_at_0(Maps_tr0_0, Maps_tr1_0, _S75, _S64 - _S80)), trail_h_0(trail_at_0(Maps_tr0_0, Maps_tr1_0, _S75, _S64 + _S81)) - trail_h_0(trail_at_0(Maps_tr0_0, Maps_tr1_0, _S75, _S64 - _S81))) / vec2<f32>((2.0f * fresh_0)), vec2<f32>(-1.6000000238418579f), vec2<f32>(1.6000000238418579f)) + unpack_0(_Texture_sample_0(Maps_detail_0, s_two_0, _S64 * vec2<f32>(0.43000000715255737f), _S65), 2.0f).xy * vec2<f32>(tc_1.z) * vec2<f32>(2.5999999046325684f));
            var _S83 : f32 = 1.0f - 0.62000000476837158f * smooth_step_0(0.05000000074505806f, 0.60000002384185791f, _S82);
            if(SUN_0)
            {
                _S77 = ((used_0 + _S79) > 0.019999999552965164f);
            }
            else
            {
                _S77 = false;
            }
            if(_S77)
            {
                _S77 = (t_4 < 60.0f);
            }
            else
            {
                _S77 = false;
            }
            if(_S77)
            {
                var az_0 : vec2<f32> = normalize(f_0.sun_dir_0.xz);
                var _S84 : f32 = f_0.sun_dir_0.w - dot(g_5, az_0);
                var _S85 : f32 = trail_h_0(tc_1) + 0.0099999997764825821f;
                tao_0 = 0.0f;
                i_1 = i32(0);
                ts_0 = 0.05000000074505806f;
                loop
                {
                    if((i_1 < i32(8)))
                    {
                    }
                    else
                    {
                        break;
                    }
                    var _S86 : f32 = max(tao_0, saturate((trail_h_0(trail_at_0(Maps_tr0_0, Maps_tr1_0, _S75, _S64 + az_0 * vec2<f32>(ts_0))) - _S85 - _S84 * ts_0) / (0.017999999225139618f + 0.090000003576278687f * ts_0)) * (1.0f - smooth_step_0(0.25f, 1.1000000238418579f, ts_0)));
                    var _S87 : i32 = i_1 + i32(1);
                    var q_2 : f32 = ts_0 * 1.5f;
                    tao_0 = _S86;
                    i_1 = _S87;
                    ts_0 = q_2;
                }
                tao_0 = 1.0f - saturate(tao_0);
            }
            else
            {
                tao_0 = 1.0f;
            }
            var _S88 : f32 = tao_0;
            fresh_0 = _S78;
            tc_0 = tc_1;
            tao_0 = _S83;
            ts_0 = _S88;
            dg_1 = dg_3;
        }
        else
        {
            fresh_0 = 0.0f;
            tc_0 = _S76;
            tao_0 = 1.0f;
            ts_0 = 1.0f;
        }
        var gd_0 : vec2<f32> = g_5 + dg_1;
        if((rock_0 > 0.019999999552965164f))
        {
            _S77 = true;
        }
        else
        {
            _S77 = (nyb_0 < 0.80000001192092896f);
        }
        var gd_1 : vec2<f32>;
        if(_S77)
        {
            var rn_0 : f32 = _Texture_sample_0(Maps_noise_0, s_two_0, _S64 * vec2<f32>(0.071000002324581146f), _S65).x;
            var _S89 : f32 = rn_0 - 0.5f;
            var _S90 : f32 = _Texture_sample_0(Maps_noise_0, s_two_0, _S56.w_3.zx * vec2<f32>(0.31000000238418579f), _S65).z - 0.5f;
            var rk_2 : f32 = saturate(smooth_step_0(0.30000001192092896f, 0.55000001192092896f, rock_0 + 0.55000001192092896f * _S89 + 0.20000000298023224f * _S90) + smooth_step_0(0.6600000262260437f, 0.51999998092651367f, nyb_0 + 0.15999999642372131f * _S89 + 0.10000000149011612f * _S90)) * (1.0f - smooth_step_0(0.34999999403953552f, 0.75f, _S70 * 0.60000002384185791f + rn_0 * 0.5f) * 0.55000001192092896f * smooth_step_0(0.44999998807907104f, 0.80000001192092896f, nyb_0));
            if((rk_2 > 0.0099999997764825821f))
            {
                gd_1 = mix(gd_0, g_5 * vec2<f32>(1.0499999523162842f) + unpack_0(_Texture_sample_0(Maps_detail_0, s_two_0, vec2<f32>(_S56.w_3.x + _S56.w_3.z, _S57 * 1.7000000476837158f) * vec2<f32>(0.10999999940395355f), _S65), 2.0f).xy * vec2<f32>(2.4000000953674316f), vec2<f32>(rk_2));
            }
            else
            {
                gd_1 = gd_0;
            }
            rk_0 = rk_2;
        }
        else
        {
            gd_1 = gd_0;
            rk_0 = 0.0f;
        }
        var n_2 : vec3<f32> = normalize(vec3<f32>(- gd_1.x, 1.0f, - gd_1.y));
        var ng_0 : vec3<f32> = normalize(vec3<f32>(- g_5.x, 1.0f, - g_5.y));
        var nv_0 : f32 = dot(n_2, v_11);
        var n_3 : vec3<f32>;
        if((nv_0 < 0.039999999105930328f))
        {
            n_3 = normalize(n_2 + v_11 * vec3<f32>((0.039999999105930328f - nv_0)));
        }
        else
        {
            n_3 = n_2;
        }
        var u_1 : Surf_0;
        const _S91 : vec3<f32> = vec3<f32>(0.89999997615814209f, 0.92500001192092896f, 0.95999997854232788f);
        u_1.rough_0 = 0.60000002384185791f;
        u_1.sss_0 = 0.34999999403953552f;
        u_1.sheen_0 = 0.0f;
        u_1.emissive_0 = vec3<f32>(0.0f);
        u_1.snow_0 = 1.0f;
        u_1.ao_0 = sky_0;
        u_1.albedo_0 = mix(_S91, vec3<f32>(0.87000000476837158f, 0.89999997615814209f, 0.94999998807907104f), vec3<f32>(saturate(fresh_0 * tc_0.z)));
        if((rk_0 > 0.0099999997764825821f))
        {
            u_1.albedo_0 = mix(u_1.albedo_0, rock_albedo_0(_S56.w_3, mb_0), vec3<f32>(rk_0));
            var _S92 : f32 = 1.0f - rk_0;
            u_1.sss_0 = u_1.sss_0 * _S92;
            u_1.rough_0 = mix(u_1.rough_0, 0.80000001192092896f, rk_0);
            u_1.snow_0 = _S92;
        }
        var rd_0 : vec3<f32> = _S56.w_3 - f_0.rider_0.xyz;
        var ao_1 : f32 = u_1.ao_0 * tao_0 * cav_0;
        var _S93 : vec2<f32> = rd_0.xz;
        var r2_1 : f32 = dot(_S93, _S93);
        var ao_2 : f32;
        if((r2_1 < 9.0f))
        {
            var _S94 : f32 = max(- rd_0.y - 0.55000001192092896f, 0.0f);
            ao_2 = ao_1 * (1.0f - 0.55000001192092896f * exp(- r2_1 / (0.10000000149011612f + 0.2199999988079071f * _S94 * _S94 + 0.11999999731779099f)) / (1.0f + 1.6000000238418579f * _S94 * _S94));
        }
        else
        {
            ao_2 = ao_1;
        }
        if(((s_0.bear_0.w) > 0.0f))
        {
            var bd_0 : vec3<f32> = _S56.w_3 - s_0.bear_0.xyz;
            var _S95 : vec2<f32> = bd_0.xz;
            var b2_0 : f32 = dot(_S95, _S95);
            if((b2_0 < 17.0f))
            {
                var _S96 : f32 = max(- bd_0.y - 0.10000000149011612f, 0.0f);
                ao_2 = ao_2 * (1.0f - 0.60000002384185791f * exp(- b2_0 / 1.6000000238418579f) / (1.0f + 1.6000000238418579f * _S96 * _S96));
            }
        }
        var shade_0 : f32;
        if((t_4 < 80.0f))
        {
            i_1 = i32(0);
            shade_0 = 1.0f;
            loop
            {
                if((i_1 < i32(6)))
                {
                    _S77 = ((s_0.rails_0[i_1 + i32(1)].z) > 0.0f);
                }
                else
                {
                    _S77 = false;
                }
                if(_S77)
                {
                }
                else
                {
                    break;
                }
                var ra_0 : vec2<f32> = s_0.rails_0[i_1].xy;
                var rb_0 : vec2<f32> = s_0.rails_0[i_1].zw - ra_0;
                var rq_0 : vec2<f32> = _S64 - ra_0;
                var rl2_0 : f32 = dot(rb_0, rb_0);
                var ru_0 : f32 = dot(rq_0, rb_0) / rl2_0;
                var rc_0 : f32 = saturate(ru_0);
                var ril_0 : f32 = inverseSqrt(rl2_0);
                var along_0 : f32 = (ru_0 - rc_0) * rl2_0 * ril_0;
                var _S97 : f32 = max(abs(dot(rq_0, vec2<f32>(- rb_0.y, rb_0.x)) * ril_0 - s_0.rails_0[i_1 + i32(1)].x * 4.0f * rc_0 * (1.0f - rc_0)) - s_0.rails_0[i_1 + i32(1)].y, 0.0f);
                var shade_1 : f32 = shade_0 * (1.0f - s_0.rails_0[i_1 + i32(1)].z * exp(- (_S97 * _S97 + along_0 * along_0) / 0.15000000596046448f) * (1.0f - smooth_step_0(55.0f, 80.0f, t_4)));
                i_1 = i_1 + i32(2);
                shade_0 = shade_1;
            }
        }
        else
        {
            shade_0 = 1.0f;
        }
        var ao_3 : f32 = ao_2 * shade_0;
        if(((s_0.slide_0[i32(2)].x) > 0.0030000000260770321f))
        {
            var q_3 : vec3<f32> = _S56.w_3 - s_0.slide_0[i32(0)].xyz;
            ao_2 = ao_3 * (1.0f - 0.55000001192092896f * (exp(- max(dot(q_3, s_0.slide_0[i32(1)].xyz), 0.0f) / (s_0.slide_0[i32(1)].w * 1.2999999523162842f)) * smooth_step_0(s_0.slide_0[i32(0)].w * 1.7000000476837158f, s_0.slide_0[i32(0)].w * 0.80000001192092896f, abs(dot(q_3.xz, vec2<f32>(- s_0.slide_0[i32(1)].z, s_0.slide_0[i32(1)].x)))) * s_0.slide_0[i32(2)].x));
        }
        else
        {
            ao_2 = ao_3;
        }
        var _S98 : vec3<f32> = vec3<f32>(1.0f);
        var rad_2 : vec3<f32> = u_1.albedo_0 * sky_irr_0(n_3) * vec3<f32>(ao_2) * mix(_S98, mix(vec3<f32>(0.94999998807907104f, 0.99000000953674316f, 1.0499999523162842f), vec3<f32>(0.69999998807907104f, 0.94999998807907104f, 1.1599999666213989f), vec3<f32>(saturate(f_0.sun_color_0.x * 0.25f))), vec3<f32>(u_1.snow_0));
        var ws_0 : f32;
        if(SUN_0)
        {
            var vis_1 : f32 = horizon_vis_0(f_0.sun_dir_0.w, _Texture_sample_1(Maps_sun_h_0, s_cl0_0, grid_uv_0(s_0.sunh_grid_0, s_0.sunh_size_0, _S64)).x, 0.014000000432133675f);
            if((vis_1 > 0.0030000000260770321f))
            {
                var _S99 : vec4<f32> = cascade_pos_0(_S56.w_3, ng_0, noise_0);
                var _S100 : f32 = _S99.w;
                var _S101 : bool = (_S100 < 0.0f);
                if(_S101)
                {
                    _S77 = true;
                }
                else
                {
                    _S77 = (_S100 > 1.5f);
                }
                if(_S77)
                {
                    var far_t_0 : f32 = horizon_vis_0(f_0.sun_dir_0.w, _Texture_sample_1(Maps_tree_h_0, s_cl0_0, grid_uv_0(s_0.tree_grid_0, s_0.tree_size_0, _S64)).x, 0.017999999225139618f);
                    if((_S100 > 1.5f))
                    {
                        ws_0 = mix(1.0f, far_t_0, smooth_step_0(0.36000001430511475f, 0.46000000834465027f, max(abs(_S99.x - 0.5f), abs(_S99.y - 0.5f))));
                    }
                    else
                    {
                        ws_0 = far_t_0;
                    }
                }
                else
                {
                    ws_0 = 1.0f;
                }
                if(_S101)
                {
                    fresh_0 = 1.0f;
                }
                else
                {
                    fresh_0 = shadow_soft_0(Maps_shadow_0, _S99, noise_0, i32(5));
                }
                ws_0 = vis_1 * (ws_0 * fresh_0 * ts_0);
            }
            else
            {
                ws_0 = vis_1;
            }
            var rad_3 : vec3<f32> = rad_2 + sun_light_0(u_1, n_3, v_11, ws_0) * mix(_S98, vec3<f32>(0.93000000715255737f, 0.87000000476837158f, 0.74000000953674316f), vec3<f32>(u_1.snow_0));
            if((t_4 < 90.0f))
            {
                _S77 = (ws_0 > 0.0099999997764825821f);
            }
            else
            {
                _S77 = false;
            }
            if(_S77)
            {
                rad_0 = rad_3 + f_0.sun_color_0.xyz * vec3<f32>(ws_0) * vec3<f32>(u_1.snow_0) * vec3<f32>((1.0f - 0.60000002384185791f * saturate(tc_0.x * 4.0f))) * vec3<f32>(glints_0(_S64, v_11, f_0.sun_dir_0.xyz, t_4)) * vec3<f32>(s_0.extra_0.y) * vec3<f32>((1.0f - smooth_step_0(45.0f, 90.0f, t_4))) * vec3<f32>(3.0f);
            }
            else
            {
                rad_0 = rad_3;
            }
        }
        else
        {
            rad_0 = rad_2;
        }
        if(LAMPS_0)
        {
            _S77 = ((s_0.lamp_color_0.w) > 0.0f);
        }
        else
        {
            _S77 = false;
        }
        if(_S77)
        {
            var lu_0 : vec2<f32> = grid_uv_0(s_0.lamp_grid_0, s_0.lamp_size_0, _S64);
            if((all(((lu_0 > vec2<f32>(0.0f))))))
            {
                _S77 = (all(((lu_0 < vec2<f32>(1.0f)))));
            }
            else
            {
                _S77 = false;
            }
            if(_S77)
            {
                var ld_0 : vec4<f32> = _Texture_sample_1(Maps_lamp_dir_0, s_cl0_0, lu_0);
                var e_3 : f32 = _Texture_sample_1(Maps_lamp_map_0, s_cl0_0, lu_0).x * lamp_wave_0(ld_0.w);
                if((e_3 > 0.0020000000949949026f))
                {
                    var _S102 : vec3<f32> = ld_0.xyz;
                    var dir_0 : vec3<f32> = normalize(_S102 + vec3<f32>(0.0f, 0.0010000000474974513f, 0.0f));
                    var ratio_0 : f32 = mix(1.0f, min(max((dot(n_3, dir_0) + 0.11999999731779099f) / 1.1200000047683716f, 0.0f) / max((dot(ng_0, dir_0) + 0.11999999731779099f) / 1.1200000047683716f, 0.05000000074505806f), 2.5999999046325684f), saturate(length(_S102) * 1.1499999761581421f));
                    var ratio_1 : f32;
                    if((r2_1 < 100.0f))
                    {
                        var _S103 : i32 = min(i32(f_0.wind_0.w) - i32(s_0.extra_0.w), i32(5));
                        i_1 = i32(1);
                        ws_0 = 0.0f;
                        var wv_0 : f32 = 0.0f;
                        loop
                        {
                            if((i_1 < _S103))
                            {
                            }
                            else
                            {
                                break;
                            }
                            var dl_0 : vec3<f32> = f_0.near_lamps_0.data_2[i_1].pos_0.xyz - _S56.w_3;
                            var d2_1 : f32 = dot(dl_0, dl_0);
                            var L_0 : f32 = sqrt(d2_1);
                            var dl_1 : vec3<f32> = dl_0 / vec3<f32>(L_0);
                            var w_4 : f32 = f_0.near_lamps_0.data_2[i_1].pos_0.w * max(dot(ng_0, dl_1), 0.0f) / d2_1;
                            var _S104 : vec3<f32> = _S56.w_3 + ng_0 * vec3<f32>(0.019999999552965164f);
                            var ws_1 : f32 = ws_0 + w_4;
                            var wv_1 : f32 = wv_0 + w_4 * min(caps_occ_0(_S104, dl_1, L_0, body_0[i32(0)].xyz, body_0[i32(1)].xyz, body_0[i32(0)].w), min(caps_occ_0(_S104, dl_1, L_0, body_0[i32(2)].xyz, body_0[i32(3)].xyz, body_0[i32(2)].w), caps_occ_0(_S104, dl_1, L_0, body_0[i32(4)].xyz, body_0[i32(5)].xyz, body_0[i32(4)].w)));
                            i_1 = i_1 + i32(1);
                            ws_0 = ws_1;
                            wv_0 = wv_1;
                        }
                        if((ws_0 > 0.0f))
                        {
                            ratio_1 = ratio_0 * mix(1.0f, wv_0 / ws_0, saturate(ws_0 / max(e_3, 0.0010000000474974513f)));
                        }
                        else
                        {
                            ratio_1 = ratio_0;
                        }
                    }
                    else
                    {
                        ratio_1 = ratio_0;
                    }
                    var E_0 : vec3<f32> = s_0.lamp_color_0.xyz * vec3<f32>(e_3) * vec3<f32>(ratio_1);
                    var rad_4 : vec3<f32> = rad_0 + u_1.albedo_0 * E_0 / vec3<f32>(3.1415927410125732f) * vec3<f32>(tao_0) * vec3<f32>(shade_0) * vec3<f32>(mix(1.0f, cav_0, 0.69999998807907104f));
                    if((t_4 < 40.0f))
                    {
                        rad_0 = rad_4 + E_0 * vec3<f32>(u_1.snow_0) * vec3<f32>(glints_0(_S64, v_11, dir_0, t_4)) * vec3<f32>(0.89999997615814209f);
                    }
                    else
                    {
                        rad_0 = rad_4;
                    }
                }
            }
        }
        i_1 = max(i32(f_0.wind_0.w) - i32(s_0.extra_0.w), i32(1));
        loop
        {
            if((i_1 < i32(f_0.wind_0.w)))
            {
            }
            else
            {
                break;
            }
            var _S105 : i32 = i_1;
            var d_7 : vec3<f32> = f_0.near_lamps_0.data_2[_S105].pos_0.xyz - _S56.w_3;
            var d2_2 : f32 = dot(d_7, d_7) + 0.019999999552965164f;
            if((d2_2 > 900.0f))
            {
                i_1 = i_1 + i32(1);
                continue;
            }
            rad_0 = rad_0 + u_1.albedo_0 * f_0.near_lamps_0.data_2[_S105].color_0.xyz * vec3<f32>(f_0.near_lamps_0.data_2[_S105].pos_0.w) * vec3<f32>(max((dot(n_3, d_7) * inverseSqrt(d2_2) + 0.11999999731779099f) / 1.1200000047683716f, 0.0f)) / vec3<f32>(d2_2) * vec3<f32>((1.0f - smooth_step_0(300.0f, 900.0f, d2_2))) / vec3<f32>(3.1415927410125732f) * vec3<f32>(tao_0);
            i_1 = i_1 + i32(1);
        }
        if(BEAM_0)
        {
            var _S106 : vec4<f32> = beam_at_0(_S56.w_3);
            var _S107 : f32 = _S106.w;
            if((_S107 > 0.0020000000949949026f))
            {
                var E_1 : vec3<f32> = vec3<f32>(1.0f, 0.69999998807907104f, 0.40000000596046448f) * vec3<f32>(_S107);
                var _S108 : vec3<f32> = _S106.xyz;
                var rad_5 : vec3<f32> = rad_0 + u_1.albedo_0 * E_1 * vec3<f32>((beam_nl_0(n_3, _S108) / 3.1415927410125732f)) * vec3<f32>(mix(1.0f, cav_0, 0.80000001192092896f)) * vec3<f32>(tao_0);
                if((t_4 < 45.0f))
                {
                    rad_0 = rad_5 + E_1 * vec3<f32>(u_1.snow_0) * vec3<f32>(glints_0(_S64, v_11, _S108, t_4)) * vec3<f32>(0.34999999403953552f) * vec3<f32>((1.0f - smooth_step_0(25.0f, 45.0f, t_4)));
                }
                else
                {
                    rad_0 = rad_5;
                }
            }
        }
        var d_8 : vec3<f32> = f_0.near_lamps_0.data_2[i32(0)].pos_0.xyz - _S56.w_3;
        var d2_3 : f32 = dot(d_8, d_8) + 0.019999999552965164f;
        if((d2_3 < 60.0f))
        {
            rad_0 = rad_0 + u_1.albedo_0 * f_0.near_lamps_0.data_2[i32(0)].color_0.xyz * vec3<f32>(f_0.near_lamps_0.data_2[i32(0)].pos_0.w) * vec3<f32>(max((dot(n_3, d_8) * inverseSqrt(d2_3) + 0.11999999731779099f) / 1.1200000047683716f, 0.0f)) / vec3<f32>(d2_3) * vec3<f32>((1.0f - smooth_step_0(30.0f, 60.0f, d2_3))) / vec3<f32>(3.1415927410125732f) * vec3<f32>(mix(0.34999999403953552f, 1.0f, smooth_step_0(0.20000000298023224f, 1.3999999761581421f, sqrt(r2_1))));
        }
    }
    var o_0 : GOut_0;
    o_0.color_1 = vec4<f32>(rad_0, 1.0f);
    o_0.motion_0 = motion_px_0(_S56.cur_0, _S56.prev_0);
    o_0.depth_0 = 1.0f / pos_1.w;
    return o_0;
}

