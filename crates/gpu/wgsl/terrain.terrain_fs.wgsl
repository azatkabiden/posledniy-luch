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

@binding(2) @group(1) var s_rep0_0 : sampler;

@binding(89) @group(0) var Maps_tr0_0 : texture_2d<f32>;

@binding(90) @group(0) var Maps_tr1_0 : texture_2d<f32>;

@binding(83) @group(0) var Maps_detail_0 : texture_2d<f32>;

@binding(87) @group(0) var Maps_sun_h_0 : texture_2d<f32>;

@binding(88) @group(0) var Maps_tree_h_0 : texture_2d<f32>;

@binding(6) @group(1) var s_near_0 : sampler;

@binding(5) @group(1) var s_cmp_0 : sampler_comparison;

@binding(82) @group(0) var Maps_shadow_0 : texture_depth_2d_array;

@binding(91) @group(0) var Maps_lamp_map_0 : texture_2d<f32>;

@binding(92) @group(0) var Maps_lamp_dir_0 : texture_2d<f32>;

@binding(0) @group(1) var s_rep_0 : sampler;

@binding(69) @group(0) var<storage, read> groom_1 : array<vec2<f32>>;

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

@id(4) override ICE_0 : bool = false;

struct Level_0
{
     v_2 : f32,
};

fn level_0( v_3 : f32) -> Level_0
{
    var l_2 : Level_0;
    l_2.v_2 = v_3;
    return l_2;
}

