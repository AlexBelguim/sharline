//! The campaign's tests (`design/systems/CAMPAIGN.md` 7.6): the data check on every mission, the objective math, the
//! mission machine, and serialization.

use super::save::*;
use super::*;
use crate::movers::MoverRuns;
use glam::Vec3;

const HZ: f32 = 60.0;

fn data() -> CampaignData {
    CampaignData::embedded()
}

// ---------------------------------------------------------------------------------------------- the data check

#[test]
fn every_mission_passes_the_data_check() {
    let d = data();
    assert!(!d.missions.is_empty());
    check::shapes(&d).unwrap();
    let bad = check::against_game(&d, &crate::GameData::embedded());
    assert!(bad.is_empty(), "{bad:#?}");
    for m in d.missions.values() {
        // (the maps in crates of their own are checked by the game: `campaign::tests`)
        let Some(level) = crate::maps::by_name(&m.map) else { continue };
        let bad = check::on_level(m, &level);
        assert!(bad.is_empty(), "{bad:#?}");
    }
}

#[test]
fn the_data_check_refuses_broken_missions() {
    let d = data();
    let m0 = d.mission("c1_night_shift").unwrap().clone();
    let refused = |edit: &dyn Fn(&mut MissionFile)| {
        let mut m = m0.clone();
        edit(&mut m);
        !check::mission(&d, &m.id.clone(), &m).is_empty()
    };
    assert!(check::mission(&d, &m0.id, &m0).is_empty());
    // an unknown prop, radio line, wave, role, mover script
    assert!(refused(&|m| m.props.retain(|p| p.id != "crane_console")));
    assert!(refused(&|m| m.stages[0].on[0].1.push(Action::Radio("no_such_line".into()))));
    assert!(refused(&|m| m.stages[0].on[0].1.push(Action::Spawn("no_such_wave".into()))));
    assert!(refused(&|m| m.waves.get_mut("wave_1").unwrap().spawns[0].role = "no_such_role".into()));
    assert!(refused(&|m| m.stages[1].on[0].1[0] = Action::StartMover("yard_crane".into(), "no_such_script".into())));
    // a stage with only optional objectives; a need on a later objective; no extract
    assert!(refused(&|m| m.stages[2].objectives.retain(|o| o.optional)));
    assert!(refused(&|m| m.stages[0].objectives[0].needs = vec!["hack".into()]));
    assert!(refused(&|m| m.stages.truncate(3)));
    // a spawn point in plain sight of the drop, a point in a wall
    let level = crate::maps::harbour_yard::harbour_yard();
    let mut m = m0.clone();
    m.spawn_points.insert("bad".into(), vec![(6.5, 18.0, 0.0)]);
    assert!(check::on_level(&m, &level).iter().any(|e| e.contains("can see the drop zone")), "in view of the drop");
    let mut m = m0.clone();
    m.places.insert("in_a_box".into(), (52.5, 35.0, 0.0));
    assert!(!check::on_level(&m, &level).is_empty(), "inside the middle tower");
}

// ---------------------------------------------------------------------------------------------- a harness

/// A squad and the enemies the mission asked for, stepped tick by tick.
struct Sim {
    d: CampaignData,
    run: MissionRun,
    tick: u32,
    squad: Vec<SquadFrame>,
    /// id, feet, alive, wave, tag
    enemies: Vec<(u64, Vec3, bool, String, Option<String>)>,
    next_enemy: u64,
    room: usize,
    open_boxes: Vec<String>,
    pocketed: Vec<String>,
    /// Every enemy's share of its health.
    worn: f32,
    log: Vec<MissionEvent>,
}

fn frame(id: u64, feet: Vec3) -> SquadFrame {
    SquadFrame {
        id,
        feet,
        eye: feet + Vec3::Y * 1.6,
        dir: Vec3::X,
        alive: true,
        hurt: false,
        pressed: false,
        held: false,
        deeds: Deeds::default(),
    }
}

impl Sim {
    fn new(mission: &str, players: usize, diff: Difficulty) -> Self {
        let d = data();
        let m = d.mission(mission).unwrap();
        let drop = m.drop.points(players, 3.0);
        let mut run = MissionRun::new(m, diff, 0);
        run.set_scaling(&d, players);
        let squad = (0..players).map(|i| frame(i as u64 + 1, drop[i])).collect();
        Self {
            d,
            run,
            tick: 0,
            squad,
            enemies: Vec::new(),
            next_enemy: 100,
            room: 6,
            open_boxes: Vec::new(),
            pocketed: Vec::new(),
            worn: 1.0,
            log: Vec::new(),
        }
    }

    fn m(&self) -> &MissionFile {
        self.d.mission(&self.run.state.mission).unwrap()
    }

