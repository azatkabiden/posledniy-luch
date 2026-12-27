@binding(60) @group(0) var<uniform> grid_size_0 : vec4<u32>;
struct Emitter_std140_0
{
    @align(16) a0_0 : vec4<f32>,
    @align(16) b0_0 : vec4<f32>,
    @align(16) a1_0 : vec4<f32>,
    @align(16) b1_0 : vec4<f32>,
    @align(16) base_0 : vec4<f32>,
    @align(16) out_v_0 : vec4<f32>,
    @align(16) up_0 : vec4<f32>,
    @align(16) angle_0 : vec4<f32>,
    @align(16) life_0 : vec4<f32>,
    @align(16) first_0 : u32,
    @align(4) mask_0 : u32,
    @align(8) seed_0 : u32,
    @align(4) kind_0 : u32,
};

@binding(2) @group(0) var<uniform> e_0 : Emitter_std140_0;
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
    @align(16) up_1 : vec4<f32>,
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
@binding(5) @group(0) var<storage, read> grid_0 : array<u32>;

struct PF3_std430_0
{
    @align(4) x_0 : f32,
    @align(4) y_0 : f32,
    @align(4) z_0 : f32,
};

struct Particle_std430_0
{
    @align(4) pos_1 : PF3_std430_0,
    @align(4) age_0 : f32,
    @align(4) vel_0 : PF3_std430_0,
    @align(4) life_1 : f32,
    @align(4) size_0 : f32,
    @align(4) grow_0 : f32,
    @align(4) mass_0 : f32,
    @align(4) seed_1 : u32,
    @align(4) sun_0 : f32,
    @align(4) sky_0 : f32,
    @align(4) r0_0 : f32,
    @align(4) kind_1 : u32,
};

@binding(4) @group(0) var<storage, read_write> ps_0 : array<Particle_std430_0>;

fn hu_0( x_1 : u32) -> u32
{
    var _S1 : u32 = ((x_1 ^ (((x_1 >> (u32(16))))))) * u32(2146121005);
    var _S2 : u32 = ((_S1 ^ (((_S1 >> (u32(15))))))) * u32(2221713035);
    return (_S2 ^ (((_S2 >> (u32(16))))));
}

fn rnd_0( s_0 : ptr<function, u32>) -> f32
{
    var _S3 : u32 = (*s_0) * u32(747796405) + u32(2891336453);
    (*s_0) = _S3;
    var w_0 : u32 = ((((_S3 >> ((((_S3 >> (u32(28)))) + u32(4))))) ^ (_S3))) * u32(277803737);
    return f32((((w_0 >> (u32(22)))) ^ (w_0))) * 2.32830643653869629e-10f;
}

fn hash21_0( p_0 : vec2<f32>) -> f32
{
    var _S4 : vec2<i32> = vec2<i32>(floor(p_0));
    return f32(hu_0(((u32(_S4.x) * u32(1597334673)) ^ ((hu_0(u32(_S4.y) * u32(3812015801) + u32(77))))))) * 2.32830643653869629e-10f;
}

fn noise2_0( p_1 : vec2<f32>) -> f32
{
    var i_0 : vec2<f32> = floor(p_1);
    var f_1 : vec2<f32> = fract(p_1);
    var f_2 : vec2<f32> = f_1 * f_1 * (vec2<f32>(3.0f) - vec2<f32>(2.0f) * f_1);
    var _S5 : f32 = f_2.x;
    return mix(mix(hash21_0(i_0), hash21_0(i_0 + vec2<f32>(1.0f, 0.0f)), _S5), mix(hash21_0(i_0 + vec2<f32>(0.0f, 1.0f)), hash21_0(i_0 + vec2<f32>(1.0f, 1.0f)), _S5), f_2.y);
}

struct PF3_0
{
     x_0 : f32,
     y_0 : f32,
     z_0 : f32,
};

fn PF3_x24init_0( v_0 : vec3<f32>) -> PF3_0
{
    var _S6 : PF3_0;
    _S6.x_0 = v_0.x;
    _S6.y_0 = v_0.y;
    _S6.z_0 = v_0.z;
    return _S6;
}

