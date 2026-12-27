struct _MatrixStorage_float4x4std430_0
{
    @align(16) data_0 : array<vec4<f32>, i32(4)>,
};

struct ActorInst_std430_0
{
    @align(16) cur_0 : _MatrixStorage_float4x4std430_0,
    @align(16) prev_0 : _MatrixStorage_float4x4std430_0,
    @align(16) p_0 : vec4<f32>,
};

@binding(3) @group(0) var<storage, read> insts_0 : array<ActorInst_std430_0>;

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
    @align(16) data_1 : array<vec4<f32>, i32(4)>,
};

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
struct Scene_std140_0
{
    @align(16) sh_0 : array<vec4<f32>, i32(9)>,
    @align(16) near_grid_0 : vec4<f32>,
    @align(16) near_size_0 : vec4<f32>,
    @align(16) far_grid_0 : vec4<f32>,
    @align(16) far_size_0 : vec4<f32>,
    @align(16) sunh_grid_0 : vec4<f32>,
    @align(16) sunh_size_0 : vec4<f32>,
    @align(16) tree_grid_0 : vec4<f32>,
    @align(16) tree_size_0 : vec4<f32>,
    @align(16) lamp_grid_0 : vec4<f32>,
    @align(16) lamp_size_0 : vec4<f32>,
    @align(16) fsun_grid_0 : vec4<f32>,
    @align(16) fsun_size_0 : vec4<f32>,
    @align(16) lamp_color_0 : vec4<f32>,
    @align(16) alpen_0 : vec4<f32>,
    @align(16) valley_0 : vec4<f32>,
    @align(16) focus_0 : vec4<f32>,
    @align(16) lod_0 : vec4<f32>,
    @align(16) shadow_p_0 : array<vec4<f32>, i32(3)>,
    @align(16) volume_0 : vec4<f32>,
    @align(16) groom_0 : vec4<f32>,
    @align(16) vol_size_0 : vec4<f32>,
    @align(16) extra_0 : vec4<f32>,
    @align(16) near_half_0 : vec4<f32>,
    @align(16) far_half_0 : vec4<f32>,
    @align(16) far_range_0 : vec4<f32>,
    @align(16) clouds_0 : vec4<f32>,
    @align(16) bear_0 : vec4<f32>,
    @align(16) slide_0 : array<vec4<f32>, i32(3)>,
    @align(16) rails_0 : array<vec4<f32>, i32(6)>,
};

@binding(2) @group(0) var<uniform> s_0 : Scene_std140_0;
@binding(23) @group(0) var sun_h_0 : texture_2d<f32>;

@binding(4) @group(1) var s_cl0_0 : sampler;

fn vector_x24init_0( p_1 : PF3_std430_0) -> vec3<f32>
{
    return vec3<f32>(p_1.x_0, p_1.y_0, p_1.z_0);
}