    fn step(&mut self) -> Vec<MissionEvent> {
        self.tick += 1;
        let alive = self.enemies.iter().filter(|e| e.2).count();
        let frames: Vec<EnemyFrame> = self
            .enemies
            .iter()
            .map(|(id, feet, alive, wave, tag)| EnemyFrame {
                id: *id,
                feet: *feet,
                alive: *alive,
                health: self.worn,
                wave,
                tag: tag.as_deref(),
            })
            .collect();
        let inputs = MissionInputs {
            tick: self.tick,
            hz: HZ,
            squad: &self.squad,
            enemies: &frames,
            open_boxes: &self.open_boxes,
            pocketed: &self.pocketed,
            spawn_room: self.room.saturating_sub(alive),
        };
        let ev = self.run.tick(&self.d, &inputs);
        for e in &ev {
            match e {
                MissionEvent::SpawnEnemy(o) => {
                    self.enemies.push((self.next_enemy, o.at, true, o.wave.clone(), o.tag.clone()));
                    self.next_enemy += 1;
                }
                MissionEvent::DespawnAll => self.enemies.clear(),
                MissionEvent::Despawn(t) => self.enemies.retain(|e| e.3 != *t && e.4.as_deref() != Some(t)),
                _ => {}
            }
        }
        // a press lasts one tick
        for f in &mut self.squad {
            f.pressed = false;
            f.hurt = false;
        }
        self.log.extend(ev.iter().cloned());
        ev
    }

    fn run_s(&mut self, s: f32) {
        for _ in 0..(s * HZ).round() as u32 {
            self.step();
        }
    }

    /// Step until `done` or `s` seconds pass; returns whether it happened.
    fn until(&mut self, s: f32, done: impl Fn(&Sim) -> bool) -> bool {
        for _ in 0..(s * HZ).round() as u32 {
            if done(self) {
                return true;
            }
            self.step();
        }
        done(self)
    }

    fn obj(&self, id: &str) -> ObjWire {
        let (i, _) = self.m().objective_index(id).unwrap();
        self.run.state.objectives[i]
    }

    fn point(&self, id: &str) -> Vec3 {
        bevy(self.m().point(id).unwrap())
    }

    /// Everyone to `feet`.
    fn all_to(&mut self, feet: Vec3) {
        for (k, f) in self.squad.iter_mut().enumerate() {
            f.feet = feet + Vec3::X * 0.4 * k as f32;
            f.eye = f.feet + Vec3::Y * 1.6;
        }
    }

    /// Frame `k` stands before `thing`, looking at it.
    fn face(&mut self, k: usize, thing: Vec3) {
        let f = &mut self.squad[k];
        f.feet = thing + Vec3::new(0.0, 0.0, 1.2);
        f.eye = f.feet + Vec3::Y * 1.6;
        f.dir = ((thing + Vec3::Y) - f.eye).normalize();
    }

    fn kill_all_enemies(&mut self) {
        for e in &mut self.enemies {
            e.2 = false;
        }
    }

    fn won(&self) -> bool {
        self.run.state.phase == MissionPhase::Won
    }
}

// ---------------------------------------------------------------------------------------------- the machine

#[test]
fn the_first_stage_starts_with_its_radio_and_guards_and_needs_come_in_order() {
    let mut s = Sim::new("c1_night_shift", 1, Difficulty::Standard);
    let ev = s.step();
    assert!(ev.contains(&MissionEvent::StageStarted(0)));
    assert!(ev.contains(&MissionEvent::Radio("pell_c1_drop".into())));
    assert_eq!(s.obj("reach").phase, ObjPhase::Active);
    assert_eq!(s.obj("hack").phase, ObjPhase::Hidden, "the hack needs the reach");
    assert_eq!(s.obj("call").phase, ObjPhase::Hidden, "later stages wait");
    // The guards came (3 for one player), at the yard's points.
    assert_eq!(s.enemies.len(), 3);
    // Pressing F at the console before reaching the gatehouse does nothing.
    let console = s.point("crane_console");
    s.squad[0].feet = console + Vec3::new(0.0, 0.0, 30.0);
    s.squad[0].pressed = true;
    s.step();
    assert_eq!(s.obj("hack").phase, ObjPhase::Hidden);
}

