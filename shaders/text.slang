import common2d;

struct VSInput {
	float2 Pos;
	float2 Uv;
	float4 Color;
};

struct VSOutput {
	float4 Pos : SV_POSITION;
	float2 Uv;
	float4 Color;
};

[shader("vertex")]
VSOutput vsMain(VSInput input) {
	VSOutput output;

	output.Pos = mul(mul(cameraUbo.Proj, cameraUbo.View), float4(input.Pos, 0.0, 1.0));
	output.Uv = input.Uv;
	output.Color = input.Color;

	return output;
}

[shader("fragment")]
float4 fsMain(VSOutput input) {
	return input.Color * glyphAtlasTexture.SampleLevel(input.Uv, 0).r;
}
