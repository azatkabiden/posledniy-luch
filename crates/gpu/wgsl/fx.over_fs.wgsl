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
struct AvU_std140_0
{
    @align(16) front_0 : vec4<f32>,
    @align(16) dir_0 : vec4<f32>,
    @align(16) size_0 : vec4<f32>,
    @align(16) view_0 : vec4<f32>,
    @align(16) clock_0 : vec4<f32>,
    @align(16) more_0 : vec4<f32>,
    @align(16) crack_0 : vec4<f32>,
    @align(16) slab_0 : vec4<f32>,
    @align(16) rock_0 : vec4<f32>,
};

@binding(66) @group(0) var<uniform> a_0 : AvU_std140_0;
@binding(85) @group(0) var K_0 : texture_2d<f32>;

@binding(4) @group(1) var s_cl0_0 : sampler;

@binding(83) @group(0) var C_0 : texture_2d<f32>;

@binding(84) @group(0) var D_0 : texture_2d<f32>;

struct FxU_std140_0
{
    @align(16) hmap_0 : vec4<f32>,
    @align(16) hsize_0 : vec4<i32>,
    @align(16) horizon_1 : vec4<f32>,
    @align(16) grid_prev_0 : vec4<f32>,
    @align(16) grid_cur_0 : vec4<f32>,
    @align(16) wind_1 : vec4<f32>,
    @align(16) drift_0 : vec4<f32>,
    @align(16) drift_prev_0 : vec4<f32>,
    @align(16) ground_0 : vec4<f32>,
    @align(16) board0_0 : vec4<f32>,
    @align(16) board1_0 : vec4<f32>,
};

@binding(67) @group(0) var<uniform> u_0 : FxU_std140_0;
@binding(82) @group(0) var N_0 : texture_2d<f32>;

@binding(8) @group(1) var s_rep_mip_0 : sampler;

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
    var f_1 : vec2<f32> = fract(p_1);
    var f_2 : vec2<f32> = f_1 * f_1 * (vec2<f32>(3.0f) - vec2<f32>(2.0f) * f_1);
    var _S4 : f32 = f_2.x;
    return mix(mix(hash21_0(i_0), hash21_0(i_0 + vec2<f32>(1.0f, 0.0f)), _S4), mix(hash21_0(i_0 + vec2<f32>(0.0f, 1.0f)), hash21_0(i_0 + vec2<f32>(1.0f, 1.0f)), _S4), f_2.y);
}

fn av_noise_0( p_2 : vec2<f32>) -> f32
{
    return noise2_0(p_2) * 0.64999997615814209f + noise2_0(p_2 * vec2<f32>(2.2999999523162842f) + vec2<f32>(7.0f)) * 0.34999999403953552f;
}

fn smooth_step_0( a_1 : f32,  b_0 : f32,  x_1 : f32) -> f32
{
    var t_0 : f32 = saturate((x_1 - a_1) / (b_0 - a_1));
    return t_0 * t_0 * (3.0f - 2.0f * t_0);
}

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

fn _Texture_sample_0( this_2 : texture_2d<f32>,  s_0 : sampler,  p_3 : vec2<f32>) -> vec4<f32>
{
    return (textureSample((this_2), (s_0), (p_3)));
}

fn x2A_0( m_0 : mat4x4<f32>,  v_0 : vec4<f32>) -> vec4<f32>
{
    return (((m_0) * (v_0)));
}

struct Out_0
{
    @location(0) color_1 : vec4<f32>,
    @location(1) motion_0 : vec4<f32>,
};

struct pixelInput_0
{
    @location(0) ndc_0 : vec2<f32>,
};

struct Geo_0
{
     ld_0 : f32,
};

fn av_arm_0( _S5 : f32) -> f32
{
    var s_1 : f32 = abs(_S5);
    if(((a_0.more_0.x) < 0.0099999997764825821f))
    {
        return 0.0f;
    }
    var _S6 : f32;
    if((_S5 > 0.0f))
    {
        _S6 = 3.0f;
    }
    else
    {
        _S6 = 17.0f;
    }
    return a_0.more_0.x * smooth_step_0(0.30000001192092896f, 0.5f, s_1) * (1.0f - smooth_step_0(0.62000000476837158f, 0.98000001907348633f, s_1)) * (24.0f + 26.0f * av_noise_0(vec2<f32>(_S6, a_0.clock_0.y * 0.55000001192092896f)));
}