fn _Texture_sample_2( this_3 : texture_2d<f32>,  s_5 : sampler,  p_7 : vec2<f32>,  l_3 : Level_0) -> vec4<f32>
{
    return (textureSampleLevel((this_3), (s_5), (p_7), (l_3.v_2)));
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

fn x2A_0( m_0 : mat2x2<f32>,  v_4 : vec2<f32>) -> vec2<f32>
{
    return (((m_0) * (v_4)));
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

@id(1) override LAMPS_0 : bool = false;

fn sq_0( x_3 : f32) -> f32
{
    return x_3 * x_3;
}

fn trail_h_0( t_2 : vec4<f32>) -> f32
{
    return -0.34999999403953552f * t_2.x + 0.20000000298023224f * t_2.y;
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

fn sky_base_0( _S52 : vec3<f32>) -> vec3<f32>
{
    var _S53 : f32 = max(_S52.y, 0.0f);
    var _S54 : f32 = max(dot(_S52, normalize(vec3<f32>(f_0.sun_dir_0.x, max(f_0.sun_dir_0.y, 0.0f), f_0.sun_dir_0.z))), 0.0f);
    var dusk_0 : f32 = smooth_step_0(0.44999998807907104f, 0.89999997615814209f, f_0.misc_0.x);
    return mix(mix(mix(mix(f_0.mid_0.xyz, f_0.mid_0.xyz * vec3<f32>(1.6000000238418579f, 1.25f, 1.1000000238418579f), vec3<f32>(dusk_0)), f_0.horizon_0.xyz, vec3<f32>(mix(0.34999999403953552f + 0.64999997615814209f * _S54 * _S54, pow(_S54, 2.5f), dusk_0))), f_0.mid_0.xyz, vec3<f32>(smooth_step_0(0.0f, mix(0.17000000178813934f, 0.20000000298023224f, dusk_0), _S53))), f_0.zenith_0.xyz, vec3<f32>(smooth_step_0(0.059999998658895493f, 0.62000000476837158f, _S53))) + f_0.glow_0.xyz * vec3<f32>(pow(_S54, mix(14.0f, 10.0f, dusk_0))) * vec3<f32>(mix(0.34000000357627869f, exp(- _S53 * 9.0f), dusk_0)) + vec3<f32>(1.5f, 0.62000000476837158f, 0.18000000715255737f) * vec3<f32>(pow(_S54, 160.0f)) * vec3<f32>(saturate(f_0.sun_color_0.x * 0.15000000596046448f));
}

fn ice_aurora_0( _S55 : texture_2d<f32>,  _S56 : vec3<f32>) -> vec3<f32>
{
    var a_11 : f32 = atan2(_S56.x, _S56.z) / 6.2831854820251465f;
    var t_4 : f32 = f_0.eye_0.w;
    var w_4 : vec2<f32> = _Texture_sample_2(_S55, s_rep0_0, vec2<f32>(a_11 * 2.0f + t_4 * 0.00054999999701976776f, 0.20999999344348907f + t_4 * 0.00089999998454004526f), level_0(3.0f)).xy;
    var _S57 : f32 = w_4.x;
    var x_4 : f32 = (_S56.y / max(length(_S56.xz), 0.019999999552965164f) * 4.6999998092651367f * (1.0f + 2.2999999523162842f * (_S57 - 0.5f) + 0.20000000298023224f * (w_4.y - 0.5f)) - 0.92000001668930054f) / 1.25f;
    return mix(vec3<f32>(0.14000000059604645f, 1.0f, 0.40000000596046448f), vec3<f32>(0.62000000476837158f, 0.34000000357627869f, 1.2000000476837158f), vec3<f32>(smooth_step_0(0.15000000596046448f, 1.2999999523162842f, x_4))) * vec3<f32>((smooth_step_0(-0.55000001192092896f, 0.30000001192092896f, x_4) * exp(- max(x_4, 0.0f) * 0.75f) * (0.20000000298023224f + 1.3500000238418579f * smooth_step_0(0.31999999284744263f, 0.69999998807907104f, _Texture_sample_2(_S55, s_rep0_0, vec2<f32>(a_11 * 9.0f + _S57 * 0.69999998807907104f + t_4 * 0.0015999999595806003f, 0.62000000476837158f + t_4 * 0.002099999925121665f), level_0(2.0f)).xy.x)) * f_0.air_0.w));
}

fn lamp_wave_0( _S58 : f32) -> f32
{
    return smooth_step_0(0.0f, 0.019999999552965164f, f_0.misc_0.x - _S58);
}

fn ice_ground_0( _S59 : vec3<f32>,  _S60 : vec2<f32>,  _S61 : vec3<f32>,  _S62 : f32,  _S63 : f32,  _S64 : f32,  _S65 : f32) -> vec3<f32>
{
    var mb_0 : f32 = s_0.lod_0.z;
    var ng_0 : vec3<f32> = normalize(vec3<f32>(- _S60.x, 1.0f, - _S60.y));
    var a_12 : vec3<f32> = abs(ng_0);
    var _S66 : f32 = a_12.y;
    var wall_0 : bool = (_S66 < 0.74000000953674316f);
    var side_0 : bool = ((a_12.x) > (a_12.z));
    var nv_0 : f32;
    var uv_0 : vec2<f32>;
    if(wall_0)
    {
        if(side_0)
        {
            nv_0 = _S59.z;
        }
        else
        {
            nv_0 = _S59.x;
        }
        uv_0 = vec2<f32>(nv_0, _S59.y);
    }
    else
    {
        uv_0 = _S59.xz;
    }
    var e1_0 : vec3<f32>;
    if(wall_0)
    {
        if(side_0)
        {
            e1_0 = vec3<f32>(0.0f, 0.0f, 1.0f);
        }
        else
        {
            e1_0 = vec3<f32>(1.0f, 0.0f, 0.0f);
        }
    }
    else
    {
        e1_0 = vec3<f32>(1.0f, 0.0f, 0.0f);
    }
    var e2_0 : vec3<f32>;
    if(wall_0)
    {
        e2_0 = vec3<f32>(0.0f, 1.0f, 0.0f);
    }
    else
    {
        e2_0 = vec3<f32>(0.0f, 0.0f, 1.0f);
    }
    var near_0 : f32 = 1.0f - smooth_step_0(60.0f, 160.0f, _S62);
    var _S67 : Bias_0 = bias_0(mb_0);
    var nz_0 : f32 = _Texture_sample_0(Maps_noise_0, s_two_0, uv_0 * vec2<f32>(0.010999999940395355f), _S67).x;
    var _S68 : vec2<f32> = uv_0.yx;
    var _S69 : vec2<f32> = vec2<f32>(0.30000001192092896f);
    var nz2_0 : f32 = _Texture_sample_0(Maps_noise_0, s_two_0, _S68 * vec2<f32>(0.046999998390674591f) + _S69, _S67).y;
    var bump_0 : vec2<f32>;
    if(wall_0)
    {
        bump_0 = vec2<f32>(uv_0.x * 0.20999999344348907f, uv_0.y * 0.05000000074505806f);
    }
    else
    {
        bump_0 = uv_0 * vec2<f32>(0.020999999716877937f);
    }
    var b1_0 : vec2<f32> = unpack_0(_Texture_sample_0(Maps_detail_0, s_two_0, bump_0, _S67), 2.0f).xy;
    var b2_0 : vec2<f32> = unpack_0(_Texture_sample_0(Maps_detail_0, s_two_0, _S68 * vec2<f32>(0.15999999642372131f), _S67), 2.0f).xy;
    if(wall_0)
    {
        bump_0 = b1_0 * vec2<f32>(1.5f) + b2_0 * vec2<f32>(0.55000001192092896f);
    }
    else
    {
        bump_0 = b1_0 * vec2<f32>(0.10000000149011612f) + b2_0 * vec2<f32>(0.035000000149011612f);
    }
    var n_1 : vec3<f32> = normalize(ng_0 + (e1_0 * vec3<f32>(bump_0.x) + e2_0 * vec3<f32>(bump_0.y)) * vec3<f32>(-1.0f));
    var nv_1 : f32 = dot(n_1, _S61);
    var n_2 : vec3<f32>;
    if((nv_1 < 0.029999999329447746f))
    {
        n_2 = normalize(n_1 + _S61 * vec3<f32>((0.029999999329447746f - nv_1)));
        nv_0 = 0.029999999329447746f;
    }
    else
    {
        n_2 = n_1;
        nv_0 = nv_1;
    }
    var _S70 : vec3<f32> = - _S61;
    var in_0 : vec3<f32> = refract(_S70, n_2, 0.7630000114440918f);
    var dir_0 : vec2<f32> = vec2<f32>(dot(in_0, e1_0), dot(in_0, e2_0)) / vec2<f32>(max(- dot(in_0, ng_0), 0.34999999403953552f));
    var turn_0 : mat2x2<f32> = mat2x2<f32>(vec2<f32>(0.82999998331069946f, 0.56000000238418579f), vec2<f32>(-0.56000000238418579f, 0.82999998331069946f));
    var broken_0 : f32 = smooth_step_0(0.36000001430511475f, 0.56000000238418579f, nz2_0);
    var net_0 : vec2<f32>;
    if(wall_0)
    {
        net_0 = vec2<f32>(9.0f, 34.0f);
    }
    else
    {
        net_0 = vec2<f32>(16.0f);
    }
    var _S71 : f32 = net_0.x * 0.0625f;
    var _S72 : f32 = _S62 * 0.0010999999940395355f;
    var _S73 : f32 = max(_S72 / clamp(nv_0, 0.14000000059604645f, 1.0f), 0.0070000002160668373f);
    var fine_0 : f32;
    var air_1 : f32;
    var crack_0 : f32;
    var i_1 : i32;
    if((near_0 > 0.0f))
    {
        i_1 = i32(0);
        fine_0 = 0.0f;
        loop
        {
            if((i_1 < i32(4)))
            {
            }
            else
            {
                break;
            }
            var d_5 : f32 = (f32(i_1) + _S63) * 0.10999999940395355f;
            var w_5 : f32 = 0.02199999988079071f + 0.045000001788139343f * d_5;
            var _S74 : f32 = max(fine_0, saturate((w_5 + _S73 - _Texture_sample_0(Maps_mount_0, s_two_0, (uv_0 + dir_0 * vec2<f32>(d_5)) / net_0, bias_0(mb_0 - 1.0f)).x * _S71) / _S73 * 0.5f) * exp(- d_5 * 4.5999999046325684f) * saturate(w_5 / _S73));
            i_1 = i_1 + i32(1);
            fine_0 = _S74;
        }
        var q_2 : vec2<f32> = x2A_0(turn_0, uv_0);
        var qd_0 : vec2<f32> = x2A_0(turn_0, dir_0);
        var _S75 : f32 = saturate(1.0f - _Texture_sample_0(Maps_mount_0, s_two_0, (q_2 + qd_0 * vec2<f32>(0.05000000074505806f)) / vec2<f32>(9.3999996185302734f), _S67).y * 0.21400000154972076f / max(_S72, 0.0070000002160668373f)) * broken_0 * saturate(9.0f / _S62);
        if(wall_0)
        {
            const _S76 : vec2<f32> = vec2<f32>(0.012000000104308128f, 0.0f);
            n_2 = normalize(n_2 - e1_0 * vec3<f32>(((_Texture_sample_0(Maps_mount_0, s_two_0, uv_0 / net_0 + _S76, _S67).x - _Texture_sample_0(Maps_mount_0, s_two_0, uv_0 / net_0 - _S76, _S67).x) * near_0)) * vec3<f32>(1.1000000238418579f));
        }
        var _S77 : f32 = _Texture_sample_0(Maps_mount_0, s_two_0, (q_2 + qd_0 * _S69) / vec2<f32>(6.6999998092651367f) + vec2<f32>(0.40000000596046448f), _S67).z * smooth_step_0(0.51999998092651367f, 0.6600000262260437f, nz_0) * near_0;
        if(wall_0)
        {
            air_1 = 0.0f;
        }
        else
        {
            air_1 = 0.37999999523162842f;
        }
        var _S78 : f32 = _S77 * air_1;
        var _S79 : f32 = fine_0;
        fine_0 = _S75;
        air_1 = _S78;
        crack_0 = _S79;
    }
    else
    {
        fine_0 = 0.0f;
        air_1 = 0.0f;
        crack_0 = 0.0f;
    }
    var crack_1 : f32 = crack_0 * (mix(0.55000001192092896f, 1.0f, broken_0) * near_0 * (1.0f - smooth_step_0(0.059999998658895493f, 0.2199999988079071f, _S73)));
    var milk_0 : f32 = smooth_step_0(0.34000000357627869f, 0.74000000953674316f, _Texture_sample_0(Maps_mount_0, s_two_0, (uv_0 + dir_0 * vec2<f32>(0.89999997615814209f)) / vec2<f32>(33.0f), _S67).w + 0.34999999403953552f * (nz_0 - 0.5f));
    var milk_1 : f32;
    if(wall_0)
    {
        var y_0 : f32 = _S59.y * 0.62000000476837158f + 3.5f * nz_0 + 0.059999998658895493f * (_S59.x + _S59.z);
        milk_1 = max(milk_0 * 0.80000001192092896f, smooth_step_0(0.15000000596046448f, 0.94999998807907104f, sin(y_0 * 2.0999999046325684f) * 0.5f + sin(y_0 * 5.3000001907348633f + 1.7000000476837158f) * 0.30000001192092896f + 0.40000000596046448f * (nz2_0 - 0.30000001192092896f)) * 0.75f);
    }
    else
    {
        milk_1 = milk_0;
    }
    var deep_0 : vec3<f32>;
    if(wall_0)
    {
        deep_0 = vec3<f32>(0.0040000001899898052f, 0.12999999523162842f, 0.28999999165534973f);
    }
    else
    {
        deep_0 = vec3<f32>(0.0060000000521540642f, 0.070000000298023224f, 0.11500000208616257f);
    }
    var pale_0 : vec3<f32>;
    if(wall_0)
    {
        pale_0 = vec3<f32>(0.10999999940395355f, 0.4699999988079071f, 0.68000000715255737f);
    }
    else
    {
        pale_0 = vec3<f32>(0.059999998658895493f, 0.28999999165534973f, 0.38999998569488525f);
    }
    var bed_0 : f32;
    if(wall_0)
    {
        bed_0 = 0.0f;
    }
    else
    {
        bed_0 = smooth_step_0(0.99199998378753662f, 0.97399997711181641f, _S66);
    }
    var _S80 : vec3<f32> = vec3<f32>(bed_0);
    var body_1 : vec3<f32> = mix(mix(deep_0, vec3<f32>(0.0080000003799796104f, 0.15000000596046448f, 0.28999999165534973f), _S80), mix(pale_0, vec3<f32>(0.12999999523162842f, 0.46000000834465027f, 0.63999998569488525f), _S80), vec3<f32>(milk_1));
    if(wall_0)
    {
        e1_0 = normalize(n_2 + vec3<f32>(0.0f, 0.40000000596046448f, 0.0f));
    }
    else
    {
        e1_0 = n_2;
    }
    var _S81 : vec3<f32> = sky_irr_0(e1_0);
    var _S82 : vec3<f32> = vec3<f32>(_S64);
    var c_6 : vec3<f32> = body_1 * _S81 * _S82;
    var c_7 : vec3<f32>;
    if(wall_0)
    {
        c_7 = c_6 * vec3<f32>((1.0f - 0.55000001192092896f * crack_1));
    }
    else
    {
        c_7 = c_6;
    }
    if(SUN_0)
    {
        c_7 = c_7 + f_0.sun_color_0.xyz * vec3<f32>(0.012000000104308128f, 0.045000001788139343f, 0.059999998658895493f) * vec3<f32>((0.34999999403953552f + milk_1)) * vec3<f32>((1.0f - smooth_step_0(0.5f, 0.75f, _S64)));
    }
    if(wall_0)
    {
        crack_0 = 0.0f;
    }
    else
    {
        crack_0 = 1.1000000238418579f;
    }
    var white_0 : f32 = saturate(crack_1 * crack_0 + fine_0 * 0.30000001192092896f + air_1 * 0.55000001192092896f + _S65 * 0.34999999403953552f);
    const _S83 : vec3<f32> = vec3<f32>(0.60000002384185791f, 0.77999997138977051f, 0.86000001430511475f);
    var c_8 : vec3<f32> = mix(c_7, _S83 * _S81 * _S82, vec3<f32>((white_0 * 0.72000002861022949f)));
    var l_7 : vec3<f32> = f_0.sun_dir_0.xyz;
    var sun_vis_0 : f32;
    var _S84 : bool;
    if(SUN_0)
    {
        var _S85 : vec2<f32> = _S59.xz;
        var over_0 : f32 = _Texture_sample_1(Maps_sun_h_0, s_cl0_0, grid_uv_0(s_0.sunh_grid_0, s_0.sunh_size_0, _S85)).x - f_0.sun_dir_0.w;
        var vis_0 : f32 = 1.0f - smooth_step_0(-0.014000000432133675f, 0.014000000432133675f, over_0);
        if((vis_0 > 0.0030000000260770321f))
        {
            var _S86 : vec4<f32> = cascade_pos_0(_S59, ng_0, _S63);
            var _S87 : f32 = _S86.w;
            var _S88 : bool = (_S87 < 0.0f);
            if(_S88)
            {
                _S84 = true;
            }
            else
            {
                _S84 = (_S87 > 1.5f);
            }
            if(_S84)
            {
                var far_t_0 : f32 = horizon_vis_0(f_0.sun_dir_0.w, _Texture_sample_1(Maps_tree_h_0, s_cl0_0, grid_uv_0(s_0.tree_grid_0, s_0.tree_size_0, _S85)).x, 0.017999999225139618f);
                if((_S87 > 1.5f))
                {
                    sun_vis_0 = mix(1.0f, far_t_0, smooth_step_0(0.36000001430511475f, 0.46000000834465027f, max(abs(_S86.x - 0.5f), abs(_S86.y - 0.5f))));
                }
                else
                {
                    sun_vis_0 = far_t_0;
                }
            }
            else
            {
                sun_vis_0 = 1.0f;
            }
            var _S89 : f32 = vis_0 * sun_vis_0;
            if(_S88)
            {
                fine_0 = 1.0f;
            }
            else
            {
                fine_0 = shadow_soft_0(Maps_shadow_0, _S86, _S63, i32(5));
            }
            sun_vis_0 = _S89 * fine_0;
        }
        else
        {
            sun_vis_0 = 0.0f;
        }
        var c_9 : vec3<f32> = c_8 + f_0.sun_color_0.xyz * vec3<f32>(sun_vis_0) * (mix(body_1, _S83, vec3<f32>((white_0 * 0.60000002384185791f))) * vec3<f32>(max((dot(n_2, l_7) + 0.30000001192092896f) / 1.2999999523162842f, 0.0f)) / vec3<f32>(3.1415927410125732f));
        if(wall_0)
        {
            var _S90 : f32 = - max(over_0, 0.0f);
            var _S91 : f32 = exp(_S90 * 26.0f);
            c_7 = c_9 + f_0.sun_color_0.xyz * mix(vec3<f32>(0.012000000104308128f, 0.36000001430511475f, 0.60000002384185791f), vec3<f32>(0.89999997615814209f, 0.74000000953674316f, 0.46000000834465027f), vec3<f32>(_S91)) * vec3<f32>((exp(_S90 * 3.0f) * smooth_step_0(-0.34999999403953552f, 0.25f, dot(_S70, l_7) + 0.34999999403953552f * (1.0f - abs(dot(ng_0, l_7)))) * (1.0f - vis_0))) * vec3<f32>((0.10000000149011612f + 0.15999999642372131f * milk_1 + 0.10000000149011612f * crack_1 + 0.15999999642372131f * _S91));
        }
        else
        {
            c_7 = c_9;
        }
    }
    else
    {
        sun_vis_0 = 0.0f;
        c_7 = c_8;
    }
    var _S92 : vec3<f32> = reflect(_S70, n_2);
    var r_3 : vec3<f32> = _S92;
    r_3[i32(1)] = abs(_S92.y);
    var fr_1 : f32 = 0.02199999988079071f + 0.9779999852180481f * pow5_0(1.0f - max(nv_0, 0.0f));
    var fr_2 : f32;
    if(wall_0)
    {
        fr_2 = fr_1 * (0.60000002384185791f * smooth_step_0(0.05000000074505806f, 0.55000001192092896f, r_3.y));
    }
    else
    {
        fr_2 = fr_1;
    }
    var fr_3 : f32 = fr_2 * (1.0f - 0.55000001192092896f * bed_0);
    var _S93 : f32 = smooth_step_0(0.40000000596046448f, 0.85000002384185791f, _S64);
    var c_10 : vec3<f32> = c_7 * vec3<f32>((1.0f - fr_3)) + mix(vec3<f32>(0.029999999329447746f, 0.15000000596046448f, 0.20999999344348907f), sky_base_0(r_3), vec3<f32>(_S93)) * vec3<f32>(fr_3);
    if(((f_0.misc_0.x) > 1.0f))
    {
        _S84 = true;
    }
    else
    {
        _S84 = ((f_0.air_0.w) > 0.0f);
    }
    if(_S84)
    {
        var _S94 : f32 = _S93 * (1.0f - 0.69999998807907104f * white_0);
        if(wall_0)
        {
            nv_0 = 0.34999999403953552f;
        }
        else
        {
            nv_0 = 1.0f;
        }
        var open_0 : f32 = _S94 * nv_0;
        var night_0 : vec3<f32> = vec3<f32>(0.0f);
        var night_1 : vec3<f32>;
        if(((f_0.air_0.w) > 0.0f))
        {
            night_1 = ice_aurora_0(Maps_noise_0, r_3) * vec3<f32>((0.039999999105930328f + 0.34000000357627869f * fr_3));
        }
        else
        {
            night_1 = night_0;
        }
        var h_3 : vec3<f32> = normalize(_S61 + l_7);
        c_7 = c_10 + (night_1 + vec3<f32>(1.0f, 0.81999999284744263f, 0.57999998331069946f) * vec3<f32>((min(ggx_0(max(dot(n_2, h_3), 0.0f), 0.12999999523162842f), 30.0f) * (0.02199999988079071f + 0.9779999852180481f * pow5_0(1.0f - max(dot(_S61, h_3), 0.0f))) * 0.10999999940395355f * smooth_step_0(1.0f, 1.5f, f_0.misc_0.x) * f_0.misc_0.y))) * vec3<f32>(open_0);
    }
    else
    {
        c_7 = c_10;
    }
    if(SUN_0)
    {
        _S84 = (sun_vis_0 > 0.0030000000260770321f);
    }
    else
    {
        _S84 = false;
    }
    if(_S84)
    {
        var h_4 : vec3<f32> = normalize(_S61 + l_7);
        var rough_1 : f32;
        if(wall_0)
        {
            rough_1 = 0.25999999046325684f;
        }
        else
        {
            rough_1 = 0.15000000596046448f + 0.10000000149011612f * milk_1;
        }
        c_7 = c_7 + f_0.sun_color_0.xyz * vec3<f32>(sun_vis_0) * vec3<f32>(min(ggx_0(max(dot(n_2, h_4), 0.0f), rough_1), 30.0f)) * vec3<f32>((0.02199999988079071f + 0.9779999852180481f * pow5_0(1.0f - max(dot(_S61, h_4), 0.0f)))) * vec3<f32>(0.25f) * vec3<f32>(max(dot(n_2, l_7), 0.0f));
    }
    if(LAMPS_0)
    {
        _S84 = ((s_0.lamp_color_0.w) > 0.0f);
    }
    else
    {
        _S84 = false;
    }
    if(_S84)
    {
        var lu_0 : vec2<f32> = grid_uv_0(s_0.lamp_grid_0, s_0.lamp_size_0, _S59.xz);
        if((all(((lu_0 > vec2<f32>(0.0f))))))
        {
            _S84 = (all(((lu_0 < vec2<f32>(1.0f)))));
        }
        else
        {
            _S84 = false;
        }
        if(_S84)
        {
            var ld_0 : vec4<f32> = _Texture_sample_1(Maps_lamp_dir_0, s_cl0_0, lu_0);
            var e_3 : f32 = _Texture_sample_1(Maps_lamp_map_0, s_cl0_0, lu_0).x * lamp_wave_0(ld_0.w);
            if((e_3 > 0.0020000000949949026f))
            {
                var h_5 : vec3<f32> = normalize(_S61 + normalize(ld_0.xyz + vec3<f32>(0.0f, 0.0010000000474974513f, 0.0f)));
                c_7 = c_7 + s_0.lamp_color_0.xyz * vec3<f32>(e_3) * (mix(body_1, vec3<f32>(0.69999998807907104f, 0.80000001192092896f, 0.85000002384185791f), vec3<f32>(max(white_0, 0.11999999731779099f))) / vec3<f32>(3.1415927410125732f) + vec3<f32>((min(ggx_0(max(dot(n_2, h_5), 0.0f), 0.23999999463558197f), 12.0f) * (0.029999999329447746f + 0.97000002861022949f * pow5_0(1.0f - max(dot(_S61, h_5), 0.0f))) * 0.25f)));
            }
        }
    }
    i_1 = i32(0);
    loop
    {
        if((i_1 < i32(f_0.wind_0.w)))
        {
        }
        else
        {
            break;
        }
        var i_2 : i32;
        if(i_1 == i32(1))
        {
            i_2 = max(i32(f_0.wind_0.w) - i32(s_0.extra_0.w), i32(1));
        }
        else
        {
            i_2 = i_1;
        }
        if((i_2 >= i32(f_0.wind_0.w)))
        {
            break;
        }
        var _S95 : i32 = i_2;
        var d_6 : vec3<f32> = f_0.near_lamps_0.data_2[_S95].pos_0.xyz - _S59;
        var d2_0 : f32 = dot(d_6, d_6) + 0.019999999552965164f;
        if((d2_0 > 400.0f))
        {
            i_1 = i_2 + i32(1);
            continue;
        }
        c_7 = c_7 + body_1 * f_0.near_lamps_0.data_2[_S95].color_0.xyz * vec3<f32>(f_0.near_lamps_0.data_2[_S95].pos_0.w) * vec3<f32>(max(dot(n_2, d_6) * inverseSqrt(d2_0) + 0.11999999731779099f, 0.0f)) / vec3<f32>(d2_0) * vec3<f32>((1.0f - smooth_step_0(200.0f, 400.0f, d2_0))) / vec3<f32>(3.1415927410125732f);
        i_1 = i_2 + i32(1);
    }
    var rd_0 : vec3<f32> = _S59 - f_0.rider_0.xyz;
    var _S96 : vec2<f32> = rd_0.xz;
    var r2_0 : f32 = dot(_S96, _S96);
    if((r2_0 < 9.0f))
    {
        var _S97 : f32 = max(- rd_0.y - 0.55000001192092896f, 0.0f);
        c_7 = c_7 * vec3<f32>((1.0f - 0.5f * exp(- r2_0 / (0.10000000149011612f + 0.2199999988079071f * _S97 * _S97 + 0.11999999731779099f)) / (1.0f + 1.6000000238418579f * _S97 * _S97)));
    }
    return c_7;
}

fn motion_px_0( _S98 : vec4<f32>,  _S99 : vec4<f32>) -> vec2<f32>
{
    return (_S99.xy / vec2<f32>(_S99.w) - _S98.xy / vec2<f32>(_S98.w)) * vec2<f32>(0.5f, -0.5f) * f_0.viewport_0.xy;
}

fn beam_at_0( _S100 : vec3<f32>) -> vec4<f32>
{
    var d_7 : vec3<f32> = f_0.beam_0[i32(0)].xyz - _S100;
    var r2_1 : f32 = dot(d_7, d_7) + 0.0099999997764825821f;
    var d_8 : vec3<f32> = d_7 * vec3<f32>(inverseSqrt(r2_1));
    var c_11 : f32 = dot(- d_8, f_0.beam_0[i32(1)].xyz);
    return vec4<f32>(d_8, f_0.beam_0[i32(0)].w * (0.20000000298023224f * smooth_step_0(0.72000002861022949f, 0.97000002861022949f, c_11) + 0.80000001192092896f * smooth_step_0(f_0.beam_0[i32(1)].w, 0.99400001764297485f, c_11)) / (1.0f + r2_1 / 484.0f) * (1.0f - smooth_step_0(4200.0f, 9800.0f, r2_1)));
}

@fragment
fn terrain_fs( _S101 : pixelInput_0, @builtin(position) pos_1 : vec4<f32>) -> GOut_0
{
    var ao_1 : f32;
    var ev_0 : vec3<f32> = f_0.eye_0.xyz - _S101.w_3;
    var t_5 : f32 = length(ev_0);
    var v_11 : vec3<f32> = ev_0 / vec3<f32>(t_5);
    var noise_0 : f32 = blue_0(Maps_blue_0, pos_1.xy, f_0.jitter_0.z);
    var mb_1 : f32 = s_0.lod_0.z;
    var _S102 : f32 = _S101.w_3.y;
    var alt_0 : f32 = _S102 - s_0.valley_0.x;
    var rk_0 : f32;
    var rad_0 : vec3<f32>;
    if(FAR_0)
    {
        var _S103 : vec2<f32> = _S101.w_3.xz;
        var _S104 : Bias_0 = bias_0(mb_1);
        var g_3 : vec2<f32> = _Texture_sample_0(Maps_far_grad_0, s_cl_0, grid_uv_0(s_0.far_grid_0, s_0.far_size_0, _S103), _S104).xy;
        var steep_0 : f32 = smooth_step_0(0.89999997615814209f, 0.60000002384185791f, inverseSqrt(1.0f + dot(g_3, g_3)));
        var d1_0 : vec3<f32> = unpack_0(_Texture_sample_0(Maps_mount_0, s_two_0, _S103 / vec2<f32>(1100.0f), _S104), 32.0f).xyz;
        var _S105 : vec2<f32> = _S101.w_3.zx;
        var d2_1 : vec3<f32> = unpack_0(_Texture_sample_0(Maps_mount_0, s_two_0, _S105 / vec2<f32>(230.0f) + vec2<f32>(0.37000000476837158f), _S104), 32.0f).xyz;
        var g_4 : vec2<f32> = g_3 + (d1_0.xy * vec2<f32>(0.086363635957241058f) * vec2<f32>((0.11999999731779099f + 0.87999999523162842f * steep_0)) + vec2<f32>(d2_1.y, d2_1.x) * vec2<f32>(0.060869563370943069f) * vec2<f32>((0.20000000298023224f + 0.80000001192092896f * steep_0)));
        var n_3 : vec3<f32> = normalize(vec3<f32>(- g_4.x, 1.0f, - g_4.y));
        var nz_1 : f32 = _Texture_sample_0(Maps_noise_0, s_two_0, _S103 * vec2<f32>(0.0015999999595806003f), _S104).x;
        var nz2_1 : f32 = _Texture_sample_0(Maps_noise_0, s_two_0, _S105 * vec2<f32>(0.0074999998323619366f), _S104).x;
        var _S106 : f32 = n_3.y;
        var rk_1 : f32 = smooth_step_0(0.69999998807907104f, 0.55000001192092896f, _S106 + 0.20000000298023224f * (nz_1 - 0.5f) + 0.15999999642372131f * (nz2_1 - 0.5f));
        if((rk_1 > 0.0099999997764825821f))
        {
            var side_1 : f32 = dot(_S103, vec2<f32>(0.80000001192092896f, 0.60000002384185791f));
            rk_0 = rk_1 * (1.0f - 0.92000001668930054f * (smooth_step_0(0.43999999761581421f, 0.60000002384185791f, _Texture_sample_0(Maps_noise_0, s_two_0, vec2<f32>(side_1 * 0.002099999925121665f + _S102 * 0.0010999999940395355f, _S102 * 0.004999999888241291f - side_1 * 0.000699999975040555f), _S104).x * 0.55000001192092896f + _Texture_sample_0(Maps_noise_0, s_two_0, vec2<f32>(side_1 * 0.010499999858438969f - _S102 * 0.0030000000260770321f, _S102 * 0.017000000923871994f + side_1 * 0.0020000000949949026f), _S104).x * 0.44999998807907104f + (0.5f - d1_0.z) * 0.80000001192092896f + (0.44999998807907104f - d2_1.z) * 0.44999998807907104f) * smooth_step_0(0.15999999642372131f, 0.40000000596046448f, _S106)));
        }
        else
        {
            rk_0 = rk_1;
        }
        var u_0 : Surf_0;
        u_0.albedo_0 = vec3<f32>(0.89999997615814209f, 0.92500001192092896f, 0.95999997854232788f);
        var _S107 : f32 = 1.0f - rk_0;
        u_0.sss_0 = 0.34999999403953552f * _S107;
        u_0.rough_0 = 0.62000000476837158f;
        u_0.sheen_0 = 0.0f;
        u_0.ao_0 = 1.0f;
        u_0.emissive_0 = vec3<f32>(0.0f);
        u_0.snow_0 = _S107;
        if((rk_0 > 0.0099999997764825821f))
        {
            u_0.albedo_0 = mix(u_0.albedo_0, rock_albedo_0(_S101.w_3 * vec3<f32>(0.11999999731779099f), mb_1), vec3<f32>(rk_0));
        }
        var cov_0 : f32 = _Texture_sample_1(Maps_cover_0, s_cl_0, half_uv_0(s_0.far_grid_0, s_0.far_half_0, _S103)).x * smooth_step_0(900.0f, 2100.0f, t_5);
        if((cov_0 > 0.0099999997764825821f))
        {
            var c_12 : vec2<f32> = _S103 / vec2<f32>(13.0f) + vec2<f32>(nz_1, nz2_1) * vec2<f32>(11.0f);
            var h_6 : vec4<f32> = hash24_0(c_12);
            var _S108 : vec2<f32> = vec2<f32>(0.5f);
            var tr_0 : f32 = mix(step(h_6.x, cov_0) * smooth_step_0(0.55000001192092896f, 0.18000000715255737f, length((fract(c_12) - _S108 - (h_6.yz - _S108) * vec2<f32>(0.40000000596046448f)) * vec2<f32>(1.0f, 0.55000001192092896f))), cov_0 * 0.62000000476837158f, saturate(max(length((fwidth((c_12)))), 0.0010000000474974513f) * 1.2999999523162842f - 0.25f));
            u_0.albedo_0 = mix(u_0.albedo_0, vec3<f32>(0.075000002980232239f, 0.085000000894069672f, 0.10000000149011612f), vec3<f32>((tr_0 * 0.92000001668930054f)));
            u_0.sss_0 = u_0.sss_0 * (1.0f - tr_0);
        }
        var fh_0 : f32 = _Texture_sample_1(Maps_far_sun_0, s_cl0_0, grid_uv_0(s_0.fsun_grid_0, s_0.fsun_size_0, _S103)).x;
        var rad_1 : vec3<f32> = u_0.albedo_0 * sky_irr_0(n_3);
        var lift_0 : f32 = s_0.alpen_0.w * sqrt(max(alt_0, 0.0f));
        var vis_1 : f32 = horizon_vis_0(f_0.sun_dir_0.w + lift_0 * 0.34999999403953552f, fh_0, 0.019999999552965164f);
        if(SUN_0)
        {
            rad_0 = rad_1 + sun_light_0(u_0, n_3, v_11, vis_1);
        }
        else
        {
            rad_0 = rad_1;
        }
        rad_0 = rad_0 + u_0.albedo_0 * s_0.alpen_0.xyz * vec3<f32>(max((dot(n_3, normalize(vec3<f32>(f_0.sun_dir_0.x, 0.10000000149011612f, f_0.sun_dir_0.z))) + 0.25f) / 1.25f, 0.0f)) * vec3<f32>(smooth_step_0(-0.019999999552965164f, 0.029999999329447746f, f_0.sun_dir_0.w + lift_0 - max(fh_0, -0.019999999552965164f))) * vec3<f32>(smooth_step_0(250.0f, 1000.0f, alt_0));
    }
    else
    {
        var _S109 : vec2<f32> = _S101.w_3.xz;
        var uv_1 : vec2<f32> = half_uv_0(s_0.near_grid_0, s_0.near_half_0, _S109);
        var _S110 : Bias_0 = bias_0(mb_1);
        var g_5 : vec2<f32> = mix(_S101.grad_0, _Texture_sample_0(Maps_near_grad_0, s_cl_0, uv_1, _S110).xy, vec2<f32>(smooth_step_0(16.0f, 40.0f, t_5)));
        var sf_0 : vec4<f32> = _Texture_sample_1(Maps_surface_0, s_cl_0, uv_1);
        var groomed_0 : f32 = smooth_step_0(0.25f, 0.75f, sf_0.x);
        var rock_0 : f32 = sf_0.z;
        var sky_0 : f32 = sf_0.w;
        var nyb_0 : f32 = inverseSqrt(1.0f + dot(g_5, g_5));
        var _S111 : bool;
        if(ICE_0)
        {
            _S111 = ((sf_0.y) > 0.0099999997764825821f);
        }
        else
        {
            _S111 = false;
        }
        var ic_0 : f32;
        if(_S111)
        {
            var _S112 : f32 = _S101.w_3.z;
            ic_0 = smooth_step_0(0.43999999761581421f, 0.56000000238418579f, sf_0.y + 0.62000000476837158f * (_Texture_sample_0(Maps_noise_0, s_two_0, vec2<f32>(_S101.w_3.x * 0.093999996781349182f + _S112 * 0.019999999552965164f, _S112 * 0.041000001132488251f), _S110).x - 0.4699999988079071f) + 0.30000001192092896f * (_Texture_sample_0(Maps_noise_0, s_two_0, _S109 * vec2<f32>(0.43000000715255737f), _S110).y - 0.4699999988079071f));
        }
        else
        {
            ic_0 = 0.0f;
        }
        var _S113 : vec3<f32> = vec3<f32>(0.0f);
        if(ICE_0)
        {
            _S111 = (ic_0 > 0.0040000001899898052f);
        }
        else
        {
            _S111 = false;
        }
        var cav_0 : f32;
        var frozen_0 : vec3<f32>;
        if(_S111)
        {
            var _S114 : vec2<f32> = trail_w_0(_S109);
            if(((s_0.lod_0.w) > 0.0f))
            {
                _S111 = ((_S114.y) > 0.0f);
            }
            else
            {
                _S111 = false;
            }
            if(_S111)
            {
                _S111 = (t_5 < 80.0f);
            }
            else
            {
                _S111 = false;
            }
            if(_S111)
            {
                cav_0 = 0.44999998807907104f * smooth_step_0(0.029999999329447746f, 0.2199999988079071f, trail_at_0(Maps_tr0_0, Maps_tr1_0, _S114, _S109).x);
            }
            else
            {
                cav_0 = 0.0f;
            }
            var _S115 : vec3<f32> = ice_ground_0(_S101.w_3, g_5, v_11, t_5, noise_0, sky_0, cav_0);
            if((ic_0 > 0.99599999189376831f))
            {
                var o_0 : GOut_0;
                o_0.color_1 = vec4<f32>(_S115, 1.0f);
                o_0.motion_0 = motion_px_0(_S101.cur_0, _S101.prev_0);
                o_0.depth_0 = 1.0f / pos_1.w;
                return o_0;
            }
            frozen_0 = _S115;
        }
        else
        {
            frozen_0 = _S113;
        }
        var mask_0 : f32 = _Texture_sample_1(Maps_noise_0, s_two_0, _S109 * vec2<f32>(0.0065000001341104507f)).x;
        var da_0 : vec4<f32> = unpack_0(_Texture_sample_0(Maps_detail_0, s_rep_0, x2A_0(mat2x2<f32>(vec2<f32>(0.89999997615814209f, -0.41999998688697815f), vec2<f32>(0.41999998688697815f, 0.89999997615814209f)), _S109) * vec2<f32>(0.079999998211860657f), _S110), 2.0f);
        var db_0 : vec4<f32> = unpack_0(_Texture_sample_0(Maps_detail_0, s_two_0, x2A_0(mat2x2<f32>(vec2<f32>(0.73000001907348633f, 0.68000000715255737f), vec2<f32>(-0.68000000715255737f, 0.73000001907348633f)), _S109) * vec2<f32>(0.023299999535083771f), _S110), 2.0f);
        var _S116 : f32 = da_0.x;
        var _S117 : f32 = da_0.y;
        var _S118 : f32 = db_0.x;
        var _S119 : f32 = db_0.y;
        var dg_0 : vec2<f32> = vec2<f32>(0.89999997615814209f * _S116 + 0.41999998688697815f * - _S117, 0.41999998688697815f * _S116 + 0.89999997615814209f * _S117) * vec2<f32>(mix(1.7000000476837158f, 1.0f, mask_0)) + vec2<f32>(0.73000001907348633f * _S118 + 0.68000000715255737f * _S119, 0.73000001907348633f * _S119 - 0.68000000715255737f * _S118) * vec2<f32>(0.15999999642372131f) * vec2<f32>(mix(0.40000000596046448f, 1.2000000476837158f, mask_0)) + (_Texture_sample_0(Maps_noise_0, s_two_0, _S109 * vec2<f32>(1.9299999475479126f), _S110).xy - vec2<f32>(0.48500001430511475f)) * vec2<f32>(0.40000000596046448f);
        var _S120 : f32 = da_0.z;
        var _S121 : f32 = 1.0f - 0.11999999731779099f * saturate(0.5f - _S120);
        var dg_1 : vec2<f32>;
        if((groomed_0 > 0.0099999997764825821f))
        {
            var _S122 : f32 = _S101.w_3.z;
            var gz_0 : f32 = clamp((_S122 - s_0.groom_0.x) * s_0.groom_0.y, 0.0f, s_0.groom_0.z - 1.0099999904632568f);
            var gi_0 : u32 = u32(gz_0);
            var ga_0 : vec2<f32> = mix(groom_1[gi_0], groom_1[gi_0 + u32(1)], vec2<f32>((gz_0 - f32(gi_0))));
            var _S123 : f32 = ga_0.y;
            var cs_1 : f32 = inverseSqrt(1.0f + _S123 * _S123);
            var c_13 : f32 = (_S101.w_3.x - ga_0.x) * cs_1;
            var lane_0 : f32 = c_13 / 5.1999998092651367f + 0.013000000268220901f * sin(_S122 * 0.20999999344348907f);
            var li_0 : f32 = floor(lane_0);
            var lf_0 : f32 = lane_0 - li_0;
            var ph_0 : f32 = (c_13 + 0.035000000149011612f * sin(_S122 * 0.37000000476837158f + li_0 * 2.0999999046325684f) + li_0 * 0.070000000298023224f) * 46.5421142578125f;
            var am_0 : f32 = exp(- sq_0(length(vec2<f32>(dpdx(ph_0), dpdy(ph_0))) * 0.60000002384185791f)) * (0.75f + 0.5f * _S120) * mix(1.0f, 0.55000001192092896f, smooth_step_0(6.0f, 45.0f, t_5));
            var _S124 : vec2<f32> = vec2<f32>(groomed_0);
            var dg_2 : vec2<f32> = mix(dg_0, dg_0 * vec2<f32>(0.30000001192092896f), _S124) + vec2<f32>(cs_1, - cs_1 * _S123) * vec2<f32>((0.5f * am_0 * (cos(ph_0) + 0.2800000011920929f * cos(2.0f * ph_0)) + (exp(- sq_0((lf_0 - 0.029999999329447746f) / 0.012000000104308128f)) - exp(- sq_0((lf_0 - 0.054999999701976776f) / 0.012000000104308128f))) * 0.2800000011920929f * (1.0f - smooth_step_0(20.0f, 70.0f, t_5)))) * _S124;
            cav_0 = 1.0f - (0.2199999988079071f - 0.2199999988079071f * sin(ph_0)) * am_0 * groomed_0;
            dg_1 = dg_2;
        }
        else
        {
            cav_0 = _S121;
            dg_1 = dg_0;
        }
        var _S125 : vec2<f32> = trail_w_0(_S109);
        var _S126 : vec4<f32> = vec4<f32>(0.0f);
        if(((s_0.lod_0.w) > 0.0f))
        {
            _S111 = ((_S125.y) > 0.0f);
        }
        else
        {
            _S111 = false;
        }
        if(_S111)
        {
            _S111 = (t_5 < 120.0f);
        }
        else
        {
            _S111 = false;
        }
        var fresh_0 : f32;
        var tao_0 : f32;
        var ts_0 : f32;
        var i_3 : i32;
        var tc_0 : vec4<f32>;
        if(_S111)
        {
            var tc_1 : vec4<f32> = trail_at_0(Maps_tr0_0, Maps_tr1_0, _S125, _S109);
            var _S127 : f32 = tc_1.w;
            var _S128 : f32 = _S125.x;
            if((_S128 > 0.5f))
            {
                fresh_0 = 0.039999999105930328f;
            }
            else
            {
                fresh_0 = 0.15999999642372131f;
            }
            var _S129 : vec2<f32> = vec2<f32>(fresh_0, 0.0f);
            var _S130 : vec2<f32> = vec2<f32>(0.0f, fresh_0);
            var _S131 : f32 = tc_1.x;
            var used_0 : f32 = saturate(_S131 * 6.0f + tc_1.y * 3.0f);
            var dg_3 : vec2<f32> = mix(dg_1, dg_1 * vec2<f32>(0.34999999403953552f), vec2<f32>(saturate(_S131 * 5.0f))) + (clamp(vec2<f32>(trail_h_0(trail_at_0(Maps_tr0_0, Maps_tr1_0, _S125, _S109 + _S129)) - trail_h_0(trail_at_0(Maps_tr0_0, Maps_tr1_0, _S125, _S109 - _S129)), trail_h_0(trail_at_0(Maps_tr0_0, Maps_tr1_0, _S125, _S109 + _S130)) - trail_h_0(trail_at_0(Maps_tr0_0, Maps_tr1_0, _S125, _S109 - _S130))) / vec2<f32>((2.0f * fresh_0)), vec2<f32>(-1.6000000238418579f), vec2<f32>(1.6000000238418579f)) + unpack_0(_Texture_sample_0(Maps_detail_0, s_two_0, _S109 * vec2<f32>(0.43000000715255737f), _S110), 2.0f).xy * vec2<f32>(tc_1.z) * vec2<f32>(2.5999999046325684f));
            var _S132 : f32 = 1.0f - 0.62000000476837158f * smooth_step_0(0.05000000074505806f, 0.60000002384185791f, _S131);
            if(SUN_0)
            {
                _S111 = ((used_0 + _S128) > 0.019999999552965164f);
            }
            else
            {
                _S111 = false;
            }
            if(_S111)
            {
                _S111 = (t_5 < 60.0f);
            }
            else
            {
                _S111 = false;
            }
            if(_S111)
            {
                var az_0 : vec2<f32> = normalize(f_0.sun_dir_0.xz);
                var _S133 : f32 = f_0.sun_dir_0.w - dot(g_5, az_0);
                var _S134 : f32 = trail_h_0(tc_1) + 0.0099999997764825821f;
                tao_0 = 0.0f;
                i_3 = i32(0);
                ts_0 = 0.05000000074505806f;
                loop
                {
                    if((i_3 < i32(8)))
                    {
                    }
                    else
                    {
                        break;
                    }
                    var _S135 : f32 = max(tao_0, saturate((trail_h_0(trail_at_0(Maps_tr0_0, Maps_tr1_0, _S125, _S109 + az_0 * vec2<f32>(ts_0))) - _S134 - _S133 * ts_0) / (0.017999999225139618f + 0.090000003576278687f * ts_0)) * (1.0f - smooth_step_0(0.25f, 1.1000000238418579f, ts_0)));
                    var _S136 : i32 = i_3 + i32(1);
                    var q_3 : f32 = ts_0 * 1.5f;
                    tao_0 = _S135;
                    i_3 = _S136;
                    ts_0 = q_3;
                }
                tao_0 = 1.0f - saturate(tao_0);
            }
            else
            {
                tao_0 = 1.0f;
            }
            var _S137 : f32 = tao_0;
            fresh_0 = _S127;
            tc_0 = tc_1;
            tao_0 = _S132;
            ts_0 = _S137;
            dg_1 = dg_3;
        }
        else
        {
            fresh_0 = 0.0f;
            tc_0 = _S126;
            tao_0 = 1.0f;
            ts_0 = 1.0f;
        }
        var gd_0 : vec2<f32> = g_5 + dg_1;
        if((rock_0 > 0.019999999552965164f))
        {
            _S111 = true;
        }
        else
        {
            _S111 = (nyb_0 < 0.80000001192092896f);
        }
        var gd_1 : vec2<f32>;
        if(_S111)
        {
            var rn_0 : f32 = _Texture_sample_0(Maps_noise_0, s_two_0, _S109 * vec2<f32>(0.071000002324581146f), _S110).x;
            var _S138 : f32 = rn_0 - 0.5f;
            var _S139 : f32 = _Texture_sample_0(Maps_noise_0, s_two_0, _S101.w_3.zx * vec2<f32>(0.31000000238418579f), _S110).z - 0.5f;
            var rk_2 : f32 = saturate(smooth_step_0(0.30000001192092896f, 0.55000001192092896f, rock_0 + 0.55000001192092896f * _S138 + 0.20000000298023224f * _S139) + smooth_step_0(0.6600000262260437f, 0.51999998092651367f, nyb_0 + 0.15999999642372131f * _S138 + 0.10000000149011612f * _S139)) * (1.0f - smooth_step_0(0.34999999403953552f, 0.75f, _S120 * 0.60000002384185791f + rn_0 * 0.5f) * 0.55000001192092896f * smooth_step_0(0.44999998807907104f, 0.80000001192092896f, nyb_0));
            if(ICE_0)
            {
                rk_0 = rk_2 * (smooth_step_0(0.019999999552965164f, 0.20000000298023224f, rock_0) * (1.0f - smooth_step_0(0.05000000074505806f, 0.30000001192092896f, sf_0.y)));
            }
            else
            {
                rk_0 = rk_2;
            }
            if((rk_0 > 0.0099999997764825821f))
            {
                gd_1 = mix(gd_0, g_5 * vec2<f32>(1.0499999523162842f) + unpack_0(_Texture_sample_0(Maps_detail_0, s_two_0, vec2<f32>(_S101.w_3.x + _S101.w_3.z, _S102 * 1.7000000476837158f) * vec2<f32>(0.10999999940395355f), _S110), 2.0f).xy * vec2<f32>(2.4000000953674316f), vec2<f32>(rk_0));
            }
            else
            {
                gd_1 = gd_0;
            }
        }
        else
        {
            gd_1 = gd_0;
            rk_0 = 0.0f;
        }
        var n_4 : vec3<f32> = normalize(vec3<f32>(- gd_1.x, 1.0f, - gd_1.y));
        var ng_1 : vec3<f32> = normalize(vec3<f32>(- g_5.x, 1.0f, - g_5.y));
        var nv_2 : f32 = dot(n_4, v_11);
        var n_5 : vec3<f32>;
        if((nv_2 < 0.039999999105930328f))
        {
            n_5 = normalize(n_4 + v_11 * vec3<f32>((0.039999999105930328f - nv_2)));
        }
        else
        {
            n_5 = n_4;
        }
        var u_1 : Surf_0;
        const _S140 : vec3<f32> = vec3<f32>(0.89999997615814209f, 0.92500001192092896f, 0.95999997854232788f);
        u_1.rough_0 = 0.60000002384185791f;
        u_1.sss_0 = 0.34999999403953552f;
        u_1.sheen_0 = 0.0f;
        u_1.emissive_0 = _S113;
        u_1.snow_0 = 1.0f;
        u_1.ao_0 = sky_0;
        u_1.albedo_0 = mix(_S140, vec3<f32>(0.87000000476837158f, 0.89999997615814209f, 0.94999998807907104f), vec3<f32>(saturate(fresh_0 * tc_0.z)));
        if((rk_0 > 0.0099999997764825821f))
        {
            u_1.albedo_0 = mix(u_1.albedo_0, rock_albedo_0(_S101.w_3, mb_1), vec3<f32>(rk_0));
            var _S141 : f32 = 1.0f - rk_0;
            u_1.sss_0 = u_1.sss_0 * _S141;
            u_1.rough_0 = mix(u_1.rough_0, 0.80000001192092896f, rk_0);
            u_1.snow_0 = _S141;
        }
        var rd_1 : vec3<f32> = _S101.w_3 - f_0.rider_0.xyz;
        var _S142 : f32 = u_1.ao_0 * tao_0 * cav_0;
        var _S143 : vec2<f32> = rd_1.xz;
        var r2_2 : f32 = dot(_S143, _S143);
        i_3 = max(i32(f_0.wind_0.w) - i32(s_0.extra_0.w), i32(1));
        var ao_2 : f32 = _S142;
        loop
        {
            if((i_3 < i32(f_0.wind_0.w)))
            {
            }
            else
            {
                break;
            }
            var k_1 : i32 = i32(f_0.near_lamps_0.data_2[i_3].color_0.w);
            if(k_1 == i32(0))
            {
                i_3 = i_3 + i32(1);
                continue;
            }
            var _S144 : vec2<f32> = (_S101.w_3 - body_0[k_1].xyz).xz;
            var c_14 : f32 = dot(_S144, _S144);
            if((c_14 < 4.0f))
            {
                ao_1 = ao_2 * (1.0f - 0.55000001192092896f * exp(- c_14 / 0.15999999642372131f));
            }
            else
            {
                ao_1 = ao_2;
            }
            ao_2 = ao_1;
            i_3 = i_3 + i32(1);
        }
        if((r2_2 < 9.0f))
        {
            var _S145 : f32 = max(- rd_1.y - 0.55000001192092896f, 0.0f);
            ao_2 = ao_2 * (1.0f - 0.55000001192092896f * exp(- r2_2 / (0.10000000149011612f + 0.2199999988079071f * _S145 * _S145 + 0.11999999731779099f)) / (1.0f + 1.6000000238418579f * _S145 * _S145));
        }
        if(((s_0.bear_0.w) > 0.0f))
        {
            var bd_0 : vec3<f32> = _S101.w_3 - s_0.bear_0.xyz;
            var _S146 : vec2<f32> = bd_0.xz;
            var b2_1 : f32 = dot(_S146, _S146);
            if((b2_1 < 17.0f))
            {
                var _S147 : f32 = max(- bd_0.y - 0.10000000149011612f, 0.0f);
                ao_2 = ao_2 * (1.0f - 0.60000002384185791f * exp(- b2_1 / 1.6000000238418579f) / (1.0f + 1.6000000238418579f * _S147 * _S147));
            }
        }
        if((t_5 < 80.0f))
        {
            i_3 = i32(0);
            ao_1 = 1.0f;
            loop
            {
                if((i_3 < i32(6)))
                {
                    _S111 = ((s_0.rails_0[i_3 + i32(1)].z) > 0.0f);
                }
                else
                {
                    _S111 = false;
                }
                if(_S111)
                {
                }
                else
                {
                    break;
                }
                var ra_0 : vec2<f32> = s_0.rails_0[i_3].xy;
                var rb_0 : vec2<f32> = s_0.rails_0[i_3].zw - ra_0;
                var rq_0 : vec2<f32> = _S109 - ra_0;
                var rl2_0 : f32 = dot(rb_0, rb_0);
                var ru_0 : f32 = dot(rq_0, rb_0) / rl2_0;
                var rc_0 : f32 = saturate(ru_0);
                var ril_0 : f32 = inverseSqrt(rl2_0);
                var along_0 : f32 = (ru_0 - rc_0) * rl2_0 * ril_0;
                var _S148 : f32 = max(abs(dot(rq_0, vec2<f32>(- rb_0.y, rb_0.x)) * ril_0 - s_0.rails_0[i_3 + i32(1)].x * 4.0f * rc_0 * (1.0f - rc_0)) - s_0.rails_0[i_3 + i32(1)].y, 0.0f);
                var shade_0 : f32 = ao_1 * (1.0f - s_0.rails_0[i_3 + i32(1)].z * exp(- (_S148 * _S148 + along_0 * along_0) / 0.15000000596046448f) * (1.0f - smooth_step_0(55.0f, 80.0f, t_5)));
                i_3 = i_3 + i32(2);
                ao_1 = shade_0;
            }
        }
        else
        {
            ao_1 = 1.0f;
        }
        var ao_3 : f32 = ao_2 * ao_1;
        if(((s_0.slide_0[i32(2)].x) > 0.0030000000260770321f))
        {
            var q_4 : vec3<f32> = _S101.w_3 - s_0.slide_0[i32(0)].xyz;
            ao_2 = ao_3 * (1.0f - 0.55000001192092896f * (exp(- max(dot(q_4, s_0.slide_0[i32(1)].xyz), 0.0f) / (s_0.slide_0[i32(1)].w * 1.2999999523162842f)) * smooth_step_0(s_0.slide_0[i32(0)].w * 1.7000000476837158f, s_0.slide_0[i32(0)].w * 0.80000001192092896f, abs(dot(q_4.xz, vec2<f32>(- s_0.slide_0[i32(1)].z, s_0.slide_0[i32(1)].x)))) * s_0.slide_0[i32(2)].x));
        }
        else
        {
            ao_2 = ao_3;
        }
        var _S149 : vec3<f32> = vec3<f32>(1.0f);
        var rad_2 : vec3<f32> = u_1.albedo_0 * sky_irr_0(n_5) * vec3<f32>(ao_2) * mix(_S149, mix(vec3<f32>(0.94999998807907104f, 0.99000000953674316f, 1.0499999523162842f), vec3<f32>(0.69999998807907104f, 0.94999998807907104f, 1.1599999666213989f), vec3<f32>(saturate(f_0.sun_color_0.x * 0.25f))), vec3<f32>(u_1.snow_0));
        var nl_1 : f32;
        if(SUN_0)
        {
            var vis_2 : f32 = horizon_vis_0(f_0.sun_dir_0.w, _Texture_sample_1(Maps_sun_h_0, s_cl0_0, grid_uv_0(s_0.sunh_grid_0, s_0.sunh_size_0, _S109)).x, 0.014000000432133675f);
            if((vis_2 > 0.0030000000260770321f))
            {
                var _S150 : vec4<f32> = cascade_pos_0(_S101.w_3, ng_1, noise_0);
                var _S151 : f32 = _S150.w;
                var _S152 : bool = (_S151 < 0.0f);
                if(_S152)
                {
                    _S111 = true;
                }
                else
                {
                    _S111 = (_S151 > 1.5f);
                }
                if(_S111)
                {
                    var far_t_1 : f32 = horizon_vis_0(f_0.sun_dir_0.w, _Texture_sample_1(Maps_tree_h_0, s_cl0_0, grid_uv_0(s_0.tree_grid_0, s_0.tree_size_0, _S109)).x, 0.017999999225139618f);
                    if((_S151 > 1.5f))
                    {
                        nl_1 = mix(1.0f, far_t_1, smooth_step_0(0.36000001430511475f, 0.46000000834465027f, max(abs(_S150.x - 0.5f), abs(_S150.y - 0.5f))));
                    }
                    else
                    {
                        nl_1 = far_t_1;
                    }
                }
                else
                {
                    nl_1 = 1.0f;
                }
                if(_S152)
                {
                    fresh_0 = 1.0f;
                }
                else
                {
                    fresh_0 = shadow_soft_0(Maps_shadow_0, _S150, noise_0, i32(5));
                }
                nl_1 = vis_2 * (nl_1 * fresh_0 * ts_0);
            }
            else
            {
                nl_1 = vis_2;
            }
            var rad_3 : vec3<f32> = rad_2 + sun_light_0(u_1, n_5, v_11, nl_1) * mix(_S149, vec3<f32>(0.93000000715255737f, 0.87000000476837158f, 0.74000000953674316f), vec3<f32>(u_1.snow_0));
            if((t_5 < 90.0f))
            {
                _S111 = (nl_1 > 0.0099999997764825821f);
            }
            else
            {
                _S111 = false;
            }
            if(_S111)
            {
                rad_0 = rad_3 + f_0.sun_color_0.xyz * vec3<f32>(nl_1) * vec3<f32>(u_1.snow_0) * vec3<f32>((1.0f - 0.60000002384185791f * saturate(tc_0.x * 4.0f))) * vec3<f32>(glints_0(_S109, v_11, f_0.sun_dir_0.xyz, t_5)) * vec3<f32>(s_0.extra_0.y) * vec3<f32>((1.0f - smooth_step_0(45.0f, 90.0f, t_5))) * vec3<f32>(3.0f);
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
            _S111 = ((s_0.lamp_color_0.w) > 0.0f);
        }
        else
        {
            _S111 = false;
        }
        if(_S111)
        {
            var lu_1 : vec2<f32> = grid_uv_0(s_0.lamp_grid_0, s_0.lamp_size_0, _S109);
            if((all(((lu_1 > vec2<f32>(0.0f))))))
            {
                _S111 = (all(((lu_1 < vec2<f32>(1.0f)))));
            }
            else
            {
                _S111 = false;
            }
            if(_S111)
            {
                var ld_1 : vec4<f32> = _Texture_sample_1(Maps_lamp_dir_0, s_cl0_0, lu_1);
                var e_4 : f32 = _Texture_sample_1(Maps_lamp_map_0, s_cl0_0, lu_1).x * lamp_wave_0(ld_1.w);
                if((e_4 > 0.0020000000949949026f))
                {
                    var _S153 : vec3<f32> = ld_1.xyz;
                    var dir_1 : vec3<f32> = normalize(_S153 + vec3<f32>(0.0f, 0.0010000000474974513f, 0.0f));
                    var ratio_0 : f32 = mix(1.0f, min(max((dot(n_5, dir_1) + 0.11999999731779099f) / 1.1200000047683716f, 0.0f) / max((dot(ng_1, dir_1) + 0.11999999731779099f) / 1.1200000047683716f, 0.05000000074505806f), 2.5999999046325684f), saturate(length(_S153) * 1.1499999761581421f));
                    var ratio_1 : f32;
                    if((r2_2 < 100.0f))
                    {
                        var _S154 : i32 = min(i32(f_0.wind_0.w) - i32(s_0.extra_0.w), i32(5));
                        i_3 = i32(1);
                        nl_1 = 0.0f;
                        var wv_0 : f32 = 0.0f;
                        loop
                        {
                            if((i_3 < _S154))
                            {
                            }
                            else
                            {
                                break;
                            }
                            var dl_0 : vec3<f32> = f_0.near_lamps_0.data_2[i_3].pos_0.xyz - _S101.w_3;
                            var d2_2 : f32 = dot(dl_0, dl_0);
                            var L_0 : f32 = sqrt(d2_2);
                            var dl_1 : vec3<f32> = dl_0 / vec3<f32>(L_0);
                            var w_6 : f32 = f_0.near_lamps_0.data_2[i_3].pos_0.w * max(dot(ng_1, dl_1), 0.0f) / d2_2;
                            var _S155 : vec3<f32> = _S101.w_3 + ng_1 * vec3<f32>(0.019999999552965164f);
                            var ws_0 : f32 = nl_1 + w_6;
                            var wv_1 : f32 = wv_0 + w_6 * min(caps_occ_0(_S155, dl_1, L_0, body_0[i32(0)].xyz, body_0[i32(1)].xyz, body_0[i32(0)].w), min(caps_occ_0(_S155, dl_1, L_0, body_0[i32(2)].xyz, body_0[i32(3)].xyz, body_0[i32(2)].w), caps_occ_0(_S155, dl_1, L_0, body_0[i32(4)].xyz, body_0[i32(5)].xyz, body_0[i32(4)].w)));
                            i_3 = i_3 + i32(1);
                            nl_1 = ws_0;
                            wv_0 = wv_1;
                        }
                        if((nl_1 > 0.0f))
                        {
                            ratio_1 = ratio_0 * mix(1.0f, wv_0 / nl_1, saturate(nl_1 / max(e_4, 0.0010000000474974513f)));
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
                    var E_0 : vec3<f32> = s_0.lamp_color_0.xyz * vec3<f32>(e_4) * vec3<f32>(ratio_1);
                    var rad_4 : vec3<f32> = rad_0 + u_1.albedo_0 * E_0 / vec3<f32>(3.1415927410125732f) * vec3<f32>(tao_0) * vec3<f32>(ao_1) * vec3<f32>(mix(1.0f, cav_0, 0.69999998807907104f));
                    if((t_5 < 40.0f))
                    {
                        rad_0 = rad_4 + E_0 * vec3<f32>(u_1.snow_0) * vec3<f32>(glints_0(_S109, v_11, dir_1, t_5)) * vec3<f32>(0.89999997615814209f);
                    }
                    else
                    {
                        rad_0 = rad_4;
                    }
                }
            }
        }
        i_3 = max(i32(f_0.wind_0.w) - i32(s_0.extra_0.w), i32(1));
        loop
        {
            if((i_3 < i32(f_0.wind_0.w)))
            {
            }
            else
            {
                break;
            }
            var _S156 : i32 = i_3;
            var d_9 : vec3<f32> = f_0.near_lamps_0.data_2[_S156].pos_0.xyz - _S101.w_3;
            var d2_3 : f32 = dot(d_9, d_9) + 0.019999999552965164f;
            if((d2_3 > 900.0f))
            {
                i_3 = i_3 + i32(1);
                continue;
            }
            var _S157 : f32 = max((dot(n_5, d_9) * inverseSqrt(d2_3) + 0.11999999731779099f) / 1.1200000047683716f, 0.0f);
            var k_2 : i32 = i32(f_0.near_lamps_0.data_2[_S156].color_0.w);
            if((k_2 > i32(0)))
            {
                _S111 = (d2_3 < 160.0f);
            }
            else
            {
                _S111 = false;
            }
            if(_S111)
            {
                var L_1 : f32 = sqrt(d2_3);
                var dl_2 : vec3<f32> = d_9 / vec3<f32>(L_1);
                var q_5 : vec3<f32> = _S101.w_3 + ng_1 * vec3<f32>(0.019999999552965164f);
                var o_1 : f32 = caps_occ_0(q_5, dl_2, L_1, body_0[k_2].xyz, body_0[k_2 + i32(1)].xyz, body_0[k_2].w);
                if((r2_2 < 100.0f))
                {
                    nl_1 = min(o_1, min(caps_occ_0(q_5, dl_2, L_1, body_0[i32(0)].xyz, body_0[i32(1)].xyz, body_0[i32(0)].w), min(caps_occ_0(q_5, dl_2, L_1, body_0[i32(2)].xyz, body_0[i32(3)].xyz, body_0[i32(2)].w), caps_occ_0(q_5, dl_2, L_1, body_0[i32(4)].xyz, body_0[i32(5)].xyz, body_0[i32(4)].w))));
                }
                else
                {
                    nl_1 = o_1;
                }
                nl_1 = _S157 * mix(1.0f, nl_1, 1.0f - smooth_step_0(60.0f, 160.0f, d2_3));
            }
            else
            {
                nl_1 = _S157;
            }
            rad_0 = rad_0 + u_1.albedo_0 * f_0.near_lamps_0.data_2[_S156].color_0.xyz * vec3<f32>(f_0.near_lamps_0.data_2[_S156].pos_0.w) * vec3<f32>(nl_1) / vec3<f32>(d2_3) * vec3<f32>((1.0f - smooth_step_0(300.0f, 900.0f, d2_3))) / vec3<f32>(3.1415927410125732f) * vec3<f32>(tao_0);
            i_3 = i_3 + i32(1);
        }
        if(BEAM_0)
        {
            var _S158 : vec4<f32> = beam_at_0(_S101.w_3);
            var _S159 : f32 = _S158.w;
            if((_S159 > 0.0020000000949949026f))
            {
                var E_1 : vec3<f32> = vec3<f32>(1.0f, 0.69999998807907104f, 0.40000000596046448f) * vec3<f32>(_S159);
                var _S160 : vec3<f32> = _S158.xyz;
                var rad_5 : vec3<f32> = rad_0 + u_1.albedo_0 * E_1 * vec3<f32>((beam_nl_0(n_5, _S160) / 3.1415927410125732f)) * vec3<f32>(mix(1.0f, cav_0, 0.80000001192092896f)) * vec3<f32>(tao_0);
                if((t_5 < 45.0f))
                {
                    rad_0 = rad_5 + E_1 * vec3<f32>(u_1.snow_0) * vec3<f32>(glints_0(_S109, v_11, _S160, t_5)) * vec3<f32>(0.34999999403953552f) * vec3<f32>((1.0f - smooth_step_0(25.0f, 45.0f, t_5)));
                }
                else
                {
                    rad_0 = rad_5;
                }
            }
        }
        var d_10 : vec3<f32> = f_0.near_lamps_0.data_2[i32(0)].pos_0.xyz - _S101.w_3;
        var d2_4 : f32 = dot(d_10, d_10) + 0.019999999552965164f;
        if((d2_4 < 60.0f))
        {
            rad_0 = rad_0 + u_1.albedo_0 * f_0.near_lamps_0.data_2[i32(0)].color_0.xyz * vec3<f32>(f_0.near_lamps_0.data_2[i32(0)].pos_0.w) * vec3<f32>(max((dot(n_5, d_10) * inverseSqrt(d2_4) + 0.11999999731779099f) / 1.1200000047683716f, 0.0f)) / vec3<f32>(d2_4) * vec3<f32>((1.0f - smooth_step_0(30.0f, 60.0f, d2_4))) / vec3<f32>(3.1415927410125732f) * vec3<f32>(mix(0.34999999403953552f, 1.0f, smooth_step_0(0.20000000298023224f, 1.3999999761581421f, sqrt(r2_2))));
        }
        if(ICE_0)
        {
            rad_0 = mix(rad_0, frozen_0, vec3<f32>(ic_0));
        }
    }
    var o_2 : GOut_0;
    o_2.color_1 = vec4<f32>(rad_0, 1.0f);
    o_2.motion_0 = motion_px_0(_S101.cur_0, _S101.prev_0);
    o_2.depth_0 = 1.0f / pos_1.w;
    return o_2;
}

