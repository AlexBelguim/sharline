//! The duel harness (ENEMIES A16, AI_TECH 8.4): a bot with the Mako against a scripted target in an open box arena,
//! with the real gun (`WeaponState::step`: fire rate, spread, recoil) and the real hitboxes. It measures what the skill
//! numbers produce (ENEMIES A5 "Targets for tuning"): the time to the first shot after a target appears in the bot's
//! focus, body hits per round fired against a still target at 20 m and an A-D strafing one at 7 m, and the share of
//! hits on the head at 15 m.
//!
//! The quick test runs a few duels per case and checks the orderings; the full table is `#[ignore]`d:
//!
//! ```text
//! node F:/git/host-agent/tools/with-slot.mjs --cpu --label "bot duel harness" -- cargo test -p vetf_sim --release -- --ignored duel --nocapture
//! ```

use super::{BotSkill, Gait};
use crate::GameData;
use crate::ai::Body;
use crate::bot::{BotBrain, BotSees, BotTuning, BotWorld};
use crate::hitbox::{Pose, raycast};
use crate::input::Buttons;
use crate::movement::{MoveState, Stance};
use crate::player::{Wounds, weapon_env};
use crate::rng::SplitMix;
use crate::weapon::{WeaponAction, WeaponLoadout, WeaponState, shot_direction, shot_seed};
use crate::zone::Zone;
use glam::Vec3;

/// How the target moves.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Script {
    /// Standing still.
    Still,
    /// A-D strafing across the bot's view at `speed` m/s, changing side every 0.3-0.6 s.
    Strafe { speed: f32 },
}

/// A target that walks into the focus: a slow strafe (walking pace), so its gait reads as moving.
pub const WALK_IN: Script = Script::Strafe { speed: 2.6 };

/// One duel's result.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Duel {
    /// Seconds from the start (the target in the bot's focus) to its first shot.
    pub first_shot_s: Option<f32>,
    pub shots: u32,
    pub hits: u32,
    pub head_hits: u32,
}

/// A bot of `skill` with the default Mako against a target `dist` m north, for `secs` seconds; the bot looks straight
/// at it from the start (it is in the focus). The target never dies and never shoots back.
pub fn duel(d: &GameData, t: &BotTuning, skill: BotSkill, dist: f32, script: Script, secs: f32, seed: u64) -> Duel {
    let dt = d.tick_dt();
    let eye = Vec3::new(0.0, 1.6, 0.0);
    let loadout = WeaponLoadout::default_for(d);
    let mut w = WeaponState::new(d, &loadout);
    w.action = WeaponAction::Ready;
    let env = weapon_env(d, &MoveState::spawn(Vec3::ZERO, 0.0), &Wounds::default());
    let mut brain = BotBrain::new(0.0, 0.0, seed);
    let mut rng = SplitMix::from_parts(&[seed, 0xD0E1]);
    let mut x = 0.0f32;
    let mut side = 1.0f32;
    let mut flip = 0.3 + 0.3 * rng.next_f32();
    let mut out = Duel::default();
    let mut shot_pending = None;
    let steps = (secs / dt) as u32;
    for i in 0..steps {
        let vel = match script {
            Script::Still => Vec3::ZERO,
            Script::Strafe { speed } => {
                flip -= dt;
                if flip <= 0.0 {
                    side = -side;
                    flip = 0.3 + 0.3 * rng.next_f32();
                }
                Vec3::X * side * speed
            }
        };
        x += vel.x * dt;
        let feet = Vec3::new(x, 0.0, -dist);
        // Facing the bot (south, yaw PI).
        let pose = Pose::new(feet, std::f32::consts::PI, Stance::Stand);
        let mut body = Body::of_pose(d, 7, &pose, vel, if vel == Vec3::ZERO { Gait::Still } else { Gait::Moving });
        body.firing = false;
        let enemies = [body];
        if let Some(shot) = shot_pending.take() {
            brain.on_shot(t, skill, &shot);
        }
        let s = BotSees {
            eye,
            moving: false,
            enemies: &enemies,
            noises: &[],
            hit: None,
            blind: false,
            engage_m: 60.0,
            capacity: loadout.mag_capacity,
        };
        let mut sight = |_: Vec3, _: Vec3| true;
        let pierce = |_: Vec3, _: Vec3| false;
        let mut bw = BotWorld { sight: &mut sight, pierce: &pierce };
        let input = brain.think(t, skill, &s, &mut bw, &w, None, false, dt);
        // Endless rounds: the duel measures aim, not reloads.
        let loaded = w.loaded as usize;
        w.rounds[loaded] = loadout.mag_capacity;
        let ev = w.step(d, &loadout, &input, &env);
        if let Some(shot) = ev.shot {
            out.shots += 1;
            if out.first_shot_s.is_none() {
                out.first_shot_s = Some(i as f32 * dt);
            }
            let (ay, ap) = shot.aim(input.yaw, input.pitch);
            let dir = shot_direction(ay, ap, shot.spread_deg, shot_seed(1, shot.seq));
            if let Some((zone, _)) = raycast(d, &pose, eye, dir, 200.0) {
                out.hits += 1;
                if zone == Zone::Head {
                    out.head_hits += 1;
                }
            }
            shot_pending = Some(shot);
        }
        debug_assert!(!input.buttons.held(Buttons::RELOAD) || w.mag() == 0 || brain.target.is_none());
    }
    out
}

