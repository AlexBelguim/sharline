//! The vent clock drawn (MAP.md M1, `vetf_map_hollow_sun::vent`): the steam jets out of the stacks
//! ([`STEAM_STACKS`]), the surge down the Outfall Slot, the galleries' flood, the river's rise below the dam and the lamp
//! board's lit lamp. Each is a mesh built once and shown, scaled or moved every frame at the raid's time, from the same
//! pure clock the hazards ([`vetf_map_hollow_sun::vent::hazard_at`]) and the movers use.

use crate::harbour::mesh::ArtMesh;
use crate::harbour::{Paint, PaintDef};
use crate::rock::{self, hash01};
use bevy::prelude::*;
use vetf_map_hollow_sun::data::HollowSunData;
use vetf_map_hollow_sun::terrain;
use vetf_map_hollow_sun::vent::{Lamp, Schedule, VentState};

/// The steam: bright puffs, a cooler shade for the ones in their own shadow.
pub const STEAM: Paint =
    Paint::Own(&PaintDef { name: "hollow_sun.steam", srgb: [236, 239, 240], roughness: 1.0, ..PaintDef::BASE });
pub const STEAM_SHADE: Paint =
    Paint::Own(&PaintDef { name: "hollow_sun.steam_shade", srgb: [200, 208, 214], roughness: 1.0, ..PaintDef::BASE });
/// The surge: silty churned water, and its foam.
pub const SURGE: Paint =
    Paint::Own(&PaintDef { name: "hollow_sun.surge", srgb: [104, 120, 108], roughness: 0.35, ..PaintDef::BASE });
pub const FOAM: Paint = Paint::Own(&PaintDef {
    name: "hollow_sun.foam",
    srgb: [228, 232, 224],
    roughness: 0.8,
    layer: 1,
    ..PaintDef::BASE
});
/// The lamp board's lamps lit.
pub const LIT_RED: Paint =
    Paint::Own(&PaintDef { name: "hollow_sun.lit_red", srgb: [255, 86, 64], glow: 4.0, ..PaintDef::BASE });
pub const LIT_AMBER: Paint =
    Paint::Own(&PaintDef { name: "hollow_sun.lit_amber", srgb: [255, 184, 60], glow: 4.0, ..PaintDef::BASE });
pub const LIT_GREEN: Paint =
    Paint::Own(&PaintDef { name: "hollow_sun.lit_green", srgb: [120, 240, 120], glow: 4.0, ..PaintDef::BASE });

/// What a part of the vent's art shows.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub enum VentPart {
    /// A steam stack's plume (its index in `STEAM_STACKS`); the mesh is built round its mouth.
    Steam(usize),
    /// The surge's water down the Outfall Slot.
    Surge,
    /// One of the surge's two foam sets (shown in turn, so the foam runs).
    Foam(bool),
    /// The water in the Coolant Galleries (its mesh at design z 0, moved to the flood's surface).
    Gallery,
    /// The river below the dam (raised by the clock's rise).
    River,
    /// A lamp on the board, lit.
    Lamp(Lamp),
}

/// The vent clock's meshes (design frame; the steam plumes round their mouths at the origin).
pub struct FxMeshes {
    pub steam: Vec<(Vec3, ArtMesh)>,
    pub surge: ArtMesh,
    pub foam: [ArtMesh; 2],
    /// Drawn with the water material.
    pub gallery: ArtMesh,
    pub river: ArtMesh,
    pub lamps: [(Lamp, ArtMesh); 3],
}

