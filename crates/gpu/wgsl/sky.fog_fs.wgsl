@binding(112) @group(0) var fetch0_0 : texture_2d<f32>;

@binding(114) @group(0) var fetch2_0 : texture_2d<f32>;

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
@binding(2) @group(1) var s_rep0_0 : sampler;

@binding(84) @group(0) var noise_0 : texture_2d<f32>;

@binding(100) @group(0) var bn_0 : texture_2d<f32>;

@binding(81) @group(0) var vol_0 : texture_3d<f32>;

@binding(4) @group(1) var s_cl0_0 : sampler;

fn smooth_step_0( a_0 : f32,  b_0 : f32,  x_0 : f32) -> f32
{
    var t_0 : f32 = saturate((x_0 - a_0) / (b_0 - a_0));
    return t_0 * t_0 * (3.0f - 2.0f * t_0);
}

struct Level_0
{
     v_0 : f32,
};

fn level_0( v_1 : f32) -> Level_0
{
    var l_0 : Level_0;
    l_0.v_0 = v_1;
    return l_0;
}

fn _Texture_sample_0( this_0 : texture_2d<f32>,  s_1 : sampler,  p_0 : vec2<f32>,  l_1 : Level_0) -> vec4<f32>
{
    return (textureSampleLevel((this_0), (s_1), (p_0), (l_1.v_0)));
}

fn cloud_top_0( noise_1 : texture_2d<f32>,  p_1 : vec2<f32>,  drift_0 : vec2<f32>,  px_0 : f32,  fine_0 : bool) -> vec2<f32>
{
    var big_0 : f32 = _Texture_sample_0(noise_1, s_rep0_0, p_1 / vec2<f32>(9500.0f) + drift_0, level_0(log2(max(px_0 / 18.5f, 1.0f)))).x;
    var _S1 : f32 = p_1.y;
    var _S2 : f32 = p_1.x;
    var mid_1 : f32 = 1.0f - sqrt(_Texture_sample_0(noise_1, s_rep0_0, vec2<f32>(_S1, _S2) / vec2<f32>(4300.0f) - drift_0 * vec2<f32>(1.6000000238418579f) + vec2<f32>((big_0 * 0.10000000149011612f)), level_0(log2(max(px_0 / 8.3999996185302734f, 1.0f)))).z);
    var k_0 : f32 = smooth_step_0(0.2800000011920929f, 0.72000002861022949f, big_0) * 0.5f + mid_1 * 0.62000000476837158f;
    if(!fine_0)
    {
        return vec2<f32>(saturate(k_0));
    }
    return saturate(vec2<f32>(k_0, k_0 + (1.0f - sqrt(_Texture_sample_0(noise_1, s_rep0_0, vec2<f32>(_S2 + _S1, _S1 - _S2) / vec2<f32>(1500.0f) + drift_0 * vec2<f32>(3.0f) + vec2<f32>((mid_1 * 0.079999998211860657f)), level_0(log2(max(px_0 / 2.9000000953674316f, 1.0f)))).z)) * 0.20000000298023224f - 0.10000000149011612f));
}

fn _Texture_read_0( this_1 : texture_2d<f32>,  p_2 : vec2<u32>) -> vec4<f32>
{
    var _S3 : vec3<i32> = vec3<i32>(vec2<i32>(p_2), i32(0));
    return (textureLoad((this_1), ((_S3)).xy, ((_S3)).z));
}

fn blue_0( bn_1 : texture_2d<f32>,  px_1 : vec2<f32>,  frame_0 : f32) -> f32
{
    return fract(_Texture_read_0(bn_1, (vec2<u32>(px_1) & (vec2<u32>(u32(63))))).x + ((((frame_0)) % ((128.0f)))) * 0.6180340051651001f);
}

@id(0) override VOLUME_0 : bool = false;

fn _Texture_sample_1( this_2 : texture_3d<f32>,  s_2 : sampler,  p_3 : vec3<f32>) -> vec4<f32>
{
    return (textureSampleLevel((this_2), (s_2), (p_3), (0.0f)));
}

struct pixelOutput_0
{
    @location(0) output_0 : vec4<f32>,
};

fn view_ray_0( _S4 : vec2<f32>) -> vec3<f32>
{
    var q_0 : vec2<f32> = (_S4 - f_0.jitter_0.xy) * f_0.viewport_0.zw * vec2<f32>(2.0f) - vec2<f32>(1.0f);
    return normalize(f_0.fwd_0.xyz + f_0.right_0.xyz * vec3<f32>((q_0.x * f_0.right_0.w)) - f_0.up_0.xyz * vec3<f32>((q_0.y * f_0.up_0.w)));
}

