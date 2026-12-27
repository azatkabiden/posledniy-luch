@binding(2) @group(0) var<storage, read> src_0 : array<vec4<f32>>;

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
struct FireV_0
{
    @builtin(position) pos_1 : vec4<f32>,
    @location(0) uv_0 : vec2<f32>,
    @location(1) nuv_0 : vec2<f32>,
    @location(2) z_0 : f32,
    @location(3) c_0 : vec4<f32>,
    @location(4) kind_0 : f32,
};

fn FireV_x24init_0( pos_2 : vec4<f32>,  uv_1 : vec2<f32>,  nuv_1 : vec2<f32>,  z_1 : f32,  c_1 : vec4<f32>,  kind_1 : f32) -> FireV_0
{
    var _S1 : FireV_0;
    _S1.pos_1 = pos_2;
    _S1.uv_0 = uv_1;
    _S1.nuv_0 = nuv_1;
    _S1.z_0 = z_1;
    _S1.c_0 = c_1;
    _S1.kind_0 = kind_1;
    return _S1;
}

fn hu_0( x_0 : u32) -> u32
{
    var _S2 : u32 = ((x_0 ^ (((x_0 >> (u32(16))))))) * u32(2146121005);
    var _S3 : u32 = ((_S2 ^ (((_S2 >> (u32(15))))))) * u32(2221713035);
    return (_S3 ^ (((_S3 >> (u32(16))))));
}

fn rnd4_0( i_0 : u32,  salt_0 : u32) -> vec4<f32>
{
    var a_0 : u32 = hu_0(i_0 * u32(1597334673) + salt_0 * u32(3812015801) + u32(77));
    var b_0 : u32 = hu_0(a_0 + u32(11));
    var c_2 : u32 = hu_0(b_0 + u32(11));
    return vec4<f32>(f32(a_0), f32(b_0), f32(c_2), f32(hu_0(c_2 + u32(11)))) * vec4<f32>(2.32830643653869629e-10f);
}

fn corner_0( vid_0 : u32) -> vec2<f32>
{
    return vec2<f32>(f32((vid_0 & (u32(1)))), f32((((vid_0 >> (u32(1)))) & (u32(1))))) * vec2<f32>(2.0f) - vec2<f32>(1.0f);
}

fn x2A_0( m_0 : mat4x4<f32>,  v_0 : vec4<f32>) -> vec4<f32>
{
    return (((m_0) * (v_0)));
}

