mod asset_manager;
mod misc;
mod resources;

pub use asset_manager::{AssetHandle, AssetManager, AssetType};
pub use misc::{get_asset_path, get_first_gltf_mesh, load_skybox, process_gltf_mesh};
pub use resources::{MeshData, TextureData, TextureFormat};

pub const ASSET_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets");
