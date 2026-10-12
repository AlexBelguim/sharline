use super::*;
use crate::hitbox::{Pose, raycast, zone_boxes};
use crate::movement::Stance;
use crate::zone::Zone;
use glam::Vec3;

fn data() -> GameData {
    GameData::embedded()
}

/// The ids the code knows: a frame naming anything else does not parse (see the next test).
const PASSIVES: [&str; 1] = ["rear_view"];
const ULTIMATES: [&str; 1] = ["placeholder"];

/// `frames.ron` loads and checks out: STANDARD, REARVIEW, HOVER (hidden until its art exists) and WORKFRAME, every
/// frame's passive and ultimate is one the code has, and the default is STANDARD. REARVIEW wears the R6 robot,
/// WORKFRAME the C3, the others Rain.
#[test]
fn the_frames_load_with_known_passives_and_ultimates() {
    let d = data();
    let f = &d.frames;
    let ids: Vec<&str> = f.frames.iter().map(|f| f.id.as_str()).collect();
    assert_eq!(ids, ["standard", "rearview", "hover", "workframe"]);
    assert_eq!(f.default, "standard");
    let offered: Vec<&str> = f.offered_frames().map(|f| f.id.as_str()).collect();
    assert_eq!(offered, ["standard", "rearview", "workframe"], "HOVER stays out of the loadout until its art exists");
    for frame in &f.frames {
        if let Some(p) = &frame.passive {
            assert!(PASSIVES.contains(&p.id()), "{}: {}", frame.id, p.id());
        }
        if let Some(u) = &frame.ultimate {
            assert!(ULTIMATES.contains(&u.kind.id()), "{}: {}", frame.id, u.kind.id());
        }
        let model = match frame.id.as_str() {
            "rearview" => "r6",
            "workframe" => "c3",
            _ => "rain",
        };
        assert_eq!(frame.model, model, "{}", frame.id);
        assert!(d.hitboxes.body_index(&frame.hitbox).is_some(), "{}: its hitbox profile exists", frame.id);
    }
    let standard = f.get("standard").unwrap();
    assert_eq!((standard.passive_id(), standard.ultimate_id()), ("none", "none"));
    assert_eq!((standard.hp_mult, standard.move_speed_mult, standard.hitbox.as_str()), (1.0, 1.0, "standard"));
    let rear = f.get("rearview").unwrap();
    assert_eq!(rear.passive_id(), "rear_view");
    assert_eq!(rear.hitbox, "hammerhead", "the mirror's trade-off: a wider head");
    assert!(rear.rear_view().is_some());
    assert!(rear.ultimate.is_some_and(|u| u.kind == UltimateKind::Placeholder && !u.kind.has_effect()));
    let hover = f.get("hover").unwrap();
    assert!(hover.hidden && hover.ultimate.is_none() && hover.hp_mult < 1.0 && hover.hitbox == "compact");
    // WORKFRAME: STANDARD's numbers, no passive or ultimate yet.
    let work = f.get("workframe").unwrap();
    assert!(!work.hidden && work.passive.is_none() && work.ultimate.is_none() && !work.description.is_empty());
    assert_eq!((work.hp_mult, work.move_speed_mult, work.hitbox.as_str()), (1.0, 1.0, "standard"));
    assert_eq!(work.name, "WORKFRAME");
}