/// The averages of `n` seeded duels: (mean first shot s, hits per round, head share of hits).
pub fn table_cell(
    d: &GameData,
    t: &BotTuning,
    skill: BotSkill,
    dist: f32,
    script: Script,
    secs: f32,
    n: u32,
) -> (f32, f32, f32) {
    let (mut first, mut firsts, mut shots, mut hits, mut heads) = (0.0, 0u32, 0u32, 0u32, 0u32);
    for seed in 0..n as u64 {
        let r = duel(d, t, skill, dist, script, secs, 1000 + seed);
        if let Some(f) = r.first_shot_s {
            first += f;
            firsts += 1;
        }
        shots += r.shots;
        hits += r.hits;
        heads += r.head_hits;
    }
    (
        if firsts > 0 { first / firsts as f32 } else { f32::NAN },
        hits as f32 / shots.max(1) as f32,
        heads as f32 / hits.max(1) as f32,
    )
}

/// The skill levels come out in order: higher skills shoot sooner, hit more, and put more on the head; a strafing
/// target is hit less than a still one. A few duels per case (the full table is [`duel_table`]).
#[test]
fn duel_skills_come_out_in_order() {
    let d = GameData::embedded();
    let t = BotTuning::embedded();
    let n = 12;
    let cells: Vec<_> = BotSkill::ALL
        .iter()
        .map(|k| {
            let first = table_cell(&d, &t, *k, 20.0, WALK_IN, 3.0, n).0;
            let still = table_cell(&d, &t, *k, 20.0, Script::Still, 3.0, n).1;
            let strafe = table_cell(&d, &t, *k, 7.0, Script::Strafe { speed: 4.0 }, 3.0, n).1;
            let still7 = table_cell(&d, &t, *k, 7.0, Script::Still, 3.0, n).1;
            let head = table_cell(&d, &t, *k, 15.0, Script::Still, 3.0, n).2;
            (*k, first, still, strafe, head, still7)
        })
        .collect();
    for c in &cells {
        println!(
            "{:?}: first shot {:.2} s, still 20 m {:.0} %, strafe 7 m {:.0} % (still 7 m {:.0} %), head 15 m {:.0} %",
            c.0,
            c.1,
            c.2 * 100.0,
            c.3 * 100.0,
            c.5 * 100.0,
            c.4 * 100.0
        );
    }
    for c in &cells {
        assert!(c.3 < c.5, "{:?}: a strafing target is harder ({:.2} vs {:.2} still)", c.0, c.3, c.5);
        assert!(c.1 > 0.2 && c.1 < 2.5, "{:?}: first shot {:.2} s", c.0, c.1);
    }
    let (recruit, elite) = (cells[0], cells[3]);
    assert!(recruit.1 > elite.1 + 0.2, "a recruit is slower to shoot: {:.2} vs {:.2}", recruit.1, elite.1);
    assert!(elite.2 > recruit.2, "an elite hits more: {:.2} vs {:.2}", elite.2, recruit.2);
    assert!(elite.3 > recruit.3, "and tracks a strafe better: {:.2} vs {:.2}", elite.3, recruit.3);
    assert!(elite.4 > recruit.4, "and aims nearer the head: {:.2} vs {:.2}", elite.4, recruit.4);
    assert!(recruit.2 < 0.9, "a recruit is no aimbot: {:.2}", recruit.2);
}

/// The full ENEMIES A5 tuning table: many seeded duels per cell. It reads `bots.ron` from the data folder (not the
/// built-in copy; `VETF_BOTS_RON` names another file), so the numbers can be tuned and the table run again without a
/// rebuild; `VETF_DUEL_N` duels per cell (300).
#[test]
#[ignore = "the duel harness: run on purpose (release), see the module docs"]
fn duel_table() {
    let d = GameData::embedded();
    let path = std::env::var_os("VETF_BOTS_RON")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/data/bots.ron"));
    let t = BotTuning::parse(&std::fs::read_to_string(path).expect("bots.ron")).expect("bots.ron parses");
    let n = std::env::var("VETF_DUEL_N").ok().and_then(|v| v.parse().ok()).unwrap_or(300);
    println!("| Situation | RECRUIT | REGULAR | VETERAN | ELITE |");
    println!("|---|---:|---:|---:|---:|");
    let row = |label: &str, f: &dyn Fn(BotSkill) -> String| {
        let cells: Vec<String> = BotSkill::ALL.iter().map(|k| f(*k)).collect();
        println!("| {label} | {} |", cells.join(" | "));
    };
    row("First shot after a target appears in its focus at 20 m (s)", &|k| {
        format!("{:.2}", table_cell(&d, &t, k, 20.0, WALK_IN, 3.0, n).0)
    });
    row("Body hits per round fired, still target, 20 m", &|k| {
        format!("{:.0} %", table_cell(&d, &t, k, 20.0, Script::Still, 3.0, n).1 * 100.0)
    });
    row("Body hits per round fired, still target, 7 m", &|k| {
        format!("{:.0} %", table_cell(&d, &t, k, 7.0, Script::Still, 3.0, n).1 * 100.0)
    });
    row("Same, target strafing A-D at 7 m", &|k| {
        format!("{:.0} %", table_cell(&d, &t, k, 7.0, Script::Strafe { speed: 4.0 }, 3.0, n).1 * 100.0)
    });
    row("Share of hits on the head, still target, 15 m", &|k| {
        format!("{:.0} %", table_cell(&d, &t, k, 15.0, Script::Still, 3.0, n).2 * 100.0)
    });
}
