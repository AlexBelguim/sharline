use super::body::{self, MachineAt, MachineHistory, MachinePose};
use super::brain::{Act, Machine, Mind, Order};
use super::drops::{SCRAP, drops};
use super::gait::{Gait, two_bone};
use super::mover;
use super::senses::{Frame, Noise, OpenAir, Perception, WorldSight, perceive};
use super::*;
use crate::movement::collision::{Brush, BrushKind, CollisionWorld};
use glam::Vec3;

const DT: f32 = 1.0 / 60.0;

fn file() -> MachinesFile {
    MachinesFile::embedded()
}

fn hound(f: &MachinesFile) -> Machine {
    Machine::new(machine_id(1), Kind::Hound, &f.hound, Vec3::ZERO, 0.0, 7)
}

fn skitter(f: &MachinesFile) -> Machine {
    Machine::new(machine_id(2), Kind::Skitter, &f.skitter, Vec3::ZERO, 0.0, 7)
}

/// A frame standing at `feet` (its middle a metre up).
fn frame(id: u64, feet: Vec3) -> Frame {
    Frame { id, feet, centre: feet + Vec3::Y * 1.0 }
}

fn seen(f: Frame, from: Vec3) -> Perception {
    Perception { seen: Some((f, f.centre.distance(from))), ..Default::default() }
}

fn part(spec: &KindSpec, id: &str) -> usize {
    spec.parts.iter().position(|p| p.id == id).unwrap()
}

fn floor() -> CollisionWorld {
    let mut w = CollisionWorld::default();
    w.push(Brush::cuboid(Vec3::new(-50.0, -1.0, -50.0), Vec3::new(50.0, 0.0, 50.0), BrushKind::Solid));
    w
}

// ---------------------------------------------------------------------------------------------- data, ids

#[test]
fn the_data_parses_and_matches_the_design() {
    let f = file();
    // ENEMIES B3: body 450 / II, head 90 x1.5, legs 120, battery 80 x2, pod 100 / II
    assert_eq!((f.hound.body.hp, f.hound.body.plating), (450.0, 2));
    let p = |id: &str| &f.hound.parts[part(&f.hound, id)];
    assert_eq!((p("head").hp, p("head").mult, p("head").zone), (90.0, 1.5, Zone::Head));
    assert_eq!((p("battery").hp, p("battery").mult), (80.0, 2.0));
    assert_eq!((p("pod").hp, p("pod").plating), (100.0, 2));
    assert_eq!(f.hound.parts.iter().filter(|p| p.effect == PartEffect::Leg).count(), 4);
    assert_eq!(f.hound.anim.legs.len(), 4, "the gait's legs are the leg parts, in order");
    // B4: SKITTER 35 HP, no plating, six legs
    assert_eq!((f.skitter.body.hp, f.skitter.body.plating, f.skitter.anim.legs.len()), (35.0, 0, 6));
    assert!(!f.attack_bots, "DIRECTION_LOG 52: machines attacking bot players was not chosen");
    // the HOUND's left legs are on its left (negative x: a machine's right is +x)
    assert!(p("leg_fl").at.0 < 0.0 && p("leg_fr").at.0 > 0.0);
    assert!(f.hound.anim.legs[0].hip.0 < 0.0 && f.hound.anim.legs[0].hip.2 > 0.0);
    let mut bad = f.clone();
    bad.third_side.groups.push("nope".into());
    assert!(bad.validate().is_err());
}

#[test]
fn machine_ids_are_their_own() {
    let id = machine_id(42);
    assert!(is_machine_id(id));
    assert!(!crate::drill::is_target_id(id), "not a drill target");
    assert!(
        !is_machine_id(0) && !is_machine_id(0xB070_0000_0000_0001) && !is_machine_id(crate::drill::TARGET_ID_TAG | 1)
    );
    assert_ne!(machine_id(1), machine_id(2));
}

// ---------------------------------------------------------------------------------------------- damage

#[test]
fn weak_points_take_more_and_pass_a_share_to_the_body() {
    let f = file();
    let s = &f.hound;
    let mut hp = Hp::full(s);
    let mut broken = 0u16;
    let bat = part(s, "battery");
    let h = body::hit(s, f.core_share, &mut hp, &mut broken, Some(bat), 30.0, |_| 1.0);
    assert_eq!(h.dealt, 60.0, "the battery is x2");
    assert!((h.to_body - 18.0).abs() < 1e-4, "30 % reaches the body");
    assert_eq!(hp.parts[bat], 20.0);
    assert!(h.broke.is_none() && !h.destroyed);
    let h = body::hit(s, f.core_share, &mut hp, &mut broken, Some(bat), 30.0, |_| 1.0);
    assert_eq!(h.broke, Some(bat));
    assert!(broken & (1 << bat) != 0);
    assert!(body::is_broken(s, broken, PartEffect::Overload));
}

#[test]
fn plating_scales_what_gets_through() {
    let f = file();
    let s = &f.hound;
    // a round that does half against tier II, full against tier I (an AP round does more: ammo.ron `pen`)
    let pen = |tier: u8| if tier >= 2 { 0.5 } else { 1.0 };
    let mut hp = Hp::full(s);
    let mut broken = 0;
    let b = body::hit(s, f.core_share, &mut hp, &mut broken, None, 40.0, pen);
    assert_eq!(b.dealt, 20.0, "the body is tier II");
    let leg = part(s, "leg_fl");
    let l = body::hit(s, f.core_share, &mut hp, &mut broken, Some(leg), 40.0, pen);
    assert_eq!(l.dealt, 40.0, "a leg is tier I");
    // the real ammo table: an AP round's pen against tier II beats a standard round's
    let d = crate::GameData::embedded();
    let w = d.weapon("ar7_mako").unwrap();
    let std = d.ammo_for(w, crate::data::AmmoChoice { kind: crate::data::AmmoKind::Standard, tier: 1 }).unwrap();
    assert!(std.pen_for_tier(2) > 0.0);
    assert!(body::bullet_raw(w, &std, 10.0, 1.0) > 0.0);
    assert!(body::bullet_raw(w, &std, 10.0, 0.5) < body::bullet_raw(w, &std, 10.0, 1.0), "walls take their share");
}