#[test]
fn a_hack_is_held_damage_stops_it_and_it_keeps_its_progress() {
    let mut s = Sim::new("c1_night_shift", 1, Difficulty::Standard);
    s.step();
    let console = s.point("crane_console");
    s.face(0, console);
    s.step();
    assert_eq!(s.obj("reach").phase, ObjPhase::Done);
    assert_eq!(s.obj("hack").phase, ObjPhase::Active);
    // Press, then hold for 3 s: half way.
    s.squad[0].pressed = true;
    s.squad[0].held = true;
    s.step();
    for _ in 0..(3.0 * HZ) as u32 {
        s.squad[0].held = true;
        s.step();
    }
    let half = s.obj("hack");
    assert_eq!(half.phase, ObjPhase::InProgress);
    assert_eq!(half.holder, Some(1));
    assert!((half.meter() - 0.5).abs() < 0.03, "{}", half.meter());
    assert!(s.log.contains(&MissionEvent::Radio("spare_c1_hello".into())));
    assert!(s.run.state.flags.contains(&"met_spare_voice".to_string()));
    // A hit: it stops where it got to.
    s.squad[0].hurt = true;
    s.squad[0].held = true;
    s.step();
    let hit = s.obj("hack");
    assert_eq!(hit.phase, ObjPhase::Active);
    assert_eq!(hit.holder, None);
    s.squad[0].held = true;
    s.step();
    assert_eq!(s.obj("hack").phase, ObjPhase::Active, "holding F alone does not restart it: a new press does");
    assert!((s.obj("hack").meter() - half.meter()).abs() < 0.02, "progress kept");
    // Press again and finish: 3 s more.
    s.squad[0].pressed = true;
    for _ in 0..(3.2 * HZ) as u32 {
        s.squad[0].held = true;
        s.step();
    }
    let s2 = s;
    assert_eq!(s2.obj("hack").phase, ObjPhase::Done);
    assert_eq!(s2.run.state.stage, 1, "the console stage is done: the crane stage");
    assert_eq!(s2.obj("call").phase, ObjPhase::Active);
    assert!(s2.log.contains(&MissionEvent::Banner("CONSOLE OPEN".into())));
}

/// Plays the console stage: frame 0 hacks.
fn hack(s: &mut Sim) {
    s.step();
    let console = s.point("crane_console");
    s.face(0, console);
    s.step();
    s.squad[0].pressed = true;
    for _ in 0..(6.2 * HZ) as u32 {
        s.squad[0].held = true;
        s.step();
    }
    assert_eq!(s.run.state.stage, 1);
}

#[test]
fn the_called_crane_moves_only_while_the_ground_under_it_is_held() {
    let mut s = Sim::new("c1_night_shift", 2, Difficulty::Standard);
    hack(&mut s);
    assert!(s.run.state.movers.run("yard_crane").is_none(), "the crane waits until called");
    assert_eq!(s.run.state.movers.cycles_off, vec!["yard_crane".to_string()]);
    let console = s.point("crane_console");
    s.face(0, console);
    s.squad[0].pressed = true;
    s.step();
    assert_eq!(s.obj("call").phase, ObjPhase::Done);
    assert_eq!(s.obj("hold").phase, ObjPhase::Active);
    let run = s.run.state.movers.run("yard_crane").expect("the crane runs").clone();
    assert_eq!(run.script, "middle_shift");
    assert!(s.log.iter().any(|e| matches!(e, MissionEvent::MoverStarted(m, _) if m == "yard_crane")));
    // Nobody under it: it waits (paused), the meter does not move.
    s.run_s(3.0);
    assert!(s.run.state.movers.run("yard_crane").unwrap().paused());
    assert_eq!(s.obj("hold").status, ObjStatus::Losing);
    let m0 = s.obj("hold").meter;
    assert!(m0 <= 1);
    // Under it: it runs.
    let zone = bevy((52.5, 43.0, 0.0));
    s.all_to(zone);
    s.run_s(5.0);
    assert_eq!(s.obj("hold").status, ObjStatus::Holding);
    let m1 = s.obj("hold").meter();
    assert!(m1 > 0.05, "{m1}");
    // An enemy in the zone too: contested, it pauses.
    s.enemies.push((999, zone + Vec3::X, true, "wave_1".into(), None));
    s.run_s(2.0);
    assert_eq!(s.obj("hold").status, ObjStatus::Contested);
    assert!((s.obj("hold").meter() - m1).abs() < 0.02, "the crane froze");
    s.kill_all_enemies();
    // Through to the end: the second wave comes at half way, the stage ends on arrival with a checkpoint.
    let arrived = s.until(120.0, |s| s.run.state.stage == 2);
    assert!(arrived, "the crane arrived: {:?}", s.obj("hold"));
    assert!(s.log.iter().any(|e| matches!(e, MissionEvent::SpawnEnemy(o) if o.wave == "wave_2")));
    assert!(s.log.contains(&MissionEvent::Checkpoint(2)));
    assert_eq!(s.run.state.checkpoint, 2);
}

