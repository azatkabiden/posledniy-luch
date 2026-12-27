struct PF3_std430_0
{
    @align(4) x_0 : f32,
    @align(4) y_0 : f32,
    @align(4) z_0 : f32,
};

struct FarTree_std430_0
{
    @align(4) pos_0 : PF3_std430_0,
    @align(4) pack_0 : u32,
};

@binding(3) @group(0) var<storage, read> trees_0 : array<FarTree_std430_0>;

@binding(5) @group(0) var<storage, read> box_0 : array<vec4<f32>>;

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
    @align(16) pos_1 : vec4<f32>,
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
@binding(30) @group(0) var far_sun_0 : texture_2d<f32>;

@binding(4) @group(1) var s_cl0_0 : sampler;

fn vector_x24init_0( p_0 : PF3_std430_0) -> vec3<f32>
{
    return vec3<f32>(p_0.x_0, p_0.y_0, p_0.z_0);
}

fn smooth_step_0( a_0 : f32,  b_0 : f32,  x_1 : f32) -> f32
{
    var t_0 : f32 = saturate((x_1 - a_0) / (b_0 - a_0));
    return t_0 * t_0 * (3.0f - 2.0f * t_0);
}

@id(3) override SUN_0 : bool = false;

fn grid_uv_0( g_0 : vec4<f32>,  s_1 : vec4<f32>,  p_1 : vec2<f32>) -> vec2<f32>
{
    return ((p_1 - g_0.xy) * vec2<f32>(g_0.z) + vec2<f32>(0.5f)) * s_1.zw;
}

struct Level_0
{
     v_0 : f32,
};

fn level_0( v_1 : f32) -> Level_0
{
    var l_0 : Level_0;
    l_0.v_0 = v_1;
    return l_0;
}

fn _Texture_sample_0( this_0 : texture_2d<f32>,  s_2 : sampler,  p_2 : vec2<f32>,  l_1 : Level_0) -> vec4<f32>
{
    return (textureSampleLevel((this_0), (s_2), (p_2), (l_1.v_0)));
}

fn horizon_vis_0( sun_tan_0 : f32,  h_0 : f32,  w_0 : f32) -> f32
{
    return smooth_step_0(- w_0, w_0, sun_tan_0 - h_0);
}

fn x2A_0( m_0 : mat4x4<f32>,  v_2 : vec4<f32>) -> vec4<f32>
{
    return (((m_0) * (v_2)));
}

struct IV_0
{
    @builtin(position) pos_2 : vec4<f32>,
    @location(0) w_1 : vec3<f32>,
    @location(1) uv_0 : vec2<f32>,
    @location(2) cur_0 : vec4<f32>,
    @location(3) prev_0 : vec4<f32>,
    @interpolate(flat) @location(4) yaw_0 : f32,
    @location(5) rot_0 : vec4<f32>,
    @location(6) lamp_0 : vec4<f32>,
    @location(7) vis_0 : f32,
    @location(8) fade_0 : f32,
    @interpolate(flat) @location(9) slice_0 : u32,
    @interpolate(flat) @location(10) kind_0 : u32,
    @location(11) tint_0 : f32,
    @location(12) q_0 : vec3<f32>,
};

