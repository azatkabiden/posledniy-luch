struct Shell_std430_0
{
    @align(16) pos_0 : vec4<f32>,
    @align(16) from_0 : vec4<f32>,
    @align(16) a_0 : vec4<f32>,
    @align(16) b_0 : vec4<f32>,
    @align(16) k_0 : vec4<f32>,
};

@binding(2) @group(0) var<storage, read> shells_0 : array<Shell_std430_0>;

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
    var c_2 : u32 = hu_0(b_1 + u32(11));
    return vec4<f32>(f32(a_1), f32(b_1), f32(c_2), f32(hu_0(c_2 + u32(11)))) * vec4<f32>(2.32830643653869629e-10f);
}

fn star_at_0( s_0 : ptr<function, Shell_std430_0>,  d_0 : vec3<f32>,  t_0 : f32,  spread_0 : f32) -> vec3<f32>
{
    var _S4 : bool = ((*s_0).a_0.w) == 2.0f;
    var drag_0 : f32;
    if(_S4)
    {
        drag_0 = 1.5f;
    }
    else
    {
        drag_0 = 2.4000000953674316f;
    }
    var p_0 : vec3<f32> = (*s_0).pos_0.xyz + d_0 * vec3<f32>((*s_0).k_0.x) * vec3<f32>(spread_0) * vec3<f32>((1.0f - exp(- drag_0 * t_0)));
    if(_S4)
    {
        drag_0 = 1.8999999761581421f;
    }
    else
    {
        drag_0 = 1.25f;
    }
    p_0[i32(1)] = p_0[i32(1)] - drag_0 * t_0 * t_0;
    return p_0;
}

fn x2A_0( m_0 : mat4x4<f32>,  v_0 : vec4<f32>) -> vec4<f32>
{
    return (((m_0) * (v_0)));
}

fn smooth_step_0( a_2 : f32,  b_2 : f32,  x_1 : f32) -> f32
{
    var t_1 : f32 = saturate((x_1 - a_2) / (b_2 - a_2));
    return t_1 * t_1 * (3.0f - 2.0f * t_1);
}

fn capsule_0( _S5 : ptr<function, GrainV_0>,  _S6 : u32,  _S7 : vec4<f32>,  _S8 : vec2<f32>,  _S9 : f32,  _S10 : f32,  _S11 : f32)
{
    var _S12 : vec4<f32> = _S7;
    var w_0 : f32 = _S10 + 0.75f;
    var x_2 : f32 = mix(- _S9 - 0.5f, max(_S9, min(_S11, 80.0f) + _S10) + 0.5f, f32((_S6 & (u32(1)))));
    var y_0 : f32 = mix(- w_0, w_0, f32((((_S6 >> (u32(1)))) & (u32(1)))));
    var _S13 : vec2<f32> = _S7.xy + (_S8 * vec2<f32>(x_2) + vec2<f32>(- _S8.y, _S8.x) * vec2<f32>(y_0)) * vec2<f32>(2.0f, -2.0f) * f_0.viewport_0.zw * vec2<f32>(_S7.w);
    _S12.x = _S13.x;
    _S12.y = _S13.y;
    (*_S5).pos_2 = _S12;
    (*_S5).q_0 = vec2<f32>(x_2, y_0) / vec2<f32>(w_0);
    (*_S5).asp_0 = (_S9 + 0.5f) / w_0;
    return;
}

