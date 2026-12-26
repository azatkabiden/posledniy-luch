@binding(60) @group(0) var<uniform> grid_size_0 : vec4<u32>;
@binding(16) @group(0) var in_v_0 : texture_2d<f32>;

@binding(0) @group(0) var<uniform> k_0 : vec2<f32>;
@binding(17) @group(0) var out_v_0 : texture_storage_2d<rgba16float, write>;

fn _Texture_get_width_0( this_0 : texture_2d<f32>) -> u32
{
    var w_0 : u32;
    var h_0 : u32;
    {var dim = textureDimensions((this_0));((w_0)) = dim.x;((h_0)) = dim.y;};
    return w_0;
}

fn _Texture_read_0( this_1 : texture_2d<f32>,  p_0 : vec2<u32>) -> vec4<f32>
{
    var _S1 : vec3<i32> = vec3<i32>(vec2<i32>(p_0), i32(0));
    return (textureLoad((this_1), ((_S1)).xy, ((_S1)).z));
}

@compute
@workgroup_size(8, 8, 1)
fn tile_grad(@builtin(global_invocation_id) thread_id_0 : vec3<u32>)
{
    if((any(((thread_id_0 >= (grid_size_0.xyz))))))
    {
        return;
    }
    var id_0 : vec2<u32> = thread_id_0.xy;
    var w_1 : u32 = _Texture_get_width_0(in_v_0);
    var m_0 : vec2<u32> = vec2<u32>((w_1 - u32(1)));
    const _S2 : vec2<u32> = vec2<u32>(u32(1), u32(0));
    const _S3 : vec2<u32> = vec2<u32>(u32(0), u32(1));
    textureStore((out_v_0), (id_0), (vec4<f32>(saturate(vec2<f32>(_Texture_read_0(in_v_0, ((id_0 + _S2) & (m_0))).x - _Texture_read_0(in_v_0, ((id_0 - _S2) & (m_0))).x, _Texture_read_0(in_v_0, ((id_0 + _S3) & (m_0))).x - _Texture_read_0(in_v_0, ((id_0 - _S3) & (m_0))).x) * vec2<f32>(0.5f) * vec2<f32>(f32(w_1)) * vec2<f32>(k_0.x) * vec2<f32>(k_0.y) + vec2<f32>(0.5004887580871582f)), _Texture_read_0(in_v_0, id_0).y, 1.0f)));
    return;
}

