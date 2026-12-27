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
@binding(16) @group(0) var hm_0 : texture_2d<f32>;

@binding(17) @group(0) var curl_0 : texture_3d<f32>;

@binding(8) @group(1) var s_rep_mip_0 : sampler;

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
@binding(5) @group(0) var<storage, read> prev_0 : array<u32>;

@binding(6) @group(0) var<storage, read_write> cur_0 : array<atomic<u32>>;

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

fn _Texture_read_0( this_0 : texture_2d<f32>,  p_1 : vec2<u32>) -> vec4<f32>
{
    var _S1 : vec3<i32> = vec3<i32>(vec2<i32>(p_1), i32(0));
    return (textureLoad((this_0), ((_S1)).xy, ((_S1)).z));
}

fn _Texture_sample_0( this_1 : texture_3d<f32>,  s_0 : sampler,  p_2 : vec3<f32>) -> vec4<f32>
{
    return (textureSampleLevel((this_1), (s_0), (p_2), (0.0f)));
}

fn rnd_0( s_1 : ptr<function, u32>) -> f32
{
    var _S2 : u32 = (*s_1) * u32(747796405) + u32(2891336453);
    (*s_1) = _S2;
    var w_0 : u32 = ((((_S2 >> ((((_S2 >> (u32(28)))) + u32(4))))) ^ (_S2))) * u32(277803737);
    return f32((((w_0 >> (u32(22)))) ^ (w_0))) * 2.32830643653869629e-10f;
}

fn self_shade_0( kind_1 : u32,  seed_1 : u32,  t_0 : f32,  o_0 : vec2<f32>) -> vec2<f32>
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
    var _S4 : f32 = t_0 * t_0;
    return min(o_0, vec2<f32>(mix(mix(0.10000000149011612f, 0.57999998331069946f, h_0 * h_0), 0.75f, _S4), mix(mix(0.5f, 1.0f, h_0), 1.0f, _S4)));
}

fn PF3_x24init_0( v_0 : vec3<f32>) -> PF3_0
{
    var _S5 : PF3_0;
    _S5.x_0 = v_0.x;
    _S5.y_0 = v_0.y;
    _S5.z_0 = v_0.z;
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
    var t_1 : vec2<f32> = q_0 - fl_0;
    var _S8 : vec2<i32> = vec2<i32>(fl_0);
    var hi_0 : vec2<i32> = u_0.hsize_0.xy - vec2<i32>(i32(1));
    var _S9 : vec2<i32> = vec2<i32>(i32(0));
    var _S10 : f32 = t_1.x;
    return mix(mix(_Texture_read_0(_S6, vec2<u32>(clamp(_S8, _S9, hi_0))).x, _Texture_read_0(_S6, vec2<u32>(clamp(_S8 + vec2<i32>(i32(1), i32(0)), _S9, hi_0))).x, _S10), mix(_Texture_read_0(_S6, vec2<u32>(clamp(_S8 + vec2<i32>(i32(0), i32(1)), _S9, hi_0))).x, _Texture_read_0(_S6, vec2<u32>(clamp(_S8 + vec2<i32>(i32(1), i32(1)), _S9, hi_0))).x, _S10), t_1.y);
}

fn grid_read_0( _S11 : vec3<f32>) -> f32
{
    var _S12 : vec3<i32> = vec3<i32>(floor(_S11));
    var _S13 : vec3<f32> = _S11 - vec3<f32>(_S12);
    var _S14 : bool;
    if((any(((_S12 < vec3<i32>(i32(0)))))))
    {
        _S14 = true;
    }
    else
    {
        _S14 = (any(((_S12 >= (vec3<i32>(i32(64), i32(20), i32(64)) - vec3<i32>(i32(1)))))));
    }
    if(_S14)
    {
        return 0.0f;
    }
    var k_0 : i32 = i32(0);
    var r_1 : f32 = 0.0f;
    loop
    {
        if((k_0 < i32(8)))
        {
        }
        else
        {
            break;
        }
        var c_0 : vec3<i32> = vec3<i32>((k_0 & (i32(1))), (((k_0 >> (u32(1)))) & (i32(1))), (k_0 >> (u32(2))));
        var j_0 : vec3<i32> = _S12 + c_0;
        var w_1 : vec3<f32> = mix(vec3<f32>(1.0f) - _S13, _S13, vec3<f32>(c_0));
        var r_2 : f32 = r_1 + w_1.x * w_1.y * w_1.z * f32(prev_0[(j_0.y * i32(64) + j_0.z) * i32(64) + j_0.x]);
        k_0 = k_0 + i32(1);
        r_1 = r_2;
    }
    return r_1 * 0.000244140625f;
}

