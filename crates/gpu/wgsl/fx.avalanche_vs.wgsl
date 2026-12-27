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

@binding(2) @group(0) var<uniform> a_0 : AvU_std140_0;
struct FxU_std140_0
{
    @align(16) hmap_0 : vec4<f32>,
    @align(16) hsize_0 : vec4<i32>,
    @align(16) horizon_0 : vec4<f32>,
    @align(16) grid_prev_0 : vec4<f32>,
    @align(16) grid_cur_0 : vec4<f32>,
    @align(16) wind_0 : vec4<f32>,
    @align(16) drift_0 : vec4<f32>,
    @align(16) drift_prev_0 : vec4<f32>,
    @align(16) ground_0 : vec4<f32>,
    @align(16) board0_0 : vec4<f32>,
    @align(16) board1_0 : vec4<f32>,
};

@binding(3) @group(0) var<uniform> u_0 : FxU_std140_0;
@binding(17) @group(0) var hm_0 : texture_2d<f32>;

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
    @align(16) horizon_1 : vec4<f32>,
    @align(16) glow_0 : vec4<f32>,
    @align(16) cloud_lit_0 : vec4<f32>,
    @align(16) cloud_dark_0 : vec4<f32>,
    @align(16) fog_0 : vec4<f32>,
    @align(16) fog_sun_0 : vec4<f32>,
    @align(16) amb_up_0 : vec4<f32>,
    @align(16) amb_down_0 : vec4<f32>,
    @align(16) misc_0 : vec4<f32>,
    @align(16) wind_1 : vec4<f32>,
    @align(16) rider_0 : vec4<f32>,
    @align(16) shadow_0 : _Array_std140_matrixx3Cfloatx2C4x2C4x3E3_0,
    @align(16) splits_0 : vec4<f32>,
    @align(16) near_lamps_0 : _Array_std140_GpuLamp12_0,
    @align(16) air_0 : vec4<f32>,
    @align(16) beam_0 : array<vec4<f32>, i32(2)>,
};

@binding(1) @group(0) var<uniform> f_0 : Frame_std140_0;
struct AvV_0
{
    @builtin(position) pos_1 : vec4<f32>,
    @location(0) uv_0 : vec2<f32>,
    @location(1) duv_0 : vec2<f32>,
    @location(2) duv2_0 : vec2<f32>,
    @location(3) z_0 : f32,
    @location(4) amb_0 : vec4<f32>,
    @location(5) ambdn_0 : vec3<f32>,
    @location(6) sun_0 : vec3<f32>,
    @location(7) wx_0 : vec3<f32>,
    @location(8) wy_0 : vec3<f32>,
    @location(9) haze_0 : vec3<f32>,
    @location(10) fog_1 : f32,
    @location(11) erode_0 : f32,
};

fn AvV_x24init_0( pos_2 : vec4<f32>,  uv_1 : vec2<f32>,  duv_1 : vec2<f32>,  duv2_1 : vec2<f32>,  z_1 : f32,  amb_1 : vec4<f32>,  ambdn_1 : vec3<f32>,  sun_1 : vec3<f32>,  wx_1 : vec3<f32>,  wy_1 : vec3<f32>,  haze_1 : vec3<f32>,  fog_2 : f32,  erode_1 : f32) -> AvV_0
{
    var _S1 : AvV_0;
    _S1.pos_1 = pos_2;
    _S1.uv_0 = uv_1;
    _S1.duv_0 = duv_1;
    _S1.duv2_0 = duv2_1;
    _S1.z_0 = z_1;
    _S1.amb_0 = amb_1;
    _S1.ambdn_0 = ambdn_1;
    _S1.sun_0 = sun_1;
    _S1.wx_0 = wx_1;
    _S1.wy_0 = wy_1;
    _S1.haze_0 = haze_1;
    _S1.fog_1 = fog_2;
    _S1.erode_0 = erode_1;
    return _S1;
}

fn hu_0( x_0 : u32) -> u32
{
    var _S2 : u32 = ((x_0 ^ (((x_0 >> (u32(16))))))) * u32(2146121005);
    var _S3 : u32 = ((_S2 ^ (((_S2 >> (u32(15))))))) * u32(2221713035);
    return (_S3 ^ (((_S3 >> (u32(16))))));
}

