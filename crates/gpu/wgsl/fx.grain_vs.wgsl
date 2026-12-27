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

struct GrainV_0
{
    @builtin(position) pos_2 : vec4<f32>,
    @location(0) q_0 : vec2<f32>,
    @location(1) c_0 : vec4<f32>,
    @location(2) asp_0 : f32,
    @location(3) shape_0 : vec4<f32>,
    @location(4) light_0 : vec3<f32>,
};

fn GrainV_x24init_0( pos_3 : vec4<f32>,  q_1 : vec2<f32>,  c_1 : vec4<f32>,  asp_1 : f32,  shape_1 : vec4<f32>,  light_1 : vec3<f32>) -> GrainV_0
{
    var _S1 : GrainV_0;
    _S1.pos_2 = pos_3;
    _S1.q_0 = q_1;
    _S1.c_0 = c_1;
    _S1.asp_0 = asp_1;
    _S1.shape_0 = shape_1;
    _S1.light_0 = light_1;
    return _S1;
}

fn vector_x24init_0( p_0 : PF3_std430_0) -> vec3<f32>
{
    return vec3<f32>(p_0.x_0, p_0.y_0, p_0.z_0);
}

fn x2A_0( m_0 : mat4x4<f32>,  v_0 : vec4<f32>) -> vec4<f32>
{
    return (((m_0) * (v_0)));
}