#[test]
fn a_plain_hold_fills_faster_with_more_frames_freezes_contested_and_falls_when_empty() {
    // A copy of the mission whose hold drives no mover.
    let mut d = data();
    let m = d.missions.get_mut("c1_night_shift").unwrap();
    m.stages[1].objectives[1].kind = ObjectiveKind::Hold {
        zone: Zone { at: (52.5, 43.0, 0.0), r: 6.0, half: None },
        full_s: Some(20.0),
        mover: None,
    };
    let rules = d.objectives.hold;
    let fill = |players: usize| {
        let mut s = Sim::new("c1_night_shift", players, Difficulty::Standard);
        s.d = d.clone();
        hack(&mut s);
        let console = s.point("crane_console");
        s.face(0, console);
        s.squad[0].pressed = true;
        s.step();
        s.all_to(bevy((52.5, 43.0, 0.0)));
        s.run_s(5.0);
        (s.obj("hold").meter(), s)
    };
    let (one, _) = fill(1);
    let (two, mut s) = fill(2);
    assert!((one - 5.0 / 20.0 * rules.rate_by_players[0]).abs() < 0.02, "{one}");
    assert!((two - 5.0 / 20.0 * rules.rate_by_players[1]).abs() < 0.02, "{two}");
    // contested: frozen
    s.enemies.push((999, bevy((52.5, 43.0, 0.0)), true, "wave_1".into(), None));
    s.run_s(2.0);
    assert!((s.obj("hold").meter() - two).abs() < 0.01);
    // empty: it holds for the delay, then falls
    s.enemies.clear();
    s.all_to(bevy((6.0, 30.0, 0.0)));
    s.run_s(rules.decay_delay_s - 0.2);
    assert!((s.obj("hold").meter() - two).abs() < 0.01);
    s.run_s(2.0);
    assert!(s.obj("hold").meter() < two - 0.02);
}

/// Plays the mission to the manifest stage (the crane held to its end, the waves cleared).
fn to_manifest(players: usize) -> Sim {
    let mut s = Sim::new("c1_night_shift", players, Difficulty::Standard);
    hack(&mut s);
    let console = s.point("crane_console");
    s.face(0, console);
    s.squad[0].pressed = true;
    s.step();
    s.all_to(bevy((52.5, 43.0, 0.0)));
    let ok = s.until(120.0, |s| s.run.state.stage == 2);
    assert!(ok);
    // the waves' last spawns come in as room frees: clear them all
    for _ in 0..30 {
        s.kill_all_enemies();
        s.step();
    }
    s.kill_all_enemies();
    assert_eq!(s.run.pending_spawns(), 0);
    s
}

#[test]
fn the_manifest_is_carried_dropped_on_death_reset_and_delivered() {
    let mut s = to_manifest(2);
    let spot = s.point("manifest_spot");
    let w = s.obj("take");
    assert_eq!(w.phase, ObjPhase::Active);
    assert_eq!(w.at.map(Vec3::from_array), Some(spot), "it lies at the box's doors");
    // Frame 2 takes it.
    s.face(1, spot);
    s.squad[1].pressed = true;
    s.step();
    let w = s.obj("take");
    assert_eq!(w.holder, Some(2));
    assert_eq!(w.status, ObjStatus::Carried);
    let m = s.m().clone();
    assert_eq!(s.run.state.carrying(&m, 2), Some(m.objective_index("take").unwrap().0));
    // It walks east and falls on the quay: the manifest drops where it fell.
    let fell = bevy((70.0, 58.0, 0.0));
    s.squad[1].feet = fell;
    s.step();
    s.squad[1].alive = false;
    s.step();
    let w = s.obj("take");
    assert_eq!(w.holder, None);
    assert_eq!(w.status, ObjStatus::Dropped);
    assert_eq!(w.at.map(Vec3::from_array), Some(fell));
    // Nobody takes it: it goes back after reset_s.
    s.run_s(s.d.objectives.carry.reset_s + 0.2);
    assert_eq!(s.obj("take").at.map(Vec3::from_array), Some(spot));
    // Frame 1 takes it to the pad.
    s.face(0, spot);
    s.squad[0].pressed = true;
    s.step();
    assert_eq!(s.obj("take").holder, Some(1));
    let pad = s.point("quay_pad");
    s.squad[0].feet = pad + Vec3::X;
    s.squad[0].eye = s.squad[0].feet + Vec3::Y * 1.6;
    s.step();
    assert_eq!(s.obj("take").phase, ObjPhase::Done);
    assert!(s.log.contains(&MissionEvent::Radio("pell_c1_berth0".into())));
    assert!(s.run.state.intel.contains(&"c1_manifest".to_string()));
    assert_eq!(s.run.state.stage, 3, "the manifest stage is done without the optional papers");
    assert_eq!(s.obj("logs").phase, ObjPhase::Active, "the optional objective neither failed nor blocked");
}

