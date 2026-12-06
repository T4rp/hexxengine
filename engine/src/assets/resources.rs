use glam::Vec2;

use crate::renderer::scene3d::MeshVertex;

pub struct MeshData {
    pub vertices: Vec<MeshVertex>,
    pub uvs: Vec<Vec2>,
    pub indices: Vec<u16>,
}

pub enum TextureFormat {
    RGB,
    RGBA,
}

pub struct TextureData {
    pub format: TextureFormat,
    pub data: Vec<u8>,
    pub width: u32,
    pub height: u32,
}
