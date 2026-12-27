@binding(18) @group(0) var sh_0 : texture_2d<f32>;

struct FxU_std140_0
{
    @align(16) hmap_0 : vec4<f32>,
    @align(16) hsize_0 : vec4<i32>,
    @align(16) horizon_0 : vec4<f32>,
    @align(16) grid_prev_0 : vec4<f32>,
    @align(16) grid_cur_0 : vec4<f32>,
    @align(16) wind_0 : vec4<f32>,
    @align(16) drift_0 : vec4<f32>,
    @align(16) drift_prev_0 : vec4<f32>,
    @align(16) ground_0 : vec4<f32>,
    @align(16) board0_0 : vec4<f32>,
    @align(16) board1_0 : vec4<f32>,
};

@binding(3) @group(0) var<uniform> u_0 : FxU_std140_0;
@binding(17) @group(0) var hm_0 : texture_2d<f32>;

@binding(4) @group(1) var s_cl0_0 : sampler;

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
    @align(16) horizon_1 : vec4<f32>,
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
@binding(16) @group(0) var hz_0 : texture_2d<f32>;

struct ShadeV_0
{
    @builtin(position) pos_1 : vec4<f32>,
    @location(0) ray_0 : vec3<f32>,
    @location(1) ew_0 : vec2<f32>,
    @location(2) z_0 : f32,
    @location(3) a_0 : f32,
};

fn ShadeV_x24init_0( pos_2 : vec4<f32>,  ray_1 : vec3<f32>,  ew_1 : vec2<f32>,  z_1 : f32,  a_1 : f32) -> ShadeV_0
{
    var _S1 : ShadeV_0;
    _S1.pos_1 = pos_2;
    _S1.ray_0 = ray_1;
    _S1.ew_0 = ew_1;
    _S1.z_0 = z_1;
    _S1.a_0 = a_1;
    return _S1;
}

