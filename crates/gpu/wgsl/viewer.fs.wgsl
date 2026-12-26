struct _MatrixStorage_float4x4std140_0
{
    @align(16) data_0 : array<vec4<f32>, i32(4)>,
};

struct U_std140_0
{
    @align(16) vp_0 : _MatrixStorage_float4x4std140_0,
    @align(16) eye_0 : vec4<f32>,
};

@binding(65) @group(0) var<uniform> u_0 : U_std140_0;
fn x2A_0( m_0 : mat3x3<f32>,  v_0 : vec3<f32>) -> vec3<f32>
{
    return (((m_0) * (v_0)));
}

fn aces_0( v_1 : vec3<f32>) -> vec3<f32>
{
    var _S1 : vec3<f32> = x2A_0(mat3x3<f32>(vec3<f32>(0.59719002246856689f, 0.075999997556209564f, 0.028400000184774399f), vec3<f32>(0.35457998514175415f, 0.9083399772644043f, 0.1338299959897995f), vec3<f32>(0.048229999840259552f, 0.01565999910235405f, 0.83776998519897461f)), v_1);
    return saturate(x2A_0(mat3x3<f32>(vec3<f32>(1.6047500371932983f, -0.10208000242710114f, -0.0032699999865144491f), vec3<f32>(-0.53108000755310059f, 1.1081299781799316f, -0.072760000824928284f), vec3<f32>(-0.073669999837875366f, -0.0060499999672174454f, 1.0760200023651123f)), (_S1 * (_S1 + vec3<f32>(0.024578599259257317f)) - vec3<f32>(9.053700341610238e-05f)) / (_S1 * (vec3<f32>(0.98372900485992432f) * _S1 + vec3<f32>(0.43295100331306458f)) + vec3<f32>(0.23808099329471588f))));
}

fn grade_0( c_0 : vec3<f32>) -> vec3<f32>
{
    var _S2 : vec3<f32> = pow(aces_0(c_0), vec3<f32>(0.45454543828964233f));
    var _S3 : vec3<f32> = mix(_S2, _S2 * _S2 * (vec3<f32>(3.0f) - vec3<f32>(2.0f) * _S2), vec3<f32>(0.2800000011920929f));
    return saturate(mix(vec3<f32>(dot(_S3, vec3<f32>(0.30000001192092896f, 0.60000002384185791f, 0.10000000149011612f))), _S3, vec3<f32>(1.059999942779541f)));
}

struct pixelOutput_0
{
    @location(0) output_0 : vec4<f32>,
};

struct pixelInput_0
{
    @location(0) n_0 : vec3<f32>,
    @location(1) a_0 : vec3<f32>,
    @location(2) p_0 : vec4<f32>,
    @location(3) w_0 : vec3<f32>,
    @location(4) uv_0 : vec2<f32>,
};

@fragment
fn fs( _S4 : pixelInput_0, @builtin(position) pos_0 : vec4<f32>) -> pixelOutput_0
{
    var n_1 : vec3<f32> = normalize(_S4.n_0);
    var e_0 : vec3<f32> = normalize(u_0.eye_0.xyz - _S4.w_0);
    var n_2 : vec3<f32>;
    if(((dot(n_1, e_0)) < 0.0f))
    {
        n_2 = - n_1;
    }
    else
    {
        n_2 = n_1;
    }
    var _S5 : pixelOutput_0 = pixelOutput_0( vec4<f32>(grade_0(_S4.a_0 * (vec3<f32>(1.8999999761581421f, 1.6000000238418579f, 1.25f) * vec3<f32>(max(dot(n_2, normalize(vec3<f32>(-0.5f, 0.55000001192092896f, 0.60000002384185791f))), 0.0f)) + mix(vec3<f32>(0.41999998688697815f, 0.36000001430511475f, 0.36000001430511475f), vec3<f32>(0.40000000596046448f, 0.46000000834465027f, 0.62000000476837158f), vec3<f32>((n_2.y * 0.5f + 0.5f))) * vec3<f32>(_S4.p_0.w)) + _S4.a_0 * vec3<f32>(pow(1.0f - max(dot(n_2, e_0), 0.0f), 3.0f)) * vec3<f32>(_S4.p_0.z) + _S4.a_0 * vec3<f32>(_S4.p_0.y) * vec3<f32>(16.0f)), 1.0f) );
    return _S5;
}