/// Builds every vent part's mesh.
pub fn build() -> FxMeshes {
    let steam = crate::dam::steam_mouths().into_iter().enumerate().map(|(i, mouth)| (mouth, plume(i as u32))).collect();
    let (surge, foam) = surge();
    let mut gallery = ArtMesh::default();
    let g = terrain::PADS.iter().find(|p| p.name == "galleries").expect("the galleries' pad");
    let [x0, y0, x1, y1] = g.r;
    gallery.poly(
        Paint::Water,
        &[Vec3::new(x0, y0, 0.0), Vec3::new(x1, y0, 0.0), Vec3::new(x1, y1, 0.0), Vec3::new(x0, y1, 0.0)],
        Vec3::Z,
    );
    let mut river = ArtMesh::default();
    for poly in rock::river_polys() {
        river.poly(Paint::Water, &poly, Vec3::Z);
    }
    let board = crate::dam::board_lamps();
    let lamps =
        [(Lamp::Red, LIT_RED, 0), (Lamp::Amber, LIT_AMBER, 1), (Lamp::Green, LIT_GREEN, 2)].map(|(l, paint, k)| {
            let (p, n) = board[k];
            let mut m = ArtMesh::default();
            m.prism(paint, p + n * 0.01, p + n * 0.05, 0.56, 12);
            (l, m)
        });
    FxMeshes { steam, surge, foam, gallery, river, lamps }
}

/// A rounded puff round `c`: a short cone under it, a band, and a dome over it (eight sides).
fn puff(m: &mut ArtMesh, paint: Paint, c: Vec3, r: f32) {
    m.frustum(paint, c - Vec3::Z * r * 0.55, c - Vec3::Z * r * 0.2, r * 0.55, r * 0.95, 8);
    m.frustum(paint, c - Vec3::Z * r * 0.2, c + Vec3::Z * r * 0.25, r * 0.95, r, 8);
    m.frustum(paint, c + Vec3::Z * r * 0.25, c + Vec3::Z * r * 0.7, r, r * 0.65, 8);
    m.frustum(paint, c + Vec3::Z * r * 0.7, c + Vec3::Z * r * 0.95, r * 0.65, r * 0.2, 8);
}

/// A steam plume round its mouth: the jet's tight cone, then a billowing column of overlapping puffs, a few side by
/// side at each height, widening and wandering as they climb about 30 m (the hazard's column, `STEAM_CLOUD_M` wide at
/// the top).
fn plume(seed: u32) -> ArtMesh {
    let mut m = ArtMesh::default();
    m.frustum(STEAM, Vec3::ZERO, Vec3::Z * 4.5, 0.55, 1.8, 10);
    let h = |k: u32, salt: u32| hash01(seed as f32 * 7.1 + k as f32, salt as f32, 41);
    let rows = 9;
    let mut k = 0;
    for row in 0..rows {
        let f = row as f32 / (rows - 1) as f32;
        let z = 3.5 + f * 25.0 + (h(row, 1) - 0.5) * 2.0;
        // the column leans a little and its middle wanders
        let mid = Vec2::new(f * 2.5 + (h(row, 2) - 0.5) * f * 4.0, (h(row, 3) - 0.5) * f * 4.0);
        let width = 1.4 + 6.5 * f.powf(0.85);
        let n = 1 + (f * 3.2) as u32;
        for i in 0..n {
            let a = std::f32::consts::TAU * (i as f32 + h(k, 4)) / n as f32;
            let off = if n == 1 { Vec2::ZERO } else { Vec2::new(a.cos(), a.sin()) * width * 0.55 };
            let r = width * (0.6 + 0.35 * h(k, 5)) * if n == 1 { 1.0 } else { 0.8 };
            let c = (mid + off).extend(z + (h(k, 6) - 0.5) * r * 0.6);
            puff(&mut m, if h(k, 7) < 0.3 { STEAM_SHADE } else { STEAM }, c, r);
            k += 1;
        }
    }
    m
}