fn occlusion_0( _S15 : vec4<f32>,  _S16 : vec3<f32>,  _S17 : vec3<f32>,  _S18 : f32) -> vec2<f32>
{
    var _S19 : vec3<f32> = (_S16 - _S15.xyz) / vec3<f32>(_S15.w) - vec3<f32>(0.5f);
    var _S20 : f32 = 0.55000001192092896f + 0.5f * _S18;
    var i_0 : i32 = i32(0);
    var t_2 : f32 = _S20;
    var dt_0 : f32 = 0.75f;
    var s_2 : f32 = 0.0f;
    loop
    {
        if((i_0 < i32(6)))
        {
        }
        else
        {
            break;
        }
        var s_3 : f32 = s_2 + grid_read_0(_S19 + _S17 * vec3<f32>(t_2)) * dt_0;
        var t_3 : f32 = t_2 + dt_0;
        var dt_1 : f32 = dt_0 * 1.3500000238418579f;
        i_0 = i_0 + i32(1);
        t_2 = t_3;
        dt_0 = dt_1;
        s_2 = s_3;
    }
    var _S21 : f32 = 0.60000002384185791f + 0.40000000596046448f * _S18;
    i_0 = i32(0);
    t_2 = _S21;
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
        var k_2 : f32 = k_1 + grid_read_0(_S19 + vec3<f32>(0.0f, 1.0f, 0.0f) * vec3<f32>(t_2)) * dt_0;
        var t_4 : f32 = t_2 + dt_0;
        var dt_2 : f32 = dt_0 * 1.3999999761581421f;
        i_0 = i_0 + i32(1);
        t_2 = t_4;
        dt_0 = dt_2;
        k_1 = k_2;
    }
    var _S22 : f32 = - s_2;
    return vec2<f32>(0.62000000476837158f * exp(_S22) + 0.37999999523162842f * exp(_S22 * 0.2199999988079071f), 0.64999997615814209f * exp(- k_1 * 0.80000001192092896f) + 0.34999999403953552f);
}

fn relight_0( _S23 : ptr<function, Particle_0>,  _S24 : u32,  _S25 : u32,  _S26 : vec3<f32>,  _S27 : f32)
{
    var _S28 : u32 = ((*_S23).seed_0 + u32(f_0.jitter_0.z)) % _S25;
    if(_S28 == u32(0))
    {
        var s_4 : u32 = (*_S23).seed_0 + u32(f_0.jitter_0.z) * u32(31);
        var _S29 : f32 = (*_S23).age_0 / (*_S23).life_0;
        var _S30 : vec3<f32> = f_0.sun_dir_0.xyz;
        var _S31 : f32 = rnd_0(&(s_4));
        var o_1 : vec2<f32> = self_shade_0((*_S23).kind_0, (*_S23).seed_0, _S29, occlusion_0(u_0.grid_prev_0, _S26, _S30, _S31));
        var m_0 : f32 = 1.0f - exp(- _S27 * 13.0f * f32(_S25));
        (*_S23).sun_0 = mix((*_S23).sun_0, o_1.x, m_0);
        (*_S23).sky_0 = mix((*_S23).sky_0, o_1.y, m_0);
    }
    return;
}

