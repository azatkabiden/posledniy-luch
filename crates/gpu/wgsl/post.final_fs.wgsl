struct PostU_std140_0
{
    @align(16) exposure_0 : f32,
    @align(4) bloom_0 : f32,
    @align(8) vignette_0 : f32,
    @align(4) grain_0 : f32,
    @align(16) size_0 : vec2<f32>,
    @align(8) uv_scale_0 : vec2<f32>,
    @align(16) rays_0 : vec4<f32>,
    @align(16) blur_0 : vec4<f32>,
    @align(16) hero_0 : vec4<f32>,
};

@binding(64) @group(0) var<uniform> u_0 : PostU_std140_0;
@binding(80) @group(0) var src_0 : texture_2d<f32>;

@binding(4) @group(1) var s_cl0_0 : sampler;

@binding(83) @group(0) var bn_0 : texture_2d<f32>;

@binding(81) @group(0) var bloom_1 : texture_2d<f32>;

@binding(82) @group(0) var rays_1 : texture_2d<f32>;

@id(0) override ENCODED_0 : bool = false;

fn _Texture_read_0( this_0 : texture_2d<f32>,  p_0 : vec2<u32>) -> vec4<f32>
{
    var _S1 : vec3<i32> = vec3<i32>(vec2<i32>(p_0), i32(0));
    return (textureLoad((this_0), ((_S1)).xy, ((_S1)).z));
}

fn _Texture_sample_0( this_1 : texture_2d<f32>,  s_0 : sampler,  p_1 : vec2<f32>) -> vec4<f32>
{
    return (textureSample((this_1), (s_0), (p_1)));
}

fn smooth_step_0( a_0 : f32,  b_0 : f32,  x_0 : f32) -> f32
{
    var t_0 : f32 = saturate((x_0 - a_0) / (b_0 - a_0));
    return t_0 * t_0 * (3.0f - 2.0f * t_0);
}

fn blue_0( bn_1 : texture_2d<f32>,  px_0 : vec2<f32>,  frame_0 : f32) -> f32
{
    return fract(_Texture_read_0(bn_1, (vec2<u32>(px_0) & (vec2<u32>(u32(63))))).x + ((((frame_0)) % ((128.0f)))) * 0.6180340051651001f);
}

fn decode_0( c_0 : vec3<f32>) -> vec3<f32>
{
    if(!ENCODED_0)
    {
        return c_0;
    }
    var _S2 : vec3<f32> = c_0 * c_0;
    return _S2 / vec3<f32>(max(1.0f - max(_S2.x, max(_S2.y, _S2.z)), 0.0149993896484375f));
}

fn x2A_0( m_0 : mat3x3<f32>,  v_0 : vec3<f32>) -> vec3<f32>
{
    return (((m_0) * (v_0)));
}

fn aces_0( v_1 : vec3<f32>) -> vec3<f32>
{
    var _S3 : vec3<f32> = x2A_0(mat3x3<f32>(vec3<f32>(0.59719002246856689f, 0.075999997556209564f, 0.028400000184774399f), vec3<f32>(0.35457998514175415f, 0.9083399772644043f, 0.1338299959897995f), vec3<f32>(0.048229999840259552f, 0.01565999910235405f, 0.83776998519897461f)), v_1);
    return saturate(x2A_0(mat3x3<f32>(vec3<f32>(1.6047500371932983f, -0.10208000242710114f, -0.0032699999865144491f), vec3<f32>(-0.53108000755310059f, 1.1081299781799316f, -0.072760000824928284f), vec3<f32>(-0.073669999837875366f, -0.0060499999672174454f, 1.0760200023651123f)), (_S3 * (_S3 + vec3<f32>(0.024578599259257317f)) - vec3<f32>(9.053700341610238e-05f)) / (_S3 * (vec3<f32>(0.98372900485992432f) * _S3 + vec3<f32>(0.43295100331306458f)) + vec3<f32>(0.23808099329471588f))));
}

fn grade_0( c_1 : vec3<f32>) -> vec3<f32>
{
    var _S4 : vec3<f32> = pow(aces_0(c_1), vec3<f32>(0.45454543828964233f));
    var _S5 : vec3<f32> = mix(_S4, _S4 * _S4 * (vec3<f32>(3.0f) - vec3<f32>(2.0f) * _S4), vec3<f32>(0.2800000011920929f));
    return saturate(mix(vec3<f32>(dot(_S5, vec3<f32>(0.30000001192092896f, 0.60000002384185791f, 0.10000000149011612f))), _S5, vec3<f32>(1.059999942779541f)));
}

struct pixelOutput_0
{
    @location(0) output_0 : vec4<f32>,
};

