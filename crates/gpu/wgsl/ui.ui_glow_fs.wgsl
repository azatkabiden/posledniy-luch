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

fn u8x4_0( w_0 : u32) -> vec4<u32>
{
    return vec4<u32>((w_0 & (u32(255))), (((w_0 >> (u32(8)))) & (u32(255))), (((w_0 >> (u32(16)))) & (u32(255))), (w_0 >> (u32(24))));
}

fn ign_0( px_0 : vec2<f32>,  frame_0 : f32) -> f32
{
    return fract(52.982917785644531f * fract(dot(px_0 + vec2<f32>((5.5882377624511719f * ((((frame_0)) % ((64.0f)))))), vec2<f32>(0.067110560834407806f, 0.0058371499180793762f))));
}

fn ui_glow_0( s_0 : ptr<function, UiInst_std430_0>,  p_0 : vec2<f32>,  pos_0 : vec2<f32>) -> vec3<f32>
{
    var g_0 : f32 = saturate(1.0f - length(p_0 / (*s_0).rect_0.zw * vec2<f32>(2.0f) - vec2<f32>(1.0f)));
    var g_1 : f32 = g_0 * g_0 * (0.34999999403953552f + 0.64999997615814209f * g_0);
    var _S1 : vec4<f32> = vec4<f32>(u8x4_0((*s_0).c0_0));
    return _S1.xyz / vec3<f32>(255.0f) * vec3<f32>((g_1 * _S1.w / 255.0f)) + vec3<f32>(((ign_0(pos_0, 0.0f) - 0.5f) / 255.0f * g_1));
}

struct pixelOutput_0
{
    @location(0) output_0 : vec4<f32>,
};

struct pixelInput_0
{
    @location(0) p_1 : vec2<f32>,
    @interpolate(flat) @location(1) id_0 : u32,
};

@fragment
fn ui_glow_fs( _S2 : pixelInput_0, @builtin(position) pos_1 : vec4<f32>) -> pixelOutput_0
{
    var _S3 : UiInst_std430_0 = inst_0[_S2.id_0];
    var _S4 : vec3<f32> = ui_glow_0(&(_S3), _S2.p_1, pos_1.xy);
    var _S5 : pixelOutput_0 = pixelOutput_0( vec4<f32>(_S4, 0.0f) );
    return _S5;
}

