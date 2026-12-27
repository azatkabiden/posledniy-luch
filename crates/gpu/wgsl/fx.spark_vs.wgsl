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

fn rnd4_0( i_0 : u32,  salt_0 : u32) -> vec4<f32>
{
    var a_0 : u32 = hu_0(i_0 * u32(1597334673) + salt_0 * u32(3812015801) + u32(77));
    var b_0 : u32 = hu_0(a_0 + u32(11));
    var c_2 : u32 = hu_0(b_0 + u32(11));
    return vec4<f32>(f32(a_0), f32(b_0), f32(c_2), f32(hu_0(c_2 + u32(11)))) * vec4<f32>(2.32830643653869629e-10f);
}

fn spark_at_0( time_0 : f32,  T_0 : f32,  off_0 : f32,  k_0 : u32,  salt_1 : u32,  base_0 : vec3<f32>,  S_0 : f32,  wind_2 : vec3<f32>,  t_0 : ptr<function, f32>,  r_0 : ptr<function, vec4<f32>>) -> vec3<f32>
{
    var cyc_0 : f32 = time_0 / T_0 + off_0;
    (*t_0) = fract(cyc_0);
    var _S4 : vec4<f32> = rnd4_0(u32(floor(cyc_0)) * u32(97) + k_0, u32(41) + salt_1);
    (*r_0) = _S4;
    var s_0 : f32 = (*t_0) * T_0;
    var _S5 : f32 = _S4.x;
    var an_0 : f32 = _S5 * 6.2829999923706055f;
    var _S6 : f32 = _S4.y;
    var p_0 : vec3<f32> = base_0 + (vec3<f32>(cos(an_0), 0.0f, sin(an_0)) * vec3<f32>(0.15999999642372131f) * vec3<f32>(_S6) + vec3<f32>(0.0f, 0.25f, 0.0f)) * vec3<f32>(S_0);
    var _S7 : f32 = _S4.z;
    p_0[i32(1)] = p_0[i32(1)] + s_0 * (0.89999997615814209f + 1.2999999523162842f * _S7) * (1.0f - 0.11999999731779099f * s_0);
    var sw_0 : f32 = 0.059999998658895493f + 0.15999999642372131f * s_0;
    p_0[i32(0)] = p_0[i32(0)] + (sin(s_0 * (3.0f + 4.0f * _S4.w) + _S5 * 9.0f) * sw_0 + wind_2.x * 0.10000000149011612f * s_0 * s_0);
    p_0[i32(2)] = p_0[i32(2)] + (cos(s_0 * (2.5999999046325684f + 4.0f * _S6) + _S7 * 9.0f) * sw_0 + wind_2.z * 0.10000000149011612f * s_0 * s_0);
    return p_0;
}

fn x2A_0( m_0 : mat4x4<f32>,  v_0 : vec4<f32>) -> vec4<f32>
{
    return (((m_0) * (v_0)));
}

fn motion_px_0( _S8 : vec4<f32>,  _S9 : vec3<f32>) -> vec2<f32>
{
    var q_2 : vec4<f32> = x2A_0(mat4x4<f32>(f_0.prev_view_proj_nj_0.data_0[i32(0)][i32(0)], f_0.prev_view_proj_nj_0.data_0[i32(0)][i32(1)], f_0.prev_view_proj_nj_0.data_0[i32(0)][i32(2)], f_0.prev_view_proj_nj_0.data_0[i32(0)][i32(3)], f_0.prev_view_proj_nj_0.data_0[i32(1)][i32(0)], f_0.prev_view_proj_nj_0.data_0[i32(1)][i32(1)], f_0.prev_view_proj_nj_0.data_0[i32(1)][i32(2)], f_0.prev_view_proj_nj_0.data_0[i32(1)][i32(3)], f_0.prev_view_proj_nj_0.data_0[i32(2)][i32(0)], f_0.prev_view_proj_nj_0.data_0[i32(2)][i32(1)], f_0.prev_view_proj_nj_0.data_0[i32(2)][i32(2)], f_0.prev_view_proj_nj_0.data_0[i32(2)][i32(3)], f_0.prev_view_proj_nj_0.data_0[i32(3)][i32(0)], f_0.prev_view_proj_nj_0.data_0[i32(3)][i32(1)], f_0.prev_view_proj_nj_0.data_0[i32(3)][i32(2)], f_0.prev_view_proj_nj_0.data_0[i32(3)][i32(3)]), vec4<f32>(_S9, 1.0f));
    var _S10 : f32 = q_2.w;
    if((_S10 < 0.05000000074505806f))
    {
        return vec2<f32>(0.0f);
    }
    return clamp((q_2.xy / vec2<f32>(_S10) - _S8.xy / vec2<f32>(_S8.w)) * vec2<f32>(0.5f, -0.5f) * f_0.viewport_0.xy, vec2<f32>(-400.0f), vec2<f32>(400.0f));
}

