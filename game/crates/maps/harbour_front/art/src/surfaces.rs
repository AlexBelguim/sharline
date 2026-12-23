//! What the kit draws in code (roads, quays, floors, walls, roofs, steel, leaves) in textured materials, beside the
//! modelled pieces: `assets/maps/harbour_front/surfaces.py` paints one set of near-white tiles, and each [`Paint`]
//! tints the tile it is made of. Until every picture is in (and if one is missing) the cel material stays.
use super::*;
use crate::harbour::mesh::{Part, hash01};
use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageAddressMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor};
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::render::render_resource::TextureFormat;
use bevy::tasks::{AsyncComputeTaskPool, Task, block_on, futures_lite::future};

const DIR: &str = "textures/harbour";

/// The tiles: their file, metres a repeat, and the albedo's mean (a tint is divided by it, so a paint keeps its colour).
const TILES: [(&str, f32, f32); 13] = [
    ("asphalt", 4.0, 0.84),
    ("slab", 4.0, 0.89),
    ("floor", 4.0, 0.88),
    ("wall", 3.0, 0.92),
    ("cast", 3.0, 0.87),
    ("sheet", 3.0, 0.92),
    ("roof", 3.0, 0.89),
    ("leaves", 1.5, 0.78),
    ("bark", 1.5, 0.81),
    ("paint", 2.0, 0.92),
    ("metal", 2.0, 0.90),
    ("wood", 2.0, 0.88),
    ("soft", 2.0, 0.92),
];

/// The tile a paint is drawn with; None leaves it to the cel material (water, glass, lamps, lines of light, grass).
fn tile(paint: Paint) -> Option<&'static str> {
    use Paint::*;
    Some(match paint {
        Asphalt | AsphaltPatch => "asphalt",
        Apron | QuayCap => "slab",
        ShedFloor => "floor",
        Concrete | Plinth | Rock => "cast",
        Render | HouseCream | Trim => "wall",
        Cladding | CladdingRib | RollerDoor | HullBlue | Fence | FencePost => "sheet",
        Roof | Deck => "roof",
        RoofTerracotta | RoofTeal => "sheet",
        Leaf | LeafDark | LeafLight | Blossom | Pine | PineLight => "leaves",
        Trunk | Bark => "bark",
        Steel | SteelDark | Rail | Brass => "metal",
        Wood | WoodDark | Mahogany => "wood",
        Cardboard | Wrap | Rubber | Foam => "soft",
        Box(_) | BoxFrame(_) | BoxGroove(_) | CraneYellow | Hazard | CabWhite | WindowFrame | Door | DoorDark
        | RackBlue | RackOrange | ForkliftBody | SignTeal | SignCoral | HullRed | ShipWhite | Funnel | StsBlue
        | Olive | OliveDark | LineWhite | LineYellow | TailRed | SpawnA | SpawnB => "paint",
        _ => return None,
    })
}

/// The paint's colour here: the kit's, some of them faded a little (they were mixed for flat colour).
fn tint(paint: Paint) -> [u8; 3] {
    match paint {
        Paint::Cladding => [190, 122, 94],
        Paint::CladdingRib => [166, 102, 78],
        Paint::Trim => [214, 208, 194],
        Paint::Render => [222, 214, 196],
        Paint::HouseCream => [224, 212, 186],
        Paint::Concrete => [186, 181, 170],
        Paint::Plinth => [142, 139, 132],
        Paint::Asphalt => [104, 107, 114],
        Paint::AsphaltPatch => [88, 91, 99],
        Paint::Apron => [184, 178, 163],
        Paint::ShedFloor => [162, 156, 144],
        Paint::LineWhite => [218, 215, 204],
        p => p.srgb(),
    }
}

/// Longest edge a ground face keeps: its corners carry the wide stains that hide the tile's repeat.
const FACE: f32 = 3.5;

