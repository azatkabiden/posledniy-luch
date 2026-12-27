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

@binding(4) @group(0) var<storage, read> list_0 : array<u32>;

struct Inst_std430_0
{
    @align(8) pos_1 : PF3_std430_0,
    @align(4) scale_0 : f32,
    @align(8) rot_0 : vec2<f32>,
    @align(8) snow_0 : f32,
    @align(4) on_at_0 : f32,
    @align(8) lamp_dir_0 : PF3_std430_0,
    @align(4) lamp_0 : f32,
};

@binding(3) @group(0) var<storage, read> insts_0 : array<Inst_std430_0>;

@binding(5) @group(0) var<uniform> cas_0 : u32;
struct _MatrixStorage_float4x4std140_0
{
    @align(16) data_0 : array<vec4<f32>, i32(4)>,
};

struct _Array_std140_matrixx3Cfloatx2C4x2C4x3E3_0
{
    @align(16) data_1 : array<_MatrixStorage_float4x4std140_0, i32(3)>,
};

struct GpuLamp_std140_0
{
    @align(16) pos_2 : vec4<f32>,
    @align(16) color_0 : vec4<f32>,
};

struct _Array_std140_GpuLamp12_0
{
    @align(16) data_2 : array<GpuLamp_std140_0, i32(12)>,
};

struct Frame_std140_0
{
    @align(16) view_proj_0 : _MatrixStorage_float4x4std140_0,
    @align(16) view_proj_nj_0 : _MatrixStorage_float4x4std140_0,
    @align(16) prev_view_proj_nj_0 : _MatrixStorage_float4x4std140_0,
    @align(16) inv_view_proj_nj_0 : _MatrixStorage_float4x4std140_0,
    @align(16) eye_0 : vec4<f32>,
    @align(16) right_0 : vec4<f32>,
    @align(16) up_0 : vec4<f32>,
    @align(16) fwd_0 : vec4<f32>,
    @align(16) viewport_0 : vec4<f32>,
    @align(16) jitter_0 : vec4<f32>,
    @align(16) sun_dir_0 : vec4<f32>,
    @align(16) sun_color_0 : vec4<f32>,
    @align(16) zenith_0 : vec4<f32>,
    @align(16) mid_0 : vec4<f32>,
    @align(16) horizon_0 : vec4<f32>,
    @align(16) glow_0 : vec4<f32>,
    @align(16) cloud_lit_0 : vec4<f32>,
    @align(16) cloud_dark_0 : vec4<f32>,
    @align(16) fog_0 : vec4<f32>,
    @align(16) fog_sun_0 : vec4<f32>,
    @align(16) amb_up_0 : vec4<f32>,
    @align(16) amb_down_0 : vec4<f32>,
    @align(16) misc_0 : vec4<f32>,
    @align(16) wind_1 : vec4<f32>,
    @align(16) rider_0 : vec4<f32>,
    @align(16) shadow_0 : _Array_std140_matrixx3Cfloatx2C4x2C4x3E3_0,
    @align(16) splits_0 : vec4<f32>,
    @align(16) near_lamps_0 : _Array_std140_GpuLamp12_0,
    @align(16) air_0 : vec4<f32>,
    @align(16) beam_0 : array<vec4<f32>, i32(2)>,
};

@binding(1) @group(0) var<uniform> f_0 : Frame_std140_0;
fn vector_x24init_0( p_0 : PF3_std430_0) -> vec3<f32>
{
    return vec3<f32>(p_0.x_0, p_0.y_0, p_0.z_0);
}

fn u8_0( w_0 : u32,  i_0 : i32) -> u32
{
    return (((w_0 >> ((u32(i_0) * u32(8))))) & (u32(255)));
}

fn sway_0( wind_2 : vec3<f32>,  root_0 : vec3<f32>,  time_0 : f32,  wd_0 : vec3<f32>,  h_0 : f32) -> vec3<f32>
{
    var ph_0 : f32 = dot(root_0.xz, vec2<f32>(0.12999999523162842f, 0.17000000178813934f));
    var _S1 : f32 = length(wind_2);
    var sp_0 : f32 = _S1 + 0.15000000596046448f;
    var _S2 : f32 = wd_0.x;
    var b_0 : f32 = wd_0.y * 0.012000000104308128f * sp_0 * sin(time_0 * 3.0999999046325684f + wd_0.z * 6.2800002098083496f + ph_0);
    return vec3<f32>(h_0) * (wind_2 / vec3<f32>(max(_S1, 0.0010000000474974513f)) * vec3<f32>((_S2 * _S2 * (0.0099999997764825821f * sp_0 * (0.55000001192092896f + 0.44999998807907104f * sin(time_0 * 0.69999998807907104f + ph_0 * 0.60000002384185791f)) + 0.0060000000521540642f * sin(time_0 * 1.2999999523162842f + ph_0)) + b_0 * 0.5f)) + vec3<f32>(0.0f, b_0 * 0.60000002384185791f, 0.0f));
}

