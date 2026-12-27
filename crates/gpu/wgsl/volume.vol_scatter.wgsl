@binding(60) @group(0) var<uniform> grid_size_0 : vec4<u32>;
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
@binding(21) @group(0) var bn_0 : texture_2d<f32>;

@binding(19) @group(0) var hollow_0 : texture_2d<f32>;

@binding(4) @group(1) var s_cl0_0 : sampler;

@binding(20) @group(0) var noise_0 : texture_2d<f32>;

@binding(2) @group(1) var s_rep0_0 : sampler;

@binding(18) @group(0) var sm_0 : texture_depth_2d_array;

@binding(5) @group(1) var s_cmp_0 : sampler_comparison;

@binding(17) @group(0) var hist_0 : texture_3d<f32>;

@binding(16) @group(0) var out_v_0 : texture_storage_3d<rgba16float, write>;

fn _Texture_read_0( this_0 : texture_2d<f32>,  p_0 : vec2<u32>) -> vec4<f32>
{
    var _S1 : vec3<i32> = vec3<i32>(vec2<i32>(p_0), i32(0));
    return (textureLoad((this_0), ((_S1)).xy, ((_S1)).z));
}

fn blue_0( bn_1 : texture_2d<f32>,  px_0 : vec2<f32>,  frame_0 : f32) -> f32
{
    return fract(_Texture_read_0(bn_1, (vec2<u32>(px_0) & (vec2<u32>(u32(63))))).x + ((((frame_0)) % ((128.0f)))) * 0.6180340051651001f);
}

fn grid_uv_0( g_0 : vec4<f32>,  s_1 : vec4<f32>,  p_1 : vec2<f32>) -> vec2<f32>
{
    return ((p_1 - g_0.xy) * vec2<f32>(g_0.z) + vec2<f32>(0.5f)) * s_1.zw;
}

