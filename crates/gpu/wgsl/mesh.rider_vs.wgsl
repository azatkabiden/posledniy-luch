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

struct Cloth_std140_0
{
    @align(16) flow_0 : vec4<f32>,
    @align(16) root_0 : vec4<f32>,
};

struct SkinU_std140_0
{
    @align(16) cur_0 : _Array_std140_matrixx3Cfloatx2C4x2C4x3E56_0,
    @align(16) prev_0 : _Array_std140_matrixx3Cfloatx2C4x2C4x3E56_0,
    @align(16) cloth_0 : Cloth_std140_0,
    @align(16) cloth_prev_0 : Cloth_std140_0,
    @align(16) dye_0 : array<vec4<f32>, i32(32)>,
};

@binding(3) @group(0) var<uniform> k_0 : SkinU_std140_0;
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

fn flutter_0( c_0 : Cloth_std140_0,  v_2 : ptr<function, VertexIn_std430_0>,  w_3 : vec3<f32>,  n_0 : ptr<function, vec3<f32>>) -> vec3<f32>
{
    var _S1 : u32 = (*v_2).wind_0;
    var _S2 : u32 = u8_0((*v_2).wind_0, i32(0));
    var _S3 : bool;
    if(_S2 == u32(0))
    {
        _S3 = true;
    }
    else
    {
        _S3 = ((c_0.flow_0.w) < 0.0010000000474974513f);
    }
    if(_S3)
    {
        return w_3;
    }
    var amp_0 : f32 = f32(_S2) / 255.0f * 0.02500000037252903f * c_0.flow_0.w;
    var _S4 : vec4<f32> = c_0.root_0;
    var _S5 : vec3<f32> = c_0.flow_0.xyz;
    var s_1 : f32 = dot(w_3 - c_0.root_0.xyz, _S5);
    var _S6 : f32 = f32(u8_0(_S1, i32(2))) / 255.0f;
    var _S7 : vec3<f32> = vector_x24init_0(((*v_2).pos_0));
    var ph_0 : f32 = _S6 + dot(_S7, vec3<f32>(1.1000000238418579f, 0.69999998807907104f, 0.89999997615814209f));
    const k_1 : vec3<f32> = vec3<f32>(1.8999999761581421f, 3.0999999046325684f, 5.1999998092651367f);
    var a_0 : vec3<f32> = vec3<f32>(6.2831854820251465f) * (k_1 * vec3<f32>(s_1) + vec3<f32>(ph_0, ph_0 * 1.7000000476837158f, ph_0 * 2.2999999523162842f) - vec3<f32>(_S4.w) * vec3<f32>(1.0f, 1.625f, 2.625f));
    const m_1 : vec3<f32> = vec3<f32>(0.57999998331069946f, 0.30000001192092896f, 0.11999999731779099f);
    var lee_0 : f32 = dot((*n_0), _S5);
    var _S8 : vec3<f32> = w_3 + (*n_0) * vec3<f32>(((dot(sin(a_0), m_1) + 0.44999998807907104f * lee_0) * amp_0));
    (*n_0) = normalize((*n_0) - (_S5 - (*n_0) * vec3<f32>(lee_0)) * vec3<f32>((6.2831854820251465f * dot(cos(a_0), m_1 * k_1) * amp_0)));
    return _S8;
}

@id(3) override SUN_0 : bool = false;

fn grid_uv_0( g_0 : vec4<f32>,  s_2 : vec4<f32>,  p_1 : vec2<f32>) -> vec2<f32>
{
    return ((p_1 - g_0.xy) * vec2<f32>(g_0.z) + vec2<f32>(0.5f)) * s_2.zw;
}

struct Level_0
{
     v_3 : f32,
};

fn level_0( v_4 : f32) -> Level_0
{
    var l_0 : Level_0;
    l_0.v_3 = v_4;
    return l_0;
}

