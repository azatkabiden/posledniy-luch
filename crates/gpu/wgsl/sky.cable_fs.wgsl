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

@binding(65) @group(0) var<uniform> f_0 : Frame_std140_0;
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

@binding(66) @group(0) var<uniform> s_0 : Scene_std140_0;
fn smooth_step_0( a_0 : f32,  b_0 : f32,  x_0 : f32) -> f32
{
    var t_0 : f32 = saturate((x_0 - a_0) / (b_0 - a_0));
    return t_0 * t_0 * (3.0f - 2.0f * t_0);
}

struct CO_0
{
    @location(0) color_1 : vec4<f32>,
    @location(1) motion_0 : vec2<f32>,
};

struct pixelInput_0
{
    @location(0) w_0 : vec3<f32>,
    @location(1) side_0 : f32,
    @location(2) alpha_0 : f32,
    @location(3) shade_0 : f32,
    @location(4) cur_0 : vec4<f32>,
    @location(5) prev_0 : vec4<f32>,
};

fn sky_irr_0( _S1 : vec3<f32>) -> vec3<f32>
{
    var _S2 : f32 = _S1.y;
    var _S3 : f32 = _S1.z;
    var _S4 : f32 = _S1.x;
    return max(s_0.sh_0[i32(0)].xyz + s_0.sh_0[i32(1)].xyz * vec3<f32>(_S2) + s_0.sh_0[i32(2)].xyz * vec3<f32>(_S3) + s_0.sh_0[i32(3)].xyz * vec3<f32>(_S4) + s_0.sh_0[i32(4)].xyz * vec3<f32>((_S4 * _S2)) + s_0.sh_0[i32(5)].xyz * vec3<f32>((_S2 * _S3)) + s_0.sh_0[i32(6)].xyz * vec3<f32>((3.0f * _S3 * _S3 - 1.0f)) + s_0.sh_0[i32(7)].xyz * vec3<f32>((_S4 * _S3)) + s_0.sh_0[i32(8)].xyz * vec3<f32>((_S4 * _S4 - _S2 * _S2)), vec3<f32>(0.0f));
}

fn lamps_volume_0( _S5 : vec3<f32>) -> vec3<f32>
{
    var _S6 : vec3<f32> = vec3<f32>(0.0f);
    var _S7 : i32 = i32(f_0.wind_0.w);
    var i_0 : i32 = i32(0);
    var c_0 : vec3<f32> = _S6;
    loop
    {
        if((i_0 < _S7))
        {
        }
        else
        {
            break;
        }
        var d_0 : vec3<f32> = f_0.near_lamps_0.data_2[i_0].pos_0.xyz - _S5;
        var c_1 : vec3<f32> = c_0 + f_0.near_lamps_0.data_2[i_0].color_0.xyz * vec3<f32>(f_0.near_lamps_0.data_2[i_0].pos_0.w) / vec3<f32>((dot(d_0, d_0) + 0.25f));
        i_0 = i_0 + i32(1);
        c_0 = c_1;
    }
    return c_0;
}

fn fog_color_0( _S8 : vec3<f32>) -> vec3<f32>
{
    var _S9 : f32 = max(dot(_S8, f_0.sun_dir_0.xyz), 0.0f);
    return mix(f_0.fog_0.xyz, f_0.fog_sun_0.xyz, vec3<f32>((_S9 * _S9 * _S9 * _S9 * mix(_S9, 1.0f, smooth_step_0(0.44999998807907104f, 0.89999997615814209f, f_0.misc_0.x)))));
}

fn fog_amount_0( _S10 : vec3<f32>,  _S11 : f32) -> f32
{
    var _S12 : f32 = max(_S10.y * _S11 * 0.002099999925121665f, -1.8999999761581421f);
    var g_0 : f32;
    if(((abs(_S12)) > 0.0010000000474974513f))
    {
        g_0 = (1.0f - exp(- _S12)) / _S12;
    }
    else
    {
        g_0 = 1.0f - 0.5f * _S12;
    }
    return 1.0f - exp(- f_0.fog_0.w * _S11 * g_0);
}

fn apply_fog_0( _S13 : vec3<f32>,  _S14 : vec3<f32>,  _S15 : f32) -> vec3<f32>
{
    return mix(_S13, fog_color_0(_S14), vec3<f32>(fog_amount_0(_S14, _S15)));
}

fn motion_px_0( _S16 : vec4<f32>,  _S17 : vec4<f32>) -> vec2<f32>
{
    return (_S17.xy / vec2<f32>(_S17.w) - _S16.xy / vec2<f32>(_S16.w)) * vec2<f32>(0.5f, -0.5f) * f_0.viewport_0.xy;
}

@fragment
fn cable_fs( _S18 : pixelInput_0, @builtin(position) pos_1 : vec4<f32>) -> CO_0
{
    var ev_0 : vec3<f32> = _S18.w_0 - f_0.eye_0.xyz;
    var t_1 : f32 = length(ev_0);
    var o_0 : CO_0;
    o_0.color_1 = vec4<f32>(apply_fog_0(vec3<f32>(0.035000000149011612f, 0.029999999329447746f, 0.032000001519918442f) * (sky_irr_0(vec3<f32>(0.0f, 1.0f, 0.0f)) * vec3<f32>(_S18.shade_0) * vec3<f32>(2.0f) + f_0.sun_color_0.xyz * vec3<f32>(0.11999999731779099f)) + vec3<f32>(0.029999999329447746f, 0.02500000037252903f, 0.02199999988079071f) * lamps_volume_0(_S18.w_0) * vec3<f32>(0.30000001192092896f), ev_0 / vec3<f32>(t_1), t_1), _S18.alpha_0);
    o_0.motion_0 = motion_px_0(_S18.cur_0, _S18.prev_0);
    return o_0;
}