fn _Texture_read_0( this_0 : texture_2d<f32>,  p_0 : vec2<u32>) -> vec4<f32>
{
    var _S2 : vec3<i32> = vec3<i32>(vec2<i32>(p_0), i32(0));
    return (textureLoad((this_0), ((_S2)).xy, ((_S2)).z));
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

fn _Texture_sample_0( this_1 : texture_2d<f32>,  s_0 : sampler,  p_1 : vec2<f32>,  l_1 : Level_0) -> vec4<f32>
{
    return (textureSampleLevel((this_1), (s_0), (p_1), (l_1.v_0)));
}

fn smooth_step_0( a_2 : f32,  b_0 : f32,  x_0 : f32) -> f32
{
    var t_0 : f32 = saturate((x_0 - a_2) / (b_0 - a_2));
    return t_0 * t_0 * (3.0f - 2.0f * t_0);
}

fn x2A_0( m_0 : mat4x4<f32>,  v_2 : vec4<f32>) -> vec4<f32>
{
    return (((m_0) * (v_2)));
}

fn height_fast_0( _S3 : texture_2d<f32>,  _S4 : vec2<f32>) -> f32
{
    var q_0 : vec2<f32> = (_S4 - u_0.hmap_0.xy) * vec2<f32>(u_0.hmap_0.z);
    var fl_0 : vec2<f32> = floor(q_0);
    var t_1 : vec2<f32> = q_0 - fl_0;
    var _S5 : vec2<i32> = vec2<i32>(fl_0);
    var hi_0 : vec2<i32> = u_0.hsize_0.xy - vec2<i32>(i32(1));
    var _S6 : vec2<i32> = vec2<i32>(i32(0));
    var _S7 : f32 = t_1.x;
    return mix(mix(_Texture_read_0(_S3, vec2<u32>(clamp(_S5, _S6, hi_0))).x, _Texture_read_0(_S3, vec2<u32>(clamp(_S5 + vec2<i32>(i32(1), i32(0)), _S6, hi_0))).x, _S7), mix(_Texture_read_0(_S3, vec2<u32>(clamp(_S5 + vec2<i32>(i32(0), i32(1)), _S6, hi_0))).x, _Texture_read_0(_S3, vec2<u32>(clamp(_S5 + vec2<i32>(i32(1), i32(1)), _S6, hi_0))).x, _S7), t_1.y);
}

fn sun_visible_0( _S8 : texture_2d<f32>,  _S9 : vec3<f32>) -> f32
{
    var h_0 : f32 = _Texture_sample_0(_S8, s_cl0_0, ((_S9.xz - u_0.horizon_0.xy) * vec2<f32>(u_0.horizon_0.z) + vec2<f32>(0.5f)) / vec2<f32>(u_0.hsize_0.zw), level_0(0.0f)).x;
    return smooth_step_0(h_0 - 0.012000000104308128f, h_0 + 0.012000000104308128f, f_0.sun_dir_0.w);
}

@vertex
fn shade_vs(@builtin(vertex_index) vid_0 : u32) -> ShadeV_0
{
    var o_0 : ShadeV_0 = ShadeV_x24init_0(vec4<f32>(0.0f), vec3<f32>(0.0f), vec2<f32>(0.0f), 0.0f, 0.0f);
    o_0.pos_1 = vec4<f32>(0.0f, 0.0f, -1.0f, 0.0f);
    var i_0 : u32 = (vid_0 >> (u32(2)));
    var c_0 : vec2<i32> = vec2<i32>(i32((i_0 & (u32(31)))), i32((i_0 >> (u32(5))))) * vec2<i32>(i32(2));
    var m_1 : f32 = 0.0f;
    var y_0 : i32 = i32(-1);
    loop
    {
        if((y_0 < i32(3)))
        {
        }
        else
        {
            break;
        }
        var x_1 : i32 = i32(-1);
        loop
        {
            if((x_1 < i32(3)))
            {
            }
            else
            {
                break;
            }
            var _S10 : f32 = max(m_1, _Texture_read_0(sh_0, vec2<u32>(clamp(c_0 + vec2<i32>(x_1, y_0), vec2<i32>(i32(0)), vec2<i32>(i32(63))))).x);
            var _S11 : i32 = x_1 + i32(1);
            m_1 = _S10;
            x_1 = _S11;
        }
        y_0 = y_0 + i32(1);
    }
    if((m_1 < 0.070000000298023224f))
    {
        return o_0;
    }
    var _S12 : vec2<f32> = u_0.grid_cur_0.xz + (vec2<f32>(c_0) + vec2<f32>(f32((vid_0 & (u32(1)))), f32((((vid_0 >> (u32(1)))) & (u32(1))))) * vec2<f32>(2.0f)) * vec2<f32>(u_0.grid_cur_0.w);
    var w_0 : vec3<f32>;
    w_0.x = _S12.x;
    w_0.z = _S12.y;
    w_0[i32(1)] = height_fast_0(hm_0, w_0.xz);
    o_0.a_0 = sun_visible_0(hz_0, w_0);
    var _S13 : vec3<f32> = w_0 - f_0.eye_0.xyz;
    o_0.ray_0 = _S13;
    var _S14 : f32 = dot(_S13, f_0.fwd_0.xyz);
    o_0.z_0 = _S14;
    if((_S14 < 0.30000001192092896f))
    {
        o_0.pos_1 = vec4<f32>(0.0f, 0.0f, -1.0f, 0.0f);
        return o_0;
    }
    o_0.pos_1 = x2A_0(mat4x4<f32>(f_0.view_proj_0.data_0[i32(0)][i32(0)], f_0.view_proj_0.data_0[i32(0)][i32(1)], f_0.view_proj_0.data_0[i32(0)][i32(2)], f_0.view_proj_0.data_0[i32(0)][i32(3)], f_0.view_proj_0.data_0[i32(1)][i32(0)], f_0.view_proj_0.data_0[i32(1)][i32(1)], f_0.view_proj_0.data_0[i32(1)][i32(2)], f_0.view_proj_0.data_0[i32(1)][i32(3)], f_0.view_proj_0.data_0[i32(2)][i32(0)], f_0.view_proj_0.data_0[i32(2)][i32(1)], f_0.view_proj_0.data_0[i32(2)][i32(2)], f_0.view_proj_0.data_0[i32(2)][i32(3)], f_0.view_proj_0.data_0[i32(3)][i32(0)], f_0.view_proj_0.data_0[i32(3)][i32(1)], f_0.view_proj_0.data_0[i32(3)][i32(2)], f_0.view_proj_0.data_0[i32(3)][i32(3)]), vec4<f32>(w_0, 1.0f));
    return o_0;
}

