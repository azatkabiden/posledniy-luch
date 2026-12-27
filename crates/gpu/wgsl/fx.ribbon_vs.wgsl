struct AirU_std140_0
{
    @align(16) box_0 : f32,
    @align(4) amount_0 : f32,
    @align(8) sway_0 : f32,
    @align(4) salt_0 : u32,
    @align(16) count_0 : u32,
    @align(4) kind_0 : u32,
    @align(8) streak_0 : f32,
    @align(4) _0 : f32,
};

@binding(2) @group(0) var<uniform> a_0 : AirU_std140_0;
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
@binding(17) @group(0) var hm_0 : texture_2d<f32>;

@binding(4) @group(1) var s_cl0_0 : sampler;

@binding(16) @group(0) var hz_0 : texture_2d<f32>;

struct RibbonV_0
{
    @builtin(position) pos_1 : vec4<f32>,
    @location(0) uv_0 : vec2<f32>,
    @location(1) nuv_0 : vec2<f32>,
    @location(2) z_0 : f32,
    @location(3) c_0 : vec4<f32>,
    @location(4) motion_0 : vec2<f32>,
};

fn RibbonV_x24init_0( pos_2 : vec4<f32>,  uv_1 : vec2<f32>,  nuv_1 : vec2<f32>,  z_1 : f32,  c_1 : vec4<f32>,  motion_1 : vec2<f32>) -> RibbonV_0
{
    var _S1 : RibbonV_0;
    _S1.pos_1 = pos_2;
    _S1.uv_0 = uv_1;
    _S1.nuv_0 = nuv_1;
    _S1.z_0 = z_1;
    _S1.c_0 = c_1;
    _S1.motion_0 = motion_1;
    return _S1;
}

fn hu_0( x_0 : u32) -> u32
{
    var _S2 : u32 = ((x_0 ^ (((x_0 >> (u32(16))))))) * u32(2146121005);
    var _S3 : u32 = ((_S2 ^ (((_S2 >> (u32(15))))))) * u32(2221713035);
    return (_S3 ^ (((_S3 >> (u32(16))))));
}

fn rnd4_0( i_0 : u32,  salt_1 : u32) -> vec4<f32>
{
    var a_1 : u32 = hu_0(i_0 * u32(1597334673) + salt_1 * u32(3812015801) + u32(77));
    var b_0 : u32 = hu_0(a_1 + u32(11));
    var c_2 : u32 = hu_0(b_0 + u32(11));
    return vec4<f32>(f32(a_1), f32(b_0), f32(c_2), f32(hu_0(c_2 + u32(11)))) * vec4<f32>(2.32830643653869629e-10f);
}

fn corner_0( vid_0 : u32) -> vec2<f32>
{
    return vec2<f32>(f32((vid_0 & (u32(1)))), f32((((vid_0 >> (u32(1)))) & (u32(1))))) * vec2<f32>(2.0f) - vec2<f32>(1.0f);
}

fn _Texture_read_0( this_0 : texture_2d<f32>,  p_0 : vec2<u32>) -> vec4<f32>
{
    var _S4 : vec3<i32> = vec3<i32>(vec2<i32>(p_0), i32(0));
    return (textureLoad((this_0), ((_S4)).xy, ((_S4)).z));
}

