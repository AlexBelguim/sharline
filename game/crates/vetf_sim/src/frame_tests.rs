use super::*;
use crate::hitbox::{Pose, raycast, zone_boxes};
use crate::movement::Stance;
use crate::zone::Zone;
use glam::Vec3;

fn data() -> GameData {
    GameData::embedded()
}

/// The ids the code knows: a frame naming anything else does not parse (see the next test).
const PASSIVES: [&str; 1] = ["claw"];
const ULTIMATES: [&str; 1] = ["placeholder"];

/// `frames.ron` loads and checks out: STANDARD, REARVIEW, HOVER (hidden until its art exists), WORKFRAME and SCRAP
/// CLAW, every frame's passive and ultimate is one the code has, and the default is STANDARD. REARVIEW wears the R6
/// robot, WORKFRAME the C3, SCRAP CLAW the SC2, the others Rain. The harbour's crew (`bosses.ron`) comes after them,
/// hidden: nobody can pick it.
#[test]
fn the_frames_load_with_known_passives_and_ultimates() {
    let d = data();
    let f = &d.frames;
    let ids: Vec<&str> = f.frames.iter().map(|f| f.id.as_str()).collect();
    assert_eq!(ids[..6], ["standard", "rearview", "hover", "workframe", "android", "scrap_claw"]);
    assert_eq!(ids[6..], ["docker_lasher", "docker_tallyman", "docker_winchman", "stevedore"]);
    assert_eq!(f.default, "standard");
    let offered: Vec<&str> = f.offered_frames().map(|f| f.id.as_str()).collect();
    assert_eq!(
        offered,
        ["standard", "rearview", "workframe", "android", "scrap_claw"],
        "HOVER stays out of the loadout until its art exists"
    );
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
            "android" => "a1",
            "scrap_claw" => "sc2",
            "docker_lasher" => "dk1",
            "docker_tallyman" => "dk2",
            "docker_winchman" => "dk3",
            "stevedore" => "stevedore",
            _ => "rain",
        };
        assert_eq!(frame.model, model, "{}", frame.id);
        assert!(d.hitboxes.body_index(&frame.hitbox).is_some(), "{}: its hitbox profile exists", frame.id);
    }
    let standard = f.get("standard").unwrap();
    assert_eq!((standard.passive_id(), standard.ultimate_id()), ("none", "none"));
    assert_eq!((standard.hp_mult, standard.move_speed_mult, standard.hitbox.as_str()), (1.0, 1.0, "standard"));
    let rear = f.get("rearview").unwrap();
    assert_eq!(rear.passive_id(), "none", "its rear-view mirror is gone (DIRECTION_LOG 42)");
    assert_eq!(rear.skill_note.as_deref(), Some("VISION SKILL: LATER"), "its slot says a vision skill comes later");
    assert_eq!((rear.model.as_str(), rear.name.as_str()), ("r6", "REARVIEW"), "it keeps its model and name");
    assert_eq!(rear.hitbox, "hammerhead", "and its wider head");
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
    let unknown_passive = text.replacen("Claw((", "XRay((", 1);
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
}