fn ghost_px_0( _S11 : vec3<f32>,  _S12 : vec2<f32>) -> vec2<f32>
{
    var far_0 : vec3<f32> = f_0.eye_0.xyz + (_S11 - f_0.eye_0.xyz) * vec3<f32>(10000.0f);
    return _S12 - motion_px_0(x2A_0(mat4x4<f32>(f_0.view_proj_nj_0.data_0[i32(0)][i32(0)], f_0.view_proj_nj_0.data_0[i32(0)][i32(1)], f_0.view_proj_nj_0.data_0[i32(0)][i32(2)], f_0.view_proj_nj_0.data_0[i32(0)][i32(3)], f_0.view_proj_nj_0.data_0[i32(1)][i32(0)], f_0.view_proj_nj_0.data_0[i32(1)][i32(1)], f_0.view_proj_nj_0.data_0[i32(1)][i32(2)], f_0.view_proj_nj_0.data_0[i32(1)][i32(3)], f_0.view_proj_nj_0.data_0[i32(2)][i32(0)], f_0.view_proj_nj_0.data_0[i32(2)][i32(1)], f_0.view_proj_nj_0.data_0[i32(2)][i32(2)], f_0.view_proj_nj_0.data_0[i32(2)][i32(3)], f_0.view_proj_nj_0.data_0[i32(3)][i32(0)], f_0.view_proj_nj_0.data_0[i32(3)][i32(1)], f_0.view_proj_nj_0.data_0[i32(3)][i32(2)], f_0.view_proj_nj_0.data_0[i32(3)][i32(3)]), vec4<f32>(far_0, 1.0f)), far_0);
}

fn capsule_0( _S13 : ptr<function, GrainV_0>,  _S14 : u32,  _S15 : vec4<f32>,  _S16 : vec2<f32>,  _S17 : f32,  _S18 : f32,  _S19 : f32)
{
    var _S20 : vec4<f32> = _S15;
    var w_0 : f32 = _S18 + 0.75f;
    var x_1 : f32 = mix(- _S17 - 0.5f, max(_S17, min(_S19, 80.0f) + _S18) + 0.5f, f32((_S14 & (u32(1)))));
    var y_0 : f32 = mix(- w_0, w_0, f32((((_S14 >> (u32(1)))) & (u32(1)))));
    var _S21 : vec2<f32> = _S15.xy + (_S16 * vec2<f32>(x_1) + vec2<f32>(- _S16.y, _S16.x) * vec2<f32>(y_0)) * vec2<f32>(2.0f, -2.0f) * f_0.viewport_0.zw * vec2<f32>(_S15.w);
    _S20.x = _S21.x;
    _S20.y = _S21.y;
    (*_S13).pos_1 = _S20;
    (*_S13).q_0 = vec2<f32>(x_1, y_0) / vec2<f32>(w_0);
    (*_S13).asp_0 = (_S17 + 0.5f) / w_0;
    return;
}