fn wide(paint: Paint) -> bool {
    matches!(paint, Paint::Asphalt | Paint::Apron | Paint::ShedFloor)
}

/// A slow, wide mottle over the ground, 0.86 to 1.06.
fn mottle(p: Vec3) -> f32 {
    let at = |s: f32, salt: u32| {
        let (x, y) = (p.x / s, p.z / s);
        let (i, j) = (x.floor(), y.floor());
        let (f, g) = (x - i, y - j);
        let (f, g) = (f * f * (3.0 - 2.0 * f), g * g * (3.0 - 2.0 * g));
        let h = |a: f32, b: f32| hash01(i + a, j + b, salt);
        let (low, high) = (h(0.0, 0.0).lerp(h(1.0, 0.0), f), h(0.0, 1.0).lerp(h(1.0, 1.0), f));
        low.lerp(high, g)
    };
    0.86 + 0.12 * at(17.0, 31) + 0.08 * at(6.0, 32)
}

/// The part's faces laid flat on the tile in world metres, with tangents to match.
fn mesh(paint: Paint, part: Part, metres: f32) -> Mesh {
    let (mut pos, mut nor, mut idx) = (part.positions, part.normals, part.indices);
    if wide(paint) {
        (pos, nor, idx) = split(pos, nor, idx);
    }
    let mut uv = Vec::with_capacity(pos.len());
    let mut tan = Vec::with_capacity(pos.len());
    let mut col = Vec::with_capacity(pos.len());
    for (p, n) in pos.iter().zip(&nor) {
        let (p, n) = (Vec3::from(*p), Vec3::from(*n));
        let a = n.abs();
        let (u, v, t) = if a.y >= a.x.max(a.z) * 0.9 {
            (p.x, p.z * n.y.signum(), Vec3::X)
        } else if a.x > a.z {
            (-p.z * n.x.signum(), -p.y, Vec3::NEG_Z * n.x.signum())
        } else {
            (p.x * n.z.signum(), -p.y, Vec3::X * n.z.signum())
        };
        uv.push([u / metres, v / metres]);
        let t = (t - n * n.dot(t)).normalize_or(Vec3::X);
        tan.push([t.x, t.y, t.z, 1.0]);
        let k = if wide(paint) { mottle(p) } else { 1.0 };
        col.push([k, k, k, 1.0]);
    }
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, nor)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
        .with_inserted_attribute(Mesh::ATTRIBUTE_TANGENT, tan)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, col)
        .with_inserted_indices(Indices::U32(idx))
}

type Faces = (Vec<[f32; 3]>, Vec<[f32; 3]>, Vec<u32>);

/// Halves the longest edge of every face until none is over [`FACE`] (two faces halve a shared edge at the same point).
fn split(pos: Vec<[f32; 3]>, nor: Vec<[f32; 3]>, idx: Vec<u32>) -> Faces {
    let (mut p, mut n, mut out) = (pos, nor, Vec::with_capacity(idx.len()));
    let mut made: HashMap<(u32, u32), u32> = HashMap::new();
    let mut todo: Vec<[u32; 3]> = idx.chunks_exact(3).map(|t| [t[0], t[1], t[2]]).collect();
    while let Some(t) = todo.pop() {
        let at = |i: u32| Vec3::from(p[i as usize]);
        let (k, long) = (0..3)
            .map(|k| (k, at(t[k]).distance(at(t[(k + 1) % 3]))))
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .expect("a triangle has three edges");
        if long <= FACE {
            out.extend(t);
            continue;
        }
        let (a, b, c) = (t[k], t[(k + 1) % 3], t[(k + 2) % 3]);
        let mid = *made.entry((a.min(b), a.max(b))).or_insert_with(|| {
            p.push(((Vec3::from(p[a as usize]) + Vec3::from(p[b as usize])) / 2.0).to_array());
            n.push(n[a as usize]);
            (p.len() - 1) as u32
        });
        todo.push([a, mid, c]);
        todo.push([mid, b, c]);
    }
    (p, n, out)
}

