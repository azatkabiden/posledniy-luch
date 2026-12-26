@binding(60) @group(0) var<uniform> grid_size_0 : vec4<u32>;
@binding(16) @group(0) var o_0 : texture_storage_3d<rgba16float, write>;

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

fn pot_0( g_0 : vec3<f32>,  c_1 : i32) -> f32
{
    var p_2 : vec3<f32> = g_0 / vec3<f32>(32.0f) * vec3<f32>(4.0f) + vec3<f32>((f32(c_1) * 64.0f));
    var _S9 : vec3<f32> = vec3<f32>(512.0f);
    var _S10 : f32 = vnoise3_0(p_2 + _S9, i32(4));
    var _S11 : f32 = vnoise3_0(p_2 * vec3<f32>(2.0f) + _S9, i32(8));
    return _S10 + 0.5f * _S11;
}

@compute
@workgroup_size(4, 4, 4)
fn bake_curl(@builtin(global_invocation_id) thread_id_0 : vec3<u32>)
{
    if((any(((thread_id_0 >= (grid_size_0.xyz))))))
    {
        return;
    }
    var _S12 : vec3<f32> = vec3<f32>(thread_id_0);
    const x_1 : vec3<f32> = vec3<f32>(1.0f, 0.0f, 0.0f);
    const y_0 : vec3<f32> = vec3<f32>(0.0f, 1.0f, 0.0f);
    const z_0 : vec3<f32> = vec3<f32>(0.0f, 0.0f, 1.0f);
    var _S13 : vec3<f32> = _S12 + y_0;
    var _S14 : f32 = pot_0(_S13, i32(2));
    var _S15 : vec3<f32> = _S12 - y_0;
    var _S16 : f32 = pot_0(_S15, i32(2));
    var _S17 : f32 = _S14 - _S16;
    var _S18 : vec3<f32> = _S12 + z_0;
    var _S19 : f32 = pot_0(_S18, i32(1));
    var _S20 : f32 = _S17 - _S19;
    var _S21 : vec3<f32> = _S12 - z_0;
    var _S22 : f32 = pot_0(_S21, i32(1));
    var _S23 : f32 = _S20 + _S22;
    var _S24 : f32 = pot_0(_S18, i32(0));
    var _S25 : f32 = pot_0(_S21, i32(0));
    var _S26 : f32 = _S24 - _S25;
    var _S27 : vec3<f32> = _S12 + x_1;
    var _S28 : f32 = pot_0(_S27, i32(2));
    var _S29 : f32 = _S26 - _S28;
    var _S30 : vec3<f32> = _S12 - x_1;
    var _S31 : f32 = pot_0(_S30, i32(2));
    var _S32 : f32 = _S29 + _S31;
    var _S33 : f32 = pot_0(_S27, i32(1));
    var _S34 : f32 = pot_0(_S30, i32(1));
    var _S35 : f32 = _S33 - _S34;
    var _S36 : f32 = pot_0(_S13, i32(0));
    var _S37 : f32 = _S35 - _S36;
    var _S38 : f32 = pot_0(_S15, i32(0));
    textureStore((o_0), (thread_id_0), (vec4<f32>(vec3<f32>(_S23, _S32, _S37 + _S38) * vec3<f32>(1.6000000238418579f), 0.0f)));
    return;
}

