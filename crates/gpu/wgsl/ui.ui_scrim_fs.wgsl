@binding(112) @group(0) var fetch0_0 : texture_2d<f32>;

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

fn ui_box_0( p_0 : vec2<f32>,  half_size_0 : vec2<f32>,  r_0 : f32) -> f32
{
    var q_0 : vec2<f32> = abs(p_0) - half_size_0 + vec2<f32>(r_0);
    return length(max(q_0, vec2<f32>(0.0f))) + min(max(q_0.x, q_0.y), 0.0f) - r_0;
}

fn smooth_step_0( a_1 : f32,  b_0 : f32,  x_0 : f32) -> f32
{
    var t_0 : f32 = saturate((x_0 - a_1) / (b_0 - a_1));
    return t_0 * t_0 * (3.0f - 2.0f * t_0);
}

fn u8x4_0( w_0 : u32) -> vec4<u32>
{
    return vec4<u32>((w_0 & (u32(255))), (((w_0 >> (u32(8)))) & (u32(255))), (((w_0 >> (u32(16)))) & (u32(255))), (w_0 >> (u32(24))));
}

fn ui_dim_0( bg_0 : vec3<f32>,  c_0 : vec4<f32>,  tint_0 : f32) -> vec3<f32>
{
    var lin_0 : vec3<f32> = pow(bg_0, vec3<f32>(2.2000000476837158f));
    var l_0 : f32 = dot(lin_0, vec3<f32>(0.2125999927520752f, 0.71520000696182251f, 0.072200000286102295f)) + 9.9999997473787516e-06f;
    var _S1 : f32 = c_0.w;
    var _S2 : vec3<f32> = c_0.xyz;
    return mix(pow(lin_0 * vec3<f32>((_S1 * (1.0f - exp(- l_0 / _S1)) / l_0)), vec3<f32>(0.45454543828964233f)), mix(_S2, _S2 * vec3<f32>(1.4199999570846558f, 1.2799999713897705f, 0.80000001192092896f), vec3<f32>(smooth_step_0(0.25f, 0.89999997615814209f, l_0))), vec3<f32>(tint_0));
}

fn ign_0( px_0 : vec2<f32>,  frame_0 : f32) -> f32
{
    return fract(52.982917785644531f * fract(dot(px_0 + vec2<f32>((5.5882377624511719f * ((((frame_0)) % ((64.0f)))))), vec2<f32>(0.067110560834407806f, 0.0058371499180793762f))));
}

fn ui_scrim_0( s_0 : ptr<function, UiInst_std430_0>,  p_1 : vec2<f32>,  pos_0 : vec2<f32>,  bg_1 : vec3<f32>) -> vec3<f32>
{
    var m_0 : f32;
    if(((*s_0).kind_0) == u32(2))
    {
        var h_0 : vec2<f32> = (*s_0).rect_0.zw * vec2<f32>(0.5f);
        var m_1 : f32 = saturate(ui_box_0(p_1 - h_0, h_0 - vec2<f32>((*s_0).a_0.z), (*s_0).a_0.x) / max((*s_0).a_0.y, 0.0010000000474974513f));
        m_0 = (exp(-3.2000000476837158f * m_1 * m_1) - 0.040800001472234726f) / 0.95920002460479736f * (*s_0).a_0.w;
    }
    else
    {
        m_0 = smooth_step_0(0.0f, 1.0f, 1.0f - saturate((p_1.x - (*s_0).a_0.x) / (*s_0).a_0.y)) * (*s_0).a_0.w;
    }
    return mix(bg_1, ui_dim_0(bg_1, vec4<f32>(u8x4_0((*s_0).c0_0)) / vec4<f32>(255.0f), (*s_0).extra_0), vec3<f32>(m_0)) + vec3<f32>(((ign_0(pos_0, 0.0f) - 0.5f) / 255.0f * m_0));
}

struct pixelOutput_0
{
    @location(0) output_0 : vec4<f32>,
};

struct pixelInput_0
{
    @location(0) p_2 : vec2<f32>,
    @interpolate(flat) @location(1) id_0 : u32,
};

@fragment
fn ui_scrim_fs( _S3 : pixelInput_0, @builtin(position) pos_1 : vec4<f32>) -> pixelOutput_0
{
    var _S4 : vec2<f32> = pos_1.xy;
    var _S5 : vec3<i32> = vec3<i32>(vec2<i32>(_S4), i32(0));
    var dst_0 : vec4<f32> = (textureLoad((fetch0_0), ((_S5)).xy, ((_S5)).z));
    var _S6 : UiInst_std430_0 = inst_0[_S3.id_0];
    var _S7 : vec3<f32> = ui_scrim_0(&(_S6), _S3.p_2, _S4, dst_0.xyz);
    var _S8 : pixelOutput_0 = pixelOutput_0( vec4<f32>(_S7, 1.0f) );
    return _S8;
}

