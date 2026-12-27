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
@binding(97) @group(0) var ia_0 : texture_2d_array<f32>;

@binding(7) @group(1) var s_mip_0 : sampler;

@binding(98) @group(0) var in_0 : texture_2d_array<f32>;

@binding(5) @group(1) var s_cmp_0 : sampler_comparison;

@binding(82) @group(0) var sm_0 : texture_depth_2d_array;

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

struct Gradient_0
{
     x_0 : vec2<f32>,
     y_0 : vec2<f32>,
};

fn _Texture_sample_0( this_1 : texture_2d_array<f32>,  s_1 : sampler,  p_1 : vec2<f32>,  c_0 : u32,  g_0 : Gradient_0) -> vec4<f32>
{
    var _S2 : vec3<f32> = vec3<f32>(p_1, f32(c_0));
    return (textureSampleGrad((this_1), (s_1), ((_S2)).xy, i32(((_S2)).z), (g_0.x_0), (g_0.y_0)));
}

fn smooth_step_0( a_0 : f32,  b_0 : f32,  x_1 : f32) -> f32
{
    var t_0 : f32 = saturate((x_1 - a_0) / (b_0 - a_0));
    return t_0 * t_0 * (3.0f - 2.0f * t_0);
}

@id(3) override SUN_0 : bool = false;

fn x2A_0( m_0 : mat4x4<f32>,  v_0 : vec4<f32>) -> vec4<f32>
{
    return (((m_0) * (v_0)));
}

fn _Texture_sample_compare_0( this_2 : texture_depth_2d_array,  s_2 : sampler_comparison,  p_2 : vec2<f32>,  c_1 : u32,  z_0 : f32) -> f32
{
    var _S3 : vec3<f32> = vec3<f32>(p_2, f32(c_1));
    return (textureSampleCompareLevel((this_2), (s_2), ((_S3)).xy, i32(((_S3)).z), (z_0)));
}

fn shadow_hard_0( sm_1 : texture_depth_2d_array,  q_0 : vec4<f32>) -> f32
{
    var _S4 : f32 = q_0.w;
    var _S5 : f32;
    if((_S4 < 0.0f))
    {
        _S5 = 1.0f;
    }
    else
    {
        _S5 = _Texture_sample_compare_0(sm_1, s_cmp_0, q_0.xy, u32(_S4), q_0.z);
    }
    return _S5;
}

fn pow5_0( x_2 : f32) -> f32
{
    var a_1 : f32 = x_2 * x_2;
    return a_1 * a_1 * x_2;
}

fn ggx_0( nh_0 : f32,  r_0 : f32) -> f32
{
    var a_2 : f32 = r_0 * r_0;
    var a2_0 : f32 = a_2 * a_2;
    var d_0 : f32 = nh_0 * nh_0 * (a2_0 - 1.0f) + 1.0f;
    return a2_0 / (3.1415927410125732f * d_0 * d_0);
}

@id(2) override LAMPS_0 : bool = false;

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

fn lamp_light_0( m_1 : Surf_0,  n_0 : vec3<f32>,  dir_0 : vec3<f32>,  e_0 : vec3<f32>) -> vec3<f32>
{
    var nl_0 : f32 = dot(n_0, dir_0);
    var nl_1 : f32 = mix(max(nl_0, 0.0f), max((nl_0 + 0.34999999403953552f) / 1.3500000238418579f, 0.0f), m_1.sss_0);
    return m_1.albedo_0 * e_0 * vec3<f32>((nl_1 / 3.1415927410125732f)) + vec3<f32>(m_1.sheen_0) * e_0 * vec3<f32>(nl_1) * vec3<f32>(0.05000000074505806f);
}

@id(6) override BEAM_0 : bool = false;

struct GOut_0
{
    @location(0) color_1 : vec4<f32>,
    @location(1) motion_0 : vec2<f32>,
    @location(2) depth_0 : f32,
};

struct pixelInput_0
{
    @location(0) w_0 : vec3<f32>,
    @location(1) uv_0 : vec2<f32>,
    @location(2) cur_0 : vec4<f32>,
    @location(3) prev_0 : vec4<f32>,
    @interpolate(flat) @location(4) yaw_0 : f32,
    @location(5) rot_0 : vec4<f32>,
    @location(6) lamp_0 : vec4<f32>,
    @location(7) vis_0 : f32,
    @location(8) fade_0 : f32,
    @interpolate(flat) @location(9) slice_0 : u32,
    @interpolate(flat) @location(10) kind_0 : u32,
    @location(11) tint_0 : f32,
    @location(12) q_1 : vec3<f32>,
};