/// A mesh that wears the cel material until its tile is in.
#[derive(Component)]
pub(super) struct Surfaced(Paint);

/// Takes what is drawn with a tile out of `art` and spawns it, still in the cel material.
pub(super) fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<CelMaterial>,
    mats: &mut HashMap<Paint, Handle<CelMaterial>>,
    cel: CelUniform,
    root: Entity,
    name: &str,
    art: &mut ArtMesh,
    shadows: bool,
) {
    let paints: Vec<Paint> = art.parts.keys().copied().filter(|&p| tile(p).is_some()).collect();
    for paint in paints {
        let Some(part) = art.parts.remove(&paint) else { continue };
        // a blend skirt fades out by its weights, which only the cel material reads
        let (solid, skirt) = part.split_skirts();
        if !skirt.indices.is_empty() {
            art.parts.insert(paint, skirt);
        }
        if solid.indices.is_empty() {
            continue;
        }
        let metres = TILES.iter().find(|t| Some(t.0) == tile(paint)).map_or(3.0, |t| t.1);
        let m = mats.entry(paint).or_insert_with(|| materials.add(material(paint, cel))).clone();
        let mut e = commands.spawn((
            Name::new(format!("{name}: {paint:?}")),
            Surfaced(paint),
            Mesh3d(meshes.add(mesh(paint, solid, metres))),
            MeshMaterial3d(m),
            Transform::default(),
            ChildOf(root),
        ));
        if !shadows {
            e.insert(NotShadowCaster);
        }
    }
}

/// The tiles' pictures, one after another: loaded, their mip levels made off the main thread, then in use.
#[derive(Resource)]
pub(super) struct Tiles {
    /// The files, colour first, then relief and roughness, per tile.
    files: Vec<Handle<Image>>,
    work: Vec<Option<Task<Image>>>,
    done: Vec<Option<Handle<Image>>>,
    materials: HashMap<Paint, Handle<StandardMaterial>>,
}

const MAPS: [&str; 3] = ["albedo", "relief", "surface"];

pub(super) fn load(
    mut commands: Commands,
    tiles: Option<Res<Tiles>>,
    new: Query<(), Added<Surfaced>>,
    server: Res<AssetServer>,
) {
    if tiles.is_some() || new.is_empty() {
        return;
    }
    let files: Vec<Handle<Image>> = TILES
        .iter()
        .flat_map(|t| MAPS.map(|m| (t.0, m)))
        .map(|(t, m)| {
            server
                .load_builder()
                .with_settings(move |s: &mut ImageLoaderSettings| s.is_srgb = m == "albedo")
                .load(format!("{DIR}/{t}_{m}.png"))
        })
        .collect();
    let n = files.len();
    commands.insert_resource(Tiles {
        files,
        work: (0..n).map(|_| None).collect(),
        done: vec![None; n],
        materials: HashMap::new(),
    });
}

pub(super) fn finish(tiles: Option<ResMut<Tiles>>, mut images: ResMut<Assets<Image>>) {
    let Some(mut t) = tiles else { return };
    if t.done.iter().all(Option::is_some) {
        return;
    }
    let t = &mut *t;
    for i in 0..t.files.len() {
        if t.done[i].is_some() {
            continue;
        }
        if let Some(task) = &mut t.work[i] {
            if let Some(image) = block_on(future::poll_once(task)) {
                t.done[i] = Some(images.add(image));
                t.work[i] = None;
            }
        } else if let Some(image) = images.remove(&t.files[i]) {
            let srgb = i % MAPS.len() == 0;
            t.work[i] = Some(AsyncComputeTaskPool::get().spawn(async move { with_mips(image, srgb) }));
        }
    }
}

