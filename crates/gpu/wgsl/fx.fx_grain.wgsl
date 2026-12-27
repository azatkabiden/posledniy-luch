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

fn PF3_x24init_0( v_2 : vec3<f32>) -> PF3_0
{
    var _S2 : PF3_0;
    _S2.x_0 = v_2.x;
    _S2.y_0 = v_2.y;
    _S2.z_0 = v_2.z;
    return _S2;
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

fn height_fast_0( _S3 : texture_2d<f32>,  _S4 : vec2<f32>) -> f32
{
    var q_0 : vec2<f32> = (_S4 - u_0.hmap_0.xy) * vec2<f32>(u_0.hmap_0.z);
    var fl_0 : vec2<f32> = floor(q_0);
    var t_1 : vec2<f32> = q_0 - fl_0;
    var _S5 : vec2<i32> = vec2<i32>(fl_0);
    var hi_0 : vec2<i32> = u_0.hsize_0.xy - vec2<i32>(i32(1));
    var _S6 : vec2<i32> = vec2<i32>(i32(0));
    var _S7 : f32 = t_1.x;
    return mix(mix(_Texture_read_0(_S3, vec2<u32>(clamp(_S5, _S6, hi_0))).x, _Texture_read_0(_S3, vec2<u32>(clamp(_S5 + vec2<i32>(i32(1), i32(0)), _S6, hi_0))).x, _S7), mix(_Texture_read_0(_S3, vec2<u32>(clamp(_S5 + vec2<i32>(i32(0), i32(1)), _S6, hi_0))).x, _Texture_read_0(_S3, vec2<u32>(clamp(_S5 + vec2<i32>(i32(1), i32(1)), _S6, hi_0))).x, _S7), t_1.y);
}

fn height_at_0( _S8 : texture_2d<f32>,  _S9 : vec2<f32>,  _S10 : ptr<function, vec2<f32>>) -> f32
{
    var q_1 : vec2<f32> = (_S9 - u_0.hmap_0.xy) * vec2<f32>(u_0.hmap_0.z);
    var fl_1 : vec2<f32> = floor(q_1);
    var t_2 : vec2<f32> = q_1 - fl_1;
    var _S11 : vec2<i32> = vec2<i32>(fl_1);
    var s_2 : vec2<f32> = vec2<f32>(1.0f) - t_2;
    var _S12 : vec2<f32> = vec2<f32>(6.0f);
    var _S13 : vec2<f32> = vec2<f32>(3.0f);
    var _S14 : vec2<f32> = vec2<f32>(4.0f);
    var _S15 : array<vec2<f32>, i32(4)> = array<vec2<f32>, i32(4)>( s_2 * s_2 * s_2 / _S12, (_S13 * t_2 * t_2 * t_2 - _S12 * t_2 * t_2 + _S14) / _S12, (_S13 * s_2 * s_2 * s_2 - _S12 * s_2 * s_2 + _S14) / _S12, t_2 * t_2 * t_2 / _S12 );
    var _S16 : vec2<f32> = vec2<f32>(2.0f);
    var _S17 : array<vec2<f32>, i32(4)> = array<vec2<f32>, i32(4)>( vec2<f32>(-0.5f) * s_2 * s_2, vec2<f32>(1.5f) * t_2 * t_2 - _S16 * t_2, vec2<f32>(-1.5f) * s_2 * s_2 + _S16 * s_2, vec2<f32>(0.5f) * t_2 * t_2 );
    var g_0 : vec2<f32> = vec2<f32>(0.0f);
    var _S18 : vec2<i32> = u_0.hsize_0.xy - vec2<i32>(i32(1));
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
            var v_3 : f32 = _Texture_read_0(_S8, vec2<u32>(clamp(_S11 + vec2<i32>(c_0 - i32(1), b_1 - i32(1)), vec2<i32>(i32(0)), _S18))).x;
            var a_2 : f32 = a_1 + _S15[c_0].x * v_3;
            var ad_1 : f32 = ad_0 + _S17[c_0].x * v_3;
            c_0 = c_0 + i32(1);
            a_1 = a_2;
            ad_0 = ad_1;
        }
        var _S19 : f32 = _S15[b_1].y;
        var r_2 : f32 = r_1 + _S19 * a_1;
        g_0[i32(0)] = g_0[i32(0)] + _S19 * ad_0;
        g_0[i32(1)] = g_0[i32(1)] + _S17[b_1].y * a_1;
        b_1 = b_1 + i32(1);
        r_1 = r_2;
    }
    (*_S10) = g_0 * vec2<f32>(u_0.hmap_0.z);
    return r_1;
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
    var _S20 : u32 = ((r_0.first_0 + id_0) & ((r_0.mask_0)));
    var _S21 : PF3_0 = PF3_0( ps_0[_S20].pos_0.x_0, ps_0[_S20].pos_0.y_0, ps_0[_S20].pos_0.z_0 );
    var _S22 : PF3_0 = PF3_0( ps_0[_S20].vel_0.x_0, ps_0[_S20].vel_0.y_0, ps_0[_S20].vel_0.z_0 );
    var p_4 : Particle_0;
    p_4.pos_0 = _S21;
    p_4.age_0 = ps_0[_S20].age_0;
    p_4.vel_0 = _S22;
    p_4.life_0 = ps_0[_S20].life_0;
    p_4.size_0 = ps_0[_S20].size_0;
    p_4.grow_0 = ps_0[_S20].grow_0;
    p_4.mass_0 = ps_0[_S20].mass_0;
    p_4.seed_0 = ps_0[_S20].seed_0;
    p_4.sun_0 = ps_0[_S20].sun_0;
    p_4.sky_0 = ps_0[_S20].sky_0;
    p_4.r0_0 = ps_0[_S20].r0_0;
    p_4.kind_0 = ps_0[_S20].kind_0;
    if(((p_4.age_0) >= (p_4.life_0)))
    {
        return;
    }
    var dt_0 : f32 = u_0.drift_prev_0.w;
    var x_2 : vec3<f32> = vector_x24init_0(p_4.pos_0);
    var v_4 : vec3<f32> = vector_x24init_0(p_4.vel_0);
    p_4.age_0 = p_4.age_0 + dt_0;
    if(((p_4.grow_0) >= 0.0f))
    {
        var k_0 : f32;
        if((p_4.kind_0) == u32(6))
        {
            k_0 = 1.1000000238418579f;
        }
        else
        {
            if((p_4.kind_0) == u32(5))
            {
                k_0 = 4.5f;
            }
            else
            {
                var _S23 : bool;
                if((p_4.kind_0) == u32(4))
                {
                    _S23 = true;
                }
                else
                {
                    _S23 = (p_4.kind_0) == u32(8);
                }
                if(_S23)
                {
                    k_0 = 1.2999999523162842f;
                }
                else
                {
                    k_0 = mix(3.2000000476837158f, 0.34999999403953552f, smooth_step_0(0.0012000000569969416f, 0.008999999612569809f, p_4.size_0));
                }
            }
        }
        var air_0 : vec3<f32> = u_0.wind_0.xyz * vec3<f32>(0.69999998807907104f) + _Texture_sample_0(curl_0, s_rep_mip_0, x_2 * vec3<f32>(0.55000001192092896f) + vec3<f32>((u_0.wind_0.w * 0.05000000074505806f))).xyz * vec3<f32>(1.3999999761581421f);
        var ex_0 : f32 = exp(- k_0 * dt_0);
        v_4 = air_0 + (v_4 - air_0) * vec3<f32>(ex_0);
        v_4[i32(1)] = v_4[i32(1)] - 9.8100004196166992f * (1.0f - ex_0) / k_0;
        var _S24 : vec3<f32> = x_2 + v_4 * vec3<f32>(dt_0);
        x_2 = _S24;
        var g_1 : vec2<f32>;
        if(((_S24.y) < (height_fast_0(hm_0, _S24.xz) + 0.25f)))
        {
            var _S25 : f32 = height_at_0(hm_0, x_2.xz, &(g_1));
            var t_3 : vec4<f32> = _Texture_sample_1(tr_0, s_rep_mip_0, x_2.xz / vec2<f32>(40.959999084472656f), level_0(0.0f));
            var _S26 : f32 = t_3.x;
            var h_0 : f32 = _S25 + (0.20000000298023224f * t_3.y - 0.34999999403953552f * _S26);
            if(((x_2.y) < h_0))
            {
                var n_0 : vec3<f32> = normalize(vec3<f32>(- g_1.x, 1.0f, - g_1.y));
                var vn_0 : f32 = dot(v_4, n_0);
                x_2[i32(1)] = h_0 + p_4.size_0 * 0.40000000596046448f;
                var spark_0 : f32 = f32((p_4.kind_0) == u32(6));
                var chip_0 : f32 = f32((((((p_4.kind_0) == u32(4)) | (((p_4.kind_0) == u32(5))))) | (((p_4.kind_0) == u32(8)))));
                var _S27 : f32 = 1.0f - chip_0;
                var rest_0 : f32 = (1.0f - spark_0) * max(f32((vn_0 > (mix(-1.6000000238418579f, -1.2000000476837158f, chip_0)))), f32(((p_4.size_0) < 0.0040000001899898052f)) * _S27);
                var keep_0 : vec2<f32> = mix(mix(vec2<f32>(0.44999998807907104f, 0.2199999988079071f), vec2<f32>(0.40000000596046448f, 0.20000000298023224f), vec2<f32>(chip_0)), vec2<f32>(0.60000002384185791f, 0.34999999403953552f), vec2<f32>(spark_0));
                var left_0 : f32 = mix(mix(0.05000000074505806f + 0.30000001192092896f * p_4.size_0 / 0.0099999997764825821f, 1.6000000238418579f, chip_0), 0.34999999403953552f, spark_0);
                var _S28 : vec3<f32> = n_0 * vec3<f32>(vn_0);
                v_4 = ((v_4 - _S28) * vec3<f32>(keep_0.x) - _S28 * vec3<f32>(keep_0.y)) * vec3<f32>((1.0f - rest_0));
                p_4.life_0 = mix(p_4.life_0, min(p_4.life_0, p_4.age_0 + left_0), max(spark_0, rest_0));
                p_4.sun_0 = p_4.sun_0 * (1.0f - 0.80000001192092896f * saturate(_S26 * 4.0f) * rest_0 * _S27);
                p_4.grow_0 = mix(p_4.grow_0, -1.0f, rest_0);
            }
        }
    }
    p_4.pos_0 = PF3_x24init_0(x_2);
    p_4.vel_0 = PF3_x24init_0(v_4);
    var _S29 : u32 = ((r_0.first_0 + id_0) & ((r_0.mask_0)));
    ps_0[_S29].pos_0.x_0 = p_4.pos_0.x_0;
    ps_0[_S29].pos_0.y_0 = p_4.pos_0.y_0;
    ps_0[_S29].pos_0.z_0 = p_4.pos_0.z_0;
    ps_0[_S29].age_0 = p_4.age_0;
    ps_0[_S29].vel_0.x_0 = p_4.vel_0.x_0;
    ps_0[_S29].vel_0.y_0 = p_4.vel_0.y_0;
    ps_0[_S29].vel_0.z_0 = p_4.vel_0.z_0;
    ps_0[_S29].life_0 = p_4.life_0;
    ps_0[_S29].size_0 = p_4.size_0;
    ps_0[_S29].grow_0 = p_4.grow_0;
    ps_0[_S29].mass_0 = p_4.mass_0;
    ps_0[_S29].seed_0 = p_4.seed_0;
    ps_0[_S29].sun_0 = p_4.sun_0;
    ps_0[_S29].sky_0 = p_4.sky_0;
    ps_0[_S29].r0_0 = p_4.r0_0;
    ps_0[_S29].kind_0 = p_4.kind_0;
    return;
}