fn sky_irr_0( _S6 : vec3<f32>) -> vec3<f32>
{
    var _S7 : f32 = _S6.y;
    var _S8 : f32 = _S6.z;
    var _S9 : f32 = _S6.x;
    return max(s_0.sh_0[i32(0)].xyz + s_0.sh_0[i32(1)].xyz * vec3<f32>(_S7) + s_0.sh_0[i32(2)].xyz * vec3<f32>(_S8) + s_0.sh_0[i32(3)].xyz * vec3<f32>(_S9) + s_0.sh_0[i32(4)].xyz * vec3<f32>((_S9 * _S7)) + s_0.sh_0[i32(5)].xyz * vec3<f32>((_S7 * _S8)) + s_0.sh_0[i32(6)].xyz * vec3<f32>((3.0f * _S8 * _S8 - 1.0f)) + s_0.sh_0[i32(7)].xyz * vec3<f32>((_S9 * _S8)) + s_0.sh_0[i32(8)].xyz * vec3<f32>((_S9 * _S9 - _S7 * _S7)), vec3<f32>(0.0f));
}

fn cascade_pos_0( _S10 : vec3<f32>,  _S11 : vec3<f32>,  _S12 : f32) -> vec4<f32>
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
        var q_2 : vec3<f32> = x2A_0(mat4x4<f32>(f_0.shadow_0.data_1[c_2].data_0[i32(0)][i32(0)], f_0.shadow_0.data_1[c_2].data_0[i32(0)][i32(1)], f_0.shadow_0.data_1[c_2].data_0[i32(0)][i32(2)], f_0.shadow_0.data_1[c_2].data_0[i32(0)][i32(3)], f_0.shadow_0.data_1[c_2].data_0[i32(1)][i32(0)], f_0.shadow_0.data_1[c_2].data_0[i32(1)][i32(1)], f_0.shadow_0.data_1[c_2].data_0[i32(1)][i32(2)], f_0.shadow_0.data_1[c_2].data_0[i32(1)][i32(3)], f_0.shadow_0.data_1[c_2].data_0[i32(2)][i32(0)], f_0.shadow_0.data_1[c_2].data_0[i32(2)][i32(1)], f_0.shadow_0.data_1[c_2].data_0[i32(2)][i32(2)], f_0.shadow_0.data_1[c_2].data_0[i32(2)][i32(3)], f_0.shadow_0.data_1[c_2].data_0[i32(3)][i32(0)], f_0.shadow_0.data_1[c_2].data_0[i32(3)][i32(1)], f_0.shadow_0.data_1[c_2].data_0[i32(3)][i32(2)], f_0.shadow_0.data_1[c_2].data_0[i32(3)][i32(3)]), vec4<f32>(_S10 + _S11 * vec3<f32>(s_0.shadow_p_0[c_2].x), 1.0f)).xyz;
        var e_1 : vec2<f32> = abs(q_2.xy - vec2<f32>(0.5f));
        if(((max(e_1.x, e_1.y)) < (0.49500000476837158f - 0.05000000074505806f * _S12)))
        {
            return vec4<f32>(q_2, f32(c_2));
        }
        c_2 = c_2 + i32(1);
    }
    return vec4<f32>(0.0f, 0.0f, 0.0f, -1.0f);
}

fn sun_light_0( _S13 : Surf_0,  _S14 : vec3<f32>,  _S15 : vec3<f32>,  _S16 : f32) -> vec3<f32>
{
    var l_0 : vec3<f32> = f_0.sun_dir_0.xyz;
    var nl_2 : f32 = dot(_S14, l_0);
    var _S17 : f32 = max(nl_2, 0.0f);
    var h_0 : vec3<f32> = normalize(_S15 + l_0);
    var fr_0 : f32 = 1.0f - max(dot(_S14, _S15), 0.0f);
    return f_0.sun_color_0.xyz * vec3<f32>(_S16) * (_S13.albedo_0 * vec3<f32>((mix(_S17, max((nl_2 + 0.2800000011920929f) / 1.2799999713897705f, 0.0f), _S13.sss_0) / 3.1415927410125732f)) + vec3<f32>((ggx_0(max(dot(_S14, h_0), 0.0f), _S13.rough_0) * (0.029999999329447746f + 0.97000002861022949f * pow5_0(1.0f - max(dot(_S15, h_0), 0.0f))) * 0.25f * _S17)) + vec3<f32>((_S13.sheen_0 * (fr_0 * fr_0 * fr_0) * 0.34999999403953552f)) * sqrt(_S13.albedo_0));
}

