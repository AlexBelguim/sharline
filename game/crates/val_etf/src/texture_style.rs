//! The map texture style (DIRECTION_LOG 31): the vibrant texture set or the originals, switchable in game.
//!
//! - **Data.** `game/assets/data/look.ron` ([`LookData`]) lists the map families (Wervik, the extraction map, the
//!   Showhome v3 worksite), each with its `texture_style` and its (original folder, vibrant folder) pairs. A vibrant
//!   texture is a copy of an original under the same file name in the vibrant folder; the originals never change.
//! - **The player's switch.** Settings > Video > TEXTURE STYLE ([`TextureStyle`]): VIBRANT shows the vibrant copies of
//!   every family set to Vibrant, ORIGINAL shows every original.
//! - **The swap.** Materials keep their glTF image paths, so the style is applied to the loaded materials: every image
//!   a `StandardMaterial` or a foliage material uses from a family folder (base colour, normal, ORM, occlusion,
//!   emissive) is replaced by the image the style wants ([`LookData::styled`]), once that image has loaded, so
//!   nothing flickers; switching back swaps the originals back the same way. A texture without a vibrant copy keeps
//!   its original. The new image then gets its mips like any kit texture (the kit's and the extraction map's mip
//!   jobs). The ground arrays' albedo follows the same paths (`showhome_ground`).
//! - **Material colours.** Where a surface's colour is a glTF base colour factor over a shared neutral texture (the
//!   worksite's frames, guardrails, scaffold, fences, material stacks), a family's `material_colours` give those
//!   materials (by glTF name) their VIBRANT factor; ORIGINAL gives them back their own.

