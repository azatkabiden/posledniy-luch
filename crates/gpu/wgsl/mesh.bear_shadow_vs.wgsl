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
    @align(16) pos_0 : vec4<f32>,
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
    @align(16) wind_0 : vec4<f32>,
    @align(16) rider_0 : vec4<f32>,
    @align(16) shadow_0 : _Array_std140_matrixx3Cfloatx2C4x2C4x3E3_0,
    @align(16) splits_0 : vec4<f32>,
    @align(16) near_lamps_0 : _Array_std140_GpuLamp12_0,
    @align(16) air_0 : vec4<f32>,
    @align(16) beam_0 : array<vec4<f32>, i32(2)>,
};

@binding(1) @group(0) var<uniform> f_0 : Frame_std140_0;
@binding(5) @group(0) var<uniform> cas_0 : u32;
struct PF3_std430_0
{
    @align(4) x_0 : f32,
    @align(4) y_0 : f32,
    @align(4) z_0 : f32,
};

struct VertexIn_std430_0
{
    @align(4) pos_1 : PF3_std430_0,
    @align(4) normal_0 : u32,
    @align(4) albedo_0 : u32,
    @align(4) params_0 : u32,
    @align(4) uv_0 : u32,
    @align(4) wind_1 : u32,
};

@binding(0) @group(0) var<storage, read> vb_0 : array<VertexIn_std430_0>;

@binding(4) @group(0) var<storage, read> skin_0 : array<u32>;

struct _Array_std140_matrixx3Cfloatx2C4x2C4x3E24_0
{
    @align(16) data_3 : array<_MatrixStorage_float4x4std140_0, i32(24)>,
};

struct BearU_std140_0
{
    @align(16) cur_0 : _Array_std140_matrixx3Cfloatx2C4x2C4x3E24_0,
    @align(16) prev_0 : _Array_std140_matrixx3Cfloatx2C4x2C4x3E24_0,
};

@binding(3) @group(0) var<uniform> k_0 : BearU_std140_0;
fn vector_x24init_0( p_0 : PF3_std430_0) -> vec3<f32>
{
    return vec3<f32>(p_0.x_0, p_0.y_0, p_0.z_0);
}

fn u8x4_0( w_0 : u32) -> vec4<u32>
{
    return vec4<u32>((w_0 & (u32(255))), (((w_0 >> (u32(8)))) & (u32(255))), (((w_0 >> (u32(16)))) & (u32(255))), (w_0 >> (u32(24))));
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
    @builtin(position) pos_2 : vec4<f32>,
    @location(0) uv_1 : vec2<f32>,
};