@vertex
fn fartree_vs(@builtin(vertex_index) vid_0 : u32, @builtin(instance_index) iid_0 : u32) -> IV_0
{
    var _S1 : FarTree_std430_0 = trees_0[iid_0];
    var variant_0 : u32 = ((((_S1.pack_0) >> (u32(8)))) & (u32(255)));
    var hgt_0 : f32 = f32(((_S1.pack_0) & (u32(255)))) * 0.098039202392101288f;
    var b_1 : vec4<f32> = box_0[variant_0];
    var _S2 : f32 = f32((vid_0 & (u32(1))));
    var _S3 : f32 = f32((vid_0 >> (u32(1))));
    var _S4 : vec3<f32> = vector_x24init_0((_S1.pos_0));
    var d_0 : vec3<f32> = f_0.eye_0.xyz - _S4;
    var dist_0 : f32 = length(d_0);
    var dh_0 : vec2<f32> = normalize(d_0.xz);
    var thr_0 : f32 = f32(((_S1.pack_0) >> (u32(24)))) / 255.0f;
    var hgt_1 : f32 = hgt_0 * (1.0f - smooth_step_0(0.0f, 0.11999999731779099f, dist_0 / s_0.valley_0.w - 0.81999999284744263f + 0.30000001192092896f * thr_0 - 0.15000000596046448f));
    var _S5 : f32 = b_1.x;
    var _S6 : f32 = _S5 * hgt_1;
    var _S7 : f32 = _S2 * 2.0f - 1.0f;
    var w_2 : vec3<f32> = _S4 + (vec3<f32>(dh_0.y, 0.0f, - dh_0.x) * vec3<f32>((_S7 * _S5 * max(1.0f, dist_0 * f_0.right_0.w * 2.0f * f_0.viewport_0.z * 1.2000000476837158f / max(_S6 * 2.0f, 0.0010000000474974513f)))) + vec3<f32>(0.0f, mix(b_1.y, b_1.z, _S3), 0.0f)) * vec3<f32>(hgt_1);
    var o_0 : IV_0;
    o_0.w_1 = w_2;
    o_0.uv_0 = vec2<f32>(_S2, 1.0f - _S3);
    o_0.yaw_0 = floor(thr_0 * 15.899999618530273f);
    o_0.slice_0 = variant_0;
    o_0.kind_0 = u32(1);
    o_0.tint_0 = 0.69999998807907104f + 0.5f * f32(((((_S1.pack_0) >> (u32(16)))) & (u32(255)))) / 255.0f;
    o_0.rot_0 = vec4<f32>(1.0f, 0.0f, 0.55000001192092896f, 1.0f);
    o_0.lamp_0 = vec4<f32>(0.0f);
    o_0.fade_0 = 1.0f;
    var vis_1 : f32;
    if(SUN_0)
    {
        vis_1 = horizon_vis_0(f_0.sun_dir_0.w + _S3 * hgt_1 * 0.0020000000949949026f, _Texture_sample_0(far_sun_0, s_cl0_0, grid_uv_0(s_0.fsun_grid_0, s_0.fsun_size_0, _S4.xz), level_0(0.0f)).x, 0.019999999552965164f) * (0.55000001192092896f + 0.44999998807907104f * _S3);
    }
    else
    {
        vis_1 = 1.0f;
    }
    o_0.vis_0 = vis_1;
    o_0.q_0 = vec3<f32>(_S7, 1.0800000429153442f - _S3, _S6);
    var _S8 : vec4<f32> = vec4<f32>(w_2, 1.0f);
    o_0.pos_2 = x2A_0(mat4x4<f32>(f_0.view_proj_0.data_0[i32(0)][i32(0)], f_0.view_proj_0.data_0[i32(0)][i32(1)], f_0.view_proj_0.data_0[i32(0)][i32(2)], f_0.view_proj_0.data_0[i32(0)][i32(3)], f_0.view_proj_0.data_0[i32(1)][i32(0)], f_0.view_proj_0.data_0[i32(1)][i32(1)], f_0.view_proj_0.data_0[i32(1)][i32(2)], f_0.view_proj_0.data_0[i32(1)][i32(3)], f_0.view_proj_0.data_0[i32(2)][i32(0)], f_0.view_proj_0.data_0[i32(2)][i32(1)], f_0.view_proj_0.data_0[i32(2)][i32(2)], f_0.view_proj_0.data_0[i32(2)][i32(3)], f_0.view_proj_0.data_0[i32(3)][i32(0)], f_0.view_proj_0.data_0[i32(3)][i32(1)], f_0.view_proj_0.data_0[i32(3)][i32(2)], f_0.view_proj_0.data_0[i32(3)][i32(3)]), _S8);
    o_0.cur_0 = x2A_0(mat4x4<f32>(f_0.view_proj_nj_0.data_0[i32(0)][i32(0)], f_0.view_proj_nj_0.data_0[i32(0)][i32(1)], f_0.view_proj_nj_0.data_0[i32(0)][i32(2)], f_0.view_proj_nj_0.data_0[i32(0)][i32(3)], f_0.view_proj_nj_0.data_0[i32(1)][i32(0)], f_0.view_proj_nj_0.data_0[i32(1)][i32(1)], f_0.view_proj_nj_0.data_0[i32(1)][i32(2)], f_0.view_proj_nj_0.data_0[i32(1)][i32(3)], f_0.view_proj_nj_0.data_0[i32(2)][i32(0)], f_0.view_proj_nj_0.data_0[i32(2)][i32(1)], f_0.view_proj_nj_0.data_0[i32(2)][i32(2)], f_0.view_proj_nj_0.data_0[i32(2)][i32(3)], f_0.view_proj_nj_0.data_0[i32(3)][i32(0)], f_0.view_proj_nj_0.data_0[i32(3)][i32(1)], f_0.view_proj_nj_0.data_0[i32(3)][i32(2)], f_0.view_proj_nj_0.data_0[i32(3)][i32(3)]), _S8);
    o_0.prev_0 = x2A_0(mat4x4<f32>(f_0.prev_view_proj_nj_0.data_0[i32(0)][i32(0)], f_0.prev_view_proj_nj_0.data_0[i32(0)][i32(1)], f_0.prev_view_proj_nj_0.data_0[i32(0)][i32(2)], f_0.prev_view_proj_nj_0.data_0[i32(0)][i32(3)], f_0.prev_view_proj_nj_0.data_0[i32(1)][i32(0)], f_0.prev_view_proj_nj_0.data_0[i32(1)][i32(1)], f_0.prev_view_proj_nj_0.data_0[i32(1)][i32(2)], f_0.prev_view_proj_nj_0.data_0[i32(1)][i32(3)], f_0.prev_view_proj_nj_0.data_0[i32(2)][i32(0)], f_0.prev_view_proj_nj_0.data_0[i32(2)][i32(1)], f_0.prev_view_proj_nj_0.data_0[i32(2)][i32(2)], f_0.prev_view_proj_nj_0.data_0[i32(2)][i32(3)], f_0.prev_view_proj_nj_0.data_0[i32(3)][i32(0)], f_0.prev_view_proj_nj_0.data_0[i32(3)][i32(1)], f_0.prev_view_proj_nj_0.data_0[i32(3)][i32(2)], f_0.prev_view_proj_nj_0.data_0[i32(3)][i32(3)]), _S8);
    return o_0;
}