fn self_shade_0( kind_2 : u32,  seed_2 : u32,  t_0 : f32,  o_0 : vec2<f32>) -> vec2<f32>
{
    var _S7 : bool;
    if(kind_2 != u32(3))
    {
        _S7 = kind_2 != u32(2);
    }
    else
    {
        _S7 = false;
    }
    if(_S7)
    {
        return o_0;
    }
    var h_0 : f32 = f32((((seed_2 >> (u32(4)))) & (u32(255)))) / 255.0f;
    var _S8 : f32 = t_0 * t_0;
    return min(o_0, vec2<f32>(mix(mix(0.10000000149011612f, 0.57999998331069946f, h_0 * h_0), 0.75f, _S8), mix(mix(0.5f, 1.0f, h_0), 1.0f, _S8)));
}

struct Particle_0
{
     pos_1 : PF3_0,
     age_0 : f32,
     vel_0 : PF3_0,
     life_1 : f32,
     size_0 : f32,
     grow_0 : f32,
     mass_0 : f32,
     seed_1 : u32,
     sun_0 : f32,
     sky_0 : f32,
     r0_0 : f32,
     kind_1 : u32,
};

fn grid_read_0( _S9 : vec3<f32>) -> f32
{
    var _S10 : vec3<i32> = vec3<i32>(floor(_S9));
    var _S11 : vec3<f32> = _S9 - vec3<f32>(_S10);
    var _S12 : bool;
    if((any(((_S10 < vec3<i32>(i32(0)))))))
    {
        _S12 = true;
    }
    else
    {
        _S12 = (any(((_S10 >= (vec3<i32>(i32(64), i32(20), i32(64)) - vec3<i32>(i32(1)))))));
    }
    if(_S12)
    {
        return 0.0f;
    }
    var k_0 : i32 = i32(0);
    var r_0 : f32 = 0.0f;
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
        var j_0 : vec3<i32> = _S10 + c_0;
        var w_1 : vec3<f32> = mix(vec3<f32>(1.0f) - _S11, _S11, vec3<f32>(c_0));
        var r_1 : f32 = r_0 + w_1.x * w_1.y * w_1.z * f32(grid_0[(j_0.y * i32(64) + j_0.z) * i32(64) + j_0.x]);
        k_0 = k_0 + i32(1);
        r_0 = r_1;
    }
    return r_0 * 0.000244140625f;
}

fn occlusion_0( _S13 : vec4<f32>,  _S14 : vec3<f32>,  _S15 : vec3<f32>,  _S16 : f32) -> vec2<f32>
{
    var _S17 : vec3<f32> = (_S14 - _S13.xyz) / vec3<f32>(_S13.w) - vec3<f32>(0.5f);
    var _S18 : f32 = 0.55000001192092896f + 0.5f * _S16;
    var i_1 : i32 = i32(0);
    var t_1 : f32 = _S18;
    var dt_0 : f32 = 0.75f;
    var s_1 : f32 = 0.0f;
    loop
    {
        if((i_1 < i32(6)))
        {
        }
        else
        {
            break;
        }
        var s_2 : f32 = s_1 + grid_read_0(_S17 + _S15 * vec3<f32>(t_1)) * dt_0;
        var t_2 : f32 = t_1 + dt_0;
        var dt_1 : f32 = dt_0 * 1.3500000238418579f;
        i_1 = i_1 + i32(1);
        t_1 = t_2;
        dt_0 = dt_1;
        s_1 = s_2;
    }
    var _S19 : f32 = 0.60000002384185791f + 0.40000000596046448f * _S16;
    i_1 = i32(0);
    t_1 = _S19;
    dt_0 = 0.89999997615814209f;
    var k_1 : f32 = 0.0f;
    loop
    {
        if((i_1 < i32(3)))
        {
        }
        else
        {
            break;
        }
        var k_2 : f32 = k_1 + grid_read_0(_S17 + vec3<f32>(0.0f, 1.0f, 0.0f) * vec3<f32>(t_1)) * dt_0;
        var t_3 : f32 = t_1 + dt_0;
        var dt_2 : f32 = dt_0 * 1.3999999761581421f;
        i_1 = i_1 + i32(1);
        t_1 = t_3;
        dt_0 = dt_2;
        k_1 = k_2;
    }
    var _S20 : f32 = - s_1;
    return vec2<f32>(0.62000000476837158f * exp(_S20) + 0.37999999523162842f * exp(_S20 * 0.2199999988079071f), 0.64999997615814209f * exp(- k_1 * 0.80000001192092896f) + 0.34999999403953552f);
}