/// Gives every mesh its tile once all of them are in.
pub(super) fn dress(
    mut commands: Commands,
    tiles: Option<ResMut<Tiles>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    waiting: Query<(Entity, &Surfaced), With<MeshMaterial3d<CelMaterial>>>,
) {
    let Some(mut t) = tiles else { return };
    if waiting.is_empty() || !t.done.iter().all(Option::is_some) {
        return;
    }
    for (e, &Surfaced(paint)) in &waiting {
        let Some(i) = TILES.iter().position(|x| Some(x.0) == tile(paint)) else { continue };
        let map = |m: usize| t.done[i * MAPS.len() + m].clone();
        let (albedo, relief, surface) = (map(0), map(1), map(2));
        let made = t.materials.entry(paint).or_insert_with(|| {
            let [r, g, b] = tint(paint);
            let c = Color::srgb_u8(r, g, b).to_linear() / TILES[i].2.powf(2.2);
            materials.add(StandardMaterial {
                base_color: c.with_alpha(1.0).into(),
                base_color_texture: albedo,
                normal_map_texture: relief,
                metallic_roughness_texture: surface,
                metallic: 1.0,
                perceptual_roughness: 1.0,
                reflectance: 0.35,
                depth_bias: paint.layer() as f32 * crate::harbour::DEPTH_BIAS_STEP,
                ..default()
            })
        });
        commands.entity(e).remove::<MeshMaterial3d<CelMaterial>>().insert(MeshMaterial3d(made.clone()));
    }
}

/// The image with its mip levels behind it and a repeating, anisotropic sampler (a PNG has no levels, and a tile
/// without them shimmers).
fn with_mips(mut image: Image, srgb: bool) -> Image {
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        anisotropy_clamp: 8,
        ..ImageSamplerDescriptor::linear()
    });
    image.asset_usage = RenderAssetUsages::RENDER_WORLD;
    let (w, h) = (image.width() as usize, image.height() as usize);
    let whole = image.data.as_ref().is_some_and(|d| d.len() == w * h * 4);
    if !whole || image.texture_descriptor.mip_level_count != 1 {
        return image;
    }
    let Some(base) = image.data.take() else { return image };
    let (data, levels) = levels(base, w, h, srgb);
    image.data = Some(data);
    image.texture_descriptor.mip_level_count = levels;
    image
}

fn levels(mut all: Vec<u8>, mut w: usize, mut h: usize, srgb: bool) -> (Vec<u8>, u32) {
    // light adds up in linear, so colour is averaged there; 12 bits hold it
    let up: Vec<u32> = (0..256)
        .map(|v| if srgb { (Color::srgb_u8(v as u8, 0, 0).to_linear().red * 4095.0).round() as u32 } else { v * 16 })
        .collect();
    let down: Vec<u8> = (0..4096)
        .map(|v| {
            if srgb {
                (Color::linear_rgb(v as f32 / 4095.0, 0.0, 0.0).to_srgba().red * 255.0).round() as u8
            } else {
                (v / 16) as u8
            }
        })
        .collect();
    let (mut from, mut n) = (0, 1);
    while w > 1 || h > 1 {
        let (nw, nh) = ((w / 2).max(1), (h / 2).max(1));
        let to = all.len();
        all.resize(to + nw * nh * 4, 255);
        let (old, new) = all.split_at_mut(to);
        let old = &old[from..];
        for y in 0..nh {
            for x in 0..nw {
                let (x0, y0) = ((x * 2).min(w - 1), (y * 2).min(h - 1));
                let (x1, y1) = ((x0 + 1).min(w - 1), (y0 + 1).min(h - 1));
                let four = [(x0, y0), (x1, y0), (x0, y1), (x1, y1)].map(|(x, y)| (y * w + x) * 4);
                let at = (y * nw + x) * 4;
                for c in 0..3 {
                    let sum: u32 = four.iter().map(|&p| up[old[p + c] as usize]).sum();
                    new[at + c] = down[(sum / 4) as usize];
                }
                new[at + 3] = (four.iter().map(|&p| old[p + 3] as u32).sum::<u32>() / 4) as u8;
            }
        }
        (from, w, h, n) = (to, nw, nh, n + 1);
    }
    (all, n)
}

