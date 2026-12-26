@binding(60) @group(0) var<uniform> grid_size_0 : vec4<u32>;
@binding(16) @group(0) var o_0 : texture_storage_3d<rgba8unorm, write>;

fn x2A_0( m_0 : mat3x3<f32>,  v_0 : vec3<f32>) -> vec3<f32>
{
    return (((m_0) * (v_0)));
}

fn hu_0( x_0 : u32) -> u32
{
    var _S1 : u32 = ((x_0 ^ (((x_0 >> (u32(16))))))) * u32(2146121005);
    var _S2 : u32 = ((_S1 ^ (((_S1 >> (u32(15))))))) * u32(2221713035);
    return (_S2 ^ (((_S2 >> (u32(16))))));
}

fn hash31_0( p_0 : vec3<f32>) -> f32
{
    var _S3 : vec3<i32> = vec3<i32>(floor(p_0));
    return f32(hu_0(((u32(_S3.x) * u32(1597334673)) ^ ((hu_0(((u32(_S3.y) * u32(3812015801)) ^ ((hu_0(u32(_S3.z) * u32(2798796415))))))))))) * 2.32830643653869629e-10f;
}

fn vnoise3_0( p_1 : vec3<f32>,  per_0 : i32) -> f32
{
    var _S4 : vec3<i32> = vec3<i32>(floor(p_1));
    var f_0 : vec3<f32> = fract(p_1);
    var f_1 : vec3<f32> = f_0 * f_0 * (vec3<f32>(3.0f) - vec3<f32>(2.0f) * f_0);
    var r_0 : array<f32, i32(8)>;
    var k_0 : i32 = i32(0);
    loop
    {
        if((k_0 < i32(8)))
        {
        }
        else
        {
            break;
        }
        var _S5 : vec3<i32> = vec3<i32>(per_0);
        var _S6 : vec3<i32> = (_S4 + vec3<i32>((k_0 & (i32(1))), (((k_0 >> (u32(1)))) & (i32(1))), (k_0 >> (u32(2))))) % _S5;
        var c_0 : vec3<i32> = (_S6 + _S5) % _S5;
        r_0[k_0] = hash31_0(vec3<f32>(c_0) + vec3<f32>(0.5f));
        k_0 = k_0 + i32(1);
    }
    var _S7 : f32 = f_1.x;
    var _S8 : f32 = f_1.y;
    return mix(mix(mix(r_0[i32(0)], r_0[i32(1)], _S7), mix(r_0[i32(2)], r_0[i32(3)], _S7), _S8), mix(mix(r_0[i32(4)], r_0[i32(5)], _S7), mix(r_0[i32(6)], r_0[i32(7)], _S7), _S8), f_1.z);
}

fn bfbm3_0( p_2 : vec3<f32>,  oct_0 : i32) -> f32
{
    var _S9 : vec3<f32> = p_2;
    var i_0 : i32 = i32(0);
    var a_0 : f32 = 0.5f;
    var s_0 : f32 = 0.0f;
    loop
    {
        if((i_0 < oct_0))
        {
        }
        else
        {
            break;
        }
        var _S10 : vec3<f32> = x2A_0(mat3x3<f32>(vec3<f32>(0.0f, 0.80000001192092896f, 0.60000002384185791f), vec3<f32>(-0.80000001192092896f, 0.36000001430511475f, -0.47999998927116394f), vec3<f32>(-0.60000002384185791f, -0.47999998927116394f, 0.63999998569488525f)), _S9);
        var _S11 : f32 = vnoise3_0(_S10 + vec3<f32>(300.0f), i32(1024));
        var s_1 : f32 = s_0 + a_0 * _S11;
        var _S12 : vec3<f32> = _S10 * vec3<f32>(2.0299999713897705f) + vec3<f32>(11.699999809265137f);
        var a_1 : f32 = a_0 * 0.5f;
        var _S13 : i32 = i_0 + i32(1);
        _S9 = _S12;
        i_0 = _S13;
        a_0 = a_1;
        s_0 = s_1;
    }
    return s_0;
}

fn smooth_step_0( a_2 : f32,  b_0 : f32,  x_1 : f32) -> f32
{
    var t_0 : f32 = saturate((x_1 - a_2) / (b_0 - a_2));
    return t_0 * t_0 * (3.0f - 2.0f * t_0);
}

@compute
@workgroup_size(4, 4, 4)
fn bake_puff(@builtin(global_invocation_id) thread_id_0 : vec3<u32>)
{
    if((any(((thread_id_0 >= (grid_size_0.xyz))))))
    {
        return;
    }
    var _S14 : i32 = i32(thread_id_0.z);
    var v_1 : vec3<f32> = (vec3<f32>(vec2<f32>(thread_id_0.xy), f32(_S14 % i32(64))) + vec3<f32>(0.5f)) / vec3<f32>(64.0f) * vec3<f32>(1.7999999523162842f) - vec3<f32>(0.89999997615814209f);
    var _S15 : f32 = f32(_S14 / i32(64));
    var _S16 : f32 = _S15 * 13.100000381469727f + 40.0f;
    var _S17 : f32 = _S15 * 7.6999998092651367f + 80.0f;
    var _S18 : f32 = _S15 * 3.2999999523162842f + 20.0f;
    var s_2 : vec3<f32> = vec3<f32>(_S16, _S17, _S18);
    var _S19 : vec3<f32> = v_1 * vec3<f32>(1.7000000476837158f);
    var _S20 : f32 = bfbm3_0(_S19 + s_2, i32(3));
    var _S21 : f32 = bfbm3_0(_S19 + vec3<f32>(_S17, _S18, _S16) + vec3<f32>(9.0f), i32(3));
    var _S22 : f32 = bfbm3_0(_S19 + vec3<f32>(_S18, _S16, _S17) + vec3<f32>(21.0f), i32(3));
    var w_0 : vec3<f32> = v_1 + vec3<f32>(0.41999998688697815f) * (vec3<f32>(_S20, _S21, _S22) - vec3<f32>(0.43999999761581421f));
    var big_0 : f32 = bfbm3_0(w_0 * vec3<f32>(2.2999999523162842f) + s_2 * vec3<f32>(1.2999999523162842f), i32(3));
    var fine_0 : f32 = bfbm3_0(w_0 * vec3<f32>(7.5f) + s_2 * vec3<f32>(2.0999999046325684f), i32(4));
    var r_1 : f32 = length(v_1 * vec3<f32>(1.0f, 1.0800000429153442f, 1.0f));
    textureStore((o_0), (thread_id_0), (vec4<f32>((smooth_step_0(0.0f, 0.94999998807907104f, 0.92000001668930054f - r_1 * 1.1799999475479126f + (big_0 - 0.43999999761581421f) * 2.2999999523162842f) * saturate(0.15000000596046448f + 2.0999999046325684f * (fine_0 - 0.27000001072883606f)) * (smooth_step_0(0.89999997615814209f, 0.55000001192092896f, r_1) * 1.2999999523162842f)))));
    return;
}

