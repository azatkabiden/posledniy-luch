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

struct _MatrixStorage_float4x4std140_0
{
    @align(16) data_0 : array<vec4<f32>, i32(4)>,
};

struct U_std140_0
{
    @align(16) vp_0 : _MatrixStorage_float4x4std140_0,
    @align(16) eye_0 : vec4<f32>,
};

@binding(1) @group(0) var<uniform> u_0 : U_std140_0;
fn vector_x24init_0( p_0 : ptr<function, PF3_std430_0>) -> vec3<f32>
{
    return vec3<f32>((*p_0).x_0, (*p_0).y_0, (*p_0).z_0);
}

fn x2A_0( m_0 : mat4x4<f32>,  v_0 : vec4<f32>) -> vec4<f32>
{
    return (((m_0) * (v_0)));
}

fn s8_0( w_0 : u32,  i_0 : i32) -> i32
{
    return (i32((w_0 << ((u32(24) - u32(i_0) * u32(8))))) >> (u32(24)));
}

fn u8_0( w_1 : u32,  i_1 : i32) -> u32
{
    return (((w_1 >> ((u32(i_1) * u32(8))))) & (u32(255)));
}

fn sq_0( x_1 : vec3<f32>) -> vec3<f32>
{
    return x_1 * x_1;
}

fn u8x4_0( w_2 : u32) -> vec4<u32>
{
    return vec4<u32>((w_2 & (u32(255))), (((w_2 >> (u32(8)))) & (u32(255))), (((w_2 >> (u32(16)))) & (u32(255))), (w_2 >> (u32(24))));
}

fn unpack_half2_0( w_3 : u32) -> vec2<f32>
{
    return vec2<f32>((unpack2x16float(((w_3 & (u32(65535))))).x), (unpack2x16float(((w_3 >> (u32(16))))).x));
}

struct V_0
{
    @builtin(position) pos_1 : vec4<f32>,
    @location(0) n_0 : vec3<f32>,
    @location(1) a_0 : vec3<f32>,
    @location(2) p_1 : vec4<f32>,
    @location(3) w_4 : vec3<f32>,
    @location(4) uv_1 : vec2<f32>,
};

@vertex
fn vs(@builtin(vertex_index) i_2 : u32) -> V_0
{
    var _S1 : VertexIn_std430_0 = vb_0[i_2];
    var o_0 : V_0;
    var _S2 : vec3<f32> = vector_x24init_0(&(_S1.pos_0));
    o_0.w_4 = _S2;
    o_0.pos_1 = x2A_0(mat4x4<f32>(u_0.vp_0.data_0[i32(0)][i32(0)], u_0.vp_0.data_0[i32(0)][i32(1)], u_0.vp_0.data_0[i32(0)][i32(2)], u_0.vp_0.data_0[i32(0)][i32(3)], u_0.vp_0.data_0[i32(1)][i32(0)], u_0.vp_0.data_0[i32(1)][i32(1)], u_0.vp_0.data_0[i32(1)][i32(2)], u_0.vp_0.data_0[i32(1)][i32(3)], u_0.vp_0.data_0[i32(2)][i32(0)], u_0.vp_0.data_0[i32(2)][i32(1)], u_0.vp_0.data_0[i32(2)][i32(2)], u_0.vp_0.data_0[i32(2)][i32(3)], u_0.vp_0.data_0[i32(3)][i32(0)], u_0.vp_0.data_0[i32(3)][i32(1)], u_0.vp_0.data_0[i32(3)][i32(2)], u_0.vp_0.data_0[i32(3)][i32(3)]), vec4<f32>(_S2, 1.0f));
    o_0.n_0 = vec3<f32>(vec3<i32>(s8_0(_S1.normal_0, i32(0)), s8_0(_S1.normal_0, i32(1)), s8_0(_S1.normal_0, i32(2)))) / vec3<f32>(127.0f);
    o_0.a_0 = sq_0(vec3<f32>(vec3<u32>(u8_0(_S1.albedo_0, i32(0)), u8_0(_S1.albedo_0, i32(1)), u8_0(_S1.albedo_0, i32(2)))) / vec3<f32>(255.0f));
    o_0.p_1 = vec4<f32>(u8x4_0(_S1.params_0)) / vec4<f32>(255.0f);
    o_0.uv_1 = unpack_half2_0(_S1.uv_0);
    return o_0;
}

