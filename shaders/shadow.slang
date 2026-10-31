import common;

struct VSInput {
	float3 Pos;
	float3 Norm;
	float2 Uv;
	float4x4 Model;
	float3x3 ModelNorm;
	float3 Color;
	float Opacity;
};

struct VSOutput {
	float4 Pos : SV_POSITION;
};

[shader("vertex")]
VSOutput vsMain(VSInput input) {
	VSOutput output;

	output.Pos = mul(mul(mul(cameraUbo.LightProj, cameraUbo.LightView), input.Model), float4(input.Pos, 1.0));

	return output;
}

[shader("fragment")]
void fsMain() {}
