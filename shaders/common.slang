module common;

// set 0
public struct CameraUBO {
	public float4x4 Proj;
	public float4x4 View;
	public float4 CameraPos;
	public float4x4 LightProj;
	public float4x4 LightView;
};

[[vk::binding(0, 0)]]
public ConstantBuffer<CameraUBO> cameraUbo;

public struct SceneUBO {
	public float4 SunDir;
	public float4 SunCol;
	public float4 AmbientCol;
};

[[vk::binding(1, 0)]]
public ConstantBuffer<SceneUBO> sceneUbo;

[[vk::binding(2, 0)]]
public Sampler2D shadowMapTexture;

[[vk::binding(3, 0)]]
public SamplerCube cubeMapTexture;

// set 1
[[vk::binding(0, 1)]]
public Sampler2D text;

// set 2
public struct MaterialUBO {
	public float2 UvScale;
	public float Shininess;
	public int Flags;
};

[[vk::binding(0, 2)]]
public ConstantBuffer<MaterialUBO> materialUbo;