@compute
@workgroup_size(64, 1, 1)
fn fx_emit(@builtin(global_invocation_id) thread_id_0 : vec3<u32>)
{
    var _S21 : vec4<u32> = grid_size_0;
    if((any(((thread_id_0 >= (grid_size_0.xyz))))))
    {
        return;
    }
    var id_0 : u32 = thread_id_0.x;
    var n_0 : u32 = _S21.x;
    var seq_0 : u32 = e_0.first_0 + id_0;
    var s_3 : u32 = hu_0(seq_0 * u32(2654435769) + e_0.seed_0);
    var _S22 : f32 = rnd_0(&(s_3));
    var _S23 : f32 = f32(id_0);
    var _S24 : f32 = rnd_0(&(s_3));
    var _S25 : f32 = f32(n_0);
    var when_0 : f32 = (_S23 + _S24) / _S25;
    var _S26 : f32 = rnd_0(&(s_3));
    var along_0 : f32 = pow(_S26, e_0.a0_0.w);
    var _S27 : vec3<f32> = vec3<f32>(when_0);
    var p_2 : vec3<f32> = mix(mix(e_0.a0_0.xyz, e_0.a1_0.xyz, _S27), mix(e_0.b0_0.xyz, e_0.b1_0.xyz, _S27), vec3<f32>(along_0));
    var _S28 : f32 = 1.0f - when_0;
    var jet_0 : f32 = noise2_0(vec2<f32>(along_0 * 5.0f + f32(((e_0.seed_0) & (u32(7)))) * 9.0f, (u_0.wind_0.w - _S28 * u_0.drift_prev_0.w) * 13.0f));
    var _S29 : f32 = rnd_0(&(s_3));
    var tk_0 : f32 = pow(_S29, 1.25f);
    var th_0 : f32 = mix(e_0.angle_0.x, e_0.angle_0.y, tk_0);
    var _S30 : f32 = e_0.out_v_0.w;
    var _S31 : f32 = rnd_0(&(s_3));
    var sp_0 : f32 = _S30 * (0.40000000596046448f + 0.44999998807907104f * _S31 + 0.5f * jet_0) * (1.0f - 0.34999999403953552f * tk_0);
    var _S32 : vec3<f32> = e_0.out_v_0.xyz;
    var _S33 : f32 = rnd_0(&(s_3));
    var _S34 : f32 = rnd_0(&(s_3));
    var _S35 : f32 = rnd_0(&(s_3));
    var rv_0 : vec3<f32> = vec3<f32>(_S33, _S34, _S35) * vec3<f32>(2.0f) - vec3<f32>(1.0f);
    var _S36 : f32 = rnd_0(&(s_3));
    var _S37 : f32 = rnd_0(&(s_3));
    var _S38 : f32 = rnd_0(&(s_3));
    var rv_1 : vec3<f32> = rv_0 + (vec3<f32>(_S36, _S37, _S38) - vec3<f32>(0.5f));
    var o_1 : vec3<f32>;
    var p_3 : vec3<f32>;
    if(((e_0.up_0.w) > 0.5f))
    {
        var _S39 : f32 = rnd_0(&(s_3));
        var an_0 : f32 = 6.2831854820251465f * (_S23 + _S39) / _S25;
        var t_4 : vec3<f32> = normalize(cross(e_0.up_0.xyz, vec3<f32>(1.0f, 0.0f, 0.0099999997764825821f)));
        var o_2 : vec3<f32> = t_4 * vec3<f32>(cos(an_0)) + cross(e_0.up_0.xyz, t_4) * vec3<f32>(sin(an_0));
        var _S40 : vec3<f32> = o_2 * vec3<f32>(e_0.b0_0.w);
        var _S41 : f32 = rnd_0(&(s_3));
        var p_4 : vec3<f32> = p_2 + _S40 * vec3<f32>((0.60000002384185791f + _S41));
        o_1 = o_2;
        p_3 = p_4;
    }
    else
    {
        var p_5 : vec3<f32> = p_2 + rv_1 * vec3<f32>(e_0.b0_0.w) * vec3<f32>(0.60000002384185791f);
        o_1 = _S32;
        p_3 = p_5;
    }
    var v_1 : vec3<f32> = e_0.base_0.xyz + (o_1 * vec3<f32>(cos(th_0)) + e_0.up_0.xyz * vec3<f32>(sin(th_0))) * vec3<f32>(sp_0) + rv_1 * vec3<f32>(e_0.base_0.w);
    var dt_3 : f32 = _S28 * u_0.drift_prev_0.w;
    var rr_0 : f32 = rnd_0(&(s_3));
    var q_0 : Particle_0;
    q_0.age_0 = dt_3;
    q_0.pos_1 = PF3_x24init_0(p_3 + v_1 * vec3<f32>(dt_3));
    q_0.vel_0 = PF3_x24init_0(v_1);
    var _S42 : f32 = e_0.angle_0.z;
    var _S43 : f32 = e_0.angle_0.w;
    var _S44 : bool;
    if(((e_0.angle_0.w) < 0.019999999552965164f))
    {
        _S44 = ((e_0.kind_0) < u32(3));
    }
    else
    {
        _S44 = false;
    }
    var _S45 : f32;
    if(_S44)
    {
        _S45 = pow(rr_0, 6.0f);
    }
    else
    {
        _S45 = rr_0 * rr_0;
    }
    var _S46 : f32 = mix(_S42, _S43, _S45);
    q_0.size_0 = _S46;
    q_0.r0_0 = _S46;
    var _S47 : f32 = e_0.life_0.x;
    var _S48 : f32 = e_0.life_0.y;
    var _S49 : f32 = rnd_0(&(s_3));
    q_0.life_1 = mix(_S47, _S48, _S49);
    var _S50 : f32 = e_0.life_0.z;
    var _S51 : f32 = rnd_0(&(s_3));
    q_0.mass_0 = _S50 * (0.60000002384185791f + 0.80000001192092896f * _S51);
    var _S52 : f32 = e_0.life_0.w;
    var _S53 : f32 = rnd_0(&(s_3));
    q_0.grow_0 = _S52 * (0.60000002384185791f + 0.80000001192092896f * _S53);
    var _S54 : u32 = s_3;
    q_0.seed_1 = s_3;
    q_0.kind_1 = e_0.kind_0;
    var _S55 : vec3<f32> = f_0.sun_dir_0.xyz;
    var _S56 : f32 = rnd_0(&(s_3));
    var oc_0 : vec2<f32> = self_shade_0(e_0.kind_0, _S54, 0.0f, occlusion_0(u_0.grid_prev_0, p_3, _S55, _S56));
    q_0.sun_0 = oc_0.x;
    q_0.sky_0 = oc_0.y;
    var _S57 : u32 = (seq_0 & ((e_0.mask_0)));
    ps_0[_S57].pos_1.x_0 = q_0.pos_1.x_0;
    ps_0[_S57].pos_1.y_0 = q_0.pos_1.y_0;
    ps_0[_S57].pos_1.z_0 = q_0.pos_1.z_0;
    ps_0[_S57].age_0 = q_0.age_0;
    ps_0[_S57].vel_0.x_0 = q_0.vel_0.x_0;
    ps_0[_S57].vel_0.y_0 = q_0.vel_0.y_0;
    ps_0[_S57].vel_0.z_0 = q_0.vel_0.z_0;
    ps_0[_S57].life_1 = q_0.life_1;
    ps_0[_S57].size_0 = q_0.size_0;
    ps_0[_S57].grow_0 = q_0.grow_0;
    ps_0[_S57].mass_0 = q_0.mass_0;
    ps_0[_S57].seed_1 = q_0.seed_1;
    ps_0[_S57].sun_0 = q_0.sun_0;
    ps_0[_S57].sky_0 = q_0.sky_0;
    ps_0[_S57].r0_0 = q_0.r0_0;
    ps_0[_S57].kind_1 = q_0.kind_1;
    return;
}

