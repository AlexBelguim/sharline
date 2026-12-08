//! LANTERN REEF's art in the ink-and-cel kit (design/maps/deep_city/MAP.md).
//!
//! Code-built from the same pieces as the collision (`vetf_sim::maps::new_maps::lantern_reef`):
//! - [`kit`]: every built piece drawn exactly as its prism, painted by its role and district; the seabed's props and
//!   the land beyond the bounds; the sea's surface overhead;
//! - the movers (the Glass Lift, the Mule, the carousels' trays, the Undercroft's doors and sea gates, the breach's
//!   seals and weak panels) drawn once and moved every frame to where the sim's pure pose puts them at the match's tick
//!   (one not in use is hidden).
//!
//! - the water lines indoors (the pond, the pools, the flooded Dry Dock, the bells' air pockets) drawn with the sea's
//!   water material; the Undercroft's flood and a breached street's water rise and fall with the sim's clock.
//!
//! The sea's tint and the fog bands are the lighting profile's (`lighting.ron`, a coordinator request); the loot
//! containers are drawn by the loot roll at the spots in `assets/maps/lantern_reef/loot.ron`. Capture mode
//! (design/systems/CAPTURE_MODE.md) has a `breach` state: a breach at a site, `breach_s` seconds after its burst.

pub mod kit;

use crate::AppState;
use crate::capture::states::{CaptureStatesAppExt, MapState, MapStates, StateKey};
use crate::config::CurrentLevel;
use crate::harbour::mesh::{ArtMesh, to_bevy};
use crate::harbour::water::{self as sea, WaterMaterial};
use crate::harbour::{CelMaterial, HarbourArtData, Paint, material};
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use std::collections::HashMap;
use vetf_sim::maps::new_maps::lantern_reef::breach::{self, Schedule};
use vetf_sim::maps::new_maps::lantern_reef::water::{Surface, flood_z};
use vetf_sim::maps::new_maps::lantern_reef::{self as reef, data::ReefData, movers};

pub use vetf_sim::maps::new_maps::lantern_reef::MAP_ID;

pub struct Art;

impl Plugin for Art {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::InGame), spawn_art)
            .add_systems(Update, animate_movers.run_if(in_state(AppState::InGame)));
        app.add_capture_states(MapStates {
            map: MAP_ID,
            keys: &[
                StateKey {
                    key: "breach",
                    values: &["off", "pipe_road", "greenhouse_west", "bubbles_lane"],
                    about: "a breach at that site (default off): its seals, its hole and its street's water",
                },
                StateKey {
                    key: "breach_s",
                    values: &[],
                    about: "seconds after the breach's burst (default 30: flooded)",
                },
                StateKey {
                    key: "sea",
                    values: &["on", "off"],
                    about: "the sea's surface overhead (default on; off for a view from above it)",
                },
            ],
            apply: capture_state,
        });
    }
}

/// Capture mode: the breach a job asks for, timed from the capture's tick (the movers and the water follow it).
fn capture_state(world: &mut World, state: &MapState) {
    let sea = if state.get("sea") == Some("off") { Visibility::Hidden } else { Visibility::Inherited };
    let mut q = world.query_filtered::<&mut Visibility, With<ReefSea>>();
    for mut v in q.iter_mut(world) {
        if *v != sea {
            *v = sea;
        }
    }
    let want = match state.get("breach") {
        None | Some("off") => None,
        Some(id) => breach::sites().iter().position(|s| s.id == id).map(|i| {
            let after: f32 = state.get("breach_s").and_then(|v| v.parse().ok()).unwrap_or(30.0);
            Schedule::campaign(i, state.secs() - after - ReefData::get().breach.warn_s)
        }),
    };
    if breach::schedule() != want {
        breach::set_schedule(want);
    }
}

/// Whether this map draws its own art (then its collision brushes are not drawn as boxes).
pub fn draws_own_art(name: &str) -> bool {
    name == MAP_ID
}

/// One mover piece's mesh, drawn where it is in its rest pose (`rest`: its bounds' low corner there).
#[derive(Clone)]
pub struct MoverArt {
    pub mesh: ArtMesh,
    pub rest: Vec3,
}

/// The finished art: the city and the seabed (casts shadows), the props and the land beyond (no shadows), the water
/// lines (fixed; the Undercroft's flood and each breach site's street drawn at z 0, raised to their line), the movers.
pub struct ReefMeshes {
    pub site: ArtMesh,
    pub props: ArtMesh,
    pub far: ArtMesh,
    pub water: ArtMesh,
    pub flood: ArtMesh,
    pub breach: Vec<ArtMesh>,
    pub movers: Vec<MoverArt>,
}

