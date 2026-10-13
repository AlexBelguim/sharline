//! The extraction map, LANDFALL VALLEY (`design/maps/extraction/`; id `extraction`): a whole map on a 1.5 x 1.3 km
//! height field.
//!
//! Everything is data under `game/assets/maps/extraction/` (built by `assets/maps/extraction/src/`), so the host and
//! every client build the same [`Level`] from the same files; the height and land-cover files carry a SHA-256 in
//! their header that the loader checks. The level's collision is:
//! - the terrain: a [`Heightfield`] (1 m grid, u16 heights), solid below its surface;
//! - `collision.json`: convex volumes for the crossings, the underpass, the highway furniture, the POI greyboxes,
//!   hedgerows, hay, pylons, fences and the river clips (the CollisionDocument format of the build mode);
//! - the real Showhome v3 (core + extension, `showhome_full` with its placements, props and foliage), loaded by
//!   its own loader ([`crate::maps::showhome_v3`]) straight from its folder, in the world frame: the Showhome area of
//!   the terrain is that kit's footprint, flattened to its level, with holes over its basement and pits. Updates to
//!   the kit show up here without copying anything;
//! - tree trunks (solid) and canopies (bullets and sight only), made from `vegetation.json` and the tree kit's
//!   `trees/species.json`;
//! - the editable markers in `placements.ron`: spawns (FFA pool), extracts and the map's bounds (player clips).
//!
//! The level is played with the FFA (or TDM) rules like any other map; the map has no rules of its own yet.

use crate::build_mode::collision::{CollisionDocument, ConvexVolume, design_to_bevy};
use crate::build_mode::{BuildError, Placements};
use crate::interact::{DoorMotion, DoorPiece, DoorSpec};
use crate::level::{Level, SpawnPoint};
use crate::maps::showhome_v3::{self, CorePreview, brush};
use crate::movement::collision::{Brush, BrushKind, CollisionWorld, Heightfield, Look, Phys, Plane, SKIN, TerrainRef};
use glam::Vec3;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::fs;
use std::path::Path;
use std::sync::Arc;

/// The id stays `extraction` (saves, tests and the build tools); players see [`TITLE`].
pub const MAP_ID: &str = "extraction";
/// LANDFALL VALLEY (DIRECTION_LOG 38): where the colonists made landfall.
pub const TITLE: &str = "Landfall Valley (WIP)";

/// Whether a map name means this map.
pub fn is_extraction(name: &str) -> bool {
    name.trim().eq_ignore_ascii_case(MAP_ID)
}

#[derive(Debug, Clone, Deserialize)]
pub struct Sun {
    pub azimuth_deg: f32,
    pub elevation_deg: f32,
    pub linear_rgb: [f32; 3],
    pub illuminance: f32,
}