#[test]
fn the_body_at_zero_destroys_it() {
    let f = file();
    let s = &f.hound;
    let mut m = hound(&f);
    let mut orders = Vec::new();
    for _ in 0..100 {
        let h = body::hit(s, f.core_share, &mut m.hp, &mut m.broken, None, 50.0, |_| 1.0);
        orders.extend(m.on_hit(&f, h, Some((5, Vec3::Z * 10.0))));
        if !m.alive() {
            break;
        }
    }
    assert_eq!(m.mind, Mind::Destroyed);
    assert!(orders.contains(&Order::Destroyed));
    assert_eq!(m.hp.body, 0.0);
    // ten Mako-sized body hits (B2: "about ten body hits"): 450 at 50 a hit is nine
    let mut hp = Hp::full(s);
    let mut b = 0;
    let n =
        (0..20).take_while(|_| !body::hit(s, f.core_share, &mut hp, &mut b, None, 46.0, |_| 1.0).destroyed).count() + 1;
    assert!((9..=11).contains(&n), "{n} body hits");
}

#[test]
fn a_skitter_flips_on_a_leg_hit_and_pops_on_a_body_hit() {
    let f = file();
    let s = &f.skitter;
    let mut m = skitter(&f);
    let legs = part(s, "legs");
    let h = body::hit(s, f.core_share, &mut m.hp, &mut m.broken, Some(legs), 10.0, |_| 1.0);
    assert!(h.flipped && h.broke.is_none());
    m.on_hit(&f, h, Some((5, Vec3::Z)));
    assert_eq!(m.act, Act::Flipped);
    // it lies still for flip_s, then gets up
    let p = Perception::default();
    for _ in 0..((s.flip_s / DT) as usize + 2) {
        m.think(&f, &p, &[], DT);
        assert_eq!(m.motion.speed, 0.0);
    }
    assert_ne!(m.act, Act::Flipped);
    let h = body::hit(s, f.core_share, &mut m.hp, &mut m.broken, None, 36.0, |_| 1.0);
    assert!(h.destroyed, "one hit");
}

#[test]
fn a_blast_hurts_the_body_and_the_part_it_went_off_by() {
    let f = file();
    let s = &f.hound;
    let mut m = hound(&f);
    let pose = m.pose;
    let bat = part(s, "battery");
    let at = pose.at(local(s.parts[bat].at)) + Vec3::Y * 0.3;
    let h = body::blast(s, f.core_share, &mut m.hp, &mut m.broken, &pose, at, 5.0, 100.0);
    assert!(h.dealt > 0.0 && m.hp.body < s.body.hp);
    assert!(m.hp.parts[bat] < s.parts[bat].hp, "the battery under it was hurt");
    let far = body::blast(s, f.core_share, &mut m.hp, &mut m.broken, &pose, Vec3::new(20.0, 0.0, 0.0), 5.0, 100.0);
    assert_eq!(far.dealt, 0.0);
}

// ---------------------------------------------------------------------------------------------- salvage and scrap

#[test]
fn intact_parts_are_salvage_and_broken_ones_scrap() {
    let f = file();
    let s = &f.hound;
    let clean = drops(s, 0, 1);
    let count = |d: &[super::drops::Drop], item: &str| d.iter().find(|x| x.item == item).map_or(0, |x| x.count);
    assert_eq!(count(&clean, "servo_actuator"), 4);
    assert_eq!(count(&clean, "sensor_bar"), 1);
    assert_eq!(count(&clean, "power_cell"), 1);
    assert!(clean.iter().filter(|d| d.item != SCRAP).all(|d| d.salvage));
    let scrap = count(&clean, SCRAP);
    assert!((s.scrap.0..=s.scrap.1).contains(&scrap));
    // shoot off the head and a leg: no sensor bar, three servos, two more scrap
    let broken = (1 << part(s, "head")) | (1 << part(s, "leg_fl"));
    let messy = drops(s, broken, 1);
    assert_eq!(count(&messy, "sensor_bar"), 0);
    assert_eq!(count(&messy, "servo_actuator"), 3);
    assert_eq!(count(&messy, SCRAP), scrap + 2, "same roll, a scrap per broken part");
    // the same wreck always drops the same
    assert_eq!(drops(s, broken, 9), drops(s, broken, 9));
    // a SKITTER: scrap only, sometimes a spark coil
    let coils = (0..400).filter(|i| count(&drops(&f.skitter, 0, *i), "spark_coil") > 0).count();
    assert!((20..120).contains(&coils), "{coils} coils in 400");
    assert!((0..50).all(|i| drops(&f.skitter, 0, i).iter().all(|d| !d.salvage)));
    assert_eq!(super::drops::describe(&messy[..1]), "SERVO ACTUATOR ×3");
}

// ---------------------------------------------------------------------------------------------- the state machine

#[test]
fn a_noise_makes_it_suspicious_and_sight_fills_the_meter() {
    let f = file();
    let mut m = hound(&f);
    let heard = Perception { heard: Some((Vec3::new(10.0, 0.0, -10.0), 5)), ..Default::default() };
    m.think(&f, &heard, &[], DT);
    assert_eq!(m.mind, Mind::Suspicious);
    assert!(m.meter > 0.0 && m.meter < 1.0, "a noise alone never engages a machine that can see");
    // a frame in view at 20 m: the meter fills in about detect_s_at_20m
    let fr = frame(5, Vec3::new(0.0, 0.0, -20.0));
    let mut ticks = 0;
    let mut orders = Vec::new();
    while m.mind != Mind::Engaged && ticks < 600 {
        orders.extend(m.think(&f, &seen(fr, Vec3::Y * 0.6), &[fr], DT));
        ticks += 1;
    }
    assert_eq!(m.mind, Mind::Engaged);
    assert_eq!(m.target, Some(5));
    let s = ticks as f32 * DT;
    assert!(s < f.hound.senses.detect_s_at_20m * 1.1, "{s} s");
    assert!(orders.iter().any(|o| matches!(o, Order::Call { target: Some(5), .. })), "it calls the net");
}

