struct DrawU_std140_0
{
    @align(16) first_0 : u32,
    @align(4) step_0 : i32,
    @align(8) mask_0 : u32,
    @align(4) count_0 : u32,
};

@binding(2) @group(0) var<uniform> r_0 : DrawU_std140_0;
struct PF3_std430_0
{
    @align(4) x_0 : f32,
    @align(4) y_0 : f32,
    @align(4) z_0 : f32,
};

struct Particle_std430_0
{
    @align(4) pos_0 : PF3_std430_0,
    @align(4) age_0 : f32,
    @align(4) vel_0 : PF3_std430_0,
    @align(4) life_0 : f32,
    @align(4) size_0 : f32,
    @align(4) grow_0 : f32,
    @align(4) mass_0 : f32,
    @align(4) seed_0 : u32,
    @align(4) sun_0 : f32,
    @align(4) sky_0 : f32,
    @align(4) r0_0 : f32,
    @align(4) kind_0 : u32,
};

@binding(4) @group(0) var<storage, read> ps_0 : array<Particle_std430_0>;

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

@binding(1) @group(0) var<uniform> f_0 : Frame_std140_0;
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

@binding(3) @group(0) var<uniform> u_0 : FxU_std140_0;
@binding(4) @group(1) var s_cl0_0 : sampler;

@binding(16) @group(0) var hz_0 : texture_2d<f32>;

struct DustV_0
{
    @builtin(position) pos_2 : vec4<f32>,
    @location(0) uv_0 : vec2<f32>,
    @location(1) duv_0 : vec2<f32>,
    @location(2) z_1 : f32,
    @location(3) soft_0 : f32,
    @location(4) amb_0 : vec4<f32>,
    @location(5) ambdn_0 : vec3<f32>,
    @location(6) sun_1 : vec3<f32>,
    @location(7) wx_0 : vec3<f32>,
    @location(8) wy_0 : vec3<f32>,
    @location(9) haze_0 : vec3<f32>,
    @location(10) fog_1 : f32,
    @location(11) motion_0 : vec2<f32>,
    @location(12) erode_0 : f32,
    @location(13) low_0 : vec3<f32>,
};

fn DustV_x24init_0( pos_3 : vec4<f32>,  uv_1 : vec2<f32>,  duv_1 : vec2<f32>,  z_2 : f32,  soft_1 : f32,  amb_1 : vec4<f32>,  ambdn_1 : vec3<f32>,  sun_2 : vec3<f32>,  wx_1 : vec3<f32>,  wy_1 : vec3<f32>,  haze_1 : vec3<f32>,  fog_2 : f32,  motion_1 : vec2<f32>,  erode_1 : f32,  low_1 : vec3<f32>) -> DustV_0
{
    var _S1 : DustV_0;
    _S1.pos_2 = pos_3;
    _S1.uv_0 = uv_1;
    _S1.duv_0 = duv_1;
    _S1.z_1 = z_2;
    _S1.soft_0 = soft_1;
    _S1.amb_0 = amb_1;
    _S1.ambdn_0 = ambdn_1;
    _S1.sun_1 = sun_2;
    _S1.wx_0 = wx_1;
    _S1.wy_0 = wy_1;
    _S1.haze_0 = haze_1;
    _S1.fog_1 = fog_2;
    _S1.motion_0 = motion_1;
    _S1.erode_0 = erode_1;
    _S1.low_0 = low_1;
    return _S1;
}

fn vector_x24init_0( p_0 : PF3_std430_0) -> vec3<f32>
{
    return vec3<f32>(p_0.x_0, p_0.y_0, p_0.z_0);
}