#[test]
fn intel_lying_in_the_world_is_taken_with_f_for_the_squad() {
    let mut s = to_manifest(1);
    let spot = bevy(s.m().intel.iter().find(|i| i.id == "c1_crane_log").unwrap().at);
    s.face(0, spot);
    s.squad[0].pressed = true;
    s.step();
    assert!(s.run.state.intel.contains(&"c1_crane_log".to_string()));
    assert!(s.log.iter().any(|e| matches!(e, MissionEvent::Intel { id, by: Some(1) } if id == "c1_crane_log")));
    assert!((s.obj("logs").meter() - 0.5).abs() < 0.01);
    let spot = bevy(s.m().intel.iter().find(|i| i.id == "c1_bill_of_lading").unwrap().at);
    s.face(0, spot);
    s.squad[0].pressed = true;
    s.step();
    assert_eq!(s.obj("logs").phase, ObjPhase::Done);
}

/// Plays to the extract stage with the squad on the pad.
fn to_extract(players: usize) -> Sim {
    let mut s = to_manifest(players);
    let spot = s.point("manifest_spot");
    s.face(0, spot);
    s.squad[0].pressed = true;
    s.step();
    let pad = s.point("quay_pad");
    s.all_to(pad + Vec3::new(0.0, 0.0, 6.0));
    s.squad[0].feet = pad;
    s.step();
    assert_eq!(s.run.state.stage, 3);
    s
}

#[test]
fn the_beam_pad_warms_only_with_someone_near_then_beams_up_who_stands_on_it() {
    let mut s = to_extract(2);
    assert!(s.log.iter().any(|e| matches!(e, MissionEvent::SpawnEnemy(o) if o.wave == "wave_3")));
    let pad = s.point("quay_pad");
    s.run_s(10.0);
    let w = s.obj("pad");
    assert_eq!(w.status, ObjStatus::Warming);
    assert!((w.meter() - 10.0 / 60.0).abs() < 0.02, "{}", w.meter());
    // Everyone away: it pauses.
    s.all_to(bevy((30.0, 30.0, 0.0)));
    s.run_s(5.0);
    assert_eq!(s.obj("pad").status, ObjStatus::NoOne);
    assert_eq!(s.obj("pad").phase, ObjPhase::Blocked);
    assert!((s.obj("pad").meter() - w.meter()).abs() < 0.01);
    // Back near it (not on it), the third wave down: the foreman comes at 60 %, with his guards.
    s.kill_all_enemies();
    s.all_to(pad + Vec3::new(0.0, 0.0, 8.0));
    assert!(s.until(60.0, |s| s.log.contains(&MissionEvent::Radio("pell_c1_lead".into()))));
    s.step();
    let lead: Vec<_> = s.enemies.iter().filter(|e| e.3 == "lead_wave").collect();
    assert_eq!(lead.len(), 3, "the foreman and two guards, not scaled");
    assert_eq!(lead.iter().filter(|e| e.4.as_deref() == Some("lead")).count(), 1);
    // Ready: nobody beams until they step on.
    assert!(s.until(30.0, |s| s.obj("pad").status == ObjStatus::Ready));
    assert!(s.run.state.beamed.is_empty());
    assert!(s.obj("pad").left_s.is_some());
    // Frame 1 steps on: beamed; frame 2 follows: everyone is out, the mission is won.
    s.squad[0].feet = pad;
    s.step();
    assert!(s.run.state.beamed(1));
    assert!(!s.won());
    s.squad[1].feet = pad + Vec3::X * 0.5;
    s.step();
    assert!(s.won(), "{:?}", s.run.state.phase);
    assert!(s.log.contains(&MissionEvent::Ended(Ending::Won)));
    assert!(s.log.contains(&MissionEvent::Radio("pell_c1_out".into())));
    assert!(s.run.state.end_tick.is_some());
}

#[test]
fn the_window_ends_the_mission_with_whoever_beamed_and_reopens_when_nobody_did() {
    let mut s = to_extract(2);
    let pad = s.point("quay_pad");
    s.all_to(pad + Vec3::new(0.0, 0.0, 8.0));
    assert!(s.until(70.0, |s| s.obj("pad").status == ObjStatus::Ready));
    // Nobody steps on for a whole window: it opens again.
    s.run_s(21.0);
    assert!(!s.won());
    assert_eq!(s.obj("pad").status, ObjStatus::Ready);
    // One steps on; the other stays off: the window's end takes the one who beamed home.
    s.squad[0].feet = pad;
    s.step();
    assert!(s.run.state.beamed(1));
    s.run_s(21.0);
    assert!(s.won());
}

