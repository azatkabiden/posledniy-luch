struct PF3_std430_0
{
    @align(4) x_0 : f32,
    @align(4) y_0 : f32,
    @align(4) z_0 : f32,
};

struct VertexIn_std430_0
{
    @align(4) pos_0 : PF3_std430_0,
    @align(4) normal_0 : u32,
    @align(4) albedo_0 : u32,
    @align(4) params_0 : u32,
    @align(4) uv_0 : u32,
    @align(4) wind_0 : u32,
};

@binding(0) @group(0) var<storage, read> vb_0 : array<VertexIn_std430_0>;

struct BakeU_std140_0
{
    @align(16) view_0 : vec4<f32>,
    @align(16) box_0 : vec4<f32>,
};

@binding(2) @group(0) var<uniform> b_0 : BakeU_std140_0;
fn vector_x24init_0( p_0 : ptr<function, PF3_std430_0>) -> vec3<f32>
{
    return vec3<f32>((*p_0).x_0, (*p_0).y_0, (*p_0).z_0);
}

fn s8_0( w_0 : u32,  i_0 : i32) -> i32
{
    return (i32((w_0 << ((u32(24) - u32(i_0) * u32(8))))) >> (u32(24)));
}

fn vn_0( v_0 : ptr<function, VertexIn_std430_0>) -> vec3<f32>
{
    return vec3<f32>(vec3<i32>(s8_0((*v_0).normal_0, i32(0)), s8_0((*v_0).normal_0, i32(1)), s8_0((*v_0).normal_0, i32(2)))) / vec3<f32>(127.0f);
}

fn u8x4_0( w_1 : u32) -> vec4<u32>
{
    return vec4<u32>((w_1 & (u32(255))), (((w_1 >> (u32(8)))) & (u32(255))), (((w_1 >> (u32(16)))) & (u32(255))), (w_1 >> (u32(24))));
}

fn unpack_half2_0( w_2 : u32) -> vec2<f32>
{
    return vec2<f32>((unpack2x16float(((w_2 & (u32(65535))))).x), (unpack2x16float(((w_2 >> (u32(16))))).x));
}

struct BV_0
{
    @builtin(position) pos_1 : vec4<f32>,
    @location(0) l_0 : vec3<f32>,
    @location(1) n_0 : vec3<f32>,
    @location(2) a_0 : vec3<f32>,
    @location(3) p_1 : vec4<f32>,
    @location(4) uv_1 : vec2<f32>,
};

@vertex
fn bake_vs(@builtin(vertex_index) vid_0 : u32) -> BV_0
{
    var _S1 : VertexIn_std430_0 = vb_0[vid_0];
    var _S2 : vec3<f32> = vector_x24init_0(&(_S1.pos_0));
    var c_0 : f32 = b_0.view_0.x;
    var sn_0 : f32 = b_0.view_0.y;
    var o_0 : BV_0;
    o_0.pos_1 = vec4<f32>(dot(_S2, vec3<f32>(c_0, 0.0f, - sn_0)) / b_0.box_0.x, (_S2.y - b_0.box_0.y) / (b_0.box_0.z - b_0.box_0.y) * 2.0f - 1.0f, 0.5f + 0.40000000596046448f * dot(_S2, vec3<f32>(sn_0, 0.0f, c_0)) / b_0.box_0.x, 1.0f);
    o_0.l_0 = _S2;
    var _S3 : vec3<f32> = vn_0(&(_S1));
    o_0.n_0 = _S3;
    var _S4 : vec4<f32> = vec4<f32>(255.0f);
    var _S5 : vec3<f32> = (vec4<f32>(u8x4_0(_S1.albedo_0)) / _S4).xyz;
    o_0.a_0 = _S5 * _S5;
    o_0.p_1 = vec4<f32>(u8x4_0(_S1.params_0)) / _S4;
    o_0.uv_1 = unpack_half2_0(_S1.uv_0);
    return o_0;
}

