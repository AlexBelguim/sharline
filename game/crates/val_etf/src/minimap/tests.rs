use super::markers::*;
use super::view::{extract_condition, extract_kind_label};
use super::*;
use std::f32::consts::FRAC_PI_2;
use vetf_sim::level::Team;
use vetf_sim::minimap::{MinimapRules, Profile, Shape, WidgetFrame};

fn look() -> MinimapData {
    MinimapData::embedded()
}

fn rules() -> MinimapRules {
    vetf_sim::GameData::embedded().rules.minimap
}

fn bounds() -> MinimapBounds {
    MinimapBounds {
        schema: vetf_sim::minimap::BOUNDS_SCHEMA,
        map_id: "test".into(),
        image: "minimap.png".into(),
        size: [400, 400],
        min: [-100.0, -100.0],
        max: [100.0, 100.0],
        playable: [-90.0, -90.0, 90.0, 90.0],
        pois: vec![vetf_sim::minimap::Poi {
            id: "A".into(),
            name: "Alpha".into(),
            kind: vetf_sim::minimap::PoiKind::Hot,
            at: [10.0, 10.0],
        }],
        generator: "test".into(),
    }
}

fn palette() -> Palette {
    Palette {
        ally: Color::srgb(0.0, 1.0, 0.0),
        enemy: Color::srgb(1.0, 0.0, 0.0),
        you: Color::WHITE,
        extract: Color::srgb(0.0, 0.5, 0.0),
        extract_closed: Color::srgb(1.0, 0.5, 0.0),
        bounty: Color::srgb(1.0, 0.8, 0.0),
        north: Color::srgb(0.7, 0.9, 1.0),
        label: Color::srgb(0.8, 0.8, 0.8),
    }
}

fn other(id: u64, team: Option<Team>, x: f32) -> Other {
    Other { id, name: format!("p{id}"), team, pos: Vec3::new(x, 0.0, 0.0), yaw: 0.0, dead: false, bounty: false }
}

/// A team deathmatch from team A's side: two teammates (one close, one far), two enemies.
fn tdm() -> Snapshot {
    Snapshot {
        rules: rules().tdm,
        teams: true,
        me: Some(Me { id: 1, pos: Vec3::ZERO, yaw: 0.0, team: Some(Team::A) }),
        others: vec![
            other(2, Some(Team::A), 10.0),
            other(3, Some(Team::A), 200.0),
            other(4, Some(Team::B), 5.0),
            other(5, Some(Team::B), 20.0),
        ],
        pings: vec![],
        extracts: vec![ExtractMark { name: "Gate".into(), at: Vec3::new(0.0, 0.0, -20.0), open: true }],
        spawns: vec![(Team::A, Vec3::new(-30.0, 0.0, 0.0)), (Team::B, Vec3::new(30.0, 0.0, 0.0))],
        objectives: vec![],
    }
}

fn mini<'a>(b: &'a MinimapBounds, me: &Me, north_up: bool) -> Layout<'a> {
    let l = look();
    let half = l.widget.size().min_element() * 0.5;
    let turn = if north_up { 0.0 } else { me.yaw };
    Layout {
        kind: ViewKind::Mini,
        bounds: b,
        frame: WidgetFrame::view(b, Vec2::new(me.pos.x, me.pos.z), turn, l.widget.half_m(l.zoom.tdm)),
        shape: l.widget.shape,
        inset: l.widget.rim_inset_px / half,
        scale: 1.0,
        north_up,
    }
}

fn full(b: &MinimapBounds) -> Layout<'_> {
    Layout {
        kind: ViewKind::Full,
        bounds: b,
        frame: WidgetFrame::whole(),
        shape: Shape::RoundedSquare { corner: 0.0 },
        inset: 0.0,
        scale: 1.25,
        north_up: true,
    }
}

fn keys(specs: &[Spec]) -> Vec<Key> {
    specs.iter().map(|s| s.key.clone()).collect()
}