@fragment
fn final_fs(@builtin(position) pos_0 : vec4<f32>) -> pixelOutput_0
{
    var _S6 : vec2<f32> = pos_0.xy;
    var uv_0 : vec2<f32> = _S6 / u_0.size_0;
    var e_0 : vec3<f32> = _Texture_read_0(src_0, vec2<u32>(_S6)).xyz;
    var e_1 : vec3<f32>;
    if(ENCODED_0)
    {
        var o_0 : vec2<f32> = vec2<f32>(1.0f) / u_0.size_0;
        var _S7 : f32 = o_0.x;
        var _S8 : f32 = o_0.y;
        var a_1 : vec3<f32> = _Texture_sample_0(src_0, s_cl0_0, uv_0 + vec2<f32>(_S7, _S8 * 0.5f)).xyz;
        var _S9 : f32 = - _S7;
        var b_1 : vec3<f32> = _Texture_sample_0(src_0, s_cl0_0, uv_0 + vec2<f32>(_S9 * 0.5f, _S8)).xyz;
        var _S10 : f32 = - _S8;
        var c_2 : vec3<f32> = _Texture_sample_0(src_0, s_cl0_0, uv_0 + vec2<f32>(_S9, _S10 * 0.5f)).xyz;
        var g_0 : vec3<f32> = _Texture_sample_0(src_0, s_cl0_0, uv_0 + vec2<f32>(_S7 * 0.5f, _S10)).xyz;
        var d_0 : vec3<f32> = e_0 - (a_1 + b_1 + c_2 + g_0) * vec3<f32>(0.25f);
        var _S11 : vec3<f32> = vec3<f32>(0.0f);
        var _S12 : vec3<f32> = vec3<f32>(0.004001617431640625f);
        e_1 = max(clamp(e_0 + vec3<f32>((vec3<i32>(sign((d_0))))) * max(abs(d_0) - vec3<f32>(0.0030002593994140625f), _S11) * vec3<f32>(0.89990234375f), min(min(min(a_1, b_1), min(c_2, g_0)), e_0) - _S12, max(max(max(a_1, b_1), max(c_2, g_0)), e_0) + _S12), _S11);
    }
    else
    {
        e_1 = e_0;
    }
    var c_3 : vec3<f32>;
    var edge_0 : f32;
    if(((u_0.blur_0.z) > 0.0f))
    {
        var hd_0 : vec2<f32> = (uv_0 - u_0.hero_0.xy) * u_0.hero_0.zw;
        var edge_1 : f32 = smooth_step_0(0.37999999523162842f, 1.0f, length((uv_0 - mix(vec2<f32>(0.5f), u_0.blur_0.xy, vec2<f32>(0.34999999403953552f))) * vec2<f32>(u_0.blur_0.w, 1.0f))) * u_0.blur_0.z;
        var m_1 : f32 = edge_1 * smooth_step_0(1.0f, 1.7000000476837158f, dot(hd_0, hd_0));
        if((m_1 > 0.02500000037252903f))
        {
            var _S13 : vec2<f32> = (uv_0 - u_0.blur_0.xy) * vec2<f32>(0.032000001519918442f) * vec2<f32>(m_1);
            var _S14 : f32 = blue_0(bn_0, _S6, u_0.rays_0.w);
            var _S15 : vec3<f32> = vec3<f32>(0.0f);
            var i_0 : i32 = i32(0);
            c_3 = _S15;
            var w_0 : vec3<f32> = _S15;
            loop
            {
                if((i_0 < i32(6)))
                {
                }
                else
                {
                    break;
                }
                var k_0 : f32 = (f32(i_0) + _S14) / 6.0f;
                var q_0 : vec2<f32> = uv_0 - _S13 * vec2<f32>((k_0 - 0.34999999403953552f));
                var h_0 : vec2<f32> = (q_0 - u_0.hero_0.xy) * u_0.hero_0.zw;
                var t_1 : f32 = (k_0 - 0.5f) * saturate(m_1 * 1.6000000238418579f - 0.5f) * 1.099609375f;
                var v_2 : vec3<f32> = vec3<f32>(1.0f + t_1, 1.0f, 1.0f - t_1) * vec3<f32>((smooth_step_0(0.89999997615814209f, 1.2000000476837158f, dot(h_0, h_0)) + 0.0010004043579101562f));
                var a_2 : vec3<f32> = c_3 + _Texture_sample_0(src_0, s_cl0_0, q_0).xyz * v_2;
                var w_1 : vec3<f32> = w_0 + v_2;
                i_0 = i_0 + i32(1);
                c_3 = a_2;
                w_0 = w_1;
            }
            e_1 = mix(e_1, c_3 / w_0, vec3<f32>(saturate(m_1 * 6.0f - 0.15000000596046448f)));
        }
        edge_0 = edge_1;
    }
    else
    {
        edge_0 = 0.0f;
    }
    var c_4 : vec3<f32> = decode_0(e_1);
    var b_2 : vec3<f32> = _Texture_sample_0(bloom_1, s_cl0_0, uv_0).xyz;
    if(((u_0.rays_0.x) > 0.0f))
    {
        c_3 = c_4 + u_0.rays_0.xyz * vec3<f32>(_Texture_sample_0(rays_1, s_cl0_0, uv_0).x) / vec3<f32>((1.0f + 1.6000000238418579f * max(c_4.x, max(c_4.y, c_4.z))));
    }
    else
    {
        c_3 = c_4;
    }
    var q_1 : vec2<f32> = uv_0 - vec2<f32>(0.5f);
    var g_1 : f32 = blue_0(bn_0, _S6, u_0.rays_0.w) + blue_0(bn_0, pos_0.yx + vec2<f32>(23.0f, 41.0f), u_0.rays_0.w + 37.0f) - 1.0f;
    var _S16 : pixelOutput_0 = pixelOutput_0( vec4<f32>(saturate(grade_0(mix(c_3, b_2, vec3<f32>(u_0.bloom_0)) * vec3<f32>((1.0f - dot(q_1, q_1) * (u_0.vignette_0 + 0.31999999284744263f * edge_0))) * vec3<f32>(u_0.exposure_0)) + vec3<f32>((g_1 * u_0.grain_0 * 0.34999999403953552f)) + vec3<f32>((g_1 / 255.0f))), 1.0f) );
    return _S16;
}

