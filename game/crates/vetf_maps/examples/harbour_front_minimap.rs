//! Bake the combined harbour from its static geometry and Frontline place names.
use layout::FrontRole;
use std::{fs, io::BufWriter, path::Path};
use vetf_map_harbour_front::{MAP_ID, layout};
use vetf_sim::frontline::FrontlineFile;
use vetf_sim::maps::harbour_yard::Role;
use vetf_sim::minimap::{MinimapData, Poi, PoiKind, paths_for, source};
use vetf_sim::movement::collision::Look;

const GENERATOR: &str = "cd game && cargo run -p vetf_maps --example harbour_front_minimap";

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    let data = MinimapData::parse(&fs::read_to_string(assets.join("data/minimap.ron"))?)?;
    let (mut level, art) = layout::build();
    // Cut away overhead structures in this drawing only. The ship is its own ground
    // plane so the aisles between deck stacks remain visible at minimap scale.
    for b in &mut level.world.brushes {
        if let Some(p) = art.pieces.iter().find(|p| p.min == b.min && p.max == b.max) {
            match p.role {
                FrontRole::Ground if b.look == Look::Concrete => b.look = Look::Paving,
                FrontRole::DepotRoof | FrontRole::Canopy | FrontRole::ShelterRoof => b.look = Look::Invisible,
                FrontRole::DepotWall if p.min.y > 2.0 => b.look = Look::Invisible,
                FrontRole::Plating if p.max.y == layout::DECK_Z => b.look = Look::Paving,
                FrontRole::ShipCover | FrontRole::Forecastle => b.look = Look::Paving,
                FrontRole::Hull | FrontRole::Plating | FrontRole::Window => b.look = Look::Invisible,
                FrontRole::Bulkhead if p.min.y != layout::DECK_Z => b.look = Look::Invisible,
                FrontRole::Equipment(_) if p.min.y < layout::DECK_Z && -p.min.z >= 65.0 => b.look = Look::Invisible,
                FrontRole::AccomDeck => b.look = Look::Invisible,
                FrontRole::FlatRoof | FrontRole::Awning | FrontRole::ShedRoof | FrontRole::Tunnel => {
                    b.look = Look::Invisible
                }
                FrontRole::Runway | FrontRole::HungPanel(_) => b.look = Look::Invisible,
                FrontRole::Wall(_) if p.min.y > 2.0 && -p.min.z > -60.0 => b.look = Look::Invisible,
                _ => {}
            }
        } else if let Some(p) = art.yard.pieces.iter().find(|p| p.min == b.min && p.max == b.max) {
            match p.role {
                Role::ShedRoof | Role::GatehouseRoof => b.look = Look::Invisible,
                Role::ShedWall | Role::GatehouseWall if p.min.y > 2.0 => b.look = Look::Invisible,
                _ => {}
            }
        }
    }
    let fronts = FrontlineFile::embedded();
    let mut places: Vec<Poi> = fronts
        .map(MAP_ID)
        .ok_or("missing Harbour Front posts")?
        .posts
        .iter()
        .map(|post| {
            let p = post.centre();
            Poi { id: post.id.clone(), name: post.name.clone(), at: [p.x, p.z], kind: PoiKind::Place }
        })
        .collect();
    // V2's ground (design/maps/harbour_front/V2.md): no posts, but names on the map
    for (id, name, x, y) in [
        ("staff", "STAFF DISTRICT", 135.0, -39.0),
        ("town", "TOWN STEPS", 54.0, -76.0),
        ("backreach", "THE BACKREACH", 197.0, 26.0),
        ("berth0", "BERTH 0", 272.0, 51.0),
    ] {
        places.push(Poi { id: id.into(), name: name.into(), at: [x, -y], kind: PoiKind::Place });
    }
    let scene = source::level_scene(&level, None, places);
    let map = source::generate(MAP_ID, &scene, &data.style, source::around(scene.playable, 10.0), 5.0, 4096, GENERATOR);
    let (bounds, image) = paths_for(MAP_ID);
    let pic = map.picture;
    let mut enc = png::Encoder::new(BufWriter::new(fs::File::create(assets.join(image))?), pic.width, pic.height);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.set_compression(png::Compression::High);
    let mut writer = enc.write_header()?;
    writer.write_image_data(&pic.rgba)?;
    writer.finish()?;
    let ron =
        map.bounds.to_ron().replace("cd game && cargo run -p vetf_sim --example make_minimaps --release", GENERATOR);
    fs::write(assets.join(bounds), ron)?;
    Ok(())
}