fn fog_amount_0( _S5 : vec3<f32>,  _S6 : f32) -> f32
{
    var _S7 : f32 = max(_S5.y * _S6 * 0.002099999925121665f, -1.8999999761581421f);
    var g_0 : f32;
    if(((abs(_S7)) > 0.0010000000474974513f))
    {
        g_0 = (1.0f - exp(- _S7)) / _S7;
    }
    else
    {
        g_0 = 1.0f - 0.5f * _S7;
    }
    return 1.0f - exp(- f_0.fog_0.w * _S6 * g_0);
}

fn fog_color_0( _S8 : vec3<f32>) -> vec3<f32>
{
    var _S9 : f32 = max(dot(_S8, f_0.sun_dir_0.xyz), 0.0f);
    return mix(f_0.fog_0.xyz, f_0.fog_sun_0.xyz, vec3<f32>((_S9 * _S9 * _S9 * _S9 * mix(_S9, 1.0f, smooth_step_0(0.44999998807907104f, 0.89999997615814209f, f_0.misc_0.x)))));
}

fn sky_base_0( _S10 : vec3<f32>) -> vec3<f32>
{
    var _S11 : f32 = max(_S10.y, 0.0f);
    var _S12 : f32 = max(dot(_S10, normalize(vec3<f32>(f_0.sun_dir_0.x, max(f_0.sun_dir_0.y, 0.0f), f_0.sun_dir_0.z))), 0.0f);
    var dusk_0 : f32 = smooth_step_0(0.44999998807907104f, 0.89999997615814209f, f_0.misc_0.x);
    return mix(mix(mix(mix(f_0.mid_0.xyz, f_0.mid_0.xyz * vec3<f32>(1.6000000238418579f, 1.25f, 1.1000000238418579f), vec3<f32>(dusk_0)), f_0.horizon_0.xyz, vec3<f32>(mix(0.34999999403953552f + 0.64999997615814209f * _S12 * _S12, pow(_S12, 2.5f), dusk_0))), f_0.mid_0.xyz, vec3<f32>(smooth_step_0(0.0f, mix(0.17000000178813934f, 0.20000000298023224f, dusk_0), _S11))), f_0.zenith_0.xyz, vec3<f32>(smooth_step_0(0.059999998658895493f, 0.62000000476837158f, _S11))) + f_0.glow_0.xyz * vec3<f32>(pow(_S12, mix(14.0f, 10.0f, dusk_0))) * vec3<f32>(mix(0.34000000357627869f, exp(- _S11 * 9.0f), dusk_0)) + vec3<f32>(1.5f, 0.62000000476837158f, 0.18000000715255737f) * vec3<f32>(pow(_S12, 160.0f)) * vec3<f32>(saturate(f_0.sun_color_0.x * 0.15000000596046448f));
}

