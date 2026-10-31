import common;

#define MATERIAL_FLAG_UV 1
#define MATERIAL_FLAG_MODEL_SPACE 2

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
#ifndef SOLID
	float3 Color;
	float2 Uv;
	float3 Norm;
	float3 ModelPos;
	float3 Scale;
	float3 ObjectNorm;
	float4 PosLightSpace;
	float Opacity;
#else
	float3 Color;
	float3 Norm;
	float3 ModelPos;
	float Opacity;
#endif
};

static float4x4 bias = float4x4(
	float4(0.5, 0.0, 0.0, 0.5),
	float4(0.0, 0.5, 0.0, 0.5),
	float4(0.0, 0.0, 1.0, 0.0),
	float4(0.0, 0.0, 0.0, 1.0)
);

[shader("vertex")]
VSOutput vsMain(VSInput input) {
	VSOutput output;

	float3 scale;
	scale.x = length(float3(input.Model[0][0], input.Model[1][0], input.Model[2][0]));
	scale.y = length(float3(input.Model[0][1], input.Model[1][1], input.Model[2][1]));
	scale.z = length(float3(input.Model[0][2], input.Model[1][2], input.Model[2][2]));

	output.Pos = mul(mul(mul(cameraUbo.Proj, cameraUbo.View), input.Model), float4(input.Pos, 1.0));

	output.Color = input.Color;
	output.Norm = mul(input.ModelNorm, input.Norm);
	output.ModelPos = mul(input.Model, float4(input.Pos, 1.0)).xyz;
	output.Opacity = input.Opacity;

#ifndef SOLID
	output.Uv = input.Uv;
	output.ObjectNorm = input.Norm;
	output.PosLightSpace = mul(mul(mul(mul(bias, cameraUbo.LightProj), cameraUbo.LightView), input.Model), float4(input.Pos, 1.0));
	output.Scale = scale;
#endif

	return output;
}

float getShadow(float4 shadowCoord, float2 offset) {
	float shadow = 0.0;
	float4 shadowCoordNdc = shadowCoord / shadowCoord.w;

	if (shadowCoordNdc.z > -1.0 && shadowCoordNdc.z < 1.0) {
		float2 shadowUv = shadowCoordNdc.xy;

		float closestDepth = shadowMapTexture.Sample(shadowUv + offset).r;
		float currentDepth = shadowCoordNdc.z;

		if (shadowCoordNdc.w > 0.0 && currentDepth - 0.0005 > closestDepth) {
			shadow = 1.0;
		}
	}

	return shadow;
}

float shadowFilterPcf(float4 shadowCoord) {
	uint width, height, level;
	shadowMapTexture.GetDimensions(0, width, height, level);

	float scale = 0.5;
	float dx = scale * 1.0 / float(width);
	float dy = scale * 1.0 / float(height);

	float shadowFactor = 0.0;
	int count = 0;
	int range = 2;

	for (int x = -range; x <= range; x++) {
		for (int y = -range; y <= range; y++) {
			shadowFactor += getShadow(shadowCoord, float2(dx*float(x), dy*float(y)));
			count++;
		}
	}

	return shadowFactor / float(count);
}

#ifndef SOLID
[shader("fragment")]
float4 fsMain(VSOutput input) {
	float2 uv = input.Uv;
	int materialFlags = materialUbo.Flags;

	if ((materialFlags & MATERIAL_FLAG_MODEL_SPACE) != 0) { 
		if (abs(input.ObjectNorm.y) > 0.5) 
			uv = input.Uv * input.Scale.xz;
		else if (abs(input.ObjectNorm.z) > 0.5)
			uv = input.Uv * input.Scale.yx;
		else
			uv = input.Uv * input.Scale.yz;
	}

	uv = uv * materialUbo.UvScale;

	float lightPower = sceneUbo.SunCol.w;
	float3 lightColor = sceneUbo.SunCol.xyz;
	float3 ambientColor = sceneUbo.AmbientCol.xyz;

	float3 norm = normalize(input.Norm);
	float3 lightDir = normalize(-sceneUbo.SunDir.xyz);
	float3 viewDir = normalize(cameraUbo.CameraPos.xyz - input.ModelPos);
	float3 halfDir = normalize(lightDir + viewDir);

	float diffuse = max(dot(norm, lightDir), 0.0);
	float specular = pow(max(dot(halfDir, norm), 0.0), materialUbo.Shininess);
	float shadow = shadowFilterPcf(input.PosLightSpace);
	float3 diffuseColor = (text.Sample(uv) * float4(input.Color, 1.0)).xyz;

	return float4(diffuseColor * ambientColor + (1.0 - shadow) * (diffuseColor * diffuse * lightColor * lightPower + specular * lightColor * lightPower), input.Opacity);
}
#else
[shader("pixel")]
float4 fsMain(VSOutput input) {
	return float4(input.Color, input.Opacity);
}
#endif