@vertex
fn spark_vs(@builtin(vertex_index) vid_0 : u32) -> GrainV_0
{
    var _S22 : vec4<f32> = vec4<f32>(0.0f);
    var o_0 : GrainV_0 = GrainV_x24init_0(_S22, vec2<f32>(0.0f), _S22, 0.0f, _S22, vec3<f32>(0.0f));
    o_0.pos_1 = vec4<f32>(0.0f, 0.0f, -1.0f, 0.0f);
    var i_1 : u32 = (vid_0 >> (u32(2)));
    var ch_0 : u32 = i_1 / u32(36);
    var k_1 : u32 = i_1 % u32(36);
    var S_1 : f32 = src_0[ch_0].w;
    var _S23 : bool;
    if((S_1 <= 0.0f))
    {
        _S23 = true;
    }
    else
    {
        _S23 = (f32(k_1) > (S_1 * 40.0f));
    }
    if(_S23)
    {
        return o_0;
    }
    var h_0 : vec4<f32> = rnd4_0(k_1, u32(31) + ch_0);
    var T_1 : f32 = 1.1000000238418579f + 1.8999999761581421f * h_0.x;
    var dt_0 : f32 = u_0.drift_prev_0.w;
    var _S24 : f32 = h_0.y;
    var t_1 : f32;
    var r_1 : vec4<f32>;
    var p_1 : vec3<f32> = spark_at_0(u_0.wind_0.w, T_1, _S24, k_1, ch_0, src_0[ch_0].xyz, S_1, u_0.wind_0.xyz, &(t_1), &(r_1));
    var t0_0 : f32;
    var r0_0 : vec4<f32>;
    var _S25 : vec3<f32> = spark_at_0(u_0.wind_0.w - dt_0, T_1, _S24, k_1, ch_0, src_0[ch_0].xyz, S_1, u_0.wind_0.xyz, &(t0_0), &(r0_0));
    var pp_0 : vec3<f32>;
    if((t0_0 > t_1))
    {
        pp_0 = p_1;
    }
    else
    {
        pp_0 = _S25;
    }
    if(((r_1.w) > 0.72000002861022949f))
    {
        return o_0;
    }
    var _S26 : vec4<f32> = vec4<f32>(p_1, 1.0f);
    var cn_0 : vec4<f32> = x2A_0(mat4x4<f32>(f_0.view_proj_nj_0.data_0[i32(0)][i32(0)], f_0.view_proj_nj_0.data_0[i32(0)][i32(1)], f_0.view_proj_nj_0.data_0[i32(0)][i32(2)], f_0.view_proj_nj_0.data_0[i32(0)][i32(3)], f_0.view_proj_nj_0.data_0[i32(1)][i32(0)], f_0.view_proj_nj_0.data_0[i32(1)][i32(1)], f_0.view_proj_nj_0.data_0[i32(1)][i32(2)], f_0.view_proj_nj_0.data_0[i32(1)][i32(3)], f_0.view_proj_nj_0.data_0[i32(2)][i32(0)], f_0.view_proj_nj_0.data_0[i32(2)][i32(1)], f_0.view_proj_nj_0.data_0[i32(2)][i32(2)], f_0.view_proj_nj_0.data_0[i32(2)][i32(3)], f_0.view_proj_nj_0.data_0[i32(3)][i32(0)], f_0.view_proj_nj_0.data_0[i32(3)][i32(1)], f_0.view_proj_nj_0.data_0[i32(3)][i32(2)], f_0.view_proj_nj_0.data_0[i32(3)][i32(3)]), _S26);
    var _S27 : f32 = cn_0.w;
    if((_S27 < 0.30000001192092896f))
    {
        return o_0;
    }
    var rp_0 : f32 = (0.0035000001080334187f + 0.0040000001899898052f * r_1.x) * (1.0f - 0.60000002384185791f * t_1) / _S27 * (f_0.viewport_0.y * 0.5f / f_0.up_0.w);
    var _S28 : f32 = max(rp_0, 0.69999998807907104f);
    var _S29 : vec2<f32> = motion_px_0(cn_0, pp_0);
    var hl_0 : f32 = _S28 + length(_S29 * vec2<f32>(min(0.0099999997764825821f / max(dt_0, 9.9999997473787516e-05f), 1.2000000476837158f))) * 0.5f;
    var al_0 : f32 = min(1.0f, rp_0 * rp_0 / (_S28 * _S28)) * _S28 / hl_0;
    var _S30 : vec2<f32> = ghost_px_0(p_1, _S29);
    var back_0 : f32 = length(_S30);
    var _S31 : vec4<f32> = x2A_0(mat4x4<f32>(f_0.view_proj_0.data_0[i32(0)][i32(0)], f_0.view_proj_0.data_0[i32(0)][i32(1)], f_0.view_proj_0.data_0[i32(0)][i32(2)], f_0.view_proj_0.data_0[i32(0)][i32(3)], f_0.view_proj_0.data_0[i32(1)][i32(0)], f_0.view_proj_0.data_0[i32(1)][i32(1)], f_0.view_proj_0.data_0[i32(1)][i32(2)], f_0.view_proj_0.data_0[i32(1)][i32(3)], f_0.view_proj_0.data_0[i32(2)][i32(0)], f_0.view_proj_0.data_0[i32(2)][i32(1)], f_0.view_proj_0.data_0[i32(2)][i32(2)], f_0.view_proj_0.data_0[i32(2)][i32(3)], f_0.view_proj_0.data_0[i32(3)][i32(0)], f_0.view_proj_0.data_0[i32(3)][i32(1)], f_0.view_proj_0.data_0[i32(3)][i32(2)], f_0.view_proj_0.data_0[i32(3)][i32(3)]), _S26);
    var _S32 : vec2<f32>;
    if((back_0 > 0.0099999997764825821f))
    {
        _S32 = _S30 / vec2<f32>(back_0);
    }
    else
    {
        _S32 = vec2<f32>(1.0f, 0.0f);
    }
    capsule_0(&(o_0), vid_0, _S31, _S32, hl_0, _S28, back_0);
    o_0.c_0 = vec4<f32>(mix(vec3<f32>(14.0f, 6.5f, 1.7999999523162842f), vec3<f32>(7.0f, 1.2999999523162842f, 0.15000000596046448f), vec3<f32>(t_1)) * vec3<f32>((0.60000002384185791f + 0.40000000596046448f * sin(u_0.wind_0.w * (20.0f + 30.0f * r_1.y) + r_1.z * 6.0f))), al_0 * (1.0f - t_1 * t_1));
    return o_0;
}