/// The surge's water down the Outfall Slot (its top `depth_m` over the slot's floor, the slot's width less a hand) and
/// its two foam sets: strips along both banks and chevrons down the middle, staggered between the sets.
fn surge() -> (ArtMesh, [ArtMesh; 2]) {
    let depth = HollowSunData::get().vent.surge.depth_m;
    let slot = terrain::cuts().iter().find(|c| c.name == "outfall_slot").expect("the outfall slot");
    let pts: Vec<(Vec2, f32, f32)> = slot.pts.clone();
    // each point's side (mitred between its segments) and its water height
    let side = |i: usize| {
        let d0 = if i > 0 { (pts[i].0 - pts[i - 1].0).normalize() } else { (pts[1].0 - pts[0].0).normalize() };
        let d1 = if i + 1 < pts.len() { (pts[i + 1].0 - pts[i].0).normalize() } else { d0 };
        let d = (d0 + d1).normalize();
        let n = Vec2::new(-d.y, d.x);
        n / n.dot(Vec2::new(-d0.y, d0.x)).max(0.5)
    };
    let mut water = ArtMesh::default();
    let mut foam = [ArtMesh::default(), ArtMesh::default()];
    let mut run = 0.0f32;
    for i in 0..pts.len() - 1 {
        let (a, b) = (pts[i], pts[i + 1]);
        let (sa, sb) = (side(i), side(i + 1));
        let (wa, wb) = (a.2 - 0.15, b.2 - 0.15);
        let (za, zb) = (a.1 + depth, b.1 + depth);
        let at = |p: Vec2, s: Vec2, w: f32, z: f32| (p + s * w).extend(z);
        let quad = [at(a.0, sa, -wa, za), at(b.0, sb, -wb, zb), at(b.0, sb, wb, zb), at(a.0, sa, wa, za)];
        let up = (quad[1] - quad[0]).cross(quad[3] - quad[0]).normalize();
        water.poly(SURGE, &quad, up);
        // foam, a few centimetres over the water
        let lift = up * 0.03;
        let len = (b.0 - a.0).length();
        let dir = (b.0 - a.0) / len;
        let n = Vec2::new(-dir.y, dir.x);
        let mut s = (2.0 - run % 2.0) % 2.0;
        while s < len {
            let set = ((run + s) / 2.0).round() as i32 % 2 == 0;
            let f = s / len;
            let p = a.0.lerp(b.0, f);
            let z = za + (zb - za) * f;
            let w = (wa + (wb - wa) * f).min(3.3);
            let g = |along: f32, across: f32, dz: f32| (p + dir * along + n * across).extend(z + dz) + lift;
            let slope = (zb - za) / len;
            let fm = &mut foam[set as usize];
            // the banks' strips
            for sgn in [-1.0f32, 1.0] {
                let (o0, o1) = (sgn * (w - 0.7), sgn * (w - 0.05));
                fm.poly(
                    FOAM,
                    &[g(0.0, o0, 0.0), g(1.2, o0, 1.2 * slope), g(1.2, o1, 1.2 * slope), g(0.0, o1, 0.0)],
                    up,
                );
            }
            // a chevron in the middle, pointing downstream, wandering side to side
            let c = (hash01(run + s, 3.0, 43) - 0.5) * w;
            for sgn in [-1.0f32, 1.0] {
                let tip = (0.9, c);
                let back = (0.0, c + sgn * 0.9);
                let q = [
                    g(back.0, back.1, 0.0),
                    g(back.0 + 0.35, back.1, 0.35 * slope),
                    g(tip.0 + 0.35, tip.1, (tip.0 + 0.35) * slope),
                    g(tip.0, tip.1, tip.0 * slope),
                ];
                fm.poly(FOAM, &q, up);
            }
            s += 2.0;
        }
        run += len;
    }
    // the splash where it falls into the river: foam puffs round the slot's mouth
    let (end, z, _) = *pts.last().expect("a slot has points");
    for k in 0..6 {
        let a = k as f32 * 1.05;
        let c = (end + Vec2::new(a.cos(), a.sin()) * 2.2).extend(z + depth);
        puff(&mut foam[k % 2], FOAM, c, 1.1 + 0.3 * (k % 3) as f32);
    }
    (water, foam)
}

/// The vent clock's time the art shows: the match's (as the movers), or a capture's chosen phase.
#[derive(Resource, Debug, Clone, Copy)]
pub struct VentFxAt(pub f32);

fn ramp(x: f32, a: f32, b: f32) -> f32 {
    ((x - a) / (b - a)).clamp(0.0, 1.0)
}

