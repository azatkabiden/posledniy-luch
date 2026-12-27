@binding(60) @group(0) var<uniform> grid_size_0 : vec4<u32>;
@binding(16) @group(0) var in_v_0 : texture_3d<f32>;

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
@binding(17) @group(0) var out_v_0 : texture_storage_3d<rgba16float, write>;

fn _Texture_get_depth_0( this_0 : texture_3d<f32>) -> u32
{
    var w_0 : u32;
    var h_0 : u32;
    var d_0 : u32;
    {var dim = textureDimensions((this_0));((w_0)) = dim.x;((h_0)) = dim.y;((d_0)) = dim.z;};
    return d_0;
}

fn _Texture_read_0( this_1 : texture_3d<f32>,  p_0 : vec3<u32>) -> vec4<f32>
{
    var _S1 : vec4<i32> = vec4<i32>(vec3<i32>(p_0), i32(0));
    return (textureLoad((this_1), ((_S1)).xyz, ((_S1)).w));
}

@compute
@workgroup_size(8, 8, 1)
fn vol_integrate(@builtin(global_invocation_id) thread_id_0 : vec3<u32>)
{
    if((any(((thread_id_0 >= (grid_size_0.xyz))))))
    {
        return;
    }
    var id_0 : vec2<u32> = thread_id_0.xy;
    var _S2 : u32 = _Texture_get_depth_0(in_v_0);
    var _S3 : vec3<f32> = vec3<f32>(0.0f);
    var q_0 : vec2<f32> = (vec2<f32>(id_0) + vec2<f32>(0.5f)) / s_0.vol_size_0.xy * vec2<f32>(2.0f) - vec2<f32>(1.0f);
    var _S4 : f32 = length(vec3<f32>(q_0.x * f_0.right_0.w, q_0.y * f_0.up_0.w, 1.0f));
    var za_0 : f32 = s_0.volume_0.x;
    var k_0 : u32 = u32(0);
    var tr_0 : f32 = 1.0f;
    var acc_0 : vec3<f32> = _S3;
    loop
    {
        if((k_0 < _S2))
        {
        }
        else
        {
            break;
        }
        var _S5 : u32 = k_0 + u32(1);
        var zb_0 : f32 = s_0.volume_0.x * exp(f32(_S5) / f32(_S2) * s_0.volume_0.z);
        var _S6 : f32;
        if(k_0 == u32(0))
        {
            _S6 = 0.0f;
        }
        else
        {
            _S6 = za_0;
        }
        var ds_0 : f32 = (zb_0 - _S6) * _S4;
        var _S7 : vec3<u32> = vec3<u32>(id_0, k_0);
        var v_0 : vec4<f32> = _Texture_read_0(in_v_0, _S7);
        var _S8 : f32 = v_0.w;
        var a_0 : f32 = exp(- _S8 * ds_0);
        var _S9 : vec3<f32> = v_0.xyz * vec3<f32>(tr_0);
        var _S10 : f32;
        if((_S8 > 9.9999997473787516e-06f))
        {
            _S10 = (1.0f - a_0) / _S8;
        }
        else
        {
            _S10 = ds_0;
        }
        var acc_1 : vec3<f32> = acc_0 + _S9 * vec3<f32>(_S10);
        var tr_1 : f32 = tr_0 * a_0;
        textureStore((out_v_0), (_S7), (vec4<f32>(acc_1, tr_1)));
        za_0 = zb_0;
        k_0 = _S5;
        tr_0 = tr_1;
        acc_0 = acc_1;
    }
    return;
}