#[test]
fn nothing_found_and_it_goes_back_to_idle() {
    let f = file();
    let mut m = hound(&f);
    m.think(&f, &Perception { heard: Some((Vec3::new(3.0, 0.0, 0.0), 5)), ..Default::default() }, &[], DT);
    assert_eq!(m.mind, Mind::Suspicious);
    let quiet = Perception::default();
    for _ in 0..((f.hound.sniff_s + 3.0) / DT) as usize {
        m.think(&f, &quiet, &[], DT);
    }
    assert_eq!(m.mind, Mind::Idle);
}

#[test]
fn a_lost_target_is_searched_for_then_given_up() {
    let f = file();
    let mut m = hound(&f);
    let fr = frame(5, Vec3::new(0.0, 0.0, -12.0));
    m.on_hit(&f, PartHit::default(), Some((5, fr.feet)));
    assert_eq!(m.mind, Mind::Engaged, "shot: it turns on the shooter");
    let quiet = Perception::default();
    let mut t = 0.0;
    while m.mind == Mind::Engaged && t < 10.0 {
        m.think(&f, &quiet, &[], DT);
        t += DT;
    }
    assert_eq!(m.mind, Mind::Searching);
    assert!(t >= f.hound.senses.lose_s && t < f.hound.senses.lose_s + 1.5, "{t}");
    assert_eq!(m.interest, Some(fr.feet), "it searches where it last knew");
    // seen again: straight back to engaged
    let mut probe = m.clone();
    probe.think(&f, &seen(fr, Vec3::ZERO), &[fr], DT);
    assert_eq!(probe.mind, Mind::Engaged);
    for _ in 0..((f.hound.search_s + 1.0) / DT) as usize {
        m.think(&f, &quiet, &[], DT);
    }
    assert_eq!(m.mind, Mind::Idle);
    assert_eq!(m.target, None);
}

#[test]
fn an_emp_stuns_then_it_comes_back_searching() {
    let f = file();
    let mut m = hound(&f);
    let fr = frame(5, Vec3::new(0.0, 0.0, -10.0));
    m.on_hit(&f, PartHit::default(), Some((5, fr.feet)));
    m.set_burst_windup_for_test();
    m.stun(3.0);
    assert_eq!((m.mind, m.act, m.meter), (Mind::Stunned, Act::None, 0.0), "meter emptied, attack stopped");
    for _ in 0..((3.0 / DT) as usize - 2) {
        let o = m.think(&f, &seen(fr, Vec3::ZERO), &[fr], DT);
        assert!(o.is_empty(), "nothing while stunned");
        assert_eq!(m.mind, Mind::Stunned);
    }
    for _ in 0..4 {
        m.think(&f, &Perception::default(), &[fr], DT);
    }
    assert_eq!(m.mind, Mind::Searching);
}

#[test]
fn the_net_sends_idle_machines_looking() {
    let f = file();
    let mut m = hound(&f);
    m.hear_call(Some(5), Vec3::new(30.0, 0.0, 0.0));
    assert_eq!(m.mind, Mind::Searching);
    assert_eq!(m.interest, Some(Vec3::new(30.0, 0.0, 0.0)));
    let mut busy = hound(&f);
    busy.on_hit(&f, PartHit::default(), Some((9, Vec3::Z)));
    busy.hear_call(Some(5), Vec3::X);
    assert_eq!((busy.mind, busy.target), (Mind::Engaged, Some(9)), "an engaged machine keeps its own fight");
}

/// Runs an engaged machine facing a frame until `stop` says so (at most `secs`), collecting its orders and the
/// acts it went through.
fn fight(
    f: &MachinesFile,
    m: &mut Machine,
    fr: Frame,
    secs: f32,
    stop: impl Fn(&[Order]) -> bool,
) -> (Vec<Order>, Vec<Act>) {
    m.on_hit(f, PartHit::default(), Some((fr.id, fr.feet)));
    m.pose.yaw = mover::yaw_of(fr.feet - m.pose.pos);
    let (mut orders, mut acts) = (Vec::new(), Vec::new());
    let mut t = 0.0;
    while t < secs && !stop(&orders) {
        let p = seen(fr, m.pose.pos);
        orders.extend(m.think(f, &p, &[fr], DT));
        if acts.last() != Some(&m.act) {
            acts.push(m.act);
        }
        // hold position: this checks the brain, not the mover
        if m.motion.face.is_some() {
            m.pose.yaw = mover::yaw_of(fr.feet - m.pose.pos);
        }
        t += DT;
    }
    (orders, acts)
}

#[test]
fn a_hound_bursts_only_after_its_windup() {
    let f = file();
    let g = f.hound.ranged.unwrap();
    let mut m = hound(&f);
    let fr = frame(5, Vec3::new(0.0, 0.0, -12.0));
    let (orders, acts) =
        fight(&f, &mut m, fr, 4.0, |o| o.iter().filter(|o| matches!(o, Order::Fire { .. })).count() >= 3);
    let fires: Vec<_> = orders
        .iter()
        .filter_map(|o| if let Order::Fire { from, dir, damage } = o { Some((*from, *dir, *damage)) } else { None })
        .collect();
    assert_eq!(fires.len(), g.rounds as usize);
    assert!(acts.windows(2).any(|w| w == [Act::BurstWindup, Act::Burst]), "{acts:?}");
    for (from, dir, dmg) in fires {
        assert_eq!(dmg, 14.0);
        let to = (fr.centre - from).normalize();
        assert!(dir.angle_between(to).to_degrees() <= g.spread_deg + 0.01, "within its spread");
    }
    // the tell: no round before the windup is over
    let mut m = hound(&f);
    let mut t_first = None;
    m.on_hit(&f, PartHit::default(), Some((5, fr.feet)));
    m.pose.yaw = mover::yaw_of(fr.feet);
    let mut started = None;
    for i in 0..240 {
        let o = m.think(&f, &seen(fr, Vec3::ZERO), &[fr], DT);
        if m.act == Act::BurstWindup && started.is_none() {
            started = Some(i);
        }
        if t_first.is_none() && o.iter().any(|o| matches!(o, Order::Fire { .. })) {
            t_first = Some(i);
        }
    }
    let wind = (t_first.unwrap() - started.unwrap()) as f32 * DT;
    assert!(wind >= g.windup_s - DT, "{wind} s of windup");
}

