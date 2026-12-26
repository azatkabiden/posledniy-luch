@binding(60) @group(0) var<uniform> grid_size_0 : vec4<u32>;
struct TrailWindow_std140_0
{
    @align(16) org_0 : vec2<i32>,
    @align(8) mask_0 : i32,
    @align(4) texel_0 : f32,
};

@binding(2) @group(0) var<uniform> w_0 : TrailWindow_std140_0;
@binding(16) @group(0) var t_0 : texture_storage_2d<rgba8unorm, write>;

@compute
@workgroup_size(8, 8, 1)
fn trail_clear(@builtin(global_invocation_id) thread_id_0 : vec3<u32>)
{
    if((any(((thread_id_0 >= (grid_size_0.xyz))))))
    {
        return;
    }
    textureStore((t_0), (vec2<u32>(((w_0.org_0 + vec2<i32>(thread_id_0.xy)) & (vec2<i32>(w_0.mask_0))))), (vec4<f32>(vec4<i32>(i32(0)))));
    return;
}

