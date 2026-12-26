@binding(60) @group(0) var<uniform> grid_size_0 : vec4<u32>;
struct Span_std140_0
{
    @align(16) first_0 : u32,
    @align(4) mask_0 : u32,
};

@binding(2) @group(0) var<uniform> r_0 : Span_std140_0;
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

@binding(4) @group(0) var<storage, read_write> ps_0 : array<Particle_std430_0>;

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
@binding(17) @group(0) var curl_0 : texture_3d<f32>;

@binding(8) @group(1) var s_rep_mip_0 : sampler;

@binding(16) @group(0) var hm_0 : texture_2d<f32>;

@binding(18) @group(0) var tr_0 : texture_2d<f32>;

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
};

@binding(1) @group(0) var<uniform> f_0 : Frame_std140_0;
@binding(5) @group(0) var<storage, read> prev_0 : array<u32>;

struct PF3_0
{
     x_0 : f32,
     y_0 : f32,
     z_0 : f32,
};

fn vector_x24init_0( p_0 : PF3_0) -> vec3<f32>
{
    return vec3<f32>(p_0.x_0, p_0.y_0, p_0.z_0);
}

fn smooth_step_0( a_0 : f32,  b_0 : f32,  x_1 : f32) -> f32
{
    var t_0 : f32 = saturate((x_1 - a_0) / (b_0 - a_0));
    return t_0 * t_0 * (3.0f - 2.0f * t_0);
}

fn _Texture_sample_0( this_0 : texture_3d<f32>,  s_0 : sampler,  p_1 : vec3<f32>) -> vec4<f32>
{
    return (textureSampleLevel((this_0), (s_0), (p_1), (0.0f)));
}

fn _Texture_read_0( this_1 : texture_2d<f32>,  p_2 : vec2<u32>) -> vec4<f32>
{
    var _S1 : vec3<i32> = vec3<i32>(vec2<i32>(p_2), i32(0));
    return (textureLoad((this_1), ((_S1)).xy, ((_S1)).z));
}

struct Level_0
{
     v_0 : f32,
};

fn level_0( v_1 : f32) -> Level_0
{
    var l_0 : Level_0;
    l_0.v_0 = v_1;
    return l_0;
}

fn _Texture_sample_1( this_2 : texture_2d<f32>,  s_1 : sampler,  p_3 : vec2<f32>,  l_1 : Level_0) -> vec4<f32>
{
    return (textureSampleLevel((this_2), (s_1), (p_3), (l_1.v_0)));
}

fn rnd_0( s_2 : ptr<function, u32>) -> f32
{
    var _S2 : u32 = (*s_2) * u32(747796405) + u32(2891336453);
    (*s_2) = _S2;
    var w_0 : u32 = ((((_S2 >> ((((_S2 >> (u32(28)))) + u32(4))))) ^ (_S2))) * u32(277803737);
    return f32((((w_0 >> (u32(22)))) ^ (w_0))) * 2.32830643653869629e-10f;
}

fn self_shade_0( kind_1 : u32,  seed_1 : u32,  t_1 : f32,  o_0 : vec2<f32>) -> vec2<f32>
{
    var _S3 : bool;
    if(kind_1 != u32(3))
    {
        _S3 = kind_1 != u32(2);
    }
    else
    {
        _S3 = false;
    }
    if(_S3)
    {
        return o_0;
    }
    var h_0 : f32 = f32((((seed_1 >> (u32(4)))) & (u32(255)))) / 255.0f;
    var _S4 : f32 = t_1 * t_1;
    return min(o_0, vec2<f32>(mix(mix(0.10000000149011612f, 0.57999998331069946f, h_0 * h_0), 0.75f, _S4), mix(mix(0.5f, 1.0f, h_0), 1.0f, _S4)));
}

fn PF3_x24init_0( v_2 : vec3<f32>) -> PF3_0
{
    var _S5 : PF3_0;
    _S5.x_0 = v_2.x;
    _S5.y_0 = v_2.y;
    _S5.z_0 = v_2.z;
    return _S5;
}

struct Particle_0
{
     pos_0 : PF3_0,
     age_0 : f32,
     vel_0 : PF3_0,
     life_0 : f32,
     size_0 : f32,
     grow_0 : f32,
     mass_0 : f32,
     seed_0 : u32,
     sun_0 : f32,
     sky_0 : f32,
     r0_0 : f32,
     kind_0 : u32,
};

