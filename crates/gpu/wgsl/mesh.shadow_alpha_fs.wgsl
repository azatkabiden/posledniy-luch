@binding(96) @group(0) var atlas_0 : texture_2d<f32>;

@binding(4) @group(1) var s_cl0_0 : sampler;

fn _Texture_sample_0( this_0 : texture_2d<f32>,  s_0 : sampler,  p_0 : vec2<f32>) -> vec4<f32>
{
    return (textureSample((this_0), (s_0), (p_0)));
}

struct pixelInput_0
{
    @location(0) uv_0 : vec2<f32>,
};

@fragment
fn shadow_alpha_fs( _S1 : pixelInput_0, @builtin(position) pos_0 : vec4<f32>)
{
    if(((_Texture_sample_0(atlas_0, s_cl0_0, _S1.uv_0).w) < 0.34999999403953552f))
    {
        discard;
    }
    return;
}