/// Times and breaches at which every mover piece is out (one of them finds each piece's rest pose).
fn rest_poses() -> Vec<(f32, Option<Schedule>)> {
    let d = ReefData::get();
    let f = d.flood;
    let m = &d.mule;
    let dock = m.docks_at_s[0] + m.surface_s;
    let mut out = vec![(0.0, None), (f.dry_s + f.fill_s / 2.0, None), (dock + m.docked_s - 1.0, None)];
    for i in 0..breach::sites().len() {
        let s = Schedule::campaign(i, 100.0);
        out.push((s.burst_at() + d.breach.seal_after_s + d.breach.seal_close_s + 1.0, Some(s)));
    }
    out
}

/// Builds the whole map's art (pure: the tests run it).
pub fn build_art() -> ReefMeshes {
    let (_, art) = reef::build_art();
    let mut site = ArtMesh::default();
    for p in &art.pieces {
        kit::prism(&mut site, kit::piece_paint(p), &p.prism);
    }
    let mut props = ArtMesh::default();
    kit::props(&mut props);
    let mut far = ArtMesh::default();
    kit::beyond(&mut far);
    let mut water = ArtMesh::default();
    let mut flood = ArtMesh::default();
    let mut breach_water = vec![ArtMesh::default(); breach::sites().len()];
    for c in reef::cells() {
        let at = |z: f32| c.pts.iter().map(|p| p.extend(z)).collect::<Vec<Vec3>>();
        match c.surface {
            Surface::Fixed(z) if z > c.base + 0.05 && z < c.ceiling => water.poly(Paint::Water, &at(z), Vec3::Z),
            Surface::Flood => flood.poly(Paint::Water, &at(0.0), Vec3::Z),
            Surface::Breach(i) => breach_water[i].poly(Paint::Water, &at(0.0), Vec3::Z),
            _ => {}
        }
    }
    let poses: Vec<Vec<movers::MoverPiece>> =
        rest_poses().iter().map(|(t, s)| movers::pieces_at(*t, s.as_ref())).collect();
    let movers = (0..poses[0].len())
        .map(|i| {
            let p = poses.iter().map(|ps| &ps[i]).find(|p| !p.stowed).unwrap_or(&poses[0][i]);
            let mut mesh = ArtMesh::default();
            kit::prism(&mut mesh, kit::paint(p.role, p.dist), &p.prism);
            MoverArt { mesh, rest: p.prism.bounds().0 }
        })
        .collect();
    ReefMeshes { site, props, far, water, flood, breach: breach_water, movers }
}

/// A mover piece's mesh: which piece it is.
#[derive(Component)]
pub struct ReefMover(pub usize);

/// The sea's surface overhead (capture mode hides it for a view from above).
#[derive(Component)]
pub struct ReefSea;

/// A water line that moves: the Undercroft's flood, or a breach site's street.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub enum ReefWater {
    Flood,
    Breach(usize),
}

/// Each mover piece's rest corner, for the animation.
#[derive(Resource)]
pub struct ReefRests(pub Vec<Vec3>);