/// The map's models bring their pictures without mip levels, and those shimmer too: made here, one picture a task.
#[derive(Resource, Default)]
pub(super) struct ModelPictures(Vec<(AssetId<Image>, Task<Image>)>);

pub(super) fn level_models(
    mut added: MessageReader<AssetEvent<Image>>,
    mut work: ResMut<ModelPictures>,
    server: Res<AssetServer>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for event in added.read() {
        let AssetEvent::Added { id } = *event else { continue };
        if !server.get_path(id).is_some_and(|p| p.path().starts_with("maps/harbour_front")) {
            continue;
        }
        let Some(image) = images.get(id) else { continue };
        let srgb = match image.texture_descriptor.format {
            TextureFormat::Rgba8UnormSrgb => true,
            TextureFormat::Rgba8Unorm => false,
            _ => continue,
        };
        let image = image.clone();
        work.0.push((id, AsyncComputeTaskPool::get().spawn(async move { with_mips(image, srgb) })));
    }
    let mut done = Vec::new();
    work.0.retain_mut(|(id, task)| match block_on(future::poll_once(task)) {
        Some(image) => {
            done.push((*id, image));
            false
        }
        None => true,
    });
    for (id, image) in done {
        if !images.contains(id) || images.insert(id, image).is_err() {
            continue;
        }
        // a material holds on to the picture it was made with until it changes itself
        let wears = |m: &StandardMaterial| {
            [&m.base_color_texture, &m.normal_map_texture, &m.metallic_roughness_texture, &m.emissive_texture]
                .iter()
                .any(|t| t.as_ref().is_some_and(|h| h.id() == id))
        };
        let stale: Vec<_> = materials.iter().filter(|(_, m)| wears(m)).map(|(id, _)| id).collect();
        for m in stale {
            materials.get_mut(m);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_tile_is_in_the_game() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../assets").join(DIR);
        for (t, m) in TILES.iter().flat_map(|t| MAPS.map(|m| (t.0, m))) {
            assert!(dir.join(format!("{t}_{m}.png")).is_file(), "{t}_{m}.png is missing: run surfaces.py");
        }
        let (_, layout) = vetf_map_harbour_front::build_art();
        let (art, ..) = meshes_and_boxes(&layout, false);
        let used = art.chunks.values().flat_map(|a| a.parts.keys()).filter_map(|&p| tile(p));
        for t in used {
            assert!(TILES.iter().any(|x| x.0 == t), "{t} is no tile");
        }
    }

    #[test]
    fn a_split_floor_covers_the_same_ground() {
        let p = vec![[0.0, 0.0, 0.0], [40.0, 0.0, 0.0], [40.0, 0.0, 11.0], [0.0, 0.0, 11.0]];
        let (p, n, i) = split(p, vec![[0.0, 1.0, 0.0]; 4], vec![0, 2, 1, 0, 3, 2]);
        assert_eq!(p.len(), n.len());
        let at = |i: u32| Vec3::from(p[i as usize]);
        let area: f32 = i.chunks(3).map(|t| (at(t[1]) - at(t[0])).cross(at(t[2]) - at(t[0])).y / 2.0).sum();
        assert!((area - 440.0).abs() < 0.01, "{area}");
        assert!(i.chunks(3).all(|t| (0..3).all(|k| at(t[k]).distance(at(t[(k + 1) % 3])) <= FACE)));
    }

    #[test]
    fn mip_levels_keep_an_even_colour() {
        let (all, n) = levels([200, 100, 50, 255].repeat(64), 8, 8, true);
        assert_eq!((n, all.len()), (4, (64 + 16 + 4 + 1) * 4));
        assert!(all.chunks(4).all(|c| c[0].abs_diff(200) < 2 && c[1].abs_diff(100) < 2 && c[2].abs_diff(50) < 2));
    }
}