#[test]
fn a_wipe_goes_back_to_the_checkpoint_on_standard_and_fails_the_mission_on_iron() {
    // Standard: frames are unlimited, so a wipe needs nobody able to drop again; force it with Hard's limit at 0.
    let mut d = data();
    d.campaign.difficulty.get_mut(&Difficulty::Hard).unwrap().frames_per_player = Some(1);
    let mut s = to_manifest(1);
    s.d = d;
    s.run.state.difficulty = Difficulty::Hard;
    assert_eq!(s.run.state.checkpoint, 2);
    s.squad[0].alive = false;
    s.step();
    assert!(s.log.contains(&MissionEvent::DespawnAll));
    assert!(s.log.contains(&MissionEvent::Restarted(2)));
    assert_eq!(s.run.state.stage, 2);
    assert_eq!(s.run.state.restarts, 1);
    assert_eq!(s.run.state.phase, MissionPhase::Running);
    assert_eq!(s.obj("hold").phase, ObjPhase::Done, "what came before the checkpoint stays done");
    assert!(s.run.state.movers.run("yard_crane").is_some(), "the crane stays where it got to");
    s.squad[0].alive = true;
    s.step();
    assert_eq!(s.obj("take").phase, ObjPhase::Active, "the stage starts over");

    let mut s = Sim::new("c1_night_shift", 1, Difficulty::Iron);
    s.step();
    s.squad[0].alive = false;
    s.step();
    assert_eq!(s.run.state.phase, MissionPhase::Failed);
    assert!(s.log.contains(&MissionEvent::Ended(Ending::Failed)));
}

#[test]
fn spawns_scale_with_the_squad_and_wait_for_room() {
    let one = Sim::new("c1_night_shift", 1, Difficulty::Standard);
    let mut four = Sim::new("c1_night_shift", 4, Difficulty::Standard);
    assert_eq!(one.d.campaign.scaled_count(3, 1, Difficulty::Standard), 3);
    assert_eq!(one.d.campaign.scaled_count(3, 4, Difficulty::Standard), 8, "3 × (1 + 0.5 × 3) = 7.5, rounded");
    assert_eq!(one.d.campaign.scaled_count(2, 1, Difficulty::Iron), 3);
    // Four players: 8 guards asked for, but room for 6 at once; the rest wait their turn.
    four.room = 6;
    four.step();
    assert_eq!(four.enemies.len(), 6);
    assert_eq!(four.run.pending_spawns(), 2);
    four.enemies[0].2 = false;
    four.enemies[1].2 = false;
    four.step();
    assert_eq!(four.enemies.len(), 8);
    assert_eq!(four.run.pending_spawns(), 0);
    assert_eq!(four.run.killed("yard_frames"), 2);
}

#[test]
fn enemies_go_for_their_objective_and_guards_follow_their_lead() {
    let s = to_manifest(1);
    let m = s.m().clone();
    let home = bevy((98.0, 28.0, 0.0));
    let none = |_: &str| None;
    let squad = |_: u64| None;
    // Guard: home.
    assert_eq!(s.run.state.enemy_goal(&m, &Behaviour::Guard, home, &none, &squad), Some((home, 5.0)));
    // Attack the hold (over): the stage's live objective instead, the manifest where it lies.
    let (at, _) = s.run.state.enemy_goal(&m, &Behaviour::Attack("hold".into()), home, &none, &squad).unwrap();
    assert_eq!(at, s.point("manifest_spot"));
    // Guard a lead: the lead's position.
    let lead = Vec3::new(1.0, 0.0, 2.0);
    let tagged = |t: &str| (t == "lead").then_some(lead);
    assert_eq!(s.run.state.enemy_goal(&m, &Behaviour::GuardTag("lead".into()), home, &tagged, &squad).unwrap().0, lead);
}

#[test]
fn night_shift_plays_end_to_end() {
    let mut s = to_extract(1);
    let pad = s.point("quay_pad");
    s.squad[0].feet = pad + Vec3::new(0.0, 0.0, 6.0);
    assert!(s.until(80.0, |s| s.obj("pad").status == ObjStatus::Ready));
    s.squad[0].feet = pad;
    s.step();
    assert!(s.won());
    let stages: Vec<u8> =
        s.log.iter().filter_map(|e| if let MissionEvent::StageStarted(k) = e { Some(*k) } else { None }).collect();
    assert_eq!(stages, vec![0, 1, 2, 3]);
    // every radio line the mission plays exists
    for e in &s.log {
        if let MissionEvent::Radio(l) = e {
            assert!(s.d.line(l).is_some(), "{l}");
        }
    }
    let t = s.run.state.elapsed_s(s.tick, HZ);
    assert!(t > 60.0 && t < 600.0, "{t}");
}

// ---------------------------------------------------------------------------------------------- serialization

#[test]
fn mission_state_round_trips() {
    let mut s = to_extract(2);
    s.run_s(3.0);
    let state = s.run.state.clone();
    let text = ron::to_string(&state).unwrap();
    assert_eq!(ron::from_str::<MissionState>(&text).unwrap(), state);
    let empty = MissionState::default();
    assert_eq!(ron::from_str::<MissionState>(&ron::to_string(&empty).unwrap()).unwrap(), empty);
    let runs = MoverRuns::default();
    assert!(runs.is_empty());
}

