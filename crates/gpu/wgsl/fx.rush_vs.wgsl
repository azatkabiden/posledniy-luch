struct RushU_std140_0
{
    @align(16) v_0 : vec4<f32>,
    @align(16) k_0 : vec4<f32>,
};

@binding(2) @group(0) var<uniform> a_0 : RushU_std140_0;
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
    var a_1 : u32 = hu_0(i_0 * u32(1597334673) + salt_0 * u32(3812015801) + u32(77));
    var b_0 : u32 = hu_0(a_1 + u32(11));
    var c_2 : u32 = hu_0(b_0 + u32(11));
    return vec4<f32>(f32(a_1), f32(b_0), f32(c_2), f32(hu_0(c_2 + u32(11)))) * vec4<f32>(2.32830643653869629e-10f);
}

fn x2A_0( m_0 : mat4x4<f32>,  v_1 : vec4<f32>) -> vec4<f32>
{
    return (((m_0) * (v_1)));
}

fn smooth_step_0( a_2 : f32,  b_1 : f32,  x_1 : f32) -> f32
{
    var t_0 : f32 = saturate((x_1 - a_2) / (b_1 - a_2));
    return t_0 * t_0 * (3.0f - 2.0f * t_0);
}

fn capsule_0( _S4 : ptr<function, GrainV_0>,  _S5 : u32,  _S6 : vec4<f32>,  _S7 : vec2<f32>,  _S8 : f32,  _S9 : f32,  _S10 : f32)
{
    var _S11 : vec4<f32> = _S6;
    var w_0 : f32 = _S9 + 0.75f;
    var x_2 : f32 = mix(- _S8 - 0.5f, max(_S8, min(_S10, 80.0f) + _S9) + 0.5f, f32((_S5 & (u32(1)))));
    var y_0 : f32 = mix(- w_0, w_0, f32((((_S5 >> (u32(1)))) & (u32(1)))));
    var _S12 : vec2<f32> = _S6.xy + (_S7 * vec2<f32>(x_2) + vec2<f32>(- _S7.y, _S7.x) * vec2<f32>(y_0)) * vec2<f32>(2.0f, -2.0f) * f_0.viewport_0.zw * vec2<f32>(_S6.w);
    _S11.x = _S12.x;
    _S11.y = _S12.y;
    (*_S4).pos_1 = _S11;
    (*_S4).q_0 = vec2<f32>(x_2, y_0) / vec2<f32>(w_0);
    (*_S4).asp_0 = (_S8 + 0.5f) / w_0;
    return;
}

fn cloud_ambient_0() -> vec3<f32>
{
    return f_0.amb_up_0.xyz + f_0.amb_down_0.xyz * vec3<f32>(0.44999998807907104f) + f_0.horizon_0.xyz * vec3<f32>(0.059999998658895493f);
}

fn lamps_volume_0( _S13 : vec3<f32>) -> vec3<f32>
{
    var _S14 : vec3<f32> = vec3<f32>(0.0f);
    var _S15 : i32 = i32(f_0.wind_0.w);
    var i_1 : i32 = i32(0);
    var c_3 : vec3<f32> = _S14;
    loop
    {
        if((i_1 < _S15))
        {
        }
        else
        {
            break;
        }
        var d_0 : vec3<f32> = f_0.near_lamps_0.data_2[i_1].pos_0.xyz - _S13;
        var c_4 : vec3<f32> = c_3 + f_0.near_lamps_0.data_2[i_1].color_0.xyz * vec3<f32>(f_0.near_lamps_0.data_2[i_1].pos_0.w) / vec3<f32>((dot(d_0, d_0) + 0.25f));
        i_1 = i_1 + i32(1);
        c_3 = c_4;
    }
    return c_3;
}

