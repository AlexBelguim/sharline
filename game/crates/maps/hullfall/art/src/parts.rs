//! The LONG PATIENCE's parts, modelled in Blender (`assets/maps/hullfall/hub.py`, `cryo_*.py`) from the same calls that make
//! their solids ([`vetf_map_hullfall::parts`]). Until the ship's new ground is in, they hang over the map for capture's
//! `ship: hub` and `ship: cryo`.
use super::*;
use vetf_map_hullfall::parts::{Lamp, Part};

/// Where it hangs: 3 km up, its nose east.
pub fn frame(part: Part) -> Frame {
    let y = match part {
        Part::Hub | Part::Storage | Part::SkinHub => 400.0,
        Part::Cockpit | Part::SkinNose | Part::Crew | Part::SkinCrew => 1600.0,
        Part::Tail | Part::SkinTail => 2200.0,
        _ => 1000.0,
    };
    Frame { o: Vec3::new(200.0 + part.along(), y, 3000.0), ..Frame::WORLD }
}

/// A lamp's colour and its light a metre away (lux).
fn glow(kind: &str) -> (Color, f32) {
    match kind.trim_start_matches("pw_") {
        "work" => (Color::srgb(1.0, 0.94, 0.82), 5200.0),
        "service" => (Color::srgb(1.0, 0.50, 0.24), 900.0),
        "fire" => (Color::srgb(1.0, 0.52, 0.20), 1500.0),
        "pod" => (Color::srgb(0.45, 1.0, 0.92), 160.0),
        // the drives' fuel, what is left of it
        "fuel" => (Color::srgb(0.30, 0.72, 1.0), 700.0),
        "alarm" => (Color::srgb(1.0, 0.22, 0.10), 300.0),
        "sky" => (Color::srgb(0.58, 0.72, 1.0), 9000.0),
        "room" => (Color::srgb(1.0, 0.87, 0.68), 2600.0),
        _ => (Color::srgb(1.0, 0.84, 0.62), 2300.0),
    }
}

/// A part's root.
#[derive(Component)]
pub struct PartArt(pub Part);

/// Hangs a part over the map. Only capture asks for it, so nobody else loads the model.
pub fn show(world: &mut World, part: Part) {
    show_at(world, part, &frame(part));
}

/// Puts a part's model and lamps at `at`, once.
pub fn show_at(world: &mut World, part: Part, at: &Frame) {
    if world.query::<&PartArt>().iter(world).any(|p| p.0 == part) {
        return;
    }
    let server = world.resource::<AssetServer>().clone();
    let mut commands = world.commands();
    let parent = commands
        .spawn((
            Name::new(part.name()),
            PartArt(part),
            frame_transform(at),
            Visibility::default(),
            DespawnOnExit(AppState::InGame),
        ))
        .id();
    // rooms with walls, floor and lamps of their own are models beside the part's, in its frame
    let rooms: &[&str] = if part == Part::Hub { &["clinic", "galley", "land_office", "bar", "records"] } else { &[] };
    for file in std::iter::once(part.name()).chain(rooms.iter().copied()) {
        commands.spawn((
            Name::new("Ship model"),
            WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset(format!("maps/hullfall/{file}.glb")))),
            Transform::default(),
            Visibility::Inherited,
            ChildOf(parent),
        ));
    }
    lamps(&mut commands, parent, &part.data().lamps, Some(part));
    fill(&mut commands, parent, part);
    world.flush();
}

/// What a part's lamps throw back in its hall while it has power.
fn fill(commands: &mut Commands, parent: Entity, part: Part) {
    for f in vetf_map_hullfall::power::data().fill.iter().filter(|f| f.part == part) {
        let Some(powered) = super::power::Powered::new(part, f.at, f.lm) else { continue };
        commands.spawn((
            Name::new("Ship fill light"),
            PointLight {
                color: glow("pw_room").0,
                intensity: 0.0,
                range: f.reach_m,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_translation(to_bevy(f.at)),
            powered,
            Visibility::Hidden,
            ChildOf(parent),
        ));
    }
}

/// The lights of a part or a spot, in its own frame.
pub fn lamps(commands: &mut Commands, parent: Entity, all: &[Lamp], part: Option<Part>) {
    for l in all {
        let (color, lux) = glow(&l.kind);
        // the big ring lamps hang high and light the whole hall
        let hers = part.is_some() && l.kind.starts_with("pw_");
        let gain = &vetf_map_hullfall::power::data().lamps;
        let (far, reach) = match (hers, l.reach_m > gain.high_m) {
            (true, true) => (gain.high_gain, l.reach_m * gain.high_reach),
            (true, false) if (gain.gallery_m.0..gain.gallery_m.1).contains(&l.reach_m) => (gain.gain, l.reach_m),
            (false, true) => (7.0, l.reach_m),
            _ => (1.0, l.reach_m),
        };
        let full = lux * far * 4.0 * std::f32::consts::PI;
        // hers burn only while the section has power
        let powered =
            part.filter(|_| l.kind.starts_with("pw_")).and_then(|p| super::power::Powered::new(p, l.at, full));
        let mut lamp = commands.spawn((
            Name::new("Ship lamp"),
            PointLight {
                color,
                intensity: if powered.is_some() { 0.0 } else { full },
                range: reach,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_translation(to_bevy(l.at)),
            ChildOf(parent),
        ));
        if let Some(p) = powered {
            lamp.insert((p, Visibility::Hidden));
        }
    }
}
