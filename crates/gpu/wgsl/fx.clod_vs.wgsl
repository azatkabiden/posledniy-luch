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
struct ClodV_0
{
    @builtin(position) pos_1 : vec4<f32>,
    @location(0) q_0 : vec2<f32>,
    @location(1) nuv_0 : vec2<f32>,
    @location(2) lit_0 : vec3<f32>,
    @location(3) amb_0 : vec3<f32>,
    @location(4) light_0 : vec3<f32>,
    @location(5) k_0 : vec4<f32>,
    @location(6) motion_0 : vec2<f32>,
};

fn ClodV_x24init_0( pos_2 : vec4<f32>,  q_1 : vec2<f32>,  nuv_1 : vec2<f32>,  lit_1 : vec3<f32>,  amb_1 : vec3<f32>,  light_1 : vec3<f32>,  k_1 : vec4<f32>,  motion_1 : vec2<f32>) -> ClodV_0
{
    var _S1 : ClodV_0;
    _S1.pos_1 = pos_2;
    _S1.q_0 = q_1;
    _S1.nuv_0 = nuv_1;
    _S1.lit_0 = lit_1;
    _S1.amb_0 = amb_1;
    _S1.light_0 = light_1;
    _S1.k_0 = k_1;
    _S1.motion_0 = motion_1;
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

fn x2A_1( m_1 : mat2x2<f32>,  v_1 : vec2<f32>) -> vec2<f32>
{
    return (((m_1) * (v_1)));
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
    var q_2 : vec2<f32> = (_S10 - u_0.hmap_0.xy) * vec2<f32>(u_0.hmap_0.z);
    var fl_0 : vec2<f32> = floor(q_2);
    var t_1 : vec2<f32> = q_2 - fl_0;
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

fn glow_color_0() -> vec3<f32>
{
    return f_0.horizon_1.xyz * vec3<f32>(0.62000000476837158f) + f_0.glow_0.xyz * vec3<f32>(0.55000001192092896f) + f_0.sun_color_0.xyz * vec3<f32>(0.15999999642372131f);
}

fn cloud_ambient_0() -> vec3<f32>
{
    return f_0.amb_up_0.xyz + f_0.amb_down_0.xyz * vec3<f32>(0.44999998807907104f) + f_0.horizon_1.xyz * vec3<f32>(0.059999998658895493f);
}

fn fog_color_0( _S17 : vec3<f32>) -> vec3<f32>
{
    var _S18 : f32 = max(dot(_S17, f_0.sun_dir_0.xyz), 0.0f);
    return mix(f_0.fog_0.xyz, f_0.fog_sun_0.xyz, vec3<f32>((_S18 * _S18 * _S18 * _S18 * mix(_S18, 1.0f, smooth_step_0(0.44999998807907104f, 0.89999997615814209f, f_0.misc_0.x)))));
}

fn motion_px_0( _S19 : vec4<f32>,  _S20 : vec3<f32>) -> vec2<f32>
{
    var q_3 : vec4<f32> = x2A_0(mat4x4<f32>(f_0.prev_view_proj_nj_0.data_0[i32(0)][i32(0)], f_0.prev_view_proj_nj_0.data_0[i32(0)][i32(1)], f_0.prev_view_proj_nj_0.data_0[i32(0)][i32(2)], f_0.prev_view_proj_nj_0.data_0[i32(0)][i32(3)], f_0.prev_view_proj_nj_0.data_0[i32(1)][i32(0)], f_0.prev_view_proj_nj_0.data_0[i32(1)][i32(1)], f_0.prev_view_proj_nj_0.data_0[i32(1)][i32(2)], f_0.prev_view_proj_nj_0.data_0[i32(1)][i32(3)], f_0.prev_view_proj_nj_0.data_0[i32(2)][i32(0)], f_0.prev_view_proj_nj_0.data_0[i32(2)][i32(1)], f_0.prev_view_proj_nj_0.data_0[i32(2)][i32(2)], f_0.prev_view_proj_nj_0.data_0[i32(2)][i32(3)], f_0.prev_view_proj_nj_0.data_0[i32(3)][i32(0)], f_0.prev_view_proj_nj_0.data_0[i32(3)][i32(1)], f_0.prev_view_proj_nj_0.data_0[i32(3)][i32(2)], f_0.prev_view_proj_nj_0.data_0[i32(3)][i32(3)]), vec4<f32>(_S20, 1.0f));
    var _S21 : f32 = q_3.w;
    if((_S21 < 0.05000000074505806f))
    {
        return vec2<f32>(0.0f);
    }
    return clamp((q_3.xy / vec2<f32>(_S21) - _S19.xy / vec2<f32>(_S19.w)) * vec2<f32>(0.5f, -0.5f) * f_0.viewport_0.xy, vec2<f32>(-400.0f), vec2<f32>(400.0f));
}

@vertex
fn clod_vs(@builtin(vertex_index) vid_1 : u32) -> ClodV_0
{
    var _S22 : vec4<f32> = vec4<f32>(0.0f);
    var _S23 : vec2<f32> = vec2<f32>(0.0f);
    var _S24 : vec3<f32> = vec3<f32>(0.0f);
    var o_0 : ClodV_0 = ClodV_x24init_0(_S22, _S23, _S23, _S24, _S24, _S24, _S22, _S23);
    o_0.pos_1 = vec4<f32>(0.0f, 0.0f, -1.0f, 0.0f);
    var i_2 : u32 = (vid_1 >> (u32(2)));
    var r_0 : vec4<f32> = rnd4_0(i_2, u32(81));
    var T_0 : f32 = 0.89999997615814209f + 1.2999999523162842f * r_0.x;
    var cyc_0 : f32 = a_0.clock_0.y / T_0 + r_0.y;
    var s_1 : f32 = fract(cyc_0);
    var q_4 : vec4<f32> = rnd4_0(i_2 + u32(977) * u32(floor(cyc_0)), u32(82));
    var _S25 : f32 = q_4.x;
    var lat_0 : f32 = _S25 * 2.0f - 1.0f;
    var fw_0 : vec3<f32> = a_0.dir_0.xyz;
    var _S26 : f32 = q_4.y;
    var hop_0 : f32 = (1.2000000476837158f + 5.5f * _S26 * _S26) * saturate(a_0.size_0.y / 9.0f);
    var _S27 : f32 = q_4.z;
    var _S28 : f32 = 4.0f + 11.0f * _S27;
    var _S29 : f32 = q_4.w;
    var _S30 : vec3<f32> = a_0.front_0.xyz + vec3<f32>(fw_0.z, 0.0f, - fw_0.x) * vec3<f32>((lat_0 * a_0.size_0.x + (_S29 - 0.5f) * 5.0f * s_1)) + fw_0 * vec3<f32>((av_arm_0(lat_0) + (av_noise_0(vec2<f32>(lat_0 * 3.0999999046325684f + a_0.clock_0.x * 0.012000000104308128f, a_0.clock_0.y * 0.25f)) - 0.5f) * 11.0f - lat_0 * lat_0 * 9.0f * (1.0f - a_0.more_0.x) - 3.0f + _S28 * s_1));
    var c_1 : vec3<f32> = _S30;
    var rad_0 : f32 = mix(0.035000000149011612f, 0.41999998688697815f, pow(_S29, 7.0f)) * mix(0.60000002384185791f, 1.0f, a_0.size_0.z);
    var _S31 : f32 = 4.0f * hop_0;
    c_1[i32(1)] = height_fast_0(hm_0, _S30.xz) + rad_0 * 0.60000002384185791f + _S31 * s_1 * (1.0f - s_1);
    var e_0 : vec3<f32> = c_1 - f_0.eye_0.xyz;
    var z_0 : f32 = dot(e_0, f_0.fwd_0.xyz);
    var dist_0 : f32 = length(e_0);
    var _S32 : bool;
    if((z_0 < 0.60000002384185791f))
    {
        _S32 = true;
    }
    else
    {
        _S32 = ((a_0.size_0.z) < 0.15000000596046448f);
    }
    if(_S32)
    {
        return o_0;
    }
    var rd_0 : vec3<f32> = e_0 / vec3<f32>(dist_0);
    var sx_0 : vec3<f32> = normalize(cross(rd_0, f_0.up_0.xyz));
    var sy_0 : vec3<f32> = cross(sx_0, rd_0);
    var px_0 : f32 = rad_0 / (z_0 * f_0.up_0.w) * f_0.viewport_0.y * 0.5f;
    var al_0 : f32 = min(px_0 * px_0 * 1.6000000238418579f, 1.0f) * smooth_step_0(0.0f, 0.10000000149011612f, s_1) * (1.0f - smooth_step_0(0.93000000715255737f, 1.0f, s_1)) * smooth_step_0(2.0f, 6.0f, z_0) * smooth_step_0(0.15000000596046448f, 0.5f, a_0.size_0.z) * (1.0f - smooth_step_0(26.0f, 60.0f, px_0));
    if((al_0 < 0.019999999552965164f))
    {
        return o_0;
    }
    var R_0 : f32 = max(px_0, 0.80000001192092896f) / px_0 * rad_0;
    var k_2 : vec2<f32> = corner_0(vid_1);
    o_0.q_0 = k_2;
    var w_0 : vec3<f32> = c_1 + (sx_0 * vec3<f32>(k_2.x) + sy_0 * vec3<f32>(k_2.y)) * vec3<f32>(R_0) * vec3<f32>(1.1200000047683716f);
    var _S33 : vec4<f32> = vec4<f32>(w_0, 1.0f);
    o_0.pos_1 = x2A_0(mat4x4<f32>(f_0.view_proj_0.data_0[i32(0)][i32(0)], f_0.view_proj_0.data_0[i32(0)][i32(1)], f_0.view_proj_0.data_0[i32(0)][i32(2)], f_0.view_proj_0.data_0[i32(0)][i32(3)], f_0.view_proj_0.data_0[i32(1)][i32(0)], f_0.view_proj_0.data_0[i32(1)][i32(1)], f_0.view_proj_0.data_0[i32(1)][i32(2)], f_0.view_proj_0.data_0[i32(1)][i32(3)], f_0.view_proj_0.data_0[i32(2)][i32(0)], f_0.view_proj_0.data_0[i32(2)][i32(1)], f_0.view_proj_0.data_0[i32(2)][i32(2)], f_0.view_proj_0.data_0[i32(2)][i32(3)], f_0.view_proj_0.data_0[i32(3)][i32(0)], f_0.view_proj_0.data_0[i32(3)][i32(1)], f_0.view_proj_0.data_0[i32(3)][i32(2)], f_0.view_proj_0.data_0[i32(3)][i32(3)]), _S33);
    var an_0 : f32 = _S27 * 6.2800002098083496f + s_1 * (_S25 - 0.5f) * 9.0f;
    var _S34 : f32 = cos(an_0);
    var _S35 : f32 = sin(an_0);
    o_0.nuv_0 = x2A_1(mat2x2<f32>(vec2<f32>(_S34, _S35), vec2<f32>(- _S35, _S34)), k_2) * vec2<f32>(0.10000000149011612f) + q_4.xy * vec2<f32>(5.0f);
    var _S36 : vec3<f32> = glow_dir_0();
    o_0.light_0 = vec3<f32>(dot(_S36, sx_0), dot(_S36, sy_0), - dot(_S36, rd_0));
    var _S37 : f32 = fog_amount_0(rd_0, dist_0);
    var _S38 : vec3<f32> = glow_color_0();
    var _S39 : vec3<f32> = vec3<f32>((1.0f - _S37));
    o_0.lit_0 = _S38 * vec3<f32>(0.34000000357627869f) * _S39;
    o_0.amb_0 = mix(cloud_ambient_0() * vec3<f32>(0.80000001192092896f, 0.86000001430511475f, 1.0f), fog_color_0(rd_0), vec3<f32>(_S37)) + _S38 * vec3<f32>(0.55000001192092896f) * vec3<f32>(pow(max(dot(rd_0, _S36), 0.0f), 3.0f)) * _S39;
    o_0.k_0 = vec4<f32>(_S26 * 6.2800002098083496f, al_0, 0.0f, 0.0f);
    o_0.motion_0 = motion_px_0(x2A_0(mat4x4<f32>(f_0.view_proj_nj_0.data_0[i32(0)][i32(0)], f_0.view_proj_nj_0.data_0[i32(0)][i32(1)], f_0.view_proj_nj_0.data_0[i32(0)][i32(2)], f_0.view_proj_nj_0.data_0[i32(0)][i32(3)], f_0.view_proj_nj_0.data_0[i32(1)][i32(0)], f_0.view_proj_nj_0.data_0[i32(1)][i32(1)], f_0.view_proj_nj_0.data_0[i32(1)][i32(2)], f_0.view_proj_nj_0.data_0[i32(1)][i32(3)], f_0.view_proj_nj_0.data_0[i32(2)][i32(0)], f_0.view_proj_nj_0.data_0[i32(2)][i32(1)], f_0.view_proj_nj_0.data_0[i32(2)][i32(2)], f_0.view_proj_nj_0.data_0[i32(2)][i32(3)], f_0.view_proj_nj_0.data_0[i32(3)][i32(0)], f_0.view_proj_nj_0.data_0[i32(3)][i32(1)], f_0.view_proj_nj_0.data_0[i32(3)][i32(2)], f_0.view_proj_nj_0.data_0[i32(3)][i32(3)]), _S33), w_0 - (fw_0 * vec3<f32>((a_0.dir_0.w + _S28 / T_0)) + vec3<f32>(0.0f, _S31 * (1.0f - 2.0f * s_1) / T_0, 0.0f)) * vec3<f32>(u_0.drift_prev_0.w));
    return o_0;
}