#[test]
fn a_hound_lunges_close_in_after_crouching() {
    let f = file();
    let mut m = hound(&f);
    let fr = frame(5, Vec3::new(0.0, 0.0, -3.0));
    let (orders, acts) = fight(&f, &mut m, fr, 3.0, |o| o.iter().any(|o| matches!(o, Order::Strike { .. })));
    assert!(acts.windows(2).any(|w| w == [Act::MeleeWindup, Act::Melee]), "{acts:?}");
    let strike = orders.iter().find_map(|o| {
        if let Order::Strike { damage, zone, slow_s, .. } = o { Some((*damage, *zone, *slow_s)) } else { None }
    });
    // it reaches the frame only by moving: the lunge carries it (the brain asks for full speed at it)
    if strike.is_none() {
        assert!(m.motion.lunge || acts.contains(&Act::Melee));
    } else {
        assert_eq!(strike, Some((45.0, Zone::Legs, 0.6)));
    }
}

#[test]
fn a_limping_hound_never_lunges_and_a_gunless_one_closes_in() {
    let f = file();
    let s = &f.hound;
    let fr = frame(5, Vec3::new(0.0, 0.0, -3.0));
    let mut m = hound(&f);
    m.broken |= 1 << part(s, "leg_fl");
    let (_, acts) = fight(&f, &mut m, fr, 4.0, |_| false);
    assert!(!acts.contains(&Act::MeleeWindup), "{acts:?}");
    let mut m = hound(&f);
    m.broken |= 1 << part(s, "pod");
    let far = frame(5, Vec3::new(0.0, 0.0, -12.0));
    let (orders, acts) = fight(&f, &mut m, far, 3.0, |_| false);
    assert!(!acts.contains(&Act::BurstWindup) && !orders.iter().any(|o| matches!(o, Order::Fire { .. })));
    assert!(m.motion.speed > 0.0 && m.motion.dir.dot(Vec3::NEG_Z) > 0.5, "it closes in to lunge");
}

#[test]
fn a_broken_battery_overloads_then_bursts() {
    let f = file();
    let s = &f.hound;
    let o = s.overload.unwrap();
    let mut m = hound(&f);
    let bat = part(s, "battery");
    let h = body::hit(s, f.core_share, &mut m.hp, &mut m.broken, Some(bat), 50.0, |_| 1.0);
    m.on_hit(&f, h, Some((5, Vec3::Z)));
    assert_eq!(m.act, Act::Overload);
    m.stun(4.0);
    assert_eq!(m.act, Act::Overload, "an EMP does not stop a fuse that is burning");
    let mut orders = Vec::new();
    let mut t = 0.0;
    while m.alive() && t < 5.0 {
        orders.extend(m.think(&f, &Perception::default(), &[], DT));
        t += DT;
    }
    assert!((t - o.fuse_s).abs() < 0.05, "{t}");
    assert!(
        orders.iter().any(|x| matches!(x, Order::Burst { radius, damage, .. } if *radius == 4.0 && *damage == 60.0))
    );
    assert!(orders.contains(&Order::Destroyed));
}

#[test]
fn a_blind_hound_hears_and_fires_wide_at_noises() {
    let f = file();
    let s = &f.hound;
    let mut m = hound(&f);
    m.broken |= 1 << part(s, "head");
    let fr = frame(5, Vec3::new(0.0, 0.0, -12.0));
    // it sees nothing
    let p = perceive(&f, s, &m.pose, m.look, true, None, &[fr], &[], &OpenAir);
    assert!(p.seen.is_none());
    // gunfire: it engages on hearing alone and fires at the noise
    let noise = Noise { at: fr.feet, reach_m: f.noise.shot_m, from: 5 };
    let mut orders = Vec::new();
    for _ in 0..300 {
        let p = perceive(&f, s, &m.pose, m.look, true, m.target, &[fr], &[noise], &OpenAir);
        orders.extend(m.think(&f, &p, &[fr], DT));
        m.pose.yaw = mover::yaw_of(fr.feet - m.pose.pos);
    }
    assert_eq!(m.mind, Mind::Engaged);
    assert!(orders.iter().any(|o| matches!(o, Order::Fire { .. })));
}

#[test]
fn a_skitter_leaps_latches_and_discharges() {
    let f = file();
    let s = &f.skitter;
    let mut m = skitter(&f);
    let fr = frame(5, Vec3::new(0.0, 0.0, -1.6));
    m.on_hit(&f, PartHit::default(), Some((5, fr.feet)));
    let mut orders = Vec::new();
    let mut acts = vec![];
    for _ in 0..240 {
        orders.extend(m.think(&f, &seen(fr, m.pose.pos), &[fr], DT));
        // the leap's arc (the mover's part), so it lands where the brain aimed
        if let Some(l) = m.motion.leap {
            m.pose.pos = l.at(m.act_t);
        }
        if let Some(p) = m.motion.pin {
            m.pose.pos = p;
        }
        if acts.last() != Some(&m.act) {
            acts.push(m.act);
        }
        if !m.alive() {
            break;
        }
    }
    assert!(acts.starts_with(&[Act::MeleeWindup, Act::Melee, Act::Latched]), "{acts:?}");
    let strike = orders.iter().find_map(|o| {
        if let Order::Strike { victim, damage, regen_pause_s, .. } = o {
            Some((*victim, *damage, *regen_pause_s))
        } else {
            None
        }
    });
    assert_eq!(strike, Some((5, 25.0, 5.0)));
    assert!(orders.contains(&Order::Spent));
    assert!(!m.alive());
    let _ = s;
}