fn height_fast_0( _S6 : texture_2d<f32>,  _S7 : vec2<f32>) -> f32
{
    var q_0 : vec2<f32> = (_S7 - u_0.hmap_0.xy) * vec2<f32>(u_0.hmap_0.z);
    var fl_0 : vec2<f32> = floor(q_0);
    var t_2 : vec2<f32> = q_0 - fl_0;
    var _S8 : vec2<i32> = vec2<i32>(fl_0);
    var hi_0 : vec2<i32> = u_0.hsize_0.xy - vec2<i32>(i32(1));
    var _S9 : vec2<i32> = vec2<i32>(i32(0));
    var _S10 : f32 = t_2.x;
    return mix(mix(_Texture_read_0(_S6, vec2<u32>(clamp(_S8, _S9, hi_0))).x, _Texture_read_0(_S6, vec2<u32>(clamp(_S8 + vec2<i32>(i32(1), i32(0)), _S9, hi_0))).x, _S10), mix(_Texture_read_0(_S6, vec2<u32>(clamp(_S8 + vec2<i32>(i32(0), i32(1)), _S9, hi_0))).x, _Texture_read_0(_S6, vec2<u32>(clamp(_S8 + vec2<i32>(i32(1), i32(1)), _S9, hi_0))).x, _S10), t_2.y);
}

fn height_at_0( _S11 : texture_2d<f32>,  _S12 : vec2<f32>,  _S13 : ptr<function, vec2<f32>>) -> f32
{
    var q_1 : vec2<f32> = (_S12 - u_0.hmap_0.xy) * vec2<f32>(u_0.hmap_0.z);
    var fl_1 : vec2<f32> = floor(q_1);
    var t_3 : vec2<f32> = q_1 - fl_1;
    var _S14 : vec2<i32> = vec2<i32>(fl_1);
    var s_3 : vec2<f32> = vec2<f32>(1.0f) - t_3;
    var _S15 : vec2<f32> = vec2<f32>(6.0f);
    var _S16 : vec2<f32> = vec2<f32>(3.0f);
    var _S17 : vec2<f32> = vec2<f32>(4.0f);
    var _S18 : array<vec2<f32>, i32(4)> = array<vec2<f32>, i32(4)>( s_3 * s_3 * s_3 / _S15, (_S16 * t_3 * t_3 * t_3 - _S15 * t_3 * t_3 + _S17) / _S15, (_S16 * s_3 * s_3 * s_3 - _S15 * s_3 * s_3 + _S17) / _S15, t_3 * t_3 * t_3 / _S15 );
    var _S19 : vec2<f32> = vec2<f32>(2.0f);
    var _S20 : array<vec2<f32>, i32(4)> = array<vec2<f32>, i32(4)>( vec2<f32>(-0.5f) * s_3 * s_3, vec2<f32>(1.5f) * t_3 * t_3 - _S19 * t_3, vec2<f32>(-1.5f) * s_3 * s_3 + _S19 * s_3, vec2<f32>(0.5f) * t_3 * t_3 );
    var g_0 : vec2<f32> = vec2<f32>(0.0f);
    var _S21 : vec2<i32> = u_0.hsize_0.xy - vec2<i32>(i32(1));
    var b_1 : i32 = i32(0);
    var r_1 : f32 = 0.0f;
    loop
    {
        if((b_1 < i32(4)))
        {
        }
        else
        {
            break;
        }
        var c_0 : i32 = i32(0);
        var a_1 : f32 = 0.0f;
        var ad_0 : f32 = 0.0f;
        loop
        {
            if((c_0 < i32(4)))
            {
            }
            else
            {
                break;
            }
            var v_3 : f32 = _Texture_read_0(_S11, vec2<u32>(clamp(_S14 + vec2<i32>(c_0 - i32(1), b_1 - i32(1)), vec2<i32>(i32(0)), _S21))).x;
            var a_2 : f32 = a_1 + _S18[c_0].x * v_3;
            var ad_1 : f32 = ad_0 + _S20[c_0].x * v_3;
            c_0 = c_0 + i32(1);
            a_1 = a_2;
            ad_0 = ad_1;
        }
        var _S22 : f32 = _S18[b_1].y;
        var r_2 : f32 = r_1 + _S22 * a_1;
        g_0[i32(0)] = g_0[i32(0)] + _S22 * ad_0;
        g_0[i32(1)] = g_0[i32(1)] + _S20[b_1].y * a_1;
        b_1 = b_1 + i32(1);
        r_1 = r_2;
    }
    (*_S13) = g_0 * vec2<f32>(u_0.hmap_0.z);
    return r_1;
}