fn cloud_sea_0( _S13 : texture_2d<f32>,  _S14 : vec3<f32>,  _S15 : f32) -> vec4<f32>
{
    var h_0 : f32 = f_0.eye_0.y - s_0.clouds_0.x;
    var _S16 : bool;
    if(((s_0.clouds_0.y) < 0.0040000001899898052f))
    {
        _S16 = true;
    }
    else
    {
        _S16 = (h_0 < 5.0f);
    }
    if(_S16)
    {
        _S16 = true;
    }
    else
    {
        _S16 = ((_S14.y) > -9.9999997473787516e-05f);
    }
    if(_S16)
    {
        return vec4<f32>(0.0f);
    }
    var dn_0 : f32 = - _S14.y;
    var tc_0 : f32 = h_0 / dn_0;
    if((tc_0 > _S15))
    {
        _S16 = true;
    }
    else
    {
        _S16 = (tc_0 > 60000.0f);
    }
    if(_S16)
    {
        return vec4<f32>(0.0f);
    }
    var drift_1 : vec2<f32> = vec2<f32>(f_0.eye_0.w) * vec2<f32>(5.999999848427251e-05f, 3.9999998989515007e-05f);
    var amp_0 : f32 = s_0.clouds_0.z * saturate(dn_0 * 7.0f);
    var pix_0 : f32 = f_0.up_0.w * 2.0f * f_0.viewport_0.w * inverseSqrt(max(dn_0, 0.012000000104308128f));
    var _S17 : vec2<f32> = _S14.xz;
    var _S18 : f32 = max((h_0 + amp_0 * (1.0f - cloud_top_0(_S13, f_0.eye_0.xz + _S17 * vec2<f32>(tc_0), drift_1, tc_0 * pix_0, false).x)) / dn_0, 1.0f);
    var p_4 : vec2<f32> = f_0.eye_0.xz + _S17 * vec2<f32>(_S18);
    var m_0 : vec2<f32> = cloud_top_0(_S13, p_4, drift_1, _S18 * pix_0, true);
    var n_0 : f32 = m_0.y;
    var _S19 : f32 = max((h_0 + amp_0 * (1.0f - n_0)) / dn_0, 1.0f);
    var a_1 : f32 = (1.0f - exp(- max((_S15 - _S19) * dn_0, 0.0f) / s_0.clouds_0.w)) * s_0.clouds_0.y;
    var _S20 : f32 = max(dot(_S14, f_0.sun_dir_0.xyz), 0.0f);
    return vec4<f32>(mix((f_0.mid_0.xyz * vec3<f32>(0.46000000834465027f) + f_0.zenith_0.xyz * vec3<f32>(0.51999998092651367f)) * vec3<f32>((0.69999998807907104f + 0.41999998688697815f * n_0)) + f_0.sun_color_0.xyz * vec3<f32>(smooth_step_0(-0.0099999997764825821f, 0.059999998658895493f, f_0.sun_dir_0.w)) * vec3<f32>((smooth_step_0(-0.15999999642372131f, 0.20000000298023224f, m_0.x - cloud_top_0(_S13, p_4 + normalize(f_0.sun_dir_0.xz) * vec2<f32>(130.0f), drift_1, _S19 * pix_0, false).x) * (0.55000001192092896f + 0.44999998807907104f * n_0) * (0.05000000074505806f + 0.059999998658895493f * _S20) + 0.085000000894069672f * pow(_S20, 9.0f) * (0.5f + 0.5f * n_0))), mix(fog_color_0(_S14), sky_base_0(vec3<f32>(_S14.x, 0.0f, _S14.z)), vec3<f32>(mix(0.55000001192092896f, 1.0f, smooth_step_0(9000.0f, 32000.0f, _S19)))), vec3<f32>((1.0f - exp(- f_0.fog_0.w * _S19 * 0.80000001192092896f - _S19 * _S19 / 3.2e+08f)))) * vec3<f32>(a_1), a_1);
}

fn sky_irr_0( _S21 : vec3<f32>) -> vec3<f32>
{
    var _S22 : f32 = _S21.y;
    var _S23 : f32 = _S21.z;
    var _S24 : f32 = _S21.x;
    return max(s_0.sh_0[i32(0)].xyz + s_0.sh_0[i32(1)].xyz * vec3<f32>(_S22) + s_0.sh_0[i32(2)].xyz * vec3<f32>(_S23) + s_0.sh_0[i32(3)].xyz * vec3<f32>(_S24) + s_0.sh_0[i32(4)].xyz * vec3<f32>((_S24 * _S22)) + s_0.sh_0[i32(5)].xyz * vec3<f32>((_S22 * _S23)) + s_0.sh_0[i32(6)].xyz * vec3<f32>((3.0f * _S23 * _S23 - 1.0f)) + s_0.sh_0[i32(7)].xyz * vec3<f32>((_S24 * _S23)) + s_0.sh_0[i32(8)].xyz * vec3<f32>((_S24 * _S24 - _S22 * _S22)), vec3<f32>(0.0f));
}

