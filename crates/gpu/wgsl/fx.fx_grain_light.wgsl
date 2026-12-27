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

fn rnd_0( s_0 : ptr<function, u32>) -> f32
{
    var _S1 : u32 = (*s_0) * u32(747796405) + u32(2891336453);
    (*s_0) = _S1;
    var w_0 : u32 = ((((_S1 >> ((((_S1 >> (u32(28)))) + u32(4))))) ^ (_S1))) * u32(277803737);
    return f32((((w_0 >> (u32(22)))) ^ (w_0))) * 2.32830643653869629e-10f;
}

fn self_shade_0( kind_1 : u32,  seed_1 : u32,  t_0 : f32,  o_0 : vec2<f32>) -> vec2<f32>
{
    var _S2 : bool;
    if(kind_1 != u32(3))
    {
        _S2 = kind_1 != u32(2);
    }
    else
    {
        _S2 = false;
    }
    if(_S2)
    {
        return o_0;
    }
    var h_0 : f32 = f32((((seed_1 >> (u32(4)))) & (u32(255)))) / 255.0f;
    var _S3 : f32 = t_0 * t_0;
    return min(o_0, vec2<f32>(mix(mix(0.10000000149011612f, 0.57999998331069946f, h_0 * h_0), 0.75f, _S3), mix(mix(0.5f, 1.0f, h_0), 1.0f, _S3)));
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

fn grid_read_0( _S4 : vec3<f32>) -> f32
{
    var _S5 : vec3<i32> = vec3<i32>(floor(_S4));
    var _S6 : vec3<f32> = _S4 - vec3<f32>(_S5);
    var _S7 : bool;
    if((any(((_S5 < vec3<i32>(i32(0)))))))
    {
        _S7 = true;
    }
    else
    {
        _S7 = (any(((_S5 >= (vec3<i32>(i32(64), i32(20), i32(64)) - vec3<i32>(i32(1)))))));
    }
    if(_S7)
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
        var j_0 : vec3<i32> = _S5 + c_0;
        var w_1 : vec3<f32> = mix(vec3<f32>(1.0f) - _S6, _S6, vec3<f32>(c_0));
        var r_2 : f32 = r_1 + w_1.x * w_1.y * w_1.z * f32(prev_0[(j_0.y * i32(64) + j_0.z) * i32(64) + j_0.x]);
        k_0 = k_0 + i32(1);
        r_1 = r_2;
    }
    return r_1 * 0.000244140625f;
}

fn occlusion_0( _S8 : vec4<f32>,  _S9 : vec3<f32>,  _S10 : vec3<f32>,  _S11 : f32) -> vec2<f32>
{
    var _S12 : vec3<f32> = (_S9 - _S8.xyz) / vec3<f32>(_S8.w) - vec3<f32>(0.5f);
    var _S13 : f32 = 0.55000001192092896f + 0.5f * _S11;
    var i_0 : i32 = i32(0);
    var t_1 : f32 = _S13;
    var dt_0 : f32 = 0.75f;
    var s_1 : f32 = 0.0f;
    loop
    {
        if((i_0 < i32(6)))
        {
        }
        else
        {
            break;
        }
        var s_2 : f32 = s_1 + grid_read_0(_S12 + _S10 * vec3<f32>(t_1)) * dt_0;
        var t_2 : f32 = t_1 + dt_0;
        var dt_1 : f32 = dt_0 * 1.3500000238418579f;
        i_0 = i_0 + i32(1);
        t_1 = t_2;
        dt_0 = dt_1;
        s_1 = s_2;
    }
    var _S14 : f32 = 0.60000002384185791f + 0.40000000596046448f * _S11;
    i_0 = i32(0);
    t_1 = _S14;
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
        var k_2 : f32 = k_1 + grid_read_0(_S12 + vec3<f32>(0.0f, 1.0f, 0.0f) * vec3<f32>(t_1)) * dt_0;
        var t_3 : f32 = t_1 + dt_0;
        var dt_2 : f32 = dt_0 * 1.3999999761581421f;
        i_0 = i_0 + i32(1);
        t_1 = t_3;
        dt_0 = dt_2;
        k_1 = k_2;
    }
    var _S15 : f32 = - s_1;
    return vec2<f32>(0.62000000476837158f * exp(_S15) + 0.37999999523162842f * exp(_S15 * 0.2199999988079071f), 0.64999997615814209f * exp(- k_1 * 0.80000001192092896f) + 0.34999999403953552f);
}