/// A frame with a passive or ultimate the code does not have fails to load, naming it; and the checks the type cannot
/// make are made: one id per frame, a default players may pick, hitbox profiles that exist, numbers in range.
#[test]
fn a_frame_naming_an_unknown_passive_ultimate_or_profile_is_refused() {
    let text = include_str!("../../../assets/data/frames.ron");
    let parse = |t: &str| ron::from_str::<FramesFile>(t);
    assert!(parse(text).is_ok());
    let unknown_passive = text.replacen("RearView((", "XRay((", 1);
    let err = parse(&unknown_passive).unwrap_err().to_string();
    assert!(err.contains("XRay"), "{err}");
    let unknown_ult = text.replacen("kind: Placeholder", "kind: Airstrike", 1);
    assert!(parse(&unknown_ult).unwrap_err().to_string().contains("Airstrike"));
    let d = data();
    let check = |f: &FramesFile| f.validate(&d.hitboxes);
    assert!(check(&d.frames).is_ok());
    let mut f = d.frames.clone();
    f.frames[2].hitbox = "tiny".into();
    assert!(check(&f).unwrap_err().contains("tiny"));
    let mut f = d.frames.clone();
    f.frames[1].id = "standard".into();
    assert!(check(&f).is_err(), "two frames with one id");
    let mut f = d.frames.clone();
    f.default = "hover".into();
    assert!(check(&f).unwrap_err().contains("hidden"), "the default must be one players can pick");
    let mut f = d.frames.clone();
    f.default = "nobody".into();
    assert!(check(&f).is_err());
    let mut f = d.frames.clone();
    f.frames[0].hp_mult = 0.0;
    assert!(check(&f).is_err());
    let mut f = d.frames.clone();
    if let Some(u) = &mut f.frames[1].ultimate {
        u.charge.full = 0.0;
    }
    assert!(check(&f).is_err(), "an ultimate that is never full");
    let mut f = d.frames.clone();
    if let Some(Passive::RearView(r)) = &mut f.frames[1].passive {
        r.hz = 0.0;
    }
    assert!(check(&f).is_err(), "a mirror that never redraws");
}

/// HP modifier: every zone's max HP is `zone_hp` times the frame's hp_mult (HOVER 0.8); STANDARD and REARVIEW keep it.
/// An empty or unknown frame is the default's.
#[test]
fn a_frames_hp_multiplies_every_zone() {
    let d = data();
    let base = d.armor.zone_hp;
    assert_eq!(d.frame_zone_hp("standard"), base);
    assert_eq!(d.frame_zone_hp("rearview"), base);
    let hover = d.frame_zone_hp("hover");
    for z in Zone::ALL {
        assert!((hover[z] - base[z] * 0.8).abs() < 1e-4, "{z:?}: {} of {}", hover[z], base[z]);
    }
    assert_eq!(d.frame_zone_hp(""), base, "a loadout from before frames");
    assert_eq!(d.frame_zone_hp("nope"), base);
    // The damage model takes it from there: a fresh body on the frame dies at its own torso HP.
    let mut hp = crate::combat::Health::new(hover);
    let spill = &d.weapons.spill_to_torso;
    assert!(!hp.apply(Zone::Torso, hover.torso - 1.0, spill).died);
    assert!(hp.apply(Zone::Torso, 1.0, spill).died, "HOVER dies at 80 % of the torso's HP");
    assert!(base.torso - 1.0 > hover.torso, "where a standard body still stands");
}

/// The host's check of a pick: empty (a loadout from before frames) is the default, an offered frame is taken, a hidden
/// one (HOVER) or an unknown one is refused.
#[test]
fn the_host_takes_offered_frames_only() {
    let d = data();
    assert_eq!(check_pick(&d.frames, ""), Ok("standard"));
    assert_eq!(check_pick(&d.frames, "standard"), Ok("standard"));
    assert_eq!(check_pick(&d.frames, "rearview"), Ok("rearview"));
    assert_eq!(check_pick(&d.frames, "hover"), Err(FrameRefusal::Hidden));
    assert_eq!(check_pick(&d.frames, "x-ray"), Err(FrameRefusal::Unknown));
    let mut shown = d.frames.clone();
    shown.frames[2].hidden = false;
    assert_eq!(check_pick(&shown, "hover"), Ok("hover"), "once its art exists");
    assert_eq!(d.frames.offered_or_default("hover"), "standard");
    assert_eq!(d.frames.offered_or_default("rearview"), "rearview");
}