fn grid_add_0( _S32 : vec3<f32>,  _S33 : f32)
{
    var _S34 : vec3<i32> = vec3<i32>(floor(_S32));
    var _S35 : vec3<f32> = _S32 - vec3<f32>(_S34);
    var _S36 : bool;
    if((any(((_S34 < vec3<i32>(i32(0)))))))
    {
        _S36 = true;
    }
    else
    {
        _S36 = (any(((_S34 >= (vec3<i32>(i32(64), i32(20), i32(64)) - vec3<i32>(i32(1)))))));
    }
    if(_S36)
    {
        return;
    }
    var k_3 : i32 = i32(0);
    loop
    {
        if((k_3 < i32(8)))
        {
        }
        else
        {
            break;
        }
        var c_1 : vec3<i32> = vec3<i32>((k_3 & (i32(1))), (((k_3 >> (u32(1)))) & (i32(1))), (k_3 >> (u32(2))));
        var j_1 : vec3<i32> = _S34 + c_1;
        var w_2 : vec3<f32> = mix(vec3<f32>(1.0f) - _S35, _S35, vec3<f32>(c_1));
        var n_0 : u32 = u32(_S33 * w_2.x * w_2.y * w_2.z * 4096.0f);
        if(bool(n_0))
        {
            var _S37 : u32 = atomicAdd(&(cur_0[(j_1.y * i32(64) + j_1.z) * i32(64) + j_1.x]), n_0);
        }
        k_3 = k_3 + i32(1);
    }
    return;
}

