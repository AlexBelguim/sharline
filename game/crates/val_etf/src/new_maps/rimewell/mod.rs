//! RIMEWELL's art in the ink-and-cel kit (design/maps/ice_station/MAP.md 14; DIRECTION_LOG 48 and 52).
//!
//! Built like Harbour Yard's: the map is code-built (`vetf_sim::maps::new_maps::rimewell`) and every collision brush
//! carries a role, so the kit ([`kit`]) models each role in exactly its box: what you see is what you stand on. The
//! ground ([`ground`]) is drawn from the same height field the collision uses, in chunks. Beyond the bounds,
//! [`far`] builds the ridge's back, the icefall, the frozen sea and the planet over the horizon. [`dressing`] keeps the
//! open snow and the sea ice from reading as an empty plane: wind bands, sastrugi, ruts, the leads, lips and flags
//! along the crevasses, caches and stakes.
//!
//! The paints are Harbour Yard's ([`Paint`]); MAP.md 14's palette asks for a few more (BUILD_NOTES.md, requests), and
//! until they exist the nearest paint stands in ([`paint_for`] is the one place that picks them).

pub mod dressing;
pub mod far;
pub mod ground;
pub mod kit;

use crate::AppState;
use crate::capture::states::{CaptureStatesAppExt, MapState, MapStates, StateKey};
use crate::config::CurrentLevel;
use crate::harbour::mesh::ArtMesh;
use crate::harbour::{Cel, CelMaterial, CelUniform, HarbourArtData, Paint, sky};
use bevy::light::NotShadowCaster;
use bevy::pbr::ExtendedMaterial;
use bevy::prelude::*;
use std::collections::HashMap;

pub use vetf_sim::maps::new_maps::rimewell::MAP_ID;

pub struct Art;

impl Plugin for Art {
    fn build(&self, app: &mut App) {
        // the cel, water and sky materials and the sky's follow system come with Harbour Yard's plugin
        app.add_systems(OnEnter(AppState::InGame), spawn_rimewell);
        // capture mode (design/systems/CAPTURE_MODE.md): the whiteout and station power, for pictures. The game's own
        // hookups (the shared weather and power state driving the fog and the lights) are requests for the
        // coordinator; these show what they will look like.
        app.add_capture_states(MapStates {
            map: MAP_ID,
            keys: &[
                StateKey {
                    key: "whiteout",
                    values: &["off", "on"],
                    about: "the storm's white-out: the fog closes to rimewell.ron's storm visibility",
                },
                StateKey {
                    key: "power",
                    values: &["off", "full"],
                    about: "station power: the station's lamps dark or lit",
                },
            ],
            apply: capture_states,
        });
    }
}

/// The station's lamps (they go dark without station power).
#[derive(Component)]
pub struct StationLamps;

/// The lamps' two materials: lit (with power) and dark.
#[derive(Resource)]
pub struct LampMaterials {
    pub lit: Handle<CelMaterial>,
    pub dark: Handle<CelMaterial>,
}

/// Capture's states: `whiteout=on` sets the view's fog to the storm's (rimewell.ron `whiteout`), `power=off|full`
/// darkens or lights the station's lamps. Unset keys change nothing.
fn capture_states(world: &mut World, state: &MapState) {
    if state.get("whiteout") == Some("on") {
        let w = vetf_sim::maps::new_maps::rimewell::data::Data::embedded().whiteout;
        let (r, g, b) = w.fog_color;
        let mut q = world.query::<&mut DistanceFog>();
        for mut f in q.iter_mut(world) {
            f.color = Color::srgb(r, g, b);
            f.falloff = FogFalloff::Linear { start: w.storm_fog_start_m, end: w.storm_visibility_m };
        }
    }
    if let Some(p) = state.get("power") {
        let Some(m) = world.get_resource::<LampMaterials>() else { return };
        let h = if p == "full" { m.lit.clone() } else { m.dark.clone() };
        let mut q = world.query_filtered::<&mut MeshMaterial3d<CelMaterial>, With<StationLamps>>();
        for mut mat in q.iter_mut(world) {
            if mat.0 != h {
                mat.0 = h.clone();
            }
        }
    }
}

/// Whether this map draws its own art (then its collision brushes are not drawn as boxes).
pub fn draws_own_art(name: &str) -> bool {
    name == MAP_ID
}

// ---------------------------------------------------------------------------------------------- the material

/// The depth bias between two [`Paint::layer`]s. Copied from `harbour/mod.rs` (`DEPTH_BIAS_STEP`, private there).
const DEPTH_BIAS_STEP: f32 = 500.0;

