@binding(112) @group(0) var fetch0_0 : texture_2d<f32>;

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
fn pow5_0( x_0 : f32) -> f32
{
    var a_0 : f32 = x_0 * x_0;
    return a_0 * a_0 * x_0;
}

fn _Texture_sample_0( this_0 : texture_2d<f32>,  s_1 : sampler,  p_0 : vec2<f32>) -> vec4<f32>
{
    return (textureSample((this_0), (s_1), (p_0)));
}

fn smooth_step_0( a_1 : f32,  b_0 : f32,  x_1 : f32) -> f32
{
    var t_0 : f32 = saturate((x_1 - a_1) / (b_0 - a_1));
    return t_0 * t_0 * (3.0f - 2.0f * t_0);
}

fn ggx_0( nh_0 : f32,  r_0 : f32) -> f32
{
    var a_2 : f32 = r_0 * r_0;
    var a2_0 : f32 = a_2 * a_2;
    var d_0 : f32 = nh_0 * nh_0 * (a2_0 - 1.0f) + 1.0f;
    return a2_0 / (3.1415927410125732f * d_0 * d_0);
}

struct pixelOutput_0
{
    @location(0) output_0 : vec4<f32>,
};

struct pixelInput_0
{
    @location(0) w_0 : vec3<f32>,
    @location(1) n_0 : vec3<f32>,
    @location(2) albedo_0 : vec3<f32>,
    @location(3) params_0 : vec4<f32>,
    @location(4) misc_1 : vec4<f32>,
    @location(5) lamp_0 : vec4<f32>,
    @location(6) uv_0 : vec2<f32>,
    @location(7) cur_0 : vec4<f32>,
    @location(8) prev_0 : vec4<f32>,
    @location(9) fade_0 : f32,
    @location(10) load_0 : f32,
};

fn sky_irr_0( _S1 : vec3<f32>) -> vec3<f32>
{
    var _S2 : f32 = _S1.y;
    var _S3 : f32 = _S1.z;
    var _S4 : f32 = _S1.x;
    return max(s_0.sh_0[i32(0)].xyz + s_0.sh_0[i32(1)].xyz * vec3<f32>(_S2) + s_0.sh_0[i32(2)].xyz * vec3<f32>(_S3) + s_0.sh_0[i32(3)].xyz * vec3<f32>(_S4) + s_0.sh_0[i32(4)].xyz * vec3<f32>((_S4 * _S2)) + s_0.sh_0[i32(5)].xyz * vec3<f32>((_S2 * _S3)) + s_0.sh_0[i32(6)].xyz * vec3<f32>((3.0f * _S3 * _S3 - 1.0f)) + s_0.sh_0[i32(7)].xyz * vec3<f32>((_S4 * _S3)) + s_0.sh_0[i32(8)].xyz * vec3<f32>((_S4 * _S4 - _S2 * _S2)), vec3<f32>(0.0f));
}

fn sky_base_0( _S5 : vec3<f32>) -> vec3<f32>
{
    var _S6 : f32 = max(_S5.y, 0.0f);
    var _S7 : f32 = max(dot(_S5, normalize(vec3<f32>(f_0.sun_dir_0.x, max(f_0.sun_dir_0.y, 0.0f), f_0.sun_dir_0.z))), 0.0f);
    var dusk_0 : f32 = smooth_step_0(0.44999998807907104f, 0.89999997615814209f, f_0.misc_0.x);
    return mix(mix(mix(mix(f_0.mid_0.xyz, f_0.mid_0.xyz * vec3<f32>(1.6000000238418579f, 1.25f, 1.1000000238418579f), vec3<f32>(dusk_0)), f_0.horizon_0.xyz, vec3<f32>(mix(0.34999999403953552f + 0.64999997615814209f * _S7 * _S7, pow(_S7, 2.5f), dusk_0))), f_0.mid_0.xyz, vec3<f32>(smooth_step_0(0.0f, mix(0.17000000178813934f, 0.20000000298023224f, dusk_0), _S6))), f_0.zenith_0.xyz, vec3<f32>(smooth_step_0(0.059999998658895493f, 0.62000000476837158f, _S6))) + f_0.glow_0.xyz * vec3<f32>(pow(_S7, mix(14.0f, 10.0f, dusk_0))) * vec3<f32>(mix(0.34000000357627869f, exp(- _S6 * 9.0f), dusk_0)) + vec3<f32>(1.5f, 0.62000000476837158f, 0.18000000715255737f) * vec3<f32>(pow(_S7, 160.0f)) * vec3<f32>(saturate(f_0.sun_color_0.x * 0.15000000596046448f));
}

@fragment
fn glass_fs( _S8 : pixelInput_0, @builtin(position) pos_1 : vec4<f32>) -> pixelOutput_0
{
    var _S9 : vec3<i32> = vec3<i32>(vec2<i32>(pos_1.xy), i32(0));
    var under_0 : vec4<f32> = (textureLoad((fetch0_0), ((_S9)).xy, ((_S9)).z));
    var n_1 : vec3<f32> = normalize(_S8.n_0);
    var v_0 : vec3<f32> = normalize(f_0.eye_0.xyz - _S8.w_0);
    var n_2 : vec3<f32>;
    if(((dot(n_1, v_0)) < 0.0f))
    {
        n_2 = - n_1;
    }
    else
    {
        n_2 = n_1;
    }
    var _S10 : f32 = max(dot(n_2, v_0), 0.0f);
    var fr_0 : f32 = 0.039999999105930328f + 0.95999997854232788f * pow5_0(1.0f - _S10);
    var rough_0 : f32 = _S8.misc_1.x;
    var _S11 : vec3<f32> = reflect(- v_0, n_2);
    var r_1 : vec3<f32> = _S11;
    r_1[i32(1)] = abs(_S11.y);
    var _S12 : vec3<f32> = under_0.xyz;
    var frost_0 : f32 = saturate(rough_0 * 1.6000000238418579f * (0.34999999403953552f + 1.1000000238418579f * smooth_step_0(0.40000000596046448f, 0.68000000715255737f, _Texture_sample_0(noise_t_0, s_rep_0, _S8.uv_0 * vec2<f32>(0.80000001192092896f)).x)));
    var _S13 : vec3<f32> = vec3<f32>(fr_0);
    var c_0 : vec3<f32> = mix(_S12 * pow(_S8.albedo_0, vec3<f32>((1.0f / max(_S10, 0.34999999403953552f)))) * vec3<f32>((1.0f - fr_0)), vec3<f32>(0.89999997615814209f, 0.93000000715255737f, 0.97000002861022949f) * sky_irr_0(n_2), vec3<f32>((frost_0 * 0.44999998807907104f))) + sky_base_0(r_1) * _S13 * vec3<f32>((1.0f - frost_0 * 0.69999998807907104f)) + f_0.sun_color_0.xyz * vec3<f32>(_S8.misc_1.z) * vec3<f32>(min(ggx_0(max(dot(n_2, normalize(v_0 + f_0.sun_dir_0.xyz)), 0.0f), max(rough_0, 0.05000000074505806f)), 90.0f)) * _S13 * vec3<f32>(0.25f) * vec3<f32>(max(dot(n_2, f_0.sun_dir_0.xyz), 0.0f));
    var k_0 : f32;
    if(((_S8.fade_0) < 0.0f))
    {
        k_0 = 1.0f + _S8.fade_0;
    }
    else
    {
        k_0 = _S8.fade_0;
    }
    var _S14 : pixelOutput_0 = pixelOutput_0( vec4<f32>(mix(_S12, c_0, vec3<f32>(saturate(k_0))), 1.0f) );
    return _S14;
}