fn spawn_art(
    mut commands: Commands,
    level: Res<CurrentLevel>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<CelMaterial>>,
    mut water_materials: ResMut<Assets<WaterMaterial>>,
) {
    if level.name != MAP_ID {
        return;
    }
    let data = HarbourArtData::load();
    let cel = data.cel.uniform();
    let art = build_art();
    info!(
        "lantern reef art: {} triangles built, {} of props, {} beyond, {} movers",
        art.site.triangles(),
        art.props.triangles(),
        art.far.triangles(),
        art.movers.len()
    );
    let root = commands
        .spawn((
            Name::new("Lantern Reef art"),
            Transform::default(),
            Visibility::default(),
            DespawnOnExit(AppState::InGame),
        ))
        .id();
    let mut mats: HashMap<Paint, Handle<CelMaterial>> = HashMap::new();
    let mut mat = |paint: Paint, materials: &mut Assets<CelMaterial>| {
        mats.entry(paint).or_insert_with(|| materials.add(material(paint, cel))).clone()
    };
    for (paint, mesh) in art.site.into_meshes() {
        let m = mat(paint, &mut materials);
        commands.spawn((
            Name::new(format!("{paint:?}")),
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(m),
            Transform::default(),
            ChildOf(root),
        ));
    }
    for (group, shadows) in [(art.props, true), (art.far, false)] {
        for (paint, mesh) in group.into_meshes() {
            let m = mat(paint, &mut materials);
            let e = commands
                .spawn((
                    Name::new(format!("{paint:?} (props)")),
                    Mesh3d(meshes.add(mesh)),
                    MeshMaterial3d(m),
                    Transform::default(),
                    ChildOf(root),
                ))
                .id();
            if !shadows {
                commands.entity(e).insert(NotShadowCaster);
            }
            if paint == Paint::Water {
                commands.entity(e).insert(ReefSea);
            }
        }
    }
    // the water lines: the sea's own material (seen from above), no shadows
    let sea_mat = water_materials.add(sea::material(&data.water, cel));
    let mut parts: Vec<(Option<ReefWater>, ArtMesh)> = vec![(None, art.water), (Some(ReefWater::Flood), art.flood)];
    parts.extend(art.breach.into_iter().enumerate().map(|(i, m)| (Some(ReefWater::Breach(i)), m)));
    for (which, mesh) in parts {
        let e = commands
            .spawn((
                Name::new(format!("Reef water {which:?}")),
                Transform::default(),
                if which.is_some() { Visibility::Hidden } else { Visibility::Inherited },
                ChildOf(root),
            ))
            .id();
        if let Some(w) = which {
            commands.entity(e).insert(w);
        }
        for (_, m) in mesh.into_meshes() {
            commands.spawn((
                Mesh3d(meshes.add(m)),
                MeshMaterial3d(sea_mat.clone()),
                Transform::default(),
                NotShadowCaster,
                ChildOf(e),
            ));
        }
    }
    let mut rests = Vec::new();
    for (i, mv) in art.movers.into_iter().enumerate() {
        rests.push(mv.rest);
        let e = commands
            .spawn((
                Name::new(format!("Reef mover {i}")),
                ReefMover(i),
                Transform::default(),
                Visibility::Hidden,
                ChildOf(root),
            ))
            .id();
        for (paint, mesh) in mv.mesh.into_meshes() {
            let m = mat(paint, &mut materials);
            commands.spawn((Mesh3d(meshes.add(mesh)), MeshMaterial3d(m), Transform::default(), ChildOf(e)));
        }
    }
    commands.insert_resource(ReefRests(rests));
}