fn slide_dust_0( _S25 : texture_2d<f32>,  _S26 : vec3<f32>,  _S27 : f32,  _S28 : f32,  _S29 : vec3<f32>) -> vec3<f32>
{
    var dir_0 : vec3<f32> = s_0.slide_0[i32(1)].xyz;
    const _S30 : vec3<f32> = vec3<f32>(0.0f, 1.0f, 0.0f);
    var _S31 : vec3<f32> = normalize(cross(dir_0, _S30));
    var _S32 : f32 = s_0.slide_0[i32(1)].w;
    var _S33 : f32 = s_0.slide_0[i32(0)].w;
    var _S34 : f32 = min(_S27, 260.0f);
    var i_0 : i32 = i32(0);
    var od_0 : f32 = 0.0f;
    loop
    {
        if((i_0 < i32(3)))
        {
        }
        else
        {
            break;
        }
        var u_0 : f32 = (f32(i_0) + _S28) / 3.0f;
        var p_5 : vec3<f32> = f_0.eye_0.xyz + _S26 * vec3<f32>((_S34 * u_0 * u_0));
        var q_1 : vec3<f32> = p_5 - s_0.slide_0[i32(0)].xyz;
        var ahead_0 : f32 = dot(q_1, dir_0);
        var _S35 : vec2<f32> = dir_0.xz;
        var od_1 : f32 = od_0 + _S34 * (2.0f * u_0) / 3.0f * exp(- max(ahead_0, 0.0f) / 42.0f - max(q_1.y - ahead_0 * dir_0.y / max(dot(_S35, _S35), 0.05000000074505806f), 0.0f) / (_S32 * 0.69999998807907104f)) * smooth_step_0(_S33 * 1.6000000238418579f, _S33 * 0.69999998807907104f, abs(dot(q_1, _S31))) * smooth_step_0(0.15000000596046448f, 0.75f, _Texture_sample_0(_S25, s_rep0_0, p_5.xz * vec2<f32>(0.0080000003799796104f) - _S35 * vec2<f32>(f_0.eye_0.w) * vec2<f32>(0.05000000074505806f) + vec2<f32>((p_5.y * 0.0099999997764825821f)), level_0(1.0f)).x);
        i_0 = i_0 + i32(1);
        od_0 = od_1;
    }
    return mix(_S29, f_0.fog_0.xyz * vec3<f32>(0.89999997615814209f) + sky_irr_0(_S30) * vec3<f32>(0.55000001192092896f) + f_0.sun_color_0.xyz * vec3<f32>(0.05000000074505806f) * vec3<f32>((0.30000001192092896f + 2.0f * pow(max(dot(_S26, f_0.sun_dir_0.xyz), 0.0f), 6.0f))), vec3<f32>((1.0f - exp(- od_0 * 0.029999999329447746f * s_0.slide_0[i32(2)].x))));
}

@fragment
fn fog_fs(@builtin(position) pos_1 : vec4<f32>) -> pixelOutput_0
{
    var _S36 : vec2<f32> = pos_1.xy;
    var _S37 : vec3<i32> = vec3<i32>(vec2<i32>(_S36), i32(0));
    var depth_0 : f32 = (textureLoad((fetch2_0), ((_S37)).xy, ((_S37)).z)).x;
    var _S38 : vec3<f32> = view_ray_0(_S36);
    var t_1 : f32 = depth_0 / dot(_S38, f_0.fwd_0.xyz);
    var od_2 : f32 = - log(max(1.0f - fog_amount_0(_S38, t_1), 9.9999997473787516e-05f));
    var _S39 : vec4<f32> = cloud_sea_0(noise_0, _S38, t_1);
    var c_0 : vec3<f32> = mix((textureLoad((fetch0_0), ((_S37)).xy, ((_S37)).z)).xyz, fog_color_0(_S38), vec3<f32>((1.0f - exp(- (mix(od_2, min(od_2, f_0.fog_0.w * t_1 * 1.2000000476837158f), s_0.clouds_0.y) + smooth_step_0(500.0f, 2600.0f, t_1) * saturate(1.0f - (f_0.eye_0.y + _S38.y * t_1 - s_0.valley_0.x) / s_0.valley_0.y) * s_0.valley_0.z))))) * vec3<f32>((1.0f - _S39.w)) + _S39.xyz;
    var c_1 : vec3<f32>;
    if(((s_0.slide_0[i32(2)].x) > 0.0030000000260770321f))
    {
        c_1 = slide_dust_0(noise_0, _S38, t_1, blue_0(bn_0, _S36, f_0.jitter_0.z), c_0);
    }
    else
    {
        c_1 = c_0;
    }
    if(VOLUME_0)
    {
        var v_2 : vec4<f32> = _Texture_sample_1(vol_0, s_cl0_0, vec3<f32>(_S36 * f_0.viewport_0.zw, saturate(log(max(depth_0, s_0.volume_0.x) / s_0.volume_0.x) / s_0.volume_0.z)));
        c_1 = c_1 * vec3<f32>(v_2.w) + v_2.xyz;
    }
    var _S40 : pixelOutput_0 = pixelOutput_0( vec4<f32>(max(c_1 * (vec3<f32>(1.0f) + vec3<f32>((blue_0(bn_0, _S36, f_0.jitter_0.z) - 0.5f)) * vec3<f32>(0.016000000759959221f, 0.016000000759959221f, 0.032000001519918442f)), vec3<f32>(0.0f)), 1.0f) );
    return _S40;
}