fn rnd4_0( i_0 : u32,  salt_0 : u32) -> vec4<f32>
{
    var a_1 : u32 = hu_0(i_0 * u32(1597334673) + salt_0 * u32(3812015801) + u32(77));
    var b_0 : u32 = hu_0(a_1 + u32(11));
    var c_0 : u32 = hu_0(b_0 + u32(11));
    return vec4<f32>(f32(a_1), f32(b_0), f32(c_0), f32(hu_0(c_0 + u32(11)))) * vec4<f32>(2.32830643653869629e-10f);
}

fn hash21_0( p_0 : vec2<f32>) -> f32
{
    var _S4 : vec2<i32> = vec2<i32>(floor(p_0));
    return f32(hu_0(((u32(_S4.x) * u32(1597334673)) ^ ((hu_0(u32(_S4.y) * u32(3812015801) + u32(77))))))) * 2.32830643653869629e-10f;
}

fn noise2_0( p_1 : vec2<f32>) -> f32
{
    var i_1 : vec2<f32> = floor(p_1);
    var f_1 : vec2<f32> = fract(p_1);
    var f_2 : vec2<f32> = f_1 * f_1 * (vec2<f32>(3.0f) - vec2<f32>(2.0f) * f_1);
    var _S5 : f32 = f_2.x;
    return mix(mix(hash21_0(i_1), hash21_0(i_1 + vec2<f32>(1.0f, 0.0f)), _S5), mix(hash21_0(i_1 + vec2<f32>(0.0f, 1.0f)), hash21_0(i_1 + vec2<f32>(1.0f, 1.0f)), _S5), f_2.y);
}

fn av_noise_0( p_2 : vec2<f32>) -> f32
{
    return noise2_0(p_2) * 0.64999997615814209f + noise2_0(p_2 * vec2<f32>(2.2999999523162842f) + vec2<f32>(7.0f)) * 0.34999999403953552f;
}

fn smooth_step_0( a_2 : f32,  b_1 : f32,  x_1 : f32) -> f32
{
    var t_0 : f32 = saturate((x_1 - a_2) / (b_1 - a_2));
    return t_0 * t_0 * (3.0f - 2.0f * t_0);
}

fn _Texture_read_0( this_0 : texture_2d<f32>,  p_3 : vec2<u32>) -> vec4<f32>
{
    var _S6 : vec3<i32> = vec3<i32>(vec2<i32>(p_3), i32(0));
    return (textureLoad((this_0), ((_S6)).xy, ((_S6)).z));
}

fn corner_0( vid_0 : u32) -> vec2<f32>
{
    return vec2<f32>(f32((vid_0 & (u32(1)))), f32((((vid_0 >> (u32(1)))) & (u32(1))))) * vec2<f32>(2.0f) - vec2<f32>(1.0f);
}

fn x2A_0( m_0 : mat4x4<f32>,  v_0 : vec4<f32>) -> vec4<f32>
{
    return (((m_0) * (v_0)));
}

fn av_arm_0( _S7 : f32) -> f32
{
    var s_0 : f32 = abs(_S7);
    if(((a_0.more_0.x) < 0.0099999997764825821f))
    {
        return 0.0f;
    }
    var _S8 : f32;
    if((_S7 > 0.0f))
    {
        _S8 = 3.0f;
    }
    else
    {
        _S8 = 17.0f;
    }
    return a_0.more_0.x * smooth_step_0(0.30000001192092896f, 0.5f, s_0) * (1.0f - smooth_step_0(0.62000000476837158f, 0.98000001907348633f, s_0)) * (24.0f + 26.0f * av_noise_0(vec2<f32>(_S8, a_0.clock_0.y * 0.55000001192092896f)));
}

fn height_fast_0( _S9 : texture_2d<f32>,  _S10 : vec2<f32>) -> f32
{
    var q_0 : vec2<f32> = (_S10 - u_0.hmap_0.xy) * vec2<f32>(u_0.hmap_0.z);
    var fl_0 : vec2<f32> = floor(q_0);
    var t_1 : vec2<f32> = q_0 - fl_0;
    var _S11 : vec2<i32> = vec2<i32>(fl_0);
    var hi_0 : vec2<i32> = u_0.hsize_0.xy - vec2<i32>(i32(1));
    var _S12 : vec2<i32> = vec2<i32>(i32(0));
    var _S13 : f32 = t_1.x;
    return mix(mix(_Texture_read_0(_S9, vec2<u32>(clamp(_S11, _S12, hi_0))).x, _Texture_read_0(_S9, vec2<u32>(clamp(_S11 + vec2<i32>(i32(1), i32(0)), _S12, hi_0))).x, _S13), mix(_Texture_read_0(_S9, vec2<u32>(clamp(_S11 + vec2<i32>(i32(0), i32(1)), _S12, hi_0))).x, _Texture_read_0(_S9, vec2<u32>(clamp(_S11 + vec2<i32>(i32(1), i32(1)), _S12, hi_0))).x, _S13), t_1.y);
}