@vertex
fn fire_vs(@builtin(vertex_index) vid_1 : u32) -> FireV_0
{
    var _S4 : vec4<f32> = vec4<f32>(0.0f);
    var _S5 : vec2<f32> = vec2<f32>(0.0f);
    var o_0 : FireV_0 = FireV_x24init_0(_S4, _S5, _S5, 0.0f, _S4, 0.0f);
    o_0.pos_1 = vec4<f32>(0.0f, 0.0f, -1.0f, 0.0f);
    var i_1 : u32 = (vid_1 >> (u32(2)));
    var ch_0 : u32 = i_1 / u32(10);
    var k_0 : u32 = i_1 % u32(10);
    var b_1 : vec3<f32> = src_0[ch_0].xyz;
    var time_0 : f32 = u_0.wind_0.w;
    var r_0 : vec4<f32> = rnd4_0(k_0, u32(3) + ch_0);
    var q_0 : vec2<f32> = corner_0(vid_1);
    var rt_0 : vec3<f32> = normalize(cross(f_0.fwd_0.xyz, vec3<f32>(0.0f, 1.0f, 0.0f)));
    var fl_0 : f32 = 0.85000002384185791f + 0.15000000596046448f * sin(time_0 * 9.3000001907348633f + f32(ch_0) * 2.0f) * sin(time_0 * 5.6999998092651367f) + 0.10000000149011612f * sin(time_0 * 23.0f);
    var S_0 : f32 = abs(src_0[ch_0].w);
    var _S6 : bool;
    if(((src_0[ch_0].w) < 0.0f))
    {
        _S6 = (k_0 > u32(0));
    }
    else
    {
        _S6 = false;
    }
    if(_S6)
    {
        return o_0;
    }
    if(k_0 == u32(0))
    {
        var S_1 : f32;
        var fl_1 : f32;
        if(((src_0[ch_0].w) < 0.0f))
        {
            var _S7 : f32 = S_0 * 2.2000000476837158f;
            S_1 = 0.55000001192092896f + 0.5f * (1.0f - S_0);
            fl_1 = _S7;
        }
        else
        {
            S_1 = S_0;
            fl_1 = fl_0;
        }
        var c_3 : vec3<f32> = b_1 + vec3<f32>(0.0f, 0.44999998807907104f * S_1, 0.0f);
        o_0.pos_1 = x2A_0(mat4x4<f32>(f_0.view_proj_0.data_0[i32(0)][i32(0)], f_0.view_proj_0.data_0[i32(0)][i32(1)], f_0.view_proj_0.data_0[i32(0)][i32(2)], f_0.view_proj_0.data_0[i32(0)][i32(3)], f_0.view_proj_0.data_0[i32(1)][i32(0)], f_0.view_proj_0.data_0[i32(1)][i32(1)], f_0.view_proj_0.data_0[i32(1)][i32(2)], f_0.view_proj_0.data_0[i32(1)][i32(3)], f_0.view_proj_0.data_0[i32(2)][i32(0)], f_0.view_proj_0.data_0[i32(2)][i32(1)], f_0.view_proj_0.data_0[i32(2)][i32(2)], f_0.view_proj_0.data_0[i32(2)][i32(3)], f_0.view_proj_0.data_0[i32(3)][i32(0)], f_0.view_proj_0.data_0[i32(3)][i32(1)], f_0.view_proj_0.data_0[i32(3)][i32(2)], f_0.view_proj_0.data_0[i32(3)][i32(3)]), vec4<f32>(c_3 + (rt_0 * vec3<f32>(q_0.x) + f_0.up_0.xyz * vec3<f32>(q_0.y)) * vec3<f32>(2.5999999046325684f) * vec3<f32>(S_1), 1.0f));
        o_0.uv_0 = q_0;
        var _S8 : f32 = dot(c_3 - f_0.eye_0.xyz, f_0.fwd_0.xyz);
        o_0.z_0 = _S8;
        o_0.c_0 = vec4<f32>(vec3<f32>(1.0f, 0.40000000596046448f, 0.10999999940395355f) * vec3<f32>(0.34000000357627869f) * vec3<f32>(fl_1), 0.0f);
        o_0.kind_0 = 0.0f;
        if((_S8 < 0.40000000596046448f))
        {
            o_0.pos_1 = vec4<f32>(0.0f, 0.0f, -1.0f, 0.0f);
        }
        return o_0;
    }
    var an_0 : f32 = f32(k_0) * 2.3989999294281006f;
    var ra_0 : f32 = 0.23999999463558197f * sqrt(f32(k_0 - u32(1)) / 9.0f);
    var _S9 : f32 = r_0.y;
    var _S10 : f32 = r_0.z;
    var ra_1 : f32 = ra_0 * S_0;
    var lean_0 : vec2<f32> = u_0.wind_0.xz * vec2<f32>(0.035000000149011612f);
    var h01_0 : f32 = q_0.y * 0.5f + 0.5f;
    var _S11 : f32 = q_0.x;
    var _S12 : f32 = h01_0 * (mix(0.60000002384185791f, 1.2000000476837158f, r_0.x) * (1.0f - ra_0 * 1.8999999761581421f) * (0.89999997615814209f + 0.15999999642372131f * sin(time_0 * (4.0f + 5.0f * _S9) + _S10 * 6.0f)) * S_0);
    var w_0 : vec3<f32> = b_1 + vec3<f32>(cos(an_0) * ra_1, 0.019999999552965164f, sin(an_0) * ra_1) + rt_0 * vec3<f32>(_S11) * vec3<f32>((mix(0.20000000298023224f, 0.33000001311302185f, _S9) * S_0)) + vec3<f32>(lean_0.x * h01_0 * h01_0, _S12, lean_0.y * h01_0 * h01_0);
    o_0.pos_1 = x2A_0(mat4x4<f32>(f_0.view_proj_0.data_0[i32(0)][i32(0)], f_0.view_proj_0.data_0[i32(0)][i32(1)], f_0.view_proj_0.data_0[i32(0)][i32(2)], f_0.view_proj_0.data_0[i32(0)][i32(3)], f_0.view_proj_0.data_0[i32(1)][i32(0)], f_0.view_proj_0.data_0[i32(1)][i32(1)], f_0.view_proj_0.data_0[i32(1)][i32(2)], f_0.view_proj_0.data_0[i32(1)][i32(3)], f_0.view_proj_0.data_0[i32(2)][i32(0)], f_0.view_proj_0.data_0[i32(2)][i32(1)], f_0.view_proj_0.data_0[i32(2)][i32(2)], f_0.view_proj_0.data_0[i32(2)][i32(3)], f_0.view_proj_0.data_0[i32(3)][i32(0)], f_0.view_proj_0.data_0[i32(3)][i32(1)], f_0.view_proj_0.data_0[i32(3)][i32(2)], f_0.view_proj_0.data_0[i32(3)][i32(3)]), vec4<f32>(w_0, 1.0f));
    var _S13 : f32 = dot(w_0 - f_0.eye_0.xyz, f_0.fwd_0.xyz);
    o_0.z_0 = _S13;
    if((_S13 < 0.30000001192092896f))
    {
        o_0.pos_1 = vec4<f32>(0.0f, 0.0f, -1.0f, 0.0f);
    }
    o_0.uv_0 = vec2<f32>(_S11, h01_0);
    var _S14 : f32 = r_0.w;
    o_0.nuv_0 = vec2<f32>(_S11 * 0.10999999940395355f + _S10 * 4.0f, _S12 * 0.20000000298023224f - time_0 * (0.41999998688697815f + 0.15999999642372131f * _S14) + _S14);
    o_0.c_0 = vec4<f32>(vec3<f32>(fl_0), 1.0f);
    o_0.kind_0 = 1.0f;
    return o_0;
}