fn smooth_step_0( a_0 : f32,  b_0 : f32,  x_1 : f32) -> f32
{
    var t_0 : f32 = saturate((x_1 - a_0) / (b_0 - a_0));
    return t_0 * t_0 * (3.0f - 2.0f * t_0);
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

fn _Texture_sample_0( this_0 : texture_2d<f32>,  s_0 : sampler,  p_1 : vec2<f32>,  l_1 : Level_0) -> vec4<f32>
{
    return (textureSampleLevel((this_0), (s_0), (p_1), (l_1.v_1)));
}

fn clearing_0( _S2 : vec3<f32>,  _S3 : f32) -> f32
{
    var a_1 : vec3<f32> = u_0.board0_0.xyz;
    var d_0 : vec3<f32> = u_0.board1_0.xyz - a_1;
    var s_1 : vec3<f32> = a_1 + d_0 * vec3<f32>(0.5f) + vec3<f32>(0.0f, 0.2199999988079071f, 0.0f) - f_0.eye_0.xyz;
    var L_0 : f32 = length(s_1);
    var s_2 : vec3<f32> = s_1 / vec3<f32>(L_0);
    var e_0 : vec3<f32> = _S2 - f_0.eye_0.xyz;
    var along_0 : f32 = dot(e_0, s_2);
    return mix(0.15999999642372131f, 1.0f, smooth_step_0(0.10000000149011612f, 0.55000001192092896f + _S3 * 0.5f, distance(_S2, a_1 + d_0 * vec3<f32>(saturate(dot(_S2 - a_1, d_0) / max(dot(d_0, d_0), 9.9999997473787516e-05f)))))) * (1.0f - 0.80000001192092896f * ((1.0f - smooth_step_0(0.30000001192092896f, 0.94999998807907104f + _S3, length((e_0 - s_2 * vec3<f32>(along_0)) * vec3<f32>(1.0f, 1.25f, 1.0f)))) * smooth_step_0(-0.34999999403953552f, 0.25f, L_0 - along_0)));
}

fn sun_visible_0( _S4 : texture_2d<f32>,  _S5 : vec3<f32>) -> f32
{
    var h_0 : f32 = _Texture_sample_0(_S4, s_cl0_0, ((_S5.xz - u_0.horizon_1.xy) * vec2<f32>(u_0.horizon_1.z) + vec2<f32>(0.5f)) / vec2<f32>(u_0.hsize_0.zw), level_0(0.0f)).x;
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
    return f_0.amb_up_0.xyz + f_0.amb_down_0.xyz * vec3<f32>(0.44999998807907104f) + f_0.horizon_0.xyz * vec3<f32>(0.059999998658895493f);
}

fn lamps_volume_0( _S8 : vec3<f32>) -> vec3<f32>
{
    var _S9 : vec3<f32> = vec3<f32>(0.0f);
    var _S10 : i32 = i32(f_0.wind_0.w);
    var i_0 : i32 = i32(0);
    var c_0 : vec3<f32> = _S9;
    loop
    {
        if((i_0 < _S10))
        {
        }
        else
        {
            break;
        }
        var d_1 : vec3<f32> = f_0.near_lamps_0.data_2[i_0].pos_1.xyz - _S8;
        var c_1 : vec3<f32> = c_0 + f_0.near_lamps_0.data_2[i_0].color_0.xyz * vec3<f32>(f_0.near_lamps_0.data_2[i_0].pos_1.w) / vec3<f32>((dot(d_1, d_1) + 0.25f));
        i_0 = i_0 + i32(1);
        c_0 = c_1;
    }
    return c_0;
}

fn fog_amount_0( _S11 : vec3<f32>,  _S12 : f32) -> f32
{
    var _S13 : f32 = max(_S11.y * _S12 * 0.002099999925121665f, -1.8999999761581421f);
    var g_0 : f32;
    if(((abs(_S13)) > 0.0010000000474974513f))
    {
        g_0 = (1.0f - exp(- _S13)) / _S13;
    }
    else
    {
        g_0 = 1.0f - 0.5f * _S13;
    }
    return 1.0f - exp(- f_0.fog_0.w * _S12 * g_0);
}

fn fog_color_0( _S14 : vec3<f32>) -> vec3<f32>
{
    var _S15 : f32 = max(dot(_S14, f_0.sun_dir_0.xyz), 0.0f);
    return mix(f_0.fog_0.xyz, f_0.fog_sun_0.xyz, vec3<f32>((_S15 * _S15 * _S15 * _S15 * mix(_S15, 1.0f, smooth_step_0(0.44999998807907104f, 0.89999997615814209f, f_0.misc_0.x)))));
}

fn motion_px_0( _S16 : vec4<f32>,  _S17 : vec3<f32>) -> vec2<f32>
{
    var q_0 : vec4<f32> = x2A_0(mat4x4<f32>(f_0.prev_view_proj_nj_0.data_0[i32(0)][i32(0)], f_0.prev_view_proj_nj_0.data_0[i32(0)][i32(1)], f_0.prev_view_proj_nj_0.data_0[i32(0)][i32(2)], f_0.prev_view_proj_nj_0.data_0[i32(0)][i32(3)], f_0.prev_view_proj_nj_0.data_0[i32(1)][i32(0)], f_0.prev_view_proj_nj_0.data_0[i32(1)][i32(1)], f_0.prev_view_proj_nj_0.data_0[i32(1)][i32(2)], f_0.prev_view_proj_nj_0.data_0[i32(1)][i32(3)], f_0.prev_view_proj_nj_0.data_0[i32(2)][i32(0)], f_0.prev_view_proj_nj_0.data_0[i32(2)][i32(1)], f_0.prev_view_proj_nj_0.data_0[i32(2)][i32(2)], f_0.prev_view_proj_nj_0.data_0[i32(2)][i32(3)], f_0.prev_view_proj_nj_0.data_0[i32(3)][i32(0)], f_0.prev_view_proj_nj_0.data_0[i32(3)][i32(1)], f_0.prev_view_proj_nj_0.data_0[i32(3)][i32(2)], f_0.prev_view_proj_nj_0.data_0[i32(3)][i32(3)]), vec4<f32>(_S17, 1.0f));
    var _S18 : f32 = q_0.w;
    if((_S18 < 0.05000000074505806f))
    {
        return vec2<f32>(0.0f);
    }
    return clamp((q_0.xy / vec2<f32>(_S18) - _S16.xy / vec2<f32>(_S16.w)) * vec2<f32>(0.5f, -0.5f) * f_0.viewport_0.xy, vec2<f32>(-400.0f), vec2<f32>(400.0f));
}

@vertex
fn dust_vs(@builtin(vertex_index) vid_0 : u32) -> DustV_0
{
    var _S19 : vec4<f32> = vec4<f32>(0.0f);
    var _S20 : vec2<f32> = vec2<f32>(0.0f);
    var _S21 : vec3<f32> = vec3<f32>(0.0f);
    var o_0 : DustV_0 = DustV_x24init_0(_S19, _S20, _S20, 0.0f, 0.0f, _S19, _S21, _S21, _S21, _S21, _S21, 0.0f, _S20, 0.0f, _S21);
    o_0.pos_2 = vec4<f32>(0.0f, 0.0f, -1.0f, 0.0f);
    var _S22 : Particle_std430_0 = ps_0[(u32(i32(r_0.first_0) + i32((vid_0 >> (u32(2)))) * r_0.step_0) & ((r_0.mask_0)))];
    var _S23 : f32 = _S22.age_0;
    var _S24 : f32 = _S22.life_0;
    if(((_S22.age_0) >= (_S22.life_0)))
    {
        return o_0;
    }
    var _S25 : vec3<f32> = vector_x24init_0((_S22.pos_0));
    var _S26 : vec3<f32> = vector_x24init_0((_S22.vel_0));
    var e_1 : vec3<f32> = _S25 - f_0.eye_0.xyz;
    var z_3 : f32 = dot(e_1, f_0.fwd_0.xyz);
    var _S27 : f32 = _S22.size_0;
    var R_0 : f32 = _S22.size_0 * 1.1599999666213989f;
    if((z_3 < 0.34999999403953552f))
    {
        return o_0;
    }
    var px_0 : f32 = R_0 / (z_3 * f_0.up_0.w) * f_0.viewport_0.y * 0.5f;
    var t_1 : f32 = _S23 / _S24;
    var a_2 : f32 = _S22.mass_0 * min(1.0f, pow(_S22.r0_0 / _S27, 1.1000000238418579f)) * smooth_step_0(0.0f, 0.05000000074505806f, _S23) * (1.0f - t_1) * (1.0f - t_1 * t_1);
    var _S28 : f32 = length(e_1);
    var _S29 : f32 = smooth_step_0(1.1000000238418579f, 2.7000000476837158f, _S28) * smooth_step_0(0.34999999403953552f, 0.89999997615814209f, z_3);
    var _S30 : u32 = _S22.kind_0;
    var a_3 : f32;
    if((_S22.kind_0) == u32(3))
    {
        a_3 = 1.0f - smooth_step_0(170.0f, 520.0f, px_0);
    }
    else
    {
        a_3 = 1.0f - smooth_step_0(100.0f, 270.0f, px_0);
    }
    var a_4 : f32 = a_2 * (_S29 * a_3);
    if((a_4 < 0.012000000104308128f))
    {
        return o_0;
    }
    if(_S30 == u32(0))
    {
        a_3 = a_4 * clearing_0(_S25, _S27);
    }
    else
    {
        a_3 = a_4;
    }
    if((a_3 < 0.012000000104308128f))
    {
        return o_0;
    }
    var rd_0 : vec3<f32> = e_1 / vec3<f32>(_S28);
    var sx_0 : vec3<f32> = normalize(cross(rd_0, f_0.up_0.xyz));
    var sy_0 : vec3<f32> = cross(sx_0, rd_0);
    var vs_0 : vec2<f32> = vec2<f32>(dot(_S26, sx_0), dot(_S26, sy_0));
    var vl_0 : f32 = length(vs_0);
    var _S31 : u32 = _S22.seed_0;
    var h0_0 : f32 = f32(((_S22.seed_0) & (u32(1023)))) / 1023.0f;
    var an_0 : f32 = h0_0 * 6.2831854820251465f + (h0_0 - 0.5f) * _S23 * 0.89999997615814209f;
    var _S32 : f32 = cos(an_0);
    var _S33 : f32 = sin(an_0);
    var ax_0 : vec2<f32> = vec2<f32>(_S32, _S33);
    var str_0 : f32 = 1.0f + min(vl_0 * 0.10000000149011612f, 0.89999997615814209f) * exp(- _S23 * 2.4000000953674316f);
    var q_1 : vec2<f32> = (vec2<f32>(f32((vid_0 & (u32(1)))), f32((((vid_0 >> (u32(1)))) & (u32(1))))) * vec2<f32>(2.0f) - vec2<f32>(1.0f)).yx;
    var _S34 : vec2<f32> = vec2<f32>(- _S33, _S32);
    var l_2 : vec2<f32> = ax_0 * vec2<f32>(q_1.x) + _S34 * vec2<f32>(q_1.y);
    var l_3 : vec2<f32>;
    if((vl_0 > 0.0099999997764825821f))
    {
        var d_2 : vec2<f32> = vs_0 / vec2<f32>(vl_0);
        l_3 = l_2 + d_2 * vec2<f32>(dot(l_2, d_2)) * vec2<f32>((str_0 - 1.0f));
    }
    else
    {
        l_3 = l_2;
    }
    var w_0 : vec3<f32> = _S25 + (sx_0 * vec3<f32>(l_3.x) + sy_0 * vec3<f32>(l_3.y)) * vec3<f32>(R_0);
    var _S35 : vec4<f32> = vec4<f32>(w_0, 1.0f);
    o_0.pos_2 = x2A_0(mat4x4<f32>(f_0.view_proj_0.data_0[i32(0)][i32(0)], f_0.view_proj_0.data_0[i32(0)][i32(1)], f_0.view_proj_0.data_0[i32(0)][i32(2)], f_0.view_proj_0.data_0[i32(0)][i32(3)], f_0.view_proj_0.data_0[i32(1)][i32(0)], f_0.view_proj_0.data_0[i32(1)][i32(1)], f_0.view_proj_0.data_0[i32(1)][i32(2)], f_0.view_proj_0.data_0[i32(1)][i32(3)], f_0.view_proj_0.data_0[i32(2)][i32(0)], f_0.view_proj_0.data_0[i32(2)][i32(1)], f_0.view_proj_0.data_0[i32(2)][i32(2)], f_0.view_proj_0.data_0[i32(2)][i32(3)], f_0.view_proj_0.data_0[i32(3)][i32(0)], f_0.view_proj_0.data_0[i32(3)][i32(1)], f_0.view_proj_0.data_0[i32(3)][i32(2)], f_0.view_proj_0.data_0[i32(3)][i32(3)]), _S35);
    var tile_0 : u32 = (((_S31 >> (u32(10)))) & (u32(15)));
    var flip_0 : bool = bool((((_S31 >> (u32(14)))) & (u32(1))));
    var _S36 : vec2<f32> = vec2<f32>(0.5f);
    var tuv_0 : vec2<f32> = q_1 * _S36 + _S36;
    if(flip_0)
    {
        tuv_0[i32(0)] = 1.0f - tuv_0.x;
    }
    tuv_0[i32(1)] = 1.0f - tuv_0.y;
    o_0.uv_0 = (vec2<f32>(f32((tile_0 & (u32(3)))), f32((tile_0 >> (u32(2))))) + clamp(tuv_0, vec2<f32>(0.0099999997764825821f), vec2<f32>(0.99000000953674316f))) / vec2<f32>(4.0f);
    o_0.duv_0 = (vec2<f32>(dot(w_0, sx_0), dot(w_0, sy_0)) - vec2<f32>(dot(_S25, sx_0), dot(_S25, sy_0))) * vec2<f32>(0.75f) + vec2<f32>(h0_0 * 7.3000001907348633f, h0_0 * 3.0999999046325684f) + vec2<f32>((_S23 * 0.05000000074505806f));
    o_0.z_1 = z_3;
    o_0.soft_0 = 1.0f / max(_S27 * 0.80000001192092896f, 0.059999998658895493f);
    o_0.erode_0 = 0.10000000149011612f + 0.55000001192092896f * t_1;
    var L_1 : vec3<f32> = f_0.sun_dir_0.xyz;
    var _S37 : f32 = dot(L_1, - rd_0);
    var _S38 : vec2<f32> = vec2<f32>(dot(L_1, sx_0), dot(L_1, sy_0));
    var lr_0 : vec2<f32> = vec2<f32>(dot(_S38, ax_0), dot(_S38, _S34));
    if(flip_0)
    {
        lr_0[i32(0)] = - lr_0.x;
    }
    var ww_0 : vec3<f32> = vec3<f32>(lr_0, - _S37);
    var ww_1 : vec3<f32> = ww_0 * abs(ww_0);
    o_0.wx_0 = max(ww_1, _S21);
    o_0.wy_0 = max(- ww_1, _S21);
    o_0.sun_1 = f_0.sun_color_0.xyz * vec3<f32>(sun_phase_0(rd_0)) * vec3<f32>(sun_visible_0(hz_0, _S25)) * vec3<f32>(_S22.sun_0) * vec3<f32>(3.5f);
    var am_0 : vec3<f32> = cloud_ambient_0() * vec3<f32>(1.2000000476837158f);
    var lam_0 : vec3<f32> = min(lamps_volume_0(_S25), vec3<f32>(9.0f)) * vec3<f32>(0.41999998688697815f);
    var lam_1 : vec3<f32>;
    var am_1 : vec3<f32>;
    if(((f_0.beam_0[i32(0)].w) > 0.0f))
    {
        var am_2 : vec3<f32> = am_0 * vec3<f32>(1.3999999761581421f);
        lam_1 = vec3<f32>(dot(lam_0, vec3<f32>(0.40000000596046448f, 0.44999998807907104f, 0.15000000596046448f))) * vec3<f32>(1.0f, 0.80000001192092896f, 0.62000000476837158f);
        am_1 = am_2;
    }
    else
    {
        lam_1 = lam_0;
        am_1 = am_0;
    }
    var _S39 : vec3<f32> = vec3<f32>(_S22.sky_0);
    o_0.amb_0 = vec4<f32>(am_1 * _S39 + lam_1, a_3);
    o_0.ambdn_0 = (f_0.amb_down_0.xyz * vec3<f32>(0.89999997615814209f) + am_1 * vec3<f32>(0.25f)) * _S39 + lam_1 * vec3<f32>(0.80000001192092896f);
    o_0.fog_1 = fog_amount_0(rd_0, _S28);
    o_0.haze_0 = fog_color_0(rd_0);
    o_0.motion_0 = motion_px_0(x2A_0(mat4x4<f32>(f_0.view_proj_nj_0.data_0[i32(0)][i32(0)], f_0.view_proj_nj_0.data_0[i32(0)][i32(1)], f_0.view_proj_nj_0.data_0[i32(0)][i32(2)], f_0.view_proj_nj_0.data_0[i32(0)][i32(3)], f_0.view_proj_nj_0.data_0[i32(1)][i32(0)], f_0.view_proj_nj_0.data_0[i32(1)][i32(1)], f_0.view_proj_nj_0.data_0[i32(1)][i32(2)], f_0.view_proj_nj_0.data_0[i32(1)][i32(3)], f_0.view_proj_nj_0.data_0[i32(2)][i32(0)], f_0.view_proj_nj_0.data_0[i32(2)][i32(1)], f_0.view_proj_nj_0.data_0[i32(2)][i32(2)], f_0.view_proj_nj_0.data_0[i32(2)][i32(3)], f_0.view_proj_nj_0.data_0[i32(3)][i32(0)], f_0.view_proj_nj_0.data_0[i32(3)][i32(1)], f_0.view_proj_nj_0.data_0[i32(3)][i32(2)], f_0.view_proj_nj_0.data_0[i32(3)][i32(3)]), _S35), w_0 - _S26 * vec3<f32>(u_0.drift_prev_0.w));
    o_0.low_0 = f_0.amb_up_0.xyz * vec3<f32>(0.62000000476837158f) + lam_1 * vec3<f32>(0.5f);
    if(_S30 == u32(1))
    {
        o_0.soft_0 = 8.0f;
    }
    return o_0;
}

