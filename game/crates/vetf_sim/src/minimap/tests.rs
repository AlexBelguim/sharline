use super::*;
use std::f32::consts::{FRAC_PI_2, PI};

fn bounds() -> MinimapBounds {
    MinimapBounds {
        schema: BOUNDS_SCHEMA,
        map_id: "test".into(),
        image: "minimap.png".into(),
        size: [400, 200],
        min: [-100.0, -50.0],
        max: [100.0, 50.0],
        playable: [-90.0, -40.0, 90.0, 40.0],
        pois: vec![Poi { id: "A".into(), name: "Alpha".into(), kind: PoiKind::Hot, at: [10.0, -5.0] }],
        generator: "test".into(),
    }
}

fn close(a: Vec2, b: Vec2) -> bool {
    (a - b).length() < 1e-4
}

#[test]
fn image_uv_runs_east_and_south() {
    let b = bounds();
    assert_eq!(b.px_per_m(), 2.0);
    assert!(close(b.uv(Vec2::new(-100.0, -50.0)), Vec2::ZERO));
    assert!(close(b.uv(Vec2::new(100.0, 50.0)), Vec2::ONE));
    // north (-z) is the top row
    assert!(b.uv(Vec2::new(0.0, -40.0)).y < b.uv(Vec2::new(0.0, 40.0)).y);
    assert!(close(b.world(b.uv(Vec2::new(12.0, -7.0))), Vec2::new(12.0, -7.0)));
}

#[test]
fn north_up_view_puts_north_at_the_top_and_east_on_the_right() {
    let b = bounds();
    let f = WidgetFrame::view(&b, Vec2::new(10.0, 10.0), 0.0, Vec2::splat(20.0));
    assert!(close(f.n_of_world(&b, Vec2::new(10.0, 10.0)), Vec2::ZERO));
    assert!(close(f.n_of_world(&b, Vec2::new(10.0, -10.0)), Vec2::new(0.0, -1.0)), "20 m north: the top edge");
    assert!(close(f.n_of_world(&b, Vec2::new(30.0, 10.0)), Vec2::new(1.0, 0.0)), "20 m east: the right edge");
    // zoom: half the span puts the same point twice as far out
    let tight = WidgetFrame::view(&b, Vec2::new(10.0, 10.0), 0.0, Vec2::splat(10.0));
    assert!(close(tight.n_of_world(&b, Vec2::new(20.0, 10.0)), Vec2::new(1.0, 0.0)));
}

#[test]
fn the_rotating_view_puts_the_facing_up() {
    let b = bounds();
    let me = Vec2::new(5.0, -3.0);
    for yaw in [0.0, 0.7, FRAC_PI_2, PI, -2.0, 4.0] {
        let f = WidgetFrame::view(&b, me, yaw, Vec2::splat(30.0));
        // 15 m ahead (the sim's forward: -sin, -cos) is straight up, half way to the edge
        let ahead = me + Vec2::new(-yaw.sin(), -yaw.cos()) * 15.0;
        assert!(close(f.n_of_world(&b, ahead), Vec2::new(0.0, -0.5)), "yaw {yaw}");
        // and to the right of the facing is right
        let right = me + Vec2::new(yaw.cos(), -yaw.sin()) * 15.0;
        assert!(close(f.n_of_world(&b, right), Vec2::new(0.5, 0.0)), "yaw {yaw}");
        // the arrow of a player facing the same way points up
        assert!(clockwise_from_up(f.facing(&b, yaw)).abs() < 1e-4, "yaw {yaw}");
    }
    // facing west (yaw 90 degrees), north is on the right
    let f = WidgetFrame::view(&b, me, FRAC_PI_2, Vec2::splat(30.0));
    assert!(close(f.n_of_world(&b, me + Vec2::new(0.0, -15.0)), Vec2::new(0.5, 0.0)));
}

#[test]
fn uv_and_widget_points_round_trip() {
    let b = bounds();
    let f = WidgetFrame::view(&b, Vec2::new(-20.0, 7.0), 1.234, Vec2::new(25.0, 40.0));
    for n in [Vec2::ZERO, Vec2::new(1.0, -1.0), Vec2::new(-0.3, 0.8)] {
        assert!(close(f.n_of_uv(f.uv(n)), n));
    }
    // the centre of the widget shows the centre point
    assert!(close(b.world(f.uv(Vec2::ZERO)), Vec2::new(-20.0, 7.0)));
    let whole = WidgetFrame::whole();
    assert!(close(whole.uv(Vec2::new(-1.0, -1.0)), Vec2::ZERO) && close(whole.uv(Vec2::ONE), Vec2::ONE));
}