/// `map_manifest.json`: the files the map is made of, and its look.
#[derive(Debug, Clone, Deserialize)]
pub struct Manifest {
    pub map_id: String,
    pub title: String,
    pub terrain: String,
    pub kit_scenes: Vec<String>,
    pub collision: String,
    /// The Showhome v3 variant dropped into the Showhome slot (`showhome_full`), if any.
    #[serde(default)]
    pub showhome_v3: Option<String>,
    pub vegetation: String,
    pub tree_kit: String,
    pub species: String,
    pub placements: String,
    pub play_bounds_design: [f32; 4],
    pub kill_z: f32,
    pub sun: Sun,
    pub camera_far_m: f32,
    pub shadow_reach_m: f32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct HeightFile {
    pub file: String,
    pub offset_m: f32,
    pub scale_m: f32,
    pub hole: u16,
    pub sha256: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CoverFile {
    pub file: String,
    pub sha256: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Water {
    pub bank_top: f32,
    pub upstream: f32,
    pub downstream: f32,
    pub weir_s: f32,
}

/// A land-cover family: one terrain material (texture, repeat, roughness); `rows` = its UVs follow crop rows.
#[derive(Debug, Clone, Deserialize)]
pub struct Family {
    pub id: String,
    pub texture: String,
    pub repeat_m: f32,
    pub roughness: f32,
    pub rows: bool,
}

/// A land-cover class: its family, the tint over the family texture and its physical material.
#[derive(Debug, Clone, Deserialize)]
pub struct CoverClass {
    pub id: u8,
    pub name: String,
    pub family: String,
    pub tint: [f32; 3],
    pub phys: String,
}

/// A deck of `terrain.json` (DIRECTION_LOG 38): a bridge, the weir or the overpass, with its two ends (design x, y)
/// where its road meets it, its top (walking level) at each end, its half width and the road that runs onto it. The
/// terrain at each end is the deck's level, so road, bank and deck meet without a step.
#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct Deck {
    #[serde(default)]
    pub road: Option<String>,
    pub a: [f32; 2],
    pub b: [f32; 2],
    pub top: [f32; 2],
    pub half_w: f32,
}

/// `terrain/terrain.json`.
#[derive(Debug, Clone, Deserialize)]
pub struct TerrainHeader {
    pub origin: [f32; 2],
    pub cell_m: f32,
    pub nx: usize,
    pub ny: usize,
    pub height: HeightFile,
    pub cover: CoverFile,
    pub playable: [f32; 4],
    /// The Showhome v3 area flattened to the kit's ground level (design rect x0, y0, x1, y1).
    #[serde(default)]
    pub showhome_flat: [f32; 4],
    pub water: Water,
    pub dike_crest: f32,
    /// The decks by crossing id (C1, C2, C3, O1).
    #[serde(default)]
    pub crossings: std::collections::BTreeMap<String, Deck>,
    pub families: Vec<Family>,
    pub classes: Vec<CoverClass>,
}

impl TerrainHeader {
    /// Crop rows run at -60 degrees on a quad with this bit set in its cover byte, else at +60.
    pub const ROW_BIT: u8 = 0x80;

    pub fn class(&self, cover: u8) -> Option<&CoverClass> {
        self.classes.iter().find(|c| c.id == cover & 0x1F)
    }

    pub fn family_index(&self, id: &str) -> Option<usize> {
        self.families.iter().position(|f| f.id == id)
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct Lods {
    pub lod0_end_m: f32,
    pub lod1_end_m: f32,
    pub shrub_lod0_end_m: f32,
    pub shrub_lod1_end_m: f32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TreeCollision {
    pub trunk_r: f32,
    pub trunk_h: f32,
    /// The trunk where its bark is: `[z0, z1, r, x, y]` pieces up the bole (tree-local design metres: x east,
    /// y north before the plant's yaw; r to the faces of an octagon). Empty: one `trunk_r` x `trunk_h` octagon.
    #[serde(default)]
    pub trunk: Vec<[f32; 5]>,
    pub canopy_r: f32,
    pub canopy_z: [f32; 2],
    pub canopy_phys: String,
}

/// One tree kit variant (`trees/species.json`): its meshes are `<id>_LOD0`, `<id>_LOD1` and `<id>_IMP`.
#[derive(Debug, Clone, Deserialize)]
pub struct TreeVariant {
    pub id: String,
    pub species: String,
    pub shrub: bool,
    pub height: f32,
    pub impostor_size: f32,
    pub lod0_tris: u32,
    /// Of `lod0_tris`, the leaf cards (`<id>_LEAVES`; 0 for a bare snag).
    #[serde(default)]
    pub leaves_tris: u32,
    pub lod1_tris: u32,
    pub imp_tris: u32,
    /// A cover tree (an old oak or beech, trunk 1.2-1.8 m across, placed at fight spots), for the AI and the
    /// sight-line tools.
    #[serde(default)]
    pub cover: bool,
    pub collision: TreeCollision,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Species {
    pub lod: Lods,
    pub variants: Vec<TreeVariant>,
}

/// One tree or shrub: variant (index into [`Species::variants`]), design position, yaw (degrees), scale, and
/// whether it collides.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Plant {
    pub variant: u16,
    pub pos: [f32; 3],
    pub yaw_deg: f32,
    pub scale: f32,
    pub collide: bool,
}

#[derive(Deserialize)]
struct VegetationFile {
    variants: Vec<String>,
    instances: Vec<[f64; 7]>,
}

/// The loaded map: the simulation's level plus what the game needs to draw it.
#[derive(Debug, Clone)]
pub struct ExtractionMap {
    pub level: Level,
    pub manifest: Manifest,
    pub terrain_header: TerrainHeader,
    pub terrain: Arc<Heightfield>,
    /// Land-cover byte per 1 m quad, `(ny - 1) x (nx - 1)`, row 0 = south.
    pub cover: Arc<Vec<u8>>,
    pub species: Species,
    pub plants: Vec<Plant>,
    pub placements: Placements,
    /// The Showhome v3 kit in its slot, in the world frame (origin 0): what the game draws there (kit scenes,
    /// props, foliage), and whose collision is part of [`Self::level`].
    pub showhome: Option<CorePreview>,
    /// Counts for the load log: (brushes from the kit files and Showhome v3, tree brushes).
    pub brush_counts: (usize, usize),
}

fn read(path: &Path) -> Result<Vec<u8>, BuildError> {
    fs::read(path).map_err(|e| BuildError::Missing(format!("{}: {e}", path.display())))
}

fn json<T: for<'de> Deserialize<'de>>(path: &Path) -> Result<T, BuildError> {
    serde_json::from_slice(&read(path)?).map_err(|e| BuildError::Invalid(format!("{}: {e}", path.display())))
}

fn checked(path: &Path, sha: &str) -> Result<Vec<u8>, BuildError> {
    let bytes = read(path)?;
    let got: String = Sha256::digest(&bytes).iter().map(|b| format!("{b:02x}")).collect();
    if !got.eq_ignore_ascii_case(sha) {
        return Err(BuildError::Invalid(format!("{} does not match its header's sha256", path.display())));
    }
    Ok(bytes)
}

/// Loads the extraction map from `assets_root` (the game's `assets/` folder).
pub fn load(assets_root: &Path) -> Result<ExtractionMap, BuildError> {
    let folder = assets_root.join("maps").join(MAP_ID);
    let manifest: Manifest = json(&folder.join("map_manifest.json"))?;
    let header: TerrainHeader = json(&folder.join(&manifest.terrain))?;
    let terrain_dir = folder.join(&manifest.terrain).parent().map(Path::to_path_buf).unwrap_or_else(|| folder.clone());
    let raw = checked(&terrain_dir.join(&header.height.file), &header.height.sha256)?;
    if raw.len() != header.nx * header.ny * 2 {
        return Err(BuildError::Invalid(format!(
            "terrain height file has {} bytes for {} x {}",
            raw.len(),
            header.nx,
            header.ny
        )));
    }
    let samples: Vec<u16> = raw.as_chunks::<2>().0.iter().map(|b| u16::from_le_bytes(*b)).collect();
    if header.height.hole != crate::movement::terrain::HOLE_U16 {
        return Err(BuildError::Invalid(format!(
            "terrain holes must be marked {}",
            crate::movement::terrain::HOLE_U16
        )));
    }
    let hf = Heightfield::from_u16(
        header.origin,
        header.cell_m,
        header.nx,
        header.ny,
        &samples,
        header.height.offset_m,
        header.height.scale_m,
    )
    .map_err(BuildError::Invalid)?;
    let cover = checked(&terrain_dir.join(&header.cover.file), &header.cover.sha256)?;
    if cover.len() != (header.nx - 1) * (header.ny - 1) {
        return Err(BuildError::Invalid("terrain cover file has the wrong size".into()));
    }
    let terrain = Arc::new(hf);
    let mut world = CollisionWorld::default();
    world.terrain = Some(TerrainRef(terrain.clone()));

    let volumes = CollisionDocument::load(&folder.join(&manifest.collision))?.in_bevy([0.0; 3])?;
    let (volumes, kit_doors) = kit_doors(volumes);
    for v in &volumes {
        world.push(brush(v));
    }
    let placements = Placements::load(&folder.join(&manifest.placements))?;
    let showhome = match &manifest.showhome_v3 {
        Some(variant) => Some(showhome_in_world(assets_root, variant, &placements)?),
        None => None,
    };
    if let Some(sh) = &showhome {
        for v in &sh.volumes {
            world.push(brush(v));
        }
        // Its own bounds (the campus walls of the standalone map) and TDM-only clips stay out of this map.
        for clip in sh
            .placements
            .player_clips
            .iter()
            .filter(|c| (c.mode == "all" || c.mode == "extraction") && !c.id.starts_with("full_bounds_"))
        {
            let a = Vec3::from_array(design_to_bevy(clip.min, sh.placements.origin).map(|v| v as f32));
            let b = Vec3::from_array(design_to_bevy(clip.max, sh.placements.origin).map(|v| v as f32));
            world.push(Brush::cuboid(a.min(b), a.max(b), BrushKind::PlayerClip));
        }
    }
    let file_brushes = world.brushes.len();

    let species: Species = json(&folder.join(&manifest.species))?;
    let veg: VegetationFile = json(&folder.join(&manifest.vegetation))?;
    let mut plants = Vec::with_capacity(veg.instances.len());
    for row in &veg.instances {
        let id = veg.variants.get(row[0] as usize).ok_or_else(|| BuildError::Invalid("vegetation variant".into()))?;
        let variant = species
            .variants
            .iter()
            .position(|v| &v.id == id)
            .ok_or_else(|| BuildError::Invalid(format!("tree variant {id} is not in the tree kit")))?;
        plants.push(Plant {
            variant: variant as u16,
            pos: [row[1] as f32, row[2] as f32, row[3] as f32],
            yaw_deg: row[4] as f32,
            scale: row[5] as f32,
            collide: row[6] != 0.0,
        });
    }
    for p in plants.iter().filter(|p| p.collide) {
        plant_brushes(&species.variants[p.variant as usize], p, &mut world);
    }
    let tree_brushes = world.brushes.len() - file_brushes;

    for clip in placements.player_clips.iter().filter(|c| c.mode == "all" || c.mode == "extraction") {
        let a = Vec3::from_array(design_to_bevy(clip.min, placements.origin).map(|v| v as f32));
        let b = Vec3::from_array(design_to_bevy(clip.max, placements.origin).map(|v| v as f32));
        world.push(Brush::cuboid(a.min(b), a.max(b), BrushKind::PlayerClip));
    }
    world.build_index();
    let mut level = Level {
        name: MAP_ID.into(),
        world,
        ziplines: vec![],
        spawns: vec![],
        kill_y: manifest.kill_z,
        doors: kit_doors,
    };
    level.pose_doors(&[]);
    level.spawns = spawns(&level.world, &placements);
    if level.spawns.is_empty() {
        return Err(BuildError::Invalid("the extraction map has no spawn on the ground".into()));
    }
    let cover = Arc::new(cover);
    Ok(ExtractionMap {
        level,
        manifest,
        terrain_header: header,
        terrain,
        cover,
        species,
        plants,
        placements,
        showhome,
        brush_counts: (file_brushes, tree_brushes),
    })
}

/// Loads a Showhome v3 variant with its own loader, then again with its placements moved to the world origin, so
/// its collision, props and foliage come out in this map's frame (its kit scenes are authored in that frame). The
/// map's own catalog props and loot spots (the water treatment plant's containers, `placements.ron`) ride along,
/// so the same machinery draws them and gives them collision.
fn showhome_in_world(assets_root: &Path, variant: &str, map: &Placements) -> Result<CorePreview, BuildError> {
    let mut placements = showhome_v3::load_with_placements(assets_root, variant, None)?.placements;
    placements.origin = [0.0; 3];
    let ours = |mode: &str| mode == "all" || mode == "extraction";
    placements.instances.extend(map.instances.iter().filter(|i| ours(&i.mode)).cloned());
    placements.loot_spots.extend(map.loot_spots.iter().filter(|l| ours(&l.mode)).cloned());
    showhome_v3::load_with_placements(assets_root, variant, Some(&placements))
}

/// A regular octagonal prism (faces on the axes and the diagonals), centred on Bevy (x, z), radius `r` to its faces.
fn octagon(x: f32, z: f32, r: f32, y0: f32, y1: f32, kind: BrushKind, look: Look) -> Brush {
    let s = std::f32::consts::FRAC_1_SQRT_2;
    let mut planes = Vec::with_capacity(10);
    for (nx, nz) in [(1.0, 0.0), (s, s), (0.0, 1.0), (-s, s), (-1.0, 0.0), (-s, -s), (0.0, -1.0), (s, -s)] {
        let normal = Vec3::new(nx, 0.0, nz);
        planes.push(Plane { normal, dist: normal.dot(Vec3::new(x, 0.0, z)) + r });
    }
    planes.push(Plane { normal: Vec3::Y, dist: y1 });
    planes.push(Plane { normal: Vec3::NEG_Y, dist: -y0 });
    Brush {
        planes,
        min: Vec3::new(x - r, y0, z - r),
        max: Vec3::new(x + r, y1, z + r),
        kind,
        look,
        ramp: None,
        phys: None,
    }
}

/// Where a tree-local design point `(lx, ly)` lands in Bevy (x, z) for plant `p` (turned by its yaw about Bevy
/// +Y, as the game turns its meshes, and scaled).
pub fn plant_local_to_bevy(p: &Plant, lx: f32, ly: f32) -> (f32, f32) {
    // tree-local Bevy (x, z) = (lx, -ly); rotated by yaw about +Y: x' = x cos + z sin, z' = -x sin + z cos
    let (s, c) = p.yaw_deg.to_radians().sin_cos();
    let (bx, bz) = (lx * p.scale, -ly * p.scale);
    (p.pos[0] + bx * c + bz * s, -p.pos[1] - bx * s + bz * c)
}

/// The octagons of a tree's trunk (solid wood: blocks bullets and players where the bark is), in Bevy space.
pub fn trunk_brushes(v: &TreeVariant, p: &Plant) -> Vec<Brush> {
    let c = &v.collision;
    let base = p.pos[2];
    if !c.trunk.is_empty() {
        return c
            .trunk
            .iter()
            .enumerate()
            .map(|(k, &[z0, z1, r, lx, ly])| {
                let (x, z) = plant_local_to_bevy(p, lx, ly);
                // the foot reaches into the ground, so slopes leave no gap under it
                let y0 = if k == 0 { base - 0.4 } else { base + z0 * p.scale };
                octagon(x, z, (r * p.scale).max(0.08), y0, base + z1 * p.scale, BrushKind::Solid, Look::Floor)
                    .with_phys(Phys::WoodThick)
            })
            .collect();
    }
    if c.trunk_r > 0.0 {
        let r = (c.trunk_r * p.scale).max(0.08);
        return vec![
            octagon(p.pos[0], -p.pos[1], r, base - 0.4, base + c.trunk_h * p.scale, BrushKind::Solid, Look::Floor)
                .with_phys(Phys::WoodThick),
        ];
    }
    Vec::new()
}

/// A tree's trunk (solid wood) and canopy (bullets and sight only), or a shrub's leaf volume.
fn plant_brushes(v: &TreeVariant, p: &Plant, world: &mut CollisionWorld) {
    let c = &v.collision;
    let (x, z, base) = (p.pos[0], -p.pos[1], p.pos[2]);
    for b in trunk_brushes(v, p) {
        world.push(b);
    }
    let r = c.canopy_r * p.scale;
    let (lo, hi) = (base + c.canopy_z[0] * p.scale, base + c.canopy_z[1] * p.scale);
    if r > 0.05 && hi - lo > 0.05 {
        let phys = Phys::from_id(&c.canopy_phys).unwrap_or(Phys::FoliageThin);
        world.push(octagon(x, z, r, lo, hi, BrushKind::BulletOnly, Look::Hedge).with_phys(phys));
    }
}

/// The FFA spawn pool: every spawn marker (mode ffa, tdm or all), put on the ground under it.
fn spawns(world: &CollisionWorld, p: &Placements) -> Vec<SpawnPoint> {
    let mut out = Vec::new();
    for m in &p.spawns {
        if !matches!(m.mode.as_str(), "all" | "ffa" | "tdm") {
            continue;
        }
        let at = Vec3::from_array(design_to_bevy(m.position, p.origin).map(|v| v as f32));
        // Rest the player's box on whatever is under the marker, as the movement's ground probe does: on a slope
        // the box sits on the uphill edge of its footprint, not on the ground under its centre.
        let half = Vec3::new(0.32, 0.9, 0.32);
        let down = world.trace_box(at + Vec3::Y * (4.0 + half.y), at - Vec3::Y * 20.0, half);
        if !down.hit() || down.start_solid || down.normal.y < 0.7 {
            continue;
        }
        let feet = down.end - Vec3::Y * half.y + Vec3::Y * (SKIN * 3.0);
        out.push(SpawnPoint { pos: feet, yaw: (m.yaw_deg as f32 - 90.0).to_radians(), team: None });
    }
    out
}

#[cfg(test)]
mod tests;

// Landfall Valley's ground (DIRECTION_LOG 38): roads on their ground, decks level with their roads and banks.
#[cfg(test)]
mod ground_tests;

// --- storage (self-storage, phase B) ---
#[cfg(test)]
mod storage_tests;

/// The kit's moving doors (DESIGN_DELTAS 76): the `collision.json` volumes under a `DOOR-*` node that name a `door`
/// motion of `lift` (a locked storage unit's roll-up curtain), one [`DoorSpec`] per node with the door key and the
/// lock they name. They leave the static brushes: the level poses them ([`Level::pose_doors`]). Everything else is
/// returned as it came.
fn kit_doors(volumes: Vec<ConvexVolume>) -> (Vec<ConvexVolume>, Vec<DoorSpec>) {
    use std::collections::BTreeMap;
    let lifts = |v: &ConvexVolume| {
        v.parent.as_deref().is_some_and(|p| p.starts_with("DOOR-"))
            && v.extras.get("door").and_then(|d| d.as_str()) == Some("lift")
    };
    let (moving, fixed): (Vec<_>, Vec<_>) = volumes.into_iter().partition(|v| lifts(v));
    let mut groups: BTreeMap<String, Vec<ConvexVolume>> = BTreeMap::new();
    for v in moving {
        groups.entry(v.parent.clone().unwrap_or_default()).or_default().push(v);
    }
    let doors = groups
        .into_iter()
        .map(|(node, vols)| {
            let text = |k: &str| vols.iter().find_map(|v| v.extras.get(k).and_then(|x| x.as_str()).map(str::to_string));
            let pieces: Vec<DoorPiece> = vols
                .iter()
                .map(|v| {
                    let b = brush(v);
                    DoorPiece {
                        planes: v
                            .planes
                            .iter()
                            .map(|q| Plane {
                                normal: Vec3::new(q[0] as f32, q[1] as f32, q[2] as f32),
                                dist: q[3] as f32,
                            })
                            .collect(),
                        vertices: v.vertices.iter().map(|x| Vec3::new(x[0] as f32, x[1] as f32, x[2] as f32)).collect(),
                        kind: b.kind,
                        look: b.look,
                        phys: b.phys,
                    }
                })
                .collect();
            let all = pieces.iter().flat_map(|p| p.vertices.iter().copied());
            let (lo, hi) = all
                .fold((Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY)), |(a, b), v| (a.min(v), b.max(v)));
            DoorSpec {
                key: text("door_key").unwrap_or_else(|| node.clone()),
                instance: String::new(),
                node,
                // the drum: the top of the opening, in the middle
                pivot: Vec3::new((lo.x + hi.x) * 0.5, hi.y, (lo.z + hi.z) * 0.5),
                ajar_deg: 0.0,
                min_deg: 0.0,
                max_deg: 100.0,
                pieces,
                motion: DoorMotion::Lift,
                lock: text("lock"),
            }
        })
        .collect();
    (fixed, doors)
}
// --- end storage ---
