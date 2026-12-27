@binding(2) @group(0) var<storage, read> src_0 : array<vec4<f32>>;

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
@binding(4) @group(1) var s_cl0_0 : sampler;

@binding(16) @group(0) var hz_0 : texture_2d<f32>;

struct DustV_0
{
    @builtin(position) pos_1 : vec4<f32>,
    @location(0) uv_0 : vec2<f32>,
    @location(1) duv_0 : vec2<f32>,
    @location(2) z_0 : f32,
    @location(3) soft_0 : f32,
    @location(4) amb_0 : vec4<f32>,
    @location(5) ambdn_0 : vec3<f32>,
    @location(6) sun_0 : vec3<f32>,
    @location(7) wx_0 : vec3<f32>,
    @location(8) wy_0 : vec3<f32>,
    @location(9) haze_0 : vec3<f32>,
    @location(10) fog_1 : f32,
    @location(11) motion_0 : vec2<f32>,
    @location(12) erode_0 : f32,
    @location(13) low_0 : vec3<f32>,
};

fn DustV_x24init_0( pos_2 : vec4<f32>,  uv_1 : vec2<f32>,  duv_1 : vec2<f32>,  z_1 : f32,  soft_1 : f32,  amb_1 : vec4<f32>,  ambdn_1 : vec3<f32>,  sun_1 : vec3<f32>,  wx_1 : vec3<f32>,  wy_1 : vec3<f32>,  haze_1 : vec3<f32>,  fog_2 : f32,  motion_1 : vec2<f32>,  erode_1 : f32,  low_1 : vec3<f32>) -> DustV_0
{
    var _S1 : DustV_0;
    _S1.pos_1 = pos_2;
    _S1.uv_0 = uv_1;
    _S1.duv_0 = duv_1;
    _S1.z_0 = z_1;
    _S1.soft_0 = soft_1;
    _S1.amb_0 = amb_1;
    _S1.ambdn_0 = ambdn_1;
    _S1.sun_0 = sun_1;
    _S1.wx_0 = wx_1;
    _S1.wy_0 = wy_1;
    _S1.haze_0 = haze_1;
    _S1.fog_1 = fog_2;
    _S1.motion_0 = motion_1;
    _S1.erode_0 = erode_1;
    _S1.low_0 = low_1;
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
    var a_0 : u32 = hu_0(i_0 * u32(1597334673) + salt_0 * u32(3812015801) + u32(77));
    var b_0 : u32 = hu_0(a_0 + u32(11));
    var c_0 : u32 = hu_0(b_0 + u32(11));
    return vec4<f32>(f32(a_0), f32(b_0), f32(c_0), f32(hu_0(c_0 + u32(11)))) * vec4<f32>(2.32830643653869629e-10f);
}

fn smooth_step_0( a_1 : f32,  b_1 : f32,  x_1 : f32) -> f32
{
    var t_0 : f32 = saturate((x_1 - a_1) / (b_1 - a_1));
    return t_0 * t_0 * (3.0f - 2.0f * t_0);
}

fn corner_0( vid_0 : u32) -> vec2<f32>
{
    return vec2<f32>(f32((vid_0 & (u32(1)))), f32((((vid_0 >> (u32(1)))) & (u32(1))))) * vec2<f32>(2.0f) - vec2<f32>(1.0f);
}