fn bear_pos_0( _S1 : bool,  _S2 : vec4<f32>,  _S3 : vec4<u32>,  _S4 : vec4<f32>) -> vec3<f32>
{
    var _S5 : vec3<f32> = vec3<f32>(0.0f);
    var a_0 : i32 = i32(0);
    var w_2 : vec3<f32> = _S5;
    loop
    {
        if((a_0 < i32(4)))
        {
        }
        else
        {
            break;
        }
        var _S6 : i32 = a_0;
        if(((_S4[a_0]) > 0.0f))
        {
            var _S7 : mat4x4<f32>;
            if(_S1)
            {
                _S7 = mat4x4<f32>(k_0.prev_0.data_3[_S3[a_0]].data_0[i32(0)][i32(0)], k_0.prev_0.data_3[_S3[a_0]].data_0[i32(0)][i32(1)], k_0.prev_0.data_3[_S3[a_0]].data_0[i32(0)][i32(2)], k_0.prev_0.data_3[_S3[a_0]].data_0[i32(0)][i32(3)], k_0.prev_0.data_3[_S3[a_0]].data_0[i32(1)][i32(0)], k_0.prev_0.data_3[_S3[a_0]].data_0[i32(1)][i32(1)], k_0.prev_0.data_3[_S3[a_0]].data_0[i32(1)][i32(2)], k_0.prev_0.data_3[_S3[a_0]].data_0[i32(1)][i32(3)], k_0.prev_0.data_3[_S3[a_0]].data_0[i32(2)][i32(0)], k_0.prev_0.data_3[_S3[a_0]].data_0[i32(2)][i32(1)], k_0.prev_0.data_3[_S3[a_0]].data_0[i32(2)][i32(2)], k_0.prev_0.data_3[_S3[a_0]].data_0[i32(2)][i32(3)], k_0.prev_0.data_3[_S3[a_0]].data_0[i32(3)][i32(0)], k_0.prev_0.data_3[_S3[a_0]].data_0[i32(3)][i32(1)], k_0.prev_0.data_3[_S3[a_0]].data_0[i32(3)][i32(2)], k_0.prev_0.data_3[_S3[a_0]].data_0[i32(3)][i32(3)]);
            }
            else
            {
                _S7 = mat4x4<f32>(k_0.cur_0.data_3[_S3[a_0]].data_0[i32(0)][i32(0)], k_0.cur_0.data_3[_S3[a_0]].data_0[i32(0)][i32(1)], k_0.cur_0.data_3[_S3[a_0]].data_0[i32(0)][i32(2)], k_0.cur_0.data_3[_S3[a_0]].data_0[i32(0)][i32(3)], k_0.cur_0.data_3[_S3[a_0]].data_0[i32(1)][i32(0)], k_0.cur_0.data_3[_S3[a_0]].data_0[i32(1)][i32(1)], k_0.cur_0.data_3[_S3[a_0]].data_0[i32(1)][i32(2)], k_0.cur_0.data_3[_S3[a_0]].data_0[i32(1)][i32(3)], k_0.cur_0.data_3[_S3[a_0]].data_0[i32(2)][i32(0)], k_0.cur_0.data_3[_S3[a_0]].data_0[i32(2)][i32(1)], k_0.cur_0.data_3[_S3[a_0]].data_0[i32(2)][i32(2)], k_0.cur_0.data_3[_S3[a_0]].data_0[i32(2)][i32(3)], k_0.cur_0.data_3[_S3[a_0]].data_0[i32(3)][i32(0)], k_0.cur_0.data_3[_S3[a_0]].data_0[i32(3)][i32(1)], k_0.cur_0.data_3[_S3[a_0]].data_0[i32(3)][i32(2)], k_0.cur_0.data_3[_S3[a_0]].data_0[i32(3)][i32(3)]);
            }
            w_2 = w_2 + vec3<f32>(_S4[_S6]) * x2A_0(_S7, _S2).xyz;
        }
        a_0 = a_0 + i32(1);
    }
    return w_2;
}

@vertex
fn bear_shadow_vs(@builtin(vertex_index) vid_0 : u32) -> SV_0
{
    var o_0 : SV_0;
    var _S8 : mat4x4<f32> = mat4x4<f32>(f_0.shadow_0.data_1[i32(cas_0)].data_0[i32(0)][i32(0)], f_0.shadow_0.data_1[i32(cas_0)].data_0[i32(0)][i32(1)], f_0.shadow_0.data_1[i32(cas_0)].data_0[i32(0)][i32(2)], f_0.shadow_0.data_1[i32(cas_0)].data_0[i32(0)][i32(3)], f_0.shadow_0.data_1[i32(cas_0)].data_0[i32(1)][i32(0)], f_0.shadow_0.data_1[i32(cas_0)].data_0[i32(1)][i32(1)], f_0.shadow_0.data_1[i32(cas_0)].data_0[i32(1)][i32(2)], f_0.shadow_0.data_1[i32(cas_0)].data_0[i32(1)][i32(3)], f_0.shadow_0.data_1[i32(cas_0)].data_0[i32(2)][i32(0)], f_0.shadow_0.data_1[i32(cas_0)].data_0[i32(2)][i32(1)], f_0.shadow_0.data_1[i32(cas_0)].data_0[i32(2)][i32(2)], f_0.shadow_0.data_1[i32(cas_0)].data_0[i32(2)][i32(3)], f_0.shadow_0.data_1[i32(cas_0)].data_0[i32(3)][i32(0)], f_0.shadow_0.data_1[i32(cas_0)].data_0[i32(3)][i32(1)], f_0.shadow_0.data_1[i32(cas_0)].data_0[i32(3)][i32(2)], f_0.shadow_0.data_1[i32(cas_0)].data_0[i32(3)][i32(3)]);
    var _S9 : VertexIn_std430_0 = vb_0[vid_0];
    var _S10 : vec3<f32> = vector_x24init_0((_S9.pos_1));
    var _S11 : u32 = vid_0 * u32(2);
    o_0.pos_2 = shadow_clip_0(_S8, bear_pos_0(false, vec4<f32>(_S10, 1.0f), u8x4_0(skin_0[_S11]), vec4<f32>(u8x4_0(skin_0[_S11 + u32(1)])) / vec4<f32>(255.0f)));
    o_0.uv_1 = unpack_half2_0(vb_0[vid_0].uv_0);
    return o_0;
}