/// Shows, scales and moves every vent part at time `t` (seconds into the raid).
pub fn pose(t: f32, parts: &mut Query<(&VentPart, &mut Transform, &mut Visibility)>) {
    let v = &HollowSunData::get().vent;
    let st = VentState::at(&Schedule::default(), t);
    let s = st.s.unwrap_or(-1.0e6);
    let mouths = crate::dam::steam_mouths();
    for (part, mut tf, mut vis) in parts.iter_mut() {
        let (show, want) = match *part {
            VentPart::Steam(i) => {
                let (on0, on1) = v.steam.on;
                let grow = ramp(s, on0, on0 + 2.5);
                let fade = 1.0 - ramp(s, on1 - 4.0, on1);
                let k = grow * fade;
                let spin = Quat::from_rotation_y(t * 0.35 + i as f32);
                let scale = Vec3::new(0.35 + 0.65 * k, 0.15 + 0.85 * grow * (0.6 + 0.4 * fade), 0.35 + 0.65 * k);
                let at = rock::to_bevy(mouths.get(i).copied().unwrap_or_default());
                (st.steam() && k > 0.02, Transform { translation: at, rotation: spin, scale })
            }
            VentPart::Surge | VentPart::Foam(_) => {
                let (on0, on1) = v.surge.on;
                let k = ramp(s, on0, on0 + 2.0) * (1.0 - ramp(s, on1 - 4.0, on1));
                let sink = -(v.surge.depth_m + 0.3) * (1.0 - k);
                let show = match *part {
                    VentPart::Foam(set) => k > 0.5 && ((t / 0.3) as i64 % 2 == 0) == set,
                    _ => true,
                };
                (st.surge() && show, Transform::from_translation(Vec3::Y * sink))
            }
            VentPart::Gallery => {
                let z = st.gallery_water_z();
                (z > v.gallery_flood.low_z + 0.03, Transform::from_translation(Vec3::Y * z))
            }
            VentPart::River => (true, Transform::from_translation(Vec3::Y * st.river_rise())),
            VentPart::Lamp(l) => {
                // red flashes while the steam is out; the rest burn steady
                let flash = l == Lamp::Red && st.steam() && (t * 2.0).fract() > 0.5;
                (st.lamp() == l && !flash, Transform::IDENTITY)
            }
        };
        let want_vis = if show { Visibility::Inherited } else { Visibility::Hidden };
        if *vis != want_vis {
            *vis = want_vis;
        }
        if *tf != want {
            *tf = want;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every stack has its plume, the vent's parts stay small, and nothing in them is a sliver.
    #[test]
    fn the_vent_parts_are_built() {
        let fx = build();
        assert_eq!(fx.steam.len(), vetf_map_hollow_sun::vent::STEAM_STACKS.len());
        let tris: usize = fx.steam.iter().map(|(_, m)| m.triangles()).sum::<usize>()
            + fx.surge.triangles()
            + fx.foam.iter().map(ArtMesh::triangles).sum::<usize>()
            + fx.gallery.triangles()
            + fx.river.triangles();
        assert!(tris < 40_000, "{tris} triangles");
        assert!(fx.surge.triangles() > 0 && fx.foam.iter().all(|f| f.triangles() > 0));
        // the plumes rise about as high as the hazard's column (30 m over the jet's foot)
        let (lo, hi) = fx.steam[0].1.bounds().expect("a plume");
        let tall = hi.z - lo.z;
        assert!(tall > 25.0 && tall < 40.0, "plume {tall} m tall");
    }

    /// The surge's water lies in its slot: every vertex within the slot's half width of its line, over its floor.
    #[test]
    fn the_surge_fills_its_slot() {
        let slot = terrain::cuts().iter().find(|c| c.name == "outfall_slot").unwrap();
        let line: Vec<Vec2> = slot.pts.iter().map(|p| p.0).collect();
        let (surge, _) = surge();
        for p in surge.parts.values().flat_map(|p| p.positions.iter()) {
            let d = crate::harbour::mesh::to_design(Vec3::from_array(*p));
            let (dist, _, _) = vetf_map_hollow_sun::geo::polyline_nearest(d.truncate(), &line);
            assert!(dist <= 3.5, "surge vertex {d:?} {dist} m off the slot's line");
        }
    }
}