/// The ultimate's charge: time alive in a live match, damage dealt and kills fill it, up to full; it does not charge
/// while running or in the lobby; firing needs it full and spends it; a death ends a running one and empties it unless
/// the frame keeps it.
#[test]
fn ultimate_charge_maths() {
    let c =
        ChargeSpec { full: 100.0, per_s: 0.5, per_damage: 0.2, per_kill: 15.0, duration_s: 4.0, keep_on_death: true };
    let dt = 1.0 / 60.0;
    let mut s = AbilityState::default();
    for _ in 0..600 {
        s.tick(&c, true, true, dt);
    }
    assert!((s.charge - 5.0).abs() < 1e-3, "10 s alive: 5 points, got {}", s.charge);
    s.tick(&c, false, true, 10.0);
    s.tick(&c, true, false, 10.0);
    assert!((s.charge - 5.0).abs() < 1e-3, "nothing while dead or outside a live match");
    s.dealt(&c, 150.0);
    assert!((s.charge - 35.0).abs() < 1e-3, "150 damage: 30 points");
    s.killed(&c, 2);
    assert!((s.charge - 65.0).abs() < 1e-3, "two kills: 30 points");
    assert!((s.frac(&c) - 0.65).abs() < 1e-5);
    let before = s;
    assert!(!s.ready(&c) && !s.fire(&c), "not full: X does nothing");
    assert_eq!(s, before, "a refused fire spends nothing");
    s.dealt(&c, 1000.0);
    assert_eq!(s.charge, 100.0, "never past full");
    assert!(s.ready(&c));
    s.dealt(&c, f32::NAN);
    assert_eq!(s.charge, 100.0, "a bad number adds nothing");
    assert!(s.fire(&c));
    assert_eq!((s.charge, s.active_s, s.fired), (0.0, 4.0, 1));
    assert!(s.running() && !s.ready(&c));
    s.dealt(&c, 500.0);
    s.killed(&c, 1);
    s.tick(&c, true, true, 1.0);
    assert_eq!(s.charge, 0.0, "no charge while it runs");
    assert!((s.active_s - 3.0).abs() < 1e-5);
    s.tick(&c, true, true, 5.0);
    assert!(!s.running(), "it runs out");
    s.killed(&c, 2);
    s.died(&c);
    assert_eq!(s.charge, 30.0, "kept through a death");
    let lose = ChargeSpec { keep_on_death: false, ..c };
    s.died(&lose);
    assert_eq!(s.charge, 0.0, "or lost");
    // REARVIEW's placeholder in frames.ron fills from empty in 200 s alive, 500 damage or 7 kills.
    let d = data();
    let ult = d.frame("rearview").ultimate.unwrap().charge;
    assert_eq!((ult.full / ult.per_s, ult.full / ult.per_damage), (200.0, 500.0));
    assert_eq!((ult.full / ult.per_kill).ceil(), 7.0);
}

/// REARVIEW's mirror: shown at the hip, alive, switched on and with nothing over the match; hidden while aiming down
/// sights (from just past `hide_ads` of the blend), when dead, switched off or covered by a screen.
#[test]
fn the_rear_view_mirror_hides_while_aiming() {
    let d = data();
    let r = *d.frame("rearview").rear_view().unwrap();
    let hip = MirrorView { setting_on: true, alive: true, ads: 0.0, covered: false };
    assert!(r.shown(hip));
    assert!(r.shown(MirrorView { ads: r.hide_ads, ..hip }), "the first moment of raising the gun");
    assert!(!r.shown(MirrorView { ads: r.hide_ads + 0.01, ..hip }), "aiming down sights hides it");
    assert!(!r.shown(MirrorView { ads: 1.0, ..hip }));
    assert!(!r.shown(MirrorView { setting_on: false, ..hip }), "Settings can turn it off");
    assert!(!r.shown(MirrorView { alive: false, ..hip }));
    assert!(!r.shown(MirrorView { covered: true, ..hip }));
    assert!(d.frame("standard").rear_view().is_none(), "only REARVIEW has one");
    // A 3:1 picture at 80 degrees across is about 31 degrees tall; it redraws 12 times a second.
    assert!((r.vfov_deg() - 31.3).abs() < 0.5, "{}", r.vfov_deg());
    assert!((r.interval_s() - 1.0 / r.hz).abs() < 1e-6);
    // Cheap (playtest 2026-10-12, "too many fps"): a small picture, a low rate, no shadow cascades, a texture LOD bias.
    assert!(r.mirror && r.width_px <= 256 && r.height_px <= 96, "a small picture");
    assert!((10.0..=15.0).contains(&r.hz), "{}", r.hz);
    assert!(!r.shadows && r.mip_bias > 0.0);
    let mut bad = d.frames.clone();
    if let Some(Passive::RearView(r)) = &mut bad.frames[1].passive {
        r.mip_bias = -1.0;
    }
    assert!(bad.validate(&d.hitboxes).is_err(), "a negative mip bias");
}