fn grid_read_0( _S23 : vec3<f32>) -> f32
{
    var _S24 : vec3<i32> = vec3<i32>(floor(_S23));
    var _S25 : vec3<f32> = _S23 - vec3<f32>(_S24);
    var _S26 : bool;
    if((any(((_S24 < vec3<i32>(i32(0)))))))
    {
        _S26 = true;
    }
    else
    {
        _S26 = (any(((_S24 >= (vec3<i32>(i32(64), i32(20), i32(64)) - vec3<i32>(i32(1)))))));
    }
    if(_S26)
    {
        return 0.0f;
    }
    var k_0 : i32 = i32(0);
    var r_3 : f32 = 0.0f;
    loop
    {
        if((k_0 < i32(8)))
        {
        }
        else
        {
            break;
        }
        var c_1 : vec3<i32> = vec3<i32>((k_0 & (i32(1))), (((k_0 >> (u32(1)))) & (i32(1))), (k_0 >> (u32(2))));
        var j_0 : vec3<i32> = _S24 + c_1;
        var w_1 : vec3<f32> = mix(vec3<f32>(1.0f) - _S25, _S25, vec3<f32>(c_1));
        var r_4 : f32 = r_3 + w_1.x * w_1.y * w_1.z * f32(prev_0[(j_0.y * i32(64) + j_0.z) * i32(64) + j_0.x]);
        k_0 = k_0 + i32(1);
        r_3 = r_4;
    }
    return r_3 * 0.000244140625f;
}

fn occlusion_0( _S27 : vec4<f32>,  _S28 : vec3<f32>,  _S29 : vec3<f32>,  _S30 : f32) -> vec2<f32>
{
    var _S31 : vec3<f32> = (_S28 - _S27.xyz) / vec3<f32>(_S27.w) - vec3<f32>(0.5f);
    var _S32 : f32 = 0.55000001192092896f + 0.5f * _S30;
    var i_0 : i32 = i32(0);
    var t_4 : f32 = _S32;
    var dt_0 : f32 = 0.75f;
    var s_4 : f32 = 0.0f;
    loop
    {
        if((i_0 < i32(6)))
        {
        }
        else
        {
            break;
        }
        var s_5 : f32 = s_4 + grid_read_0(_S31 + _S29 * vec3<f32>(t_4)) * dt_0;
        var t_5 : f32 = t_4 + dt_0;
        var dt_1 : f32 = dt_0 * 1.3500000238418579f;
        i_0 = i_0 + i32(1);
        t_4 = t_5;
        dt_0 = dt_1;
        s_4 = s_5;
    }
    var _S33 : f32 = 0.60000002384185791f + 0.40000000596046448f * _S30;
    i_0 = i32(0);
    t_4 = _S33;
    dt_0 = 0.89999997615814209f;
    var k_1 : f32 = 0.0f;
    loop
    {
        if((i_0 < i32(3)))
        {
        }
        else
        {
            break;
        }
        var k_2 : f32 = k_1 + grid_read_0(_S31 + vec3<f32>(0.0f, 1.0f, 0.0f) * vec3<f32>(t_4)) * dt_0;
        var t_6 : f32 = t_4 + dt_0;
        var dt_2 : f32 = dt_0 * 1.3999999761581421f;
        i_0 = i_0 + i32(1);
        t_4 = t_6;
        dt_0 = dt_2;
        k_1 = k_2;
    }
    var _S34 : f32 = - s_4;
    return vec2<f32>(0.62000000476837158f * exp(_S34) + 0.37999999523162842f * exp(_S34 * 0.2199999988079071f), 0.64999997615814209f * exp(- k_1 * 0.80000001192092896f) + 0.34999999403953552f);
}

fn relight_0( _S35 : ptr<function, Particle_0>,  _S36 : u32,  _S37 : u32,  _S38 : vec3<f32>,  _S39 : f32)
{
    var _S40 : u32 = ((*_S35).seed_0 + u32(f_0.jitter_0.z)) % _S37;
    if(bool(_S40))
    {
        return;
    }
    var s_6 : u32 = (*_S35).seed_0 + u32(f_0.jitter_0.z) * u32(31);
    var _S41 : f32 = (*_S35).age_0 / (*_S35).life_0;
    var _S42 : vec3<f32> = f_0.sun_dir_0.xyz;
    var _S43 : f32 = rnd_0(&(s_6));
    var o_1 : vec2<f32> = self_shade_0((*_S35).kind_0, (*_S35).seed_0, _S41, occlusion_0(u_0.grid_prev_0, _S38, _S42, _S43));
    var m_0 : f32 = 1.0f - exp(- _S39 * 13.0f * f32(_S37));
    (*_S35).sun_0 = mix((*_S35).sun_0, o_1.x, m_0);
    (*_S35).sky_0 = mix((*_S35).sky_0, o_1.y, m_0);
    return;
}