#[test]
fn enemies_never_show_teammates_do() {
    let b = bounds();
    let s = tdm();
    for layout in [mini(&b, &s.me.unwrap(), false), full(&b)] {
        let k = keys(&specs(&s, &layout, &look(), &palette()));
        assert!(k.contains(&Key::Player(2)), "{k:?}");
        // the far teammate rides the minimap's rim, and is off the full map's 200 m picture
        assert_eq!(k.contains(&Key::Player(3)), layout.kind == ViewKind::Mini, "{k:?}");
        for enemy in [4, 5] {
            assert!(
                !k.iter().any(|k| matches!(k, Key::Player(i) | Key::Name(i) | Key::Bounty(i) if *i == enemy)),
                "enemy {enemy} shows: {k:?}"
            );
        }
        assert!(k.contains(&Key::Me) && k.contains(&Key::Cone));
    }
    // free-for-all: no sides, so nobody is a teammate
    let mut ffa = tdm();
    ffa.rules = rules().ffa;
    ffa.teams = false;
    let k = keys(&specs(&ffa, &mini(&b, &ffa.me.unwrap(), false), &look(), &palette()));
    assert!(!k.iter().any(|k| matches!(k, Key::Player(_) | Key::Name(_))), "{k:?}");
    // a dead teammate is not shown
    let mut dead = tdm();
    dead.others[0].dead = true;
    let k = keys(&specs(&dead, &mini(&b, &dead.me.unwrap(), false), &look(), &palette()));
    assert!(!k.contains(&Key::Player(2)));
}

#[test]
fn names_show_when_close_on_the_minimap_and_always_on_the_full_map() {
    let b = bounds();
    let s = tdm();
    let k = keys(&specs(&s, &mini(&b, &s.me.unwrap(), false), &look(), &palette()));
    assert!(k.contains(&Key::Name(2)), "10 m away: named");
    assert!(!k.contains(&Key::Name(3)), "200 m away (on the rim): not named");
    let k = keys(&specs(&s, &full(&b), &look(), &palette()));
    assert!(k.contains(&Key::Name(2)));
    // the far one is off this 200 m picture: not on the full map either
    assert!(!k.contains(&Key::Player(3)));
}

#[test]
fn a_far_teammate_rides_the_rim() {
    let b = bounds();
    let s = tdm();
    let specs = specs(&s, &mini(&b, &s.me.unwrap(), true), &look(), &palette());
    let far = specs.iter().find(|x| x.key == Key::Player(3)).expect("on the rim");
    let shape = look().widget.shape;
    assert!(shape.sdf(far.n) < 0.0 && far.n.x > 0.5, "{:?}", far.n);
}

#[test]
fn pings_extracts_spawns_and_bounties_follow_the_mode_rules() {
    let b = bounds();
    let mut s = tdm();
    s.pings = vec![(4, Vec3::new(5.0, 0.0, 0.0), 0.2, 2.0)];
    let k = keys(&specs(&s, &mini(&b, &s.me.unwrap(), false), &look(), &palette()));
    assert!(k.contains(&Key::Ping(4)) && k.contains(&Key::PingRing(4)), "a ping in team deathmatch");
    assert!(k.contains(&Key::Spawn(0)) && k.contains(&Key::Spawn(1)), "both spawn areas");
    assert!(!k.contains(&Key::Extract(0)), "no extracts outside extraction");
    // an expired ping is gone
    s.pings = vec![(4, Vec3::new(5.0, 0.0, 0.0), 2.0, 2.0)];
    let k = keys(&specs(&s, &mini(&b, &s.me.unwrap(), false), &look(), &palette()));
    assert!(!k.contains(&Key::Ping(4)));
    // extraction rules: extracts, no pings even if one is in the list, no spawn areas
    let mut x = tdm();
    x.rules = rules().extraction;
    x.pings = vec![(4, Vec3::new(5.0, 0.0, 0.0), 0.2, 2.0)];
    let k = keys(&specs(&x, &mini(&b, &x.me.unwrap(), false), &look(), &palette()));
    assert!(k.contains(&Key::Extract(0)) && !k.contains(&Key::Ping(4)) && !k.contains(&Key::Spawn(0)), "{k:?}");
    let k = keys(&specs(&x, &full(&b), &look(), &palette()));
    assert!(k.contains(&Key::ExtractName(0)), "the full map names extracts");
    assert!(k.contains(&Key::Poi(0)), "and places");
    // free-for-all: a bounty shows (it is revealed through walls anyway); the range: never
    let mut ffa = tdm();
    ffa.rules = rules().ffa;
    ffa.teams = false;
    ffa.others[2].bounty = true;
    let k = keys(&specs(&ffa, &mini(&b, &ffa.me.unwrap(), false), &look(), &palette()));
    assert!(k.contains(&Key::Bounty(4)));
    ffa.rules = rules().range;
    let k = keys(&specs(&ffa, &mini(&b, &ffa.me.unwrap(), false), &look(), &palette()));
    assert!(!k.contains(&Key::Bounty(4)));
}