/// HOVER's compact hitbox profile: every box scaled about the feet (narrower, lower), so a ray through the standard
/// body's head passes over HOVER's; the standard body is untouched.
#[test]
fn a_compact_body_has_smaller_hitboxes() {
    let d = data();
    let (standard, compact) = (d.body_of("standard"), d.body_of("hover"));
    assert_eq!((standard, compact, d.body_of("rearview"), d.body_of("")), (0, 1, 2, 0));
    let at = Vec3::new(0.0, 0.0, -10.0);
    let big = Pose::new(at, 0.0, Stance::Stand);
    let small = big.with_body(compact);
    let head = |p: &Pose| zone_boxes(&d, p).find(|b| b.zone == Zone::Head).unwrap();
    let (h0, h1) = (head(&big), head(&small));
    assert!((h1.center.y - h0.center.y * 0.85).abs() < 1e-4 && (h1.half.x - h0.half.x * 0.9).abs() < 1e-4);
    assert_eq!(zone_boxes(&d, &big).count(), zone_boxes(&d, &small).count());
    let eye = Vec3::new(0.0, h0.center.y + h0.half.y * 0.5, 0.0);
    assert_eq!(raycast(&d, &big, eye, Vec3::NEG_Z, 50.0).map(|h| h.0), Some(Zone::Head));
    assert_eq!(raycast(&d, &small, eye, Vec3::NEG_Z, 50.0), None, "over the smaller head");
    let chest = Vec3::new(0.0, 1.0, 0.0);
    assert_eq!(raycast(&d, &small, chest, Vec3::NEG_Z, 50.0).map(|h| h.0), Some(Zone::Torso));
    // A thrown knife's zone follows the body too.
    let y = h1.center.y + 0.01;
    assert_eq!(crate::hitbox::zone_at_height_on(&d, compact, Stance::Stand, y), Zone::Head);
    assert_eq!(crate::hitbox::zone_at_height(&d, Stance::Stand, y), Zone::Torso, "the standard head starts higher");
}

/// REARVIEW's `hammerhead` profile (the user's trade-off for its mirror): the standard body with the head widened to
/// R6's 0.44 m hammerhead bar. A ray through the bar's outer end hits REARVIEW's head and passes a standard body; below
/// the bar and everywhere else it is the standard body; crouched, the bar comes down with it.
#[test]
fn rearview_pays_for_its_mirror_with_a_wider_head() {
    let d = data();
    let wide = d.body_of("rearview");
    let at = Vec3::new(0.0, 0.0, -10.0);
    let plain = Pose::new(at, 0.0, Stance::Stand);
    let r6 = plain.with_body(wide);
    let boxes = |p: &Pose, z: Zone| zone_boxes(&d, p).filter(|b| b.zone == z).collect::<Vec<_>>();
    let heads = boxes(&r6, Zone::Head);
    let half_x = heads.iter().map(|b| b.half.x).fold(0.0, f32::max);
    assert!((0.21..=0.23).contains(&half_x), "the bar's half width: {half_x}");
    let top = heads.iter().map(|b| b.center.y + b.half.y).fold(f32::MIN, f32::max);
    let bottom = |hs: &[crate::hitbox::ZoneBox]| hs.iter().map(|b| b.center.y - b.half.y).fold(f32::MAX, f32::min);
    assert!((top - 1.70).abs() < 0.01, "up to the bar's top: {top}");
    assert!((bottom(&heads) - bottom(&boxes(&plain, Zone::Head))).abs() < 1e-4, "the head starts where it did");
    for z in [Zone::Torso, Zone::Arms, Zone::Legs] {
        assert_eq!(boxes(&r6, z), boxes(&plain, z), "{z:?} as the standard body's");
    }
    // The bar's end, 0.19 m out at the bar's height: REARVIEW's head; nothing of a standard body.
    let eye = Vec3::new(0.19, 1.64, 0.0);
    assert_eq!(raycast(&d, &r6, eye, Vec3::NEG_Z, 50.0).map(|h| h.0), Some(Zone::Head));
    assert_eq!(raycast(&d, &plain, eye, Vec3::NEG_Z, 50.0), None);
    // Past the bar's end: nothing either.
    assert_eq!(raycast(&d, &r6, Vec3::new(0.26, 1.64, 0.0), Vec3::NEG_Z, 50.0), None);
    // Crouched, the bar comes down with the body: the standing bar height passes over it.
    let low = Pose { stance: Stance::Crouch, ..r6 };
    assert_eq!(raycast(&d, &low, eye, Vec3::NEG_Z, 50.0), None);
    // A thrown knife's zone: the head starts at the same height.
    assert_eq!(crate::hitbox::zone_at_height_on(&d, wide, Stance::Stand, 1.42), Zone::Head);
    assert_eq!(crate::hitbox::zone_at_height_on(&d, wide, Stance::Stand, 1.39), Zone::Torso);
}