/// The cel material for `paint`. Copied from `harbour/mod.rs` `material` (private there).
fn material(paint: Paint, cel: CelUniform) -> CelMaterial {
    let (base_color, alpha_mode) = match paint {
        Paint::GlassClear => (paint.color().with_alpha(0.22), AlphaMode::Blend),
        Paint::GlassGlint => (paint.color().with_alpha(0.55), AlphaMode::Blend),
        _ => (paint.color(), AlphaMode::Opaque),
    };
    ExtendedMaterial {
        base: StandardMaterial {
            base_color,
            alpha_mode,
            perceptual_roughness: paint.roughness(),
            reflectance: 0.3,
            emissive: paint.emissive(),
            depth_bias: paint.layer() as f32 * DEPTH_BIAS_STEP,
            ..default()
        },
        extension: Cel { cel },
    }
}

// ---------------------------------------------------------------------------------------------- the palette

/// What a surface is, in MAP.md 14's palette's words.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Snow,
    /// Drift crests, snow caps.
    SnowCrest,
    Packed,
    Rock,
    SeaIce,
    BlueIce,
    /// The ice cliff's face and the ice blocks.
    IceFace,
    Brine,
    Throat,
    ThroatDeep,
    /// The red-orange modules.
    Module,
    /// The derrick and the drill house's yellow.
    Derrick,
    /// The Power Plant's blue.
    PowerBlue,
    /// The Cat Barn's deep green.
    BarnGreen,
    Radome,
    RadomeBand,
    ShipHull,
    ShipWhite,
    PlaneSilver,
    PlaneOrange,
    Beacon,
    Lamp,
}

/// The paint standing in for `tone` (the nearest of Harbour Yard's: BUILD_NOTES.md asks for the real ones).
pub fn paint_for(tone: Tone) -> Paint {
    match tone {
        Tone::Snow => Paint::Render,
        Tone::SnowCrest => Paint::Trim,
        Tone::Packed => Paint::Concrete,
        Tone::Rock => Paint::ShellTrim,
        Tone::SeaIce => Paint::Wrap,
        Tone::BlueIce => Paint::CoreGlow,
        Tone::IceFace => Paint::Ice,
        Tone::Brine => Paint::Wood,
        Tone::Throat => Paint::StsBlue,
        Tone::ThroatDeep => Paint::HullBlue,
        Tone::Module => Paint::Box(0),
        Tone::Derrick => Paint::ForkliftBody,
        Tone::PowerBlue => Paint::Door,
        Tone::BarnGreen => Paint::LeafDark,
        Tone::Radome => Paint::CabWhite,
        Tone::RadomeBand => Paint::SignCoral,
        Tone::ShipHull => Paint::HullRed,
        Tone::ShipWhite => Paint::ShipWhite,
        Tone::PlaneSilver => Paint::Wrap,
        Tone::PlaneOrange => Paint::Funnel,
        Tone::Beacon => Paint::TailRed,
        Tone::Lamp => Paint::Lamp,
    }
}

// ---------------------------------------------------------------------------------------------- building it

/// The finished art: the ground in chunks, the decals over it (no shadows), the station and the ground's low
/// dressing (casts shadows), and the surroundings (no shadows).
pub struct RimeMeshes {
    pub chunks: Vec<ground::Chunk>,
    pub decals: ArtMesh,
    pub site: ArtMesh,
    pub far: ArtMesh,
}

/// Builds the whole map's art (pure: the tests run it).
pub fn build_art() -> RimeMeshes {
    let (level, art) = vetf_sim::maps::new_maps::rimewell::build_art();
    let chunks = ground::build();
    let mut site = ArtMesh::default();
    kit::build(&art, &level, &mut site);
    let dressing = dressing::build(&level);
    site.append(&dressing.low);
    site.append(&dressing.markers);
    let mut far = ArtMesh::default();
    far::build(&mut far);
    RimeMeshes { chunks, decals: dressing.decals, site, far }
}

