@binding(60) @group(0) var<uniform> grid_size_0 : vec4<u32>;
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
@binding(16) @group(0) var hm_0 : texture_2d<f32>;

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
@binding(6) @group(0) var<storage, read> cur_0 : array<u32>;

@binding(19) @group(0) var o_0 : texture_storage_2d<rgba16float, write>;

fn _Texture_read_0( this_0 : texture_2d<f32>,  p_0 : vec2<u32>) -> vec4<f32>
{
    var _S1 : vec3<i32> = vec3<i32>(vec2<i32>(p_0), i32(0));
    return (textureLoad((this_0), ((_S1)).xy, ((_S1)).z));
}

fn hu_0( x_0 : u32) -> u32
{
    var _S2 : u32 = ((x_0 ^ (((x_0 >> (u32(16))))))) * u32(2146121005);
    var _S3 : u32 = ((_S2 ^ (((_S2 >> (u32(15))))))) * u32(2221713035);
    return (_S3 ^ (((_S3 >> (u32(16))))));
}

fn hash21_0( p_1 : vec2<f32>) -> f32
{
    var _S4 : vec2<i32> = vec2<i32>(floor(p_1));
    return f32(hu_0(((u32(_S4.x) * u32(1597334673)) ^ ((hu_0(u32(_S4.y) * u32(3812015801) + u32(77))))))) * 2.32830643653869629e-10f;
}

fn smooth_step_0( a_0 : f32,  b_0 : f32,  x_1 : f32) -> f32
{
    var t_0 : f32 = saturate((x_1 - a_0) / (b_0 - a_0));
    return t_0 * t_0 * (3.0f - 2.0f * t_0);
}

fn height_fast_0( _S5 : texture_2d<f32>,  _S6 : vec2<f32>) -> f32
{
    var q_0 : vec2<f32> = (_S6 - u_0.hmap_0.xy) * vec2<f32>(u_0.hmap_0.z);
    var fl_0 : vec2<f32> = floor(q_0);
    var t_1 : vec2<f32> = q_0 - fl_0;
    var _S7 : vec2<i32> = vec2<i32>(fl_0);
    var hi_0 : vec2<i32> = u_0.hsize_0.xy - vec2<i32>(i32(1));
    var _S8 : vec2<i32> = vec2<i32>(i32(0));
    var _S9 : f32 = t_1.x;
    return mix(mix(_Texture_read_0(_S5, vec2<u32>(clamp(_S7, _S8, hi_0))).x, _Texture_read_0(_S5, vec2<u32>(clamp(_S7 + vec2<i32>(i32(1), i32(0)), _S8, hi_0))).x, _S9), mix(_Texture_read_0(_S5, vec2<u32>(clamp(_S7 + vec2<i32>(i32(0), i32(1)), _S8, hi_0))).x, _Texture_read_0(_S5, vec2<u32>(clamp(_S7 + vec2<i32>(i32(1), i32(1)), _S8, hi_0))).x, _S9), t_1.y);
}

fn grid_read_0( _S10 : vec3<f32>) -> f32
{
    var _S11 : vec3<i32> = vec3<i32>(floor(_S10));
    var _S12 : vec3<f32> = _S10 - vec3<f32>(_S11);
    var _S13 : bool;
    if((any(((_S11 < vec3<i32>(i32(0)))))))
    {
        _S13 = true;
    }
    else
    {
        _S13 = (any(((_S11 >= (vec3<i32>(i32(64), i32(20), i32(64)) - vec3<i32>(i32(1)))))));
    }
    if(_S13)
    {
        return 0.0f;
    }
    var k_0 : i32 = i32(0);
    var r_0 : f32 = 0.0f;
    loop
    {
        if((k_0 < i32(8)))
        {
        }
        else
        {
            break;
        }
        var c_0 : vec3<i32> = vec3<i32>((k_0 & (i32(1))), (((k_0 >> (u32(1)))) & (i32(1))), (k_0 >> (u32(2))));
        var j_0 : vec3<i32> = _S11 + c_0;
        var w_0 : vec3<f32> = mix(vec3<f32>(1.0f) - _S12, _S12, vec3<f32>(c_0));
        var r_1 : f32 = r_0 + w_0.x * w_0.y * w_0.z * f32(cur_0[(j_0.y * i32(64) + j_0.z) * i32(64) + j_0.x]);
        k_0 = k_0 + i32(1);
        r_0 = r_1;
    }
    return r_0 * 0.000244140625f;
}

@compute
@workgroup_size(8, 8, 1)
fn fx_shade(@builtin(global_invocation_id) thread_id_0 : vec3<u32>)
{
    if((any(((thread_id_0 >= (grid_size_0.xyz))))))
    {
        return;
    }
    var id_0 : vec2<u32> = thread_id_0.xy;
    var _S14 : vec2<f32> = vec2<f32>(id_0);
    var _S15 : vec2<f32> = vec2<f32>(0.5f);
    var _S16 : vec2<f32> = u_0.grid_cur_0.xz + (_S14 + _S15) * vec2<f32>(u_0.grid_cur_0.w);
    var p_2 : vec3<f32>;
    p_2.x = _S16.x;
    p_2.z = _S16.y;
    p_2[i32(1)] = height_fast_0(hm_0, p_2.xz) + 0.05000000074505806f;
    var _S17 : vec3<f32> = (p_2 - u_0.grid_cur_0.xyz) / vec3<f32>(u_0.grid_cur_0.w) - vec3<f32>(0.5f);
    var _S18 : vec3<f32> = f_0.sun_dir_0.xyz;
    var _S19 : f32 = 0.40000000596046448f + 0.5f * hash21_0(_S14);
    var s_0 : f32;
    if(((f_0.sun_color_0.x) > 0.0099999997764825821f))
    {
        var i_0 : i32 = i32(0);
        var t_2 : f32 = _S19;
        var dt_0 : f32 = 0.80000001192092896f;
        s_0 = 0.0f;
        loop
        {
            if((i_0 < i32(12)))
            {
            }
            else
            {
                break;
            }
            var x_2 : vec3<f32> = _S17 + _S18 * vec3<f32>(t_2);
            var _S20 : bool;
            if(((x_2.y) > 20.0f))
            {
                _S20 = true;
            }
            else
            {
                _S20 = (any((((x_2.xz) < vec2<f32>(0.0f)))));
            }
            var _S21 : bool;
            if(_S20)
            {
                _S21 = true;
            }
            else
            {
                _S21 = (any((((x_2.xz) > vec2<f32>(64.0f, 64.0f)))));
            }
            if(_S21)
            {
                break;
            }
            var s_1 : f32 = s_0 + grid_read_0(x_2) * dt_0;
            var t_3 : f32 = t_2 + dt_0;
            var dt_1 : f32 = dt_0 * 1.1599999666213989f;
            i_0 = i_0 + i32(1);
            t_2 = t_3;
            dt_0 = dt_1;
            s_0 = s_1;
        }
    }
    else
    {
        s_0 = 0.0f;
    }
    var e_0 : vec2<f32> = abs(_S14 / vec2<f32>(63.0f) - _S15);
    textureStore((o_0), (id_0), (vec4<f32>(((1.0f - exp(- s_0 * 0.55000001192092896f)) * (1.0f - smooth_step_0(0.40000000596046448f, 0.49000000953674316f, max(e_0.x, e_0.y)))))));
    return;
}

