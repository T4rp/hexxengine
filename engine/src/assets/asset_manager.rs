use std::{
    borrow::Cow,
    collections::HashMap,
    fs, io,
    path::{Path, PathBuf},
};

use gltf::Mesh;
use image::EncodableLayout;
use thunderdome::{Arena, Index};

use crate::assets::{MeshData, process_gltf_mesh, resources::TextureData};

use super::resources::TextureFormat;

#[derive(Debug, Hash, PartialEq, Eq, Clone, Copy)]
pub enum AssetType {
    Font,
    Gltf,
    Mesh,
    Texture,
}

#[derive(Debug, Hash, PartialEq, Eq, Clone)]
pub struct AssetHandle {
    ty: AssetType,
    path: Cow<'static, Path>,
    sub_path: Option<Cow<'static, Path>>,
}

impl AssetHandle {
    pub fn from_path(ty: AssetType, path: &'static Path) -> Self {
        Self {
            ty,
            path: path.into(),
            sub_path: None,
        }
    }

    pub fn with_subpath(ty: AssetType, path: &'static Path, sub_path: impl Into<PathBuf>) -> Self {
        Self {
            ty,
            path: path.into(),
            sub_path: Some(sub_path.into().into()),
        }
    }
}

pub struct AssetManager {
    root: PathBuf,
    handle_map: HashMap<AssetHandle, Index>,
    fonts: Arena<Vec<u8>>,
    meshes: Arena<MeshData>,
    textures: Arena<TextureData>,
}

impl AssetManager {
    pub fn new(root_path: impl Into<PathBuf>) -> Self {
        Self {
            root: root_path.into(),
            handle_map: HashMap::new(),
            fonts: Arena::new(),
            meshes: Arena::new(),
            textures: Arena::new(),
        }
    }

    pub fn get_texture(&self, asset_handle: &AssetHandle) -> Option<&TextureData> {
        if asset_handle.ty != AssetType::Texture {
            return None;
        };

        let Some(index) = self.handle_map.get(asset_handle) else {
            return None;
        };

        let texture_data = self.textures.get(*index);

        texture_data
    }

    pub fn load_texture_from_file(&mut self, asset_handle: &AssetHandle) {
        let texture_path = self.root.join(asset_handle.path.as_ref());
        let image = image::open(texture_path).unwrap().into_rgba8();

        let (width, height) = image.dimensions();

        let texture_data = TextureData {
            format: TextureFormat::RGBA,
            data: image.into_vec(),
            width,
            height,
        };

        let index = self.textures.insert(texture_data);
        self.handle_map.insert(asset_handle.to_owned(), index);
    }

    fn load_gltf_mesh(
        &mut self,
        asset_handle: &AssetHandle,
        mesh: &Mesh,
        buffers: &[gltf::buffer::Data],
    ) -> Index {
        let mesh_data = process_gltf_mesh(mesh, buffers);
        let index = self.meshes.insert(mesh_data);
        self.handle_map.insert(asset_handle.to_owned(), index);
        index
    }

    fn load_gltf_image(
        &mut self,
        asset_handle: &AssetHandle,
        image: &gltf::Image,
        images: &[gltf::image::Data],
    ) -> Index {
        let image = &images[image.index()];

        let texture_data = match image.format {
            gltf::image::Format::R8G8B8 => TextureData {
                format: TextureFormat::RGB,
                data: image.pixels.clone(),
                width: image.width,
                height: image.height,
            },
            gltf::image::Format::R8G8B8A8 => TextureData {
                format: TextureFormat::RGBA,
                data: image.pixels.clone(),
                width: image.width,
                height: image.height,
            },
            f => panic!("unknown format: {:?}", f),
        };

        let index = self.textures.insert(texture_data);
        self.handle_map.insert(asset_handle.to_owned(), index);
        index
    }

    pub fn load_gltf_file(&mut self, asset_handle: &AssetHandle) {
        let gltf_path = self.root.join(asset_handle.path.as_ref());
        let (document, buffers, images) = gltf::import(gltf_path).unwrap();

        let scene = document.default_scene().unwrap();

        let mut processing_nodes = Vec::new();

        let mut last_depth = 0;

        for node in scene.nodes() {
            processing_nodes.push((1, node));
        }

        for mesh in document.meshes() {
            let sub_path: PathBuf = [mesh.name().expect("got mesh with no name")]
                .iter()
                .collect();

            let asset_handle = AssetHandle {
                ty: AssetType::Mesh,
                path: asset_handle.path.clone(),
                sub_path: Some(sub_path.into()),
            };

            self.load_gltf_mesh(&asset_handle, &mesh, &buffers);
        }

        for image in document.images() {
            let sub_path: PathBuf = [image.name().expect("got image with no name")]
                .iter()
                .collect();

            let asset_handle = AssetHandle {
                ty: AssetType::Texture,
                path: asset_handle.path.clone(),
                sub_path: Some(sub_path.into()),
            };

            self.load_gltf_image(&asset_handle, &image, &images);
        }

        let mut sub_route = vec![];

        while let Some((depth, node)) = processing_nodes.pop() {
            if depth > last_depth {
                sub_route.push(node.name().unwrap());
            } else if depth < last_depth {
                sub_route.pop();
            }

            println!("current route: {:?}", sub_route);

            for child in node.children() {
                processing_nodes.push((depth + 1, child));
            }

            last_depth = depth;
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use crate::assets::{ASSET_PATH, AssetHandle, AssetManager, AssetType};

    use super::AssetType::Texture;

    #[test]
    fn can_load_textures() {
        let mut asset_manager = AssetManager::new(ASSET_PATH);

        let skybox_handle = AssetHandle::from_path(
            Texture,
            Path::new("cloudy-skyboxes/Cubemap/Cubemap_Sky_04-512x512.png").into(),
        );

        asset_manager.load_texture_from_file(&skybox_handle);
        assert!(asset_manager.get_texture(&skybox_handle).is_some());
    }

    #[test]
    fn can_load_gltf() {
        let mut asset_manager = AssetManager::new(ASSET_PATH);

        let skybox_handle = AssetHandle::from_path(
            AssetType::Gltf,
            Path::new("deccer-cubes/SM_Deccer_Cubes_Textured_Complex.gltf").into(),
        );

        asset_manager.load_gltf_file(&skybox_handle);
        println!("{:#?}", asset_manager.handle_map);
    }
}