fn x2A_0( m_0 : mat4x4<f32>,  v_0 : vec4<f32>) -> vec4<f32>
{
    return (((m_0) * (v_0)));
}

fn shadow_clip_0( m_1 : mat4x4<f32>,  p_1 : vec3<f32>) -> vec4<f32>
{
    var q_0 : vec4<f32> = x2A_0(m_1, vec4<f32>(p_1, 1.0f));
    return vec4<f32>(q_0.xy * vec2<f32>(2.0f, -2.0f) + vec2<f32>(-1.0f, 1.0f), q_0.z, 1.0f);
}

fn unpack_half2_0( w_1 : u32) -> vec2<f32>
{
    return vec2<f32>((unpack2x16float(((w_1 & (u32(65535))))).x), (unpack2x16float(((w_1 >> (u32(16))))).x));
}

struct SV_0
{
    @builtin(position) pos_3 : vec4<f32>,
    @location(0) uv_1 : vec2<f32>,
};

@vertex
fn mesh_shadow_vs(@builtin(vertex_index) vid_0 : u32, @builtin(instance_index) iid_0 : u32) -> SV_0
{
    var _S3 : VertexIn_std430_0 = vb_0[vid_0];
    var _S4 : Inst_std430_0 = insts_0[(list_0[iid_0] & (u32(16777215)))];
    var _S5 : vec3<f32> = vector_x24init_0((_S3.pos_0));
    var c_0 : f32 = _S4.rot_0.x;
    var sn_0 : f32 = _S4.rot_0.y;
    var _S6 : vec3<f32> = vector_x24init_0((_S4.pos_1));
    var _S7 : f32 = _S5.x;
    var _S8 : f32 = _S5.z;
    var _S9 : f32 = _S4.scale_0;
    var w_2 : vec3<f32> = _S6 + vec3<f32>(c_0 * _S7 + sn_0 * _S8, _S5.y, - sn_0 * _S7 + c_0 * _S8) * vec3<f32>(_S4.scale_0);
    var _S10 : u32 = cas_0;
    var _S11 : bool;
    if(cas_0 == u32(0))
    {
        _S11 = ((u8_0(_S3.wind_0, i32(0)) + u8_0(_S3.wind_0, i32(1))) > u32(0));
    }
    else
    {
        _S11 = false;
    }
    var w_3 : vec3<f32>;
    if(_S11)
    {
        w_3 = w_2 + sway_0(f_0.wind_1.xyz, _S6, f_0.eye_0.w, vec3<f32>(vec3<u32>(u8_0(_S3.wind_0, i32(0)), u8_0(_S3.wind_0, i32(1)), u8_0(_S3.wind_0, i32(2)))) / vec3<f32>(255.0f), _S9);
    }
    else
    {
        w_3 = w_2;
    }
    var o_0 : SV_0;
    o_0.pos_3 = shadow_clip_0(mat4x4<f32>(f_0.shadow_0.data_1[i32(_S10)].data_0[i32(0)][i32(0)], f_0.shadow_0.data_1[i32(_S10)].data_0[i32(0)][i32(1)], f_0.shadow_0.data_1[i32(_S10)].data_0[i32(0)][i32(2)], f_0.shadow_0.data_1[i32(_S10)].data_0[i32(0)][i32(3)], f_0.shadow_0.data_1[i32(_S10)].data_0[i32(1)][i32(0)], f_0.shadow_0.data_1[i32(_S10)].data_0[i32(1)][i32(1)], f_0.shadow_0.data_1[i32(_S10)].data_0[i32(1)][i32(2)], f_0.shadow_0.data_1[i32(_S10)].data_0[i32(1)][i32(3)], f_0.shadow_0.data_1[i32(_S10)].data_0[i32(2)][i32(0)], f_0.shadow_0.data_1[i32(_S10)].data_0[i32(2)][i32(1)], f_0.shadow_0.data_1[i32(_S10)].data_0[i32(2)][i32(2)], f_0.shadow_0.data_1[i32(_S10)].data_0[i32(2)][i32(3)], f_0.shadow_0.data_1[i32(_S10)].data_0[i32(3)][i32(0)], f_0.shadow_0.data_1[i32(_S10)].data_0[i32(3)][i32(1)], f_0.shadow_0.data_1[i32(_S10)].data_0[i32(3)][i32(2)], f_0.shadow_0.data_1[i32(_S10)].data_0[i32(3)][i32(3)]), w_3);
    o_0.uv_1 = unpack_half2_0(_S3.uv_0);
    return o_0;
}

