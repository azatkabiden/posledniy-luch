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
@binding(100) @group(0) var bn_0 : texture_2d<f32>;

@binding(84) @group(0) var noise_t_0 : texture_2d<f32>;

@binding(0) @group(1) var s_rep_0 : sampler;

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
@binding(96) @group(0) var atlas_0 : texture_2d<f32>;

@binding(3) @group(1) var s_cl_0 : sampler;

@binding(6) @group(1) var s_near_0 : sampler;

@binding(4) @group(1) var s_cl0_0 : sampler;

@binding(5) @group(1) var s_cmp_0 : sampler_comparison;

@binding(82) @group(0) var sm_0 : texture_depth_2d_array;

@binding(1) @group(1) var s_two_0 : sampler;

@id(0) override ALPHA_0 : bool = false;

@id(1) override DITHER_0 : bool = false;

fn _Texture_read_0( this_0 : texture_2d<f32>,  p_0 : vec2<u32>) -> vec4<f32>
{
    var _S1 : vec3<i32> = vec3<i32>(vec2<i32>(p_0), i32(0));
    return (textureLoad((this_0), ((_S1)).xy, ((_S1)).z));
}

fn blue_0( bn_1 : texture_2d<f32>,  px_0 : vec2<f32>,  frame_0 : f32) -> f32
{
    return fract(_Texture_read_0(bn_1, (vec2<u32>(px_0) & (vec2<u32>(u32(63))))).x + ((((frame_0)) % ((128.0f)))) * 0.6180340051651001f);
}

fn smooth_step_0( a_0 : f32,  b_0 : f32,  x_0 : f32) -> f32
{
    var t_0 : f32 = saturate((x_0 - a_0) / (b_0 - a_0));
    return t_0 * t_0 * (3.0f - 2.0f * t_0);
}