fn smooth_step_0( a_0 : f32,  b_0 : f32,  x_1 : f32) -> f32
{
    var t_0 : f32 = saturate((x_1 - a_0) / (b_0 - a_0));
    return t_0 * t_0 * (3.0f - 2.0f * t_0);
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

fn motion_px_0( _S2 : vec4<f32>,  _S3 : vec3<f32>) -> vec2<f32>
{
    var q_2 : vec4<f32> = x2A_0(mat4x4<f32>(f_0.prev_view_proj_nj_0.data_0[i32(0)][i32(0)], f_0.prev_view_proj_nj_0.data_0[i32(0)][i32(1)], f_0.prev_view_proj_nj_0.data_0[i32(0)][i32(2)], f_0.prev_view_proj_nj_0.data_0[i32(0)][i32(3)], f_0.prev_view_proj_nj_0.data_0[i32(1)][i32(0)], f_0.prev_view_proj_nj_0.data_0[i32(1)][i32(1)], f_0.prev_view_proj_nj_0.data_0[i32(1)][i32(2)], f_0.prev_view_proj_nj_0.data_0[i32(1)][i32(3)], f_0.prev_view_proj_nj_0.data_0[i32(2)][i32(0)], f_0.prev_view_proj_nj_0.data_0[i32(2)][i32(1)], f_0.prev_view_proj_nj_0.data_0[i32(2)][i32(2)], f_0.prev_view_proj_nj_0.data_0[i32(2)][i32(3)], f_0.prev_view_proj_nj_0.data_0[i32(3)][i32(0)], f_0.prev_view_proj_nj_0.data_0[i32(3)][i32(1)], f_0.prev_view_proj_nj_0.data_0[i32(3)][i32(2)], f_0.prev_view_proj_nj_0.data_0[i32(3)][i32(3)]), vec4<f32>(_S3, 1.0f));
    var _S4 : f32 = q_2.w;
    if((_S4 < 0.05000000074505806f))
    {
        return vec2<f32>(0.0f);
    }
    return clamp((q_2.xy / vec2<f32>(_S4) - _S2.xy / vec2<f32>(_S2.w)) * vec2<f32>(0.5f, -0.5f) * f_0.viewport_0.xy, vec2<f32>(-400.0f), vec2<f32>(400.0f));
}

fn ghost_px_0( _S5 : vec3<f32>,  _S6 : vec2<f32>) -> vec2<f32>
{
    var far_0 : vec3<f32> = f_0.eye_0.xyz + (_S5 - f_0.eye_0.xyz) * vec3<f32>(10000.0f);
    return _S6 - motion_px_0(x2A_0(mat4x4<f32>(f_0.view_proj_nj_0.data_0[i32(0)][i32(0)], f_0.view_proj_nj_0.data_0[i32(0)][i32(1)], f_0.view_proj_nj_0.data_0[i32(0)][i32(2)], f_0.view_proj_nj_0.data_0[i32(0)][i32(3)], f_0.view_proj_nj_0.data_0[i32(1)][i32(0)], f_0.view_proj_nj_0.data_0[i32(1)][i32(1)], f_0.view_proj_nj_0.data_0[i32(1)][i32(2)], f_0.view_proj_nj_0.data_0[i32(1)][i32(3)], f_0.view_proj_nj_0.data_0[i32(2)][i32(0)], f_0.view_proj_nj_0.data_0[i32(2)][i32(1)], f_0.view_proj_nj_0.data_0[i32(2)][i32(2)], f_0.view_proj_nj_0.data_0[i32(2)][i32(3)], f_0.view_proj_nj_0.data_0[i32(3)][i32(0)], f_0.view_proj_nj_0.data_0[i32(3)][i32(1)], f_0.view_proj_nj_0.data_0[i32(3)][i32(2)], f_0.view_proj_nj_0.data_0[i32(3)][i32(3)]), vec4<f32>(far_0, 1.0f)), far_0);
}

fn capsule_0( _S7 : ptr<function, GrainV_0>,  _S8 : u32,  _S9 : vec4<f32>,  _S10 : vec2<f32>,  _S11 : f32,  _S12 : f32,  _S13 : f32)
{
    var _S14 : vec4<f32> = _S9;
    var w_0 : f32 = _S12 + 0.75f;
    var x_2 : f32 = mix(- _S11 - 0.5f, max(_S11, min(_S13, 80.0f) + _S12) + 0.5f, f32((_S8 & (u32(1)))));
    var y_1 : f32 = mix(- w_0, w_0, f32((((_S8 >> (u32(1)))) & (u32(1)))));
    var _S15 : vec2<f32> = _S9.xy + (_S10 * vec2<f32>(x_2) + vec2<f32>(- _S10.y, _S10.x) * vec2<f32>(y_1)) * vec2<f32>(2.0f, -2.0f) * f_0.viewport_0.zw * vec2<f32>(_S9.w);
    _S14.x = _S15.x;
    _S14.y = _S15.y;
    (*_S7).pos_2 = _S14;
    (*_S7).q_0 = vec2<f32>(x_2, y_1) / vec2<f32>(w_0);
    (*_S7).asp_0 = (_S11 + 0.5f) / w_0;
    return;
}

fn sun_visible_0( _S16 : texture_2d<f32>,  _S17 : vec3<f32>) -> f32
{
    var h_0 : f32 = _Texture_sample_0(_S16, s_cl0_0, ((_S17.xz - u_0.horizon_1.xy) * vec2<f32>(u_0.horizon_1.z) + vec2<f32>(0.5f)) / vec2<f32>(u_0.hsize_0.zw), level_0(0.0f)).x;
    return smooth_step_0(h_0 - 0.012000000104308128f, h_0 + 0.012000000104308128f, f_0.sun_dir_0.w);
}

fn sun_phase_0( _S18 : vec3<f32>) -> f32
{
    var _S19 : f32 = max(dot(_S18, f_0.sun_dir_0.xyz), 0.0f);
    var s2_0 : f32 = _S19 * _S19;
    return 0.10000000149011612f + 0.41999998688697815f * s2_0 * s2_0 * s2_0;
}

fn cloud_ambient_0() -> vec3<f32>
{
    return f_0.amb_up_0.xyz + f_0.amb_down_0.xyz * vec3<f32>(0.44999998807907104f) + f_0.horizon_0.xyz * vec3<f32>(0.059999998658895493f);
}

fn lamps_volume_0( _S20 : vec3<f32>) -> vec3<f32>
{
    var _S21 : vec3<f32> = vec3<f32>(0.0f);
    var _S22 : i32 = i32(f_0.wind_0.w);
    var i_0 : i32 = i32(0);
    var c_2 : vec3<f32> = _S21;
    loop
    {
        if((i_0 < _S22))
        {
        }
        else
        {
            break;
        }
        var d_0 : vec3<f32> = f_0.near_lamps_0.data_2[i_0].pos_1.xyz - _S20;
        var c_3 : vec3<f32> = c_2 + f_0.near_lamps_0.data_2[i_0].color_0.xyz * vec3<f32>(f_0.near_lamps_0.data_2[i_0].pos_1.w) / vec3<f32>((dot(d_0, d_0) + 0.25f));
        i_0 = i_0 + i32(1);
        c_2 = c_3;
    }
    return c_2;
}

fn fog_color_0( _S23 : vec3<f32>) -> vec3<f32>
{
    var _S24 : f32 = max(dot(_S23, f_0.sun_dir_0.xyz), 0.0f);
    return mix(f_0.fog_0.xyz, f_0.fog_sun_0.xyz, vec3<f32>((_S24 * _S24 * _S24 * _S24 * mix(_S24, 1.0f, smooth_step_0(0.44999998807907104f, 0.89999997615814209f, f_0.misc_0.x)))));
}

fn fog_amount_0( _S25 : vec3<f32>,  _S26 : f32) -> f32
{
    var _S27 : f32 = max(_S25.y * _S26 * 0.002099999925121665f, -1.8999999761581421f);
    var g_0 : f32;
    if(((abs(_S27)) > 0.0010000000474974513f))
    {
        g_0 = (1.0f - exp(- _S27)) / _S27;
    }
    else
    {
        g_0 = 1.0f - 0.5f * _S27;
    }
    return 1.0f - exp(- f_0.fog_0.w * _S26 * g_0);
}

@vertex
fn grain_vs(@builtin(vertex_index) vid_0 : u32) -> GrainV_0
{
    var _S28 : vec4<f32> = vec4<f32>(0.0f);
    var o_0 : GrainV_0 = GrainV_x24init_0(_S28, vec2<f32>(0.0f), _S28, 0.0f, _S28, vec3<f32>(0.0f));
    o_0.pos_2 = vec4<f32>(0.0f, 0.0f, -1.0f, 0.0f);
    var _S29 : Particle_std430_0 = ps_0[((r_0.first_0 + ((vid_0 >> (u32(2))))) & ((r_0.mask_0)))];
    var _S30 : f32 = _S29.age_0;
    var _S31 : f32 = _S29.life_0;
    if(((_S29.age_0) >= (_S29.life_0)))
    {
        return o_0;
    }
    var _S32 : vec3<f32> = vector_x24init_0((_S29.pos_0));
    var _S33 : vec4<f32> = vec4<f32>(_S32, 1.0f);
    var cn_0 : vec4<f32> = x2A_0(mat4x4<f32>(f_0.view_proj_nj_0.data_0[i32(0)][i32(0)], f_0.view_proj_nj_0.data_0[i32(0)][i32(1)], f_0.view_proj_nj_0.data_0[i32(0)][i32(2)], f_0.view_proj_nj_0.data_0[i32(0)][i32(3)], f_0.view_proj_nj_0.data_0[i32(1)][i32(0)], f_0.view_proj_nj_0.data_0[i32(1)][i32(1)], f_0.view_proj_nj_0.data_0[i32(1)][i32(2)], f_0.view_proj_nj_0.data_0[i32(1)][i32(3)], f_0.view_proj_nj_0.data_0[i32(2)][i32(0)], f_0.view_proj_nj_0.data_0[i32(2)][i32(1)], f_0.view_proj_nj_0.data_0[i32(2)][i32(2)], f_0.view_proj_nj_0.data_0[i32(2)][i32(3)], f_0.view_proj_nj_0.data_0[i32(3)][i32(0)], f_0.view_proj_nj_0.data_0[i32(3)][i32(1)], f_0.view_proj_nj_0.data_0[i32(3)][i32(2)], f_0.view_proj_nj_0.data_0[i32(3)][i32(3)]), _S33);
    var _S34 : f32 = cn_0.w;
    if((_S34 < 0.25f))
    {
        return o_0;
    }
    var t_1 : f32 = _S30 / _S31;
    var _S35 : bool = ((_S29.grow_0) < 0.0f);
    var s_1 : f32;
    if(_S35)
    {
        s_1 = 1.0f - t_1;
    }
    else
    {
        s_1 = 1.0f;
    }
    var rp_0 : f32 = _S29.size_0 * s_1 / (_S34 * f_0.up_0.w) * f_0.viewport_0.y * 0.5f;
    var _S36 : vec3<f32> = vector_x24init_0((_S29.vel_0));
    var _S37 : vec2<f32> = motion_px_0(cn_0, _S32 - _S36 * vec3<f32>(u_0.drift_prev_0.w));
    var pn_0 : vec4<f32> = x2A_0(mat4x4<f32>(f_0.view_proj_nj_0.data_0[i32(0)][i32(0)], f_0.view_proj_nj_0.data_0[i32(0)][i32(1)], f_0.view_proj_nj_0.data_0[i32(0)][i32(2)], f_0.view_proj_nj_0.data_0[i32(0)][i32(3)], f_0.view_proj_nj_0.data_0[i32(1)][i32(0)], f_0.view_proj_nj_0.data_0[i32(1)][i32(1)], f_0.view_proj_nj_0.data_0[i32(1)][i32(2)], f_0.view_proj_nj_0.data_0[i32(1)][i32(3)], f_0.view_proj_nj_0.data_0[i32(2)][i32(0)], f_0.view_proj_nj_0.data_0[i32(2)][i32(1)], f_0.view_proj_nj_0.data_0[i32(2)][i32(2)], f_0.view_proj_nj_0.data_0[i32(2)][i32(3)], f_0.view_proj_nj_0.data_0[i32(3)][i32(0)], f_0.view_proj_nj_0.data_0[i32(3)][i32(1)], f_0.view_proj_nj_0.data_0[i32(3)][i32(2)], f_0.view_proj_nj_0.data_0[i32(3)][i32(3)]), vec4<f32>(_S32 - _S36 * vec3<f32>(u_0.drift_prev_0.w), 1.0f));
    var st_0 : vec2<f32> = (cn_0.xy / vec2<f32>(_S34) - pn_0.xy / vec2<f32>(max(pn_0.w, 0.10000000149011612f))) * vec2<f32>(0.5f, -0.5f) * f_0.viewport_0.xy * vec2<f32>(min(0.0040000001899898052f / max(u_0.drift_prev_0.w, 9.9999997473787516e-05f), 1.0f));
    var _S38 : f32 = max(rp_0, 0.62000000476837158f);
    var _S39 : u32 = _S29.kind_0;
    var spark_0 : bool = (_S29.kind_0) == u32(6);
    var R_0 : f32;
    var st_1 : vec2<f32>;
    if(spark_0)
    {
        var st_2 : vec2<f32> = st_0 * vec2<f32>(3.5f);
        R_0 = max(rp_0, 0.80000001192092896f);
        st_1 = st_2;
    }
    else
    {
        R_0 = _S38;
        st_1 = st_0;
    }
    var _S40 : f32 = length(st_1);
    if(spark_0)
    {
        s_1 = 12.0f;
    }
    else
    {
        s_1 = 2.2000000476837158f;
    }
    var hl_0 : f32 = R_0 + min(_S40, s_1 * R_0) * 0.5f;
    var _S41 : f32 = _S29.mass_0 * (min(rp_0 * rp_0 / (R_0 * R_0), 1.0f) * (R_0 / hl_0 * 0.5f + 0.5f * sqrt(R_0 / hl_0))) * smooth_step_0(0.0f, 0.019999999552965164f, _S30);
    if(_S35)
    {
        s_1 = 1.0f;
    }
    else
    {
        s_1 = 1.0f - smooth_step_0(0.69999998807907104f, 1.0f, t_1);
    }
    var _S42 : f32 = _S41 * s_1 * smooth_step_0(1.0f, 3.4000000953674316f, _S34);
    if((_S39 >= u32(4)))
    {
        s_1 = 1.0f;
    }
    else
    {
        s_1 = 1.0f - 0.85000002384185791f * smooth_step_0(2.0f, 4.5f, rp_0);
    }
    var a_1 : f32 = _S42 * s_1;
    if((a_1 < 0.0099999997764825821f))
    {
        return o_0;
    }
    var _S43 : vec2<f32> = ghost_px_0(_S32, _S37);
    var back_0 : f32 = length(_S43);
    var dir_0 : vec2<f32>;
    if((back_0 > 0.0099999997764825821f))
    {
        dir_0 = _S43 / vec2<f32>(back_0);
    }
    else
    {
        dir_0 = vec2<f32>(1.0f, 0.0f);
    }
    capsule_0(&(o_0), vid_0, x2A_0(mat4x4<f32>(f_0.view_proj_0.data_0[i32(0)][i32(0)], f_0.view_proj_0.data_0[i32(0)][i32(1)], f_0.view_proj_0.data_0[i32(0)][i32(2)], f_0.view_proj_0.data_0[i32(0)][i32(3)], f_0.view_proj_0.data_0[i32(1)][i32(0)], f_0.view_proj_0.data_0[i32(1)][i32(1)], f_0.view_proj_0.data_0[i32(1)][i32(2)], f_0.view_proj_0.data_0[i32(1)][i32(3)], f_0.view_proj_0.data_0[i32(2)][i32(0)], f_0.view_proj_0.data_0[i32(2)][i32(1)], f_0.view_proj_0.data_0[i32(2)][i32(2)], f_0.view_proj_0.data_0[i32(2)][i32(3)], f_0.view_proj_0.data_0[i32(3)][i32(0)], f_0.view_proj_0.data_0[i32(3)][i32(1)], f_0.view_proj_0.data_0[i32(3)][i32(2)], f_0.view_proj_0.data_0[i32(3)][i32(3)]), _S33), dir_0, hl_0, R_0, back_0);
    var e_0 : vec3<f32> = _S32 - f_0.eye_0.xyz;
    var dist_0 : f32 = length(e_0);
    var rd_0 : vec3<f32> = e_0 / vec3<f32>(dist_0);
    var _S44 : f32 = sun_visible_0(hz_0, _S32);
    var _S45 : u32 = _S29.seed_0;
    var gl_0 : f32 = pow(1.0f - abs(fract(f32(((_S29.seed_0) >> (u32(8)))) * 1.7000000298139639e-05f + _S30 * (2.0f + 5.0f * f32(((_S29.seed_0) & (u32(255)))) / 255.0f)) * 2.0f - 1.0f), 14.0f);
    var _S46 : f32 = sun_phase_0(rd_0);
    var _S47 : f32 = _S29.sun_0;
    var _S48 : vec3<f32> = lamps_volume_0(_S32);
    var col_0 : vec3<f32> = f_0.sun_color_0.xyz * vec3<f32>(_S44) * vec3<f32>(_S29.sun_0) * vec3<f32>((_S46 * 1.4500000476837158f + 0.019999999552965164f + gl_0 * 0.89999997615814209f * _S46)) + cloud_ambient_0() * vec3<f32>(1.3500000238418579f) * vec3<f32>(_S29.sky_0) + _S48 * vec3<f32>((0.25999999046325684f + 0.5f * gl_0));
    var col_1 : vec3<f32>;
    if(_S39 == u32(4))
    {
        col_1 = col_0 * vec3<f32>(0.62000000476837158f, 0.37999999523162842f, 0.18000000715255737f);
    }
    else
    {
        if(_S39 == u32(5))
        {
            col_1 = col_0 * vec3<f32>(0.054999999701976776f, 0.10000000149011612f, 0.045000001788139343f);
        }
        else
        {
            if(_S39 == u32(8))
            {
                col_1 = col_0 * vec3<f32>(0.12999999523162842f, 0.070000000298023224f, 0.039999999105930328f);
            }
            else
            {
                if(_S39 == u32(7))
                {
                    col_1 = col_0 * vec3<f32>(1.25f) + _S48 * vec3<f32>(gl_0);
                }
                else
                {
                    col_1 = col_0;
                }
            }
        }
    }
    var _S49 : vec3<f32> = mix(col_1, fog_color_0(rd_0), vec3<f32>(fog_amount_0(rd_0, dist_0)));
    var a_2 : f32;
    if(spark_0)
    {
        var _S50 : f32 = 1.0f - t_1;
        var a_3 : f32 = a_1 * (1.0f - t_1 * t_1);
        col_1 = mix(vec3<f32>(6.0f, 1.1000000238418579f, 0.10000000149011612f), vec3<f32>(18.0f, 10.0f, 4.0f), vec3<f32>((_S50 * _S50)));
        a_2 = a_3;
    }
    else
    {
        col_1 = _S49;
        a_2 = a_1;
    }
    o_0.c_0 = vec4<f32>(col_1, min(a_2, 1.0f));
    var L_0 : vec3<f32>;
    if(((f_0.sun_color_0.x * _S44 * _S47) > 0.05000000074505806f))
    {
        L_0 = f_0.sun_dir_0.xyz;
    }
    else
    {
        L_0 = vec3<f32>(0.0f, 1.0f, 0.0f);
    }
    var lp_0 : vec2<f32> = vec2<f32>(dot(L_0, f_0.right_0.xyz), - dot(L_0, f_0.up_0.xyz));
    o_0.light_0 = vec3<f32>(dot(lp_0, dir_0), dot(lp_0, vec2<f32>(- dir_0.y, dir_0.x)), - dot(L_0, rd_0));
    var big_0 : f32 = smooth_step_0(0.89999997615814209f, 2.4000000953674316f, rp_0);
    var _S51 : f32 = f32((_S45 & (u32(1023)))) * 0.0060999998822808266f;
    if(spark_0)
    {
        s_1 = 0.0f;
    }
    else
    {
        s_1 = 0.75f;
    }
    o_0.shape_0 = vec4<f32>(_S51, s_1 * big_0, 0.0f, big_0);
    return o_0;
}