fn glow_dir_0() -> vec3<f32>
{
    return normalize(vec3<f32>(f_0.sun_dir_0.x, 0.30000001192092896f, f_0.sun_dir_0.z));
}

fn glow_color_0() -> vec3<f32>
{
    return f_0.horizon_1.xyz * vec3<f32>(0.62000000476837158f) + f_0.glow_0.xyz * vec3<f32>(0.55000001192092896f) + f_0.sun_color_0.xyz * vec3<f32>(0.15999999642372131f);
}

fn cloud_ambient_0() -> vec3<f32>
{
    return f_0.amb_up_0.xyz + f_0.amb_down_0.xyz * vec3<f32>(0.44999998807907104f) + f_0.horizon_1.xyz * vec3<f32>(0.059999998658895493f);
}

fn fog_amount_0( _S14 : vec3<f32>,  _S15 : f32) -> f32
{
    var _S16 : f32 = max(_S14.y * _S15 * 0.002099999925121665f, -1.8999999761581421f);
    var g_0 : f32;
    if(((abs(_S16)) > 0.0010000000474974513f))
    {
        g_0 = (1.0f - exp(- _S16)) / _S16;
    }
    else
    {
        g_0 = 1.0f - 0.5f * _S16;
    }
    return 1.0f - exp(- f_0.fog_0.w * _S15 * g_0);
}

fn fog_color_0( _S17 : vec3<f32>) -> vec3<f32>
{
    var _S18 : f32 = max(dot(_S17, f_0.sun_dir_0.xyz), 0.0f);
    return mix(f_0.fog_0.xyz, f_0.fog_sun_0.xyz, vec3<f32>((_S18 * _S18 * _S18 * _S18 * mix(_S18, 1.0f, smooth_step_0(0.44999998807907104f, 0.89999997615814209f, f_0.misc_0.x)))));
}

