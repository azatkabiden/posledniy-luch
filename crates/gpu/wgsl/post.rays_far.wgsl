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
@binding(16) @group(0) var in_v_0 : texture_2d<f32>;

@binding(4) @group(1) var s_cl0_0 : sampler;

fn _Texture_sample_0( this_0 : texture_2d<f32>,  s_0 : sampler,  p_0 : vec2<f32>) -> vec4<f32>
{
    return (textureSampleLevel((this_0), (s_0), (p_0), 0.0));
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
fn rays_far(@builtin(global_invocation_id) thread_id_0 : vec3<u32>)
{
    if((any(((thread_id_0 >= (grid_size_0.xyz))))))
    {
        return;
    }
    var id_0 : vec2<u32> = thread_id_0.xy;
    var uv_0 : vec2<f32> = (vec2<f32>(id_0) + vec2<f32>(0.5f)) / vec2<f32>(f32(_Texture_get_width_0()), f32(_Texture_get_height_0()));
    var _S1 : vec2<f32> = (u_0.sun_0 - uv_0) * vec2<f32>((u_0.reach_0 / 8.0f));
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
        var _S2 : f32 = f32(i_0);
        var q_0 : vec2<f32> = uv_0 + _S1 * vec2<f32>(_S2);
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
        var s_2 : f32 = s_1 + _Texture_sample_0(in_v_0, s_cl0_0, q_0).x * (1.0f - 0.114990234375f * _S2);
        i_0 = i_0 + i32(1);
        s_1 = s_2;
    }
    var s_3 : f32 = s_1 / 4.78125f;
    textureStore((out_v_0), (id_0), (vec4<f32>((s_3 * s_3 * 1.5f))));
    return;
}

