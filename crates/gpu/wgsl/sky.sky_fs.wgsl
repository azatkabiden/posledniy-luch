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
@binding(84) @group(0) var noise_0 : texture_2d<f32>;

@binding(0) @group(1) var s_rep_0 : sampler;

@binding(2) @group(1) var s_rep0_0 : sampler;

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
@binding(81) @group(0) var vol_0 : texture_3d<f32>;

@binding(4) @group(1) var s_cl0_0 : sampler;

@binding(100) @group(0) var bn_0 : texture_2d<f32>;

fn smooth_step_0( a_0 : f32,  b_0 : f32,  x_0 : f32) -> f32
{
    var t_0 : f32 = saturate((x_0 - a_0) / (b_0 - a_0));
    return t_0 * t_0 * (3.0f - 2.0f * t_0);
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

fn _Texture_sample_0( this_0 : texture_2d<f32>,  s_1 : sampler,  p_0 : vec2<f32>,  l_1 : Bias_0) -> vec4<f32>
{
    return (textureSampleBias((this_0), (s_1), (p_0), (l_1.v_0)));
}

fn hu_0( x_1 : u32) -> u32
{
    var _S1 : u32 = ((x_1 ^ (((x_1 >> (u32(16))))))) * u32(2146121005);
    var _S2 : u32 = ((_S1 ^ (((_S1 >> (u32(15))))))) * u32(2221713035);
    return (_S2 ^ (((_S2 >> (u32(16))))));
}

fn hash24_0( p_1 : vec2<f32>) -> vec4<f32>
{
    var _S3 : vec2<i32> = vec2<i32>(floor(p_1));
    var a_1 : u32 = hu_0(((u32(_S3.x) * u32(1597334673)) ^ ((hu_0(u32(_S3.y) * u32(3812015801) + u32(177))))));
    var b_1 : u32 = hu_0(a_1 + u32(11));
    var c_0 : u32 = hu_0(b_1 + u32(11));
    return vec4<f32>(f32(a_1), f32(b_1), f32(c_0), f32(hu_0(c_0 + u32(11)))) * vec4<f32>(2.32830643653869629e-10f);
}

fn sq_0( x_2 : f32) -> f32
{
    return x_2 * x_2;
}

@id(1) override NIGHT_0 : bool = false;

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

fn _Texture_sample_1( this_1 : texture_2d<f32>,  s_2 : sampler,  p_2 : vec2<f32>,  l_3 : Level_0) -> vec4<f32>
{
    return (textureSampleLevel((this_1), (s_2), (p_2), (l_3.v_2)));
}

fn cloud_top_0( noise_1 : texture_2d<f32>,  p_3 : vec2<f32>,  drift_0 : vec2<f32>,  px_0 : f32,  fine_0 : bool) -> vec2<f32>
{
    var big_0 : f32 = _Texture_sample_1(noise_1, s_rep0_0, p_3 / vec2<f32>(9500.0f) + drift_0, level_0(log2(max(px_0 / 18.5f, 1.0f)))).x;
    var _S4 : f32 = p_3.y;
    var _S5 : f32 = p_3.x;
    var mid_1 : f32 = 1.0f - sqrt(_Texture_sample_1(noise_1, s_rep0_0, vec2<f32>(_S4, _S5) / vec2<f32>(4300.0f) - drift_0 * vec2<f32>(1.6000000238418579f) + vec2<f32>((big_0 * 0.10000000149011612f)), level_0(log2(max(px_0 / 8.3999996185302734f, 1.0f)))).z);
    var k_0 : f32 = smooth_step_0(0.2800000011920929f, 0.72000002861022949f, big_0) * 0.5f + mid_1 * 0.62000000476837158f;
    if(!fine_0)
    {
        return vec2<f32>(saturate(k_0));
    }
    return saturate(vec2<f32>(k_0, k_0 + (1.0f - sqrt(_Texture_sample_1(noise_1, s_rep0_0, vec2<f32>(_S5 + _S4, _S4 - _S5) / vec2<f32>(1500.0f) + drift_0 * vec2<f32>(3.0f) + vec2<f32>((mid_1 * 0.079999998211860657f)), level_0(log2(max(px_0 / 2.9000000953674316f, 1.0f)))).z)) * 0.20000000298023224f - 0.10000000149011612f));
}

@id(0) override VOLUME_0 : bool = false;

fn _Texture_sample_2( this_2 : texture_3d<f32>,  s_3 : sampler,  p_4 : vec3<f32>) -> vec4<f32>
{
    return (textureSampleLevel((this_2), (s_3), (p_4), (0.0f)));
}

fn _Texture_read_0( this_3 : texture_2d<f32>,  p_5 : vec2<u32>) -> vec4<f32>
{
    var _S6 : vec3<i32> = vec3<i32>(vec2<i32>(p_5), i32(0));
    return (textureLoad((this_3), ((_S6)).xy, ((_S6)).z));
}

fn blue_0( bn_1 : texture_2d<f32>,  px_1 : vec2<f32>,  frame_0 : f32) -> f32
{
    return fract(_Texture_read_0(bn_1, (vec2<u32>(px_1) & (vec2<u32>(u32(63))))).x + ((((frame_0)) % ((128.0f)))) * 0.6180340051651001f);
}

fn x2A_0( m_0 : mat4x4<f32>,  v_4 : vec4<f32>) -> vec4<f32>
{
    return (((m_0) * (v_4)));
}

struct SkyOut_0
{
    @location(0) color_1 : vec4<f32>,
    @location(1) motion_0 : vec2<f32>,
};

fn view_ray_0( _S7 : vec2<f32>) -> vec3<f32>
{
    var q_0 : vec2<f32> = (_S7 - f_0.jitter_0.xy) * f_0.viewport_0.zw * vec2<f32>(2.0f) - vec2<f32>(1.0f);
    return normalize(f_0.fwd_0.xyz + f_0.right_0.xyz * vec3<f32>((q_0.x * f_0.right_0.w)) - f_0.up_0.xyz * vec3<f32>((q_0.y * f_0.up_0.w)));
}

fn sky_base_0( _S8 : vec3<f32>) -> vec3<f32>
{
    var _S9 : f32 = max(_S8.y, 0.0f);
    var _S10 : f32 = max(dot(_S8, normalize(vec3<f32>(f_0.sun_dir_0.x, max(f_0.sun_dir_0.y, 0.0f), f_0.sun_dir_0.z))), 0.0f);
    var dusk_0 : f32 = smooth_step_0(0.44999998807907104f, 0.89999997615814209f, f_0.misc_0.x);
    return mix(mix(mix(mix(f_0.mid_0.xyz, f_0.mid_0.xyz * vec3<f32>(1.6000000238418579f, 1.25f, 1.1000000238418579f), vec3<f32>(dusk_0)), f_0.horizon_0.xyz, vec3<f32>(mix(0.34999999403953552f + 0.64999997615814209f * _S10 * _S10, pow(_S10, 2.5f), dusk_0))), f_0.mid_0.xyz, vec3<f32>(smooth_step_0(0.0f, mix(0.17000000178813934f, 0.20000000298023224f, dusk_0), _S9))), f_0.zenith_0.xyz, vec3<f32>(smooth_step_0(0.059999998658895493f, 0.62000000476837158f, _S9))) + f_0.glow_0.xyz * vec3<f32>(pow(_S10, mix(14.0f, 10.0f, dusk_0))) * vec3<f32>(mix(0.34000000357627869f, exp(- _S9 * 9.0f), dusk_0)) + vec3<f32>(1.5f, 0.62000000476837158f, 0.18000000715255737f) * vec3<f32>(pow(_S10, 160.0f)) * vec3<f32>(saturate(f_0.sun_color_0.x * 0.15000000596046448f));
}

fn moon_0( _S11 : texture_2d<f32>,  _S12 : vec3<f32>,  _S13 : f32) -> vec3<f32>
{
    var l_4 : vec3<f32> = f_0.sun_dir_0.xyz;
    if(((dot(_S12, l_4)) < 0.89999997615814209f))
    {
        return vec3<f32>(0.0f);
    }
    var d_0 : f32 = length(_S12 - l_4);
    var aa_0 : f32 = f_0.up_0.w * 2.0f * f_0.viewport_0.w;
    var _S14 : f32 = - d_0;
    var o_0 : vec3<f32> = vec3<f32>(1.0f, 0.80000001192092896f, 0.56000000238418579f) * vec3<f32>((0.05000000074505806f * exp(_S14 * 26.0f) + 0.15999999642372131f * exp(_S14 * 95.0f)));
    var o_1 : vec3<f32>;
    if((d_0 < 0.017549999058246613f))
    {
        var r_0 : vec3<f32> = normalize(cross(l_4, vec3<f32>(0.0f, 1.0f, 0.0f)));
        var q_1 : vec2<f32> = vec2<f32>(dot(_S12, r_0), dot(_S12, cross(r_0, l_4))) / vec2<f32>(0.013500000350177288f);
        o_1 = o_0 + vec3<f32>(1.8999999761581421f, 1.6200000047683716f, 1.2000000476837158f) * vec3<f32>(smooth_step_0(0.013500000350177288f + aa_0, 0.013500000350177288f - aa_0, d_0)) * vec3<f32>((1.0f - 0.41999998688697815f * smooth_step_0(0.43999999761581421f, 0.60000002384185791f, _Texture_sample_1(_S11, s_rep0_0, q_1 * vec2<f32>(0.085000000894069672f) + vec2<f32>(0.31000000238418579f, 0.56999999284744263f), level_0(2.0f)).x))) * vec3<f32>((0.80000001192092896f + 0.20000000298023224f * sqrt(max(1.0f - dot(q_1, q_1), 0.0f))));
    }
    else
    {
        o_1 = o_0;
    }
    return o_1 * vec3<f32>(_S13);
}

fn aurora_0( _S15 : texture_2d<f32>,  _S16 : vec3<f32>) -> vec3<f32>
{
    var h_0 : f32 = _S16.y / max(length(_S16.xz), 0.019999999552965164f);
    if((h_0 < 0.029999999329447746f))
    {
        return vec3<f32>(0.0f);
    }
    var _S17 : f32 = atan2(_S16.x, _S16.z) / 6.2831854820251465f;
    var _S18 : f32 = f_0.eye_0.w;
    var _S19 : vec3<f32> = vec3<f32>(0.0f);
    var i_0 : i32 = i32(0);
    var c_1 : vec3<f32> = _S19;
    loop
    {
        if((i_0 < i32(2)))
        {
        }
        else
        {
            break;
        }
        var k_1 : f32 = f32(i_0);
        var _S20 : bool = bool(i_0);
        var dir_0 : f32;
        if(_S20)
        {
            dir_0 = -1.0f;
        }
        else
        {
            dir_0 = 1.0f;
        }
        var _S21 : Level_0 = level_0(3.0f);
        var w_0 : vec2<f32> = _Texture_sample_1(_S15, s_rep0_0, vec2<f32>(_S17 * (2.0f + k_1) + _S18 * 0.00054999999701976776f * dir_0 + k_1 * 0.37000000476837158f, 0.20999999344348907f + k_1 * 0.43000000715255737f + _S18 * 0.00089999998454004526f), _S21).xy;
        var _S22 : f32;
        if(_S20)
        {
            _S22 = 7.4000000953674316f;
        }
        else
        {
            _S22 = 4.6999998092651367f;
        }
        var _S23 : f32 = w_0.x;
        var x_3 : f32 = (h_0 * (_S22 * (1.0f + 2.2999999523162842f * (_S23 - 0.5f) + 0.20000000298023224f * (w_0.y - 0.5f))) - 0.92000001668930054f) / 1.25f;
        var _S24 : bool;
        if((x_3 < -0.11999999731779099f))
        {
            _S24 = true;
        }
        else
        {
            _S24 = (x_3 > 5.0f);
        }
        if(_S24)
        {
            i_0 = i_0 + i32(1);
            continue;
        }
        var q_2 : vec2<f32> = _Texture_sample_1(_S15, s_rep0_0, vec2<f32>(_S17 * (9.0f + 4.0f * k_1) + _S23 * 0.69999998807907104f + _S18 * 0.0015999999595806003f * dir_0, 0.62000000476837158f + k_1 * 0.18999999761581421f + _S18 * 0.002099999925121665f), level_0(1.0f)).xy;
        var _S25 : f32 = q_2.x;
        var ray_0 : f32 = 0.30000001192092896f + 1.1499999761581421f * smooth_step_0(0.30000001192092896f, 0.72000002861022949f, _S25) * (0.55000001192092896f + 0.89999997615814209f * q_2.y);
        var _S26 : f32 = _Texture_sample_1(_S15, s_rep0_0, vec2<f32>(_S17 * 3.0f - _S18 * 0.0010999999940395355f * dir_0 + k_1 * 0.52999997138977051f, 0.87000000476837158f - k_1 * 0.31000000238418579f + _S18 * 0.00060000002849847078f), _S21).x;
        var _S27 : f32;
        if(_S20)
        {
            _S27 = -0.05000000074505806f;
        }
        else
        {
            _S27 = 0.019999999552965164f;
        }
        var tint_0 : vec3<f32> = mix(mix(vec3<f32>(0.14000000059604645f, 1.0f, 0.36000001430511475f), vec3<f32>(0.62000000476837158f, 0.30000001192092896f, 1.25f), vec3<f32>(smooth_step_0(0.10000000149011612f, 0.77999997138977051f, x_3))), vec3<f32>(1.0f, 0.25999999046325684f, 0.62000000476837158f), vec3<f32>((smooth_step_0(0.10000000149011612f, -0.059999998658895493f, x_3) * 0.75f + 0.30000001192092896f * smooth_step_0(1.6000000238418579f, 3.4000000953674316f, x_3))));
        var _S28 : f32 = smooth_step_0(-0.10000000149011612f, 0.059999998658895493f, x_3) * exp(- max(x_3, 0.0f) * mix(1.75f, 0.94999998807907104f, _S25)) * ray_0 * smooth_step_0(0.30000001192092896f, 0.56000000238418579f, _S26 + _S27);
        var _S29 : f32;
        if(_S20)
        {
            _S29 = 0.55000001192092896f;
        }
        else
        {
            _S29 = 1.0f;
        }
        c_1 = c_1 + tint_0 * vec3<f32>((_S28 * _S29));
        i_0 = i_0 + i32(1);
    }
    return c_1 * vec3<f32>(f_0.air_0.w) * vec3<f32>(smooth_step_0(0.029999999329447746f, 0.15999999642372131f, h_0));
}

fn fog_color_0( _S30 : vec3<f32>) -> vec3<f32>
{
    var _S31 : f32 = max(dot(_S30, f_0.sun_dir_0.xyz), 0.0f);
    return mix(f_0.fog_0.xyz, f_0.fog_sun_0.xyz, vec3<f32>((_S31 * _S31 * _S31 * _S31 * mix(_S31, 1.0f, smooth_step_0(0.44999998807907104f, 0.89999997615814209f, f_0.misc_0.x)))));
}

fn cloud_sea_0( _S32 : texture_2d<f32>,  _S33 : vec3<f32>,  _S34 : f32) -> vec4<f32>
{
    var h_1 : f32 = f_0.eye_0.y - s_0.clouds_0.x;
    var _S35 : bool;
    if(((s_0.clouds_0.y) < 0.0040000001899898052f))
    {
        _S35 = true;
    }
    else
    {
        _S35 = (h_1 < 5.0f);
    }
    if(_S35)
    {
        _S35 = true;
    }
    else
    {
        _S35 = ((_S33.y) > -9.9999997473787516e-05f);
    }
    if(_S35)
    {
        return vec4<f32>(0.0f);
    }
    var dn_0 : f32 = - _S33.y;
    var tc_0 : f32 = h_1 / dn_0;
    if((tc_0 > _S34))
    {
        _S35 = true;
    }
    else
    {
        _S35 = (tc_0 > 60000.0f);
    }
    if(_S35)
    {
        return vec4<f32>(0.0f);
    }
    var drift_1 : vec2<f32> = vec2<f32>(f_0.eye_0.w) * vec2<f32>(5.999999848427251e-05f, 3.9999998989515007e-05f);
    var amp_0 : f32 = s_0.clouds_0.z * saturate(dn_0 * 7.0f);
    var pix_0 : f32 = f_0.up_0.w * 2.0f * f_0.viewport_0.w * inverseSqrt(max(dn_0, 0.012000000104308128f));
    var _S36 : vec2<f32> = _S33.xz;
    var _S37 : f32 = max((h_1 + amp_0 * (1.0f - cloud_top_0(_S32, f_0.eye_0.xz + _S36 * vec2<f32>(tc_0), drift_1, tc_0 * pix_0, false).x)) / dn_0, 1.0f);
    var p_6 : vec2<f32> = f_0.eye_0.xz + _S36 * vec2<f32>(_S37);
    var m_1 : vec2<f32> = cloud_top_0(_S32, p_6, drift_1, _S37 * pix_0, true);
    var n_0 : f32 = m_1.y;
    var _S38 : f32 = max((h_1 + amp_0 * (1.0f - n_0)) / dn_0, 1.0f);
    var a_2 : f32 = (1.0f - exp(- max((_S34 - _S38) * dn_0, 0.0f) / s_0.clouds_0.w)) * s_0.clouds_0.y;
    var _S39 : f32 = max(dot(_S33, f_0.sun_dir_0.xyz), 0.0f);
    return vec4<f32>(mix((f_0.mid_0.xyz * vec3<f32>(0.46000000834465027f) + f_0.zenith_0.xyz * vec3<f32>(0.51999998092651367f)) * vec3<f32>((0.69999998807907104f + 0.41999998688697815f * n_0)) + f_0.sun_color_0.xyz * vec3<f32>(smooth_step_0(-0.0099999997764825821f, 0.059999998658895493f, f_0.sun_dir_0.w)) * vec3<f32>((smooth_step_0(-0.15999999642372131f, 0.20000000298023224f, m_1.x - cloud_top_0(_S32, p_6 + normalize(f_0.sun_dir_0.xz) * vec2<f32>(130.0f), drift_1, _S38 * pix_0, false).x) * (0.55000001192092896f + 0.44999998807907104f * n_0) * (0.05000000074505806f + 0.059999998658895493f * _S39) + 0.085000000894069672f * pow(_S39, 9.0f) * (0.5f + 0.5f * n_0))), mix(fog_color_0(_S33), sky_base_0(vec3<f32>(_S33.x, 0.0f, _S33.z)), vec3<f32>(mix(0.55000001192092896f, 1.0f, smooth_step_0(9000.0f, 32000.0f, _S38)))), vec3<f32>((1.0f - exp(- f_0.fog_0.w * _S38 * 0.80000001192092896f - _S38 * _S38 / 3.2e+08f)))) * vec3<f32>(a_2), a_2);
}

fn motion_px_0( _S40 : vec4<f32>,  _S41 : vec4<f32>) -> vec2<f32>
{
    return (_S41.xy / vec2<f32>(_S41.w) - _S40.xy / vec2<f32>(_S40.w)) * vec2<f32>(0.5f, -0.5f) * f_0.viewport_0.xy;
}

@fragment
fn sky_fs(@builtin(position) pos_1 : vec4<f32>) -> SkyOut_0
{
    var _S42 : vec2<f32> = pos_1.xy;
    var _S43 : vec3<f32> = view_ray_0(_S42);
    var _S44 : f32 = _S43.y;
    var _S45 : f32 = max(_S44, 0.0f);
    var _S46 : f32 = max(dot(_S43, normalize(vec3<f32>(f_0.sun_dir_0.x, max(f_0.sun_dir_0.y, 0.0f), f_0.sun_dir_0.z))), 0.0f);
    var uv_0 : vec2<f32> = _S43.xz / vec2<f32>((_S45 + 0.10000000149011612f)) + vec2<f32>(f_0.eye_0.w) * vec2<f32>(0.0015999999595806003f, 0.00089999998454004526f);
    var _S47 : vec2<f32> = vec2<f32>(16.0f);
    var _S48 : Bias_0 = bias_0(-0.5f);
    var n_1 : f32 = _Texture_sample_0(noise_0, s_rep_0, (uv_0 * vec2<f32>(0.55000001192092896f, 1.5f) + vec2<f32>(3.0f, 1.7000000476837158f)) / _S47, _S48).x;
    var cd_0 : f32 = smooth_step_0(0.46000000834465027f, 0.80000001192092896f, n_1 + 0.34999999403953552f * (_Texture_sample_0(noise_0, s_rep_0, (uv_0 * vec2<f32>(2.2999999523162842f) + vec2<f32>((n_1 * 1.5f))) / _S47, _S48).y - 0.5f)) * smooth_step_0(0.014999999664723873f, 0.11999999731779099f, _S45) * mix(0.85000002384185791f, 0.55000001192092896f, smooth_step_0(0.44999998807907104f, 0.89999997615814209f, f_0.misc_0.x));
    var c_2 : vec3<f32> = mix(sky_base_0(_S43), mix(f_0.cloud_dark_0.xyz, f_0.cloud_lit_0.xyz, vec3<f32>((_S46 * _S46 * _S46))), vec3<f32>((cd_0 * 0.75f)));
    var c_3 : vec3<f32>;
    if(((f_0.misc_0.y) > 0.0099999997764825821f))
    {
        var _S49 : f32 = asin(_S44);
        var a_3 : vec2<f32> = vec2<f32>(atan2(_S43.x, _S43.z), _S49);
        a_3[i32(0)] = a_3[i32(0)] * max(cos(_S49), 0.20000000298023224f);
        var _S50 : vec3<f32> = vec3<f32>(0.0f);
        var i_1 : i32 = i32(0);
        c_3 = _S50;
        loop
        {
            if((i_1 < i32(2)))
            {
            }
            else
            {
                break;
            }
            var _S51 : vec2<f32> = a_3;
            var _S52 : bool = i_1 == i32(0);
            var _S53 : f32;
            if(_S52)
            {
                _S53 = 95.0f;
            }
            else
            {
                _S53 = 210.0f;
            }
            var g_0 : vec2<f32> = _S51 * vec2<f32>(_S53) + vec2<f32>((f32(i_1) * 37.0f)) + vec2<f32>(500.0f);
            var h_2 : vec4<f32> = hash24_0(g_0);
            var _S54 : vec2<f32> = vec2<f32>(0.5f);
            var d_1 : vec2<f32> = fract(g_0) - _S54 - (h_2.yz - _S54) * vec2<f32>(0.60000002384185791f);
            var _S55 : f32 = f_0.up_0.w * 2.0f * f_0.viewport_0.w;
            var _S56 : f32;
            if(_S52)
            {
                _S56 = 95.0f;
            }
            else
            {
                _S56 = 210.0f;
            }
            var px_2 : f32 = _S55 * _S56;
            var _S57 : f32;
            if(_S52)
            {
                _S57 = 0.048000000417232513f;
            }
            else
            {
                _S57 = 0.090000003576278687f;
            }
            var _S58 : f32 = max(_S57, px_2 * 0.72000002861022949f);
            var _S59 : f32 = h_2.y;
            var tw_0 : f32 = 0.81999999284744263f + 0.18000000715255737f * sin(f_0.eye_0.w * (1.5f + 2.0f * _S59) + h_2.z * 40.0f);
            var _S60 : f32;
            if(_S52)
            {
                _S60 = 0.96799999475479126f;
            }
            else
            {
                _S60 = 0.94999998807907104f;
            }
            var _S61 : f32 = h_2.w;
            var _S62 : f32 = step(_S60, h_2.x) * exp(- dot(d_1, d_1) / (_S58 * _S58)) * sq_0(_S61 * _S61);
            var _S63 : f32;
            if(_S52)
            {
                _S63 = 2.4000000953674316f;
            }
            else
            {
                _S63 = 1.2999999523162842f;
            }
            var st_0 : vec3<f32> = c_3 + vec3<f32>((_S62 * _S63 * tw_0)) * mix(vec3<f32>(1.0f, 0.86000001430511475f, 0.69999998807907104f), vec3<f32>(0.80000001192092896f, 0.89999997615814209f, 1.0f), vec3<f32>(_S59));
            i_1 = i_1 + i32(1);
            c_3 = st_0;
        }
        c_3 = c_2 + c_3 * vec3<f32>((1.0f - cd_0)) * vec3<f32>(smooth_step_0(0.039999999105930328f, 0.30000001192092896f, _S45)) * vec3<f32>(f_0.misc_0.y);
    }
    else
    {
        c_3 = c_2;
    }
    if(NIGHT_0)
    {
        var open_0 : f32 = 1.0f - cd_0 * 0.69999998807907104f;
        var c_4 : vec3<f32> = c_3 + moon_0(noise_0, _S43, open_0 * smooth_step_0(1.0f, 1.5f, f_0.misc_0.x) * f_0.misc_0.y);
        if(((f_0.air_0.w) > 0.0f))
        {
            c_3 = c_4 + aurora_0(noise_0, _S43) * vec3<f32>(open_0) * vec3<f32>(0.27000001072883606f);
        }
        else
        {
            c_3 = c_4;
        }
    }
    var _S64 : vec4<f32> = cloud_sea_0(noise_0, _S43, 1.0e+06f);
    var c_5 : vec3<f32> = (c_3 + vec3<f32>(smooth_step_0(0.99984997510910034f, 0.99989998340606689f, dot(_S43, f_0.sun_dir_0.xyz))) * vec3<f32>(26.0f, 13.0f, 4.8000001907348633f) * vec3<f32>((1.0f - cd_0 * 0.80000001192092896f)) * vec3<f32>(saturate(f_0.sun_color_0.x * 0.20000000298023224f))) * vec3<f32>((1.0f - _S64.w)) + _S64.xyz;
    if(VOLUME_0)
    {
        var v_5 : vec4<f32> = _Texture_sample_2(vol_0, s_cl0_0, vec3<f32>(_S42 * f_0.viewport_0.zw, 1.0f));
        c_3 = c_5 * vec3<f32>(v_5.w) + v_5.xyz;
    }
    else
    {
        c_3 = c_5;
    }
    var w_1 : vec4<f32> = vec4<f32>(_S43, 0.0f);
    var o_2 : SkyOut_0;
    o_2.color_1 = vec4<f32>(max(c_3 * (vec3<f32>(1.0f) + vec3<f32>((blue_0(bn_0, _S42, f_0.jitter_0.z) - 0.5f)) * vec3<f32>(0.016000000759959221f, 0.016000000759959221f, 0.032000001519918442f)), vec3<f32>(0.0f)), 1.0f);
    o_2.motion_0 = motion_px_0(x2A_0(mat4x4<f32>(f_0.view_proj_nj_0.data_0[i32(0)][i32(0)], f_0.view_proj_nj_0.data_0[i32(0)][i32(1)], f_0.view_proj_nj_0.data_0[i32(0)][i32(2)], f_0.view_proj_nj_0.data_0[i32(0)][i32(3)], f_0.view_proj_nj_0.data_0[i32(1)][i32(0)], f_0.view_proj_nj_0.data_0[i32(1)][i32(1)], f_0.view_proj_nj_0.data_0[i32(1)][i32(2)], f_0.view_proj_nj_0.data_0[i32(1)][i32(3)], f_0.view_proj_nj_0.data_0[i32(2)][i32(0)], f_0.view_proj_nj_0.data_0[i32(2)][i32(1)], f_0.view_proj_nj_0.data_0[i32(2)][i32(2)], f_0.view_proj_nj_0.data_0[i32(2)][i32(3)], f_0.view_proj_nj_0.data_0[i32(3)][i32(0)], f_0.view_proj_nj_0.data_0[i32(3)][i32(1)], f_0.view_proj_nj_0.data_0[i32(3)][i32(2)], f_0.view_proj_nj_0.data_0[i32(3)][i32(3)]), w_1), x2A_0(mat4x4<f32>(f_0.prev_view_proj_nj_0.data_0[i32(0)][i32(0)], f_0.prev_view_proj_nj_0.data_0[i32(0)][i32(1)], f_0.prev_view_proj_nj_0.data_0[i32(0)][i32(2)], f_0.prev_view_proj_nj_0.data_0[i32(0)][i32(3)], f_0.prev_view_proj_nj_0.data_0[i32(1)][i32(0)], f_0.prev_view_proj_nj_0.data_0[i32(1)][i32(1)], f_0.prev_view_proj_nj_0.data_0[i32(1)][i32(2)], f_0.prev_view_proj_nj_0.data_0[i32(1)][i32(3)], f_0.prev_view_proj_nj_0.data_0[i32(2)][i32(0)], f_0.prev_view_proj_nj_0.data_0[i32(2)][i32(1)], f_0.prev_view_proj_nj_0.data_0[i32(2)][i32(2)], f_0.prev_view_proj_nj_0.data_0[i32(2)][i32(3)], f_0.prev_view_proj_nj_0.data_0[i32(3)][i32(0)], f_0.prev_view_proj_nj_0.data_0[i32(3)][i32(1)], f_0.prev_view_proj_nj_0.data_0[i32(3)][i32(2)], f_0.prev_view_proj_nj_0.data_0[i32(3)][i32(3)]), w_1));
    return o_2;
}