/// Moves every mover piece to where the sim poses it now (the match's tick, between fixed ticks by the overstep), and
/// hides the ones not in use.
fn animate_movers(
    timeline: Option<Res<lightyear::prelude::LocalTimeline>>,
    fixed: Res<Time<Fixed>>,
    rests: Option<Res<ReefRests>>,
    mut parts: Query<(&ReefMover, &mut Transform, &mut Visibility)>,
    mut waters: Query<(&ReefWater, &mut Transform, &mut Visibility), Without<ReefMover>>,
) {
    let (Some(timeline), Some(rests)) = (timeline, rests) else { return };
    if parts.is_empty() {
        return;
    }
    let hz = (1.0 / fixed.timestep().as_secs_f32().max(1e-4)).round();
    let t = (timeline.tick().0 as f32 + fixed.overstep_fraction()) / hz;
    let schedule = breach::schedule();
    let posed = movers::pieces_at(t, schedule.as_ref());
    for (w, mut tf, mut vis) in &mut waters {
        // the line, if there is water to show
        let line = match *w {
            ReefWater::Flood => {
                let f = ReefData::get().flood;
                let z = flood_z(&f, t);
                (z > f.floor_z + 0.05).then_some(z)
            }
            ReefWater::Breach(i) => schedule.filter(|s| s.site == i).and_then(|s| {
                let d = s.water_depth(t);
                (d > 0.02).then(|| breach::sites()[i].floor + d)
            }),
        };
        let want_vis = if line.is_some() { Visibility::Inherited } else { Visibility::Hidden };
        if *vis != want_vis {
            *vis = want_vis;
        }
        if let Some(z) = line {
            let want = to_bevy(Vec3::new(0.0, 0.0, z));
            if tf.translation != want {
                tf.translation = want;
            }
        }
    }
    for (m, mut tf, mut vis) in &mut parts {
        let (Some(p), Some(rest)) = (posed.get(m.0), rests.0.get(m.0)) else { continue };
        let want_vis = if p.stowed { Visibility::Hidden } else { Visibility::Inherited };
        if *vis != want_vis {
            *vis = want_vis;
        }
        if !p.stowed {
            let want = to_bevy(p.prism.bounds().0 - *rest);
            if tf.translation != want {
                tf.translation = want;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The map's triangles stay in budget (per 100 m chunk of the site, and in all).
    #[test]
    fn triangle_budget() {
        let art = build_art();
        let mut chunks: HashMap<(i32, i32), usize> = HashMap::new();
        for part in art.site.parts.values() {
            for t in part.indices.chunks(3) {
                let p = Vec3::from_array(part.positions[t[0] as usize]);
                *chunks.entry(((p.x / 100.0).floor() as i32, (p.z / 100.0).floor() as i32)).or_default() += 1;
            }
        }
        for (k, n) in &chunks {
            assert!(*n < 150_000, "chunk {k:?}: {n} triangles");
        }
        let total = art.site.triangles()
            + art.props.triangles()
            + art.far.triangles()
            + art.movers.iter().map(|m| m.mesh.triangles()).sum::<usize>();
        assert!(total < 1_200_000, "{total} triangles");
    }

    /// No two paints fight for the same pixels in the built pieces.
    #[test]
    fn no_faces_flicker() {
        let art = build_art();
        let bad = art.site.fighting_faces(50);
        assert!(bad.is_empty(), "{} fighting faces: {:#?}", bad.len(), bad);
    }

    /// Every mover piece has a mesh and a rest pose it is out in.
    #[test]
    fn every_mover_is_drawn() {
        let art = build_art();
        assert_eq!(art.movers.len(), movers::pieces_at(0.0, None).len());
        assert!(art.movers.iter().all(|m| m.mesh.triangles() > 0 && m.rest.z > -100.0));
    }

    /// Writes the art for the headless preview (`$LANTERN_REEF_PREVIEW`): `reef.bin` + `reef.json` (as Harbour's).
    /// Movers at `$LANTERN_REEF_T` seconds (default 230: the lift on its way up, the ring flooded).
    #[test]
    #[ignore]
    fn export_reef_preview() {
        let dir =
            std::path::PathBuf::from(std::env::var("LANTERN_REEF_PREVIEW").expect("LANTERN_REEF_PREVIEW=<folder>"));
        let t: f32 = std::env::var("LANTERN_REEF_T").ok().and_then(|v| v.parse().ok()).unwrap_or(230.0);
        let art = build_art();
        let posed = movers::pieces_at(t, None);
        let mut moving = ArtMesh::default();
        for (i, m) in art.movers.iter().enumerate() {
            if posed[i].stowed {
                continue;
            }
            let off = to_bevy(posed[i].prism.bounds().0 - m.rest);
            let mut m = m.mesh.clone();
            for p in m.parts.values_mut() {
                for v in &mut p.positions {
                    *v = (Vec3::from_array(*v) + off).to_array();
                }
            }
            moving.append(&m);
        }
        let mut bin: Vec<u8> = Vec::new();
        let mut parts = Vec::new();
        let f32s = |bin: &mut Vec<u8>, v: &[[f32; 3]]| bin.extend(v.iter().flatten().flat_map(|f| f.to_le_bytes()));
        for (far, group) in [(false, art.site), (false, moving), (false, art.props), (true, art.far)] {
            for (paint, p) in group.parts {
                let (vo, vn) = (bin.len(), p.positions.len());
                f32s(&mut bin, &p.positions);
                let no = bin.len();
                f32s(&mut bin, &p.normals);
                let io = bin.len();
                bin.extend(p.indices.iter().flat_map(|i| i.to_le_bytes()));
                parts.push(serde_json::json!({
                    "paint": format!("{paint:?}"), "rgb": paint.srgb(), "rough": paint.roughness(), "emissive": false,
                    "far": far, "pos": vo, "nrm": no, "idx": io, "verts": vn, "count": p.indices.len(),
                }));
            }
        }
        let u = HarbourArtData::embedded().cel.uniform();
        let v = |v: Vec4| v.to_array();
        let index = serde_json::json!({ "parts": parts, "cel": v(u.bands), "warm": v(u.warm), "cool": v(u.cool), "ground": v(u.ground) });
        std::fs::write(dir.join("reef.bin"), bin).unwrap();
        std::fs::write(dir.join("reef.json"), index.to_string()).unwrap();
    }
}