fn smooth_step_0( a_2 : f32,  b_1 : f32,  x_1 : f32) -> f32
{
    var t_0 : f32 = saturate((x_1 - a_2) / (b_1 - a_2));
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

fn _Texture_sample_0( this_1 : texture_2d<f32>,  s_0 : sampler,  p_1 : vec2<f32>,  l_1 : Level_0) -> vec4<f32>
{
    return (textureSampleLevel((this_1), (s_0), (p_1), (l_1.v_1)));
}

fn height_fast_0( _S5 : texture_2d<f32>,  _S6 : vec2<f32>) -> f32
{
    var q_0 : vec2<f32> = (_S6 - u_0.hmap_0.xy) * vec2<f32>(u_0.hmap_0.z);
    var fl_0 : vec2<f32> = floor(q_0);
    var t_1 : vec2<f32> = q_0 - fl_0;
    var _S7 : vec2<i32> = vec2<i32>(fl_0);
    var hi_0 : vec2<i32> = u_0.hsize_0.xy - vec2<i32>(i32(1));
    var _S8 : vec2<i32> = vec2<i32>(i32(0));
    var _S9 : f32 = t_1.x;
    return mix(mix(_Texture_read_0(_S5, vec2<u32>(clamp(_S7, _S8, hi_0))).x, _Texture_read_0(_S5, vec2<u32>(clamp(_S7 + vec2<i32>(i32(1), i32(0)), _S8, hi_0))).x, _S9), mix(_Texture_read_0(_S5, vec2<u32>(clamp(_S7 + vec2<i32>(i32(0), i32(1)), _S8, hi_0))).x, _Texture_read_0(_S5, vec2<u32>(clamp(_S7 + vec2<i32>(i32(1), i32(1)), _S8, hi_0))).x, _S9), t_1.y);
}

fn sun_visible_0( _S10 : texture_2d<f32>,  _S11 : vec3<f32>) -> f32
{
    var h_0 : f32 = _Texture_sample_0(_S10, s_cl0_0, ((_S11.xz - u_0.horizon_1.xy) * vec2<f32>(u_0.horizon_1.z) + vec2<f32>(0.5f)) / vec2<f32>(u_0.hsize_0.zw), level_0(0.0f)).x;
    return smooth_step_0(h_0 - 0.012000000104308128f, h_0 + 0.012000000104308128f, f_0.sun_dir_0.w);
}

fn sun_phase_0( _S12 : vec3<f32>) -> f32
{
    var _S13 : f32 = max(dot(_S12, f_0.sun_dir_0.xyz), 0.0f);
    var s2_0 : f32 = _S13 * _S13;
    return 0.10000000149011612f + 0.41999998688697815f * s2_0 * s2_0 * s2_0;
}

fn cloud_ambient_0() -> vec3<f32>
{
    return f_0.amb_up_0.xyz + f_0.amb_down_0.xyz * vec3<f32>(0.44999998807907104f) + f_0.horizon_0.xyz * vec3<f32>(0.059999998658895493f);
}

fn lamps_volume_0( _S14 : vec3<f32>) -> vec3<f32>
{
    var _S15 : vec3<f32> = vec3<f32>(0.0f);
    var _S16 : i32 = i32(f_0.wind_0.w);
    var i_1 : i32 = i32(0);
    var c_3 : vec3<f32> = _S15;
    loop
    {
        if((i_1 < _S16))
        {
        }
        else
        {
            break;
        }
        var d_0 : vec3<f32> = f_0.near_lamps_0.data_2[i_1].pos_0.xyz - _S14;
        var c_4 : vec3<f32> = c_3 + f_0.near_lamps_0.data_2[i_1].color_0.xyz * vec3<f32>(f_0.near_lamps_0.data_2[i_1].pos_0.w) / vec3<f32>((dot(d_0, d_0) + 0.25f));
        i_1 = i_1 + i32(1);
        c_3 = c_4;
    }
    return c_3;
}

fn fog_color_0( _S17 : vec3<f32>) -> vec3<f32>
{
    var _S18 : f32 = max(dot(_S17, f_0.sun_dir_0.xyz), 0.0f);
    return mix(f_0.fog_0.xyz, f_0.fog_sun_0.xyz, vec3<f32>((_S18 * _S18 * _S18 * _S18 * mix(_S18, 1.0f, smooth_step_0(0.44999998807907104f, 0.89999997615814209f, f_0.misc_0.x)))));
}

fn fog_amount_0( _S19 : vec3<f32>,  _S20 : f32) -> f32
{
    var _S21 : f32 = max(_S19.y * _S20 * 0.002099999925121665f, -1.8999999761581421f);
    var g_0 : f32;
    if(((abs(_S21)) > 0.0010000000474974513f))
    {
        g_0 = (1.0f - exp(- _S21)) / _S21;
    }
    else
    {
        g_0 = 1.0f - 0.5f * _S21;
    }
    return 1.0f - exp(- f_0.fog_0.w * _S20 * g_0);
}

fn motion_px_0( _S22 : vec4<f32>,  _S23 : vec3<f32>) -> vec2<f32>
{
    var q_1 : vec4<f32> = x2A_0(mat4x4<f32>(f_0.prev_view_proj_nj_0.data_0[i32(0)][i32(0)], f_0.prev_view_proj_nj_0.data_0[i32(0)][i32(1)], f_0.prev_view_proj_nj_0.data_0[i32(0)][i32(2)], f_0.prev_view_proj_nj_0.data_0[i32(0)][i32(3)], f_0.prev_view_proj_nj_0.data_0[i32(1)][i32(0)], f_0.prev_view_proj_nj_0.data_0[i32(1)][i32(1)], f_0.prev_view_proj_nj_0.data_0[i32(1)][i32(2)], f_0.prev_view_proj_nj_0.data_0[i32(1)][i32(3)], f_0.prev_view_proj_nj_0.data_0[i32(2)][i32(0)], f_0.prev_view_proj_nj_0.data_0[i32(2)][i32(1)], f_0.prev_view_proj_nj_0.data_0[i32(2)][i32(2)], f_0.prev_view_proj_nj_0.data_0[i32(2)][i32(3)], f_0.prev_view_proj_nj_0.data_0[i32(3)][i32(0)], f_0.prev_view_proj_nj_0.data_0[i32(3)][i32(1)], f_0.prev_view_proj_nj_0.data_0[i32(3)][i32(2)], f_0.prev_view_proj_nj_0.data_0[i32(3)][i32(3)]), vec4<f32>(_S23, 1.0f));
    var _S24 : f32 = q_1.w;
    if((_S24 < 0.05000000074505806f))
    {
        return vec2<f32>(0.0f);
    }
    return clamp((q_1.xy / vec2<f32>(_S24) - _S22.xy / vec2<f32>(_S22.w)) * vec2<f32>(0.5f, -0.5f) * f_0.viewport_0.xy, vec2<f32>(-400.0f), vec2<f32>(400.0f));
}

@vertex
fn ribbon_vs(@builtin(vertex_index) vid_1 : u32) -> RibbonV_0
{
    var _S25 : vec4<f32> = vec4<f32>(0.0f);
    var _S26 : vec2<f32> = vec2<f32>(0.0f);
    var o_0 : RibbonV_0 = RibbonV_x24init_0(_S25, _S26, _S26, 0.0f, _S25, _S26);
    o_0.pos_1 = vec4<f32>(0.0f, 0.0f, -1.0f, 0.0f);
    var i_2 : u32 = (vid_1 >> (u32(2)));
    var r_0 : vec4<f32> = rnd4_0(i_2, a_0.salt_0);
    var r2_0 : vec4<f32> = rnd4_0(i_2, a_0.salt_0 + u32(5));
    var _S27 : f32 = r_0.w;
    var _S28 : vec2<f32> = (f_0.eye_0.xyz + f_0.fwd_0.xyz * vec3<f32>(a_0.box_0) * vec3<f32>(0.41999998688697815f)).xz;
    var _S29 : vec2<f32> = vec2<f32>(0.5f);
    var q_2 : vec2<f32> = fract(r_0.xy + (u_0.ground_0.xz * vec2<f32>((0.5f + 0.34999999403953552f * _S27)) - _S28) / vec2<f32>(a_0.box_0)) - _S29;
    var wd_0 : vec2<f32> = normalize(u_0.wind_1.xz + vec2<f32>(0.0010000000474974513f, 0.0f));
    var k_0 : vec2<f32> = corner_0(vid_1);
    var len_0 : f32 = mix(3.5f, 8.0f, r2_0.x);
    var hgt_0 : f32 = mix(0.15999999642372131f, 0.41999998688697815f, r2_0.y);
    var _S30 : f32 = k_0.x;
    var e2_0 : vec2<f32> = _S28 + q_2 * vec2<f32>(a_0.box_0) + wd_0 * vec2<f32>(_S30) * vec2<f32>(len_0) * _S29;
    var _S31 : f32 = k_0.y;
    var w_0 : vec3<f32> = vec3<f32>(e2_0.x, height_fast_0(hm_0, e2_0) + hgt_0 * (0.5f + _S31 * 0.62000000476837158f), e2_0.y);
    var e_0 : vec3<f32> = w_0 - f_0.eye_0.xyz;
    var dist_0 : f32 = length(e_0);
    var rd_0 : vec3<f32> = e_0 / vec3<f32>(dist_0);
    var z_2 : f32 = dot(e_0, f_0.fwd_0.xyz);
    if((z_2 < 0.5f))
    {
        return o_0;
    }
    var al_0 : f32 = a_0.amount_0 * 0.41999998688697815f * smooth_step_0(0.05000000074505806f, 0.34999999403953552f, 1.0f - abs(dot(normalize(vec2<f32>(rd_0.x, rd_0.z)), wd_0))) * smooth_step_0(2.5f, 7.0f, dist_0) * (1.0f - smooth_step_0(0.30000001192092896f, 0.5f, max(abs(q_2.x), abs(q_2.y)))) * smooth_step_0(0.25f, 0.69999998807907104f, 0.5f + 0.5f * sin(u_0.wind_1.w * (0.34999999403953552f + 0.40000000596046448f * r2_0.z) + r2_0.w * 6.2800002098083496f));
    if((al_0 < 0.0040000001899898052f))
    {
        return o_0;
    }
    var _S32 : vec4<f32> = vec4<f32>(w_0, 1.0f);
    o_0.pos_1 = x2A_0(mat4x4<f32>(f_0.view_proj_0.data_0[i32(0)][i32(0)], f_0.view_proj_0.data_0[i32(0)][i32(1)], f_0.view_proj_0.data_0[i32(0)][i32(2)], f_0.view_proj_0.data_0[i32(0)][i32(3)], f_0.view_proj_0.data_0[i32(1)][i32(0)], f_0.view_proj_0.data_0[i32(1)][i32(1)], f_0.view_proj_0.data_0[i32(1)][i32(2)], f_0.view_proj_0.data_0[i32(1)][i32(3)], f_0.view_proj_0.data_0[i32(2)][i32(0)], f_0.view_proj_0.data_0[i32(2)][i32(1)], f_0.view_proj_0.data_0[i32(2)][i32(2)], f_0.view_proj_0.data_0[i32(2)][i32(3)], f_0.view_proj_0.data_0[i32(3)][i32(0)], f_0.view_proj_0.data_0[i32(3)][i32(1)], f_0.view_proj_0.data_0[i32(3)][i32(2)], f_0.view_proj_0.data_0[i32(3)][i32(3)]), _S32);
    o_0.uv_0 = k_0;
    o_0.z_0 = z_2;
    o_0.nuv_0 = vec2<f32>(_S30 * len_0 * 0.5f * 0.15999999642372131f - u_0.wind_1.w * 0.34999999403953552f + r_0.z * 9.0f, _S31 * 0.5f * hgt_0 * 1.1000000238418579f + _S27 * 5.0f);
    o_0.c_0 = vec4<f32>(mix(f_0.sun_color_0.xyz * vec3<f32>(sun_visible_0(hz_0, w_0)) * vec3<f32>(sun_phase_0(rd_0)) + cloud_ambient_0() * vec3<f32>(1.25f) + lamps_volume_0(w_0) * vec3<f32>(0.20000000298023224f), fog_color_0(rd_0), vec3<f32>(fog_amount_0(rd_0, dist_0))), al_0);
    o_0.motion_0 = motion_px_0(x2A_0(mat4x4<f32>(f_0.view_proj_nj_0.data_0[i32(0)][i32(0)], f_0.view_proj_nj_0.data_0[i32(0)][i32(1)], f_0.view_proj_nj_0.data_0[i32(0)][i32(2)], f_0.view_proj_nj_0.data_0[i32(0)][i32(3)], f_0.view_proj_nj_0.data_0[i32(1)][i32(0)], f_0.view_proj_nj_0.data_0[i32(1)][i32(1)], f_0.view_proj_nj_0.data_0[i32(1)][i32(2)], f_0.view_proj_nj_0.data_0[i32(1)][i32(3)], f_0.view_proj_nj_0.data_0[i32(2)][i32(0)], f_0.view_proj_nj_0.data_0[i32(2)][i32(1)], f_0.view_proj_nj_0.data_0[i32(2)][i32(2)], f_0.view_proj_nj_0.data_0[i32(2)][i32(3)], f_0.view_proj_nj_0.data_0[i32(3)][i32(0)], f_0.view_proj_nj_0.data_0[i32(3)][i32(1)], f_0.view_proj_nj_0.data_0[i32(3)][i32(2)], f_0.view_proj_nj_0.data_0[i32(3)][i32(3)]), _S32), w_0 - vec3<f32>(wd_0.x, 0.0f, wd_0.y) * vec3<f32>(length(u_0.wind_1.xz)) * vec3<f32>(1.1000000238418579f) * vec3<f32>(u_0.drift_prev_0.w));
    return o_0;
}