use crate::extraction::MipJobs;
use crate::foliage::FoliageMaterial;
use crate::settings::{Settings, TextureStyle};
use crate::showhome_kit::KitMipState;
use bevy::asset::AssetId;
use bevy::gltf::GltfMaterialName;
use bevy::image::{ImageAddressMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use serde::Deserialize;
use std::collections::{BTreeMap, HashMap, HashSet};

pub struct TextureStylePlugin;

impl Plugin for TextureStylePlugin {
    fn build(&self, app: &mut App) {
        let look = LookData::load();
        let families: Vec<String> =
            look.families.iter().map(|f| format!("{} ({:?})", f.name, f.texture_style)).collect();
        info!("texture style families: {}", families.join(", "));
        app.insert_resource(look)
            .init_resource::<Restyle>()
            .init_resource::<Recolour>()
            .add_systems(Update, (restyle_materials, recolour_materials));
    }
}

const EMBEDDED: &str = include_str!("../../../assets/data/look.ron");

/// `game/assets/data/look.ron`.
#[derive(Resource, Debug, Clone, Deserialize)]
pub struct LookData {
    pub families: Vec<LookFamily>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LookFamily {
    pub name: String,
    /// Vibrant: this family shows its vibrant copies when the player's TEXTURE STYLE is VIBRANT.
    pub texture_style: TextureStyle,
    /// (original folder, vibrant folder), asset paths.
    pub folders: Vec<(String, String)>,
    /// Base colour factors (linear RGB) some glTF materials take with VIBRANT, by material name.
    #[serde(default)]
    pub material_colours: BTreeMap<String, (f32, f32, f32)>,
}

/// A glTF material name without the `.001`-style suffix a duplicate gets in Blender.
fn base_name(name: &str) -> &str {
    name.rsplit_once('.')
        .filter(|(_, n)| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
        .map_or(name, |(b, _)| b)
}

/// An asset path in one form: forward slashes, no leading `./` (glTF image paths come back with `\` on Windows).
pub fn normalize(path: &str) -> String {
    let p = path.replace('\\', "/");
    p.strip_prefix("./").map(str::to_owned).unwrap_or(p)
}

/// `rest` of `path` below `folder` (a direct or deeper child), if it is in it.
fn below<'a>(path: &'a str, folder: &str) -> Option<&'a str> {
    path.strip_prefix(folder)?.strip_prefix('/').filter(|r| !r.is_empty())
}

impl LookData {
    pub fn embedded() -> LookData {
        ron::from_str(EMBEDDED).expect("game/assets/data/look.ron is valid")
    }

    /// look.ron from the data folder (tunable without a rebuild), else the built-in copy.
    pub fn load() -> LookData {
        let path = crate::config::assets_root().join("data/look.ron");
        match std::fs::read_to_string(&path).map(|text| ron::from_str(&text)) {
            Ok(Ok(d)) => d,
            Ok(Err(e)) => {
                error!("{} is invalid ({e}); using the built-in copy", path.display());
                Self::embedded()
            }
            Err(_) => Self::embedded(),
        }
    }

    /// The family a path belongs to, and the path's original and vibrant forms (whichever form it is in).
    pub fn forms(&self, path: &str) -> Option<(&LookFamily, String, String)> {
        let path = normalize(path);
        self.families.iter().find_map(|f| {
            f.folders.iter().find_map(|(orig, vib)| {
                let rest = below(&path, vib).or_else(|| below(&path, orig))?;
                Some((f, format!("{orig}/{rest}"), format!("{vib}/{rest}")))
            })
        })
    }

    /// The base colour a named glTF material takes under the player's style: its family's vibrant colour with
    /// VIBRANT (when the family is Vibrant), `None` for its own.
    pub fn material_colour(&self, name: &str, style: TextureStyle) -> Option<Color> {
        if style != TextureStyle::Vibrant {
            return None;
        }
        let name = base_name(name);
        self.families
            .iter()
            .filter(|f| f.texture_style == TextureStyle::Vibrant)
            .find_map(|f| f.material_colours.get(name))
            .map(|&(r, g, b)| Color::linear_rgb(r, g, b))
    }

    /// The path to show for `path` under the player's style: its vibrant copy when the style and the family are
    /// Vibrant and the copy `exists`, else its original. `None` for a path in no family (left as it is).
    pub fn styled(&self, path: &str, style: TextureStyle, exists: impl FnOnce(&str) -> bool) -> Option<String> {
        let (family, original, vibrant) = self.forms(path)?;
        let want_vibrant = style == TextureStyle::Vibrant && family.texture_style == TextureStyle::Vibrant;
        Some(if want_vibrant && exists(&vibrant) { vibrant } else { original })
    }
}

/// Whether an asset file is there (cached: the swap asks once per path).
fn exists(cache: &mut HashMap<String, bool>, path: &str) -> bool {
    *cache.entry(path.to_owned()).or_insert_with(|| crate::config::assets_root().join(path).is_file())
}

/// The player's style (VIBRANT when there are no settings yet, the default).
pub fn player_style(settings: Option<&Settings>) -> TextureStyle {
    settings.map_or(TextureStyle::Vibrant, |s| s.video.texture_style)
}

/// The path `path` should show now, `None` when it is in no family; `exists` caches file checks.
pub fn styled_path(
    look: &LookData,
    style: TextureStyle,
    cache: &mut HashMap<String, bool>,
    path: &str,
) -> Option<String> {
    look.styled(path, style, |p| exists(cache, p))
}

/// Load a map image the way the kit's are: sRGB for colour, linear for data, repeating.
pub fn load_styled_image(server: &AssetServer, path: String, srgb: bool) -> Handle<Image> {
    server
        .load_builder()
        .with_settings(move |s: &mut ImageLoaderSettings| {
            s.is_srgb = srgb;
            s.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
                address_mode_u: ImageAddressMode::Repeat,
                address_mode_v: ImageAddressMode::Repeat,
                ..ImageSamplerDescriptor::linear()
            });
        })
        .load(path)
}

/// A material's image slots.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Slot {
    Base,
    Normal,
    MetalRough,
    Occlusion,
    Emissive,
}

impl Slot {
    const ALL: [Slot; 5] = [Slot::Base, Slot::Normal, Slot::MetalRough, Slot::Occlusion, Slot::Emissive];

    fn srgb(self) -> bool {
        matches!(self, Slot::Base | Slot::Emissive)
    }