#[test]
fn rotating_keeps_your_arrow_up_and_north_rides_the_rim() {
    let b = bounds();
    let mut s = tdm();
    s.me = Some(Me { id: 1, pos: Vec3::ZERO, yaw: FRAC_PI_2, team: Some(Team::A) });
    let me = s.me.unwrap();
    let rot = specs(&s, &mini(&b, &me, false), &look(), &palette());
    let arrow = rot.iter().find(|x| x.key == Key::Me).unwrap();
    assert!(arrow.angle.abs() < 1e-4 && arrow.n.length() < 1e-4, "up, at the centre");
    // facing west, north is to the right
    let north = rot.iter().find(|x| x.key == Key::North).unwrap();
    assert!(north.n.x > 0.7 && north.n.y.abs() < 1e-3, "{:?}", north.n);
    // north up: the arrow turns (a quarter turn anticlockwise), no north mark
    let up = specs(&s, &mini(&b, &me, true), &look(), &palette());
    let arrow = up.iter().find(|x| x.key == Key::Me).unwrap();
    assert!((arrow.angle + FRAC_PI_2).abs() < 1e-4, "{}", arrow.angle);
    assert!(!up.iter().any(|x| x.key == Key::North));
}

#[test]
fn the_scramble_runs_down_and_eases_off() {
    let mut s = HudScramble::default();
    assert_eq!(s.level(0.8), 0.0);
    s.hit(0.9, 3.0);
    assert_eq!(s.level(0.8), 0.9);
    s.hit(0.5, 1.0);
    assert_eq!((s.strength, s.left_s), (0.9, 3.0), "a weaker, shorter hit changes nothing");
    s.tick(2.6);
    assert!(s.level(0.8) < 0.9 && s.level(0.8) > 0.0, "easing off");
    s.tick(1.0);
    assert_eq!(s, HudScramble::default());
}

#[test]
fn extract_details_read_well() {
    assert_eq!(extract_kind_label("always", None), "ALWAYS OPEN");
    assert_eq!(extract_kind_label("timed", Some(1200.0)), "TIMED · OPENS AT 20:00");
    assert_eq!(
        extract_condition("pay, boat comes in 40 s (ALL spawns: call post on the jetty)"),
        "Pay, boat comes in 40 s · every spawn"
    );
    assert_eq!(extract_condition("no backpack (E spawns: a culvert)"), "No backpack · east spawns");
    assert_eq!(extract_condition("always open"), "Always open");
}

/// Every map PLAY offers (the map registry, `data/maps.ron`; a map whose files are not in yet is left out) has its
/// minimap: a cached picture whose bounds read and match the image, or, for a map added since (not cached yet), a
/// picture the game can draw from its collision.
#[test]
fn every_registered_map_has_a_minimap() {
    let root = crate::config::assets_root();
    let maps = crate::hub::maps::MapRegistry::embedded();
    for id in maps.maps.iter().map(|m| m.id.as_str()).filter(|id| maps.available(id)) {
        match source_for(root, id) {
            Source::Cached(path, b) => {
                b.validate().unwrap_or_else(|e| panic!("{id}: {e}"));
                // The optimized Showhome v3 core (DESIGN_DELTAS 84) is the core: it shows the core's picture.
                let content = if vetf_sim::maps::showhome_v3::is_optimized(id) {
                    vetf_sim::maps::showhome_v3::MAP_ID
                } else {
                    id
                };
                assert_eq!(b.map_id, content, "{id}: the bounds are for another map");
                let bytes = std::fs::read(root.join(&path)).unwrap();
                assert!(bytes.starts_with(b"\x89PNG\r\n\x1a\n"), "{id}: {path} is not a PNG (an LFS pointer?)");
                let dim = |o: usize| u32::from_be_bytes(bytes[o..o + 4].try_into().unwrap());
                assert_eq!([dim(16), dim(20)], b.size, "{id}: the image size and its bounds disagree");
                assert!(b.playable[0] >= b.min[0] - 1.0 && b.playable[2] <= b.max[0] + 1.0, "{id}");
            }
            Source::Fallback(why) => {
                eprintln!("{id}: no cached minimap ({why}); the game draws one. Run make_minimaps.");
                let level = crate::config::level_by_name(id);
                let g = vetf_sim::minimap::source::fallback(&level, &look().style, 512);
                g.bounds.validate().unwrap_or_else(|e| panic!("{id}: fallback: {e}"));
            }
        }
    }
    // the maps of this build are cached, not drawn in game
    for id in ["showhome", "showhome_v3", "showhome_full", "extraction", "range"] {
        assert!(matches!(source_for(root, id), Source::Cached(..)), "{id}: run make_minimaps");
    }
}