fn x2A_0( m_0 : mat4x4<f32>,  v_0 : vec4<f32>) -> vec4<f32>
{
    return (((m_0) * (v_0)));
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

fn s8_0( w_1 : u32,  i_1 : i32) -> i32
{
    return (i32((w_1 << ((u32(24) - u32(i_1) * u32(8))))) >> (u32(24)));
}

fn vn_0( v_1 : ptr<function, VertexIn_std430_0>) -> vec3<f32>
{
    return vec3<f32>(vec3<i32>(s8_0((*v_1).normal_0, i32(0)), s8_0((*v_1).normal_0, i32(1)), s8_0((*v_1).normal_0, i32(2)))) / vec3<f32>(127.0f);
}

fn u8x4_0( w_2 : u32) -> vec4<u32>
{
    return vec4<u32>((w_2 & (u32(255))), (((w_2 >> (u32(8)))) & (u32(255))), (((w_2 >> (u32(16)))) & (u32(255))), (w_2 >> (u32(24))));
}

@id(3) override SUN_0 : bool = false;

fn grid_uv_0( g_0 : vec4<f32>,  s_1 : vec4<f32>,  p_2 : vec2<f32>) -> vec2<f32>
{
    return ((p_2 - g_0.xy) * vec2<f32>(g_0.z) + vec2<f32>(0.5f)) * s_1.zw;
}

struct Level_0
{
     v_2 : f32,
};

fn level_0( v_3 : f32) -> Level_0
{
    var l_0 : Level_0;
    l_0.v_2 = v_3;
    return l_0;
}

fn _Texture_sample_0( this_0 : texture_2d<f32>,  s_2 : sampler,  p_3 : vec2<f32>,  l_1 : Level_0) -> vec4<f32>
{
    return (textureSampleLevel((this_0), (s_2), (p_3), (l_1.v_2)));
}

fn smooth_step_0( a_0 : f32,  b_1 : f32,  x_1 : f32) -> f32
{
    var t_0 : f32 = saturate((x_1 - a_0) / (b_1 - a_0));
    return t_0 * t_0 * (3.0f - 2.0f * t_0);
}

fn horizon_vis_0( sun_tan_0 : f32,  h_1 : f32,  w_3 : f32) -> f32
{
    return smooth_step_0(- w_3, w_3, sun_tan_0 - h_1);
}

fn unpack_half2_0( w_4 : u32) -> vec2<f32>
{
    return vec2<f32>((unpack2x16float(((w_4 & (u32(65535))))).x), (unpack2x16float(((w_4 >> (u32(16))))).x));
}

struct MV_0
{
    @builtin(position) pos_2 : vec4<f32>,
    @location(0) w_5 : vec3<f32>,
    @location(1) n_0 : vec3<f32>,
    @location(2) albedo_1 : vec3<f32>,
    @location(3) params_1 : vec4<f32>,
    @location(4) misc_1 : vec4<f32>,
    @location(5) lamp_0 : vec4<f32>,
    @location(6) uv_1 : vec2<f32>,
    @location(7) cur_1 : vec4<f32>,
    @location(8) prev_1 : vec4<f32>,
    @location(9) fade_0 : f32,
    @location(10) load_0 : f32,
};

fn actor_pos_0( _S3 : u32,  _S4 : ptr<function, VertexIn_std430_0>,  _S5 : f32,  _S6 : ptr<function, vec3<f32>>) -> vec3<f32>
{
    var _S7 : vec3<f32> = vector_x24init_0(((*_S4).pos_0));
    var l_2 : vec4<f32> = vec4<f32>(_S7, 1.0f);
    var _S8 : mat4x4<f32> = mat4x4<f32>(insts_0[_S3].cur_0.data_0[i32(0)][i32(0)], insts_0[_S3].cur_0.data_0[i32(0)][i32(1)], insts_0[_S3].cur_0.data_0[i32(0)][i32(2)], insts_0[_S3].cur_0.data_0[i32(0)][i32(3)], insts_0[_S3].cur_0.data_0[i32(1)][i32(0)], insts_0[_S3].cur_0.data_0[i32(1)][i32(1)], insts_0[_S3].cur_0.data_0[i32(1)][i32(2)], insts_0[_S3].cur_0.data_0[i32(1)][i32(3)], insts_0[_S3].cur_0.data_0[i32(2)][i32(0)], insts_0[_S3].cur_0.data_0[i32(2)][i32(1)], insts_0[_S3].cur_0.data_0[i32(2)][i32(2)], insts_0[_S3].cur_0.data_0[i32(2)][i32(3)], insts_0[_S3].cur_0.data_0[i32(3)][i32(0)], insts_0[_S3].cur_0.data_0[i32(3)][i32(1)], insts_0[_S3].cur_0.data_0[i32(3)][i32(2)], insts_0[_S3].cur_0.data_0[i32(3)][i32(3)]);
    var w_6 : vec3<f32> = x2A_0(_S8, l_2).xyz;
    (*_S6) = x2A_0(mat4x4<f32>(insts_0[_S3].prev_0.data_0[i32(0)][i32(0)], insts_0[_S3].prev_0.data_0[i32(0)][i32(1)], insts_0[_S3].prev_0.data_0[i32(0)][i32(2)], insts_0[_S3].prev_0.data_0[i32(0)][i32(3)], insts_0[_S3].prev_0.data_0[i32(1)][i32(0)], insts_0[_S3].prev_0.data_0[i32(1)][i32(1)], insts_0[_S3].prev_0.data_0[i32(1)][i32(2)], insts_0[_S3].prev_0.data_0[i32(1)][i32(3)], insts_0[_S3].prev_0.data_0[i32(2)][i32(0)], insts_0[_S3].prev_0.data_0[i32(2)][i32(1)], insts_0[_S3].prev_0.data_0[i32(2)][i32(2)], insts_0[_S3].prev_0.data_0[i32(2)][i32(3)], insts_0[_S3].prev_0.data_0[i32(3)][i32(0)], insts_0[_S3].prev_0.data_0[i32(3)][i32(1)], insts_0[_S3].prev_0.data_0[i32(3)][i32(2)], insts_0[_S3].prev_0.data_0[i32(3)][i32(3)]), l_2).xyz;
    var _S9 : u32 = (*_S4).wind_0;
    var _S10 : u32 = u8_0((*_S4).wind_0, i32(0));
    var _S11 : u32 = u8_0((*_S4).wind_0, i32(1));
    var w_7 : vec3<f32>;
    if(((_S10 + _S11) > u32(0)))
    {
        var wd_1 : vec3<f32> = vec3<f32>(vec3<u32>(_S10, _S11, u8_0(_S9, i32(2)))) / vec3<f32>(255.0f);
        var lag_0 : vec3<f32> = (w_6 - (*_S6)) / vec3<f32>(max(f_0.jitter_0.w, 0.0040000001899898052f));
        var up_1 : f32 = saturate(normalize(_S8[i32(1)].xyz).y);
        var _S12 : f32 = wd_1.y;
        var _S13 : f32 = wd_1.z;
        var d_0 : vec3<f32> = sway_0(f_0.wind_1.xyz, _S8[i32(3)].xyz, _S5, wd_1, insts_0[_S3].p_0.z) * vec3<f32>(mix(0.15000000596046448f, 1.0f, up_1 * up_1)) - lag_0 * vec3<f32>((min(0.054999999701976776f, 0.89999997615814209f / max(length(lag_0), 0.0010000000474974513f)) * _S12)) + vec3<f32>(sin(_S5 * 23.0f + _S13 * 40.0f), sin(_S5 * 29.0f + _S13 * 25.0f), cos(_S5 * 19.0f + _S13 * 33.0f)) * vec3<f32>((_S12 * min(abs(insts_0[_S3].p_0.y), 1.5f) * 0.05000000074505806f));
        var w_8 : vec3<f32> = w_6 + d_0;
        (*_S6) = (*_S6) + d_0;
        w_7 = w_8;
    }
    else
    {
        w_7 = w_6;
    }
    return w_7;
}

@vertex
fn actor_vs(@builtin(vertex_index) vid_0 : u32, @builtin(instance_index) iid_0 : u32) -> MV_0
{
    var _S14 : VertexIn_std430_0 = vb_0[vid_0];
    var pw_0 : vec3<f32>;
    var _S15 : vec3<f32> = actor_pos_0(iid_0, &(_S14), f_0.eye_0.w, &(pw_0));
    var o_0 : MV_0;
    o_0.w_5 = _S15;
    var _S16 : mat4x4<f32> = mat4x4<f32>(insts_0[iid_0].cur_0.data_0[i32(0)][i32(0)], insts_0[iid_0].cur_0.data_0[i32(0)][i32(1)], insts_0[iid_0].cur_0.data_0[i32(0)][i32(2)], insts_0[iid_0].cur_0.data_0[i32(0)][i32(3)], insts_0[iid_0].cur_0.data_0[i32(1)][i32(0)], insts_0[iid_0].cur_0.data_0[i32(1)][i32(1)], insts_0[iid_0].cur_0.data_0[i32(1)][i32(2)], insts_0[iid_0].cur_0.data_0[i32(1)][i32(3)], insts_0[iid_0].cur_0.data_0[i32(2)][i32(0)], insts_0[iid_0].cur_0.data_0[i32(2)][i32(1)], insts_0[iid_0].cur_0.data_0[i32(2)][i32(2)], insts_0[iid_0].cur_0.data_0[i32(2)][i32(3)], insts_0[iid_0].cur_0.data_0[i32(3)][i32(0)], insts_0[iid_0].cur_0.data_0[i32(3)][i32(1)], insts_0[iid_0].cur_0.data_0[i32(3)][i32(2)], insts_0[iid_0].cur_0.data_0[i32(3)][i32(3)]);
    var _S17 : vec3<f32> = vn_0(&(_S14));
    o_0.n_0 = normalize(x2A_0(_S16, vec4<f32>(_S17, 0.0f)).xyz);
    var _S18 : vec4<f32> = vec4<f32>(255.0f);
    var al_0 : vec4<f32> = vec4<f32>(u8x4_0(_S14.albedo_0)) / _S18;
    var _S19 : vec3<f32> = al_0.xyz;
    o_0.albedo_1 = _S19 * _S19;
    o_0.params_1 = vec4<f32>(u8x4_0(_S14.params_0)) / _S18;
    var vis_0 : f32;
    if(SUN_0)
    {
        vis_0 = horizon_vis_0(f_0.sun_dir_0.w + max(_S15.y - _S16[i32(3)].y, 0.0f) * 0.0024999999441206455f, _Texture_sample_0(sun_h_0, s_cl0_0, grid_uv_0(s_0.sunh_grid_0, s_0.sunh_size_0, _S16[i32(3)].xz), level_0(0.0f)).x, 0.019999999552965164f);
    }
    else
    {
        vis_0 = 1.0f;
    }
    o_0.misc_1 = vec4<f32>(al_0.w, f32(max(s8_0(_S14.normal_0, i32(3)), i32(0))) / 127.0f, vis_0, insts_0[iid_0].p_0.w);
    o_0.lamp_0 = vec4<f32>(0.0f);
    o_0.uv_1 = unpack_half2_0(_S14.uv_0);
    var _S20 : vec4<f32> = vec4<f32>(_S15, 1.0f);
    o_0.pos_2 = x2A_0(mat4x4<f32>(f_0.view_proj_0.data_1[i32(0)][i32(0)], f_0.view_proj_0.data_1[i32(0)][i32(1)], f_0.view_proj_0.data_1[i32(0)][i32(2)], f_0.view_proj_0.data_1[i32(0)][i32(3)], f_0.view_proj_0.data_1[i32(1)][i32(0)], f_0.view_proj_0.data_1[i32(1)][i32(1)], f_0.view_proj_0.data_1[i32(1)][i32(2)], f_0.view_proj_0.data_1[i32(1)][i32(3)], f_0.view_proj_0.data_1[i32(2)][i32(0)], f_0.view_proj_0.data_1[i32(2)][i32(1)], f_0.view_proj_0.data_1[i32(2)][i32(2)], f_0.view_proj_0.data_1[i32(2)][i32(3)], f_0.view_proj_0.data_1[i32(3)][i32(0)], f_0.view_proj_0.data_1[i32(3)][i32(1)], f_0.view_proj_0.data_1[i32(3)][i32(2)], f_0.view_proj_0.data_1[i32(3)][i32(3)]), _S20);
    o_0.cur_1 = x2A_0(mat4x4<f32>(f_0.view_proj_nj_0.data_1[i32(0)][i32(0)], f_0.view_proj_nj_0.data_1[i32(0)][i32(1)], f_0.view_proj_nj_0.data_1[i32(0)][i32(2)], f_0.view_proj_nj_0.data_1[i32(0)][i32(3)], f_0.view_proj_nj_0.data_1[i32(1)][i32(0)], f_0.view_proj_nj_0.data_1[i32(1)][i32(1)], f_0.view_proj_nj_0.data_1[i32(1)][i32(2)], f_0.view_proj_nj_0.data_1[i32(1)][i32(3)], f_0.view_proj_nj_0.data_1[i32(2)][i32(0)], f_0.view_proj_nj_0.data_1[i32(2)][i32(1)], f_0.view_proj_nj_0.data_1[i32(2)][i32(2)], f_0.view_proj_nj_0.data_1[i32(2)][i32(3)], f_0.view_proj_nj_0.data_1[i32(3)][i32(0)], f_0.view_proj_nj_0.data_1[i32(3)][i32(1)], f_0.view_proj_nj_0.data_1[i32(3)][i32(2)], f_0.view_proj_nj_0.data_1[i32(3)][i32(3)]), _S20);
    o_0.prev_1 = x2A_0(mat4x4<f32>(f_0.prev_view_proj_nj_0.data_1[i32(0)][i32(0)], f_0.prev_view_proj_nj_0.data_1[i32(0)][i32(1)], f_0.prev_view_proj_nj_0.data_1[i32(0)][i32(2)], f_0.prev_view_proj_nj_0.data_1[i32(0)][i32(3)], f_0.prev_view_proj_nj_0.data_1[i32(1)][i32(0)], f_0.prev_view_proj_nj_0.data_1[i32(1)][i32(1)], f_0.prev_view_proj_nj_0.data_1[i32(1)][i32(2)], f_0.prev_view_proj_nj_0.data_1[i32(1)][i32(3)], f_0.prev_view_proj_nj_0.data_1[i32(2)][i32(0)], f_0.prev_view_proj_nj_0.data_1[i32(2)][i32(1)], f_0.prev_view_proj_nj_0.data_1[i32(2)][i32(2)], f_0.prev_view_proj_nj_0.data_1[i32(2)][i32(3)], f_0.prev_view_proj_nj_0.data_1[i32(3)][i32(0)], f_0.prev_view_proj_nj_0.data_1[i32(3)][i32(1)], f_0.prev_view_proj_nj_0.data_1[i32(3)][i32(2)], f_0.prev_view_proj_nj_0.data_1[i32(3)][i32(3)]), vec4<f32>(pw_0, 1.0f));
    o_0.fade_0 = 1.0f;
    var _S21 : f32 = insts_0[iid_0].p_0.x;
    if((_S21 < -2.5f))
    {
        vis_0 = -3.0f;
    }
    else
    {
        if(((u8_0(_S14.wind_0, i32(0)) + u8_0(_S14.wind_0, i32(1))) > u32(0)))
        {
            vis_0 = _S21;
        }
        else
        {
            vis_0 = -1.0f;
        }
    }
    o_0.load_0 = vis_0;
    return o_0;
}

