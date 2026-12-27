struct Shell_std430_0
{
    @align(16) pos_0 : vec4<f32>,
    @align(16) from_0 : vec4<f32>,
    @align(16) a_0 : vec4<f32>,
    @align(16) b_0 : vec4<f32>,
    @align(16) k_0 : vec4<f32>,
};

@binding(2) @group(0) var<storage, read> shells_0 : array<Shell_std430_0>;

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
    @align(16) pos_1 : vec4<f32>,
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
struct DustV_0
{
    @builtin(position) pos_2 : vec4<f32>,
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

fn DustV_x24init_0( pos_3 : vec4<f32>,  uv_1 : vec2<f32>,  duv_1 : vec2<f32>,  z_1 : f32,  soft_1 : f32,  amb_1 : vec4<f32>,  ambdn_1 : vec3<f32>,  sun_1 : vec3<f32>,  wx_1 : vec3<f32>,  wy_1 : vec3<f32>,  haze_1 : vec3<f32>,  fog_2 : f32,  motion_1 : vec2<f32>,  erode_1 : f32,  low_1 : vec3<f32>) -> DustV_0
{
    var _S1 : DustV_0;
    _S1.pos_2 = pos_3;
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
    var a_1 : u32 = hu_0(i_0 * u32(1597334673) + salt_0 * u32(3812015801) + u32(77));
    var b_1 : u32 = hu_0(a_1 + u32(11));
    var c_0 : u32 = hu_0(b_1 + u32(11));
    return vec4<f32>(f32(a_1), f32(b_1), f32(c_0), f32(hu_0(c_0 + u32(11)))) * vec4<f32>(2.32830643653869629e-10f);
}

fn corner_0( vid_0 : u32) -> vec2<f32>
{
    return vec2<f32>(f32((vid_0 & (u32(1)))), f32((((vid_0 >> (u32(1)))) & (u32(1))))) * vec2<f32>(2.0f) - vec2<f32>(1.0f);
}

fn x2A_0( m_0 : mat4x4<f32>,  v_0 : vec4<f32>) -> vec4<f32>
{
    return (((m_0) * (v_0)));
}

fn smooth_step_0( a_2 : f32,  b_2 : f32,  x_1 : f32) -> f32
{
    var t_0 : f32 = saturate((x_1 - a_2) / (b_2 - a_2));
    return t_0 * t_0 * (3.0f - 2.0f * t_0);
}

fn cloud_ambient_0() -> vec3<f32>
{
    return f_0.amb_up_0.xyz + f_0.amb_down_0.xyz * vec3<f32>(0.44999998807907104f) + f_0.horizon_1.xyz * vec3<f32>(0.059999998658895493f);
}

fn fog_amount_0( _S4 : vec3<f32>,  _S5 : f32) -> f32
{
    var _S6 : f32 = max(_S4.y * _S5 * 0.002099999925121665f, -1.8999999761581421f);
    var g_0 : f32;
    if(((abs(_S6)) > 0.0010000000474974513f))
    {
        g_0 = (1.0f - exp(- _S6)) / _S6;
    }
    else
    {
        g_0 = 1.0f - 0.5f * _S6;
    }
    return 1.0f - exp(- f_0.fog_0.w * _S5 * g_0);
}

fn fog_color_0( _S7 : vec3<f32>) -> vec3<f32>
{
    var _S8 : f32 = max(dot(_S7, f_0.sun_dir_0.xyz), 0.0f);
    return mix(f_0.fog_0.xyz, f_0.fog_sun_0.xyz, vec3<f32>((_S8 * _S8 * _S8 * _S8 * mix(_S8, 1.0f, smooth_step_0(0.44999998807907104f, 0.89999997615814209f, f_0.misc_0.x)))));
}

fn motion_px_0( _S9 : vec4<f32>,  _S10 : vec3<f32>) -> vec2<f32>
{
    var q_0 : vec4<f32> = x2A_0(mat4x4<f32>(f_0.prev_view_proj_nj_0.data_0[i32(0)][i32(0)], f_0.prev_view_proj_nj_0.data_0[i32(0)][i32(1)], f_0.prev_view_proj_nj_0.data_0[i32(0)][i32(2)], f_0.prev_view_proj_nj_0.data_0[i32(0)][i32(3)], f_0.prev_view_proj_nj_0.data_0[i32(1)][i32(0)], f_0.prev_view_proj_nj_0.data_0[i32(1)][i32(1)], f_0.prev_view_proj_nj_0.data_0[i32(1)][i32(2)], f_0.prev_view_proj_nj_0.data_0[i32(1)][i32(3)], f_0.prev_view_proj_nj_0.data_0[i32(2)][i32(0)], f_0.prev_view_proj_nj_0.data_0[i32(2)][i32(1)], f_0.prev_view_proj_nj_0.data_0[i32(2)][i32(2)], f_0.prev_view_proj_nj_0.data_0[i32(2)][i32(3)], f_0.prev_view_proj_nj_0.data_0[i32(3)][i32(0)], f_0.prev_view_proj_nj_0.data_0[i32(3)][i32(1)], f_0.prev_view_proj_nj_0.data_0[i32(3)][i32(2)], f_0.prev_view_proj_nj_0.data_0[i32(3)][i32(3)]), vec4<f32>(_S10, 1.0f));
    var _S11 : f32 = q_0.w;
    if((_S11 < 0.05000000074505806f))
    {
        return vec2<f32>(0.0f);
    }
    return clamp((q_0.xy / vec2<f32>(_S11) - _S9.xy / vec2<f32>(_S9.w)) * vec2<f32>(0.5f, -0.5f) * f_0.viewport_0.xy, vec2<f32>(-400.0f), vec2<f32>(400.0f));
}

@vertex
fn shell_vs(@builtin(vertex_index) vid_1 : u32) -> DustV_0
{
    var _S12 : vec4<f32> = vec4<f32>(0.0f);
    var _S13 : vec2<f32> = vec2<f32>(0.0f);
    var _S14 : vec3<f32> = vec3<f32>(0.0f);
    var o_0 : DustV_0 = DustV_x24init_0(_S12, _S13, _S13, 0.0f, 0.0f, _S12, _S14, _S14, _S14, _S14, _S14, 0.0f, _S13, 0.0f, _S14);
    o_0.pos_2 = vec4<f32>(0.0f, 0.0f, -1.0f, 0.0f);
    var i_1 : u32 = (vid_1 >> (u32(2)));
    var s_0 : Shell_std430_0 = shells_0[i_1 / u32(7)];
    var t_1 : f32 = s_0.pos_0.w - s_0.from_0.w;
    if((t_1 < 0.0f))
    {
        return o_0;
    }
    var r_0 : vec4<f32> = rnd4_0(i_1, u32(s_0.b_0.w) + u32(9));
    var _S15 : f32 = s_0.k_0.x;
    var _S16 : f32 = - t_1;
    var R_0 : f32 = _S15 * (0.15999999642372131f + 0.20000000298023224f * (1.0f - exp(_S16 * 1.6000000238418579f))) * (0.69999998807907104f + 0.60000002384185791f * r_0.w);
    var _S17 : vec3<f32> = s_0.pos_0.xyz;
    var _S18 : vec3<f32> = vec3<f32>(0.34999999403953552f);
    var c_1 : vec3<f32> = _S17 + (r_0.xyz - vec3<f32>(0.5f)) * vec3<f32>(_S15) * vec3<f32>((1.0f - exp(_S16 * 2.0f))) * vec3<f32>(1.1000000238418579f) + u_0.wind_0.xyz * vec3<f32>(t_1) * _S18;
    var e_0 : vec3<f32> = c_1 - f_0.eye_0.xyz;
    var dist_0 : f32 = length(e_0);
    var z_2 : f32 = dot(e_0, f_0.fwd_0.xyz);
    if((z_2 < 2.0f))
    {
        return o_0;
    }
    var rd_0 : vec3<f32> = e_0 / vec3<f32>(dist_0);
    var x_2 : f32 = t_1 / (s_0.k_0.y * 1.25f);
    if((x_2 > 1.0f))
    {
        return o_0;
    }
    var sx_0 : vec3<f32> = normalize(cross(rd_0, f_0.up_0.xyz));
    var sy_0 : vec3<f32> = cross(sx_0, rd_0);
    var an_0 : f32 = r_0.x * 6.2800002098083496f;
    var _S19 : f32 = cos(an_0);
    var _S20 : f32 = sin(an_0);
    var ax_0 : vec2<f32> = vec2<f32>(_S19, _S20);
    var q_1 : vec2<f32> = corner_0(vid_1);
    var _S21 : vec2<f32> = vec2<f32>(- _S20, _S19);
    var l_0 : vec2<f32> = ax_0 * vec2<f32>(q_1.x) + _S21 * vec2<f32>(q_1.y);
    var w_0 : vec3<f32> = c_1 + (sx_0 * vec3<f32>(l_0.x) + sy_0 * vec3<f32>(l_0.y)) * vec3<f32>(R_0) * vec3<f32>(1.3999999761581421f);
    var _S22 : vec4<f32> = vec4<f32>(w_0, 1.0f);
    o_0.pos_2 = x2A_0(mat4x4<f32>(f_0.view_proj_0.data_0[i32(0)][i32(0)], f_0.view_proj_0.data_0[i32(0)][i32(1)], f_0.view_proj_0.data_0[i32(0)][i32(2)], f_0.view_proj_0.data_0[i32(0)][i32(3)], f_0.view_proj_0.data_0[i32(1)][i32(0)], f_0.view_proj_0.data_0[i32(1)][i32(1)], f_0.view_proj_0.data_0[i32(1)][i32(2)], f_0.view_proj_0.data_0[i32(1)][i32(3)], f_0.view_proj_0.data_0[i32(2)][i32(0)], f_0.view_proj_0.data_0[i32(2)][i32(1)], f_0.view_proj_0.data_0[i32(2)][i32(2)], f_0.view_proj_0.data_0[i32(2)][i32(3)], f_0.view_proj_0.data_0[i32(3)][i32(0)], f_0.view_proj_0.data_0[i32(3)][i32(1)], f_0.view_proj_0.data_0[i32(3)][i32(2)], f_0.view_proj_0.data_0[i32(3)][i32(3)]), _S22);
    var tile_0 : u32 = u32(r_0.y * 15.989999771118164f);
    var _S23 : vec2<f32> = vec2<f32>(0.5f);
    var _S24 : vec2<f32> = q_1 * _S23 + _S23;
    var tuv_0 : vec2<f32> = _S24;
    tuv_0[i32(1)] = 1.0f - _S24.y;
    o_0.uv_0 = (vec2<f32>(f32((tile_0 & (u32(3)))), f32((tile_0 >> (u32(2))))) + clamp(tuv_0, vec2<f32>(0.0099999997764825821f), vec2<f32>(0.99000000953674316f))) / vec2<f32>(4.0f);
    o_0.duv_0 = l_0 * vec2<f32>(R_0) * vec2<f32>(0.10000000149011612f) + r_0.zw * vec2<f32>(5.0f);
    o_0.z_0 = z_2;
    o_0.soft_0 = 0.30000001192092896f;
    o_0.erode_0 = 0.20000000298023224f + 0.60000002384185791f * x_2;
    var L_0 : vec3<f32> = normalize(_S17 + vec3<f32>(0.0f, 1.0f, 0.0f) - c_1);
    var _S25 : vec2<f32> = vec2<f32>(dot(L_0, sx_0), dot(L_0, sy_0));
    var ww_0 : vec3<f32> = vec3<f32>(dot(_S25, ax_0), dot(_S25, _S21), - dot(L_0, - rd_0));
    var ww_1 : vec3<f32> = ww_0 * abs(ww_0);
    o_0.wx_0 = max(ww_1, _S14);
    o_0.wy_0 = max(- ww_1, _S14);
    var lit_0 : vec3<f32> = mix(s_0.a_0.xyz, vec3<f32>(1.0f, 0.89999997615814209f, 0.75f), vec3<f32>(exp(_S16 * 6.0f))) * vec3<f32>(exp(_S16 * 2.5999999046325684f));
    o_0.sun_0 = lit_0 * vec3<f32>(1.6000000238418579f);
    var am_0 : vec3<f32> = cloud_ambient_0() * vec3<f32>(1.2000000476837158f);
    var _S26 : f32 = 1.0f - x_2;
    o_0.amb_0 = vec4<f32>(am_0 + lit_0 * _S18, 0.23999999463558197f * smooth_step_0(0.05000000074505806f, 0.69999998807907104f, t_1) * _S26 * _S26);
    o_0.ambdn_0 = am_0 * vec3<f32>(0.40000000596046448f) + lit_0 * vec3<f32>(0.25f);
    o_0.fog_1 = fog_amount_0(rd_0, dist_0);
    o_0.haze_0 = fog_color_0(rd_0);
    o_0.motion_0 = motion_px_0(x2A_0(mat4x4<f32>(f_0.view_proj_nj_0.data_0[i32(0)][i32(0)], f_0.view_proj_nj_0.data_0[i32(0)][i32(1)], f_0.view_proj_nj_0.data_0[i32(0)][i32(2)], f_0.view_proj_nj_0.data_0[i32(0)][i32(3)], f_0.view_proj_nj_0.data_0[i32(1)][i32(0)], f_0.view_proj_nj_0.data_0[i32(1)][i32(1)], f_0.view_proj_nj_0.data_0[i32(1)][i32(2)], f_0.view_proj_nj_0.data_0[i32(1)][i32(3)], f_0.view_proj_nj_0.data_0[i32(2)][i32(0)], f_0.view_proj_nj_0.data_0[i32(2)][i32(1)], f_0.view_proj_nj_0.data_0[i32(2)][i32(2)], f_0.view_proj_nj_0.data_0[i32(2)][i32(3)], f_0.view_proj_nj_0.data_0[i32(3)][i32(0)], f_0.view_proj_nj_0.data_0[i32(3)][i32(1)], f_0.view_proj_nj_0.data_0[i32(3)][i32(2)], f_0.view_proj_nj_0.data_0[i32(3)][i32(3)]), _S22), w_0);
    return o_0;
}