fn _Texture_sample_0( this_0 : texture_2d<f32>,  s_3 : sampler,  p_2 : vec2<f32>,  l_1 : Level_0) -> vec4<f32>
{
    return (textureSampleLevel((this_0), (s_3), (p_2), (l_1.v_3)));
}

fn smooth_step_0( a_1 : f32,  b_0 : f32,  x_1 : f32) -> f32
{
    var t_0 : f32 = saturate((x_1 - a_1) / (b_0 - a_1));
    return t_0 * t_0 * (3.0f - 2.0f * t_0);
}

fn horizon_vis_0( sun_tan_0 : f32,  h_0 : f32,  w_4 : f32) -> f32
{
    return smooth_step_0(- w_4, w_4, sun_tan_0 - h_0);
}

struct MV_0
{
    @builtin(position) pos_2 : vec4<f32>,
    @location(0) w_5 : vec3<f32>,
    @location(1) n_1 : vec3<f32>,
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

@vertex
fn rider_vs(@builtin(vertex_index) vid_0 : u32) -> MV_0
{
    var _S9 : VertexIn_std430_0 = vb_0[vid_0];
    var _S10 : vec3<f32> = vector_x24init_0((_S9.pos_0));
    var _S11 : vec4<f32> = vec4<f32>(_S10, 1.0f);
    var _S12 : u32 = vid_0 * u32(2);
    var _S13 : vec4<u32> = u8x4_0(skin_0[_S12]);
    var _S14 : vec4<f32> = vec4<f32>(255.0f);
    var _S15 : vec4<f32> = vec4<f32>(u8x4_0(skin_0[_S12 + u32(1)])) / _S14;
    var _S16 : vec3<f32> = vec3<f32>(0.0f);
    var n_2 : vec3<f32> = _S16;
    var _S17 : vec3<f32> = vn_0(&(_S9));
    var a_2 : i32 = i32(0);
    var w_6 : vec3<f32> = _S16;
    var pw_0 : vec3<f32> = _S16;
    loop
    {
        if((a_2 < i32(4)))
        {
        }
        else
        {
            break;
        }
        var _S18 : i32 = a_2;
        if((_S15[a_2]) == 0.0f)
        {
            a_2 = a_2 + i32(1);
            continue;
        }
        var _S19 : mat4x4<f32> = mat4x4<f32>(k_0.cur_0.data_1[_S13[a_2]].data_0[i32(0)][i32(0)], k_0.cur_0.data_1[_S13[a_2]].data_0[i32(0)][i32(1)], k_0.cur_0.data_1[_S13[a_2]].data_0[i32(0)][i32(2)], k_0.cur_0.data_1[_S13[a_2]].data_0[i32(0)][i32(3)], k_0.cur_0.data_1[_S13[a_2]].data_0[i32(1)][i32(0)], k_0.cur_0.data_1[_S13[a_2]].data_0[i32(1)][i32(1)], k_0.cur_0.data_1[_S13[a_2]].data_0[i32(1)][i32(2)], k_0.cur_0.data_1[_S13[a_2]].data_0[i32(1)][i32(3)], k_0.cur_0.data_1[_S13[a_2]].data_0[i32(2)][i32(0)], k_0.cur_0.data_1[_S13[a_2]].data_0[i32(2)][i32(1)], k_0.cur_0.data_1[_S13[a_2]].data_0[i32(2)][i32(2)], k_0.cur_0.data_1[_S13[a_2]].data_0[i32(2)][i32(3)], k_0.cur_0.data_1[_S13[a_2]].data_0[i32(3)][i32(0)], k_0.cur_0.data_1[_S13[a_2]].data_0[i32(3)][i32(1)], k_0.cur_0.data_1[_S13[a_2]].data_0[i32(3)][i32(2)], k_0.cur_0.data_1[_S13[a_2]].data_0[i32(3)][i32(3)]);
        var _S20 : vec3<f32> = vec3<f32>(_S15[_S18]);
        var w_7 : vec3<f32> = w_6 + _S20 * x2A_0(_S19, _S11).xyz;
        var pw_1 : vec3<f32> = pw_0 + _S20 * x2A_0(mat4x4<f32>(k_0.prev_0.data_1[_S13[a_2]].data_0[i32(0)][i32(0)], k_0.prev_0.data_1[_S13[a_2]].data_0[i32(0)][i32(1)], k_0.prev_0.data_1[_S13[a_2]].data_0[i32(0)][i32(2)], k_0.prev_0.data_1[_S13[a_2]].data_0[i32(0)][i32(3)], k_0.prev_0.data_1[_S13[a_2]].data_0[i32(1)][i32(0)], k_0.prev_0.data_1[_S13[a_2]].data_0[i32(1)][i32(1)], k_0.prev_0.data_1[_S13[a_2]].data_0[i32(1)][i32(2)], k_0.prev_0.data_1[_S13[a_2]].data_0[i32(1)][i32(3)], k_0.prev_0.data_1[_S13[a_2]].data_0[i32(2)][i32(0)], k_0.prev_0.data_1[_S13[a_2]].data_0[i32(2)][i32(1)], k_0.prev_0.data_1[_S13[a_2]].data_0[i32(2)][i32(2)], k_0.prev_0.data_1[_S13[a_2]].data_0[i32(2)][i32(3)], k_0.prev_0.data_1[_S13[a_2]].data_0[i32(3)][i32(0)], k_0.prev_0.data_1[_S13[a_2]].data_0[i32(3)][i32(1)], k_0.prev_0.data_1[_S13[a_2]].data_0[i32(3)][i32(2)], k_0.prev_0.data_1[_S13[a_2]].data_0[i32(3)][i32(3)]), _S11).xyz;
        n_2 = n_2 + _S20 * x2A_0(_S19, vec4<f32>(_S17, 0.0f)).xyz;
        w_6 = w_7;
        pw_0 = pw_1;
        a_2 = a_2 + i32(1);
    }
    var _S21 : vec3<f32> = normalize(n_2);
    n_2 = _S21;
    var pn_0 : vec3<f32> = _S21;
    var _S22 : vec3<f32> = flutter_0((k_0.cloth_0), &(_S9), w_6, &(n_2));
    var _S23 : vec3<f32> = flutter_0((k_0.cloth_prev_0), &(_S9), pw_0, &(pn_0));
    var o_0 : MV_0;
    o_0.w_5 = _S22;
    o_0.n_1 = n_2;
    var al_0 : vec4<f32> = vec4<f32>(u8x4_0(_S9.albedo_0)) / _S14;
    var _S24 : vec3<f32> = al_0.xyz;
    o_0.albedo_1 = _S24 * _S24 * k_0.dye_0[((u8_0(_S9.wind_0, i32(1))) & (u32(31)))].xyz;
    o_0.params_1 = vec4<f32>(u8x4_0(_S9.params_0)) / _S14;
    var vis_0 : f32;
    if(SUN_0)
    {
        vis_0 = horizon_vis_0(f_0.sun_dir_0.w, _Texture_sample_0(sun_h_0, s_cl0_0, grid_uv_0(s_0.sunh_grid_0, s_0.sunh_size_0, f_0.rider_0.xz), level_0(0.0f)).x, 0.014000000432133675f);
    }
    else
    {
        vis_0 = 1.0f;
    }
    o_0.misc_1 = vec4<f32>(al_0.w, f32(max(s8_0(_S9.normal_0, i32(3)), i32(0))) / 127.0f, vis_0, 1.0f);
    o_0.lamp_0 = vec4<f32>(0.0f);
    o_0.uv_1 = vec2<f32>(0.0f);
    var _S25 : vec4<f32> = vec4<f32>(_S22, 1.0f);
    o_0.pos_2 = x2A_0(mat4x4<f32>(f_0.view_proj_0.data_0[i32(0)][i32(0)], f_0.view_proj_0.data_0[i32(0)][i32(1)], f_0.view_proj_0.data_0[i32(0)][i32(2)], f_0.view_proj_0.data_0[i32(0)][i32(3)], f_0.view_proj_0.data_0[i32(1)][i32(0)], f_0.view_proj_0.data_0[i32(1)][i32(1)], f_0.view_proj_0.data_0[i32(1)][i32(2)], f_0.view_proj_0.data_0[i32(1)][i32(3)], f_0.view_proj_0.data_0[i32(2)][i32(0)], f_0.view_proj_0.data_0[i32(2)][i32(1)], f_0.view_proj_0.data_0[i32(2)][i32(2)], f_0.view_proj_0.data_0[i32(2)][i32(3)], f_0.view_proj_0.data_0[i32(3)][i32(0)], f_0.view_proj_0.data_0[i32(3)][i32(1)], f_0.view_proj_0.data_0[i32(3)][i32(2)], f_0.view_proj_0.data_0[i32(3)][i32(3)]), _S25);
    o_0.cur_1 = x2A_0(mat4x4<f32>(f_0.view_proj_nj_0.data_0[i32(0)][i32(0)], f_0.view_proj_nj_0.data_0[i32(0)][i32(1)], f_0.view_proj_nj_0.data_0[i32(0)][i32(2)], f_0.view_proj_nj_0.data_0[i32(0)][i32(3)], f_0.view_proj_nj_0.data_0[i32(1)][i32(0)], f_0.view_proj_nj_0.data_0[i32(1)][i32(1)], f_0.view_proj_nj_0.data_0[i32(1)][i32(2)], f_0.view_proj_nj_0.data_0[i32(1)][i32(3)], f_0.view_proj_nj_0.data_0[i32(2)][i32(0)], f_0.view_proj_nj_0.data_0[i32(2)][i32(1)], f_0.view_proj_nj_0.data_0[i32(2)][i32(2)], f_0.view_proj_nj_0.data_0[i32(2)][i32(3)], f_0.view_proj_nj_0.data_0[i32(3)][i32(0)], f_0.view_proj_nj_0.data_0[i32(3)][i32(1)], f_0.view_proj_nj_0.data_0[i32(3)][i32(2)], f_0.view_proj_nj_0.data_0[i32(3)][i32(3)]), _S25);
    o_0.prev_1 = x2A_0(mat4x4<f32>(f_0.prev_view_proj_nj_0.data_0[i32(0)][i32(0)], f_0.prev_view_proj_nj_0.data_0[i32(0)][i32(1)], f_0.prev_view_proj_nj_0.data_0[i32(0)][i32(2)], f_0.prev_view_proj_nj_0.data_0[i32(0)][i32(3)], f_0.prev_view_proj_nj_0.data_0[i32(1)][i32(0)], f_0.prev_view_proj_nj_0.data_0[i32(1)][i32(1)], f_0.prev_view_proj_nj_0.data_0[i32(1)][i32(2)], f_0.prev_view_proj_nj_0.data_0[i32(1)][i32(3)], f_0.prev_view_proj_nj_0.data_0[i32(2)][i32(0)], f_0.prev_view_proj_nj_0.data_0[i32(2)][i32(1)], f_0.prev_view_proj_nj_0.data_0[i32(2)][i32(2)], f_0.prev_view_proj_nj_0.data_0[i32(2)][i32(3)], f_0.prev_view_proj_nj_0.data_0[i32(3)][i32(0)], f_0.prev_view_proj_nj_0.data_0[i32(3)][i32(1)], f_0.prev_view_proj_nj_0.data_0[i32(3)][i32(2)], f_0.prev_view_proj_nj_0.data_0[i32(3)][i32(3)]), vec4<f32>(_S23, 1.0f));
    o_0.fade_0 = 1.0f;
    o_0.load_0 = -1.0f;
    return o_0;
}