@vertex
fn rush_vs(@builtin(vertex_index) vid_0 : u32) -> GrainV_0
{
    var _S16 : vec4<f32> = vec4<f32>(0.0f);
    var o_0 : GrainV_0 = GrainV_x24init_0(_S16, vec2<f32>(0.0f), _S16, 0.0f, _S16, vec3<f32>(0.0f));
    o_0.pos_1 = vec4<f32>(0.0f, 0.0f, -1.0f, 0.0f);
    var i_2 : u32 = (vid_0 >> (u32(2)));
    var r_0 : vec4<f32> = rnd4_0(i_2, u32(61));
    var x_3 : f32 = a_0.k_0.x / 20.0f * (0.92000001668930054f + 0.15999999642372131f * r_0.w) + r_0.x;
    var q_2 : vec4<f32> = rnd4_0(i_2 + u32(613) * u32(floor(x_3)), u32(62));
    var s_0 : f32 = (1.0f - fract(x_3)) * 20.0f - 2.0f;
    var d_1 : vec3<f32> = a_0.v_0.xyz;
    var s1_0 : vec3<f32> = normalize(cross(d_1, vec3<f32>(0.0f, 1.0f, 0.0099999997764825821f)));
    var an_0 : f32 = q_2.x * 6.2831997871398926f;
    var p_0 : vec3<f32> = f_0.eye_0.xyz + d_1 * vec3<f32>(s_0) + (s1_0 * vec3<f32>(cos(an_0)) + cross(s1_0, d_1) * vec3<f32>(sin(an_0))) * vec3<f32>(mix(1.1000000238418579f, 5.5f, sqrt(q_2.y)));
    var b_2 : vec3<f32> = p_0 + d_1 * vec3<f32>(a_0.v_0.w) * vec3<f32>(mix(0.017999999225139618f, 0.05000000074505806f, q_2.z));
    var c0_0 : vec4<f32> = x2A_0(mat4x4<f32>(f_0.view_proj_nj_0.data_0[i32(0)][i32(0)], f_0.view_proj_nj_0.data_0[i32(0)][i32(1)], f_0.view_proj_nj_0.data_0[i32(0)][i32(2)], f_0.view_proj_nj_0.data_0[i32(0)][i32(3)], f_0.view_proj_nj_0.data_0[i32(1)][i32(0)], f_0.view_proj_nj_0.data_0[i32(1)][i32(1)], f_0.view_proj_nj_0.data_0[i32(1)][i32(2)], f_0.view_proj_nj_0.data_0[i32(1)][i32(3)], f_0.view_proj_nj_0.data_0[i32(2)][i32(0)], f_0.view_proj_nj_0.data_0[i32(2)][i32(1)], f_0.view_proj_nj_0.data_0[i32(2)][i32(2)], f_0.view_proj_nj_0.data_0[i32(2)][i32(3)], f_0.view_proj_nj_0.data_0[i32(3)][i32(0)], f_0.view_proj_nj_0.data_0[i32(3)][i32(1)], f_0.view_proj_nj_0.data_0[i32(3)][i32(2)], f_0.view_proj_nj_0.data_0[i32(3)][i32(3)]), vec4<f32>(p_0, 1.0f));
    var c1_0 : vec4<f32> = x2A_0(mat4x4<f32>(f_0.view_proj_nj_0.data_0[i32(0)][i32(0)], f_0.view_proj_nj_0.data_0[i32(0)][i32(1)], f_0.view_proj_nj_0.data_0[i32(0)][i32(2)], f_0.view_proj_nj_0.data_0[i32(0)][i32(3)], f_0.view_proj_nj_0.data_0[i32(1)][i32(0)], f_0.view_proj_nj_0.data_0[i32(1)][i32(1)], f_0.view_proj_nj_0.data_0[i32(1)][i32(2)], f_0.view_proj_nj_0.data_0[i32(1)][i32(3)], f_0.view_proj_nj_0.data_0[i32(2)][i32(0)], f_0.view_proj_nj_0.data_0[i32(2)][i32(1)], f_0.view_proj_nj_0.data_0[i32(2)][i32(2)], f_0.view_proj_nj_0.data_0[i32(2)][i32(3)], f_0.view_proj_nj_0.data_0[i32(3)][i32(0)], f_0.view_proj_nj_0.data_0[i32(3)][i32(1)], f_0.view_proj_nj_0.data_0[i32(3)][i32(2)], f_0.view_proj_nj_0.data_0[i32(3)][i32(3)]), vec4<f32>(b_2, 1.0f));
    var _S17 : f32 = c0_0.w;
    var _S18 : bool;
    if((_S17 < 0.34999999403953552f))
    {
        _S18 = true;
    }
    else
    {
        _S18 = ((c1_0.w) < 0.34999999403953552f);
    }
    if(_S18)
    {
        return o_0;
    }
    var n0_0 : vec2<f32> = c0_0.xy / vec2<f32>(_S17);
    var n1_0 : vec2<f32> = c1_0.xy / vec2<f32>(c1_0.w);
    var _S19 : f32 = q_2.w;
    var al_0 : f32 = a_0.k_0.y * smooth_step_0(0.34000000357627869f, 0.85000002384185791f, length((n0_0 + n1_0) * vec2<f32>(0.5f) * vec2<f32>(0.92000001668930054f, 1.0f))) * (0.25f + 0.75f * _S19 * _S19) * smooth_step_0(18.0f, 13.0f, s_0) * smooth_step_0(0.34999999403953552f, 1.3999999761581421f, _S17);
    if((al_0 < 0.0099999997764825821f))
    {
        return o_0;
    }
    var st_0 : vec2<f32> = (n1_0 - n0_0) * vec2<f32>(0.5f, -0.5f) * f_0.viewport_0.xy;
    var _S20 : f32 = length(st_0);
    var rp_0 : f32 = 0.00419999985024333f / (_S17 * f_0.up_0.w) * f_0.viewport_0.y * 0.5f;
    var R_0 : f32 = clamp(rp_0, 0.75f, 2.2000000476837158f);
    capsule_0(&(o_0), vid_0, x2A_0(mat4x4<f32>(f_0.view_proj_0.data_0[i32(0)][i32(0)], f_0.view_proj_0.data_0[i32(0)][i32(1)], f_0.view_proj_0.data_0[i32(0)][i32(2)], f_0.view_proj_0.data_0[i32(0)][i32(3)], f_0.view_proj_0.data_0[i32(1)][i32(0)], f_0.view_proj_0.data_0[i32(1)][i32(1)], f_0.view_proj_0.data_0[i32(1)][i32(2)], f_0.view_proj_0.data_0[i32(1)][i32(3)], f_0.view_proj_0.data_0[i32(2)][i32(0)], f_0.view_proj_0.data_0[i32(2)][i32(1)], f_0.view_proj_0.data_0[i32(2)][i32(2)], f_0.view_proj_0.data_0[i32(2)][i32(3)], f_0.view_proj_0.data_0[i32(3)][i32(0)], f_0.view_proj_0.data_0[i32(3)][i32(1)], f_0.view_proj_0.data_0[i32(3)][i32(2)], f_0.view_proj_0.data_0[i32(3)][i32(3)]), vec4<f32>((p_0 + b_2) * vec3<f32>(0.5f), 1.0f)), st_0 / vec2<f32>(max(_S20, 0.0099999997764825821f)), R_0 + min(_S20, 260.0f) * 0.5f, R_0, 0.0f);
    o_0.shape_0[i32(2)] = 0.7998046875f;
    o_0.c_0 = vec4<f32>(cloud_ambient_0() * vec3<f32>(2.2000000476837158f) + f_0.horizon_0.xyz * vec3<f32>(0.34999999403953552f) + f_0.sun_color_0.xyz * vec3<f32>((0.05000000074505806f + 0.2199999988079071f * pow(max(dot(normalize(p_0 - f_0.eye_0.xyz), f_0.sun_dir_0.xyz), 0.0f), 6.0f))) + min(lamps_volume_0(p_0), vec3<f32>(6.0f)) * vec3<f32>(0.11999999731779099f), al_0 * 0.6600000262260437f * min(1.0f, 0.60000002384185791f + rp_0));
    return o_0;
}