#[test]
fn arrows_turn_clockwise_from_up() {
    let b = bounds();
    let north_up = WidgetFrame::view(&b, Vec2::ZERO, 0.0, Vec2::splat(30.0));
    // north-up: facing north points up, facing east (yaw -90 degrees) points right (a quarter turn clockwise)
    assert!(clockwise_from_up(north_up.facing(&b, 0.0)).abs() < 1e-4);
    assert!((clockwise_from_up(north_up.facing(&b, -FRAC_PI_2)) - FRAC_PI_2).abs() < 1e-4);
    assert!((clockwise_from_up(north_up.facing(&b, FRAC_PI_2)) + FRAC_PI_2).abs() < 1e-4);
    // rotating with me facing west: a teammate facing north points right
    let turned = WidgetFrame::view(&b, Vec2::ZERO, FRAC_PI_2, Vec2::splat(30.0));
    assert!((clockwise_from_up(turned.facing(&b, 0.0)) - FRAC_PI_2).abs() < 1e-4);
}

#[test]
fn markers_beyond_the_rim_ride_it() {
    let circle = Shape::Circle;
    let (n, clamped) = circle.clamp(Vec2::new(3.0, 0.0), 0.1);
    assert!(clamped && close(n, Vec2::new(0.9, 0.0)), "{n}");
    let (n, clamped) = circle.clamp(Vec2::new(0.2, 0.3), 0.1);
    assert!(!clamped && close(n, Vec2::new(0.2, 0.3)));
    let square = Shape::RoundedSquare { corner: 0.2 };
    // straight out on an axis: to the flat side
    let (n, clamped) = square.clamp(Vec2::new(0.0, -5.0), 0.0);
    assert!(clamped && (n.y + 1.0).abs() < 1e-3 && n.x.abs() < 1e-6, "{n}");
    // on the diagonal: the rounded corner, inside the square's corner
    let (n, _) = square.clamp(Vec2::new(4.0, 4.0), 0.0);
    assert!(n.x < 1.0 && n.x > 0.85 && (n.x - n.y).abs() < 1e-4, "{n}");
    assert!(square.sdf(n).abs() < 1e-3);
}

#[test]
fn bounds_load_round_trip_and_reject_nonsense() {
    let b = bounds();
    let text = b.to_ron();
    assert!(text.starts_with("// The minimap image"));
    assert_eq!(MinimapBounds::parse(&text).unwrap(), b);
    let mut bad = b.clone();
    bad.max = bad.min;
    assert!(bad.validate().is_err(), "an empty rectangle");
    let mut bad = b.clone();
    bad.size = [400, 400];
    assert!(bad.validate().is_err(), "pixels that are not square");
    let mut bad = b.clone();
    bad.schema = 99;
    assert!(bad.validate().is_err(), "a schema from the future");
    assert!(MinimapBounds::parse("(schema: 1)").is_err());
}

#[test]
fn minimap_files_live_in_the_map_folders() {
    assert_eq!(paths_for("extraction").1, PathBuf::from("maps/extraction/minimap.png"));
    assert_eq!(paths_for("Showhome").0, PathBuf::from("maps/showhome/minimap.ron"));
    assert_eq!(paths_for("showhome_v3").1, PathBuf::from("maps/showhome_v3/minimap.png"));
    assert_eq!(paths_for("showhome_full").1, PathBuf::from("maps/showhome_v3/minimap_full.png"));
    assert_eq!(paths_for("range").1, PathBuf::from("maps/range/minimap.png"));
}

fn rules() -> MinimapRules {
    crate::GameData::embedded().rules.minimap
}

#[test]
fn every_mode_has_the_minimap_and_extraction_leaves_it_to_the_host() {
    let r = rules();
    assert_eq!(r.problem(), None);
    for p in [Profile::Tdm, Profile::Ffa, Profile::Range] {
        assert!(r.shown(p, None), "{p:?}");
        assert!(!r.get(p).host_setting, "{p:?}: not a host setting");
    }
    let x = r.get(Profile::Extraction);
    assert!(x.minimap && x.host_setting, "extraction: a host setting");
    assert!(r.shown(Profile::Extraction, None), "on by default");
    assert!(r.shown(Profile::Extraction, Some(true)));
    assert!(!r.shown(Profile::Extraction, Some(false)), "the host turned it off");
    // a host choice means nothing where the mode does not give the host the say
    assert!(r.shown(Profile::Tdm, Some(false)));
    // extracts in extraction only; spawn areas in team deathmatch only; pings off in the range and extraction
    assert!(x.extracts && !r.tdm.extracts && !r.ffa.extracts);
    assert!(r.tdm.spawn_zones && !r.ffa.spawn_zones);
    assert!(r.tdm.gunfire_pings && r.ffa.gunfire_pings && !r.range.gunfire_pings && !x.gunfire_pings);
    // the shipped rules are the defaults a rules file without the section gets
    assert_eq!(r, MinimapRules::default());
}

