//! The headless game's models without their pictures.
//!
//! No test looks at a model's texture, but each app decoded them all into main memory (nothing uploads them without a
//! GPU, so nothing lets go of them either): about 2.8 GB for one game on the range, mostly the robots' 4096 x 4096
//! ones. [`LightModels`] reads the assets as the game does, but swaps every picture inside a `.glb` for one pixel
//! before the glTF loader sees it. Meshes, nodes, materials and texture slots stay as they are. Loose image files are
//! read as they are. `VETF_TEST_PICTURES=1` keeps the pictures.

use bevy::asset::io::{AssetReader, AssetReaderError, AssetSource, ErasedAssetReader, PathStream, Reader, VecReader};
use bevy::asset::io::{AssetSourceBuilder, AssetSourceId};
use bevy::prelude::*;
use std::path::Path;

/// A PNG of one pixel, (128, 128, 255): a flat normal map, a plain colour.
#[rustfmt::skip]
const PIXEL: [u8; 69] = [
    137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 1, 0, 0, 0, 1,
    8, 2, 0, 0, 0, 144, 119, 83, 222, 0, 0, 0, 12, 73, 68, 65, 84, 120, 218, 99, 104, 104, 248, 15,
    0, 3, 131, 2, 0, 62, 88, 40, 37, 0, 0, 0, 0, 73, 69, 78, 68, 174, 66, 96, 130,
];

/// Read the default asset source through [`LightModels`]. Before Bevy's `AssetPlugin` is added.
pub(super) fn install(app: &mut App, root: &Path) {
    if std::env::var_os("VETF_TEST_PICTURES").is_some_and(|v| v == "1") {
        return;
    }
    let mut reader = AssetSource::get_default_reader(root.to_string_lossy().into_owned());
    app.register_asset_source(
        AssetSourceId::Default,
        AssetSourceBuilder::new(move || Box::new(LightModels(reader())) as Box<dyn ErasedAssetReader>),
    );
}

struct LightModels(Box<dyn ErasedAssetReader>);

impl AssetReader for LightModels {
    async fn read<'a>(&'a self, path: &'a Path) -> Result<impl Reader + 'a, AssetReaderError> {
        let mut file = self.0.read(path).await?;
        if path.extension().is_none_or(|e| !e.eq_ignore_ascii_case("glb")) {
            return Ok(file);
        }
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes).await?;
        let bytes = without_pictures(&bytes).unwrap_or(bytes);
        Ok(Box::new(VecReader::new(bytes)) as Box<dyn Reader + 'a>)
    }

    async fn read_meta<'a>(&'a self, path: &'a Path) -> Result<impl Reader + 'a, AssetReaderError> {
        self.0.read_meta(path).await
    }

    async fn read_directory<'a>(&'a self, path: &'a Path) -> Result<Box<PathStream>, AssetReaderError> {
        self.0.read_directory(path).await
    }

    async fn is_directory<'a>(&'a self, path: &'a Path) -> Result<bool, AssetReaderError> {
        self.0.is_directory(path).await
    }
}

/// The `.glb` with every embedded picture as [`PIXEL`], or `None` when it is not a glb this reads (a Git LFS pointer,
/// say): the loader then sees the file itself.
fn without_pictures(glb: &[u8]) -> Option<Vec<u8>> {
    let word = |at: usize| Some(u32::from_le_bytes(glb.get(at..at + 4)?.try_into().ok()?) as usize);
    if glb.get(..4)? != b"glTF" || glb.get(16..20)? != b"JSON" {
        return None;
    }
    let json_end = 20 + word(12)?;
    let mut json: serde_json::Value = serde_json::from_slice(glb.get(20..json_end)?).ok()?;
    let mut bin = glb.get(json_end + 8..json_end + 8 + word(json_end)?)?.to_vec();
    let mut views = Vec::new();
    for image in json.get_mut("images").and_then(|i| i.as_array_mut()).into_iter().flatten() {
        if let Some(view) = image.get("bufferView").and_then(|v| v.as_u64()) {
            image["mimeType"] = "image/png".into();
            views.push(view as usize);
        }
    }
    for view in views {
        // The pixel goes where the picture was: nothing else in the file moves.
        let view = json.get_mut("bufferViews")?.get_mut(view)?;
        let at = view.get("byteOffset").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
        if view.get("byteLength")?.as_u64()? as usize >= PIXEL.len() {
            bin.get_mut(at..at + PIXEL.len())?.copy_from_slice(&PIXEL);
            view["byteLength"] = PIXEL.len().into();
        }
    }
    let mut text = serde_json::to_vec(&json).ok()?;
    text.resize(text.len().next_multiple_of(4), b' ');
    let mut out = Vec::with_capacity(28 + text.len() + bin.len());
    out.extend(b"glTF");
    for n in [2, 28 + text.len() + bin.len(), text.len()] {
        out.extend((n as u32).to_le_bytes());
    }
    out.extend(b"JSON");
    out.extend(&text);
    out.extend((bin.len() as u32).to_le_bytes());
    out.extend(b"BIN\0");
    out.extend(&bin);
    Some(out)
}

/// Every model keeps all but its pictures, and those still decode.
#[test]
fn a_light_model_keeps_all_but_its_pictures() {
    let root = crate::config::assets_root();
    let bodies = std::fs::read_dir(root.join("characters")).unwrap().flatten();
    let files = bodies.flat_map(|d| std::fs::read_dir(d.path()).into_iter().flatten().flatten()).map(|f| f.path());
    let mut seen = 0;
    for file in files.filter(|f| f.extension().is_some_and(|e| e == "glb")) {
        let whole = std::fs::read(&file).unwrap();
        let Some(light) = without_pictures(&whole) else { continue }; // a Git LFS pointer
        let json = |b: &[u8]| vetf_sim::build_mode::collision::glb_json(b).unwrap();
        // Written and read once more, like the light one: serde_json may round a float's last digit when it reads it.
        let mut a: serde_json::Value = serde_json::from_slice(&serde_json::to_vec(&json(&whole)).unwrap()).unwrap();
        let mut b = json(&light);
        for i in b["images"].as_array().cloned().unwrap_or_default() {
            let Some(view) = i["bufferView"].as_u64() else { continue };
            assert_eq!(b["bufferViews"][view as usize]["byteLength"], PIXEL.len(), "{}", file.display());
            seen += 1;
        }
        for j in [&mut a, &mut b] {
            j.as_object_mut().unwrap().remove("images");
            j.as_object_mut().unwrap().remove("bufferViews");
        }
        assert_eq!(a, b, "{}: the rest is as it was", file.display());
    }
    assert!(seen > 0, "no body has a picture in it");
    let image = Image::from_buffer(
        &PIXEL,
        bevy::image::ImageType::MimeType("image/png"),
        bevy::image::CompressedImageFormats::NONE,
        true,
        default(),
        default(),
    );
    assert_eq!(image.unwrap().size(), UVec2::ONE);
}
