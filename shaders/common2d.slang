module common2d;

public struct CameraUBO {
	public float4x4 Proj;
	public float4x4 View;
};

[[vk::binding(0, 0)]]
public ConstantBuffer<CameraUBO> cameraUbo;

[[vk::binding(1, 0)]]
public Sampler2D glyphAtlasTexture;

[[vk::binding(0, 1)]]
public Sampler2D text;