fn _Texture_sample_0( this_1 : texture_2d<f32>,  s_2 : sampler,  p_2 : vec2<f32>) -> vec4<f32>
{
    return (textureSampleLevel((this_1), (s_2), (p_2), 0.0));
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

fn _Texture_sample_1( this_2 : texture_2d<f32>,  s_3 : sampler,  p_3 : vec2<f32>,  l_1 : Level_0) -> vec4<f32>
{
    return (textureSampleLevel((this_2), (s_3), (p_3), (l_1.v_0)));
}

fn smooth_step_0( a_0 : f32,  b_0 : f32,  x_0 : f32) -> f32
{
    var t_0 : f32 = saturate((x_0 - a_0) / (b_0 - a_0));
    return t_0 * t_0 * (3.0f - 2.0f * t_0);
}

fn x2A_0( m_0 : mat4x4<f32>,  v_2 : vec4<f32>) -> vec4<f32>
{
    return (((m_0) * (v_2)));
}

fn _Texture_sample_compare_0( this_3 : texture_depth_2d_array,  s_4 : sampler_comparison,  p_4 : vec2<f32>,  c_0 : u32,  z_0 : f32) -> f32
{
    var _S2 : vec3<f32> = vec3<f32>(p_4, f32(c_0));
    return (textureSampleCompareLevel((this_3), (s_4), ((_S2)).xy, i32(((_S2)).z), (z_0)));
}

fn _Texture_sample_2( this_4 : texture_3d<f32>,  s_5 : sampler,  p_5 : vec3<f32>) -> vec4<f32>
{
    return (textureSampleLevel((this_4), (s_5), (p_5), (0.0f)));
}

fn cell_pos_0( _S3 : vec3<f32>,  _S4 : ptr<function, vec3<f32>>,  _S5 : ptr<function, f32>) -> vec3<f32>
{
    var q_0 : vec2<f32> = (_S3.xy * vec2<f32>(2.0f) - vec2<f32>(1.0f)) * vec2<f32>(1.0f, -1.0f);
    (*_S5) = s_0.volume_0.x * exp(_S3.z * s_0.volume_0.z);
    var d_0 : vec3<f32> = f_0.fwd_0.xyz + f_0.right_0.xyz * vec3<f32>((q_0.x * f_0.right_0.w)) + f_0.up_0.xyz * vec3<f32>((q_0.y * f_0.up_0.w));
    (*_S4) = normalize(d_0);
    return f_0.eye_0.xyz + d_0 * vec3<f32>((*_S5));
}

fn sky_irr_0( _S6 : vec3<f32>) -> vec3<f32>
{
    var _S7 : f32 = _S6.y;
    var _S8 : f32 = _S6.z;
    var _S9 : f32 = _S6.x;
    return max(s_0.sh_0[i32(0)].xyz + s_0.sh_0[i32(1)].xyz * vec3<f32>(_S7) + s_0.sh_0[i32(2)].xyz * vec3<f32>(_S8) + s_0.sh_0[i32(3)].xyz * vec3<f32>(_S9) + s_0.sh_0[i32(4)].xyz * vec3<f32>((_S9 * _S7)) + s_0.sh_0[i32(5)].xyz * vec3<f32>((_S7 * _S8)) + s_0.sh_0[i32(6)].xyz * vec3<f32>((3.0f * _S8 * _S8 - 1.0f)) + s_0.sh_0[i32(7)].xyz * vec3<f32>((_S9 * _S8)) + s_0.sh_0[i32(8)].xyz * vec3<f32>((_S9 * _S9 - _S7 * _S7)), vec3<f32>(0.0f));
}

@compute
@workgroup_size(4, 4, 4)
fn vol_scatter(@builtin(global_invocation_id) thread_id_0 : vec3<u32>)
{
    if((any(((thread_id_0 >= (grid_size_0.xyz))))))
    {
        return;
    }
    var sz_0 : vec3<f32> = s_0.vol_size_0.xyz;
    var _S10 : vec3<f32> = vec3<f32>(thread_id_0);
    var rd_0 : vec3<f32>;
    var z_1 : f32;
    var _S11 : vec3<f32> = cell_pos_0((_S10 + vec3<f32>(0.5f, 0.5f, blue_0(bn_0, vec2<f32>(thread_id_0.xy + vec2<u32>(thread_id_0.z) * vec2<u32>(u32(17), u32(31))), f_0.jitter_0.z))) / sz_0, &(rd_0), &(z_1));
    var _S12 : vec2<f32> = _S11.xz;
    var hm_0 : vec4<f32> = _Texture_sample_0(hollow_0, s_cl0_0, grid_uv_0(s_0.near_grid_0, s_0.near_size_0, _S12));
    var above_0 : f32 = _S11.y - hm_0.x;
    var _S13 : f32 = - max(above_0, 0.0f);
    var shafts_0 : f32 = f_0.sun_color_0.w * exp(_S13 * 0.05000000074505806f);
    var _S14 : f32 = hm_0.y;
    var _S15 : bool;
    if((_S14 > 0.0099999997764825821f))
    {
        _S15 = (above_0 < 14.0f);
    }
    else
    {
        _S15 = false;
    }
    var dens_0 : f32;
    if(_S15)
    {
        dens_0 = s_0.extra_0.z * _S14 * smooth_step_0(0.25f, 0.75f, _Texture_sample_1(noise_0, s_rep0_0, _S12 * vec2<f32>(0.012000000104308128f) + vec2<f32>(f_0.eye_0.w) * vec2<f32>(0.0010999999940395355f, 0.000699999975040555f), level_0(0.0f)).x) * exp(_S13 * 0.30000001192092896f);
    }
    else
    {
        dens_0 = 0.0f;
    }
    var ph_0 : f32 = 0.66360002756118774f / (12.566370964050293f * pow(1.336400032043457f - 1.1599999666213989f * dot(rd_0, f_0.sun_dir_0.xyz), 1.5f));
    if(((f_0.sun_color_0.x) > 0.0099999997764825821f))
    {
        _S15 = (above_0 > -1.0f);
    }
    else
    {
        _S15 = false;
    }
    var vis_0 : f32;
    if(_S15)
    {
        var c_1 : i32;
        if((z_1 < 14.0f))
        {
            c_1 = i32(0);
        }
        else
        {
            c_1 = i32(1);
        }
        loop
        {
            if((c_1 < i32(3)))
            {
            }
            else
            {
                vis_0 = 1.0f;
                break;
            }
            var q_1 : vec3<f32> = x2A_0(mat4x4<f32>(f_0.shadow_0.data_1[c_1].data_0[i32(0)][i32(0)], f_0.shadow_0.data_1[c_1].data_0[i32(0)][i32(1)], f_0.shadow_0.data_1[c_1].data_0[i32(0)][i32(2)], f_0.shadow_0.data_1[c_1].data_0[i32(0)][i32(3)], f_0.shadow_0.data_1[c_1].data_0[i32(1)][i32(0)], f_0.shadow_0.data_1[c_1].data_0[i32(1)][i32(1)], f_0.shadow_0.data_1[c_1].data_0[i32(1)][i32(2)], f_0.shadow_0.data_1[c_1].data_0[i32(1)][i32(3)], f_0.shadow_0.data_1[c_1].data_0[i32(2)][i32(0)], f_0.shadow_0.data_1[c_1].data_0[i32(2)][i32(1)], f_0.shadow_0.data_1[c_1].data_0[i32(2)][i32(2)], f_0.shadow_0.data_1[c_1].data_0[i32(2)][i32(3)], f_0.shadow_0.data_1[c_1].data_0[i32(3)][i32(0)], f_0.shadow_0.data_1[c_1].data_0[i32(3)][i32(1)], f_0.shadow_0.data_1[c_1].data_0[i32(3)][i32(2)], f_0.shadow_0.data_1[c_1].data_0[i32(3)][i32(3)]), vec4<f32>(_S11, 1.0f)).xyz;
            var _S16 : vec2<f32> = q_1.xy;
            var e_0 : vec2<f32> = abs(_S16 - vec2<f32>(0.5f));
            if(((max(e_0.x, e_0.y)) < 0.49000000953674316f))
            {
                vis_0 = _Texture_sample_compare_0(sm_0, s_cmp_0, _S16, u32(c_1), q_1.z);
                break;
            }
            c_1 = c_1 + i32(1);
        }
    }
    else
    {
        vis_0 = 0.0f;
    }
    var ph_1 : f32 = min(ph_0, 0.23999999463558197f) * 1.25f + 0.012000000104308128f;
    var amb_0 : vec3<f32> = f_0.fog_0.xyz * vec3<f32>(0.75f) + sky_irr_0(vec3<f32>(0.0f, 1.0f, 0.0f)) * vec3<f32>(0.34999999403953552f);
    var r_0 : vec4<f32> = vec4<f32>(f_0.sun_color_0.xyz * vec3<f32>(vis_0) * vec3<f32>((ph_1 * shafts_0 + dens_0 * (ph_1 * 0.34999999403953552f + 0.045000001788139343f))) + vec3<f32>(dens_0) * amb_0 + vec3<f32>(shafts_0) * amb_0 * vec3<f32>(0.2199999988079071f), dens_0 + shafts_0);
    var rc_0 : vec3<f32>;
    var zc_0 : f32;
    var _S17 : vec3<f32> = cell_pos_0((_S10 + vec3<f32>(0.5f)) / sz_0, &(rc_0), &(zc_0));
    var q_2 : vec4<f32> = x2A_0(mat4x4<f32>(f_0.prev_view_proj_nj_0.data_0[i32(0)][i32(0)], f_0.prev_view_proj_nj_0.data_0[i32(0)][i32(1)], f_0.prev_view_proj_nj_0.data_0[i32(0)][i32(2)], f_0.prev_view_proj_nj_0.data_0[i32(0)][i32(3)], f_0.prev_view_proj_nj_0.data_0[i32(1)][i32(0)], f_0.prev_view_proj_nj_0.data_0[i32(1)][i32(1)], f_0.prev_view_proj_nj_0.data_0[i32(1)][i32(2)], f_0.prev_view_proj_nj_0.data_0[i32(1)][i32(3)], f_0.prev_view_proj_nj_0.data_0[i32(2)][i32(0)], f_0.prev_view_proj_nj_0.data_0[i32(2)][i32(1)], f_0.prev_view_proj_nj_0.data_0[i32(2)][i32(2)], f_0.prev_view_proj_nj_0.data_0[i32(2)][i32(3)], f_0.prev_view_proj_nj_0.data_0[i32(3)][i32(0)], f_0.prev_view_proj_nj_0.data_0[i32(3)][i32(1)], f_0.prev_view_proj_nj_0.data_0[i32(3)][i32(2)], f_0.prev_view_proj_nj_0.data_0[i32(3)][i32(3)]), vec4<f32>(_S17, 1.0f));
    var _S18 : f32 = q_2.w;
    var uv_0 : vec2<f32> = q_2.xy / vec2<f32>(_S18) * vec2<f32>(0.5f, -0.5f) + vec2<f32>(0.5f);
    var w_0 : f32 = log(max(_S18, 0.0010000000474974513f) / s_0.volume_0.x) / s_0.volume_0.z;
    if(((s_0.vol_size_0.w) > 0.0f))
    {
        _S15 = (all(((uv_0 > vec2<f32>(0.0f)))));
    }
    else
    {
        _S15 = false;
    }
    if(_S15)
    {
        _S15 = (all(((uv_0 < vec2<f32>(1.0f)))));
    }
    else
    {
        _S15 = false;
    }
    if(_S15)
    {
        _S15 = (w_0 > 0.0f);
    }
    else
    {
        _S15 = false;
    }
    if(_S15)
    {
        _S15 = (w_0 < 1.0f);
    }
    else
    {
        _S15 = false;
    }
    var r_1 : vec4<f32>;
    if(_S15)
    {
        r_1 = mix(_Texture_sample_2(hist_0, s_cl0_0, vec3<f32>(uv_0, w_0)), r_0, vec4<f32>(0.10000000149011612f));
    }
    else
    {
        r_1 = r_0;
    }
    textureStore((out_v_0), (thread_id_0), (r_1));
    return;
}