#[test]
fn the_save_records_a_clear_once_and_unlocks_in_order_and_old_saves_load() {
    let d = data();
    let mut save = CampaignSave::default();
    assert!(save.unlocked(&d, "c1_night_shift"), "the first mission is open");
    assert!(!save.unlocked(&d, "no_such_mission"));
    let lost = MissionResult {
        mission: "c1_night_shift".into(),
        won: false,
        difficulty: Difficulty::Standard,
        time_s: 300.0,
        intel: vec!["c1_crane_log".into()],
    };
    assert!(!save.record(&d, &lost));
    assert!(!save.done("c1_night_shift"));
    assert_eq!(save.intel, vec!["c1_crane_log".to_string()], "intel found is kept even on a loss");
    let won = MissionResult { won: true, time_s: 700.0, ..lost.clone() };
    assert!(save.record(&d, &won), "a first clear");
    assert_eq!(save.owed, vec![("comp_556_t2".to_string(), 1)]);
    let faster = MissionResult { won: true, time_s: 650.0, difficulty: Difficulty::Hard, ..lost };
    assert!(!save.record(&d, &faster), "paid once");
    assert_eq!(save.owed.len(), 1);
    let r = save.missions["c1_night_shift"];
    assert_eq!(r.best_s, Some(650.0));
    assert_eq!(r.best_difficulty, Some(Difficulty::Hard));
    // round trip, and a version 1 save with only some fields
    assert_eq!(CampaignSave::parse(&save.to_text()).unwrap(), save);
    let old = CampaignSave::parse("(version: 1, missions: {\"c1_night_shift\": (done: true, first_clear_paid: true)})")
        .unwrap();
    assert!(old.done("c1_night_shift"));
    assert!(CampaignSave::parse("(version: 99)").is_err());
}

#[test]
fn a_drop_zone_spreads_the_squad() {
    let d = data();
    let m = d.mission("c1_night_shift").unwrap();
    let p = m.drop.points(4, 3.0);
    assert_eq!(p.len(), 4);
    for (i, a) in p.iter().enumerate() {
        for b in &p[i + 1..] {
            assert!(a.distance(*b) >= 2.9, "{a} {b}");
        }
    }
}

/// QUEST 2 from the gate to the beam: the SKITTERs come once the player is in the clinic, a HOUND shot before it was
/// watched does not stop the quest, and two more come while the pad warms up.
#[test]
fn still_running_plays_through() {
    for watched in [true, false] {
        let mut s = Sim::new("q2_still_running", 1, Difficulty::Standard);
        let done = |s: &Sim, id: &str| s.obj(id).phase == ObjPhase::Done;
        s.run_s(0.2);
        s.all_to(bevy((52.5, -6.0, 0.0)));
        s.run_s(0.2);
        assert!(done(&s, "gate") && s.enemies.is_empty());
        s.all_to(bevy((149.6, 10.0, 0.0)));
        assert!(s.until(20.0, |s| s.enemies.len() == 5), "{:?}", s.enemies);
        assert!(done(&s, "clinic") && !done(&s, "skitters"));
        s.kill_all_enemies();
        s.run_s(0.2);
        assert!(done(&s, "skitters"));
        assert!(!done(&s, "vial"));
        if watched {
            s.squad[0].deeds = Deeds::FILL_SHIELD;
            s.run_s(0.2);
            s.squad[0].deeds = Deeds::default();
        } else {
            // out of vials: the quest goes on by itself
            s.run_s(46.0);
        }
        assert!(done(&s, "vial"));
        s.run_s(0.2);
        assert_eq!(s.enemies.iter().filter(|e| e.2).count(), 1, "the HOUND on its rounds");
        assert!(!done(&s, "watch"));
        if watched {
            s.squad[0].deeds = Deeds::WATCH;
            s.run_s(0.2);
            s.squad[0].deeds = Deeds::default();
        } else {
            s.kill_all_enemies();
            s.run_s(0.2);
        }
        assert!(done(&s, "watch"));
        let pad = s.point("backreach_pad");
        s.all_to(pad);
        s.run_s(12.0);
        let two = s.enemies.iter().filter(|e| e.2 && e.3 == "two_hounds").count();
        assert_eq!(two, 2);
        assert!(s.until(90.0, |s| s.won()), "{:?}", s.run.state);
    }
}