fn _Texture_sample_0( this_1 : texture_2d<f32>,  s_1 : sampler,  p_1 : vec2<f32>) -> vec4<f32>
{
    return (textureSample((this_1), (s_1), (p_1)));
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

fn _Texture_sample_1( this_2 : texture_2d<f32>,  s_2 : sampler,  p_2 : vec2<f32>,  l_1 : Bias_0) -> vec4<f32>
{
    return (textureSampleBias((this_2), (s_2), (p_2), (l_1.v_0)));
}

fn _Texture_get_width_0( this_3 : texture_2d<f32>) -> u32
{
    var w_0 : u32;
    var h_0 : u32;
    {var dim = textureDimensions((this_3));((w_0)) = dim.x;((h_0)) = dim.y;};
    return w_0;
}

fn _Texture_get_height_0( this_4 : texture_2d<f32>) -> u32
{
    var w_1 : u32;
    var h_1 : u32;
    {var dim = textureDimensions((this_4));((w_1)) = dim.x;((h_1)) = dim.y;};
    return h_1;
}

@id(4) override SKINNED_0 : bool = false;

@id(5) override ACTOR_0 : bool = false;

fn x2A_0( m_0 : mat4x4<f32>,  v_2 : vec4<f32>) -> vec4<f32>
{
    return (((m_0) * (v_2)));
}

fn x2A_1( m_1 : mat2x2<f32>,  v_3 : vec2<f32>) -> vec2<f32>
{
    return (((m_1) * (v_3)));
}

fn _Texture_sample_2( this_5 : texture_depth_2d_array,  s_3 : sampler,  p_3 : vec2<f32>,  c_0 : u32) -> f32
{
    var _S2 : vec3<f32> = vec3<f32>(p_3, f32(c_0));
    return (textureSampleLevel((this_5), (s_near_0), ((_S2)).xy, i32(((_S2)).z),  0i));
}

fn _Texture_sample_compare_0( this_6 : texture_depth_2d_array,  s_4 : sampler_comparison,  p_4 : vec2<f32>,  c_1 : u32,  z_0 : f32) -> f32
{
    var _S3 : vec3<f32> = vec3<f32>(p_4, f32(c_1));
    return (textureSampleCompareLevel((this_6), (s_4), ((_S3)).xy, i32(((_S3)).z), (z_0)));
}

fn pow5_0( x_1 : f32) -> f32
{
    var a_1 : f32 = x_1 * x_1;
    return a_1 * a_1 * x_1;
}

fn ggx_0( nh_0 : f32,  r_0 : f32) -> f32
{
    var a_2 : f32 = r_0 * r_0;
    var a2_0 : f32 = a_2 * a_2;
    var d_0 : f32 = nh_0 * nh_0 * (a2_0 - 1.0f) + 1.0f;
    return a2_0 / (3.1415927410125732f * d_0 * d_0);
}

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

fn lamp_light_0( m_2 : Surf_0,  n_0 : vec3<f32>,  dir_0 : vec3<f32>,  e_0 : vec3<f32>) -> vec3<f32>
{
    var nl_0 : f32 = dot(n_0, dir_0);
    var nl_1 : f32 = mix(max(nl_0, 0.0f), max((nl_0 + 0.34999999403953552f) / 1.3500000238418579f, 0.0f), m_2.sss_0);
    return m_2.albedo_0 * e_0 * vec3<f32>((nl_1 / 3.1415927410125732f)) + vec3<f32>(m_2.sheen_0) * e_0 * vec3<f32>(nl_1) * vec3<f32>(0.05000000074505806f);
}

@id(6) override BEAM_0 : bool = false;

@id(2) override LAMPS_0 : bool = false;

@id(3) override SUN_0 : bool = false;

struct GOut_0
{
    @location(0) color_1 : vec4<f32>,
    @location(1) motion_0 : vec2<f32>,
    @location(2) depth_0 : f32,
};

struct pixelInput_0
{
    @location(0) w_2 : vec3<f32>,
    @location(1) n_1 : vec3<f32>,
    @location(2) albedo_1 : vec3<f32>,
    @location(3) params_0 : vec4<f32>,
    @location(4) misc_1 : vec4<f32>,
    @location(5) lamp_0 : vec4<f32>,
    @location(6) uv_0 : vec2<f32>,
    @location(7) cur_0 : vec4<f32>,
    @location(8) prev_0 : vec4<f32>,
    @location(9) fade_0 : f32,
    @location(10) load_0 : f32,
};

struct MV_0
{
     pos_1 : vec4<f32>,
     w_3 : vec3<f32>,
     n_2 : vec3<f32>,
     albedo_2 : vec3<f32>,
     params_1 : vec4<f32>,
     misc_2 : vec4<f32>,
     lamp_1 : vec4<f32>,
     uv_1 : vec2<f32>,
     cur_1 : vec4<f32>,
     prev_1 : vec4<f32>,
     fade_1 : f32,
     load_1 : f32,
};

fn near_fade_0( _S4 : vec3<f32>) -> f32
{
    var a_3 : vec3<f32> = _S4 - f_0.eye_0.xyz;
    var d_1 : vec3<f32> = f_0.rider_0.xyz - f_0.eye_0.xyz;
    var L_0 : f32 = length(d_1);
    var s_5 : f32 = clamp(dot(a_3, d_1) / L_0, 0.0f, L_0);
    return smooth_step_0(1.7000000476837158f, 3.0999999046325684f, length(a_3)) * smooth_step_0(0.75f, 1.7000000476837158f, length(a_3 - d_1 / vec3<f32>(L_0) * vec3<f32>(s_5)) + max(s_5 - L_0 + 0.80000001192092896f, 0.0f));
}

fn sky_irr_0( _S5 : vec3<f32>) -> vec3<f32>
{
    var _S6 : f32 = _S5.y;
    var _S7 : f32 = _S5.z;
    var _S8 : f32 = _S5.x;
    return max(s_0.sh_0[i32(0)].xyz + s_0.sh_0[i32(1)].xyz * vec3<f32>(_S6) + s_0.sh_0[i32(2)].xyz * vec3<f32>(_S7) + s_0.sh_0[i32(3)].xyz * vec3<f32>(_S8) + s_0.sh_0[i32(4)].xyz * vec3<f32>((_S8 * _S6)) + s_0.sh_0[i32(5)].xyz * vec3<f32>((_S6 * _S7)) + s_0.sh_0[i32(6)].xyz * vec3<f32>((3.0f * _S7 * _S7 - 1.0f)) + s_0.sh_0[i32(7)].xyz * vec3<f32>((_S8 * _S7)) + s_0.sh_0[i32(8)].xyz * vec3<f32>((_S8 * _S8 - _S6 * _S6)), vec3<f32>(0.0f));
}

fn cascade_pos_0( _S9 : vec3<f32>,  _S10 : vec3<f32>,  _S11 : f32) -> vec4<f32>
{
    var c_2 : i32 = i32(0);
    loop
    {
        if((c_2 < i32(3)))
        {
        }
        else
        {
            break;
        }
        var q_0 : vec3<f32> = x2A_0(mat4x4<f32>(f_0.shadow_0.data_1[c_2].data_0[i32(0)][i32(0)], f_0.shadow_0.data_1[c_2].data_0[i32(0)][i32(1)], f_0.shadow_0.data_1[c_2].data_0[i32(0)][i32(2)], f_0.shadow_0.data_1[c_2].data_0[i32(0)][i32(3)], f_0.shadow_0.data_1[c_2].data_0[i32(1)][i32(0)], f_0.shadow_0.data_1[c_2].data_0[i32(1)][i32(1)], f_0.shadow_0.data_1[c_2].data_0[i32(1)][i32(2)], f_0.shadow_0.data_1[c_2].data_0[i32(1)][i32(3)], f_0.shadow_0.data_1[c_2].data_0[i32(2)][i32(0)], f_0.shadow_0.data_1[c_2].data_0[i32(2)][i32(1)], f_0.shadow_0.data_1[c_2].data_0[i32(2)][i32(2)], f_0.shadow_0.data_1[c_2].data_0[i32(2)][i32(3)], f_0.shadow_0.data_1[c_2].data_0[i32(3)][i32(0)], f_0.shadow_0.data_1[c_2].data_0[i32(3)][i32(1)], f_0.shadow_0.data_1[c_2].data_0[i32(3)][i32(2)], f_0.shadow_0.data_1[c_2].data_0[i32(3)][i32(3)]), vec4<f32>(_S9 + _S10 * vec3<f32>(s_0.shadow_p_0[c_2].x), 1.0f)).xyz;
        var e_1 : vec2<f32> = abs(q_0.xy - vec2<f32>(0.5f));
        if(((max(e_1.x, e_1.y)) < (0.49500000476837158f - 0.05000000074505806f * _S11)))
        {
            return vec4<f32>(q_0, f32(c_2));
        }
        c_2 = c_2 + i32(1);
    }
    return vec4<f32>(0.0f, 0.0f, 0.0f, -1.0f);
}

fn shadow_soft_0( _S12 : texture_depth_2d_array,  _S13 : vec4<f32>,  _S14 : f32,  _S15 : i32) -> f32
{
    var _S16 : f32 = _S13.w;
    if((_S16 < 0.0f))
    {
        return 1.0f;
    }
    var c_3 : u32 = u32(_S16);
    var sp_0 : vec4<f32> = s_0.shadow_p_0[c_3];
    var z_1 : f32 = _S13.z;
    if((z_1 >= 1.0f))
    {
        return 1.0f;
    }
    var a_4 : f32 = _S14 * 6.2831854820251465f;
    var sa_0 : f32 = sin(a_4);
    var ca_0 : f32 = cos(a_4);
    var r_1 : mat2x2<f32> = mat2x2<f32>(vec2<f32>(ca_0, sa_0), vec2<f32>(- sa_0, ca_0));
    var _S17 : f32 = sp_0.w;
    var _S18 : f32 = sp_0.y;
    var sr_0 : vec2<f32> = x2A_1(r_1, vec2<f32>(max(_S17 * 2.0f, 0.34999999403953552f) / _S18, 0.0f));
    var _S19 : vec2<f32> = _S13.xy;
    var _S20 : vec2<f32> = sr_0.yx * vec2<f32>(-0.5f, 0.5f);
    var zb_0 : vec4<f32> = vec4<f32>(_Texture_sample_2(_S12, s_cl0_0, _S19 + sr_0, c_3), _Texture_sample_2(_S12, s_cl0_0, _S19 - sr_0, c_3), _Texture_sample_2(_S12, s_cl0_0, _S19 + _S20, c_3), _Texture_sample_2(_S12, s_cl0_0, _S19 - _S20, c_3));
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
    var _S21 : f32 = clamp(gap_0 * 0.016000000759959221f, _S17, 0.89999997615814209f) / _S18;
    var i_0 : i32 = i32(0);
    var v_4 : f32 = 0.0f;
    loop
    {
        if((i_0 < _S15))
        {
        }
        else
        {
            break;
        }
        var _S22 : vec2<f32> = vec2<f32>(0.0f, 0.35400000214576721f);
        var _S23 : vec2<f32> = vec2<f32>(-0.45100000500679016f, -0.41299998760223389f);
        var _S24 : vec2<f32> = vec2<f32>(0.043999999761581421f, 0.55900001525878906f) * vec2<f32>(1.0499999523162842f);
        var _S25 : vec2<f32> = vec2<f32>(0.54100000858306885f, -0.70499998331069946f) * vec2<f32>(0.80000001192092896f);
        var _S26 : vec2<f32> = vec2<f32>(-0.86000001430511475f, 0.27000001072883606f) * vec2<f32>(0.89999997615814209f);
        var _S27 : vec2<f32> = vec2<f32>(0.87999999523162842f, 0.30000001192092896f) * vec2<f32>(0.92000001668930054f);
        var _S28 : vec2<f32> = vec2<f32>(-0.20000000298023224f, -0.93000000715255737f);
        var _S29 : vec2<f32> = vec2<f32>(0.33000001311302185f, 0.92000001668930054f);
        var DISC_0 : array<vec2<f32>, i32(8)> = array<vec2<f32>, i32(8)>( _S22, _S23, _S24, _S25, _S26, _S27, _S28, _S29 );
        var v_5 : f32 = v_4 + _Texture_sample_compare_0(_S12, s_cmp_0, _S19 + x2A_1(r_1, DISC_0[i_0]) * vec2<f32>(_S21), c_3, z_1);
        i_0 = i_0 + i32(1);
        v_4 = v_5;
    }
    return v_4 / f32(_S15);
}

fn sun_light_0( _S30 : Surf_0,  _S31 : vec3<f32>,  _S32 : vec3<f32>,  _S33 : f32) -> vec3<f32>
{
    var l_2 : vec3<f32> = f_0.sun_dir_0.xyz;
    var nl_2 : f32 = dot(_S31, l_2);
    var _S34 : f32 = max(nl_2, 0.0f);
    var h_2 : vec3<f32> = normalize(_S32 + l_2);
    var fr_0 : f32 = 1.0f - max(dot(_S31, _S32), 0.0f);
    return f_0.sun_color_0.xyz * vec3<f32>(_S33) * (_S30.albedo_0 * vec3<f32>((mix(_S34, max((nl_2 + 0.2800000011920929f) / 1.2799999713897705f, 0.0f), _S30.sss_0) / 3.1415927410125732f)) + vec3<f32>((ggx_0(max(dot(_S31, h_2), 0.0f), _S30.rough_0) * (0.029999999329447746f + 0.97000002861022949f * pow5_0(1.0f - max(dot(_S32, h_2), 0.0f))) * 0.25f * _S34)) + vec3<f32>((_S30.sheen_0 * (fr_0 * fr_0 * fr_0) * 0.34999999403953552f)) * sqrt(_S30.albedo_0));
}

fn beam_at_0( _S35 : vec3<f32>) -> vec4<f32>
{
    var d_2 : vec3<f32> = f_0.beam_0[i32(0)].xyz - _S35;
    var r2_0 : f32 = dot(d_2, d_2) + 0.0099999997764825821f;
    var d_3 : vec3<f32> = d_2 * vec3<f32>(inverseSqrt(r2_0));
    var c_4 : f32 = dot(- d_3, f_0.beam_0[i32(1)].xyz);
    return vec4<f32>(d_3, f_0.beam_0[i32(0)].w * (0.20000000298023224f * smooth_step_0(0.72000002861022949f, 0.97000002861022949f, c_4) + 0.80000001192092896f * smooth_step_0(f_0.beam_0[i32(1)].w, 0.99400001764297485f, c_4)) / (1.0f + r2_0 / 484.0f) * (1.0f - smooth_step_0(4200.0f, 9800.0f, r2_0)));
}

fn light_all_0( _S36 : texture_depth_2d_array,  _S37 : Surf_0,  _S38 : vec3<f32>,  _S39 : vec3<f32>,  _S40 : vec3<f32>,  _S41 : f32,  _S42 : vec4<f32>,  _S43 : f32,  _S44 : f32,  _S45 : bool,  _S46 : bool,  _S47 : bool) -> vec3<f32>
{
    var rad_0 : vec3<f32> = _S37.albedo_0 * sky_irr_0(_S39) * vec3<f32>(_S37.ao_0) + _S37.emissive_0;
    var _S48 : bool;
    if(_S46)
    {
        _S48 = (_S41 > 0.0030000000260770321f);
    }
    else
    {
        _S48 = false;
    }
    var _S49 : f32;
    var rad_1 : vec3<f32>;
    if(_S48)
    {
        var _S50 : vec4<f32> = cascade_pos_0(_S38, _S39, _S44);
        if(((_S50.w) < 0.0f))
        {
            _S49 = 1.0f;
        }
        else
        {
            _S49 = shadow_soft_0(_S36, _S50, _S44, i32(4));
        }
        var vis_0 : f32 = _S41 * _S49;
        var _S51 : f32 = max(dot(- _S40, f_0.sun_dir_0.xyz), 0.0f);
        var b2_0 : f32 = _S51 * _S51;
        var fr_1 : f32 = 1.0f - abs(dot(_S39, _S40));
        var _S52 : vec3<f32> = vec3<f32>(vis_0);
        var _S53 : vec3<f32> = vec3<f32>(b2_0);
        var rad_2 : vec3<f32> = rad_0 + sun_light_0(_S37, _S39, _S40, vis_0) + f_0.sun_color_0.xyz * _S52 * (_S37.albedo_0 * vec3<f32>(_S43) * vec3<f32>((0.10000000149011612f + 0.55000001192092896f * b2_0 * b2_0)) + vec3<f32>(_S37.snow_0) * _S37.albedo_0 * vec3<f32>(0.10000000149011612f) * _S53 * _S53 * vec3<f32>(fr_1));
        if(SKINNED_0)
        {
            _S48 = ACTOR_0;
        }
        else
        {
            _S48 = false;
        }
        if(_S48)
        {
            rad_1 = rad_2 + f_0.sun_color_0.xyz * _S52 * vec3<f32>((fr_1 * fr_1 * (1.0f - 0.60000002384185791f * _S37.snow_0))) * vec3<f32>((0.070000000298023224f + 1.0499999523162842f * b2_0 * _S51)) * vec3<f32>(0.54000002145767212f, 0.31999999284744263f, 0.15999999642372131f);
        }
        else
        {
            rad_1 = rad_2;
        }
    }
    else
    {
        rad_1 = rad_0;
    }
    if(SKINNED_0)
    {
        _S48 = ACTOR_0;
    }
    else
    {
        _S48 = false;
    }
    if(_S48)
    {
        var _S54 : vec3<f32> = vec3<f32>((1.0f - abs(dot(_S39, _S40))));
        rad_1 = rad_1 + sky_irr_0(normalize(_S39 - _S40 * vec3<f32>(0.40000000596046448f))) * _S54 * _S54 * _S54 * vec3<f32>(0.41999998688697815f) * sqrt(_S37.albedo_0);
    }
    if(_S45)
    {
        _S48 = ((_S42.w) > 0.0010000000474974513f);
    }
    else
    {
        _S48 = false;
    }
    if(_S48)
    {
        rad_1 = rad_1 + lamp_light_0(_S37, _S39, normalize(_S42.xyz + vec3<f32>(0.0f, 0.0010000000474974513f, 0.0f)), s_0.lamp_color_0.xyz * vec3<f32>(_S42.w)) * vec3<f32>((0.40000000596046448f + 0.60000002384185791f * _S37.ao_0));
    }
    if(BEAM_0)
    {
        var _S55 : vec4<f32> = beam_at_0(_S38);
        var _S56 : f32 = _S55.w;
        if((_S56 > 0.0020000000949949026f))
        {
            rad_1 = rad_1 + vec3<f32>(1.0f, 0.69999998807907104f, 0.40000000596046448f) * vec3<f32>(_S56) * (_S37.albedo_0 * vec3<f32>(mix(max(dot(_S39, _S55.xyz), 0.0f), 0.55000001192092896f, _S43 * 0.60000002384185791f)) / vec3<f32>(3.1415927410125732f) + vec3<f32>((_S37.sheen_0 * 0.019999999552965164f))) * vec3<f32>((0.40000000596046448f + 0.60000002384185791f * _S37.ao_0));
        }
    }
    var _S57 : i32;
    if(_S47)
    {
        _S57 = i32(f_0.wind_0.w);
    }
    else
    {
        _S57 = i32(1);
    }
    var i_1 : i32 = i32(0);
    loop
    {
        if((i_1 < _S57))
        {
        }
        else
        {
            break;
        }
        var _S58 : i32 = i_1;
        var d_4 : vec3<f32> = f_0.near_lamps_0.data_2[_S58].pos_0.xyz - _S38;
        var r2_1 : f32 = dot(d_4, d_4) + 0.019999999552965164f;
        if(i_1 == i32(0))
        {
            _S49 = 40.0f;
        }
        else
        {
            _S49 = 900.0f;
        }
        if((r2_1 > _S49))
        {
            i_1 = i_1 + i32(1);
            continue;
        }
        rad_1 = rad_1 + lamp_light_0(_S37, _S39, d_4 * vec3<f32>(inverseSqrt(r2_1)), f_0.near_lamps_0.data_2[_S58].color_0.xyz * vec3<f32>((f_0.near_lamps_0.data_2[_S58].pos_0.w / r2_1)));
        i_1 = i_1 + i32(1);
    }
    return rad_1;
}

fn sky_base_0( _S59 : vec3<f32>) -> vec3<f32>
{
    var _S60 : f32 = max(_S59.y, 0.0f);
    var _S61 : f32 = max(dot(_S59, normalize(vec3<f32>(f_0.sun_dir_0.x, max(f_0.sun_dir_0.y, 0.0f), f_0.sun_dir_0.z))), 0.0f);
    var dusk_0 : f32 = smooth_step_0(0.44999998807907104f, 0.89999997615814209f, f_0.misc_0.x);
    return mix(mix(mix(mix(f_0.mid_0.xyz, f_0.mid_0.xyz * vec3<f32>(1.6000000238418579f, 1.25f, 1.1000000238418579f), vec3<f32>(dusk_0)), f_0.horizon_0.xyz, vec3<f32>(mix(0.34999999403953552f + 0.64999997615814209f * _S61 * _S61, pow(_S61, 2.5f), dusk_0))), f_0.mid_0.xyz, vec3<f32>(smooth_step_0(0.0f, mix(0.17000000178813934f, 0.20000000298023224f, dusk_0), _S60))), f_0.zenith_0.xyz, vec3<f32>(smooth_step_0(0.059999998658895493f, 0.62000000476837158f, _S60))) + f_0.glow_0.xyz * vec3<f32>(pow(_S61, mix(14.0f, 10.0f, dusk_0))) * vec3<f32>(mix(0.34000000357627869f, exp(- _S60 * 9.0f), dusk_0)) + vec3<f32>(1.5f, 0.62000000476837158f, 0.18000000715255737f) * vec3<f32>(pow(_S61, 160.0f)) * vec3<f32>(saturate(f_0.sun_color_0.x * 0.15000000596046448f));
}

fn ice_deep_0( _S62 : texture_depth_2d_array,  _S63 : Surf_0,  _S64 : vec3<f32>,  _S65 : vec3<f32>,  _S66 : vec3<f32>,  _S67 : f32,  _S68 : vec4<f32>,  _S69 : f32,  _S70 : texture_2d<f32>) -> vec3<f32>
{
    var _S71 : vec3<f32> = - _S66;
    var in_0 : vec3<f32> = refract(_S71, _S65, 0.7630000114440918f);
    var q_1 : vec3<f32> = _S64 + in_0 * vec3<f32>(0.5f);
    var a_5 : vec3<f32> = abs(_S65);
    var _S72 : f32 = a_5.x;
    var _S73 : f32 = a_5.z;
    var uv_2 : vec2<f32>;
    if(((a_5.y) > (max(_S72, _S73))))
    {
        uv_2 = q_1.xz;
    }
    else
    {
        if((_S72 > _S73))
        {
            uv_2 = q_1.zy;
        }
        else
        {
            uv_2 = q_1.xy;
        }
    }
    var thin_0 : f32 = saturate(dot(_S63.albedo_0, vec3<f32>(0.33000001311302185f)) * 1.8999999761581421f - 0.11999999731779099f);
    var milk_0 : f32 = smooth_step_0(0.36000001430511475f, 0.62000000476837158f, _Texture_sample_0(_S70, s_two_0, uv_2 * vec2<f32>(0.052000001072883606f)).x) * 0.64999997615814209f + thin_0 * 0.34999999403953552f;
    var body_0 : vec3<f32> = mix(vec3<f32>(0.0040000001899898052f, 0.125f, 0.28999999165534973f), vec3<f32>(0.10000000149011612f, 0.44999998807907104f, 0.67000001668930054f), vec3<f32>(milk_0)) + vec3<f32>(smooth_step_0(0.029999999329447746f, 0.0f, abs(_Texture_sample_0(_S70, s_two_0, uv_2 * vec2<f32>(0.20999999344348907f) + vec2<f32>(0.30000001192092896f)).y - 0.4699999988079071f))) * vec3<f32>(0.05000000074505806f, 0.10000000149011612f, 0.10999999940395355f);
    var _S74 : vec3<f32> = vec3<f32>(_S63.ao_0);
    var r_2 : vec3<f32> = reflect(_S71, _S65);
    var fr_2 : f32 = (0.02199999988079071f + 0.9779999852180481f * pow5_0(1.0f - max(dot(_S65, _S66), 0.0f))) * 0.60000002384185791f * smooth_step_0(0.0f, 0.5f, r_2.y);
    var c_5 : vec3<f32> = body_0 * (sky_irr_0(_S65) * vec3<f32>(0.69999998807907104f) + sky_irr_0(normalize(in_0 + vec3<f32>(0.0f, 0.5f, 0.0f))) * vec3<f32>(0.40000000596046448f)) * _S74 * vec3<f32>((1.0f - fr_2)) + sky_base_0(r_2) * vec3<f32>(fr_2) * _S74 * _S74;
    var _S75 : bool;
    if(SUN_0)
    {
        _S75 = (_S67 > 0.0030000000260770321f);
    }
    else
    {
        _S75 = false;
    }
    var c_6 : vec3<f32>;
    if(_S75)
    {
        var _S76 : vec4<f32> = cascade_pos_0(_S64, _S65, _S69);
        var _S77 : f32;
        if(((_S76.w) < 0.0f))
        {
            _S77 = 1.0f;
        }
        else
        {
            _S77 = shadow_soft_0(_S62, _S76, _S69, i32(4));
        }
        var l_3 : vec3<f32> = f_0.sun_dir_0.xyz;
        var h_3 : vec3<f32> = normalize(_S66 + l_3);
        var nl_3 : f32 = dot(_S65, l_3);
        c_6 = c_5 + f_0.sun_color_0.xyz * vec3<f32>((_S67 * _S77)) * (body_0 * vec3<f32>(max((nl_3 + 0.30000001192092896f) / 1.2999999523162842f, 0.0f)) / vec3<f32>(3.1415927410125732f) + vec3<f32>((min(ggx_0(max(dot(_S65, h_3), 0.0f), 0.23999999463558197f), 16.0f) * (0.02199999988079071f + 0.9779999852180481f * pow5_0(1.0f - max(dot(_S66, h_3), 0.0f))) * 0.25f * max(nl_3, 0.0f)))) + f_0.sun_color_0.xyz * vec3<f32>(_S67) * vec3<f32>((saturate(0.34999999403953552f + 0.64999997615814209f * dot(_S71, l_3)) * saturate(0.44999998807907104f - 0.75f * nl_3))) * (mix(vec3<f32>(0.012000000104308128f, 0.33000001311302185f, 0.51999998092651367f), vec3<f32>(0.55000001192092896f, 0.62000000476837158f, 0.47999998927116394f), vec3<f32>((thin_0 * thin_0 * 0.80000001192092896f))) * vec3<f32>((0.05000000074505806f + 0.17000000178813934f * milk_0 + 0.10000000149011612f * thin_0)));
    }
    else
    {
        c_6 = c_5;
    }
    if(LAMPS_0)
    {
        _S75 = ((_S68.w) > 0.0010000000474974513f);
    }
    else
    {
        _S75 = false;
    }
    if(_S75)
    {
        c_6 = c_6 + s_0.lamp_color_0.xyz * vec3<f32>(_S68.w) * body_0 * vec3<f32>((0.34999999403953552f + 0.64999997615814209f * max(dot(_S65, normalize(_S68.xyz + vec3<f32>(0.0f, 0.0010000000474974513f, 0.0f))), 0.0f))) / vec3<f32>(3.1415927410125732f);
    }
    var cnt_0 : i32 = i32(f_0.wind_0.w);
    var i_2 : i32 = max(cnt_0 - i32(s_0.extra_0.w), i32(1));
    loop
    {
        if((i_2 < cnt_0))
        {
        }
        else
        {
            break;
        }
        var _S78 : i32 = i_2;
        var d_5 : vec3<f32> = f_0.near_lamps_0.data_2[_S78].pos_0.xyz - _S64;
        var r2_2 : f32 = dot(d_5, d_5) + 0.05000000074505806f;
        if((r2_2 < 200.0f))
        {
            c_6 = c_6 + f_0.near_lamps_0.data_2[_S78].color_0.xyz * vec3<f32>(f_0.near_lamps_0.data_2[_S78].pos_0.w) / vec3<f32>(r2_2) * body_0 * vec3<f32>(0.30000001192092896f);
        }
        i_2 = i_2 + i32(1);
    }
    return c_6;
}

fn ice_0( _S79 : texture_depth_2d_array,  _S80 : Surf_0,  _S81 : vec3<f32>,  _S82 : vec3<f32>,  _S83 : vec3<f32>,  _S84 : f32,  _S85 : vec4<f32>,  _S86 : f32,  _S87 : texture_2d<f32>) -> vec3<f32>
{
    var _S88 : vec3<f32> = - _S83;
    var in_1 : vec3<f32> = refract(_S88, _S82, 0.75999999046325684f);
    var _S89 : vec3<f32> = vec3<f32>(0.34999999403953552f);
    var q_2 : vec3<f32> = _S81 + in_1 * _S89;
    var a_6 : vec3<f32> = abs(_S82);
    var _S90 : f32 = a_6.x;
    var _S91 : f32 = a_6.z;
    var uv_3 : vec2<f32>;
    if(((a_6.y) > (max(_S90, _S91))))
    {
        uv_3 = q_2.xz;
    }
    else
    {
        if((_S90 > _S91))
        {
            uv_3 = q_2.zy;
        }
        else
        {
            uv_3 = q_2.xy;
        }
    }
    var n1_0 : f32 = _Texture_sample_0(_S87, s_rep_0, uv_3 * vec2<f32>(0.20999999344348907f)).x;
    var milk_1 : f32 = saturate(0.25f + (n1_0 - 0.40000000596046448f) * 1.2999999523162842f + (smooth_step_0(0.054999999701976776f, 0.0f, abs(n1_0 - 0.5f)) * 0.69999998807907104f + smooth_step_0(0.035000000149011612f, 0.0f, abs(_Texture_sample_0(_S87, s_rep_0, uv_3 * vec2<f32>(0.82999998331069946f) + vec2<f32>(0.30000001192092896f)).y - 0.5f)) * 0.40000000596046448f) * 0.60000002384185791f);
    var _S92 : f32 = max(dot(_S82, _S83), 0.0f);
    var T_0 : vec3<f32> = exp(vec3<f32>(- (mix(0.44999998807907104f, 2.0999999046325684f, _S92) * (1.25f - 0.69999998807907104f * milk_1))) * vec3<f32>(1.0199999809265137f, 0.41999998688697815f, 0.2199999988079071f));
    var body_1 : vec3<f32> = mix(T_0, vec3<f32>(0.62000000476837158f, 0.80000001192092896f, 0.92000001668930054f), vec3<f32>((milk_1 * 0.41999998688697815f)));
    var _S93 : vec3<f32> = vec3<f32>(0.55000001192092896f);
    var _S94 : vec3<f32> = vec3<f32>(_S80.ao_0);
    var c_7 : vec3<f32> = body_1 * (sky_irr_0(_S82) * _S93 + sky_irr_0(normalize(in_1 + vec3<f32>(0.0f, 0.5f, 0.0f))) * _S93) * _S94;
    var _S95 : vec3<f32> = reflect(_S88, _S82);
    var r_3 : vec3<f32> = _S95;
    r_3[i32(1)] = abs(_S95.y);
    var fr_3 : f32 = 0.035000000149011612f + 0.9649999737739563f * pow5_0(1.0f - _S92);
    var c_8 : vec3<f32> = c_7 * vec3<f32>((1.0f - fr_3)) + sky_base_0(r_3) * vec3<f32>(fr_3) * vec3<f32>(0.89999997615814209f) * _S94;
    var _S96 : bool;
    if(SUN_0)
    {
        _S96 = (_S84 > 0.0030000000260770321f);
    }
    else
    {
        _S96 = false;
    }
    var c_9 : vec3<f32>;
    if(_S96)
    {
        var _S97 : vec4<f32> = cascade_pos_0(_S81, _S82, _S86);
        var _S98 : f32;
        if(((_S97.w) < 0.0f))
        {
            _S98 = 1.0f;
        }
        else
        {
            _S98 = shadow_soft_0(_S79, _S97, _S86, i32(4));
        }
        var vis_1 : f32 = _S84 * _S98;
        var l_4 : vec3<f32> = f_0.sun_dir_0.xyz;
        var h_4 : vec3<f32> = normalize(_S83 + l_4);
        var _S99 : f32 = max(dot(_S88, normalize(l_4 + _S82 * _S89)), 0.0f);
        var th_0 : f32 = _S99 * _S99;
        var _S100 : f32 = max(dot(_S82, l_4), 0.0f);
        c_9 = c_8 + f_0.sun_color_0.xyz * vec3<f32>(_S84) * T_0 * vec3<f32>((0.05000000074505806f + 0.55000001192092896f * th_0 * th_0)) * vec3<f32>(mix(0.34999999403953552f, 1.0f, vis_1)) * vec3<f32>((0.69999998807907104f + 0.60000002384185791f * milk_1)) + f_0.sun_color_0.xyz * vec3<f32>(vis_1) * (body_1 * vec3<f32>(_S100) * vec3<f32>(0.15999999642372131f) + vec3<f32>((min(ggx_0(max(dot(_S82, h_4), 0.0f), 0.15999999642372131f), 24.0f) * (0.029999999329447746f + 0.97000002861022949f * pow5_0(1.0f - max(dot(_S83, h_4), 0.0f))) * 0.25f * _S100)));
    }
    else
    {
        c_9 = c_8;
    }
    if(LAMPS_0)
    {
        _S96 = ((_S85.w) > 0.0010000000474974513f);
    }
    else
    {
        _S96 = false;
    }
    if(_S96)
    {
        var d_6 : vec3<f32> = normalize(_S85.xyz + vec3<f32>(0.0f, 0.0010000000474974513f, 0.0f));
        c_9 = c_9 + s_0.lamp_color_0.xyz * vec3<f32>(_S85.w) * (body_1 * vec3<f32>((0.34999999403953552f + 0.64999997615814209f * max(dot(_S82, d_6), 0.0f))) / vec3<f32>(3.1415901184082031f) + vec3<f32>((min(ggx_0(max(dot(_S82, normalize(_S83 + d_6)), 0.0f), 0.20000000298023224f), 12.0f) * 0.019999999552965164f)));
    }
    var cnt_1 : i32 = i32(f_0.wind_0.w);
    var i_3 : i32 = max(cnt_1 - i32(s_0.extra_0.w), i32(1));
    loop
    {
        if((i_3 < cnt_1))
        {
        }
        else
        {
            break;
        }
        var _S101 : i32 = i_3;
        var d_7 : vec3<f32> = f_0.near_lamps_0.data_2[_S101].pos_0.xyz - _S81;
        var r2_3 : f32 = dot(d_7, d_7) + 0.05000000074505806f;
        if((r2_3 < 200.0f))
        {
            c_9 = c_9 + f_0.near_lamps_0.data_2[_S101].color_0.xyz * vec3<f32>(f_0.near_lamps_0.data_2[_S101].pos_0.w) / vec3<f32>(r2_3) * body_1 * vec3<f32>(0.30000001192092896f);
        }
        i_3 = i_3 + i32(1);
    }
    return c_9;
}

fn motion_px_0( _S102 : vec4<f32>,  _S103 : vec4<f32>) -> vec2<f32>
{
    return (_S103.xy / vec2<f32>(_S103.w) - _S102.xy / vec2<f32>(_S102.w)) * vec2<f32>(0.5f, -0.5f) * f_0.viewport_0.xy;
}

@fragment
fn mesh_fs( _S104 : pixelInput_0, @builtin(front_facing) front_0 : bool, @builtin(position) pos_2 : vec4<f32>) -> GOut_0
{
    var _S105 : MV_0;
    _S105.pos_1 = pos_2;
    _S105.w_3 = _S104.w_2;
    _S105.n_2 = _S104.n_1;
    _S105.albedo_2 = _S104.albedo_1;
    _S105.params_1 = _S104.params_0;
    _S105.misc_2 = _S104.misc_1;
    _S105.lamp_1 = _S104.lamp_0;
    _S105.uv_1 = _S104.uv_0;
    _S105.cur_1 = _S104.cur_0;
    _S105.prev_1 = _S104.prev_0;
    _S105.fade_1 = _S104.fade_0;
    _S105.load_1 = _S104.load_0;
    var cut_0 : bool;
    if(DITHER_0)
    {
        var nz_0 : f32 = blue_0(bn_0, _S105.pos_1.xy, f_0.jitter_0.z);
        var fd_0 : f32 = _S105.fade_1;
        if(((_S105.fade_1) < 0.0f))
        {
            cut_0 = (nz_0 < (- fd_0));
        }
        else
        {
            cut_0 = (nz_0 >= fd_0);
        }
        if(((_S105.load_1) >= 0.0f))
        {
            var _S106 : f32 = near_fade_0(_S105.w_3);
            if((_S106 < 1.0f))
            {
                if(cut_0)
                {
                    cut_0 = true;
                }
                else
                {
                    cut_0 = ((_S106 * 1.1200000047683716f) < (smooth_step_0(0.30000001192092896f, 0.6600000262260437f, _Texture_sample_0(noise_t_0, s_rep_0, vec2<f32>(_S105.w_3.x + _S105.w_3.y * 0.69999998807907104f, _S105.w_3.z - _S105.w_3.y * 0.60000002384185791f) * vec2<f32>(0.2199999988079071f)).x) + nz_0 * 0.11999999731779099f));
                }
            }
        }
        if(cut_0)
        {
            discard;
        }
    }
    var alb_0 : vec3<f32> = _S105.albedo_2;
    var alb_1 : vec3<f32>;
    var needle_0 : f32;
    if(ALPHA_0)
    {
        var a_7 : vec4<f32> = _Texture_sample_1(atlas_0, s_cl_0, _S105.uv_1, bias_0(s_0.lod_0.z));
        var sz_0 : vec2<f32> = vec2<f32>(f32(_Texture_get_width_0(atlas_0)), f32(_Texture_get_height_0(atlas_0)));
        var dx_0 : vec2<f32> = dpdx(_S105.uv_1 * sz_0);
        var dy_0 : vec2<f32> = dpdy(_S105.uv_1 * sz_0);
        if(((a_7.w * (1.0f + max(0.0f, 0.5f * log2(max(dot(dx_0, dx_0), dot(dy_0, dy_0)))) * 0.2199999988079071f)) < 0.41999998688697815f))
        {
            discard;
        }
        alb_1 = alb_0 * a_7.xyz;
        needle_0 = 1.0f;
    }
    else
    {
        alb_1 = alb_0;
        needle_0 = 0.0f;
    }
    var n_3 : vec3<f32> = normalize(_S105.n_2);
    var ev_0 : vec3<f32> = f_0.eye_0.xyz - _S105.w_3;
    var v_6 : vec3<f32> = ev_0 / vec3<f32>(length(ev_0));
    if(!ALPHA_0)
    {
        cut_0 = !front_0;
    }
    else
    {
        cut_0 = false;
    }
    var n_4 : vec3<f32>;
    if(cut_0)
    {
        n_4 = - n_3;
    }
    else
    {
        n_4 = n_3;
    }
    if(((_S105.load_1) >= 0.0f))
    {
        cut_0 = ((_S105.params_1.x) > 0.0200042724609375f);
    }
    else
    {
        cut_0 = false;
    }
    if(cut_0)
    {
        var k_0 : f32 = smooth_step_0(-0.059999998658895493f, 0.10000000149011612f, _S105.params_1.x - 0.62000000476837158f + (_Texture_sample_0(noise_t_0, s_rep_0, vec2<f32>(_S105.w_3.x + _S105.w_3.z, _S105.w_3.y * 1.2999999523162842f + _S105.w_3.x * 0.40000000596046448f) * vec2<f32>(0.55000001192092896f)).x - 0.5f) * 0.89999997615814209f - (1.0f - _S105.load_1) * 0.55000001192092896f);
        var _S107 : vec3<f32> = mix(vec3<f32>(0.034000001847743988f, 0.054000001400709152f, 0.035999998450279236f), vec3<f32>(0.87999999523162842f, 0.9100000262260437f, 0.94999998807907104f), vec3<f32>(k_0));
        _S105.params_1[i32(0)] = k_0;
        _S105.params_1[i32(2)] = 0.15000000596046448f * (1.0f - k_0);
        _S105.misc_2[i32(1)] = 0.30000001192092896f * k_0;
        alb_1 = _S107;
        needle_0 = 1.0f;
    }
    var u_0 : Surf_0;
    u_0.albedo_0 = alb_1;
    u_0.rough_0 = max(_S105.misc_2.x, 0.079999998211860657f);
    var _S108 : f32 = _S105.params_1.x;
    u_0.snow_0 = _S108;
    u_0.sheen_0 = _S105.params_1.z;
    u_0.sss_0 = max(_S105.misc_2.y, 0.30000001192092896f * _S108);
    u_0.ao_0 = _S105.params_1.w;
    var needle_1 : f32 = needle_0 * (1.0f - _S108);
    var _S109 : vec3<f32> = alb_1 * vec3<f32>(_S105.params_1.y) * vec3<f32>(16.0f);
    if(SKINNED_0)
    {
        needle_0 = 1.0f;
    }
    else
    {
        needle_0 = _S105.misc_2.w;
    }
    u_0.emissive_0 = _S109 * vec3<f32>(needle_0);
    var _S110 : Surf_0 = u_0;
    var _S111 : vec3<f32> = _S105.w_3;
    var _S112 : f32 = _S105.misc_2.z;
    var _S113 : vec4<f32> = _S105.lamp_1;
    var _S114 : f32 = blue_0(bn_0, _S105.pos_1.xy, f_0.jitter_0.z);
    if(SKINNED_0)
    {
        cut_0 = true;
    }
    else
    {
        cut_0 = ACTOR_0;
    }
    var _S115 : vec3<f32> = light_all_0(sm_0, _S110, _S111, n_4, v_6, _S112, _S113, needle_1, _S114, LAMPS_0, SUN_0, cut_0);
    var rad_3 : vec3<f32>;
    if(((_S105.load_1) < -3.5f))
    {
        rad_3 = mix(ice_deep_0(sm_0, u_0, _S105.w_3, n_4, v_6, _S105.misc_2.z, _S105.lamp_1, blue_0(bn_0, _S105.pos_1.xy, f_0.jitter_0.z), noise_t_0), _S115, vec3<f32>(smooth_step_0(0.25f, 0.60000002384185791f, u_0.snow_0)));
    }
    else
    {
        if(((_S105.load_1) < -1.5f))
        {
            rad_3 = mix(ice_0(sm_0, u_0, _S105.w_3, n_4, v_6, _S105.misc_2.z, _S105.lamp_1, blue_0(bn_0, _S105.pos_1.xy, f_0.jitter_0.z), noise_t_0), _S115, vec3<f32>(smooth_step_0(0.25f, 0.60000002384185791f, u_0.snow_0)));
        }
        else
        {
            rad_3 = _S115;
        }
    }
    if(((u_0.rough_0) < 0.30000001192092896f))
    {
        var _S116 : vec3<f32> = reflect(- v_6, n_4);
        var r_4 : vec3<f32> = _S116;
        r_4[i32(1)] = abs(_S116.y);
        var fr_4 : f32 = 0.039999999105930328f + 0.95999997854232788f * pow5_0(1.0f - max(dot(n_4, v_6), 0.0f));
        var _S117 : vec3<f32> = sky_base_0(r_4);
        if(SKINNED_0)
        {
            cut_0 = ((u_0.rough_0) < 0.15999999642372131f);
        }
        else
        {
            cut_0 = false;
        }
        if(cut_0)
        {
            alb_1 = vec3<f32>(1.0f, 0.62000000476837158f, 0.36000001430511475f) * vec3<f32>(0.55000001192092896f);
        }
        else
        {
            alb_1 = vec3<f32>(fr_4) * vec3<f32>(0.80000001192092896f);
        }
        rad_3 = rad_3 + _S117 * alb_1 * vec3<f32>((1.0f - u_0.rough_0 * 2.0f));
    }
    var o_0 : GOut_0;
    o_0.color_1 = vec4<f32>(rad_3, 1.0f);
    o_0.motion_0 = motion_px_0(_S105.cur_1, _S105.prev_1);
    o_0.depth_0 = 1.0f / _S105.pos_1.w;
    return o_0;
}

