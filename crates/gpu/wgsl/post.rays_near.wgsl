@binding(60) @group(0) var<uniform> grid_size_0 : vec4<u32>;
@binding(17) @group(0) var out_v_0 : texture_storage_2d<rgba16float, write>;

struct RayU_std140_0
{
    @align(16) sun_0 : vec2<f32>,
    @align(8) uv_scale_0 : vec2<f32>,
    @align(16) aspect_0 : f32,
    @align(4) reach_0 : f32,
    @align(8) pad0_0 : f32,
    @align(4) pad1_0 : f32,
};

@binding(0) @group(0) var<uniform> u_0 : RayU_std140_0;
@binding(6) @group(1) var s_near_0 : sampler;

@binding(16) @group(0) var dep_0 : texture_depth_2d;

@binding(4) @group(1) var s_cl0_0 : sampler;

fn _Texture_gather_0( this_0 : texture_depth_2d,  s_0 : sampler,  p_0 : vec2<f32>) -> vec4<f32>
{
    var _S1 : vec4<f32> = (textureGather((this_0), (s_near_0), (p_0)));
    return _S1;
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
fn rays_near(@builtin(global_invocation_id) thread_id_0 : vec3<u32>)
{
    if((any(((thread_id_0 >= (grid_size_0.xyz))))))
    {
        return;
    }
    var id_0 : vec2<u32> = thread_id_0.xy;
    var uv_0 : vec2<f32> = (vec2<f32>(id_0) + vec2<f32>(0.5f)) / vec2<f32>(f32(_Texture_get_width_0()), f32(_Texture_get_height_0()));
    var _S2 : vec2<f32> = (u_0.sun_0 - uv_0) * vec2<f32>((u_0.reach_0 / 64.0f));
    var i_0 : i32 = i32(0);
    var s_1 : f32 = 0.0f;
    loop
    {
        if((i_0 < i32(8)))
        {
        }
        else
        {
            break;
        }
        var q_0 : vec2<f32> = uv_0 + _S2 * vec2<f32>(f32(i_0));
        var _S3 : bool;
        if((any(((q_0 < vec2<f32>(0.0f))))))
        {
            _S3 = true;
        }
        else
        {
            _S3 = (any(((q_0 > vec2<f32>(1.0f)))));
        }
        if(_S3)
        {
            break;
        }
        var e_0 : vec2<f32> = (q_0 - u_0.sun_0) * vec2<f32>(u_0.aspect_0, 1.0f);
        var _S4 : vec4<f32> = _Texture_gather_0(dep_0, s_cl0_0, q_0 * u_0.uv_scale_0);
        var s_2 : f32 = s_1 + dot(step(_S4, vec4<f32>(1.00000001168609742e-07f)), vec4<f32>(0.25f)) * exp(- dot(e_0, e_0) * 3.0f);
        i_0 = i_0 + i32(1);
        s_1 = s_2;
    }
    textureStore((out_v_0), (id_0), (vec4<f32>((s_1 / 8.0f))));
    return;
}