fn x2A_0( m_0 : mat4x4<f32>,  v_0 : vec4<f32>) -> vec4<f32>
{
    return (((m_0) * (v_0)));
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

fn _Texture_sample_0( this_0 : texture_2d<f32>,  s_0 : sampler,  p_0 : vec2<f32>,  l_1 : Level_0) -> vec4<f32>
{
    return (textureSampleLevel((this_0), (s_0), (p_0), (l_1.v_1)));
}

fn sun_visible_0( _S4 : texture_2d<f32>,  _S5 : vec3<f32>) -> f32
{
    var h_0 : f32 = _Texture_sample_0(_S4, s_cl0_0, ((_S5.xz - u_0.horizon_0.xy) * vec2<f32>(u_0.horizon_0.z) + vec2<f32>(0.5f)) / vec2<f32>(u_0.hsize_0.zw), level_0(0.0f)).x;
    return smooth_step_0(h_0 - 0.012000000104308128f, h_0 + 0.012000000104308128f, f_0.sun_dir_0.w);
}

fn sun_phase_0( _S6 : vec3<f32>) -> f32
{
    var _S7 : f32 = max(dot(_S6, f_0.sun_dir_0.xyz), 0.0f);
    var s2_0 : f32 = _S7 * _S7;
    return 0.10000000149011612f + 0.41999998688697815f * s2_0 * s2_0 * s2_0;
}

fn cloud_ambient_0() -> vec3<f32>
{
    return f_0.amb_up_0.xyz + f_0.amb_down_0.xyz * vec3<f32>(0.44999998807907104f) + f_0.horizon_1.xyz * vec3<f32>(0.059999998658895493f);
}

fn fog_amount_0( _S8 : vec3<f32>,  _S9 : f32) -> f32
{
    var _S10 : f32 = max(_S8.y * _S9 * 0.002099999925121665f, -1.8999999761581421f);
    var g_0 : f32;
    if(((abs(_S10)) > 0.0010000000474974513f))
    {
        g_0 = (1.0f - exp(- _S10)) / _S10;
    }
    else
    {
        g_0 = 1.0f - 0.5f * _S10;
    }
    return 1.0f - exp(- f_0.fog_0.w * _S9 * g_0);
}

fn fog_color_0( _S11 : vec3<f32>) -> vec3<f32>
{
    var _S12 : f32 = max(dot(_S11, f_0.sun_dir_0.xyz), 0.0f);
    return mix(f_0.fog_0.xyz, f_0.fog_sun_0.xyz, vec3<f32>((_S12 * _S12 * _S12 * _S12 * mix(_S12, 1.0f, smooth_step_0(0.44999998807907104f, 0.89999997615814209f, f_0.misc_0.x)))));
}

fn motion_px_0( _S13 : vec4<f32>,  _S14 : vec3<f32>) -> vec2<f32>
{
    var q_0 : vec4<f32> = x2A_0(mat4x4<f32>(f_0.prev_view_proj_nj_0.data_0[i32(0)][i32(0)], f_0.prev_view_proj_nj_0.data_0[i32(0)][i32(1)], f_0.prev_view_proj_nj_0.data_0[i32(0)][i32(2)], f_0.prev_view_proj_nj_0.data_0[i32(0)][i32(3)], f_0.prev_view_proj_nj_0.data_0[i32(1)][i32(0)], f_0.prev_view_proj_nj_0.data_0[i32(1)][i32(1)], f_0.prev_view_proj_nj_0.data_0[i32(1)][i32(2)], f_0.prev_view_proj_nj_0.data_0[i32(1)][i32(3)], f_0.prev_view_proj_nj_0.data_0[i32(2)][i32(0)], f_0.prev_view_proj_nj_0.data_0[i32(2)][i32(1)], f_0.prev_view_proj_nj_0.data_0[i32(2)][i32(2)], f_0.prev_view_proj_nj_0.data_0[i32(2)][i32(3)], f_0.prev_view_proj_nj_0.data_0[i32(3)][i32(0)], f_0.prev_view_proj_nj_0.data_0[i32(3)][i32(1)], f_0.prev_view_proj_nj_0.data_0[i32(3)][i32(2)], f_0.prev_view_proj_nj_0.data_0[i32(3)][i32(3)]), vec4<f32>(_S14, 1.0f));
    var _S15 : f32 = q_0.w;
    if((_S15 < 0.05000000074505806f))
    {
        return vec2<f32>(0.0f);
    }
    return clamp((q_0.xy / vec2<f32>(_S15) - _S13.xy / vec2<f32>(_S13.w)) * vec2<f32>(0.5f, -0.5f) * f_0.viewport_0.xy, vec2<f32>(-400.0f), vec2<f32>(400.0f));
}

@vertex
fn smoke_vs(@builtin(vertex_index) vid_1 : u32) -> DustV_0
{
    var _S16 : vec4<f32> = vec4<f32>(0.0f);
    var _S17 : vec2<f32> = vec2<f32>(0.0f);
    var _S18 : vec3<f32> = vec3<f32>(0.0f);
    var o_0 : DustV_0 = DustV_x24init_0(_S16, _S17, _S17, 0.0f, 0.0f, _S16, _S18, _S18, _S18, _S18, _S18, 0.0f, _S17, 0.0f, _S18);
    o_0.pos_1 = vec4<f32>(0.0f, 0.0f, -1.0f, 0.0f);
    var i_1 : u32 = (vid_1 >> (u32(2)));
    var ch_0 : u32 = i_1 / u32(26);
    var hsh_0 : f32 = src_0[ch_0].w;
    var cyc_0 : f32 = u_0.wind_0.w / (15.0f + 4.0f * hsh_0) + f32(i_1 % u32(26)) / 26.0f + hsh_0;
    var t_1 : f32 = fract(cyc_0);
    var r_0 : vec4<f32> = rnd4_0(u32(floor(cyc_0)) * u32(61) + i_1, u32(5));
    var y_0 : f32 = 12.0f * pow(t_1, 1.1200000047683716f);
    var wd_0 : vec2<f32> = u_0.wind_0.xz + vec2<f32>(0.34999999403953552f, 0.15000000596046448f);
    var wn_0 : vec2<f32> = normalize(wd_0);
    var _S19 : vec2<f32> = vec2<f32>(y_0);
    var lean_0 : vec2<f32> = wd_0 / vec2<f32>((1.0f + 0.11999999731779099f * length(wd_0))) * vec2<f32>((0.029999999329447746f * y_0 * y_0)) + vec2<f32>(- wn_0.y, wn_0.x) * vec2<f32>(0.10999999940395355f) * _S19 * vec2<f32>(sin(y_0 * 0.41999998688697815f - u_0.wind_0.w * 0.34000000357627869f + hsh_0 * 6.2800002098083496f)) + wn_0 * vec2<f32>(0.090000003576278687f) * _S19 * vec2<f32>(sin(y_0 * 0.27000001072883606f - u_0.wind_0.w * 0.20999999344348907f + hsh_0 * 4.0f));
    var _S20 : f32 = r_0.x;
    var R_0 : f32 = (0.2199999988079071f + 0.18999999761581421f * y_0) * (0.85000002384185791f + 0.5f * _S20);
    var _S21 : f32 = min(1.0f, y_0);
    var _S22 : vec3<f32> = src_0[ch_0].xyz + vec3<f32>(lean_0.x + 0.2199999988079071f * sin(y_0 * 1.1000000238418579f + hsh_0 * 6.0f) * _S21, y_0, lean_0.y + 0.18000000715255737f * sin(y_0 * 0.80000001192092896f + hsh_0 * 9.0f) * _S21);
    var c_1 : vec3<f32> = _S22;
    var _S23 : vec2<f32> = vec2<f32>(0.5f);
    var _S24 : vec2<f32> = vec2<f32>(R_0);
    var _S25 : vec2<f32> = _S22.xz + (r_0.yz - _S23) * vec2<f32>(0.34999999403953552f) * _S24;
    c_1.x = _S25.x;
    c_1.z = _S25.y;
    var e_0 : vec3<f32> = c_1 - f_0.eye_0.xyz;
    var dist_0 : f32 = length(e_0);
    var z_2 : f32 = dot(e_0, f_0.fwd_0.xyz);
    var _S26 : bool;
    if((z_2 < 1.0f))
    {
        _S26 = true;
    }
    else
    {
        _S26 = (dist_0 > 420.0f);
    }
    if(_S26)
    {
        return o_0;
    }
    var rd_0 : vec3<f32> = e_0 / vec3<f32>(dist_0);
    var al_0 : f32 = 0.46000000834465027f * smooth_step_0(0.0f, 0.019999999552965164f, t_1) * pow(1.0f - t_1, 1.2999999523162842f) * smooth_step_0(1.5f, 5.0f, z_2) * (1.0f - smooth_step_0(280.0f, 420.0f, dist_0));
    if((al_0 < 0.0040000001899898052f))
    {
        return o_0;
    }
    var sx_0 : vec3<f32> = normalize(cross(rd_0, f_0.up_0.xyz));
    var sy_0 : vec3<f32> = cross(sx_0, rd_0);
    var an_0 : f32 = r_0.w * 6.2829999923706055f + (_S20 - 0.5f) * t_1 * 4.0f;
    var _S27 : f32 = cos(an_0);
    var _S28 : f32 = sin(an_0);
    var ax_0 : vec2<f32> = vec2<f32>(_S27, _S28);
    var q_1 : vec2<f32> = corner_0(vid_1);
    var _S29 : vec2<f32> = vec2<f32>(- _S28, _S27);
    var l_2 : vec2<f32> = ax_0 * vec2<f32>(q_1.x) + _S29 * vec2<f32>(q_1.y);
    var w_0 : vec3<f32> = c_1 + (sx_0 * vec3<f32>(l_2.x) + sy_0 * vec3<f32>(l_2.y)) * vec3<f32>(R_0) * vec3<f32>(1.5f);
    var _S30 : vec4<f32> = vec4<f32>(w_0, 1.0f);
    o_0.pos_1 = x2A_0(mat4x4<f32>(f_0.view_proj_0.data_0[i32(0)][i32(0)], f_0.view_proj_0.data_0[i32(0)][i32(1)], f_0.view_proj_0.data_0[i32(0)][i32(2)], f_0.view_proj_0.data_0[i32(0)][i32(3)], f_0.view_proj_0.data_0[i32(1)][i32(0)], f_0.view_proj_0.data_0[i32(1)][i32(1)], f_0.view_proj_0.data_0[i32(1)][i32(2)], f_0.view_proj_0.data_0[i32(1)][i32(3)], f_0.view_proj_0.data_0[i32(2)][i32(0)], f_0.view_proj_0.data_0[i32(2)][i32(1)], f_0.view_proj_0.data_0[i32(2)][i32(2)], f_0.view_proj_0.data_0[i32(2)][i32(3)], f_0.view_proj_0.data_0[i32(3)][i32(0)], f_0.view_proj_0.data_0[i32(3)][i32(1)], f_0.view_proj_0.data_0[i32(3)][i32(2)], f_0.view_proj_0.data_0[i32(3)][i32(3)]), _S30);
    var tile_0 : u32 = u32(r_0.y * 15.989999771118164f);
    var _S31 : vec2<f32> = q_1 * _S23 + _S23;
    var tuv_0 : vec2<f32> = _S31;
    tuv_0[i32(1)] = 1.0f - _S31.y;
    o_0.uv_0 = (vec2<f32>(f32((tile_0 & (u32(3)))), f32((tile_0 >> (u32(2))))) + clamp(tuv_0, vec2<f32>(0.0099999997764825821f), vec2<f32>(0.99000000953674316f))) / vec2<f32>(4.0f);
    o_0.duv_0 = l_2 * _S24 * vec2<f32>(0.2199999988079071f) + vec2<f32>(r_0.z * 7.0f, _S20 * 3.0f + t_1);
    o_0.z_0 = z_2;
    o_0.soft_0 = 0.80000001192092896f / R_0;
    o_0.erode_0 = 0.10000000149011612f + 0.75f * t_1;
    var L_0 : vec3<f32> = f_0.sun_dir_0.xyz;
    var _S32 : vec2<f32> = vec2<f32>(dot(L_0, sx_0), dot(L_0, sy_0));
    var ww_0 : vec3<f32> = vec3<f32>(dot(_S32, ax_0), dot(_S32, _S29), - dot(L_0, - rd_0));
    var ww_1 : vec3<f32> = ww_0 * abs(ww_0);
    o_0.wx_0 = max(ww_1, _S18);
    o_0.wy_0 = max(- ww_1, _S18);
    var vis_0 : f32;
    if(((f_0.sun_color_0.x) > 0.0099999997764825821f))
    {
        vis_0 = sun_visible_0(hz_0, c_1);
    }
    else
    {
        vis_0 = 0.0f;
    }
    o_0.sun_0 = f_0.sun_color_0.xyz * vec3<f32>(sun_phase_0(rd_0)) * vec3<f32>(vis_0) * vec3<f32>(1.25f);
    var _S33 : f32 = - y_0;
    var warm_0 : vec3<f32> = vec3<f32>(1.0f, 0.51999998092651367f, 0.2199999988079071f) * vec3<f32>(f_0.misc_0.w) * vec3<f32>((0.89999997615814209f * exp(_S33 * 0.5f) + 0.15999999642372131f * exp(_S33 * 0.15999999642372131f)));
    var am_0 : vec3<f32> = cloud_ambient_0() * vec3<f32>(mix(1.2999999523162842f, 2.0999999046325684f, smooth_step_0(0.55000001192092896f, 0.94999998807907104f, f_0.misc_0.x)));
    var am_1 : vec3<f32> = mix(am_0, vec3<f32>(dot(am_0, vec3<f32>(0.30000001192092896f, 0.5f, 0.20000000298023224f))) * vec3<f32>(1.059999942779541f, 0.98000001907348633f, 0.95999997854232788f), vec3<f32>(0.55000001192092896f));
    o_0.amb_0 = vec4<f32>(am_1 + warm_0 * vec3<f32>(0.5f), al_0);
    o_0.ambdn_0 = am_1 * vec3<f32>(0.40000000596046448f) + warm_0 * vec3<f32>(3.0f);
    o_0.fog_1 = fog_amount_0(rd_0, dist_0);
    o_0.haze_0 = fog_color_0(rd_0);
    o_0.motion_0 = motion_px_0(x2A_0(mat4x4<f32>(f_0.view_proj_nj_0.data_0[i32(0)][i32(0)], f_0.view_proj_nj_0.data_0[i32(0)][i32(1)], f_0.view_proj_nj_0.data_0[i32(0)][i32(2)], f_0.view_proj_nj_0.data_0[i32(0)][i32(3)], f_0.view_proj_nj_0.data_0[i32(1)][i32(0)], f_0.view_proj_nj_0.data_0[i32(1)][i32(1)], f_0.view_proj_nj_0.data_0[i32(1)][i32(2)], f_0.view_proj_nj_0.data_0[i32(1)][i32(3)], f_0.view_proj_nj_0.data_0[i32(2)][i32(0)], f_0.view_proj_nj_0.data_0[i32(2)][i32(1)], f_0.view_proj_nj_0.data_0[i32(2)][i32(2)], f_0.view_proj_nj_0.data_0[i32(2)][i32(3)], f_0.view_proj_nj_0.data_0[i32(3)][i32(0)], f_0.view_proj_nj_0.data_0[i32(3)][i32(1)], f_0.view_proj_nj_0.data_0[i32(3)][i32(2)], f_0.view_proj_nj_0.data_0[i32(3)][i32(3)]), _S30), w_0 - vec3<f32>(wd_0.x * 0.30000001192092896f, 0.75f, wd_0.y * 0.30000001192092896f) * vec3<f32>(u_0.drift_prev_0.w));
    return o_0;
}