fn relight_0( _S16 : ptr<function, Particle_0>,  _S17 : u32,  _S18 : u32,  _S19 : vec3<f32>,  _S20 : f32)
{
    var _S21 : u32 = ((*_S16).seed_0 + u32(f_0.jitter_0.z)) % _S18;
    if(_S21 == u32(0))
    {
        var s_3 : u32 = (*_S16).seed_0 + u32(f_0.jitter_0.z) * u32(31);
        var _S22 : f32 = (*_S16).age_0 / (*_S16).life_0;
        var _S23 : vec3<f32> = f_0.sun_dir_0.xyz;
        var _S24 : f32 = rnd_0(&(s_3));
        var o_1 : vec2<f32> = self_shade_0((*_S16).kind_0, (*_S16).seed_0, _S22, occlusion_0(u_0.grid_prev_0, _S19, _S23, _S24));
        var m_0 : f32 = 1.0f - exp(- _S20 * 13.0f * f32(_S18));
        (*_S16).sun_0 = mix((*_S16).sun_0, o_1.x, m_0);
        (*_S16).sky_0 = mix((*_S16).sky_0, o_1.y, m_0);
    }
    return;
}

@compute
@workgroup_size(64, 1, 1)
fn fx_grain_light(@builtin(global_invocation_id) thread_id_0 : vec3<u32>)
{
    if((any(((thread_id_0 >= (grid_size_0.xyz))))))
    {
        return;
    }
    var id_0 : u32 = thread_id_0.x;
    var i_1 : u32 = ((r_0.first_0 + id_0) & ((r_0.mask_0)));
    var _S25 : PF3_0 = PF3_0( ps_0[i_1].pos_0.x_0, ps_0[i_1].pos_0.y_0, ps_0[i_1].pos_0.z_0 );
    var _S26 : PF3_0 = PF3_0( ps_0[i_1].vel_0.x_0, ps_0[i_1].vel_0.y_0, ps_0[i_1].vel_0.z_0 );
    var p_1 : Particle_0;
    p_1.pos_0 = _S25;
    p_1.age_0 = ps_0[i_1].age_0;
    p_1.vel_0 = _S26;
    p_1.life_0 = ps_0[i_1].life_0;
    p_1.size_0 = ps_0[i_1].size_0;
    p_1.grow_0 = ps_0[i_1].grow_0;
    p_1.mass_0 = ps_0[i_1].mass_0;
    p_1.seed_0 = ps_0[i_1].seed_0;
    p_1.sun_0 = ps_0[i_1].sun_0;
    p_1.sky_0 = ps_0[i_1].sky_0;
    p_1.r0_0 = ps_0[i_1].r0_0;
    p_1.kind_0 = ps_0[i_1].kind_0;
    var _S27 : bool;
    if(((p_1.age_0) >= (p_1.life_0)))
    {
        _S27 = true;
    }
    else
    {
        _S27 = ((p_1.grow_0) < 0.0f);
    }
    if(_S27)
    {
        return;
    }
    relight_0(&(p_1), id_0, u32(4), vector_x24init_0(p_1.pos_0), u_0.drift_prev_0.w);
    ps_0[i_1].sun_0 = p_1.sun_0;
    ps_0[i_1].sky_0 = p_1.sky_0;
    return;
}

