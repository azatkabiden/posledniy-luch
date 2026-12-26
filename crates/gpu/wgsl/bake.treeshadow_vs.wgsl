@binding(0) @group(0) var<storage, read> trees_0 : array<vec4<f32>>;

@binding(1) @group(0) var<storage, read> u_0 : array<vec4<f32>>;

@binding(2) @group(0) var<uniform> rad_0 : f32;
struct TS_0
{
    @builtin(position) pos_0 : vec4<f32>,
    @interpolate(linear) @location(0) q_0 : vec2<f32>,
    @interpolate(flat) @location(1) base_0 : vec3<f32>,
    @interpolate(flat) @location(2) dims_0 : vec2<f32>,
    @location(3) w_0 : vec2<f32>,
};

@vertex
fn treeshadow_vs(@builtin(vertex_index) vid_0 : u32, @builtin(instance_index) iid_0 : u32) -> TS_0
{
    var t_0 : vec4<f32> = trees_0[iid_0];
    var az_0 : vec2<f32> = u_0[i32(1)].xy;
    var sd_0 : vec2<f32> = vec2<f32>(- az_0.y, az_0.x);
    var H_0 : f32 = t_0.w;
    var R_0 : f32 = H_0 * rad_0;
    var _S1 : f32 = min(H_0 / 0.05000000074505806f, 170.0f);
    var _S2 : f32;
    if(bool((vid_0 & (u32(1)))))
    {
        _S2 = 1.0f;
    }
    else
    {
        _S2 = -1.0f;
    }
    var _S3 : f32 = f32((vid_0 >> (u32(1)))) * (_S1 + R_0) - R_0;
    var p_0 : vec2<f32> = t_0.xz + sd_0 * vec2<f32>((_S2 * R_0)) - az_0 * vec2<f32>(_S3);
    var o_0 : TS_0;
    o_0.q_0 = vec2<f32>(_S2, _S3);
    o_0.base_0 = t_0.xyz;
    o_0.dims_0 = vec2<f32>(H_0, R_0);
    o_0.w_0 = p_0;
    var n_0 : vec2<f32> = ((p_0 - u_0[i32(0)].xy) * vec2<f32>(u_0[i32(0)].z) + vec2<f32>(0.5f)) * vec2<f32>(u_0[i32(0)].w);
    n_0[i32(1)] = n_0[i32(1)] * u_0[i32(1)].z;
    o_0.pos_0 = vec4<f32>(n_0.x * 2.0f - 1.0f, 1.0f - n_0.y * 2.0f, 0.0f, 1.0f);
    return o_0;
}