#[test]
fn a_latched_skitter_drops_off_its_dead_frame_and_under_an_emp() {
    let f = file();
    let mut m = skitter(&f);
    m.latch = Some(brain::Latch { victim: 5, zone: Zone::Torso, offset: Vec3::Y });
    m.act = Act::Latched;
    m.mind = Mind::Engaged;
    m.think(&f, &Perception::default(), &[], DT);
    assert_eq!((m.act, m.latch), (Act::Recover, None));
    m.latch = Some(brain::Latch { victim: 5, zone: Zone::Torso, offset: Vec3::Y });
    m.act = Act::Latched;
    m.stun(2.0);
    assert_eq!((m.act, m.latch, m.mind), (Act::None, None, Mind::Stunned));
}

// ---------------------------------------------------------------------------------------------- fair, threat, pack

/// The mover's part, faked on open ground: the body goes where the brain asks and turns to what it faces.
fn carry(m: &mut Machine) {
    if let Some(l) = m.motion.leap {
        m.pose.pos = l.at(m.act_t);
    } else if let Some(p) = m.motion.pin {
        m.pose.pos = p;
    } else {
        m.pose.pos += m.motion.dir * m.motion.speed * DT;
    }
    if let Some(at) = m.motion.face {
        m.pose.yaw = mover::yaw_of(at - m.pose.pos);
    }
}

/// Runs an angry machine against a frame for `secs`: for every order that hurts, the tell it followed and the
/// seconds since that tell began.
fn tell_times(f: &MachinesFile, m: &mut Machine, fr: Frame, secs: f32) -> Vec<(&'static str, Act, f32)> {
    let mut out = Vec::new();
    let mut began: Option<(Act, f32)> = None;
    let mut prev = m.act;
    if matches!(prev, Act::Overload) {
        began = Some((prev, 0.0));
    }
    let mut t = 0.0;
    while t < secs && m.alive() {
        let orders = m.think(f, &seen(fr, m.pose.pos), &[fr], DT);
        t += DT;
        for o in &orders {
            let what = match o {
                Order::Fire { .. } => "a round",
                Order::Strike { .. } => "a strike",
                Order::Burst { .. } => "the battery's burst",
                _ => continue,
            };
            let (tell, at) = began.unwrap_or((Act::None, t));
            out.push((what, tell, t - at));
        }
        if m.act != prev {
            if matches!(m.act, Act::BurstWindup | Act::MeleeWindup | Act::Latched | Act::Overload) {
                began = Some((m.act, t));
            }
            prev = m.act;
        }
        carry(m);
    }
    out
}

#[test]
fn every_attack_follows_its_tell() {
    let f = file();
    let min = f.fair.min_tell_s;
    let mut seen_kinds = std::collections::BTreeSet::new();
    for seed in 0..12u64 {
        for (kind, gap) in
            [(Kind::Hound, 2.5), (Kind::Hound, 9.0), (Kind::Hound, 16.0), (Kind::Skitter, 1.6), (Kind::Skitter, 7.0)]
        {
            let spec = f.kind(kind);
            let mut m = Machine::new(machine_id(1), kind, spec, Vec3::ZERO, 0.0, seed);
            let fr = frame(5, Vec3::new(0.0, 0.0, -gap));
            m.on_hit(&f, PartHit::default(), Some((fr.id, fr.feet)));
            m.pose.yaw = mover::yaw_of(fr.feet);
            for (what, tell, after) in tell_times(&f, &mut m, fr, 12.0) {
                let (want, least) = match (what, kind) {
                    ("a round", _) => (Act::BurstWindup, spec.ranged.unwrap().windup_s),
                    ("a strike", Kind::Hound) => (Act::MeleeWindup, spec.melee.windup_s),
                    ("a strike", Kind::Skitter) => (Act::Latched, spec.melee.recover_s),
                    _ => (Act::Overload, spec.overload.map_or(0.0, |o| o.fuse_s)),
                };
                assert_eq!(tell, want, "{} seed {seed} at {gap} m: {what} followed {tell:?}", spec.name);
                assert!(after >= least - 1e-3 && after >= min - 1e-3, "{}: {what} {after} s after its tell", spec.name);
                seen_kinds.insert((kind as u8, what));
            }
        }
        // the battery, shot out: the whine, then the burst
        let s = &f.hound;
        let mut m = Machine::new(machine_id(1), Kind::Hound, s, Vec3::ZERO, 0.0, seed);
        let h = body::hit(s, f.core_share, &mut m.hp, &mut m.broken, Some(part(s, "battery")), 50.0, |_| 1.0);
        m.on_hit(&f, h, Some((5, Vec3::Z)));
        let got = tell_times(&f, &mut m, frame(5, Vec3::new(0.0, 0.0, -6.0)), 6.0);
        assert!(got.iter().any(|(what, ..)| *what == "the battery's burst"));
        for (what, tell, after) in got {
            assert_eq!((what, tell), ("the battery's burst", Act::Overload));
            assert!(after >= s.overload.unwrap().fuse_s - 1e-3 && after >= min - 1e-3, "{after}");
        }
    }
    // every kind of attack was seen at least once, or this test checks nothing
    for want in [(Kind::Hound as u8, "a round"), (Kind::Hound as u8, "a strike"), (Kind::Skitter as u8, "a strike")] {
        assert!(seen_kinds.contains(&want), "never saw {want:?}: {seen_kinds:?}");
    }
}

#[test]
fn a_tell_shorter_than_the_fair_minimum_is_refused() {
    let f = file();
    assert!(f.validate().is_ok());
    for k in Kind::ALL {
        assert!(!f.tells(k).is_empty());
        assert!(f.tells(k).iter().all(|(_, s)| *s >= f.fair.min_tell_s), "{:?}", f.tells(k));
    }
    let mut quick = f.clone();
    quick.hound.melee.windup_s = f.fair.min_tell_s * 0.5;
    assert!(quick.validate().is_err_and(|e| e.contains("fair.min_tell_s")));
    let mut quick = f.clone();
    quick.skitter.melee.recover_s = 0.05;
    assert!(quick.validate().is_err());
    let mut pod = f.clone();
    let mut g = pod.hound.ranged.unwrap();
    g.windup_s = 0.0;
    pod.hound.ranged = Some(g);
    assert!(pod.validate().is_err());
    let mut strict = f.clone();
    strict.fair.min_tell_s = 10.0;
    assert!(strict.validate().is_err());
}

