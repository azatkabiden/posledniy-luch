struct UiInst_std430_0
{
    @align(16) rect_0 : vec4<f32>,
    @align(16) a_0 : vec4<f32>,
    @align(16) c0_0 : u32,
    @align(4) c1_0 : u32,
    @align(8) kind_0 : u32,
    @align(4) extra_0 : f32,
};

@binding(0) @group(0) var<storage, read> inst_0 : array<UiInst_std430_0>;

@binding(1) @group(0) var<uniform> screen_0 : vec2<f32>;
struct UiV_0
{
    @builtin(position) pos_0 : vec4<f32>,
    @location(0) p_0 : vec2<f32>,
    @interpolate(flat) @location(1) id_0 : u32,
};

@vertex
fn ui_vs(@builtin(vertex_index) v_0 : u32, @builtin(instance_index) i_0 : u32) -> UiV_0
{
    var s_0 : UiInst_std430_0 = inst_0[i_0];
    var o_0 : UiV_0;
    var _S1 : vec2<f32> = vec2<f32>(f32((v_0 & (u32(1)))), f32((v_0 >> (u32(1))))) * s_0.rect_0.zw;
    o_0.p_0 = _S1;
    o_0.pos_0 = vec4<f32>((s_0.rect_0.xy + _S1) / screen_0 * vec2<f32>(2.0f, -2.0f) + vec2<f32>(-1.0f, 1.0f), 0.0f, 1.0f);
    o_0.id_0 = i_0;
    return o_0;
}