/// The host's lag-compensated check on REARVIEW's profile. A REARVIEW strafes at 6 m/s 20 m away; the shooter saw it
/// 0.1 s before the host's tick. On the pose rewound to that view, the client's ray through the hammerhead's end is a
/// head hit (on a standard body it would be a miss, so no claim); the host takes that head claim. Its inflated check
/// (0.15 m + 0.03 m per m/s) follows the profile too: a head claim 0.5 m out is taken on REARVIEW's wide head and
/// refused on a standard head, and one past REARVIEW's inflated bar is refused.
#[test]
fn a_rewound_shot_on_the_hammerheads_end_is_a_head_hit() {
    use crate::hitbox::{FiredShot, HitClaim, PoseHistory, Reject, Verdict, validate_claim};
    use crate::movement::collision::CollisionWorld;
    let d = data();
    let hz = d.net.tick_hz as f32;
    let keep = (d.combat.shot_validation.history_s * hz).ceil() as u32;
    let history = |body: u8| {
        let mut h = PoseHistory::default();
        for t in 0..=100 {
            let at = Vec3::new(5.0 - (100 - t) as f32 * 6.0 / hz, 0.0, -20.0);
            h.push(t, Pose::new(at, 0.0, Stance::Stand).with_body(body), keep);
        }
        h
    };
    let (rear, plain) = (history(d.body_of("rearview")), history(0));
    let world = CollisionWorld::default();
    let origin = Vec3::new(0.0, 1.6, 0.0);
    let view_tick = 100.0 - 0.1 * hz;
    let claim = |point: Vec3| {
        let dir = (point - origin).normalize();
        let mut shot = FiredShot::bullet(1, 100, origin, dir, 0.5, 0);
        shot.aim = dir;
        (shot, HitClaim { origin, dir, view_tick, zone: Zone::Head, point })
    };
    // Where the shooter saw it: x = 4.4 (0.6 m back along its strafe).
    let seen = rear.sample(view_tick).unwrap();
    assert!((seen.pos.x - 4.4).abs() < 1e-3);
    let end = seen.pos + Vec3::new(0.19, 1.64, 0.0);
    let dir = (end - origin).normalize();
    assert_eq!(raycast(&d, &seen, origin, dir, 100.0).map(|h| h.0), Some(Zone::Head), "the client sees a head hit");
    let standard_seen = plain.sample(view_tick).unwrap();
    assert_eq!(raycast(&d, &standard_seen, origin, dir, 100.0), None, "on a standard body: a miss");
    let (shot, c) = claim(end);
    assert!(matches!(validate_claim(&d, &world, &shot, &c, &rear, 100, 300.0), Verdict::Hit { zone: Zone::Head, .. }));
    let (shot, c) = claim(seen.pos + Vec3::new(0.5, 1.64, 0.0));
    assert!(matches!(validate_claim(&d, &world, &shot, &c, &rear, 100, 300.0), Verdict::Hit { zone: Zone::Head, .. }));
    assert_eq!(validate_claim(&d, &world, &shot, &c, &plain, 100, 300.0), Verdict::Rejected(Reject::Hitbox));
    let (shot, c) = claim(seen.pos + Vec3::new(0.62, 1.64, 0.0));
    assert_eq!(validate_claim(&d, &world, &shot, &c, &rear, 100, 300.0), Verdict::Rejected(Reject::Hitbox));
}

