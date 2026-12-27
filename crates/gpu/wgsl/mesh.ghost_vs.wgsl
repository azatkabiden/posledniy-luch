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

@binding(4) @group(0) var<storage, read> skin_0 : array<u32>;

struct _MatrixStorage_float4x4std140_0
{
    @align(16) data_0 : array<vec4<f32>, i32(4)>,
};

struct _Array_std140_matrixx3Cfloatx2C4x2C4x3E56_0
{
    @align(16) data_1 : array<_MatrixStorage_float4x4std140_0, i32(56)>,
};

struct GhostU_std140_0
{
    @align(16) cur_0 : _Array_std140_matrixx3Cfloatx2C4x2C4x3E56_0,
    @align(16) prev_0 : _Array_std140_matrixx3Cfloatx2C4x2C4x3E56_0,
    @align(16) dye_0 : array<vec4<f32>, i32(32)>,
    @align(16) tone_0 : vec4<f32>,
    @align(16) foot_0 : vec4<f32>,
};

@binding(3) @group(0) var<uniform> k_0 : GhostU_std140_0;
struct _Array_std140_matrixx3Cfloatx2C4x2C4x3E3_0
{
    @align(16) data_2 : array<_MatrixStorage_float4x4std140_0, i32(3)>,
};

struct GpuLamp_std140_0
{
    @align(16) pos_1 : vec4<f32>,
    @align(16) color_0 : vec4<f32>,
};

