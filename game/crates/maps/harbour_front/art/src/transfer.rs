//! Sanderling refrigerated transfer station. The simulation owns the room,
//! its three routes, the fittings' collision and the sample pickup.
use super::*;
use vetf_map_harbour_front::layout::{
    COVER_Z, FrontArt, FrontRole, Plate,
    fit::{Fit, NORTH, SOUTH, WEST},
};
use vetf_sim::maps::harbour_yard::OpeningKind;

pub(super) const SCENE: &str = "maps/harbour_front/cold_chain.glb";

// Footprints in design metres, on the hatch cover. Leave both windows,
// the three door leaves and the crew's approach to the sample unobstructed.
const FITTINGS: [(Fit, u8, [f32; 5]); 8] = [
    (Fit::ColdShelf, NORTH, [170.38, 70.28, 2.4, 0.7, 2.1]),
    (Fit::Fridge, NORTH, [172.94, 70.27, 0.9, 0.8, 1.95]),
    (Fit::Sink, NORTH, [175.50, 70.24, 1.6, 0.7, 0.95]),
    (Fit::MedCrates, NORTH, [177.45, 70.4, 1.6, 1.2, 1.15]),
    (Fit::ControlDesk, SOUTH, [171.45, 75.2, 2.8, 0.9, 1.15]),
    (Fit::RadioRack, WEST, [178.18, 74.62, 0.6, 1.4, 1.9]),
    (Fit::Papers, SOUTH, [173.7, 74.1, 1.4, 1.2, 0.02]),
    (Fit::Condenser, SOUTH, [171.2, 73.6, 2.2, 1.0, 1.4]),
];

pub(super) fn separate(art: &mut FrontArt) -> Option<ArtMesh> {
    if (COVER_Z - 12.7).abs() > 0.001 {
        return None;
    }
    for (x, y, w, d) in [(169.85, 72.25, 0.30, 1.9), (179.25, 72.25, 0.30, 1.9), (175.45, 76.25, 1.7, 0.30)] {
        let lo = to_bevy(Vec3::new(x, y + d, COVER_Z));
        let hi = to_bevy(Vec3::new(x + w, y, COVER_Z + 2.36));
        if !art
            .openings
            .iter()
            .any(|o| o.kind == OpeningKind::Door && o.min.abs_diff_eq(lo, 0.001) && o.max.abs_diff_eq(hi, 0.001))
        {
            return None;
        }
    }
    let find = |role, x, y, w, d, z, h| {
        let lo = to_bevy(Vec3::new(x, y + d, z));
        let hi = to_bevy(Vec3::new(x + w, y, z + h));
        art.pieces.iter().position(|p| p.role == role && p.min.abs_diff_eq(lo, 0.001) && p.max.abs_diff_eq(hi, 0.001))
    };
    find(FrontRole::Window, 171.45, 76.25, 2.90, 0.30, COVER_Z + 1.05, 1.08)?;
    find(FrontRole::Window, 174.6, 69.85, 3.8, 0.30, COVER_Z + 1.22, 0.92)?;
    let mut matched = vec![find(FrontRole::Sign(Plate::Cold), 171., 69.70, 2.4, 0.13, COVER_Z + 1.19, 1.17)?];
    for (f, turn, [x, y, w, d, h]) in FITTINGS {
        let z = if f == Fit::Condenser { COVER_Z + 3.29 } else { COVER_Z };
        matched.push(find(FrontRole::Fit(f, turn), x, y, w, d, z, h)?);
    }
    let mut fallback = ArtMesh::default();
    matched.sort_unstable();
    for i in matched.into_iter().rev() {
        pieces::piece(&mut fallback, &art.pieces.remove(i));
    }
    Some(fallback)
}

/// Keep the modelled ceiling lamps, but use cold_chain_light.ron for their
/// beams. This also lets the artist aim them without a game rebuild.
pub(super) fn has_data_light(p: Vec3) -> bool {
    [172.6, 177.5].into_iter().any(|x| p.abs_diff_eq(Vec3::new(x, 73.0, 15.30), 0.001))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn transfer_uses_the_existing_room_and_all_nine_fittings_or_none() {
        let (_, mut layout) = vetf_map_harbour_front::build_art();
        let mut moved = layout.clone();
        let fridge = moved
            .pieces
            .iter_mut()
            .find(|p| p.role == FrontRole::Fit(Fit::Fridge, NORTH) && (p.min.x - 172.94).abs() < 0.001)
            .unwrap();
        fridge.min.x += 0.1;
        let original = moved.pieces.clone();
        assert!(separate(&mut moved).is_none());
        assert_eq!(original, moved.pieces);
        let count = layout.pieces.len();
        let old = separate(&mut layout).expect("transfer station layout changed");
        assert!(old.triangles() > 0);
        assert_eq!(layout.pieces.len(), count - 9);
        assert!(separate(&mut layout).is_none());
    }
}