@vertex
fn star_vs(@builtin(vertex_index) vid_0 : u32) -> GrainV_0
{
    var _S14 : vec4<f32> = vec4<f32>(0.0f);
    var o_0 : GrainV_0 = GrainV_x24init_0(_S14, vec2<f32>(0.0f), _S14, 0.0f, _S14, vec3<f32>(0.0f));
    o_0.pos_2 = vec4<f32>(0.0f, 0.0f, -1.0f, 0.0f);
    var i_1 : u32 = (vid_0 >> (u32(2)));
    var _S15 : Shell_std430_0 = shells_0[i_1 / u32(240)];
    var k_1 : u32 = i_1 % u32(240);
    var _S16 : vec4<f32> = _S15.b_0;
    var _S17 : f32 = _S15.b_0.w;
    var r_0 : vec4<f32> = rnd4_0(k_1, u32(_S17));
    var _S18 : vec4<f32> = _S15.pos_0;
    var _S19 : f32 = _S15.pos_0.w;
    var _S20 : vec4<f32> = _S15.from_0;
    var _S21 : f32 = _S15.from_0.w;
    var t_2 : f32 = _S19 - _S21;
    var size_0 : f32;
    var al_0 : f32;
    var p_1 : vec3<f32>;
    var q_2 : vec3<f32>;
    var col_0 : vec3<f32>;
    var _S22 : bool;
    if((t_2 < 0.0f))
    {
        if((k_1 >= u32(40)))
        {
            return o_0;
        }
        var h_0 : f32 = f32(k_1) / 40.0f;
        var x_3 : f32 = saturate(_S19 / _S21) - h_0 * 0.20000000298023224f;
        if((x_3 < 0.0f))
        {
            return o_0;
        }
        var _S23 : f32 = 1.0f - x_3;
        var p_2 : vec3<f32> = mix(_S20.xyz, _S18.xyz, vec3<f32>(x_3, 1.0f - _S23 * _S23, x_3)) + (r_0.xyz - vec3<f32>(0.5f)) * vec3<f32>((0.05000000074505806f + 0.80000001192092896f * h_0));
        var _S24 : f32 = 1.0f - h_0;
        var _S25 : vec3<f32> = p_2 - vec3<f32>(0.0f, 0.34999999403953552f * _S24, 0.0f);
        var _S26 : vec3<f32> = mix(vec3<f32>(16.0f, 9.0f, 4.0f), vec3<f32>(5.0f, 1.3999999761581421f, 0.30000001192092896f), vec3<f32>(h_0));
        var _S27 : f32 = _S24 * _S24;
        p_1 = p_2;
        q_2 = _S25;
        size_0 = 0.05000000074505806f;
        col_0 = _S26;
        al_0 = _S27;
    }
    else
    {
        var _S28 : f32 = r_0.w;
        var life_0 : f32 = _S15.k_0.y * (0.75f + 0.34999999403953552f * _S28);
        var _S29 : vec4<f32> = _S15.a_0;
        var kind_0 : f32 = _S15.a_0.w;
        if((t_2 > life_0))
        {
            return o_0;
        }
        var _S30 : f32 = f32(k_1);
        var cz_0 : f32 = (_S30 + 0.5f) / 240.0f * 2.0f - 1.0f;
        var an_0 : f32 = _S30 * 2.3999600410461426f;
        var d_1 : vec3<f32> = vec3<f32>(vec2<f32>(sqrt(1.0f - cz_0 * cz_0)) * vec2<f32>(cos(an_0), sin(an_0)), cz_0).xzy;
        var spread_1 : f32 = 0.93999999761581421f + 0.11999999731779099f * r_0.x;
        var _S31 : vec3<f32> = _S29.xyz;
        var spread_2 : f32;
        if(kind_0 == 1.0f)
        {
            if((k_1 < u32(150)))
            {
                var w_1 : f32 = _S30 / 150.0f * 6.2831997871398926f;
                var ax_0 : vec3<f32> = normalize(vec3<f32>(fract(_S17 * 0.37000000476837158f) - 0.5f, 1.1000000238418579f, fract(_S17 * 0.73000001907348633f) - 0.5f));
                var u1_0 : vec3<f32> = normalize(cross(ax_0, vec3<f32>(1.0f, 0.0f, 0.10000000149011612f)));
                d_1 = u1_0 * vec3<f32>(cos(w_1)) + cross(ax_0, u1_0) * vec3<f32>(sin(w_1));
                p_1 = _S31;
                spread_2 = 1.0f;
            }
            else
            {
                p_1 = _S16.xyz;
                spread_2 = 0.41999998688697815f;
            }
            size_0 = 0.10000000149011612f;
        }
        else
        {
            if(kind_0 == 2.0f)
            {
                d_1[i32(1)] = d_1.y * 0.69999998807907104f + 0.25f;
                size_0 = 0.41999998688697815f;
                p_1 = _S31;
                spread_2 = spread_1;
            }
            else
            {
                if(kind_0 == 3.0f)
                {
                    if(bool((k_1 & (u32(1)))))
                    {
                        var spread_3 : f32 = spread_1 * 0.55000001192092896f;
                        p_1 = _S16.xyz;
                        spread_2 = spread_3;
                    }
                    else
                    {
                        p_1 = _S31;
                        spread_2 = spread_1;
                    }
                    size_0 = 0.10000000149011612f;
                }
                else
                {
                    if(kind_0 == 4.0f)
                    {
                        d_1 = normalize(d_1 + (r_0.xyz - vec3<f32>(0.5f)) * vec3<f32>(0.60000002384185791f));
                        var _S32 : f32 = 0.5f + 0.60000002384185791f * r_0.y;
                        size_0 = 0.10000000149011612f;
                        spread_2 = _S32;
                    }
                    else
                    {
                        if(kind_0 == 5.0f)
                        {
                            var w_2 : f32 = f32(k_1 % u32(12)) * 0.52359998226165771f;
                            d_1 = normalize(vec3<f32>(cos(w_2), 0.55000001192092896f + 0.25f * sin(w_2 * 2.0f), sin(w_2))) + (r_0.xyz - vec3<f32>(0.5f)) * vec3<f32>(0.070000000298023224f);
                            var _S33 : f32 = 0.34999999403953552f + 0.64999997615814209f * f32(k_1 / u32(12)) / 20.0f;
                            size_0 = 0.2199999988079071f;
                            spread_2 = _S33;
                        }
                        else
                        {
                            size_0 = 0.10000000149011612f;
                            spread_2 = spread_1;
                        }
                    }
                    p_1 = _S31;
                }
            }
        }
        var _S34 : vec3<f32> = star_at_0(&(_S15), d_1, t_2, spread_2);
        var _S35 : vec3<f32> = star_at_0(&(_S15), d_1, max(t_2 - size_0, 0.0f), spread_2);
        var x_4 : f32 = t_2 / life_0;
        var al_1 : f32 = 1.0f - x_4 * x_4;
        var birth_0 : f32 = exp(- t_2 * 15.0f);
        var _S36 : vec3<f32> = mix(p_1 * p_1 * vec3<f32>(3.0f) + p_1 * vec3<f32>(0.10000000149011612f), vec3<f32>(14.0f, 12.0f, 9.0f), vec3<f32>(birth_0));
        if(kind_0 == 2.0f)
        {
            p_1 = mix(vec3<f32>(6.5f, 3.0f, 0.75f), vec3<f32>(1.8999999761581421f, 0.5f, 0.070000000298023224f), vec3<f32>(x_4)) * vec3<f32>((1.0f + birth_0));
        }
        else
        {
            p_1 = _S36;
        }
        var _S37 : bool = kind_0 == 4.0f;
        if(_S37)
        {
            _S22 = true;
        }
        else
        {
            _S22 = (x_4 > 0.72000002861022949f);
        }
        if(_S22)
        {
            var tw_0 : f32 = step(0.55000001192092896f, fract(sin(floor(_S19 * 24.0f + r_0.z * 40.0f) * 12.899999618530273f + _S28 * 78.0f) * 4375.0f));
            var al_2 : f32 = al_1 * mix(0.25f, 1.7999999523162842f, tw_0);
            if(_S37)
            {
                p_1 = mix(p_1, vec3<f32>(9.0f, 7.5f, 5.5f), vec3<f32>(tw_0));
            }
            else
            {
            }
            al_0 = al_2;
        }
        else
        {
            al_0 = al_1;
        }
        var _S38 : vec3<f32> = p_1;
        p_1 = _S34;
        q_2 = _S35;
        size_0 = 0.085000000894069672f;
        col_0 = _S38;
    }
    var c0_0 : vec4<f32> = x2A_0(mat4x4<f32>(f_0.view_proj_nj_0.data_0[i32(0)][i32(0)], f_0.view_proj_nj_0.data_0[i32(0)][i32(1)], f_0.view_proj_nj_0.data_0[i32(0)][i32(2)], f_0.view_proj_nj_0.data_0[i32(0)][i32(3)], f_0.view_proj_nj_0.data_0[i32(1)][i32(0)], f_0.view_proj_nj_0.data_0[i32(1)][i32(1)], f_0.view_proj_nj_0.data_0[i32(1)][i32(2)], f_0.view_proj_nj_0.data_0[i32(1)][i32(3)], f_0.view_proj_nj_0.data_0[i32(2)][i32(0)], f_0.view_proj_nj_0.data_0[i32(2)][i32(1)], f_0.view_proj_nj_0.data_0[i32(2)][i32(2)], f_0.view_proj_nj_0.data_0[i32(2)][i32(3)], f_0.view_proj_nj_0.data_0[i32(3)][i32(0)], f_0.view_proj_nj_0.data_0[i32(3)][i32(1)], f_0.view_proj_nj_0.data_0[i32(3)][i32(2)], f_0.view_proj_nj_0.data_0[i32(3)][i32(3)]), vec4<f32>(p_1, 1.0f));
    var c1_0 : vec4<f32> = x2A_0(mat4x4<f32>(f_0.view_proj_nj_0.data_0[i32(0)][i32(0)], f_0.view_proj_nj_0.data_0[i32(0)][i32(1)], f_0.view_proj_nj_0.data_0[i32(0)][i32(2)], f_0.view_proj_nj_0.data_0[i32(0)][i32(3)], f_0.view_proj_nj_0.data_0[i32(1)][i32(0)], f_0.view_proj_nj_0.data_0[i32(1)][i32(1)], f_0.view_proj_nj_0.data_0[i32(1)][i32(2)], f_0.view_proj_nj_0.data_0[i32(1)][i32(3)], f_0.view_proj_nj_0.data_0[i32(2)][i32(0)], f_0.view_proj_nj_0.data_0[i32(2)][i32(1)], f_0.view_proj_nj_0.data_0[i32(2)][i32(2)], f_0.view_proj_nj_0.data_0[i32(2)][i32(3)], f_0.view_proj_nj_0.data_0[i32(3)][i32(0)], f_0.view_proj_nj_0.data_0[i32(3)][i32(1)], f_0.view_proj_nj_0.data_0[i32(3)][i32(2)], f_0.view_proj_nj_0.data_0[i32(3)][i32(3)]), vec4<f32>(q_2, 1.0f));
    var _S39 : f32 = c0_0.w;
    if((_S39 < 1.0f))
    {
        _S22 = true;
    }
    else
    {
        _S22 = ((c1_0.w) < 1.0f);
    }
    if(_S22)
    {
        return o_0;
    }
    var st_0 : vec2<f32> = (c1_0.xy / vec2<f32>(c1_0.w) - c0_0.xy / vec2<f32>(_S39)) * vec2<f32>(0.5f, -0.5f) * f_0.viewport_0.xy;
    var len_0 : f32 = length(st_0);
    var rp_0 : f32 = size_0 / (_S39 * f_0.up_0.w) * f_0.viewport_0.y * 0.5f;
    var _S40 : f32 = max(rp_0, 0.85000002384185791f);
    var hl_0 : f32 = _S40 + len_0 * 0.5f;
    var _S41 : vec4<f32> = x2A_0(mat4x4<f32>(f_0.view_proj_0.data_0[i32(0)][i32(0)], f_0.view_proj_0.data_0[i32(0)][i32(1)], f_0.view_proj_0.data_0[i32(0)][i32(2)], f_0.view_proj_0.data_0[i32(0)][i32(3)], f_0.view_proj_0.data_0[i32(1)][i32(0)], f_0.view_proj_0.data_0[i32(1)][i32(1)], f_0.view_proj_0.data_0[i32(1)][i32(2)], f_0.view_proj_0.data_0[i32(1)][i32(3)], f_0.view_proj_0.data_0[i32(2)][i32(0)], f_0.view_proj_0.data_0[i32(2)][i32(1)], f_0.view_proj_0.data_0[i32(2)][i32(2)], f_0.view_proj_0.data_0[i32(2)][i32(3)], f_0.view_proj_0.data_0[i32(3)][i32(0)], f_0.view_proj_0.data_0[i32(3)][i32(1)], f_0.view_proj_0.data_0[i32(3)][i32(2)], f_0.view_proj_0.data_0[i32(3)][i32(3)]), vec4<f32>((p_1 + q_2) * vec3<f32>(0.5f), 1.0f));
    var _S42 : vec2<f32>;
    if((len_0 > 0.0099999997764825821f))
    {
        _S42 = st_0 / vec2<f32>(len_0);
    }
    else
    {
        _S42 = vec2<f32>(1.0f, 0.0f);
    }
    capsule_0(&(o_0), vid_0, _S41, _S42, hl_0, _S40, 0.0f);
    o_0.c_0 = vec4<f32>(col_0, min(al_0, 1.0f) * mix(1.0f, 0.55000001192092896f, smooth_step_0(2.0f, 14.0f, len_0)) * min(1.0f, 0.34999999403953552f + rp_0));
    return o_0;
}

