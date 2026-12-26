@binding(96) @group(0) var atlas_0 : texture_2d<f32>;

@binding(3) @group(1) var s_cl_0 : sampler;

@binding(84) @group(0) var noise_t_0 : texture_2d<f32>;

@binding(0) @group(1) var s_rep_0 : sampler;

@id(0) override ALPHA_0 : bool = false;

fn _Texture_sample_0( this_0 : texture_2d<f32>,  s_0 : sampler,  p_0 : vec2<f32>) -> vec4<f32>
{
    return (textureSample((this_0), (s_0), (p_0)));
}

struct Level_0
{
     v_0 : f32,
};

fn level_0( v_1 : f32) -> Level_0
{
    var l_0 : Level_0;
    l_0.v_0 = v_1;
    return l_0;
}

fn _Texture_sample_1( this_1 : texture_2d<f32>,  s_1 : sampler,  p_1 : vec2<f32>,  l_1 : Level_0) -> vec4<f32>
{
    return (textureSampleLevel((this_1), (s_1), (p_1), (l_1.v_0)));
}

fn smooth_step_0( a_0 : f32,  b_0 : f32,  x_0 : f32) -> f32
{
    var t_0 : f32 = saturate((x_0 - a_0) / (b_0 - a_0));
    return t_0 * t_0 * (3.0f - 2.0f * t_0);
}

struct BO_0
{
    @location(0) a_1 : vec4<f32>,
    @location(1) n_0 : vec4<f32>,
};

struct pixelInput_0
{
    @location(0) l_2 : vec3<f32>,
    @location(1) n_1 : vec3<f32>,
    @location(2) a_2 : vec3<f32>,
    @location(3) p_2 : vec4<f32>,
    @location(4) uv_0 : vec2<f32>,
};

struct BV_0
{
     pos_0 : vec4<f32>,
     l_3 : vec3<f32>,
     n_2 : vec3<f32>,
     a_3 : vec3<f32>,
     p_3 : vec4<f32>,
     uv_1 : vec2<f32>,
};

@fragment
fn bake_fs( _S1 : pixelInput_0, @builtin(front_facing) front_0 : bool, @builtin(position) pos_1 : vec4<f32>) -> BO_0
{
    var _S2 : BV_0;
    _S2.pos_0 = pos_1;
    _S2.l_3 = _S1.l_2;
    _S2.n_2 = _S1.n_1;
    _S2.a_3 = _S1.a_2;
    _S2.p_3 = _S1.p_2;
    _S2.uv_1 = _S1.uv_0;
    var a_4 : vec3<f32> = _S2.a_3;
    var a_5 : vec3<f32>;
    if(ALPHA_0)
    {
        var t_1 : vec4<f32> = _Texture_sample_0(atlas_0, s_cl_0, _S2.uv_1);
        if(((t_1.w) < 0.40000000596046448f))
        {
            discard;
        }
        a_5 = a_4 * t_1.xyz;
    }
    else
    {
        a_5 = a_4;
    }
    var n_3 : vec3<f32> = normalize(_S2.n_2);
    var _S3 : bool;
    if(!ALPHA_0)
    {
        _S3 = !front_0;
    }
    else
    {
        _S3 = false;
    }
    var n_4 : vec3<f32>;
    if(_S3)
    {
        n_4 = - n_3;
    }
    else
    {
        n_4 = n_3;
    }
    if(((_S2.p_3.x) > 0.019999999552965164f))
    {
        var w_0 : vec3<f32> = _S2.l_3 * vec3<f32>(11.0f);
        var _S4 : f32 = w_0.x;
        _S2.p_3[i32(0)] = smooth_step_0(-0.059999998658895493f, 0.10000000149011612f, _S2.p_3.x - 0.62000000476837158f + (_Texture_sample_1(noise_t_0, s_rep_0, vec2<f32>(_S4 + w_0.z, w_0.y * 1.2999999523162842f + _S4 * 0.40000000596046448f) * vec2<f32>(0.55000001192092896f), level_0(0.0f)).x - 0.5f) * 0.89999997615814209f - 0.14000000059604645f);
        a_5 = mix(vec3<f32>(0.034000001847743988f, 0.054000001400709152f, 0.035999998450279236f), vec3<f32>(0.87999999523162842f, 0.9100000262260437f, 0.94999998807907104f), vec3<f32>(_S2.p_3.x));
    }
    var o_0 : BO_0;
    o_0.a_1 = vec4<f32>(sqrt(saturate(a_5)), 1.0f);
    var _S5 : vec3<f32> = vec3<f32>(0.5f);
    o_0.n_0 = vec4<f32>(n_4 * _S5 + _S5, _S2.p_3.w * 0.5f + 0.5f * step(0.5f, _S2.p_3.x));
    return o_0;
}