struct _Array_std140_GpuLamp12_0
{
    @align(16) data_3 : array<GpuLamp_std140_0, i32(12)>,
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

fn u8x4_0( w_0 : u32) -> vec4<u32>
{
    return vec4<u32>((w_0 & (u32(255))), (((w_0 >> (u32(8)))) & (u32(255))), (((w_0 >> (u32(16)))) & (u32(255))), (w_0 >> (u32(24))));
}

fn s8_0( w_1 : u32,  i_0 : i32) -> i32
{
    return (i32((w_1 << ((u32(24) - u32(i_0) * u32(8))))) >> (u32(24)));
}

fn vn_0( v_0 : ptr<function, VertexIn_std430_0>) -> vec3<f32>
{
    return vec3<f32>(vec3<i32>(s8_0((*v_0).normal_0, i32(0)), s8_0((*v_0).normal_0, i32(1)), s8_0((*v_0).normal_0, i32(2)))) / vec3<f32>(127.0f);
}

fn x2A_0( m_0 : mat4x4<f32>,  v_1 : vec4<f32>) -> vec4<f32>
{
    return (((m_0) * (v_1)));
}

fn u8_0( w_2 : u32,  i_1 : i32) -> u32
{
    return (((w_2 >> ((u32(i_1) * u32(8))))) & (u32(255)));
}

struct GV_0
{
    @builtin(position) pos_2 : vec4<f32>,
    @location(0) cur_1 : vec4<f32>,
    @location(1) prev_1 : vec4<f32>,
    @location(2) w_3 : vec3<f32>,
    @location(3) n_0 : vec3<f32>,
    @location(4) tint_0 : vec3<f32>,
};

@vertex
fn ghost_vs(@builtin(vertex_index) vid_0 : u32) -> GV_0
{
    var _S1 : VertexIn_std430_0 = vb_0[vid_0];
    var _S2 : vec3<f32> = vector_x24init_0((_S1.pos_0));
    var _S3 : vec4<f32> = vec4<f32>(_S2, 1.0f);
    var _S4 : u32 = vid_0 * u32(2);
    var _S5 : vec4<u32> = u8x4_0(skin_0[_S4]);
    var _S6 : vec4<f32> = vec4<f32>(255.0f);
    var _S7 : vec4<f32> = vec4<f32>(u8x4_0(skin_0[_S4 + u32(1)])) / _S6;
    var _S8 : vec3<f32> = vec3<f32>(0.0f);
    var _S9 : vec3<f32> = vn_0(&(_S1));
    var a_0 : i32 = i32(0);
    var w_4 : vec3<f32> = _S8;
    var p_1 : vec3<f32> = _S8;
    var n_1 : vec3<f32> = _S8;
    loop
    {
        if((a_0 < i32(4)))
        {
        }
        else
        {
            break;
        }
        var _S10 : i32 = a_0;
        if((_S7[a_0]) == 0.0f)
        {
            a_0 = a_0 + i32(1);
            continue;
        }
        var _S11 : mat4x4<f32> = mat4x4<f32>(k_0.cur_0.data_1[_S5[a_0]].data_0[i32(0)][i32(0)], k_0.cur_0.data_1[_S5[a_0]].data_0[i32(0)][i32(1)], k_0.cur_0.data_1[_S5[a_0]].data_0[i32(0)][i32(2)], k_0.cur_0.data_1[_S5[a_0]].data_0[i32(0)][i32(3)], k_0.cur_0.data_1[_S5[a_0]].data_0[i32(1)][i32(0)], k_0.cur_0.data_1[_S5[a_0]].data_0[i32(1)][i32(1)], k_0.cur_0.data_1[_S5[a_0]].data_0[i32(1)][i32(2)], k_0.cur_0.data_1[_S5[a_0]].data_0[i32(1)][i32(3)], k_0.cur_0.data_1[_S5[a_0]].data_0[i32(2)][i32(0)], k_0.cur_0.data_1[_S5[a_0]].data_0[i32(2)][i32(1)], k_0.cur_0.data_1[_S5[a_0]].data_0[i32(2)][i32(2)], k_0.cur_0.data_1[_S5[a_0]].data_0[i32(2)][i32(3)], k_0.cur_0.data_1[_S5[a_0]].data_0[i32(3)][i32(0)], k_0.cur_0.data_1[_S5[a_0]].data_0[i32(3)][i32(1)], k_0.cur_0.data_1[_S5[a_0]].data_0[i32(3)][i32(2)], k_0.cur_0.data_1[_S5[a_0]].data_0[i32(3)][i32(3)]);
        var _S12 : vec3<f32> = vec3<f32>(_S7[_S10]);
        var p_2 : vec3<f32> = p_1 + _S12 * x2A_0(mat4x4<f32>(k_0.prev_0.data_1[_S5[a_0]].data_0[i32(0)][i32(0)], k_0.prev_0.data_1[_S5[a_0]].data_0[i32(0)][i32(1)], k_0.prev_0.data_1[_S5[a_0]].data_0[i32(0)][i32(2)], k_0.prev_0.data_1[_S5[a_0]].data_0[i32(0)][i32(3)], k_0.prev_0.data_1[_S5[a_0]].data_0[i32(1)][i32(0)], k_0.prev_0.data_1[_S5[a_0]].data_0[i32(1)][i32(1)], k_0.prev_0.data_1[_S5[a_0]].data_0[i32(1)][i32(2)], k_0.prev_0.data_1[_S5[a_0]].data_0[i32(1)][i32(3)], k_0.prev_0.data_1[_S5[a_0]].data_0[i32(2)][i32(0)], k_0.prev_0.data_1[_S5[a_0]].data_0[i32(2)][i32(1)], k_0.prev_0.data_1[_S5[a_0]].data_0[i32(2)][i32(2)], k_0.prev_0.data_1[_S5[a_0]].data_0[i32(2)][i32(3)], k_0.prev_0.data_1[_S5[a_0]].data_0[i32(3)][i32(0)], k_0.prev_0.data_1[_S5[a_0]].data_0[i32(3)][i32(1)], k_0.prev_0.data_1[_S5[a_0]].data_0[i32(3)][i32(2)], k_0.prev_0.data_1[_S5[a_0]].data_0[i32(3)][i32(3)]), _S3).xyz;
        var n_2 : vec3<f32> = n_1 + _S12 * x2A_0(_S11, vec4<f32>(_S9, 0.0f)).xyz;
        w_4 = w_4 + _S12 * x2A_0(_S11, _S3).xyz;
        p_1 = p_2;
        n_1 = n_2;
        a_0 = a_0 + i32(1);
    }
    var al_0 : vec4<f32> = vec4<f32>(u8x4_0(_S1.albedo_0)) / _S6;
    var o_0 : GV_0;
    o_0.w_3 = w_4;
    o_0.n_0 = n_1;
    var _S13 : vec3<f32> = al_0.xyz;
    o_0.tint_0 = _S13 * _S13 * k_0.dye_0[((u8_0(_S1.wind_0, i32(1))) & (u32(31)))].xyz;
    var _S14 : vec4<f32> = vec4<f32>(w_4, 1.0f);
    o_0.pos_2 = x2A_0(mat4x4<f32>(f_0.view_proj_0.data_0[i32(0)][i32(0)], f_0.view_proj_0.data_0[i32(0)][i32(1)], f_0.view_proj_0.data_0[i32(0)][i32(2)], f_0.view_proj_0.data_0[i32(0)][i32(3)], f_0.view_proj_0.data_0[i32(1)][i32(0)], f_0.view_proj_0.data_0[i32(1)][i32(1)], f_0.view_proj_0.data_0[i32(1)][i32(2)], f_0.view_proj_0.data_0[i32(1)][i32(3)], f_0.view_proj_0.data_0[i32(2)][i32(0)], f_0.view_proj_0.data_0[i32(2)][i32(1)], f_0.view_proj_0.data_0[i32(2)][i32(2)], f_0.view_proj_0.data_0[i32(2)][i32(3)], f_0.view_proj_0.data_0[i32(3)][i32(0)], f_0.view_proj_0.data_0[i32(3)][i32(1)], f_0.view_proj_0.data_0[i32(3)][i32(2)], f_0.view_proj_0.data_0[i32(3)][i32(3)]), _S14);
    o_0.cur_1 = x2A_0(mat4x4<f32>(f_0.view_proj_nj_0.data_0[i32(0)][i32(0)], f_0.view_proj_nj_0.data_0[i32(0)][i32(1)], f_0.view_proj_nj_0.data_0[i32(0)][i32(2)], f_0.view_proj_nj_0.data_0[i32(0)][i32(3)], f_0.view_proj_nj_0.data_0[i32(1)][i32(0)], f_0.view_proj_nj_0.data_0[i32(1)][i32(1)], f_0.view_proj_nj_0.data_0[i32(1)][i32(2)], f_0.view_proj_nj_0.data_0[i32(1)][i32(3)], f_0.view_proj_nj_0.data_0[i32(2)][i32(0)], f_0.view_proj_nj_0.data_0[i32(2)][i32(1)], f_0.view_proj_nj_0.data_0[i32(2)][i32(2)], f_0.view_proj_nj_0.data_0[i32(2)][i32(3)], f_0.view_proj_nj_0.data_0[i32(3)][i32(0)], f_0.view_proj_nj_0.data_0[i32(3)][i32(1)], f_0.view_proj_nj_0.data_0[i32(3)][i32(2)], f_0.view_proj_nj_0.data_0[i32(3)][i32(3)]), _S14);
    o_0.prev_1 = x2A_0(mat4x4<f32>(f_0.prev_view_proj_nj_0.data_0[i32(0)][i32(0)], f_0.prev_view_proj_nj_0.data_0[i32(0)][i32(1)], f_0.prev_view_proj_nj_0.data_0[i32(0)][i32(2)], f_0.prev_view_proj_nj_0.data_0[i32(0)][i32(3)], f_0.prev_view_proj_nj_0.data_0[i32(1)][i32(0)], f_0.prev_view_proj_nj_0.data_0[i32(1)][i32(1)], f_0.prev_view_proj_nj_0.data_0[i32(1)][i32(2)], f_0.prev_view_proj_nj_0.data_0[i32(1)][i32(3)], f_0.prev_view_proj_nj_0.data_0[i32(2)][i32(0)], f_0.prev_view_proj_nj_0.data_0[i32(2)][i32(1)], f_0.prev_view_proj_nj_0.data_0[i32(2)][i32(2)], f_0.prev_view_proj_nj_0.data_0[i32(2)][i32(3)], f_0.prev_view_proj_nj_0.data_0[i32(3)][i32(0)], f_0.prev_view_proj_nj_0.data_0[i32(3)][i32(1)], f_0.prev_view_proj_nj_0.data_0[i32(3)][i32(2)], f_0.prev_view_proj_nj_0.data_0[i32(3)][i32(3)]), vec4<f32>(p_1, 1.0f));
    return o_0;
}