/// A frame's move_speed_mult scales every gait through the movement modifiers (the owner predicts it with the
/// replicated loadout, so both ends move alike); STANDARD's 1.0 changes nothing.
#[test]
fn a_frames_move_speed_scales_the_movement_modifiers() {
    use crate::data::Mode;
    use crate::items::ItemState;
    use crate::player::{Loadout, Wounds, move_modifiers};
    use crate::weapon::WeaponState;
    let mut d = data();
    d.frames.frames[1].move_speed_mult = 0.9;
    let l = Loadout::default_for(&d, Mode::Tdm);
    let (ws, items, wounds) = (WeaponState::new(&d, &l.weapon), ItemState::for_loadout(&l), Wounds::default());
    let base = move_modifiers(&d, &l, &ws, &items, &wounds).speed_mult;
    assert_eq!(l.frame, "", "a new loadout wears the default frame");
    assert_eq!(move_modifiers(&d, &l.clone().with_frame("standard"), &ws, &items, &wounds).speed_mult, base);
    let slow = move_modifiers(&d, &l.clone().with_frame("rearview"), &ws, &items, &wounds).speed_mult;
    assert!((slow - base * 0.9).abs() < 1e-6, "{slow} vs {base}");
    assert_eq!(l.clone().with_frame("hover").body(&d), 1, "and the loadout carries the frame's hitbox profile");
}

/// The host's tracker charges by what changed in the life's totals each tick (damage and kills once each), starts each
/// life's totals over, handles the death edge, starts a new frame empty, fires only when full, and publishes a coarse
/// copy (whole points; exactly full when ready).
#[test]
fn the_host_tracker_charges_from_the_lifes_totals() {
    let d = data();
    let rear = d.frame("rearview");
    let c = rear.ultimate.unwrap().charge;
    let mut t = UltimateTracker::default();
    let alive = |life, dealt, kills| LifeTotals { life, dealt, kills, alive: true };
    t.step(rear, alive(0, 0.0, 0), true, 0.0);
    t.step(rear, alive(0, 50.0, 0), true, 0.0);
    t.step(rear, alive(0, 50.0, 0), true, 0.0);
    assert!((t.state.charge - 50.0 * c.per_damage).abs() < 1e-4, "50 damage counted once: {}", t.state.charge);
    t.step(rear, alive(0, 50.0, 1), true, 0.0);
    t.step(rear, alive(0, 50.0, 1), true, 0.0);
    let after_kill = 50.0 * c.per_damage + c.per_kill;
    assert!((t.state.charge - after_kill).abs() < 1e-4, "one kill counted once");
    t.step(rear, alive(0, 80.0, 1), false, 0.0);
    assert!((t.state.charge - after_kill).abs() < 1e-4, "nothing outside a live match");
    // Death (keep_on_death: true) and a new life whose totals start over: its first 10 damage counts.
    t.step(rear, LifeTotals { alive: false, ..alive(0, 80.0, 1) }, true, 0.0);
    assert!((t.state.charge - after_kill).abs() < 1e-4, "REARVIEW keeps its charge through a death");
    t.step(rear, alive(1, 10.0, 0), true, 0.0);
    assert!((t.state.charge - after_kill - 10.0 * c.per_damage).abs() < 1e-4);
    assert_eq!(t.published(rear).charge, t.state.charge.floor(), "whole points on the wire");
    assert_eq!(t.fire(rear), None, "not full");
    t.step(rear, alive(1, 10.0, 7), true, 0.0);
    assert_eq!(t.state.charge, c.full);
    assert_eq!(t.published(rear).charge, c.full, "ready reads as exactly full");
    assert_eq!(t.fire(rear), Some(UltimateKind::Placeholder));
    assert_eq!((t.state.charge, t.state.fired), (0.0, 1));
    assert_eq!(t.fire(rear), None, "spent");
    // Time alive in a live match: 2 s at 60 Hz.
    for _ in 0..120 {
        t.step(rear, alive(1, 10.0, 7), true, 1.0 / 60.0);
    }
    assert!((t.state.charge - 2.0 * c.per_s).abs() < 1e-3);
    // Another frame starts empty; one without an ultimate stays empty.
    t.step(d.frame("standard"), alive(1, 500.0, 9), true, 1.0);
    assert_eq!(t.state, AbilityState::default());
    t.step(rear, alive(1, 500.0, 9), true, 0.0);
    assert_eq!(t.state.charge, 0.0, "back on REARVIEW: empty, and the old totals are not counted again");
    assert_eq!(t.fire(d.frame("standard")), None);
}