/// QUEST 3 to its only end: the boss takes the frame once he is worn down, once his time is up, or when the player falls
/// to him sooner. A fall before he comes is an ordinary one, and a fall to him brings no new pod.
#[test]
fn dead_weight_ends_with_the_boss() {
    enum End {
        Worn,
        Time,
        Fell,
    }
    for end in [End::Worn, End::Time, End::Fell] {
        let mut s = Sim::new("q3_dead_weight", 1, Difficulty::Standard);
        let done = |s: &Sim, id: &str| s.obj(id).phase == ObjPhase::Done;
        s.run_s(0.2);
        s.all_to(bevy((52.5, 30.0, 0.0)));
        assert!(s.until(10.0, |s| s.enemies.len() == 2), "{:?}", s.enemies);
        assert!(s.run.may_respawn(&s.d, 1));
        s.kill_all_enemies();
        s.run_s(0.2);
        assert!(done(&s, "dockers") && !done(&s, "chip"));
        s.pocketed = vec!["another_key".into()];
        s.run_s(0.2);
        assert!(!done(&s, "chip"));
        s.pocketed = vec!["link_chip".into()];
        s.run_s(0.2);
        assert!(done(&s, "chip"));
        let (i, _) = s.m().objective_index("tally").unwrap();
        let tally = s.run.state.objective_point(s.m(), i, &|_| None).expect("the tally is marked");
        s.face(0, tally);
        s.squad[0].pressed = true;
        s.run_s(0.2);
        assert!(done(&s, "tally"), "{:?}", s.run.state.objectives);
        let pad = s.point("berth_pad");
        s.all_to(pad);
        assert!(s.until(40.0, |s| s.enemies.iter().any(|e| e.2 && e.4.as_deref() == Some("stevedore"))));
        assert!(!s.won() && !s.run.may_respawn(&s.d, 1));
        let finishing = |s: &Sim| s.log.contains(&MissionEvent::Finish("stevedore".into()));
        s.run_s(5.0);
        assert!(!finishing(&s));
        match end {
            End::Worn => {
                s.worn = 0.6;
                s.run_s(0.2);
                assert!(finishing(&s));
            }
            End::Time => assert!(s.until(90.0, finishing)),
            End::Fell => {}
        }
        s.squad[0].alive = false;
        s.run_s(1.0);
        assert!(!s.won(), "the last words first");
        assert!(s.until(20.0, |s| s.won()), "{:?}", s.run.state);
        assert_eq!(s.run.state.restarts, 0);
    }
}

/// QUEST 1 from the landing to the beam: each deed counts once it is asked for, a box opened early counts too, and the
/// wreck of the machine ends the fight.
#[test]
fn nobody_home_plays_through() {
    let mut s = Sim::new("q1_nobody_home", 1, Difficulty::Standard);
    let done = |s: &Sim, id: &str| s.obj(id).phase == ObjPhase::Done;
    s.step();
    // a jump in the square is not asked for; the cafe's box opened first counts later
    s.squad[0].deeds = Deeds::SLIDE;
    s.open_boxes = vec!["q1_cafe_ammo".into()];
    s.step();
    s.squad[0].deeds = Deeds::default();
    s.open_boxes.clear();
    assert!(!done(&s, "house"));
    s.all_to(bevy((54.2, -86.8, 3.6)));
    s.run_s(0.2);
    assert!(done(&s, "house") && !done(&s, "bag"));
    s.open_boxes = vec!["q1_home_bag".into()];
    s.run_s(0.1);
    s.open_boxes.clear();
    let (i, _) = s.m().objective_index("note").unwrap();
    let note = s.run.state.objective_point(s.m(), i, &|_| None).expect("the note is marked");
    s.face(0, note);
    s.squad[0].pressed = true;
    s.run_s(0.2);
    assert!(done(&s, "bag") && done(&s, "note"), "{:?}", s.run.state.objectives);
    assert!(done(&s, "ammo") && !done(&s, "arm"), "the box was opened before it was asked for");
    for (deed, id) in [(Deeds::ARM, "arm"), (Deeds::SPRINT, "sprint"), (Deeds::SLIDE, "slide"), (Deeds::JET, "jet")] {
        assert!(!done(&s, id), "{id}");
        s.squad[0].deeds = deed;
        s.run_s(0.1);
        assert!(done(&s, id), "{id}");
    }
    s.squad[0].deeds = Deeds::default();
    s.all_to(bevy((11.0, 4.0, 0.0)));
    s.run_s(0.2);
    assert!(done(&s, "yard") && s.enemies.is_empty(), "the machine waits for the mag check");
    s.squad[0].deeds = Deeds::MAG_CHECK;
    s.run_s(0.2);
    assert_eq!(s.enemies.len(), 1);
    assert!(!done(&s, "skitter"));
    s.kill_all_enemies();
    s.run_s(0.2);
    assert!(done(&s, "skitter"));
    let pad = s.point("berth_pad");
    s.all_to(pad);
    assert!(s.until(60.0, |s| s.won()), "{:?}", s.run.state);
}
