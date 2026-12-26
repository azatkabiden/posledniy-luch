@binding(0) @group(0) var<uniform> z_0 : f32;
struct FV_0
{
    @builtin(position) pos_0 : vec4<f32>,
};

fn FV_x24init_0( pos_1 : vec4<f32>) -> FV_0
{
    var _S1 : FV_0;
    _S1.pos_0 = pos_1;
    return _S1;
}

@vertex
fn full_vs(@builtin(vertex_index) v_0 : u32) -> FV_0
{
    return FV_x24init_0(vec4<f32>(vec2<f32>(f32((((v_0 << (u32(1)))) & (u32(2)))), f32((v_0 & (u32(2))))) * vec2<f32>(2.0f) - vec2<f32>(1.0f), z_0, 1.0f));
}