/// Whether a scan warns its target is data (DIRECTION_LOG 42): the skill's `warns` for every frame, unless a frame says
/// otherwise (`scan_warns`: a silent scan for a frame built round it later).
#[test]
fn whether_a_scan_warns_is_the_frames_data() {
    let d = data();
    assert!(d.frames.scan.warns, "the skill warns by default");
    for f in &d.frames.frames {
        assert!(d.frames.scan_warns(&f.id), "{} warns", f.id);
    }
    assert!(d.frames.scan_warns(""), "a loadout from before frames: the default frame's");
    let mut quiet = d.frames.clone();
    quiet.frames[1].scan_warns = Some(false);
    assert!(!quiet.scan_warns("rearview") && quiet.scan_warns("standard"), "one frame's scan is silent");
    let mut silent_skill = d.frames.clone();
    silent_skill.scan.warns = false;
    silent_skill.frames[0].scan_warns = Some(true);
    assert!(!silent_skill.scan_warns("rearview") && silent_skill.scan_warns("standard"), "the skill's, unless set");
    let text = include_str!("../../../assets/data/frames.ron").replacen("warns: true", "warns: false", 1);
    let f: FramesFile = ron::from_str(&text).unwrap();
    assert!(!f.scan_warns("standard"), "a silent skill in the file");
    let mut bad = d.frames.clone();
    bad.scan.cone_deg = 0.0;
    assert!(bad.validate(&d.hitboxes).unwrap_err().contains("scan"));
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
    assert_eq!(check_pick(&d.frames, "scrap_claw"), Ok("scrap_claw"), "everyone may pick it until free runs own it");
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

/// REARVIEW has no rear-view mirror any more (DIRECTION_LOG 42: "remove the rearview on that one frame it kinda weird
/// to play with"): no frame has a passive that sees behind, and an old `frames.ron` naming the mirror does not load.
#[test]
fn rearview_has_no_mirror() {
    let d = data();
    for f in &d.frames.frames {
        assert!(f.passive.is_none_or(|p| p.id() != "rear_view"), "{}", f.id);
    }
    assert!(d.frame("rearview").passive.is_none());
    let old = include_str!("../../../assets/data/frames.ron").replacen(
        "passive: None,
            skill_note",
        "passive: Some(RearView((width_px: 256, height_px: 86))),
            skill_note",
        1,
    );
    assert_ne!(old, include_str!("../../../assets/data/frames.ron"), "the test edits REARVIEW's entry");
    assert!(ron::from_str::<FramesFile>(&old).unwrap_err().to_string().contains("RearView"));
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

// ---------------------------------------------------------------------------------------------- SCRAP CLAW

/// SCRAP CLAW (DIRECTION_LOG 30, 34) parses and validates: the SC2 body, 0.9 HP, 10 % faster, the `claw` hitbox (the
/// `claw_guard` one with its guard up), no ultimate, offered, melee only, and the claw passive: a 0.4 s swipe reaching
/// 2 m, crates pried 1.6 times as fast, and its energy on. Bad numbers are refused, and a melee-only frame without a
/// claw, or one whose guard has no guard hitbox.
#[test]
fn scrap_claw_parses_and_validates() {
    let d = data();
    let f = d.frame("scrap_claw");
    assert_eq!((f.id.as_str(), f.name.as_str(), f.model.as_str()), ("scrap_claw", "SCRAP CLAW", "sc2"));
    assert_eq!((f.hp_mult, f.move_speed_mult, f.hitbox.as_str()), (0.9, 1.1, "claw"));
    assert_eq!(f.guard_hitbox.as_deref(), Some("claw_guard"));
    assert!(!f.hidden && f.ultimate.is_none() && !f.description.is_empty());
    assert_eq!((f.passive_id(), f.ultimate_id()), ("claw", "none"));
    assert!(f.melee_only() && !f.one_handed() && f.claw_arm());
    assert!(f.claw_abilities().is_some(), "its energy, burst and guard are on");
    let c = f.claw().expect("the claw passive");
    let s = c.swipe;
    assert!((s.windup_s + s.swipe_s - 0.4).abs() < 1e-5, "about 0.4 s in all");
    assert!(s.windup_s > 0.0 && s.windup_s < s.swipe_s, "a short wind-up (the hiss) first");
    assert!((s.reach_m - 2.0).abs() < 1e-5 && s.arc_deg > 0.0);
    assert!(s.cooldown_s > 0.0 && c.pry_speed_mult > 1.0);
    assert!(d.frame("standard").claw().is_none() && !d.frame("rearview").melee_only());
    // The checks.
    let check = |fr: &FramesFile| fr.validate(&d.hitboxes).and_then(|_| fr.validate_guns(&d.weapons));
    let claw_at = |fr: &FramesFile| fr.frames.iter().position(|x| x.id == "scrap_claw").unwrap();
    assert!(check(&d.frames).is_ok());
    // A one-handed frame's gun must be an offered one-handed gun.
    for gun in ["ar7_mako", "sk9_skink", "nope"] {
        let mut fr = d.frames.clone();
        let i = fr.frames.iter().position(|x| x.id == "workframe").unwrap();
        fr.frames[i].one_handed = Some(OneHandedSpec { gun: gun.into() });
        assert!(check(&fr).unwrap_err().contains(gun), "{gun}: a two-handed, hidden or unknown gun");
    }
    // Melee only needs a claw (its weapon) and not one hand for guns; the guard needs its hitbox with guard boxes.
    let mut fr = d.frames.clone();
    let i = fr.frames.iter().position(|x| x.id == "workframe").unwrap();
    fr.frames[i].melee_only = true;
    assert!(check(&fr).is_err(), "melee only without a claw");
    let mut fr = d.frames.clone();
    let i = claw_at(&fr);
    fr.frames[i].one_handed = Some(OneHandedSpec { gun: "hc50_mastiff".into() });
    assert!(check(&fr).is_err(), "melee only and one-handed");
    for h in [None, Some("claw"), Some("nope")] {
        let mut fr = d.frames.clone();
        let i = claw_at(&fr);
        fr.frames[i].guard_hitbox = h.map(String::from);
        assert!(check(&fr).is_err(), "{h:?}: no guard boxes");
    }
    let bad = |edit: fn(&mut crate::claw::ClawSpec)| {
        let mut fr = d.frames.clone();
        let i = claw_at(&fr);
        if let Some(Passive::Claw(c)) = &mut fr.frames[i].passive {
            edit(c);
        }
        check(&fr).is_err()
    };
    assert!(bad(|c| c.swipe.hit_s = 0.05), "it lands before the sweep");
    assert!(bad(|c| c.swipe.hit_s = 0.5), "or after it");
    assert!(bad(|c| c.swipe.swipe_s = 0.0));
    assert!(bad(|c| c.swipe.reach_m = 0.0));
    assert!(bad(|c| c.swipe.reach_m = 9.0), "no lance");
    assert!(bad(|c| c.swipe.arc_deg = 270.0));
    assert!(bad(|c| c.swipe.damage.head = -1.0));
    assert!(bad(|c| c.swipe.cooldown_s = f32::NAN));
    assert!(bad(|c| c.pry_speed_mult = 0.0));
    // A frame naming an unknown field of the claw does not parse.
    let text = include_str!("../../../assets/data/frames.ron");
    assert!(ron::from_str::<FramesFile>(&text.replacen("pry_speed_mult", "laser_eyes", 1)).is_err());
}

/// SCRAP CLAW carries no guns (DIRECTION_LOG 34): every gun is refused in every slot, the loadout shows its rule, and
/// a variant that fixes the guns (SKYSHOT's Warden, or even a pistol) puts a claw player on the default frame.
#[test]
fn scrap_claw_refuses_every_gun() {
    use crate::weapon::WeaponSlot::{Primary, Primary2, Sidearm};
    let d = data();
    let claw = d.frame("scrap_claw");
    assert!(claw.melee_only());
    for slot in [Primary, Primary2, Sidearm] {
        for w in &d.weapons.weapons {
            assert_eq!(claw.check_gun(slot, w), Err(GunRefusal::MeleeOnly), "{} in {slot:?}", w.id);
            assert!(!claw.holds(w) && !claw.fits(slot, w));
        }
    }
    assert_eq!(claw.gun_rule().as_deref(), Some("SCRAP CLAW carries no guns: the claw is its weapon"));
    let gun = |id: &str| d.weapon(id).unwrap();
    assert_eq!(d.frames.holding("scrap_claw", [gun("vk50_warden")]), "standard");
    assert_eq!(d.frames.holding("scrap_claw", [gun("fp57_wren")]), "standard");
}

/// The one-handed rule (a frame with one hand for guns; none in the data now that SCRAP CLAW is melee only, so a
/// WORKFRAME made one-handed here): every slot takes a one-handed gun (a pistol or a hand cannon, the PRIMARY too) and
/// refuses a two-handed one; the other frames are unchanged (a main gun in the PRIMARY and PRIMARY 2, a sidearm in the
/// SIDEARM). A variant's fixed gun the frame cannot hold falls back to the default frame.
#[test]
fn a_one_handed_frame_takes_one_handed_guns_in_every_slot() {
    use crate::weapon::WeaponSlot::{Primary, Primary2, Sidearm};
    let d = data();
    let gun = |id: &str| d.weapon(id).unwrap();
    let mut frames = d.frames.clone();
    let i = frames.frames.iter().position(|x| x.id == "workframe").unwrap();
    frames.frames[i].one_handed = Some(OneHandedSpec { gun: "hc50_mastiff".into() });
    let one = frames.frames[i].clone();
    let claw = &one;
    let (standard, rear) = (d.frame("standard"), d.frame("rearview"));
    assert!(claw.one_handed() && !standard.one_handed() && !rear.one_handed());
    for slot in [Primary, Primary2, Sidearm] {
        for one in ["hc50_mastiff", "fp57_wren"] {
            assert_eq!(claw.check_gun(slot, gun(one)), Ok(()), "{one} in {slot:?}");
            assert!(claw.holds(gun(one)));
        }
        for two in ["ar7_mako", "vk50_warden", "hx9_hornet", "dm4_heron", "bk12_bison", "gl6_bullfrog"] {
            assert_eq!(claw.check_gun(slot, gun(two)), Err(GunRefusal::TwoHanded), "{two} in {slot:?}");
            assert!(!claw.holds(gun(two)) && !claw.fits(slot, gun(two)));
        }
    }
    for f in [standard, rear] {
        assert_eq!(f.check_gun(Primary, gun("ar7_mako")), Ok(()));
        assert_eq!(f.check_gun(Primary2, gun("vk50_warden")), Ok(()));
        assert_eq!(f.check_gun(Sidearm, gun("fp57_wren")), Ok(()));
        assert_eq!(f.check_gun(Primary, gun("hc50_mastiff")), Err(GunRefusal::WrongSlot), "no pistol as a main gun");
        assert_eq!(f.check_gun(Sidearm, gun("ar7_mako")), Err(GunRefusal::WrongSlot));
        assert!(f.holds(gun("vk50_warden")) && f.gun_rule().is_none());
    }
    assert_eq!(claw.gun_rule().as_deref(), Some("WORKFRAME holds one-handed guns only: pistols and hand cannons"));
    let one_handed: Vec<&str> =
        d.weapons.weapons.iter().filter(|w| w.cls.one_handed()).map(|w| w.id.as_str()).collect();
    assert_eq!(one_handed, ["hc50_mastiff", "fp57_wren"], "no machine pistol in the data yet");
    // A variant's guns win: SKYSHOT's Warden puts a one-handed player on the default frame; a pistol keeps the frame.
    assert_eq!(frames.holding("workframe", [gun("vk50_warden")]), "standard");
    assert_eq!(frames.holding("workframe", [gun("hc50_mastiff"), gun("fp57_wren")]), "workframe");
    assert_eq!(d.frames.holding("rearview", [gun("vk50_warden")]), "rearview");
    assert_eq!(d.frames.holding("", [gun("vk50_warden")]), "", "a loadout from before frames stays as it is");
}

/// Prying crates (the hook the inventory's container search will call): SCRAP CLAW's search takes the base time over
/// its `pry_speed_mult` (1.6: 5 s becomes 3.125 s); every other frame takes the base time.
#[test]
fn the_claw_pries_crates_faster() {
    let d = data();
    let claw = d.frame("scrap_claw");
    let mult = claw.claw().unwrap().pry_speed_mult;
    assert!((search_time_s(5.0, claw) - 5.0 / mult).abs() < 1e-6);
    assert!((search_time_s(5.0, claw) - 3.125).abs() < 1e-4);
    for id in ["standard", "rearview", "workframe", "hover"] {
        assert_eq!(search_time_s(5.0, d.frame(id)), 5.0, "{id}");
    }
    assert_eq!(search_time_s(0.0, claw), 0.0);
}

/// SCRAP CLAW's `claw` hitbox profile (the hitboxes match the shapes): the standard boxes, plus a box for the claw
/// hanging from the left wrist (-x), counted as the arm. The left arm's boxes reach lower (0.5 m) and wider than the
/// standard arm's and cover the claw as sc2.glb hangs it (0.28 m across, from 0.51 m up to the wrist); the head,
/// torso, right arm and legs are the standard ones. A ray at the claw's height hits the arm on SCRAP CLAW and nothing
/// on a standard body; on the right side there is no claw.
#[test]
fn scrap_claws_left_arm_box_covers_the_claw() {
    let d = data();
    let body = d.body_of("scrap_claw");
    assert_eq!(body, 3, "the third profile");
    let plain = Pose::new(Vec3::ZERO, 0.0, Stance::Stand);
    let claw = plain.with_body(body);
    let left_arm =
        |p: &Pose| zone_boxes(&d, p).filter(|b| b.zone == Zone::Arms && b.center.x < 0.0).collect::<Vec<_>>();
    let (ours, theirs) = (left_arm(&claw), left_arm(&plain));
    let bottom = |bs: &[crate::hitbox::ZoneBox]| bs.iter().map(|b| b.center.y - b.half.y).fold(f32::MAX, f32::min);
    let widest = |bs: &[crate::hitbox::ZoneBox]| bs.iter().map(|b| b.half.x.max(b.half.z)).fold(0.0, f32::max);
    assert!((0.45..=0.6).contains(&bottom(&ours)), "down to about 0.55 m: {}", bottom(&ours));
    assert!(bottom(&ours) < bottom(&theirs) && widest(&ours) > widest(&theirs), "bigger than the standard arm");
    assert!(ours.iter().all(|b| b.center.x < -0.1), "the claw is on the left (-x)");
    // The claw as sc2.glb hangs it (render/rain.rs checks every vertex): under the left wrist, from 0.51 m up to the
    // wrist, 0.28 m across, a little ahead of the thigh (within 2 cm, so the boxes can be tuned to the model).
    let (lo, hi) = (Vec3::new(-0.334, 0.512, -0.225), Vec3::new(-0.054, 0.846, 0.023));
    let middle = (lo + hi) * 0.5;
    for i in 0..8 {
        let c = Vec3::new(
            if i & 1 == 0 { lo.x } else { hi.x },
            if i & 2 == 0 { lo.y } else { hi.y },
            if i & 4 == 0 { lo.z } else { hi.z },
        );
        // A hair inside, so a corner on a face counts.
        let p = c + (middle - c) * 1e-3;
        assert!(ours.iter().any(|b| b.contains(p, 0.02)), "the claw's corner {c} is in a left arm box");
    }
    let others =
        |p: &Pose| zone_boxes(&d, p).filter(|b| !(b.zone == Zone::Arms && b.center.x < 0.0)).collect::<Vec<_>>();
    assert_eq!(others(&claw), others(&plain), "the head, torso, right arm and legs are the standard ones");
    // From the front (it faces -z), at the claw's height, beside the thigh.
    let at = |x: f32| Vec3::new(x, 0.65, -10.0);
    assert_eq!(raycast(&d, &claw, at(-0.32), Vec3::Z, 50.0).map(|h| h.0), Some(Zone::Arms));
    assert_eq!(raycast(&d, &plain, at(-0.32), Vec3::Z, 50.0), None, "a standard body has nothing there");
    assert_eq!(raycast(&d, &claw, at(0.32), Vec3::Z, 50.0), None, "the right hand is no claw");
    // Crouched, the claw comes down with the body.
    let low = Pose { stance: Stance::Crouch, ..claw };
    let crouched = bottom(&left_arm(&low));
    assert!(crouched < bottom(&ours) && crouched > 0.0);
}

/// The host's lag-compensated check on SCRAP CLAW: a victim strafes slowly (1 m/s) 15 m away; the shooter saw it 0.1 s
/// before the host's tick and hit the claw low by its left thigh. On the pose rewound to that view the claim is an ARM
/// hit; the same claim on a standard body is refused (the standard arm ends 0.22 m above the point, past the hitbox
/// inflation of 0.15 m + 0.03 m per m/s).
#[test]
fn a_rewound_shot_on_the_claw_is_an_arm_hit() {
    use crate::hitbox::{FiredShot, HitClaim, PoseHistory, Reject, Verdict, validate_claim};
    use crate::movement::collision::CollisionWorld;
    let d = data();
    let hz = d.net.tick_hz as f32;
    let keep = (d.combat.shot_validation.history_s * hz).ceil() as u32;
    let history = |body: u8| {
        let mut h = PoseHistory::default();
        for t in 0..=100 {
            let at = Vec3::new(2.0 - (100 - t) as f32 / hz, 0.0, -15.0);
            h.push(t, Pose::new(at, 0.0, Stance::Stand).with_body(body), keep);
        }
        h
    };
    let (claw, plain) = (history(d.body_of("scrap_claw")), history(0));
    let world = CollisionWorld::default();
    let origin = Vec3::new(0.0, 1.6, 0.0);
    let view_tick = 100.0 - 0.1 * hz;
    let seen = claw.sample(view_tick).unwrap();
    assert!((seen.pos.x - 1.9).abs() < 1e-3, "0.1 m back along its strafe");
    // It faces -z, away from the shooter: the claw's back face, 0.58 m up.
    let point = seen.pos + Vec3::new(-0.25, 0.58, 0.03);
    let dir = (point - origin).normalize();
    assert_eq!(raycast(&d, &seen, origin, dir, 100.0).map(|h| h.0), Some(Zone::Arms), "the client sees an arm hit");
    let mut shot = FiredShot::bullet(1, 100, origin, dir, 0.5, 0);
    shot.aim = dir;
    let claim = HitClaim { origin, dir, view_tick, zone: Zone::Arms, point };
    let verdict = validate_claim(&d, &world, &shot, &claim, &claw, 100, 300.0);
    assert!(matches!(verdict, Verdict::Hit { zone: Zone::Arms, .. }), "{verdict:?}");
    assert_eq!(validate_claim(&d, &world, &shot, &claim, &plain, 100, 300.0), Verdict::Rejected(Reject::Hitbox));
}