@vertex
fn avalanche_vs(@builtin(vertex_index) vid_1 : u32) -> AvV_0
{
    var _S19 : vec4<f32> = vec4<f32>(0.0f);
    var _S20 : vec2<f32> = vec2<f32>(0.0f);
    var _S21 : vec3<f32> = vec3<f32>(0.0f);
    var o_0 : AvV_0 = AvV_x24init_0(_S19, _S20, _S20, _S20, 0.0f, _S19, _S21, _S21, _S21, _S21, _S21, 0.0f, 0.0f);
    o_0.pos_1 = vec4<f32>(0.0f, 0.0f, -1.0f, 0.0f);
    var N_0 : i32 = i32(a_0.clock_0.z);
    var j_0 : i32 = i32((vid_1 >> (u32(2))));
    var k_0 : i32;
    if(((a_0.view_0.x) > 0.5f))
    {
        k_0 = N_0 - i32(1) - j_0;
    }
    else
    {
        k_0 = j_0;
    }
    var t_2 : f32 = (f32(k_0) + a_0.size_0.w) / f32(N_0);
    var id_0 : u32 = u32(i32(a_0.front_0.w) - k_0);
    var r_0 : vec4<f32> = rnd4_0(id_0, u32(71));
    var q2_0 : vec4<f32> = rnd4_0(id_0, u32(72));
    var H_0 : f32 = a_0.size_0.y;
    var W_0 : f32 = a_0.size_0.x;
    var _S22 : f32 = r_0.x;
    var lat_0 : f32 = _S22 * 2.0f - 1.0f;
    var lat_1 : f32 = f32((i32(sign((lat_0))))) * pow(abs(lat_0), 0.92000001668930054f);
    var fw_0 : vec3<f32> = a_0.dir_0.xyz;
    var side_0 : vec3<f32> = vec3<f32>(fw_0.z, 0.0f, - fw_0.x);
    var _S23 : f32 = av_arm_0(lat_1);
    var ahead_0 : f32 = (av_noise_0(vec2<f32>(lat_1 * 3.0999999046325684f + a_0.clock_0.x * 0.012000000104308128f, a_0.clock_0.y * 0.25f)) - 0.5f) * 11.0f - lat_1 * lat_1 * 9.0f * (1.0f - a_0.more_0.x) + _S23;
    var top_0 : f32 = (1.0f - 0.34999999403953552f * saturate(_S23 / 30.0f)) * H_0 * (0.20000000298023224f + 0.80000001192092896f * smooth_step_0(0.0f, 0.41999998688697815f, t_2)) * (0.62000000476837158f + 0.62000000476837158f * av_noise_0(vec2<f32>(lat_1 * 4.3000001907348633f + 20.0f, a_0.clock_0.x * 0.019999999552965164f + t_2 * 2.0f))) * (1.0f - 0.5f * lat_1 * lat_1 * lat_1 * lat_1);
    var burst_0 : bool = ((q2_0.w) > 0.86000001430511475f);
    var v_1 : f32;
    if(burst_0)
    {
        v_1 = 0.85000002384185791f + 0.44999998807907104f * smooth_step_0(0.10000000149011612f, 0.60000002384185791f, t_2);
    }
    else
    {
        v_1 = pow(r_0.y, 0.75f);
    }
    var _S24 : f32 = 3.0f - 30.0f * a_0.more_0.y * pow(t_2, 1.1499999761581421f) - _S23 * 0.34999999403953552f * t_2;
    var _S25 : f32;
    if(burst_0)
    {
        _S25 = 2.5f;
    }
    else
    {
        _S25 = 0.0f;
    }
    var back_0 : f32 = _S24 + _S25;
    var _S26 : f32 = r_0.z;
    var _S27 : f32 = H_0 * (0.10499999672174454f + 0.23999999463558197f * t_2 + 0.070000000298023224f * _S26);
    if(burst_0)
    {
        _S25 = 0.75f;
    }
    else
    {
        _S25 = 1.0f;
    }
    var R_0 : f32 = _S27 * _S25 + 0.5f;
    var _S28 : vec3<f32> = a_0.front_0.xyz + side_0 * vec3<f32>((lat_1 * W_0)) + fw_0 * vec3<f32>((back_0 + ahead_0));
    var c_1 : vec3<f32> = _S28;
    var _S29 : f32 = height_fast_0(hm_0, _S28.xz);
    var _S30 : f32 = r_0.w;
    c_1[i32(1)] = _S29 + max(top_0 * v_1 - R_0 * 0.25f, R_0 * 0.34999999403953552f) + 0.60000002384185791f * sin(a_0.clock_0.y * (0.80000001192092896f + _S30) + _S26 * 6.0f);
    var e_0 : vec3<f32> = c_1 - f_0.eye_0.xyz;
    var dist_0 : f32 = length(e_0);
    var z_2 : f32 = dot(e_0, f_0.fwd_0.xyz);
    if((z_2 < 0.80000001192092896f))
    {
        return o_0;
    }
    var rd_0 : vec3<f32> = e_0 / vec3<f32>(dist_0);
    var _S31 : f32 = a_0.size_0.z * smooth_step_0(0.0f, 0.059999998658895493f, t_2) * (1.0f - smooth_step_0(0.62000000476837158f, 1.0f, t_2)) * smooth_step_0(1.5f, 9.0f, z_2);
    if(burst_0)
    {
        v_1 = 0.75f;
    }
    else
    {
        v_1 = 1.0f;
    }
    var al_0 : f32 = _S31 * v_1;
    if((al_0 < 0.0099999997764825821f))
    {
        return o_0;
    }
    var sx_0 : vec3<f32> = normalize(cross(rd_0, f_0.up_0.xyz));
    var sy_0 : vec3<f32> = cross(sx_0, rd_0);
    var an_0 : f32 = _S30 * 6.2829999923706055f + (q2_0.x - 0.5f) * t_2 * 5.0f;
    var _S32 : f32 = cos(an_0);
    var _S33 : f32 = sin(an_0);
    var ax_0 : vec2<f32> = vec2<f32>(_S32, _S33);
    var q_1 : vec2<f32> = corner_0(vid_1);
    var _S34 : vec2<f32> = vec2<f32>(- _S33, _S32);
    var l_0 : vec2<f32> = ax_0 * vec2<f32>(q_1.x) + _S34 * vec2<f32>(q_1.y);
    o_0.pos_1 = x2A_0(mat4x4<f32>(f_0.view_proj_nj_0.data_0[i32(0)][i32(0)], f_0.view_proj_nj_0.data_0[i32(0)][i32(1)], f_0.view_proj_nj_0.data_0[i32(0)][i32(2)], f_0.view_proj_nj_0.data_0[i32(0)][i32(3)], f_0.view_proj_nj_0.data_0[i32(1)][i32(0)], f_0.view_proj_nj_0.data_0[i32(1)][i32(1)], f_0.view_proj_nj_0.data_0[i32(1)][i32(2)], f_0.view_proj_nj_0.data_0[i32(1)][i32(3)], f_0.view_proj_nj_0.data_0[i32(2)][i32(0)], f_0.view_proj_nj_0.data_0[i32(2)][i32(1)], f_0.view_proj_nj_0.data_0[i32(2)][i32(2)], f_0.view_proj_nj_0.data_0[i32(2)][i32(3)], f_0.view_proj_nj_0.data_0[i32(3)][i32(0)], f_0.view_proj_nj_0.data_0[i32(3)][i32(1)], f_0.view_proj_nj_0.data_0[i32(3)][i32(2)], f_0.view_proj_nj_0.data_0[i32(3)][i32(3)]), vec4<f32>(c_1 + (sx_0 * vec3<f32>(l_0.x) + sy_0 * vec3<f32>(l_0.y) * vec3<f32>(0.92000001668930054f)) * vec3<f32>(R_0) * vec3<f32>(1.5499999523162842f), 1.0f));
    o_0.pos_1[i32(2)] = 0.0f;
    var tile_0 : u32 = u32(q2_0.y * 15.989999771118164f);
    var _S35 : vec2<f32> = vec2<f32>(0.5f);
    var _S36 : vec2<f32> = q_1 * _S35 + _S35;
    var tuv_0 : vec2<f32> = _S36;
    tuv_0[i32(1)] = 1.0f - _S36.y;
    o_0.uv_0 = (vec2<f32>(f32((tile_0 & (u32(3)))), f32((tile_0 >> (u32(2))))) + clamp(tuv_0, vec2<f32>(0.012000000104308128f), vec2<f32>(0.98799997568130493f))) / vec2<f32>(4.0f);
    var _S37 : vec2<f32> = l_0 * vec2<f32>(R_0);
    o_0.duv_0 = _S37 * vec2<f32>(0.085000000894069672f) + vec2<f32>(_S26 * 7.0f, _S22 * 5.0f - t_2 * 0.5f);
    o_0.duv2_0 = _S37 * vec2<f32>(0.31000000238418579f) + vec2<f32>(r_0.y * 3.0f, _S30 * 5.0f - t_2 * 1.6000000238418579f);
    o_0.z_0 = z_2;
    o_0.erode_0 = 0.15999999642372131f + 0.69999998807907104f * t_2;
    var _S38 : vec3<f32> = glow_dir_0();
    var _S39 : vec2<f32> = vec2<f32>(dot(_S38, sx_0), dot(_S38, sy_0));
    var ww_0 : vec3<f32> = vec3<f32>(dot(_S39, ax_0), dot(_S39, _S34), - dot(_S38, - rd_0));
    var ww_1 : vec3<f32> = ww_0 * abs(ww_0);
    o_0.wx_0 = max(ww_1, _S21);
    o_0.wy_0 = max(- ww_1, _S21);
    var lift_0 : f32 = saturate((c_1.y - _S29) / max(top_0, 0.10000000149011612f));
    var open_0 : f32 = mix(0.05000000074505806f, 1.0f, smooth_step_0(0.10000000149011612f, 1.0499999523162842f, lift_0)) * mix(0.40000000596046448f, 1.1499999761581421f, q2_0.z) * mix(1.1499999761581421f, 0.75f, smooth_step_0(0.0f, 0.5f, t_2));
    o_0.sun_0 = glow_color_0() * vec3<f32>((0.80000001192092896f + 2.4000000953674316f * pow(max(dot(rd_0, _S38), 0.0f), 4.0f))) * vec3<f32>(open_0);
    var _S40 : vec3<f32> = cloud_ambient_0();
    o_0.amb_0 = vec4<f32>(_S40 * mix(vec3<f32>(0.34000000357627869f, 0.40000000596046448f, 0.51999998092651367f), vec3<f32>(1.0199999809265137f, 1.0f, 1.0f), vec3<f32>(lift_0)) * vec3<f32>(mix(0.62000000476837158f, 1.0f, open_0)), al_0);
    o_0.ambdn_0 = f_0.zenith_0.xyz * vec3<f32>(0.89999997615814209f) + _S40 * vec3<f32>(0.30000001192092896f);
    o_0.fog_1 = fog_amount_0(rd_0, dist_0);
    o_0.haze_0 = fog_color_0(rd_0);
    return o_0;
}