@compute
@workgroup_size(64, 1, 1)
fn fx_grain(@builtin(global_invocation_id) thread_id_0 : vec3<u32>)
{
    if((any(((thread_id_0 >= (grid_size_0.xyz))))))
    {
        return;
    }
    var id_0 : u32 = thread_id_0.x;
    var _S44 : u32 = ((r_0.first_0 + id_0) & ((r_0.mask_0)));
    var _S45 : PF3_0 = PF3_0( ps_0[_S44].pos_0.x_0, ps_0[_S44].pos_0.y_0, ps_0[_S44].pos_0.z_0 );
    var _S46 : PF3_0 = PF3_0( ps_0[_S44].vel_0.x_0, ps_0[_S44].vel_0.y_0, ps_0[_S44].vel_0.z_0 );
    var p_4 : Particle_0;
    p_4.pos_0 = _S45;
    p_4.age_0 = ps_0[_S44].age_0;
    p_4.vel_0 = _S46;
    p_4.life_0 = ps_0[_S44].life_0;
    p_4.size_0 = ps_0[_S44].size_0;
    p_4.grow_0 = ps_0[_S44].grow_0;
    p_4.mass_0 = ps_0[_S44].mass_0;
    p_4.seed_0 = ps_0[_S44].seed_0;
    p_4.sun_0 = ps_0[_S44].sun_0;
    p_4.sky_0 = ps_0[_S44].sky_0;
    p_4.r0_0 = ps_0[_S44].r0_0;
    p_4.kind_0 = ps_0[_S44].kind_0;
    if(((p_4.age_0) >= (p_4.life_0)))
    {
        return;
    }
    var dt_3 : f32 = u_0.drift_prev_0.w;
    var x_2 : vec3<f32> = vector_x24init_0(p_4.pos_0);
    var v_4 : vec3<f32> = vector_x24init_0(p_4.vel_0);
    p_4.age_0 = p_4.age_0 + dt_3;
    if(((p_4.grow_0) >= 0.0f))
    {
        var _S47 : bool;
        var k_3 : f32;
        if((p_4.kind_0) == u32(6))
        {
            k_3 = 1.1000000238418579f;
        }
        else
        {
            if((p_4.kind_0) == u32(5))
            {
                k_3 = 4.5f;
            }
            else
            {
                if((p_4.kind_0) == u32(4))
                {
                    _S47 = true;
                }
                else
                {
                    _S47 = (p_4.kind_0) == u32(8);
                }
                if(_S47)
                {
                    k_3 = 1.2999999523162842f;
                }
                else
                {
                    k_3 = mix(3.2000000476837158f, 0.34999999403953552f, smooth_step_0(0.0012000000569969416f, 0.008999999612569809f, p_4.size_0));
                }
            }
        }
        var air_0 : vec3<f32> = u_0.wind_0.xyz * vec3<f32>(0.69999998807907104f) + _Texture_sample_0(curl_0, s_rep_mip_0, x_2 * vec3<f32>(0.55000001192092896f) + vec3<f32>((u_0.wind_0.w * 0.05000000074505806f))).xyz * vec3<f32>(1.3999999761581421f);
        var ex_0 : f32 = exp(- k_3 * dt_3);
        v_4 = air_0 + (v_4 - air_0) * vec3<f32>(ex_0);
        v_4[i32(1)] = v_4[i32(1)] - 9.8100004196166992f * (1.0f - ex_0) / k_3;
        var _S48 : vec3<f32> = x_2 + v_4 * vec3<f32>(dt_3);
        x_2 = _S48;
        var g_1 : vec2<f32>;
        if(((_S48.y) < (height_fast_0(hm_0, _S48.xz) + 0.25f)))
        {
            var _S49 : f32 = height_at_0(hm_0, x_2.xz, &(g_1));
            var t_7 : vec4<f32> = _Texture_sample_1(tr_0, s_rep_mip_0, x_2.xz / vec2<f32>(40.959999084472656f), level_0(0.0f));
            var _S50 : f32 = t_7.x;
            var h_1 : f32 = _S49 + (0.20000000298023224f * t_7.y - 0.34999999403953552f * _S50);
            if(((x_2.y) < h_1))
            {
                var n_0 : vec3<f32> = normalize(vec3<f32>(- g_1.x, 1.0f, - g_1.y));
                var vn_0 : f32 = dot(v_4, n_0);
                x_2[i32(1)] = h_1 + p_4.size_0 * 0.40000000596046448f;
                if((p_4.kind_0) == u32(6))
                {
                    var _S51 : vec3<f32> = n_0 * vec3<f32>(vn_0);
                    v_4 = (v_4 - _S51) * vec3<f32>(0.60000002384185791f) - _S51 * vec3<f32>(0.34999999403953552f);
                    p_4.life_0 = min(p_4.life_0, p_4.age_0 + 0.34999999403953552f);
                }
                else
                {
                    if((p_4.kind_0) == u32(4))
                    {
                        _S47 = true;
                    }
                    else
                    {
                        _S47 = (p_4.kind_0) == u32(5);
                    }
                    if(_S47)
                    {
                        _S47 = true;
                    }
                    else
                    {
                        _S47 = (p_4.kind_0) == u32(8);
                    }
                    if(_S47)
                    {
                        if((vn_0 > -1.2000000476837158f))
                        {
                            p_4.grow_0 = -1.0f;
                            p_4.life_0 = min(p_4.life_0, p_4.age_0 + 1.6000000238418579f);
                            v_4 = vec3<f32>(0.0f);
                        }
                        else
                        {
                            var _S52 : vec3<f32> = n_0 * vec3<f32>(vn_0);
                            v_4 = (v_4 - _S52) * vec3<f32>(0.40000000596046448f) - _S52 * vec3<f32>(0.20000000298023224f);
                        }
                    }
                    else
                    {
                        if((vn_0 > -1.6000000238418579f))
                        {
                            _S47 = true;
                        }
                        else
                        {
                            _S47 = ((p_4.size_0) < 0.0040000001899898052f);
                        }
                        if(_S47)
                        {
                            p_4.grow_0 = -1.0f;
                            p_4.life_0 = min(p_4.life_0, p_4.age_0 + 0.05000000074505806f + 0.30000001192092896f * p_4.size_0 / 0.0099999997764825821f);
                            p_4.sun_0 = p_4.sun_0 * (1.0f - 0.80000001192092896f * saturate(_S50 * 4.0f));
                            v_4 = vec3<f32>(0.0f);
                        }
                        else
                        {
                            var _S53 : vec3<f32> = n_0 * vec3<f32>(vn_0);
                            v_4 = (v_4 - _S53) * vec3<f32>(0.44999998807907104f) - _S53 * vec3<f32>(0.2199999988079071f);
                        }
                    }
                }
            }
        }
    }
    if(((p_4.grow_0) >= 0.0f))
    {
        relight_0(&(p_4), id_0, u32(4), x_2, dt_3);
    }
    p_4.pos_0 = PF3_x24init_0(x_2);
    p_4.vel_0 = PF3_x24init_0(v_4);
    var _S54 : u32 = ((r_0.first_0 + id_0) & ((r_0.mask_0)));
    ps_0[_S54].pos_0.x_0 = p_4.pos_0.x_0;
    ps_0[_S54].pos_0.y_0 = p_4.pos_0.y_0;
    ps_0[_S54].pos_0.z_0 = p_4.pos_0.z_0;
    ps_0[_S54].age_0 = p_4.age_0;
    ps_0[_S54].vel_0.x_0 = p_4.vel_0.x_0;
    ps_0[_S54].vel_0.y_0 = p_4.vel_0.y_0;
    ps_0[_S54].vel_0.z_0 = p_4.vel_0.z_0;
    ps_0[_S54].life_0 = p_4.life_0;
    ps_0[_S54].size_0 = p_4.size_0;
    ps_0[_S54].grow_0 = p_4.grow_0;
    ps_0[_S54].mass_0 = p_4.mass_0;
    ps_0[_S54].seed_0 = p_4.seed_0;
    ps_0[_S54].sun_0 = p_4.sun_0;
    ps_0[_S54].sky_0 = p_4.sky_0;
    ps_0[_S54].r0_0 = p_4.r0_0;
    ps_0[_S54].kind_0 = p_4.kind_0;
    return;
}

