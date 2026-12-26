struct UiInst_std430_0
{
    @align(16) rect_0 : vec4<f32>,
    @align(16) a_0 : vec4<f32>,
    @align(16) c0_0 : u32,
    @align(4) c1_0 : u32,
    @align(8) kind_0 : u32,
    @align(4) extra_0 : f32,
};

@binding(64) @group(0) var<storage, read> inst_0 : array<UiInst_std430_0>;

@binding(80) @group(0) var atlas_0 : texture_2d<f32>;

fn u8x4_0( w_0 : u32) -> vec4<u32>
{
    return vec4<u32>((w_0 & (u32(255))), (((w_0 >> (u32(8)))) & (u32(255))), (((w_0 >> (u32(16)))) & (u32(255))), (w_0 >> (u32(24))));
}

fn _Texture_read_0( this_0 : texture_2d<f32>,  p_0 : vec2<u32>) -> vec4<f32>
{
    var _S1 : vec3<i32> = vec3<i32>(vec2<i32>(p_0), i32(0));
    return (textureLoad((this_0), ((_S1)).xy, ((_S1)).z));
}

fn ui_box_0( p_1 : vec2<f32>,  half_size_0 : vec2<f32>,  r_0 : f32) -> f32
{
    var q_0 : vec2<f32> = abs(p_1) - half_size_0 + vec2<f32>(r_0);
    return length(max(q_0, vec2<f32>(0.0f))) + min(max(q_0.x, q_0.y), 0.0f) - r_0;
}

fn smooth_step_0( a_1 : f32,  b_0 : f32,  x_0 : f32) -> f32
{
    var t_0 : f32 = saturate((x_0 - a_1) / (b_0 - a_1));
    return t_0 * t_0 * (3.0f - 2.0f * t_0);
}

fn ign_0( px_0 : vec2<f32>,  frame_0 : f32) -> f32
{
    return fract(52.982917785644531f * fract(dot(px_0 + vec2<f32>((5.5882377624511719f * ((((frame_0)) % ((64.0f)))))), vec2<f32>(0.067110560834407806f, 0.0058371499180793762f))));
}

fn ui_shape_0( s_0 : ptr<function, UiInst_std430_0>,  p_2 : vec2<f32>,  pos_0 : vec2<f32>,  atlas_1 : texture_2d<f32>) -> vec4<f32>
{
    var _S2 : vec4<f32> = vec4<f32>(255.0f);
    var c0_1 : vec4<f32> = vec4<f32>(u8x4_0((*s_0).c0_0)) / _S2;
    var c1_1 : vec4<f32> = vec4<f32>(u8x4_0((*s_0).c1_0)) / _S2;
    var c_0 : vec4<f32> = c0_1;
    var _S3 : u32 = (*s_0).kind_0;
    if(((*s_0).kind_0) == u32(0))
    {
        c_0[i32(3)] = c_0[i32(3)] * _Texture_read_0(atlas_1, vec2<u32>((*s_0).a_0.xy + p_2)).x;
    }
    else
    {
        if(_S3 == u32(1))
        {
            var _S4 : vec4<f32> = (*s_0).rect_0;
            var h_0 : vec2<f32> = (*s_0).rect_0.zw * vec2<f32>(0.5f);
            var _S5 : vec4<f32> = (*s_0).a_0;
            var d_0 : f32 = ui_box_0(p_2 - h_0, h_0 - vec2<f32>((*s_0).a_0.z), (*s_0).a_0.x);
            var _S6 : f32 = (*s_0).a_0.w;
            var d_1 : f32;
            if((_S6 > 0.0f))
            {
                var _S7 : f32 = _S6 * 0.5f;
                d_1 = abs(d_0 + _S7) - _S7;
            }
            else
            {
                d_1 = d_0;
            }
            c_0 = mix(c0_1, c1_1, vec4<f32>(saturate(p_2.y / _S4.w)));
            var _S8 : f32 = _S5.y;
            if((_S8 > 0.0f))
            {
                d_1 = smooth_step_0(_S8, - _S8, d_1);
            }
            else
            {
                d_1 = saturate(0.5f - d_1);
            }
            c_0[i32(3)] = c_0[i32(3)] * d_1;
            var _S9 : vec3<f32> = c_0.xyz + vec3<f32>(((ign_0(pos_0, 0.0f) - 0.5f) / 255.0f));
            c_0.x = _S9.x;
            c_0.y = _S9.y;
            c_0.z = _S9.z;
        }
        else
        {
            var _S10 : vec2<f32> = (*s_0).a_0.xy;
            var e_0 : vec2<f32> = (*s_0).a_0.zw - _S10;
            var w_1 : vec2<f32> = p_2 + (*s_0).rect_0.xy - _S10;
            c_0[i32(3)] = c_0[i32(3)] * saturate(0.5f - (length(w_1 - e_0 * vec2<f32>(saturate(dot(w_1, e_0) / max(dot(e_0, e_0), 9.99999997475242708e-07f)))) - (*s_0).extra_0 * 0.5f));
        }
    }
    return c_0;
}

struct pixelOutput_0
{
    @location(0) output_0 : vec4<f32>,
};

struct pixelInput_0
{
    @location(0) p_3 : vec2<f32>,
    @interpolate(flat) @location(1) id_0 : u32,
};

@fragment
fn ui_shape_fs( _S11 : pixelInput_0, @builtin(position) pos_1 : vec4<f32>) -> pixelOutput_0
{
    var _S12 : UiInst_std430_0 = inst_0[_S11.id_0];
    var _S13 : vec4<f32> = ui_shape_0(&(_S12), _S11.p_3, pos_1.xy, atlas_0);
    var _S14 : f32 = _S13.w;
    var _S15 : pixelOutput_0 = pixelOutput_0( vec4<f32>(_S13.xyz * vec3<f32>(_S14), _S14) );
    return _S15;
}

