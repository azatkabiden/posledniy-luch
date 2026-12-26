struct FullV_0
{
    @builtin(position) pos_0 : vec4<f32>,
    @location(0) ndc_0 : vec2<f32>,
};

@vertex
fn over_vs(@builtin(vertex_index) vid_0 : u32) -> FullV_0
{
    var o_0 : FullV_0;
    var _S1 : f32;
    if(vid_0 == u32(1))
    {
        _S1 = 3.0f;
    }
    else
    {
        _S1 = -1.0f;
    }
    var _S2 : f32;
    if(vid_0 == u32(2))
    {
        _S2 = 3.0f;
    }
    else
    {
        _S2 = -1.0f;
    }
    var _S3 : vec2<f32> = vec2<f32>(_S1, _S2);
    o_0.ndc_0 = _S3;
    o_0.pos_0 = vec4<f32>(_S3, 1.0f, 1.0f);
    return o_0;
}

