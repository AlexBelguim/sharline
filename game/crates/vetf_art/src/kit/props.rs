//! Harbour's props (`harbour::props::CATALOG`) as kit pieces, as they are: the kit id is the prop's id, the default
//! size the prop's own, and another size stretches it. Their schemas are `assets/data/kit/yard.ron`, first written
//! from here ([`yard_ron`]) and kept by hand since: the `yard_ron_covers_every_prop` test holds the two together,
//! and `KIT_WRITE_YARD=1 cargo test -p vetf_art kit::` writes the file afresh.

use super::{KitArt, KitBuild};
use crate::harbour::props::{CATALOG, Group, Prop};

/// Every prop as a kit piece.
pub fn pieces() -> Vec<KitArt> {
    CATALOG.iter().map(|p| KitArt { id: p.id, build: KitBuild::Prop(p) }).collect()
}

/// What a prop is made of where bullets meet it (`penetration.ron`'s ids): its one part's material. Anything not
/// named is its group's.
pub fn material(p: &Prop) -> &'static str {
    match p.id {
        "jersey_barrier" | "planter" | "rock" => "concrete",
        "water_barrier" | "cones" | "ibc" | "wheelie_bins" | "toilet" | "tyre_stack" | "ev_charger" | "life_ring" => {
            "plastic"
        }
        "bench" | "pallets" | "crates" => "wood_thin",
        "cable_reel" => "wood_thick",
        "reach_stacker" | "terminal_tractor" | "flatrack" | "lashing_cage" | "twistlock_bin" | "hydrant" | "skip"
        | "pipes" | "street_lamp" | "traffic_light" | "light_tower" | "fuel_bowser" => "metal_heavy",
        "grass" => "foliage_thin",
        _ => match p.group {
            Group::Nature if p.id.starts_with("tree_") => "wood_thick",
            Group::Nature => "foliage_dense",
            _ => "sheet_metal",
        },
    }
}

fn group(g: Group) -> &'static str {
    match g {
        Group::Vehicle => "vehicles",
        Group::Port | Group::Industrial => "yard",
        Group::Street => "street",
        Group::Nature => "nature",
    }
}

/// A budget with a little room over the prop's triangles now.
pub fn budget(tris: usize) -> u32 {
    ((tris as f32 * 1.1 / 20.0).ceil() * 20.0) as u32
}

/// `yard.ron`'s text from the prop catalog.
pub fn yard_ron() -> String {
    let mut s = String::from(
        "// The kit's yard, street, vehicle and nature pieces that are Harbour's props as they are\n\
         // (vetf_art::harbour::props::CATALOG; design/systems/MAP_KIT.md 2.6). First written by vetf_art's kit::props\n\
         // (`KIT_WRITE_YARD=1 cargo test -p vetf_art kit::`), kept by hand since: sizes, limits, materials and budgets\n\
         // are tunable here with no build. Each piece is one part with one material (penetration.ron's ids); another\n\
         // size than the default stretches the prop.\n(\n    pieces: [\n",
    );
    for p in CATALOG {
        let (l, w, h) = p.size;
        let tris = crate::harbour::props::mesh(p).triangles();
        let tree = p.id.starts_with("tree_");
        let collision = if tree { "Trunk(radius_m: 0.3)" } else { "Box" };
        let part = if tree { "trunk" } else { "body" };
        s.push_str(&format!(
            "        (id: \"{}\", name: \"{}\", group: \"{}\",\n         size: (default: ({l:?}, {w:?}, {h:?}), min: ({:?}, {:?}, {:?}), max: ({:?}, {:?}, {:?})),\n         collision: {collision}, parts: [(name: \"{part}\", phys: \"{}\")], budget_tris: {}),\n",
            p.id,
            p.name,
            group(p.group),
            l * 0.5,
            w * 0.5,
            h * 0.5,
            l * 2.0,
            w * 2.0,
            h * 2.0,
            material(p),
            budget(tris),
        ));
    }
    s.push_str("    ],\n)\n");
    s
}