fn cloud_ambient_0() -> vec3<f32>
{
    return f_0.amb_up_0.xyz + f_0.amb_down_0.xyz * vec3<f32>(0.44999998807907104f) + f_0.horizon_0.xyz * vec3<f32>(0.059999998658895493f);
}

fn motion_px_0( _S7 : vec4<f32>,  _S8 : vec3<f32>) -> vec2<f32>
{
    var q_0 : vec4<f32> = x2A_0(mat4x4<f32>(f_0.prev_view_proj_nj_0.data_0[i32(0)][i32(0)], f_0.prev_view_proj_nj_0.data_0[i32(0)][i32(1)], f_0.prev_view_proj_nj_0.data_0[i32(0)][i32(2)], f_0.prev_view_proj_nj_0.data_0[i32(0)][i32(3)], f_0.prev_view_proj_nj_0.data_0[i32(1)][i32(0)], f_0.prev_view_proj_nj_0.data_0[i32(1)][i32(1)], f_0.prev_view_proj_nj_0.data_0[i32(1)][i32(2)], f_0.prev_view_proj_nj_0.data_0[i32(1)][i32(3)], f_0.prev_view_proj_nj_0.data_0[i32(2)][i32(0)], f_0.prev_view_proj_nj_0.data_0[i32(2)][i32(1)], f_0.prev_view_proj_nj_0.data_0[i32(2)][i32(2)], f_0.prev_view_proj_nj_0.data_0[i32(2)][i32(3)], f_0.prev_view_proj_nj_0.data_0[i32(3)][i32(0)], f_0.prev_view_proj_nj_0.data_0[i32(3)][i32(1)], f_0.prev_view_proj_nj_0.data_0[i32(3)][i32(2)], f_0.prev_view_proj_nj_0.data_0[i32(3)][i32(3)]), vec4<f32>(_S8, 1.0f));
    var _S9 : f32 = q_0.w;
    if((_S9 < 0.05000000074505806f))
    {
        return vec2<f32>(0.0f);
    }
    return clamp((q_0.xy / vec2<f32>(_S9) - _S7.xy / vec2<f32>(_S7.w)) * vec2<f32>(0.5f, -0.5f) * f_0.viewport_0.xy, vec2<f32>(-400.0f), vec2<f32>(400.0f));
}

fn glow_color_0() -> vec3<f32>
{
    return f_0.horizon_0.xyz * vec3<f32>(0.62000000476837158f) + f_0.glow_0.xyz * vec3<f32>(0.55000001192092896f) + f_0.sun_color_0.xyz * vec3<f32>(0.15999999642372131f);
}