fn spawn_rimewell(
    mut commands: Commands,
    level: Res<CurrentLevel>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<CelMaterial>>,
    mut sky_materials: ResMut<Assets<sky::SkyMaterial>>,
) {
    if !draws_own_art(&level.name) {
        return;
    }
    let data = HarbourArtData::load();
    let cel = data.cel.uniform();
    let art = build_art();
    let ground_tris: usize = art.chunks.iter().map(|c| c.mesh.triangles()).sum();
    info!(
        "rimewell art: {} triangles of ground in {} chunks, {} in the station, {} around it",
        ground_tris,
        art.chunks.len(),
        art.site.triangles(),
        art.far.triangles()
    );
    let root = commands
        .spawn((
            Name::new("RIMEWELL art"),
            Transform::default(),
            Visibility::default(),
            DespawnOnExit(AppState::InGame),
        ))
        .id();
    let mut mats: HashMap<Paint, Handle<CelMaterial>> = HashMap::new();
    let mut add = |commands: &mut Commands, name: String, group: ArtMesh, shadows: bool| {
        for (paint, mesh) in group.into_meshes() {
            let m = mats.entry(paint).or_insert_with(|| materials.add(material(paint, cel))).clone();
            let mut e = commands.spawn((
                Name::new(format!("{name} {paint:?}")),
                Mesh3d(meshes.add(mesh)),
                MeshMaterial3d(m),
                Transform::default(),
                ChildOf(root),
            ));
            if name == "Station" && paint == Paint::Lamp {
                e.insert(StationLamps);
            }
            if !shadows
                || matches!(paint, Paint::GlassClear | Paint::GlassGlint)
                || paint.emissive() != LinearRgba::BLACK
            {
                e.insert(NotShadowCaster);
            }
        }
    };
    // the ground's chunks are separate meshes so the far ones are culled; the ground casts no shadows of its own
    // (it would only shade itself at a low sun: the cel band does that)
    for c in art.chunks {
        add(&mut commands, format!("Ground {} {}", c.i, c.j), c.mesh, false);
    }
    add(&mut commands, "Ground decals".into(), art.decals, false);
    add(&mut commands, "Station".into(), art.site, true);
    add(&mut commands, "Far".into(), art.far, false);
    let lit = mats.entry(Paint::Lamp).or_insert_with(|| materials.add(material(Paint::Lamp, cel))).clone();
    commands.insert_resource(LampMaterials { lit, dark: materials.add(material(Paint::WindowFrame, cel)) });
    sky::spawn(&mut commands, &mut meshes, &mut sky_materials, &data.sky, root);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::harbour::mesh::to_design;

    #[test]
    fn it_only_draws_rimewell() {
        assert!(draws_own_art("rimewell"));
        assert!(!draws_own_art("harbour_yard"));
    }

    /// No two paints fight for the same pixels: the ground, the station and the surroundings, and the station against
    /// the ground it stands on.
    #[test]
    fn no_faces_flicker() {
        let art = build_art();
        let mut bad = art.site.fighting_faces(1000);
        bad.extend(art.far.fighting_faces(1000));
        let mut all = ArtMesh::default();
        for c in &art.chunks {
            all.append(&c.mesh);
        }
        bad.extend(all.fighting_faces(1000));
        all.append(&art.decals);
        bad.extend(art.decals.fighting_faces(1000));
        all.append(&art.site);
        bad.extend(all.fighting_faces(1000));
        bad.sort();
        bad.dedup();
        assert!(
            bad.is_empty(),
            "{} fights, e.g.:\n{}",
            bad.len(),
            bad.iter().take(12).cloned().collect::<Vec<_>>().join("\n")
        );
    }

    /// MAP.md 15: the terrain's budget is 180k triangles in a typical view; each 64 m chunk holds to its share, and
    /// the whole station to its parts' sum.
    #[test]
    fn the_triangle_budget_holds() {
        let art = build_art();
        let mut worst = (0, 0, 0);
        let mut total = 0;
        for c in &art.chunks {
            let n = c.mesh.triangles();
            total += n;
            if n > worst.0 {
                worst = (n, c.i, c.j);
            }
        }
        eprintln!(
            "ground {total} in {} chunks (worst {worst:?}), decals {}, station {}, far {}",
            art.chunks.len(),
            art.decals.triangles(),
            art.site.triangles(),
            art.far.triangles()
        );
        assert!(worst.0 <= ground::CHUNK_BUDGET, "chunk {} {} has {} triangles", worst.1, worst.2, worst.0);
        assert!(total <= 180_000, "the ground has {total} triangles");
        // the station: Drill, Stilts, Ship, Plane and hangar, Power Plant, barn, radar, Met Garden (MAP.md 15)
        let site = art.site.triangles();
        assert!(site <= 1_170_000, "the station has {site} triangles");
        assert!(art.far.triangles() <= 60_000, "{}", art.far.triangles());
        assert!(art.decals.triangles() <= 60_000, "{}", art.decals.triangles());
    }

    #[test]
    fn the_ground_covers_the_map_and_matches_the_collision() {
        let art = build_art();
        let mut lo = Vec3::splat(f32::INFINITY);
        let mut hi = Vec3::splat(f32::NEG_INFINITY);
        for c in &art.chunks {
            let (a, b) = c.mesh.bounds().unwrap();
            lo = lo.min(a);
            hi = hi.max(b);
        }
        assert!(lo.x <= 0.0 && lo.y <= 0.0 && hi.x >= 960.0 && hi.y >= 800.0, "{lo} {hi}");
        // every drawn vertex lies on the collision's ground (within the simplifier's tolerance)
        let hf = vetf_sim::maps::new_maps::rimewell::ground::field();
        for c in art.chunks.iter().step_by(7) {
            for p in c.mesh.parts.values() {
                for v in p.positions.iter().step_by(5) {
                    let d = to_design(Vec3::from_array(*v));
                    // on the field's far edge the lookup has no cell: the designed height is the sample there
                    let g = hf
                        .height_at(Vec3::new(d.x, 0.0, -d.y))
                        .unwrap_or_else(|| vetf_sim::maps::new_maps::rimewell::ground::height(d.x, d.y));
                    assert!((d.z - g).abs() < 0.06, "the ground drawn at {d} is {} off", d.z - g);
                }
            }
        }
    }

    /// Every container `loot.ron` can put at a spot fits there: its whole footprint (turned to the spot's yaw) stands
    /// clear of the collision, on its floor.
    #[test]
    fn every_container_fits_its_spot() {
        use crate::harbour::containers;
        let text = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/maps/rimewell/loot.ron"),
        )
        .unwrap();
        let file = vetf_sim::build_mode::Placements::from_ron(&text).expect("loot.ron");
        let level = vetf_sim::maps::new_maps::rimewell::build().unwrap();
        let mut bad = Vec::new();
        for s in &file.loot_spots {
            let [x, y, z] = s.position.map(|v| v as f32);
            let yaw = s.yaw_deg.unwrap_or(0.0) as f32;
            for id in s.choices.keys().filter(|k| k.as_str() != "none") {
                let Some(c) = containers::by_id(id) else {
                    bad.push(format!("{}: no container {id}", s.id));
                    continue;
                };
                let (len, wid, h) = c.size;
                let turned = (yaw / 90.0).round() as i32 % 2 != 0;
                let (hx, hy) = if turned { (wid / 2.0, len / 2.0) } else { (len / 2.0, wid / 2.0) };
                // Bevy: (x, z, -y); a hair inside its footprint, a hair above its floor
                let centre = Vec3::new(x, z + h / 2.0 + 0.04, -y);
                let half = Vec3::new(hx - 0.03, h / 2.0 - 0.03, hy - 0.03);
                if !level.world.box_free(centre, half) {
                    bad.push(format!("{} ({id}, {:.1} x {:.1} x {:.1} at yaw {yaw}) does not fit", s.id, len, wid, h));
                }
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }

    #[test]
    fn the_palette_is_never_black_and_the_blue_ice_is_not_the_players_teal() {
        for t in [Tone::Snow, Tone::Rock, Tone::BlueIce, Tone::Throat, Tone::ThroatDeep, Tone::Module, Tone::BarnGreen]
        {
            let [r, g, b] = paint_for(t).srgb();
            assert!(r.max(g).max(b) >= 40, "{t:?}");
        }
        let [r, g, b] = paint_for(Tone::BlueIce).srgb();
        assert!(b > g && g > r, "blue ice reads blue, not teal");
    }

    /// Writes the built art for the browser preview (`rimewell.bin` and `rimewell.json` in the folder `RIME_PREVIEW`
    /// names), the way Harbour Yard's `export_harbour_preview` does.
    #[test]
    #[ignore = "RIME_PREVIEW=<folder> cargo test -p val_etf export_rimewell_preview -- --ignored"]
    fn export_rimewell_preview() {
        let dir = std::path::PathBuf::from(std::env::var("RIME_PREVIEW").expect("RIME_PREVIEW=<folder>"));
        let art = build_art();
        let mut ground = ArtMesh::default();
        for c in &art.chunks {
            ground.append(&c.mesh);
        }
        ground.append(&art.decals);
        let mut bin: Vec<u8> = Vec::new();
        let mut parts = Vec::new();
        for (far, group) in [(false, ground), (false, art.site), (true, art.far)] {
            for (paint, p) in group.parts {
                let (vo, vn) = (bin.len(), p.positions.len());
                bin.extend(p.positions.iter().flatten().flat_map(|f| f.to_le_bytes()));
                let no = bin.len();
                bin.extend(p.normals.iter().flatten().flat_map(|f| f.to_le_bytes()));
                let io = bin.len();
                bin.extend(p.indices.iter().flat_map(|i| i.to_le_bytes()));
                let e = paint.emissive();
                parts.push(serde_json::json!({
                    "paint": format!("{paint:?}"), "rgb": paint.srgb(), "rough": paint.roughness(),
                    "emissive": e.red > 0.0, "far": far, "pos": vo, "nrm": no, "idx": io, "verts": vn,
                    "count": p.indices.len(),
                }));
            }
        }
        let u = HarbourArtData::embedded().cel.uniform();
        let v = |v: Vec4| v.to_array();
        let index = serde_json::json!({ "parts": parts, "cel": v(u.bands), "warm": v(u.warm), "cool": v(u.cool), "ground": v(u.ground) });
        std::fs::write(dir.join("rimewell.bin"), bin).unwrap();
        std::fs::write(dir.join("rimewell.json"), index.to_string()).unwrap();
    }
}