#[test]
fn it_turns_on_the_larger_threat_but_not_for_one_hit() {
    let f = file();
    let mut m = hound(&f);
    let (a, b) = (frame(5, Vec3::new(0.0, 0.0, -14.0)), frame(6, Vec3::new(10.0, 0.0, -10.0)));
    for _ in 0..3 {
        m.on_hit(&f, PartHit::default(), Some((a.id, a.feet)));
    }
    assert_eq!(m.target, Some(5));
    m.on_hit(&f, PartHit::default(), Some((b.id, b.feet)));
    assert_eq!(m.target, Some(5), "one hit from another does not turn it");
    // how many hits turn it: its grudge against b reaches a's times the margin, plus one hit
    let need = (3.0 * f.threat.switch_margin + 1.0).ceil() as usize;
    for _ in 1..need {
        m.on_hit(&f, PartHit::default(), Some((b.id, b.feet)));
    }
    assert_eq!(m.target, Some(6), "after {need} hits it does");
    assert_eq!(m.interest, Some(b.feet));
    // in the middle of an attack it does not turn: that tell was for someone else
    let mut m = hound(&f);
    m.on_hit(&f, PartHit::default(), Some((a.id, a.feet)));
    m.set_burst_windup_for_test();
    for _ in 0..12 {
        m.on_hit(&f, PartHit::default(), Some((b.id, b.feet)));
    }
    assert_eq!(m.target, Some(5));
}

#[test]
fn grudges_fade_and_a_much_nearer_frame_takes_over() {
    let f = file();
    let mut m = hound(&f);
    let far = frame(5, Vec3::new(0.0, 0.0, -20.0));
    let near = frame(6, Vec3::new(0.0, 0.0, -20.0 * f.threat.closer_frac * 0.5));
    m.on_hit(&f, PartHit::default(), Some((far.id, far.feet)));
    // It holds a grudge against its target: seeing someone nearer changes nothing yet.
    m.think(&f, &seen(near, m.pose.pos), &[far, near], DT);
    assert_eq!(m.target, Some(5));
    // The grudge fades (threat.decay_per_s); then the nearer frame is the threat.
    let fade_s = f.threat.hit / f.threat.decay_per_s.max(1e-3) + 0.5;
    let mut t = 0.0;
    while t < fade_s {
        m.think(&f, &seen(far, m.pose.pos), &[far, near], DT);
        m.act = Act::None;
        t += DT;
    }
    assert!(m.grudges.is_empty(), "{:?}", m.grudges);
    assert_eq!(m.target, Some(5));
    m.think(&f, &seen(near, m.pose.pos), &[far, near], DT);
    assert_eq!(m.target, Some(6));
}

#[test]
fn a_pack_lunges_one_at_a_time_and_circles_both_ways() {
    let f = file();
    let fr = frame(5, Vec3::new(0.0, 0.0, -3.0));
    let mut waits = hound(&f);
    waits.pack_busy = true;
    let (_, acts) = fight(&f, &mut waits, fr, 3.0, |_| false);
    assert!(!acts.contains(&Act::MeleeWindup), "a packmate is lunging: {acts:?}");
    let mut goes = hound(&f);
    let (_, acts) = fight(&f, &mut goes, fr, 3.0, |_| false);
    assert!(acts.contains(&Act::MeleeWindup), "{acts:?}");
    // packmates start their circles opposite ways
    let (mut a, mut b) = (hound(&f), hound(&f));
    b.pack = a.pack + 1;
    for m in [&mut a, &mut b] {
        m.on_hit(&f, PartHit::default(), Some((5, fr.feet)));
    }
    assert_eq!(a.strafe, -b.strafe);
}

#[test]
fn a_patrolling_hound_stands_a_while_at_the_end_of_a_leg() {
    let f = file();
    let (lo, hi) = f.hound.patrol_pause_s;
    assert!(hi > 0.0, "the HOUND pauses on patrol");
    let mut m = hound(&f);
    let (mut still, mut longest, mut walked) = (0.0f32, 0.0f32, 0.0f32);
    let mut t = 0.0;
    while t < 120.0 {
        m.think(&f, &Perception::default(), &[], DT);
        if m.motion.speed <= 0.0 {
            still += DT;
            longest = longest.max(still);
        } else {
            still = 0.0;
            walked += m.motion.speed * DT;
        }
        carry(&mut m);
        t += DT;
    }
    assert_eq!(m.mind, Mind::Idle);
    assert!(longest >= lo - 0.1 && longest <= hi + 0.1, "longest stand {longest} s of ({lo}, {hi})");
    assert!(walked > 40.0, "it still patrols: {walked} m in two minutes");
    assert!(m.pose.pos.distance(m.home) <= f.hound.patrol_m + 2.0, "near its post");
}

// ---------------------------------------------------------------------------------------------- senses