@fragment
fn over_fs( _S10 : pixelInput_0, @builtin(position) pos_1 : vec4<f32>) -> Out_0
{
    var g_0 : Geo_0;
    var _S11 : vec3<i32> = vec3<i32>(vec2<i32>(pos_1.xy), i32(0));
    g_0.ld_0 = (textureLoad((fetch2_0), ((_S11)).xy, ((_S11)).z)).x;
    var _S12 : vec2<f32> = vec2<f32>(0.5f);
    var uv_0 : vec2<f32> = _S10.ndc_0 * vec2<f32>(0.5f, -0.5f) + _S12;
    var _S13 : f32 = _S10.ndc_0.y;
    var ray_0 : vec3<f32> = f_0.fwd_0.xyz + f_0.right_0.xyz * vec3<f32>(_S10.ndc_0.x) * vec3<f32>(f_0.right_0.w) + f_0.up_0.xyz * vec3<f32>(_S13) * vec3<f32>(f_0.up_0.w);
    var o_0 : Out_0;
    var _S14 : vec4<f32> = vec4<f32>(0.0f);
    o_0.color_1 = _S14;
    o_0.motion_0 = _S14;
    var _S15 : bool;
    if(((a_0.clock_0.z) > 0.0f))
    {
        _S15 = ((g_0.ld_0) > 0.0f);
    }
    else
    {
        _S15 = false;
    }
    if(_S15)
    {
        _S15 = ((g_0.ld_0) < 260.0f);
    }
    else
    {
        _S15 = false;
    }
    if(_S15)
    {
        var p_4 : vec3<f32> = f_0.eye_0.xyz + ray_0 * vec3<f32>(g_0.ld_0);
        var fw_0 : vec3<f32> = normalize(vec3<f32>(a_0.dir_0.x, 0.0f, a_0.dir_0.z));
        var q_1 : vec3<f32> = p_4 - a_0.front_0.xyz;
        var along_0 : f32 = dot(q_1, fw_0);
        var lat_0 : f32 = dot(q_1, vec3<f32>(fw_0.z, 0.0f, - fw_0.x)) / a_0.size_0.x;
        var _S16 : f32 = p_4.y;
        var sh_0 : f32 = a_0.more_0.z * smooth_step_0(26.0f, 2.0f, along_0 - av_arm_0(lat_0) * 0.80000001192092896f - (av_noise_0(vec2<f32>(lat_0 * 3.0999999046325684f + a_0.clock_0.x * 0.012000000104308128f, a_0.clock_0.y * 0.25f)) - 0.5f) * 14.0f) * (1.0f - smooth_step_0(0.75f, 1.1499999761581421f, abs(lat_0))) * smooth_step_0(-40.0f, -20.0f, along_0) * saturate(1.0f - (_S16 - a_0.front_0.y - a_0.size_0.y) * 0.20000000298023224f);
        o_0.color_1 = vec4<f32>((f_0.zenith_0.xyz * vec3<f32>(0.89999997615814209f) + cloud_ambient_0() * vec3<f32>(0.10000000149011612f, 0.12999999523162842f, 0.20000000298023224f)) * vec3<f32>(sh_0), sh_0);
        if(((a_0.crack_0.w) > 0.0099999997764825821f))
        {
            var d_0 : vec2<f32> = a_0.slab_0.xy;
            var _S17 : vec2<f32> = p_4.xz;
            var r_0 : vec2<f32> = _S17 - a_0.crack_0.xz;
            var x_2 : f32 = dot(r_0, vec2<f32>(d_0.y, - d_0.x));
            var ran_0 : f32 = a_0.slab_0.w;
            var W_0 : f32 = a_0.slab_0.z * a_0.more_0.w;
            var px_0 : f32 = g_0.ld_0 * f_0.up_0.w * 2.0f / f_0.viewport_0.y;
            var v_1 : f32 = dot(r_0, d_0) - (x_2 * x_2 / (a_0.slab_0.z * 2.5999999046325684f) + (noise2_0(vec2<f32>(x_2 * 0.14000000059604645f, 3.0f)) - 0.5f) * 5.0f + (noise2_0(vec2<f32>(x_2 * 0.60000002384185791f, 9.0f)) - 0.5f) * 2.5999999046325684f);
            var _S18 : f32 = abs(x_2);
            var in_v_0 : f32 = 1.0f - smooth_step_0(W_0 * 0.89999997615814209f, W_0, _S18 + (noise2_0(vec2<f32>(v_1 * 0.25f, 5.0f)) - 0.5f) * 5.0f);
            var open_0 : f32 = max(0.80000001192092896f + 1.7999999523162842f * a_0.more_0.w + 0.2199999988079071f * min(ran_0, 10.0f), px_0 * 3.4000000953674316f) * smooth_step_0(0.0f, 0.25f, 1.0f - _S18 / max(W_0, 0.10000000149011612f)) * (0.64999997615814209f + 0.69999998807907104f * noise2_0(vec2<f32>(x_2 * 0.5f, 21.0f)));
            var line_0 : f32 = in_v_0 * smooth_step_0(- px_0, 0.0f, v_1) * (1.0f - smooth_step_0(open_0, open_0 + px_0, v_1));
            var _S19 : f32 = ran_0 + open_0;
            var bed_0 : f32 = in_v_0 * step(0.0f, v_1) * (1.0f - smooth_step_0(_S19 - 1.0f, _S19, v_1)) * (0.34000000357627869f + 0.2199999988079071f * noise2_0(vec2<f32>(x_2 * 0.89999997615814209f, v_1 * 0.070000000298023224f)));
            var t_1 : f32 = v_1 - ran_0 - open_0;
            var L_0 : f32 = 9.0f + 24.0f * smooth_step_0(0.10000000149011612f, 2.2000000476837158f, a_0.clock_0.y);
            var _S20 : vec2<f32> = vec2<f32>(x_2 * 0.17000000178813934f, t_1 * 0.20999999344348907f) + vec2<f32>(((noise2_0(vec2<f32>(x_2, t_1) * vec2<f32>(0.11999999731779099f)) - 0.5f) * 1.3999999761581421f));
            var b_1 : vec2<f32> = _S20;
            b_1[i32(0)] = b_1[i32(0)] + 0.5f * ((((abs(floor(_S20.y)))) % ((2.0f))));
            var q2_0 : vec2<f32> = abs(fract(b_1) - _S12);
            var _S21 : f32 = max(px_0 * 1.8999999761581421f, 0.34999999403953552f + 0.05000000074505806f * min(ran_0, 14.0f));
            var k_0 : f32 = a_0.crack_0.w * saturate(1.0f - abs(_S16 - a_0.crack_0.y) / 90.0f) * (1.0f - 0.85000002384185791f * smooth_step_0(0.34999999403953552f, 0.64999997615814209f, _Texture_sample_0(K_0, s_cl0_0, ((_S17 - a_0.rock_0.xy) * vec2<f32>(a_0.rock_0.z) + _S12) / vec2<f32>(f32(_Texture_get_width_0(K_0)), f32(_Texture_get_height_0(K_0)))).x)) * max(line_0 * 0.89999997615814209f, max(bed_0, in_v_0 * step(0.0f, t_1) * (1.0f - smooth_step_0(L_0 * 0.55000001192092896f, L_0, t_1)) * max(max(smooth_step_0(0.5f - _S21 * 0.17000000178813934f - 0.029999999329447746f, 0.5f, q2_0.x), smooth_step_0(0.5f - _S21 * 0.20999999344348907f - 0.029999999329447746f, 0.5f, q2_0.y)) * 0.89999997615814209f, hash21_0(floor(b_1)) * smooth_step_0(0.0f, 6.0f, ran_0) * 0.41999998688697815f) * smooth_step_0(0.10000000149011612f, 0.89999997615814209f, a_0.clock_0.y)));
            var m_1 : vec4<f32> = vec4<f32>(mix(f_0.zenith_0.xyz * vec3<f32>(0.55000001192092896f) + f_0.amb_up_0.xyz * vec3<f32>(0.10000000149011612f), f_0.zenith_0.xyz * vec3<f32>(0.41999998688697815f), vec3<f32>(line_0)) * vec3<f32>(k_0), k_0);
            o_0.color_1 = m_1 + o_0.color_1 * vec4<f32>((1.0f - m_1.w));
        }
    }
    var c_0 : vec4<f32> = _Texture_sample_0(C_0, s_cl0_0, uv_0 * a_0.view_0.zw);
    if(((a_0.clock_0.z) > 0.0f))
    {
        _S15 = ((c_0.w) > 0.0040000001899898052f);
    }
    else
    {
        _S15 = false;
    }
    if(_S15)
    {
        var z_0 : f32 = _Texture_sample_0(D_0, s_cl0_0, uv_0 * a_0.view_0.zw).x / c_0.w;
        var k_1 : f32;
        if(((g_0.ld_0) > 0.0f))
        {
            k_1 = saturate((g_0.ld_0 - z_0) / (1.6000000238418579f + 0.20000000298023224f * z_0) + 0.89999997615814209f);
        }
        else
        {
            k_1 = 1.0f;
        }
        var c_1 : vec4<f32> = c_0 * vec4<f32>(max(k_1, smooth_step_0(0.44999998807907104f, 0.89999997615814209f, a_0.rock_0.w) * smooth_step_0(9.0f, 20.0f, g_0.ld_0)));
        var p_5 : vec3<f32> = f_0.eye_0.xyz + ray_0 * vec3<f32>(z_0);
        var _S22 : vec2<f32> = motion_px_0(x2A_0(mat4x4<f32>(f_0.view_proj_nj_0.data_0[i32(0)][i32(0)], f_0.view_proj_nj_0.data_0[i32(0)][i32(1)], f_0.view_proj_nj_0.data_0[i32(0)][i32(2)], f_0.view_proj_nj_0.data_0[i32(0)][i32(3)], f_0.view_proj_nj_0.data_0[i32(1)][i32(0)], f_0.view_proj_nj_0.data_0[i32(1)][i32(1)], f_0.view_proj_nj_0.data_0[i32(1)][i32(2)], f_0.view_proj_nj_0.data_0[i32(1)][i32(3)], f_0.view_proj_nj_0.data_0[i32(2)][i32(0)], f_0.view_proj_nj_0.data_0[i32(2)][i32(1)], f_0.view_proj_nj_0.data_0[i32(2)][i32(2)], f_0.view_proj_nj_0.data_0[i32(2)][i32(3)], f_0.view_proj_nj_0.data_0[i32(3)][i32(0)], f_0.view_proj_nj_0.data_0[i32(3)][i32(1)], f_0.view_proj_nj_0.data_0[i32(3)][i32(2)], f_0.view_proj_nj_0.data_0[i32(3)][i32(3)]), vec4<f32>(p_5, 1.0f)), p_5 - a_0.dir_0.xyz * vec3<f32>(a_0.dir_0.w) * vec3<f32>(0.55000001192092896f) * vec3<f32>(u_0.drift_prev_0.w));
        var _S23 : f32 = c_1.w;
        o_0.color_1 = c_1 + o_0.color_1 * vec4<f32>((1.0f - _S23));
        o_0.motion_0 = vec4<f32>(_S22 * vec2<f32>(_S23), 0.0f, _S23);
    }
    var w_2 : f32 = a_0.view_0.y;
    if((w_2 > 0.0040000001899898052f))
    {
        var _S24 : vec2<f32> = _S10.ndc_0 * vec2<f32>(0.85000002384185791f, 1.0f);
        var r2_0 : f32 = dot(_S24, _S24);
        var q_2 : vec2<f32> = _S10.ndc_0 * vec2<f32>(1.6000000238418579f, 1.0f) / vec2<f32>((1.0f + 0.34999999403953552f * r2_0));
        var t_2 : f32 = u_0.wind_1.w;
        var n_0 : f32 = _Texture_sample_0(N_0, s_rep_mip_0, q_2 * vec2<f32>(0.15999999642372131f) + vec2<f32>(t_2 * 0.2199999988079071f, t_2 * 0.05000000074505806f)).y * 0.60000002384185791f + _Texture_sample_0(N_0, s_rep_mip_0, q_2 * vec2<f32>(0.37000000476837158f) - vec2<f32>(t_2 * 0.55000001192092896f, - t_2 * 0.11999999731779099f)).z * 0.60000002384185791f;
        var _S25 : f32 = 0.5f * n_0;
        var _S26 : f32 = min(saturate(w_2 * (0.10000000149011612f + 0.75f * r2_0) * (0.44999998807907104f + 1.1000000238418579f * n_0) + smooth_step_0(0.55000001192092896f, 1.0f, a_0.clock_0.w) * 1.2000000476837158f + a_0.clock_0.w * (0.34999999403953552f + _S25)), 0.98500001430511475f);
        var s_2 : vec4<f32> = vec4<f32>((cloud_ambient_0() * vec3<f32>((1.1499999761581421f + _S25)) + glow_color_0() * vec3<f32>((0.11999999731779099f + 0.25f * n_0 * saturate(_S13 * 0.5f + 0.5f)))) * vec3<f32>(_S26), _S26);
        var _S27 : f32 = s_2.w;
        o_0.color_1 = s_2 + o_0.color_1 * vec4<f32>((1.0f - _S27));
        o_0.motion_0 = o_0.motion_0 * vec4<f32>((1.0f - _S27 * 0.7001953125f));
    }
    if(((o_0.color_1.w) < 0.0020008087158203125f))
    {
        discard;
    }
    return o_0;
}