    fn get(self, m: &StandardMaterial) -> Option<&Handle<Image>> {
        match self {
            Slot::Base => m.base_color_texture.as_ref(),
            Slot::Normal => m.normal_map_texture.as_ref(),
            Slot::MetalRough => m.metallic_roughness_texture.as_ref(),
            Slot::Occlusion => m.occlusion_texture.as_ref(),
            Slot::Emissive => m.emissive_texture.as_ref(),
        }
    }

    fn set(self, m: &mut StandardMaterial, image: Handle<Image>) {
        let slot = match self {
            Slot::Base => &mut m.base_color_texture,
            Slot::Normal => &mut m.normal_map_texture,
            Slot::MetalRough => &mut m.metallic_roughness_texture,
            Slot::Occlusion => &mut m.occlusion_texture,
            Slot::Emissive => &mut m.emissive_texture,
        };
        *slot = Some(image);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Target {
    Standard(AssetId<StandardMaterial>),
    /// The base of a foliage material (the extraction map's leaves and impostors).
    Foliage(AssetId<FoliageMaterial>),
}

/// An image waiting to load before it goes into a material's slot.
struct Pending {
    target: Target,
    slot: Slot,
    image: Handle<Image>,
}

#[derive(Resource, Default)]
pub(crate) struct Restyle {
    /// The style the materials were last brought to.
    style: Option<TextureStyle>,
    exists: HashMap<String, bool>,
    pending: Vec<Pending>,
}

impl Restyle {
    /// Images still loading before they go into a material (`map_perf`'s tests wait for none).
    #[cfg(test)]
    pub(crate) fn pending(&self) -> usize {
        self.pending.len()
    }
}

/// Alpha-tested foliage keeps its coverage in every mip (the extraction map's tree cards: atlas, leaves, impostors).
fn alpha_cutoff(target: Target, slot: Slot, path: &str) -> Option<f32> {
    let tree = path.rsplit('/').next().is_some_and(|f| f.starts_with("tree_"));
    (slot == Slot::Base && (matches!(target, Target::Foliage(_)) || tree)).then_some(0.5)
}

/// Bring the materials to the player's style: all of them when the style changes, new ones as they are added.
#[allow(clippy::too_many_arguments)]
fn restyle_materials(
    look: Res<LookData>,
    settings: Option<Res<Settings>>,
    server: Res<AssetServer>,
    mut state: ResMut<Restyle>,
    mut standard_events: MessageReader<AssetEvent<StandardMaterial>>,
    mut foliage_events: MessageReader<AssetEvent<FoliageMaterial>>,
    mut standards: ResMut<Assets<StandardMaterial>>,
    mut foliage: ResMut<Assets<FoliageMaterial>>,
    mut kit_mips: Option<ResMut<KitMipState>>,
    mut mips: Option<ResMut<MipJobs>>,
) {
    let style = player_style(settings.as_deref());
    let added = |e: &AssetEvent<StandardMaterial>| match e {
        AssetEvent::Added { id } | AssetEvent::LoadedWithDependencies { id } => Some(*id),
        _ => None,
    };
    let mut check: Vec<Target> = standard_events.read().filter_map(added).map(Target::Standard).collect();
    check.extend(foliage_events.read().filter_map(|e| match e {
        AssetEvent::Added { id } | AssetEvent::LoadedWithDependencies { id } => Some(Target::Foliage(*id)),
        _ => None,
    }));
    if state.style != Some(style) {
        state.style = Some(style);
        state.pending.clear();
        check = standards.ids().map(Target::Standard).chain(foliage.ids().map(Target::Foliage)).collect();
    }
    let Restyle { exists: cache, pending, .. } = &mut *state;
    let mut seen = HashSet::new();
    for target in check {
        if !seen.insert(target) {
            continue;
        }
        let material = match target {
            Target::Standard(id) => standards.get(id),
            Target::Foliage(id) => foliage.get(id).map(|m| &m.base),
        };
        let Some(material) = material else { continue };
        for slot in Slot::ALL {
            let Some(path) = slot.get(material).and_then(|h| h.path()).map(|p| normalize(&p.path().to_string_lossy()))
            else {
                continue;
            };
            let Some(want) = styled_path(&look, style, cache, &path) else { continue };
            if want == path {
                continue;
            }
            pending.retain(|p| !(p.target == target && p.slot == slot));
            pending.push(Pending { target, slot, image: load_styled_image(&server, want, slot.srgb()) });
        }
    }
    // Swap each image in once it has loaded (a failed load leaves the material as it is).
    let mut swapped = false;
    pending.retain(|p| {
        if server.load_state(p.image.id()).is_failed() {
            warn!("texture style: {:?} could not load; keeping the material's image", p.image.path());
            return false;
        }
        if !server.is_loaded_with_dependencies(p.image.id()) {
            return true;
        }
        let path = p.image.path().map(|a| normalize(&a.path().to_string_lossy())).unwrap_or_default();
        let cutoff = alpha_cutoff(p.target, p.slot, &path);
        match p.target {
            Target::Standard(id) => {
                if let Some(mut m) = standards.get_mut(id) {
                    p.slot.set(&mut m, p.image.clone());
                    if let Some(mips) = mips.as_deref_mut().filter(|j| j.materials.iter().any(|h| h.id() == id)) {
                        mips.want(&p.image, cutoff);
                    }
                }
            }
            Target::Foliage(id) => {
                if let Some(mut m) = foliage.get_mut(id) {
                    p.slot.set(&mut m.base, p.image.clone());
                    if let Some(mips) = mips.as_deref_mut().filter(|j| j.foliage.iter().any(|h| h.id() == id)) {
                        mips.want(&p.image, cutoff);
                    }
                }
            }
        }
        swapped = true;
        false
    });
    if swapped && let Some(kit) = kit_mips.as_deref_mut() {
        kit.rescan();
    }
}

/// The colours [`recolour_materials`] changed, with each material's own (to give back with ORIGINAL).
#[derive(Resource, Default)]
struct Recolour {
    style: Option<TextureStyle>,
    originals: HashMap<AssetId<StandardMaterial>, Color>,
}

/// Bring the named materials' colours to the player's style: every mesh's when the style changes, new meshes' as
/// they spawn.
fn recolour_materials(
    look: Res<LookData>,
    settings: Option<Res<Settings>>,
    mut state: ResMut<Recolour>,
    added: Query<(&GltfMaterialName, &MeshMaterial3d<StandardMaterial>), Added<MeshMaterial3d<StandardMaterial>>>,
    all: Query<(&GltfMaterialName, &MeshMaterial3d<StandardMaterial>)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    if look.families.iter().all(|f| f.material_colours.is_empty()) {
        return;
    }
    let style = player_style(settings.as_deref());
    let switched = state.style != Some(style);
    state.style = Some(style);
    let meshes: Vec<_> = if switched { all.iter().collect() } else { added.iter().collect() };
    let mut seen = HashSet::new();
    for (name, handle) in meshes {
        let id = handle.id();
        if !seen.insert(id) {
            continue;
        }
        match look.material_colour(&name.0, style) {
            Some(colour) => {
                let Some(current) = materials.get(id).map(|m| m.base_color) else { continue };
                if current != colour {
                    state.originals.entry(id).or_insert(current);
                    if let Some(mut m) = materials.get_mut(id) {
                        m.base_color = colour;
                    }
                }
            }
            None => {
                if let Some(own) = state.originals.remove(&id)
                    && let Some(mut m) = materials.get_mut(id)
                {
                    m.base_color = own;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn look() -> LookData {
        LookData::embedded()
    }

    /// The deployed look.ron parses, matches the built-in copy, and names the three families.
    #[test]
    fn the_look_data_parses() {
        let text = std::fs::read_to_string(crate::config::assets_root().join("data/look.ron")).unwrap();
        let file: LookData = ron::from_str(&text).unwrap();
        let names: Vec<_> = file.families.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(names, ["wervik", "extraction", "worksite"]);
        assert_eq!(look().families.len(), file.families.len());
        for f in &file.families {
            assert!(!f.folders.is_empty(), "{}", f.name);
            for (orig, vib) in &f.folders {
                assert_ne!(orig, vib);
                assert!(crate::config::assets_root().join(orig).is_dir(), "{orig}");
            }
        }
    }

    /// The (width, height) of a PNG, from its header.
    fn png_size(path: &Path) -> (u32, u32) {
        let bytes = std::fs::read(path).unwrap();
        assert_eq!(&bytes[1..4], b"PNG", "{} is a PNG (not an LFS pointer)", path.display());
        let be = |i: usize| u32::from_be_bytes(bytes[i..i + 4].try_into().unwrap());
        (be(16), be(20))
    }

    /// Every vibrant file is a copy of an original: the original exists, under the same name, with the same size
    /// (the ground array's layers line up; a material's UVs read the same texels).
    #[test]
    fn every_vibrant_file_has_an_original() {
        let root = crate::config::assets_root();
        let mut count = 0;
        for f in &look().families {
            for (orig, vib) in &f.folders {
                let Ok(dir) = std::fs::read_dir(root.join(vib)) else { continue };
                for entry in dir.flatten() {
                    let name = entry.file_name().to_string_lossy().into_owned();
                    if !name.ends_with(".png") && !name.ends_with(".jpg") {
                        continue;
                    }
                    let original = root.join(orig).join(&name);
                    assert!(original.is_file(), "{vib}/{name} has no original {orig}/{name}");
                    if name.ends_with(".png") {
                        assert_eq!(png_size(&entry.path()), png_size(&original), "{vib}/{name}");
                    }
                    count += 1;
                }
            }
        }
        assert!(count > 100, "the vibrant set is deployed ({count} files)");
    }

    /// The style maps a path both ways: VIBRANT takes an original to its copy, ORIGINAL takes a copy back; a path
    /// already in the wanted form stays; Windows separators are understood.
    #[test]
    fn switching_maps_the_paths_both_ways() {
        let l = look();
        let yes = |_: &str| true;
        let o = "maps/wervik/textures/wv_brick_red_flemish.png";
        let v = "maps/wervik/textures_vibrant/wv_brick_red_flemish.png";
        assert_eq!(l.styled(o, TextureStyle::Vibrant, yes).as_deref(), Some(v));
        assert_eq!(l.styled(v, TextureStyle::Original, yes).as_deref(), Some(o));
        assert_eq!(l.styled(v, TextureStyle::Vibrant, yes).as_deref(), Some(v));
        assert_eq!(l.styled(o, TextureStyle::Original, yes).as_deref(), Some(o));
        let win = "maps\\wervik\\textures\\wv_brick_red_flemish.png";
        assert_eq!(l.styled(win, TextureStyle::Vibrant, yes).as_deref(), Some(v));
        let arr = "maps/wervik/ground_arrays/albedo_array.png";
        assert_eq!(
            l.styled(arr, TextureStyle::Vibrant, yes).as_deref(),
            Some("maps/wervik/ground_arrays_vibrant/albedo_array.png")
        );
        let (family, orig, vib) = l.forms("maps/extraction/textures_vibrant/meadow_normal.png").unwrap();
        assert_eq!(family.name, "extraction");
        assert_eq!(orig, "maps/extraction/textures/meadow_normal.png");
        assert_eq!(vib, "maps/extraction/textures_vibrant/meadow_normal.png");
        // a texture of no family is left alone; a folder name is not a prefix match
        assert_eq!(l.styled("maps/showhome/textures/v2/asphalt.png", TextureStyle::Vibrant, yes), None);
        assert_eq!(l.styled("maps/wervik/textures_old/x.png", TextureStyle::Vibrant, yes), None);
        assert_eq!(l.styled("maps/wervik/textures", TextureStyle::Vibrant, yes), None);
    }

    /// A texture without a vibrant copy shows its original under VIBRANT, also when asked for by its vibrant path.
    #[test]
    fn a_missing_vibrant_file_falls_back() {
        let l = look();
        let no = |_: &str| false;
        let o = "maps/showhome_v3/textures/d0d805ead64aa1c666760f1c.png";
        assert_eq!(l.styled(o, TextureStyle::Vibrant, no).as_deref(), Some(o));
        let v = "maps/showhome_v3/textures_vibrant/d0d805ead64aa1c666760f1c.png";
        assert_eq!(l.styled(v, TextureStyle::Vibrant, no).as_deref(), Some(o));
        // with the real files: the Showhome core's own concrete has no copy (the reference stays as it is)
        let mut cache = HashMap::new();
        assert_eq!(styled_path(&l, TextureStyle::Vibrant, &mut cache, o).as_deref(), Some(o));
        let deployed = "maps/wervik/textures/wv_roof_pantile.png";
        assert_eq!(
            styled_path(&l, TextureStyle::Vibrant, &mut cache, deployed).as_deref(),
            Some("maps/wervik/textures_vibrant/wv_roof_pantile.png")
        );
    }

    /// A family set to Original in look.ron keeps its originals under VIBRANT.
    #[test]
    fn a_family_set_to_original_stays_original() {
        let mut l = look();
        for f in &mut l.families {
            if f.name == "extraction" {
                f.texture_style = TextureStyle::Original;
            }
        }
        let o = "maps/extraction/textures/meadow.png";
        assert_eq!(l.styled(o, TextureStyle::Vibrant, |_| true).as_deref(), Some(o));
        let w = "maps/wervik/textures/wv_roof_slate.png";
        assert_eq!(
            l.styled(w, TextureStyle::Vibrant, |_| true).as_deref(),
            Some("maps/wervik/textures_vibrant/wv_roof_slate.png")
        );
    }

    /// The player's TEXTURE STYLE defaults to VIBRANT, and without settings the style is VIBRANT too.
    #[test]
    fn the_default_style_is_vibrant() {
        assert_eq!(crate::settings::embedded().defaults.video.texture_style, TextureStyle::Vibrant);
        assert_eq!(player_style(None), TextureStyle::Vibrant);
        let mut s = crate::settings::embedded().defaults.clone();
        s.video.texture_style = TextureStyle::Original;
        assert_eq!(player_style(Some(&s)), TextureStyle::Original);
    }

    /// The worksite's named materials take their vibrant colour with VIBRANT only (a Blender duplicate's `.001`
    /// suffix is the same material), and never when their family is set to Original.
    #[test]
    fn material_colours_follow_the_style() {
        let l = look();
        let c = l.material_colour("M_V3_ExtensionTimber", TextureStyle::Vibrant).expect("a vibrant colour");
        assert!(c.to_linear().red > c.to_linear().blue, "safety yellow");
        assert_eq!(l.material_colour("M_V3_ExtensionTimber.001", TextureStyle::Vibrant), Some(c));
        assert_eq!(l.material_colour("M_V3_ExtensionTimber", TextureStyle::Original), None);
        assert_eq!(l.material_colour("M_SH_FibreCementPaintedFace", TextureStyle::Vibrant), None, "the core stays");
        let mut off = l.clone();
        for f in &mut off.families {
            f.texture_style = TextureStyle::Original;
        }
        assert_eq!(off.material_colour("M_V3_ExtensionTimber", TextureStyle::Vibrant), None);
        assert_eq!(base_name("M_A.002"), "M_A");
        assert_eq!(base_name("M_A.B"), "M_A.B");
        assert_eq!(base_name("M_A"), "M_A");
    }

    #[test]
    fn tree_cards_keep_their_alpha_coverage() {
        let t = Target::Standard(AssetId::default());
        assert_eq!(alpha_cutoff(t, Slot::Base, "maps/extraction/textures_vibrant/tree_atlas.png"), Some(0.5));
        assert_eq!(alpha_cutoff(t, Slot::Base, "maps/extraction/textures_vibrant/meadow.png"), None);
        assert_eq!(alpha_cutoff(t, Slot::Normal, "maps/extraction/textures_vibrant/tree_leaves_normal.png"), None);
        let f = Target::Foliage(AssetId::default());
        assert_eq!(alpha_cutoff(f, Slot::Base, "maps/extraction/textures_vibrant/x.png"), Some(0.5));
    }
}