#[test]
fn every_profile_has_a_zoom_and_the_rules_load() {
    let r = rules();
    for p in Profile::ALL {
        assert!(look().zoom.get(p) > 0.0, "{p:?}");
        assert!(r.get(p).minimap, "{p:?} has the minimap");
    }
}

/// The systems' queries do not overlap (Bevy checks when a system is first set up).
#[test]
fn the_systems_set_up() {
    let mut world = World::new();
    let mut a = IntoSystem::into_system(view::update_views);
    a.initialize(&mut world);
    let mut b = IntoSystem::into_system(view::track_pings);
    b.initialize(&mut world);
    let mut c = IntoSystem::into_system(view::attach_widget);
    c.initialize(&mut world);
    let mut d = IntoSystem::into_system(view::toggle_full_map);
    d.initialize(&mut world);
    let mut e = IntoSystem::into_system(load_map);
    e.initialize(&mut world);
}

/// The shader compiles and validates (naga, as Bevy builds it); Bevy's UI vertex output is stood in for by a stub.
#[test]
fn the_shader_compiles() {
    use naga_oil::compose::{ComposableModuleDescriptor, Composer, NagaModuleDescriptor, ShaderLanguage, ShaderType};
    let stub = "#define_import_path bevy_ui::ui_vertex_output
        struct UiVertexOutput {
            @location(0) uv: vec2<f32>,
            @location(1) border_widths: vec4<f32>,
            @location(2) border_radius: vec4<f32>,
            @location(3) @interpolate(flat) size: vec2<f32>,
            @builtin(position) position: vec4<f32>,
        };";
    let source = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/shaders/minimap.wgsl"))
        .expect("minimap.wgsl");
    let mut composer = Composer::default();
    composer
        .add_composable_module(ComposableModuleDescriptor {
            source: stub,
            file_path: "ui_vertex_output.wgsl",
            language: ShaderLanguage::Wgsl,
            ..Default::default()
        })
        .unwrap();
    let module = composer
        .make_naga_module(NagaModuleDescriptor {
            source: &source,
            file_path: "shaders/minimap.wgsl",
            shader_type: ShaderType::Wgsl,
            ..Default::default()
        })
        .unwrap_or_else(|e| panic!("{}", e.emit_to_string(&composer)));
    let mut v = naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::all());
    v.validate(&module).unwrap_or_else(|e| panic!("{e:?}"));
    assert!(module.entry_points.iter().any(|e| e.name == "fragment"));
    // the uniform the shader reads is the one the material sends: nine vec4s (six, and the battle royale's circles)
    assert_eq!(std::mem::size_of::<MapUniform>(), 9 * 16);
}

/// SHOW MINIMAP is on and ROTATE is the default; a file from before the minimap (its MINIMAP row was disabled, so
/// NORTH UP there is the old default) turns to ROTATE, while a current file keeps a chosen NORTH UP.
#[test]
fn settings_default_to_a_rotating_minimap() {
    use crate::settings::{Minimap as Choice, embedded};
    let d = embedded();
    assert!(d.defaults.hud.show_minimap);
    assert_eq!(d.defaults.hud.minimap, Choice::Rotate);
    let mut old = d.defaults.clone();
    old.version = 2;
    old.hud.minimap = Choice::NorthUp;
    assert!(old.migrate(&d.defaults));
    assert_eq!(old.hud.minimap, Choice::Rotate);
    let mut chosen = d.defaults.clone();
    chosen.hud.minimap = Choice::NorthUp;
    assert!(!chosen.migrate(&d.defaults));
    assert_eq!(chosen.hud.minimap, Choice::NorthUp, "a choice made since stays");
    // the full map has its key, M by default
    assert_eq!(d.defaults.keybinds.slot(crate::settings::Action::Map, 0).map(|b| b.label()), Some("M".into()));
}