fn beam_at_0( _S18 : vec3<f32>) -> vec4<f32>
{
    var d_1 : vec3<f32> = f_0.beam_0[i32(0)].xyz - _S18;
    var r2_0 : f32 = dot(d_1, d_1) + 0.0099999997764825821f;
    var d_2 : vec3<f32> = d_1 * vec3<f32>(inverseSqrt(r2_0));
    var c_3 : f32 = dot(- d_2, f_0.beam_0[i32(1)].xyz);
    return vec4<f32>(d_2, f_0.beam_0[i32(0)].w * (0.20000000298023224f * smooth_step_0(0.72000002861022949f, 0.97000002861022949f, c_3) + 0.80000001192092896f * smooth_step_0(f_0.beam_0[i32(1)].w, 0.99400001764297485f, c_3)) / (1.0f + r2_0 / 484.0f) * (1.0f - smooth_step_0(4200.0f, 9800.0f, r2_0)));
}

fn motion_px_0( _S19 : vec4<f32>,  _S20 : vec4<f32>) -> vec2<f32>
{
    return (_S20.xy / vec2<f32>(_S20.w) - _S19.xy / vec2<f32>(_S19.w)) * vec2<f32>(0.5f, -0.5f) * f_0.viewport_0.xy;
}

@fragment
fn impostor_fs( _S21 : pixelInput_0, @builtin(position) pos_1 : vec4<f32>) -> GOut_0
{
    var _S22 : bool;
    if(DITHER_0)
    {
        var nz_0 : f32 = blue_0(bn_0, pos_1.xy, f_0.jitter_0.z);
        if(((_S21.fade_0) < 0.0f))
        {
            _S22 = (nz_0 < (- _S21.fade_0));
        }
        else
        {
            _S22 = (nz_0 >= (_S21.fade_0));
        }
        if(_S22)
        {
            discard;
        }
    }
    const sx_0 : vec2<f32> = vec2<f32>(0.0625f, 1.0f);
    var uv_1 : vec2<f32> = vec2<f32>(((((floor(_S21.yaw_0 + 0.5f + (blue_0(bn_0, pos_1.xy + vec2<f32>(23.0f), f_0.jitter_0.z) - 0.5f) * 0.5f))) % ((16.0f)))) + clamp(_S21.uv_0.x, 0.0099999997764825821f, 0.99000000953674316f), _S21.uv_0.y) * sx_0;
    var gr_0 : Gradient_0;
    var _S23 : vec2<f32> = vec2<f32>(exp2(s_0.lod_0.z));
    gr_0.x_0 = dpdx(_S21.uv_0) * sx_0 * _S23;
    gr_0.y_0 = dpdy(_S21.uv_0) * sx_0 * _S23;
    var a_3 : vec4<f32> = _Texture_sample_0(ia_0, s_mip_0, uv_1, _S21.slice_0, gr_0);
    var _S24 : f32 = a_3.w;
    if((_S24 < 0.44999998807907104f))
    {
        discard;
    }
    var g_1 : vec4<f32> = _Texture_sample_0(in_0, s_mip_0, uv_1, _S21.slice_0, gr_0) / vec4<f32>(_S24);
    var al_0 : vec3<f32> = a_3.xyz / vec3<f32>(_S24);
    var al_1 : vec3<f32> = al_0 * al_0;
    var nl_3 : vec3<f32> = normalize(g_1.xyz * vec3<f32>(2.0f) - vec3<f32>(1.0f));
    var c_4 : f32 = _S21.rot_0.x;
    var sn_0 : f32 = _S21.rot_0.y;
    var _S25 : f32 = nl_3.x;
    var _S26 : f32 = nl_3.z;
    var n_1 : vec3<f32> = vec3<f32>(c_4 * _S25 + sn_0 * _S26, nl_3.y, - sn_0 * _S25 + c_4 * _S26);
    var snow_1 : f32 = smooth_step_0(0.30000001192092896f, 0.60000002384185791f, dot(al_1, vec3<f32>(0.33000001311302185f)));
    var u_0 : Surf_0;
    var _S27 : f32 = 1.0f - snow_1;
    var _S28 : vec3<f32> = al_1 * vec3<f32>(mix(1.0f, _S21.tint_0, _S27));
    u_0.albedo_0 = _S28;
    u_0.snow_0 = snow_1;
    u_0.rough_0 = 0.85000002384185791f;
    u_0.sheen_0 = 0.15000000596046448f * _S27;
    u_0.sss_0 = 0.30000001192092896f * snow_1;
    var _S29 : f32 = g_1.w;
    var _S30 : f32 = saturate((_S29 - 0.5f * step(0.75f, _S29)) * 2.0f * 0.5f + 0.44999998807907104f);
    u_0.ao_0 = _S30;
    u_0.emissive_0 = vec3<f32>(0.0f);
    var v_1 : vec3<f32> = normalize(f_0.eye_0.xyz - _S21.w_0);
    var rad_0 : vec3<f32> = _S28 * sky_irr_0(n_1) * vec3<f32>(_S30);
    var rad_1 : vec3<f32>;
    if(SUN_0)
    {
        var sh_1 : vec2<f32> = normalize(f_0.sun_dir_0.xz);
        var vh_0 : vec2<f32> = normalize(v_1.xz);
        var qx_0 : f32 = _S21.q_1.x;
        var _S31 : f32 = max(_S21.q_1.y, abs(qx_0) + 0.019999999552965164f);
        var qz_0 : f32 = sqrt(max(_S31 * _S31 - qx_0 * qx_0, 0.0f));
        var vis_1 : f32;
        if((_S21.kind_0) == u32(0))
        {
            var _S32 : vec4<f32> = cascade_pos_0(_S21.w_0 + vec3<f32>(sh_1.x, 0.0f, sh_1.y) * vec3<f32>(_S21.q_1.z) * vec3<f32>((_S31 + 0.25f)), n_1, 0.5f);
            if(((_S32.w) < 0.0f))
            {
                vis_1 = _S21.rot_0.w;
            }
            else
            {
                vis_1 = shadow_hard_0(sm_0, _S32);
            }
            vis_1 = _S21.vis_0 * vis_1;
        }
        else
        {
            vis_1 = _S21.vis_0;
        }
        var vis_2 : f32 = vis_1 * exp(- max(0.0f, -2.0f * (qx_0 * dot(sh_1, vec2<f32>(vh_0.y, - vh_0.x)) + qz_0 * dot(sh_1, vh_0))) * _S21.q_1.z * 1.1000000238418579f);
        var _S33 : f32 = max(dot(- v_1, f_0.sun_dir_0.xyz), 0.0f);
        var b_1 : f32 = _S33 * _S33;
        rad_1 = rad_0 + sun_light_0(u_0, n_1, v_1, vis_2) + f_0.sun_color_0.xyz * vec3<f32>(vis_2) * u_0.albedo_0 * vec3<f32>(_S27) * vec3<f32>((0.059999998658895493f + 0.34999999403953552f * b_1 * b_1));
    }
    else
    {
        rad_1 = rad_0;
    }
    if(LAMPS_0)
    {
        _S22 = ((_S21.lamp_0.w) > 0.0010004043579101562f);
    }
    else
    {
        _S22 = false;
    }
    if(_S22)
    {
        rad_1 = rad_1 + lamp_light_0(u_0, n_1, normalize(_S21.lamp_0.xyz + vec3<f32>(0.0f, 0.0010000000474974513f, 0.0f)), s_0.lamp_color_0.xyz * vec3<f32>(_S21.lamp_0.w));
    }
    if(BEAM_0)
    {
        _S22 = (_S21.kind_0) == u32(0);
    }
    else
    {
        _S22 = false;
    }
    if(_S22)
    {
        var _S34 : vec4<f32> = beam_at_0(_S21.w_0);
        var _S35 : f32 = _S34.w;
        if((_S35 > 0.0020000000949949026f))
        {
            rad_1 = rad_1 + vec3<f32>(1.0f, 0.69999998807907104f, 0.40000000596046448f) * vec3<f32>(_S35) * u_0.albedo_0 * vec3<f32>(mix(max(dot(n_1, _S34.xyz), 0.0f), 0.5f, 0.40000000596046448f)) / vec3<f32>(3.1415927410125732f) * vec3<f32>(u_0.ao_0);
        }
    }
    var o_0 : GOut_0;
    o_0.color_1 = vec4<f32>(rad_1, 1.0f);
    o_0.motion_0 = motion_px_0(_S21.cur_0, _S21.prev_0);
    o_0.depth_0 = 1.0f / pos_1.w;
    return o_0;
}