#[test]
fn sight_needs_the_cone_the_range_and_a_clear_line() {
    let f = file();
    let s = &f.hound;
    let pose = MachinePose::new(Vec3::ZERO, 0.0);
    let ahead = frame(5, Vec3::new(0.0, 0.0, -20.0));
    let behind = frame(6, Vec3::new(0.0, 0.0, 20.0));
    let far = frame(7, Vec3::new(0.0, 0.0, -60.0));
    let p = perceive(&f, s, &pose, pose.forward(), false, None, &[behind, far, ahead], &[], &OpenAir);
    assert_eq!(p.seen.map(|s| s.0.id), Some(5));
    // a SKITTER's 180 degrees sees to its side but not behind
    let side = frame(8, Vec3::new(10.0, 0.0, -0.5));
    let p = perceive(&f, &f.skitter, &pose, pose.forward(), false, None, &[side, behind], &[], &OpenAir);
    assert_eq!(p.seen.map(|s| s.0.id), Some(8));
    // a wall between
    let mut w = CollisionWorld::default();
    w.push(Brush::cuboid(Vec3::new(-5.0, -1.0, -11.0), Vec3::new(5.0, 5.0, -10.0), BrushKind::Solid));
    let p = perceive(&f, s, &pose, pose.forward(), false, None, &[ahead], &[], &WorldSight(&w));
    assert!(p.seen.is_none());
    // its own target is kept over a nearer frame
    let near = frame(9, Vec3::new(0.0, 0.0, -5.0));
    let p = perceive(&f, s, &pose, pose.forward(), false, Some(5), &[near, ahead], &[], &OpenAir);
    assert_eq!(p.seen.map(|s| s.0.id), Some(5));
    // hearing: a HOUND hears x1.3 further; walking makes no noise at all (nothing is sent)
    let shot = Noise { at: Vec3::new(0.0, 0.0, 70.0), reach_m: 60.0, from: 6 };
    assert!(perceive(&f, s, &pose, pose.forward(), false, None, &[], &[shot], &OpenAir).heard.is_some());
    assert!(perceive(&f, &f.skitter, &pose, pose.forward(), false, None, &[], &[shot], &OpenAir).heard.is_none());
    // touch
    let close = frame(10, Vec3::new(0.0, 0.0, 1.5));
    assert_eq!(
        perceive(&f, s, &pose, pose.forward(), true, None, &[close], &[], &OpenAir).touched.map(|f| f.id),
        Some(10)
    );
}

// ---------------------------------------------------------------------------------------------- hit boxes

#[test]
fn a_shot_from_the_front_meets_the_head_and_points_find_their_part() {
    let f = file();
    let s = &f.hound;
    let pose = MachinePose::new(Vec3::new(0.0, 0.0, -10.0), 0.0);
    // from in front of it (it faces -z: we stand further along -z and shoot back along +z) at head height
    let head_y = s.parts[part(s, "head")].at.1;
    let (p, zone, _) = body::raycast(s, &pose, 0, Vec3::new(0.0, head_y, -20.0), Vec3::Z, 50.0).unwrap();
    assert_eq!((p, zone), (Some(part(s, "head")), Zone::Head));
    // the head shot off: the same ray meets what is behind it
    let (p, ..) = body::raycast(s, &pose, 1 << part(s, "head"), Vec3::new(0.0, head_y, -20.0), Vec3::Z, 50.0).unwrap();
    assert_ne!(p, Some(part(s, "head")));
    // a point on the front right leg is that leg, not another
    let fr_leg = part(s, "leg_fr");
    let at = pose.at(local(s.parts[fr_leg].at));
    assert_eq!(body::part_at(s, &pose, 0, Zone::Legs, at, 0.05), Some(Some(fr_leg)));
    assert_eq!(body::part_at(s, &pose, 0, Zone::Head, at, 0.05), None);
    // turned round, the boxes turn with it: its right (+x when it faces -z) faces -x when it faces +z
    let back = MachinePose::new(pose.pos, std::f32::consts::PI);
    assert!(back.at(local(s.parts[fr_leg].at)).x < pose.pos.x);
}

#[test]
fn claims_are_checked_against_the_machines_history() {
    let d = crate::GameData::embedded();
    let f = file();
    let s = &f.hound;
    let hz = d.net.tick_hz;
    let mut h = MachineHistory::default();
    // it trots along +x at 6 m/s, 15 m north
    for t in 0..=100u32 {
        let x = -10.0 + t as f32 * 6.0 / hz as f32;
        h.push(t, MachinePose::new(Vec3::new(x, 0.0, -15.0), 0.0), 40);
    }
    assert!(h.entries.len() <= 41);
    let at = MachineAt { spec: s, history: &h, broken: 0 };
    // shot at tick 90's pose, claimed at 100
    let pose = h.sample(90.0).unwrap();
    let centre = pose.at(local(s.body.at));
    let origin = Vec3::new(0.0, 1.6, 0.0);
    let dir = (centre - origin).normalize();
    let (_, zone, t) = body::raycast(s, &pose, 0, origin, dir, 100.0).unwrap();
    let point = origin + dir * t;
    let shot = crate::hitbox::FiredShot::bullet(1, 100, origin, dir, 0.5, 0);
    let claim = crate::hitbox::HitClaim { origin, dir, view_tick: 90.0, zone, point };
    let v = crate::hitbox::validate_claim(&d, &CollisionWorld::default(), &shot, &claim, &at, 100, 200.0);
    assert!(matches!(v, crate::hitbox::Verdict::Hit { .. }), "{v:?}");
    // the same point claimed as seen at tick 40 (it was 5 m away then) is refused
    let stale = crate::hitbox::HitClaim { view_tick: 40.0, ..claim };
    let v = crate::hitbox::validate_claim(&d, &CollisionWorld::default(), &shot, &stale, &at, 100, 200.0);
    assert!(matches!(v, crate::hitbox::Verdict::Rejected(_)), "{v:?}");
}

// ---------------------------------------------------------------------------------------------- the mover

#[test]
fn it_walks_to_its_goal_and_stands_on_the_floor() {
    let f = file();
    let w = floor();
    let mut m = hound(&f);
    m.pose.pos = Vec3::new(0.0, 0.3, 0.0);
    for _ in 0..240 {
        m.motion = mover::Motion { dir: Vec3::NEG_Z, speed: 3.0, ..Default::default() };
        mover::step(&mut m, &f.hound, &w, DT);
    }
    assert!(m.pose.pos.z < -8.0, "{}", m.pose.pos);
    assert!(m.pose.pos.y.abs() < 0.05 && !m.airborne, "on the floor: {}", m.pose.pos);
    assert!(m.pose.forward().dot(Vec3::NEG_Z) > 0.99, "it turned to where it goes");
}

