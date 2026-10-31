import common;

struct VSInput {
	float3 Pos;
	float3 Norm;
	float2 Uv;
};

struct VSOutput {
	float4 Pos : SV_POSITION;
	float3 SamplePos;
};

static float4x4 transform = float4x4(
	1000.0, 0.0,  0.0,  0.0,
	0.0, 1000.0,  0.0,  0.0,
	0.0,  0.0, 1000.0,  0.0,
	0.0,  0.0,  0.0,  1.0
);

[shader("vertex")]
VSOutput vsMain(VSInput input) {
	VSOutput output;

	float3x3 viewTrunc = float3x3(cameraUbo.View);
	float4x4 view = float4x4(
		float4(viewTrunc[0], 0.0),
		float4(viewTrunc[1], 0.0),
		float4(viewTrunc[2], 0.0),
		float4(0.0, 0.0, 0.0, 1.0)
	);

	output.Pos = mul(mul(mul(cameraUbo.Proj, view), transform), float4(input.Pos, 1.0));
	output.SamplePos = input.Pos;

	return output;
}

[shader("fragment")]
float4 fsMain(VSOutput input) {
	return cubeMapTexture.Sample(input.SamplePos);
}
