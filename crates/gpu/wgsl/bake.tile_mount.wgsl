@binding(60) @group(0) var<uniform> grid_size_0 : vec4<u32>;
@binding(16) @group(0) var out_v_0 : texture_storage_2d<rg32float, write>;

fn hu_0( x_0 : u32) -> u32
{
    var _S1 : u32 = ((x_0 ^ (((x_0 >> (u32(16))))))) * u32(2146121005);
    var _S2 : u32 = ((_S1 ^ (((_S1 >> (u32(15))))))) * u32(2221713035);
    return (_S2 ^ (((_S2 >> (u32(16))))));
}

fn ph_0( c_0 : vec2<i32>,  per_0 : i32,  seed_0 : u32) -> f32
{
    var _S3 : vec2<i32> = vec2<i32>(per_0);
    var _S4 : vec2<i32> = c_0 % _S3;
    var _S5 : vec2<i32> = (_S4 + _S3) % _S3;
    return f32(hu_0(((u32(_S5.x) * u32(1597334673)) ^ ((hu_0(u32(_S5.y) * u32(3812015801) + u32(77) + seed_0 * u32(7919))))))) * 2.32830643653869629e-10f;
}

fn pnd_0( uv_0 : vec2<f32>,  per_1 : i32,  seed_1 : u32) -> vec3<f32>
{
    var p_0 : vec2<f32> = uv_0 * vec2<f32>(f32(per_1));
    var i_0 : vec2<f32> = floor(p_0);
    var f_0 : vec2<f32> = p_0 - i_0;
    var u_0 : vec2<f32> = f_0 * f_0 * f_0 * (f_0 * (f_0 * vec2<f32>(6.0f) - vec2<f32>(15.0f)) + vec2<f32>(10.0f));
    var du_0 : vec2<f32> = vec2<f32>(30.0f) * f_0 * f_0 * (f_0 * (f_0 - vec2<f32>(2.0f)) + vec2<f32>(1.0f));
    var _S6 : vec2<i32> = vec2<i32>(i_0);
    var a_0 : f32 = ph_0(_S6, per_1, seed_1);
    var b_0 : f32 = ph_0(_S6 + vec2<i32>(i32(1), i32(0)), per_1, seed_1);
    var c_1 : f32 = ph_0(_S6 + vec2<i32>(i32(0), i32(1)), per_1, seed_1);
    var d_0 : f32 = ph_0(_S6 + vec2<i32>(i32(1)), per_1, seed_1);
    var _S7 : f32 = b_0 - a_0;
    var _S8 : f32 = u_0.x;
    var _S9 : f32 = c_1 - a_0;
    var _S10 : f32 = u_0.y;
    var _S11 : f32 = a_0 - b_0 - c_1 + d_0;
    return vec3<f32>(a_0 + _S7 * _S8 + _S9 * _S10 + _S11 * _S8 * _S10, du_0 * (vec2<f32>(_S7, _S9) + vec2<f32>(_S11) * u_0.yx));
}

fn _Texture_get_width_0() -> u32
{
    var w_0 : u32;
    var h_0 : u32;
    {var dim = textureDimensions((out_v_0));((w_0)) = dim.x;((h_0)) = dim.y;};
    return w_0;
}

fn _Texture_get_height_0() -> u32
{
    var w_1 : u32;
    var h_1 : u32;
    {var dim = textureDimensions((out_v_0));((w_1)) = dim.x;((h_1)) = dim.y;};
    return h_1;
}

@compute
@workgroup_size(8, 8, 1)
fn tile_mount(@builtin(global_invocation_id) thread_id_0 : vec3<u32>)
{
    if((any(((thread_id_0 >= (grid_size_0.xyz))))))
    {
        return;
    }
    var id_0 : vec2<u32> = thread_id_0.xy;
    var _S12 : vec2<f32> = (vec2<f32>(id_0) + vec2<f32>(0.5f)) / vec2<f32>(f32(_Texture_get_width_0()), f32(_Texture_get_height_0()));
    var _S13 : vec2<f32> = vec2<f32>(0.0f);
    var i_1 : i32 = i32(0);
    var per_2 : i32 = i32(3);
    var d_1 : vec2<f32> = _S13;
    var b_1 : f32 = 1.0f;
    var a_1 : f32 = 0.0f;
    var n_0 : f32 = 0.0f;
    loop
    {
        if((i_1 < i32(8)))
        {
        }
        else
        {
            break;
        }
        var v_0 : vec3<f32> = pnd_0(_S12 + vec2<f32>(0.13699999451637268f, 0.71299999952316284f) * vec2<f32>(f32(i_1)), per_2, u32(60) + u32(i_1));
        var d_2 : vec2<f32> = d_1 + v_0.yz;
        var a_2 : f32 = a_1 + b_1 * v_0.x / (1.0f + dot(d_2, d_2));
        var n_1 : f32 = n_0 + b_1;
        var b_2 : f32 = b_1 * 0.52999997138977051f;
        var per_3 : i32 = per_2 * i32(2);
        i_1 = i_1 + i32(1);
        per_2 = per_3;
        d_1 = d_2;
        b_1 = b_2;
        a_1 = a_2;
        n_0 = n_1;
    }
    var _S14 : f32 = saturate(a_1 / n_0 * 1.5499999523162842f);
    textureStore((out_v_0), (id_0), vec4<f32>((vec2<f32>(_S14, _S14)), 0, 1));
    return;
}

