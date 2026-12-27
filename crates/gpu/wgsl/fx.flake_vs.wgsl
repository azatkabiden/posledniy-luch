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

struct GrainV_0
{
    @builtin(position) pos_1 : vec4<f32>,
    @location(0) q_0 : vec2<f32>,
    @location(1) c_0 : vec4<f32>,
    @location(2) asp_0 : f32,
    @location(3) shape_0 : vec4<f32>,
    @location(4) light_0 : vec3<f32>,
};

fn GrainV_x24init_0( pos_2 : vec4<f32>,  q_1 : vec2<f32>,  c_1 : vec4<f32>,  asp_1 : f32,  shape_1 : vec4<f32>,  light_1 : vec3<f32>) -> GrainV_0
{
    var _S1 : GrainV_0;
    _S1.pos_1 = pos_2;
    _S1.q_0 = q_1;
    _S1.c_0 = c_1;
    _S1.asp_0 = asp_1;
    _S1.shape_0 = shape_1;
    _S1.light_0 = light_1;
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

fn _Texture_read_0( this_0 : texture_2d<f32>,  p_0 : vec2<u32>) -> vec4<f32>
{
    var _S4 : vec3<i32> = vec3<i32>(vec2<i32>(p_0), i32(0));
    return (textureLoad((this_0), ((_S4)).xy, ((_S4)).z));
}

fn x2A_0( m_0 : mat4x4<f32>,  v_0 : vec4<f32>) -> vec4<f32>
{
    return (((m_0) * (v_0)));
}

fn smooth_step_0( a_2 : f32,  b_1 : f32,  x_1 : f32) -> f32
{
    var t_0 : f32 = saturate((x_1 - a_2) / (b_1 - a_2));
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

fn _Texture_sample_0( this_1 : texture_2d<f32>,  s_0 : sampler,  p_1 : vec2<f32>,  l_1 : Level_0) -> vec4<f32>
{
    return (textureSampleLevel((this_1), (s_0), (p_1), (l_1.v_1)));
}

fn height_fast_0( _S5 : texture_2d<f32>,  _S6 : vec2<f32>) -> f32
{
    var q_2 : vec2<f32> = (_S6 - u_0.hmap_0.xy) * vec2<f32>(u_0.hmap_0.z);
    var fl_0 : vec2<f32> = floor(q_2);
    var t_1 : vec2<f32> = q_2 - fl_0;
    var _S7 : vec2<i32> = vec2<i32>(fl_0);
    var hi_0 : vec2<i32> = u_0.hsize_0.xy - vec2<i32>(i32(1));
    var _S8 : vec2<i32> = vec2<i32>(i32(0));
    var _S9 : f32 = t_1.x;
    return mix(mix(_Texture_read_0(_S5, vec2<u32>(clamp(_S7, _S8, hi_0))).x, _Texture_read_0(_S5, vec2<u32>(clamp(_S7 + vec2<i32>(i32(1), i32(0)), _S8, hi_0))).x, _S9), mix(_Texture_read_0(_S5, vec2<u32>(clamp(_S7 + vec2<i32>(i32(0), i32(1)), _S8, hi_0))).x, _Texture_read_0(_S5, vec2<u32>(clamp(_S7 + vec2<i32>(i32(1), i32(1)), _S8, hi_0))).x, _S9), t_1.y);
}

fn motion_px_0( _S10 : vec4<f32>,  _S11 : vec3<f32>) -> vec2<f32>
{
    var q_3 : vec4<f32> = x2A_0(mat4x4<f32>(f_0.prev_view_proj_nj_0.data_0[i32(0)][i32(0)], f_0.prev_view_proj_nj_0.data_0[i32(0)][i32(1)], f_0.prev_view_proj_nj_0.data_0[i32(0)][i32(2)], f_0.prev_view_proj_nj_0.data_0[i32(0)][i32(3)], f_0.prev_view_proj_nj_0.data_0[i32(1)][i32(0)], f_0.prev_view_proj_nj_0.data_0[i32(1)][i32(1)], f_0.prev_view_proj_nj_0.data_0[i32(1)][i32(2)], f_0.prev_view_proj_nj_0.data_0[i32(1)][i32(3)], f_0.prev_view_proj_nj_0.data_0[i32(2)][i32(0)], f_0.prev_view_proj_nj_0.data_0[i32(2)][i32(1)], f_0.prev_view_proj_nj_0.data_0[i32(2)][i32(2)], f_0.prev_view_proj_nj_0.data_0[i32(2)][i32(3)], f_0.prev_view_proj_nj_0.data_0[i32(3)][i32(0)], f_0.prev_view_proj_nj_0.data_0[i32(3)][i32(1)], f_0.prev_view_proj_nj_0.data_0[i32(3)][i32(2)], f_0.prev_view_proj_nj_0.data_0[i32(3)][i32(3)]), vec4<f32>(_S11, 1.0f));
    var _S12 : f32 = q_3.w;
    if((_S12 < 0.05000000074505806f))
    {
        return vec2<f32>(0.0f);
    }
    return clamp((q_3.xy / vec2<f32>(_S12) - _S10.xy / vec2<f32>(_S10.w)) * vec2<f32>(0.5f, -0.5f) * f_0.viewport_0.xy, vec2<f32>(-400.0f), vec2<f32>(400.0f));
}

fn ghost_px_0( _S13 : vec3<f32>,  _S14 : vec2<f32>) -> vec2<f32>
{
    var far_0 : vec3<f32> = f_0.eye_0.xyz + (_S13 - f_0.eye_0.xyz) * vec3<f32>(10000.0f);
    return _S14 - motion_px_0(x2A_0(mat4x4<f32>(f_0.view_proj_nj_0.data_0[i32(0)][i32(0)], f_0.view_proj_nj_0.data_0[i32(0)][i32(1)], f_0.view_proj_nj_0.data_0[i32(0)][i32(2)], f_0.view_proj_nj_0.data_0[i32(0)][i32(3)], f_0.view_proj_nj_0.data_0[i32(1)][i32(0)], f_0.view_proj_nj_0.data_0[i32(1)][i32(1)], f_0.view_proj_nj_0.data_0[i32(1)][i32(2)], f_0.view_proj_nj_0.data_0[i32(1)][i32(3)], f_0.view_proj_nj_0.data_0[i32(2)][i32(0)], f_0.view_proj_nj_0.data_0[i32(2)][i32(1)], f_0.view_proj_nj_0.data_0[i32(2)][i32(2)], f_0.view_proj_nj_0.data_0[i32(2)][i32(3)], f_0.view_proj_nj_0.data_0[i32(3)][i32(0)], f_0.view_proj_nj_0.data_0[i32(3)][i32(1)], f_0.view_proj_nj_0.data_0[i32(3)][i32(2)], f_0.view_proj_nj_0.data_0[i32(3)][i32(3)]), vec4<f32>(far_0, 1.0f)), far_0);
}

fn capsule_0( _S15 : ptr<function, GrainV_0>,  _S16 : u32,  _S17 : vec4<f32>,  _S18 : vec2<f32>,  _S19 : f32,  _S20 : f32,  _S21 : f32)
{
    var _S22 : vec4<f32> = _S17;
    var w_0 : f32 = _S20 + 0.75f;
    var x_2 : f32 = mix(- _S19 - 0.5f, max(_S19, min(_S21, 80.0f) + _S20) + 0.5f, f32((_S16 & (u32(1)))));
    var y_0 : f32 = mix(- w_0, w_0, f32((((_S16 >> (u32(1)))) & (u32(1)))));
    var _S23 : vec2<f32> = _S17.xy + (_S18 * vec2<f32>(x_2) + vec2<f32>(- _S18.y, _S18.x) * vec2<f32>(y_0)) * vec2<f32>(2.0f, -2.0f) * f_0.viewport_0.zw * vec2<f32>(_S17.w);
    _S22.x = _S23.x;
    _S22.y = _S23.y;
    (*_S15).pos_1 = _S22;
    (*_S15).q_0 = vec2<f32>(x_2, y_0) / vec2<f32>(w_0);
    (*_S15).asp_0 = (_S19 + 0.5f) / w_0;
    return;
}

fn sun_visible_0( _S24 : texture_2d<f32>,  _S25 : vec3<f32>) -> f32
{
    var h_0 : f32 = _Texture_sample_0(_S24, s_cl0_0, ((_S25.xz - u_0.horizon_1.xy) * vec2<f32>(u_0.horizon_1.z) + vec2<f32>(0.5f)) / vec2<f32>(u_0.hsize_0.zw), level_0(0.0f)).x;
    return smooth_step_0(h_0 - 0.012000000104308128f, h_0 + 0.012000000104308128f, f_0.sun_dir_0.w);
}

fn cloud_ambient_0() -> vec3<f32>
{
    return f_0.amb_up_0.xyz + f_0.amb_down_0.xyz * vec3<f32>(0.44999998807907104f) + f_0.horizon_0.xyz * vec3<f32>(0.059999998658895493f);
}

fn lamps_volume_0( _S26 : vec3<f32>) -> vec3<f32>
{
    var _S27 : vec3<f32> = vec3<f32>(0.0f);
    var _S28 : i32 = i32(f_0.wind_0.w);
    var i_1 : i32 = i32(0);
    var c_3 : vec3<f32> = _S27;
    loop
    {
        if((i_1 < _S28))
        {
        }
        else
        {
            break;
        }
        var d_0 : vec3<f32> = f_0.near_lamps_0.data_2[i_1].pos_0.xyz - _S26;
        var c_4 : vec3<f32> = c_3 + f_0.near_lamps_0.data_2[i_1].color_0.xyz * vec3<f32>(f_0.near_lamps_0.data_2[i_1].pos_0.w) / vec3<f32>((dot(d_0, d_0) + 0.25f));
        i_1 = i_1 + i32(1);
        c_3 = c_4;
    }
    return c_3;
}

fn beam_at_0( _S29 : vec3<f32>) -> vec4<f32>
{
    var d_1 : vec3<f32> = f_0.beam_0[i32(0)].xyz - _S29;
    var r2_0 : f32 = dot(d_1, d_1) + 0.0099999997764825821f;
    var d_2 : vec3<f32> = d_1 * vec3<f32>(inverseSqrt(r2_0));
    var c_5 : f32 = dot(- d_2, f_0.beam_0[i32(1)].xyz);
    return vec4<f32>(d_2, f_0.beam_0[i32(0)].w * (0.20000000298023224f * smooth_step_0(0.72000002861022949f, 0.97000002861022949f, c_5) + 0.80000001192092896f * smooth_step_0(f_0.beam_0[i32(1)].w, 0.99400001764297485f, c_5)) / (1.0f + r2_0 / 484.0f) * (1.0f - smooth_step_0(4200.0f, 9800.0f, r2_0)));
}

fn fog_color_0( _S30 : vec3<f32>) -> vec3<f32>
{
    var _S31 : f32 = max(dot(_S30, f_0.sun_dir_0.xyz), 0.0f);
    return mix(f_0.fog_0.xyz, f_0.fog_sun_0.xyz, vec3<f32>((_S31 * _S31 * _S31 * _S31 * mix(_S31, 1.0f, smooth_step_0(0.44999998807907104f, 0.89999997615814209f, f_0.misc_0.x)))));
}

fn fog_amount_0( _S32 : vec3<f32>,  _S33 : f32) -> f32
{
    var _S34 : f32 = max(_S32.y * _S33 * 0.002099999925121665f, -1.8999999761581421f);
    var g_0 : f32;
    if(((abs(_S34)) > 0.0010000000474974513f))
    {
        g_0 = (1.0f - exp(- _S34)) / _S34;
    }
    else
    {
        g_0 = 1.0f - 0.5f * _S34;
    }
    return 1.0f - exp(- f_0.fog_0.w * _S33 * g_0);
}

@vertex
fn flake_vs(@builtin(vertex_index) vid_0 : u32) -> GrainV_0
{
    var _S35 : vec4<f32> = vec4<f32>(0.0f);
    var o_0 : GrainV_0 = GrainV_x24init_0(_S35, vec2<f32>(0.0f), _S35, 0.0f, _S35, vec3<f32>(0.0f));
    o_0.pos_1 = vec4<f32>(0.0f, 0.0f, -1.0f, 0.0f);
    var i_2 : u32 = (vid_0 >> (u32(2)));
    var r_0 : vec4<f32> = rnd4_0(i_2, a_0.salt_0);
    var r2_1 : vec4<f32> = rnd4_0(i_2, a_0.salt_0 + u32(7));
    var c0_0 : vec3<f32> = f_0.eye_0.xyz + f_0.fwd_0.xyz * vec3<f32>(a_0.box_0) * vec3<f32>(0.40000000596046448f);
    var _S36 : f32 = r_0.w;
    var sp_0 : f32 = 0.64999997615814209f + 0.69999998807907104f * _S36;
    var time_0 : f32 = u_0.wind_1.w;
    var dt_0 : f32 = u_0.drift_prev_0.w;
    var dr_0 : vec3<f32>;
    if(bool(a_0.kind_0))
    {
        dr_0 = u_0.ground_0.xyz;
    }
    else
    {
        dr_0 = u_0.drift_0.xyz;
    }
    var dp_0 : vec3<f32>;
    if(bool(a_0.kind_0))
    {
        dp_0 = u_0.ground_0.xyz - u_0.wind_1.xyz * vec3<f32>(dt_0) * vec3<f32>(2.2000000476837158f);
    }
    else
    {
        dp_0 = u_0.drift_prev_0.xyz;
    }
    var _S37 : vec3<f32> = vec3<f32>(sp_0);
    var _S38 : vec3<f32> = fract(r_0.xyz + (dr_0 * _S37 - c0_0) / vec3<f32>(a_0.box_0)) - vec3<f32>(0.5f);
    var q_4 : vec3<f32> = _S38;
    var _S39 : vec3<f32> = c0_0 + _S38 * vec3<f32>(a_0.box_0);
    var _S40 : vec3<f32> = _S39 - (dr_0 - dp_0) * _S37;
    var ph_0 : vec3<f32> = r2_1.xyz * vec3<f32>(6.2829999923706055f);
    var w_1 : vec3<f32> = vec3<f32>(1.1000000238418579f) + vec3<f32>(2.2999999523162842f) * r2_1.yzx;
    var p_2 : vec3<f32> = _S39 + vec3<f32>(a_0.sway_0) * sin(vec3<f32>(time_0) * w_1 + ph_0);
    var pp_0 : vec3<f32> = _S40 + vec3<f32>(a_0.sway_0) * sin(vec3<f32>((time_0 - dt_0)) * w_1 + ph_0);
    var al_0 : f32;
    if(bool(a_0.kind_0))
    {
        var _S41 : f32 = r2_1.w;
        var y_1 : f32 = 0.014999999664723873f + _S41 * _S41 * 0.30000001192092896f * abs(sin(time_0 * (2.0f + 4.0f * r2_1.x) + ph_0.x));
        p_2[i32(1)] = height_fast_0(hm_0, p_2.xz) + y_1;
        pp_0[i32(1)] = height_fast_0(hm_0, pp_0.xz) + y_1;
        q_4[i32(1)] = 0.0f;
        al_0 = 0.80000001192092896f * (1.0f - _S41 * 0.60000002384185791f);
    }
    else
    {
        al_0 = 1.0f;
    }
    var cn_0 : vec4<f32> = x2A_0(mat4x4<f32>(f_0.view_proj_nj_0.data_0[i32(0)][i32(0)], f_0.view_proj_nj_0.data_0[i32(0)][i32(1)], f_0.view_proj_nj_0.data_0[i32(0)][i32(2)], f_0.view_proj_nj_0.data_0[i32(0)][i32(3)], f_0.view_proj_nj_0.data_0[i32(1)][i32(0)], f_0.view_proj_nj_0.data_0[i32(1)][i32(1)], f_0.view_proj_nj_0.data_0[i32(1)][i32(2)], f_0.view_proj_nj_0.data_0[i32(1)][i32(3)], f_0.view_proj_nj_0.data_0[i32(2)][i32(0)], f_0.view_proj_nj_0.data_0[i32(2)][i32(1)], f_0.view_proj_nj_0.data_0[i32(2)][i32(2)], f_0.view_proj_nj_0.data_0[i32(2)][i32(3)], f_0.view_proj_nj_0.data_0[i32(3)][i32(0)], f_0.view_proj_nj_0.data_0[i32(3)][i32(1)], f_0.view_proj_nj_0.data_0[i32(3)][i32(2)], f_0.view_proj_nj_0.data_0[i32(3)][i32(3)]), vec4<f32>(p_2, 1.0f));
    var _S42 : f32 = cn_0.w;
    if((_S42 < 0.30000001192092896f))
    {
        return o_0;
    }
    var ppm_0 : f32 = f_0.viewport_0.y * 0.5f / f_0.up_0.w;
    var vis_0 : f32;
    if(bool(a_0.kind_0))
    {
        vis_0 = 0.0020000000949949026f + 0.0024999999441206455f * _S36;
    }
    else
    {
        vis_0 = 0.002199999988079071f + 0.0060000000521540642f * pow(r2_1.w, 5.0f);
    }
    var coc_0 : f32 = 0.008500000461935997f * ppm_0 * abs(1.0f / _S42 - 1.0f / max(length(f_0.rider_0.xyz - f_0.eye_0.xyz), 2.0f));
    var rp_0 : f32 = (vis_0 + 0.00050000002374872565f * _S42) / _S42 * ppm_0;
    var _S43 : f32 = max(sqrt(rp_0 * rp_0 + coc_0 * coc_0), 0.75f);
    var _S44 : vec2<f32> = motion_px_0(cn_0, pp_0);
    var _S45 : f32 = length(_S44 * vec2<f32>(min(0.0035000001080334187f / max(dt_0, 9.9999997473787516e-05f), 1.0f))) * (1.0f + a_0.streak_0 * 0.5f);
    if(bool(a_0.kind_0))
    {
        vis_0 = 1.2999999523162842f;
    }
    else
    {
        vis_0 = 0.55000001192092896f;
    }
    var hl_0 : f32 = _S43 + min(_S45, (vis_0 + a_0.streak_0) * _S43) * 0.5f;
    var spread_0 : f32 = rp_0 / _S43;
    var al_1 : f32 = al_0 * (max(spread_0 * spread_0, 0.070000000298023224f * spread_0) * (0.34999999403953552f * _S43 / hl_0 + 0.64999997615814209f * sqrt(_S43 / hl_0)));
    var _S46 : f32 = 0.81999999284744263f * (1.0f - smooth_step_0(0.36000001430511475f, 0.5f, max(abs(q_4.x), max(abs(q_4.y), abs(q_4.z))))) * smooth_step_0(0.80000001192092896f, 2.5999999046325684f, _S42) * a_0.amount_0;
    if(bool(a_0.kind_0))
    {
        al_0 = 1.0f;
    }
    else
    {
        al_0 = mix(1.1499999761581421f, 0.55000001192092896f, smooth_step_0(6.0f, 34.0f, _S42) * r_0.y);
    }
    var al_2 : f32 = al_1 * (_S46 * al_0);
    if((al_2 < 0.012000000104308128f))
    {
        return o_0;
    }
    var _S47 : vec2<f32> = ghost_px_0(p_2, _S44);
    var back_0 : f32 = length(_S47);
    var _S48 : vec4<f32> = x2A_0(mat4x4<f32>(f_0.view_proj_0.data_0[i32(0)][i32(0)], f_0.view_proj_0.data_0[i32(0)][i32(1)], f_0.view_proj_0.data_0[i32(0)][i32(2)], f_0.view_proj_0.data_0[i32(0)][i32(3)], f_0.view_proj_0.data_0[i32(1)][i32(0)], f_0.view_proj_0.data_0[i32(1)][i32(1)], f_0.view_proj_0.data_0[i32(1)][i32(2)], f_0.view_proj_0.data_0[i32(1)][i32(3)], f_0.view_proj_0.data_0[i32(2)][i32(0)], f_0.view_proj_0.data_0[i32(2)][i32(1)], f_0.view_proj_0.data_0[i32(2)][i32(2)], f_0.view_proj_0.data_0[i32(2)][i32(3)], f_0.view_proj_0.data_0[i32(3)][i32(0)], f_0.view_proj_0.data_0[i32(3)][i32(1)], f_0.view_proj_0.data_0[i32(3)][i32(2)], f_0.view_proj_0.data_0[i32(3)][i32(3)]), vec4<f32>(p_2, 1.0f));
    var _S49 : vec2<f32>;
    if((back_0 > 0.0099999997764825821f))
    {
        _S49 = _S47 / vec2<f32>(back_0);
    }
    else
    {
        _S49 = vec2<f32>(1.0f, 0.0f);
    }
    capsule_0(&(o_0), vid_0, _S48, _S49, hl_0, _S43, back_0);
    var _S50 : f32 = r_0.x * 6.2800002098083496f;
    var _S51 : f32 = 0.44999998807907104f * smooth_step_0(2.0f, 4.0f, rp_0);
    if(bool(a_0.kind_0))
    {
        al_0 = 0.0f;
    }
    else
    {
        al_0 = mix(0.34999999403953552f, 1.0f, smooth_step_0(0.80000001192092896f, 2.5999999046325684f, _S43));
    }
    o_0.shape_0 = vec4<f32>(_S50, _S51, al_0, 0.0f);
    var e_0 : vec3<f32> = p_2 - f_0.eye_0.xyz;
    var dist_0 : f32 = length(e_0);
    var rd_0 : vec3<f32> = e_0 / vec3<f32>(dist_0);
    var _S52 : f32 = max(dot(rd_0, f_0.sun_dir_0.xyz), 0.0f);
    if(((f_0.sun_color_0.x) > 0.0099999997764825821f))
    {
        vis_0 = sun_visible_0(hz_0, p_2);
    }
    else
    {
        vis_0 = 0.0f;
    }
    var tw_0 : f32 = pow(0.5f + 0.5f * sin(time_0 * (3.0f + 9.0f * r2_1.x) + ph_0.y), 10.0f);
    var s8_0 : f32 = pow(_S52, 8.0f);
    var col_0 : vec3<f32> = f_0.sun_color_0.xyz * vec3<f32>(vis_0) * vec3<f32>((0.11999999731779099f + 0.5f * s8_0 + tw_0 * (0.10000000149011612f + 0.89999997615814209f * s8_0))) + cloud_ambient_0() * vec3<f32>(mix(1.25f, 2.5999999046325684f, smooth_step_0(0.55000001192092896f, 0.94999998807907104f, f_0.misc_0.x))) + lamps_volume_0(p_2) * vec3<f32>((0.18000000715255737f + 0.20000000298023224f * tw_0));
    var col_1 : vec3<f32>;
    if(((f_0.beam_0[i32(0)].w) > 0.0f))
    {
        col_1 = col_0 + vec3<f32>(1.0f, 0.69999998807907104f, 0.40000000596046448f) * vec3<f32>(beam_at_0(p_2).w) * vec3<f32>(0.30000001192092896f);
    }
    else
    {
        col_1 = col_0;
    }
    if(((f_0.air_0.y) > 0.0f))
    {
        col_1 = col_1 * vec3<f32>((1.0f + 0.89999997615814209f * f_0.air_0.y));
    }
    o_0.c_0 = vec4<f32>(mix(col_1, fog_color_0(rd_0), vec3<f32>(fog_amount_0(rd_0, dist_0))), al_2);
    return o_0;
}