#[test]
fn the_extraction_map_plays_by_the_extraction_rules() {
    assert_eq!(Profile::of(Mode::Tdm, "showhome"), Profile::Tdm);
    assert_eq!(Profile::of(Mode::Ffa, "showhome_v3"), Profile::Ffa);
    assert_eq!(Profile::of(Mode::Range, "range"), Profile::Range);
    assert_eq!(Profile::of(Mode::Ffa, "Extraction"), Profile::Extraction);
    assert_eq!(Profile::of(Mode::Tdm, "extraction"), Profile::Extraction);
}

#[test]
fn only_unsuppressed_enemy_shots_close_by_ping() {
    let r = rules().tdm;
    let me = Vec3::new(0.0, 1.0, 0.0);
    let shot = |x: f32, suppressed: bool| Gunshot { shooter: 7, at: Vec3::new(x, 1.5, 0.0), suppressed };
    let near = r.ping_radius_m * 0.5;
    assert!(ping_for(&r, &shot(near, false), me, true), "an enemy's shot close by");
    assert!(!ping_for(&r, &shot(near, true), me, true), "a suppressor hides it");
    assert!(!ping_for(&r, &shot(near, false), me, false), "a teammate (or yourself) never pings");
    assert!(!ping_for(&r, &shot(r.ping_radius_m + 1.0, false), me, true), "beyond the radius");
    assert!(ping_for(&r, &shot(r.ping_radius_m - 0.01, false), me, true), "just inside it");
    let off = ProfileRules { gunfire_pings: false, ..r };
    assert!(!ping_for(&off, &shot(near, false), me, true), "a mode without pings");
    let hidden = ProfileRules { minimap: false, ..r };
    assert!(!ping_for(&hidden, &shot(near, false), me, true), "a mode without the minimap");
    assert!(!ping_for(&rules().extraction, &shot(near, false), me, true), "extraction: pings off");
}

#[test]
fn pings_last_their_duration_one_per_shooter() {
    let life = rules().tdm.ping_s;
    let mut p = Pings::default();
    p.add(1, Vec3::ZERO);
    p.add(2, Vec3::X);
    p.tick(life * 0.6, life);
    assert_eq!(p.0.len(), 2);
    // shooter 1 fires again from elsewhere: the same ping moves and starts over
    p.add(1, Vec3::Z);
    assert_eq!(p.0.len(), 2);
    p.tick(life * 0.5, life);
    assert_eq!(p.0.len(), 1, "shooter 2's ping ran out");
    assert_eq!((p.0[0].shooter, p.0[0].at), (1, Vec3::Z));
    p.tick(life, life);
    assert!(p.0.is_empty());
    // the strength: full, then fading to nothing at the end
    assert_eq!(ping_alpha(0.0, life), 1.0);
    assert!(ping_alpha(life * 0.75, life) < 1.0 && ping_alpha(life * 0.75, life) > 0.0);
    assert_eq!(ping_alpha(life, life), 0.0);
}

/// The slash cuts the right side only: a marker past it rides the cut, one on the left stays.
#[test]
fn the_slash_cuts_the_right_side() {
    let s = Shape::Slash { lean: 0.19 };
    assert!(s.sdf(Vec2::new(0.9, -0.9)) < 0.0, "the top right is in");
    assert!(s.sdf(Vec2::new(0.9, 0.9)) > 0.0, "the bottom right is cut");
    assert!(s.sdf(Vec2::new(-0.9, 0.9)) < 0.0);
    let (n, moved) = s.clamp(Vec2::new(0.9, 0.9), 0.05);
    assert!(moved && s.sdf(n) <= -0.049, "{n:?}");
}

#[test]
fn the_look_data_loads() {
    let d = MinimapData::embedded();
    assert!(d.widget.size_px > 100.0);
    for p in Profile::ALL {
        assert!(d.zoom.get(p) > 10.0, "{p:?}");
    }
    assert!(d.zoom.extraction > d.zoom.tdm, "the big map zooms out");
    assert_eq!(Hex::try_from("#0C1016".to_string()).unwrap(), Hex::rgb(0x0C, 0x10, 0x16));
    assert_eq!(Hex::try_from("#FFFFFF38".to_string()).unwrap().0[3], 0x38);
    assert!(Hex::try_from("#12".to_string()).is_err());
    assert_eq!(String::from(Hex([1, 2, 3, 255])), "#010203");
}