#[test]
fn it_steps_up_low_things_and_goes_round_walls() {
    let f = file();
    let mut w = floor();
    // a 0.3 m step ahead, then a wall 6 m ahead with a way round its east end
    w.push(Brush::cuboid(Vec3::new(-5.0, 0.0, -4.0), Vec3::new(5.0, 0.3, -2.0), BrushKind::Solid));
    w.push(Brush::cuboid(Vec3::new(-8.0, 0.0, -7.0), Vec3::new(2.0, 3.0, -6.5), BrushKind::Solid));
    let mut m = hound(&f);
    for _ in 0..90 {
        m.motion = mover::Motion { dir: Vec3::NEG_Z, speed: 3.0, ..Default::default() };
        mover::step(&mut m, &f.hound, &w, DT);
    }
    assert!(m.pose.pos.z < -2.0 && (m.pose.pos.y - 0.3).abs() < 0.06, "up the step: {}", m.pose.pos);
    let goal = Vec3::new(0.0, 0.0, -12.0);
    for _ in 0..600 {
        let to = Vec3::new(goal.x - m.pose.pos.x, 0.0, goal.z - m.pose.pos.z).normalize_or_zero();
        m.motion = mover::Motion { dir: to, speed: 3.0, ..Default::default() };
        mover::step(&mut m, &f.hound, &w, DT);
    }
    assert!(m.pose.pos.distance(goal) < 2.5, "round the wall: {}", m.pose.pos);
    // never inside the wall
    let half = Vec3::new(f.hound.moves.half.0, f.hound.moves.half.1, f.hound.moves.half.2);
    assert!(w.box_free(m.pose.pos + Vec3::Y * (half.y + 0.05), half));
}

#[test]
fn a_leap_follows_its_arc() {
    let l = mover::Leap { from: Vec3::ZERO, to: Vec3::new(0.0, 0.0, -3.0), time_s: 0.3, apex: 0.5 };
    assert_eq!(l.at(0.0), Vec3::ZERO);
    assert!((l.at(0.15).y - 0.5).abs() < 1e-4);
    assert!(l.at(0.3).distance(l.to) < 1e-4 && l.at(1.0).distance(l.to) < 1e-4);
}

#[test]
fn machines_do_not_stand_in_each_other() {
    let f = file();
    let mut a = hound(&f);
    let mut b = hound(&f);
    b.pose.pos = Vec3::new(0.1, 0.0, 0.0);
    mover::separate(&mut [&mut a, &mut b], |_| 0.35);
    assert!(a.pose.pos.distance(b.pose.pos) >= 0.69);
}

// ---------------------------------------------------------------------------------------------- the gait

#[test]
fn two_bone_ik_keeps_the_bones_their_length() {
    let hip = Vec3::new(0.0, 0.5, 0.0);
    for foot in [Vec3::new(0.1, 0.0, 0.1), Vec3::new(0.0, 0.2, -0.2), Vec3::new(0.3, -0.5, 0.0)] {
        let (knee, reached) = two_bone(hip, foot, 0.27, 0.27, Vec3::NEG_Z);
        assert!((knee.distance(hip) - 0.27).abs() < 1e-3, "{foot}");
        assert!((knee.distance(reached) - 0.27).abs() < 1e-3, "{foot}");
        if foot.distance(hip) < 0.53 {
            assert!(reached.distance(foot) < 1e-3, "a foot in reach is reached");
        }
    }
    // bent the way it is told
    let (knee, _) = two_bone(hip, Vec3::new(0.0, 0.1, 0.0), 0.27, 0.27, Vec3::NEG_Z);
    assert!(knee.z < 0.0);
}

#[test]
fn planted_feet_stay_put_and_every_foot_steps_when_trotting() {
    let f = file();
    let a = &f.hound.anim;
    let flat = |_: Vec3| 0.0;
    let mut pose = MachinePose::new(Vec3::ZERO, 0.0);
    let mut g = Gait::new(&pose, a, &flat);
    let vel = Vec3::new(0.0, 0.0, -3.0);
    let mut stepped = vec![false; a.legs.len()];
    let mut was = g.feet.clone();
    for _ in 0..120 {
        pose.pos += vel * DT;
        g.step(a, &pose, vel, DT, &flat);
        for (i, (now, before)) in g.feet.iter().zip(&was).enumerate() {
            if !now.swing && !before.swing {
                assert!(now.at.distance(before.at) < 1e-5, "a planted foot slid");
            }
            if now.swing {
                stepped[i] = true;
                assert!(now.at.y >= -1e-4 && now.at.y <= a.lift_m + 1e-3);
            }
        }
        // a trot: diagonal pairs swing together
        assert_eq!(g.feet[0].swing, g.feet[3].swing);
        assert_eq!(g.feet[1].swing, g.feet[2].swing);
        was = g.feet.clone();
    }
    assert!(stepped.iter().all(|s| *s));
    // the feet kept up with the body
    for (l, foot) in a.legs.iter().zip(&g.feet) {
        let h = super::gait::hip(&pose, l, 0.0);
        assert!(Vec3::new(foot.at.x - h.x, 0.0, foot.at.z - h.z).length() < a.stride_m * 1.2);
    }
    // standing still, it settles and stops stepping
    for _ in 0..120 {
        g.step(a, &pose, Vec3::ZERO, DT, &flat);
    }
    assert!(g.feet.iter().all(|f| !f.swing));
    // on a slope the body pitches nose-up when its front feet stand higher
    let slope = |p: Vec3| -p.z * 0.3;
    let g = Gait::new(&pose, a, &slope);
    let (_, pitch) = g.body_lift(a, &pose, false);
    assert!(pitch > 0.1, "{pitch}");
}

// ---------------------------------------------------------------------------------------------- wire

#[test]
fn status_reads_from_the_machine() {
    let f = file();
    let mut m = hound(&f);
    m.broken = 0b101;
    m.mind = Mind::Engaged;
    let s = m.status(77);
    assert_eq!((s.mind, s.act_tick, s.broken, s.latch), (Mind::Engaged, 77, 0b101, None));
}

impl Machine {
    fn set_burst_windup_for_test(&mut self) {
        self.act = Act::BurstWindup;
    }
}