@compute
@workgroup_size(64, 1, 1)
fn fx_dust(@builtin(global_invocation_id) thread_id_0 : vec3<u32>)
{
    if((any(((thread_id_0 >= (grid_size_0.xyz))))))
    {
        return;
    }
    var id_0 : u32 = thread_id_0.x;
    var _S38 : u32 = ((r_0.first_0 + id_0) & ((r_0.mask_0)));
    var _S39 : PF3_0 = PF3_0( ps_0[_S38].pos_0.x_0, ps_0[_S38].pos_0.y_0, ps_0[_S38].pos_0.z_0 );
    var _S40 : PF3_0 = PF3_0( ps_0[_S38].vel_0.x_0, ps_0[_S38].vel_0.y_0, ps_0[_S38].vel_0.z_0 );
    var p_3 : Particle_0;
    p_3.pos_0 = _S39;
    p_3.age_0 = ps_0[_S38].age_0;
    p_3.vel_0 = _S40;
    p_3.life_0 = ps_0[_S38].life_0;
    p_3.size_0 = ps_0[_S38].size_0;
    p_3.grow_0 = ps_0[_S38].grow_0;
    p_3.mass_0 = ps_0[_S38].mass_0;
    p_3.seed_0 = ps_0[_S38].seed_0;
    p_3.sun_0 = ps_0[_S38].sun_0;
    p_3.sky_0 = ps_0[_S38].sky_0;
    p_3.r0_0 = ps_0[_S38].r0_0;
    p_3.kind_0 = ps_0[_S38].kind_0;
    if(((p_3.age_0) >= (p_3.life_0)))
    {
        return;
    }
    var dt_3 : f32 = u_0.drift_prev_0.w;
    var _S41 : vec3<f32> = vector_x24init_0(p_3.pos_0);
    var x_1 : vec3<f32> = _S41;
    var _S42 : vec3<f32> = vector_x24init_0(p_3.vel_0);
    var v_1 : vec3<f32> = _S42;
    var _S43 : f32 = p_3.age_0 + dt_3;
    p_3.age_0 = _S43;
    var _S44 : f32 = height_fast_0(hm_0, _S41.xz);
    var e_0 : f32 = exp(- _S43 * 1.6000000238418579f);
    var sp_0 : f32 = length(_S42);
    var air_1 : vec3<f32> = u_0.wind_0.xyz * vec3<f32>(mix(0.25f, 1.0f, saturate((_S41.y - _S44) * 0.5f))) + (_Texture_sample_0(curl_0, s_rep_mip_0, _S41 * vec3<f32>(0.23000000417232513f) + vec3<f32>(0.0f, u_0.wind_0.w * 0.10000000149011612f, 0.0f)).xyz * vec3<f32>((0.44999998807907104f + 0.80000001192092896f * e_0)) + _Texture_sample_0(curl_0, s_rep_mip_0, _S41 * vec3<f32>(0.85000002384185791f) + vec3<f32>(vec3<u32>((((p_3.seed_0) & (u32(3)))))) * vec3<f32>(0.25f) + vec3<f32>((u_0.wind_0.w * 0.070000000298023224f))).xyz * vec3<f32>((0.30000001192092896f + 1.2000000476837158f * e_0))) * vec3<f32>((0.5f + 0.090000003576278687f * min(sp_0, 8.0f)));
    air_1[i32(1)] = air_1[i32(1)] * 0.44999998807907104f;
    var k_4 : f32;
    if((p_3.kind_0) == u32(2))
    {
        k_4 = 2.2000000476837158f;
    }
    else
    {
        k_4 = mix(1.5f, 4.0f, 1.0f - e_0);
    }
    v_1 = air_1 + (v_1 - air_1) * vec3<f32>(exp(- k_4 * dt_3));
    var _S45 : f32;
    if((p_3.kind_0) == u32(1))
    {
        _S45 = -0.10000000149011612f;
    }
    else
    {
        _S45 = 0.62000000476837158f;
    }
    v_1[i32(1)] = v_1[i32(1)] - _S45 * dt_3 * k_4;
    var _S46 : vec3<f32> = x_1 + v_1 * vec3<f32>(dt_3);
    x_1 = _S46;
    var lift_0 : f32 = _S44 + p_3.size_0 * 0.31999999284744263f;
    if(((_S46.y) < lift_0))
    {
        x_1[i32(1)] = x_1[i32(1)] + (lift_0 - x_1.y) * (1.0f - exp(-10.0f * dt_3));
        v_1[i32(1)] = max(v_1.y, 0.0f);
    }
    p_3.size_0 = p_3.size_0 + p_3.grow_0 * dt_3 * (0.34999999403953552f + 0.75f * exp(- p_3.age_0 * 2.2000000476837158f) + 0.05000000074505806f * sp_0);
    relight_0(&(p_3), id_0, u32(2), x_1, dt_3);
    p_3.pos_0 = PF3_x24init_0(x_1);
    p_3.vel_0 = PF3_x24init_0(v_1);
    var _S47 : u32 = ((r_0.first_0 + id_0) & ((r_0.mask_0)));
    ps_0[_S47].pos_0.x_0 = p_3.pos_0.x_0;
    ps_0[_S47].pos_0.y_0 = p_3.pos_0.y_0;
    ps_0[_S47].pos_0.z_0 = p_3.pos_0.z_0;
    ps_0[_S47].age_0 = p_3.age_0;
    ps_0[_S47].vel_0.x_0 = p_3.vel_0.x_0;
    ps_0[_S47].vel_0.y_0 = p_3.vel_0.y_0;
    ps_0[_S47].vel_0.z_0 = p_3.vel_0.z_0;
    ps_0[_S47].life_0 = p_3.life_0;
    ps_0[_S47].size_0 = p_3.size_0;
    ps_0[_S47].grow_0 = p_3.grow_0;
    ps_0[_S47].mass_0 = p_3.mass_0;
    ps_0[_S47].seed_0 = p_3.seed_0;
    ps_0[_S47].sun_0 = p_3.sun_0;
    ps_0[_S47].sky_0 = p_3.sky_0;
    ps_0[_S47].r0_0 = p_3.r0_0;
    ps_0[_S47].kind_0 = p_3.kind_0;
    grid_add_0((x_1 - u_0.grid_cur_0.xyz) / vec3<f32>(u_0.grid_cur_0.w) - vec3<f32>(0.5f), p_3.mass_0 * min(1.0f, pow(p_3.r0_0 / p_3.size_0, 1.1000000238418579f)) * (1.0f - p_3.age_0 / p_3.life_0) * 3.0999999046325684f * min(p_3.size_0 * p_3.size_0, 0.15999999642372131f) / (u_0.grid_cur_0.w * u_0.grid_cur_0.w));
    return;
}

