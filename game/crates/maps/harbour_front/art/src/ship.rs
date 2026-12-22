//! The berth ship, the Sanderling, modelled in Blender (assets/maps/harbour_front/ship.py). The model is built from
//! [`list`], every piece of the ship as the simulation has it, so its decks, stairs, walls and doorways are the ones
//! players walk on. The list is kept beside the script; the test below fails when the two part ways. The Cold Chain
//! room on its hatch, the boxes and what stands in the rooms and holds keep their own art.
use super::*;
use crate::harbour::mesh::design_box;
use vetf_map_harbour_front::layout::fit::Fit as Fitting;
use vetf_map_harbour_front::layout::{DECK_Z, FrontArt, FrontPiece, FrontRole, Skin};

pub(super) const SCENE: &str = "maps/harbour_front/ship.glb";
/// The ship and its gangways, from the quay's edge outwards (design x0, y0, x1, y1).
const REACH: [f32; 4] = [118.0, 61.0, 281.0, 96.0];
/// The Cold Chain room, on its hatch cover.
const COLD: [f32; 4] = [169.7, 69.6, 179.7, 76.7];

fn within([x0, y0, x1, y1]: [f32; 4], a: Vec3, b: Vec3) -> bool {
    a.x >= x0 && b.x <= x1 && a.y >= y0 && b.y <= y1
}

/// Whether the model draws this piece.
fn modelled(p: &FrontPiece) -> bool {
    use FrontRole::*;
    let (a, b) = design_box(p.min, p.max);
    if !within(REACH, a, b) || (within(COLD, a, b) && a.z > DECK_Z + 0.65) {
        return false;
    }
    match p.role {
        Fit(f, _) => a.z >= DECK_Z && matches!(f, Fitting::Bitts | Fitting::Vent | Fitting::Winch | Fitting::Windlass),
        Wall(s) => matches!(s, Skin::Partition | Skin::Insulated),
        Hull | ShipEnd | Plating | Bulkhead | Window | FlatRoof | Stair | Gangway | StoreRail | ShipCover
        | Forecastle | Landing | AccomDeck | MessTable | Bunk | Console => true,
        _ => false,
    }
}

/// The parts of the kit's ship that are no piece of the map: the bridge's top and the hold's lining.
pub(super) fn fixed(m: &mut ArtMesh) {
    pieces::bridge(m);
    works::hold_lining(m);
}

/// Takes what the model draws out of the map's art; the kit's drawing of it, for until the model is in.
pub(super) fn separate(art: &mut FrontArt) -> ArtMesh {
    let mut kit = ArtMesh::default();
    let (ship, rest): (Vec<_>, Vec<_>) = std::mem::take(&mut art.pieces).into_iter().partition(modelled);
    art.pieces = rest;
    ship.iter().for_each(|p| pieces::piece(&mut kit, p));
    let (rails, rest): (Vec<_>, Vec<_>) = std::mem::take(&mut art.rails).into_iter().partition(|&(a, b)| {
        let (a, b) = design_box(a, b);
        within(REACH, a, b)
    });
    art.rails = rest;
    rails.iter().for_each(|&(a, b)| pieces::rail(&mut kit, a, b));
    fixed(&mut kit);
    kit
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(v: Vec3) -> String {
        let n = |x: f32| (f64::from(x) * 1000.0).round() / 1000.0 + 0.0;
        format!("[{}, {}, {}]", n(v.x), n(v.y), n(v.z))
    }

    /// Every piece, doorway and rail of the ship as JSON, one a line, in the map's own frame.
    fn list(art: &FrontArt) -> String {
        let line = |role: String, min, max, ramp: Option<Vec3>| {
            let (a, b) = design_box(min, max);
            within(REACH, a, b).then(|| {
                let ramp = ramp.map_or("null".into(), |r| row(Vec3::new(r.x, -r.z, r.y)));
                format!("  {{\"role\": {role:?}, \"min\": {}, \"max\": {}, \"ramp\": {ramp}}}", row(a), row(b))
            })
        };
        let pieces = art.pieces.iter().filter_map(|p| line(format!("{:?}", p.role), p.min, p.max, p.ramp));
        let doors = art.openings.iter().filter_map(|o| line(format!("Opening::{:?}", o.kind), o.min, o.max, None));
        let rails = art.rails.iter().filter_map(|&(a, b)| line("Rail".into(), a, b, None));
        format!("[\n{}\n]\n", pieces.chain(doors).chain(rails).collect::<Vec<_>>().join(",\n"))
    }

    #[test]
    fn the_model_was_built_from_the_ship_the_game_has() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../../assets/maps/harbour_front/ship.json");
        let now = list(&vetf_map_harbour_front::build_art().1);
        let had = std::fs::read_to_string(path).unwrap_or_default().replace("\r\n", "\n");
        if had != now {
            let new = format!("{path}.new");
            std::fs::write(&new, now).unwrap();
            panic!("the ship changed: compare {new} with ship.json, put it in its place and run ship.py again");
        }
    }

    /// The Cold Chain room keeps its walls, roof and fittings, and still finds them after the ship is taken out.
    #[test]
    fn the_cold_chain_room_stays_out_of_it() {
        let (_, mut art) = vetf_map_harbour_front::build_art();
        let room = |art: &FrontArt| {
            let boxes = art.pieces.iter().map(|p| design_box(p.min, p.max));
            boxes.filter(|&(a, b)| within(COLD, a, b) && a.z > DECK_Z + 0.65).count()
        };
        let before = room(&art);
        assert!(before > 20, "{before}");
        assert!(separate(&mut art).triangles() > 0);
        assert_eq!(room(&art), before);
        assert!(!art.pieces.iter().any(|p| p.role == FrontRole::Hull));
        assert!(transfer::separate(&mut art).is_some());
    }
}
