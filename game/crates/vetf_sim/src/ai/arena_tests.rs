//! What the arena measures (design/systems/AI_REWORK.md section 9), and the table of it:
//! `cargo test -p vetf_sim arena_table -- --ignored --nocapture`.

use super::BotSkill;
use super::arena::{Arena, Script, Stats, median, share_under, yard};
use crate::data::Mode;
use crate::level::{SpawnPoint, Team};
use glam::Vec3;
use std::f32::consts::{FRAC_PI_2, PI};

const EAST: f32 = PI * 1.5;
const WEST: f32 = FRAC_PI_2;

/// An arena on `level`: the first footwork (`legacy`), or the whole brain on a walk grid.
fn arena(level: crate::level::Level, base: u64, legacy: bool) -> Arena {
    let mut a = Arena::new(level, Mode::Tdm);
    a.id_base = base;
    a.legacy = legacy;
    if !legacy {
        a.build_nav();
    }
    a
}

fn spot(x: f32, z: f32, yaw: f32, team: Team) -> SpawnPoint {
    SpawnPoint { pos: Vec3::new(x, 0.0, z), yaw, team: Some(team) }
}

/// Two bots `gap` m apart in the yard's open lane, coming back where they stood: what they did, pooled.
pub fn duel(skill: BotSkill, gap: f32, secs: f32, base: u64, legacy: bool) -> Stats {
    let mut a = arena(yard(), base, legacy);
    a.respawn_s = Some(1.0);
    a.endless_ammo = true;
    a.add_bot(Some(Team::A), spot(-gap * 0.5, 20.0, EAST, Team::A), skill);
    a.add_bot(Some(Team::B), spot(gap * 0.5, 20.0, WEST, Team::B), skill);
    a.run(secs);
    a.finish();
    a.pooled()
}

/// A team match on `level`: `n` a side, back after 3 s.
pub fn team_match(level: crate::level::Level, n: usize, skill: BotSkill, secs: f32, base: u64, legacy: bool) -> Arena {
    let mut a = arena(level, base, legacy);
    a.respawn_s = Some(3.0);
    a.add_teams(n, skill);
    a.run(secs);
    a.finish();
    a
}

/// A bot facing a player who stands still 20 m away, `seeds` times: from its first shot to the kill (s; a run
/// without a kill in 30 s counts as 30).
pub fn kill_times(skill: BotSkill, seeds: u64, base: u64, legacy: bool) -> Vec<f32> {
    (0..seeds)
        .map(|k| {
            let mut a = arena(yard(), base + 53 * k, legacy);
            a.endless_ammo = true;
            let bot = a.add_bot(Some(Team::A), spot(-10.0, 20.0, EAST, Team::A), skill);
            a.add_script(Some(Team::B), spot(10.0, 20.0, WEST, Team::B), Script::Still);
            while a.secs < 30.0 && a.agents[bot].stats.kills == 0 {
                a.step();
            }
            a.agents[bot].stats.kill_s.first().copied().unwrap_or(30.0)
        })
        .collect()
}

/// What a bot did about a player who shot it and then went behind the middle crate.
#[derive(Debug, Clone, Copy, Default)]
pub struct LostTrack {
    /// 6 s after the player went out of sight (and walked on without a sound), the bot still believed them within
    /// 2 m of where they really were.
    pub tracked_through_wall: bool,
    /// Within 20 s it walked to within 6 m of where it last saw them, or was checking the hiding places round it.
    pub went_to_look: bool,
    /// It saw them again within 20 s, and had them for a target.
    pub found: bool,
    /// The player did get out of its sight.
    pub broke: bool,
}

pub fn lose_track(skill: BotSkill, base: u64, legacy: bool) -> LostTrack {
    let mut a = arena(yard(), base, legacy);
    let bot = a.add_bot(Some(Team::A), spot(-14.0, 0.0, EAST, Team::A), skill);
    let bot_id = a.agents[bot].id;
    // A sprint behind the middle crate, a turn there, and on at a silent walk in its shadow: neither where the bot
    // last saw or heard them nor where they were heading is where they are.
    let via = Vec3::new(6.5, 0.0, 2.0);
    let hide = Vec3::new(14.0, 0.0, 3.5);
    let p = a.add_script(
        Some(Team::B),
        spot(0.0, 6.0, WEST, Team::B),
        Script::HitAndHide { target: bot_id, from_s: 1.0, fire_s: 0.5, via, hide },
    );
    a.agents[p].immortal = true;
    a.agents[bot].immortal = true;
    let pid = a.agents[p].id;
    let dt = a.dt();
    let mut out = LostTrack::default();
    let mut last_seen: Option<Vec3> = None;
    let mut broke_at: Option<f32> = None;
    let mut checked = false;
    while a.secs < 28.0 {
        a.step();
        let (b, s) = (&a.agents[bot], &a.agents[p]);
        let chest = s.chest(&a.d);
        let sees = a.level.world.line_of_sight(b.eye(), chest) || a.level.world.line_of_sight(b.eye(), s.eye());
        match broke_at {
            None => {
                if sees {
                    last_seen = Some(s.feet());
                } else if a.secs > 1.6 && last_seen.is_some() {
                    broke_at = Some(a.secs);
                    out.broke = true;
                }
            }
            Some(at) => {
                let since = a.secs - at;
                if since > 20.0 {
                    break;
                }
                // It is on them again: it sees them and its gun hand has them for a target.
                if since > 0.5 && sees && b.brain.as_ref().is_some_and(|br| br.target == Some(pid)) {
                    out.found = true;
                }
                if !checked && since >= 6.0 {
                    checked = true;
                    if !sees && !out.found {
                        let believed = b.brain.as_ref().and_then(|br| br.senses.memory.get(pid)).map(|c| c.pos);
                        out.tracked_through_wall =
                            believed.is_some_and(|at| Vec3::new(at.x - chest.x, 0.0, at.z - chest.z).length() < 2.0);
                    }
                }
                let searching = b.brain.as_ref().is_some_and(|br| br.tactics.plan.label() == "search");
                if last_seen.is_some_and(|l| b.feet().distance(l) < 6.0) || searching {
                    out.went_to_look = true;
                }
            }
        }
        let _ = dt;
    }
    out
}

/// The arena runs: two bots in the open find each other, shoot, and one dies (the first footwork and the whole brain).
#[test]
fn bots_fight_in_the_arena() {
    for legacy in [true, false] {
        let s = duel(BotSkill::Regular, 14.0, 30.0, 100, legacy);
        assert!(s.shots > 20, "they shoot: {}", s.shots);
        assert!(s.kills >= 1, "someone dies: {s:?}");
        assert!(s.fight > 100, "they fight: {}", s.fight);
    }
}

fn pct(x: f32) -> String {
    format!("{:>4.0} %", x * 100.0)
}

/// AI_REWORK section 9: out of a fight a bot walks (60 m a minute or more) and does not stand on its spawn.
#[test]
fn a_bot_alone_patrols() {
    let mut a = arena(yard(), 100, false);
    a.add_bot(Some(Team::A), spot(-31.0, 0.0, EAST, Team::A), BotSkill::Regular);
    a.add_bot(Some(Team::A), spot(-31.0, 8.0, EAST, Team::A), BotSkill::Regular);
    a.run(90.0);
    let dt = a.dt();
    for b in &a.agents {
        let s = &b.stats;
        assert!(s.calm_m_per_min(dt) >= 60.0, "walks {:.0} m/min: {:?}", s.calm_m_per_min(dt), s.plans);
        assert!(s.at_spawn_share() <= 0.10, "on its spawn {:.0} %", s.at_spawn_share() * 100.0);
        assert!(s.plans.get("pause").copied().unwrap_or(0) > 0, "it stops now and then: {:?}", s.plans);
    }
}

/// AI_REWORK section 9: strafing is a small share of a fight: at most a fifth in a duel begun at 12 m, hardly any
/// while the target is more than 20 m away.
#[test]
fn strafing_is_a_small_share_of_a_fight() {
    let mut near = Stats::default();
    let mut far = Stats::default();
    for base in [100, 300, 500] {
        let n = duel(BotSkill::Regular, 12.0, 60.0, base, false);
        let f = duel(BotSkill::Regular, 30.0, 60.0, base, false);
        near.fight += n.fight;
        near.strafe += n.strafe;
        far.fight_far += f.fight_far;
        far.strafe_far += f.strafe_far;
    }
    assert!(near.fight > 500 && far.fight_far > 500, "they fought: {} {}", near.fight, far.fight_far);
    assert!(near.strafe_share() <= 0.20, "from 12 m: {:.0} %", near.strafe_share() * 100.0);
    assert!(far.strafe_far_share() <= 0.05, "beyond 20 m: {:.1} %", far.strafe_far_share() * 100.0);
}

/// AI_REWORK section 9: a bot does not track a player through a wall, and it goes to look where it lost them.
#[test]
fn a_bot_loses_track_and_goes_to_look() {
    let runs: Vec<LostTrack> = (0..10).map(|k| lose_track(BotSkill::Regular, 100 + 37 * k, false)).collect();
    let broke = runs.iter().filter(|r| r.broke).count();
    assert!(broke >= 8, "the player got out of sight in {broke} of 10");
    let tracked = runs.iter().filter(|r| r.broke && r.tracked_through_wall).count();
    let looked = runs.iter().filter(|r| r.broke && (r.went_to_look || r.found)).count();
    assert!(tracked * 10 <= broke, "on them through the wall in {tracked} of {broke}");
    assert!(looked * 10 >= broke * 6, "went to look in {looked} of {broke}");
}

/// AI_REWORK section 9: hurt in the open with cover near, a bot is out of its attacker's sight within seconds.
#[test]
fn a_hurt_bot_gets_out_of_sight() {
    let mut times = Vec::new();
    for k in 0..10 {
        let mut a = arena(yard(), 100 + 41 * k, false);
        // In the open north-west of the middle crate, shot from the east at 23 m; the crate's shadow is 5 m away.
        let bot = a.add_bot(Some(Team::A), spot(-5.0, 4.5, EAST, Team::A), BotSkill::Veteran);
        let id = a.agents[bot].id;
        let s = a.add_script(Some(Team::B), spot(18.0, 4.0, WEST, Team::B), Script::Sentry { target: id });
        a.agents[s].immortal = true;
        a.agents[bot].immortal = true;
        // No shield: the first round that lands is on its health.
        a.agents[bot].shield = Default::default();
        a.run(8.0);
        a.finish();
        times.extend(a.agents[bot].stats.hit_to_cover_s.first().copied());
    }
    assert!(times.len() >= 8, "it was hit: {times:?}");
    assert!(median(&times) <= 2.5, "median {:.1} s: {times:?}", median(&times));
}

/// A shot it cannot see: the bot reacts (goes to look, or watches that way), and most go and find the shooter's spot.
#[test]
fn a_bot_goes_to_look_at_a_shot() {
    let (mut reacted, mut went) = (0, 0);
    for k in 0..10 {
        let mut a = arena(yard(), 100 + 29 * k, false);
        let bot = a.add_bot(Some(Team::A), spot(-14.0, 0.0, EAST, Team::A), BotSkill::Regular);
        // Behind the middle crate, out of its sight, 18 m off: a burst at 2 s.
        let at = Vec3::new(4.0, 0.0, 0.0);
        let s =
            a.add_script(Some(Team::B), spot(at.x, at.z, EAST, Team::B), Script::Noise { from_s: 2.0, fire_s: 0.4 });
        a.agents[s].immortal = true;
        a.agents[bot].immortal = true;
        let (mut noticed, mut near) = (false, false);
        while a.secs < 25.0 {
            a.step();
            let b = &a.agents[bot];
            let plan = b.brain.as_ref().map(|br| br.tactics.plan.label()).unwrap_or("");
            if a.secs > 2.0
                && (matches!(plan, "investigate" | "watch") || b.brain.as_ref().is_some_and(|br| br.target.is_some()))
            {
                noticed = true;
            }
            if a.secs > 2.0 && (b.feet().distance(at) < 8.0 || b.brain.as_ref().is_some_and(|br| br.target.is_some())) {
                near = true;
            }
        }
        reacted += noticed as u32;
        went += near as u32;
    }
    assert!(reacted >= 9, "reacted to the shot in {reacted} of 10");
    assert!(went >= 5, "went to look in {went} of 10");
}

/// The same fight, different tempers: with cover three metres away, a cautious bot spends more of it behind cover
/// than an aggressive one.
#[test]
fn personalities_fight_differently() {
    use super::plan::Persona;
    let covered = |p: Persona| -> f32 {
        let (mut cover, mut all) = (0u32, 0u32);
        for k in 0..12 {
            let mut a = arena(yard(), 100 + 31 * k, false);
            let bot = a.add_bot(Some(Team::A), spot(-5.0, 4.5, EAST, Team::A), BotSkill::Regular);
            let id = a.agents[bot].id;
            a.agents[bot].brain = Some(crate::bot::BotBrain::new(EAST, 0.0, id).with_persona(p));
            let s = a.add_script(Some(Team::B), spot(18.0, 4.0, WEST, Team::B), Script::Still);
            a.agents[s].immortal = true;
            a.run(15.0);
            let plans = &a.agents[bot].stats.plans;
            cover += ["to_cover", "in_cover", "peek"].iter().map(|l| plans.get(l).copied().unwrap_or(0)).sum::<u32>();
            all += plans.values().sum::<u32>();
        }
        cover as f32 / all.max(1) as f32
    };
    let (cautious, aggressive) = (covered(Persona::Cautious), covered(Persona::Aggressive));
    assert!(cautious > aggressive + 0.1, "cautious {cautious:.2} of the time in cover, aggressive {aggressive:.2}");
}

/// A team match shows the whole repertoire: cover, peeks, pushes, going to look, and the lines that announce them.
#[test]
fn a_team_match_shows_the_repertoire() {
    use super::plan::CalloutKind;
    let a = team_match(yard(), 4, BotSkill::Regular, 120.0, 100, false);
    let s = a.pooled();
    for plan in ["patrol", "investigate", "stand", "to_cover", "in_cover", "peek", "push"] {
        assert!(s.plans.get(plan).copied().unwrap_or(0) > 0, "nobody was ever in `{plan}`: {:?}", s.plans);
    }
    assert!(s.kills >= 5, "they fight to a finish: {} kills", s.kills);
    let kinds: std::collections::BTreeSet<CalloutKind> = a.said.iter().map(|(_, _, c)| c.kind).collect();
    assert!(kinds.len() >= 4, "several kinds of line are spoken: {kinds:?}");
    // Nobody is stuck: every bot walked out of a fight, and most walked a good deal. (One match is chance: over 24 seeds
    // the slowest bot, posted at an angle or in cover for most of it, walked anything from 5 to 67 m a minute.)
    let dt = a.dt();
    let calm: Vec<_> = a.agents.iter().filter(|b| b.stats.calm > 600).collect();
    for b in &calm {
        assert!(
            b.stats.calm_m_per_min(dt) > 3.0,
            "bot {} walked {:.0} m/min: {:?}",
            b.id,
            b.stats.calm_m_per_min(dt),
            b.stats.plans
        );
    }
    let walked = calm.iter().filter(|b| b.stats.calm_m_per_min(dt) > 20.0).count();
    assert!(walked * 2 > calm.len(), "only {walked} of {} bots walked more than 20 m/min", calm.len());
}

/// What one hurt bot does, plan by plan (for reading, not for passing).
#[test]
#[ignore = "prints one bot's plans; run with --ignored --nocapture"]
fn trace_a_hurt_bot() {
    for k in 0..3 {
        let mut a = arena(yard(), 100 + 41 * k, false);
        a.trace = true;
        let bot = a.add_bot(Some(Team::A), spot(-5.0, 4.5, EAST, Team::A), BotSkill::Veteran);
        let id = a.agents[bot].id;
        let s = a.add_script(Some(Team::B), spot(18.0, 4.0, WEST, Team::B), Script::Sentry { target: id });
        a.agents[s].immortal = true;
        a.agents[bot].immortal = true;
        a.agents[bot].shield = Default::default();
        a.run(8.0);
        a.finish();
        println!(
            "-- seed {k}: persona {:?}, hit to cover {:?}",
            a.agents[bot].brain.as_ref().map(|b| b.tactics.persona),
            a.agents[bot].stats.hit_to_cover_s
        );
        for l in &a.log {
            println!("{l}");
        }
        let b = &a.agents[bot];
        println!(
            "   ends at ({:.1}, {:.1}), shots taken from sentry {}",
            b.mv.pos.x, b.mv.pos.z, a.agents[s].stats.shots
        );
    }
}

/// Squads: fireteams of at most three, one voice at a time, and the lines a player reads them by.
#[test]
fn squads_form_and_call_out() {
    let a = team_match(yard(), 5, BotSkill::Regular, 60.0, 100, false);
    let t = &a.t;
    for r in a.squads.rosters() {
        assert!(r.len() <= t.squads.size as usize, "{r:?}");
    }
    assert!(a.squads.rosters().len() >= 4, "two teams of five make at least four fireteams: {:?}", a.squads.rosters());
    use super::plan::CalloutKind;
    assert!(
        a.said.iter().any(|(_, _, c)| c.kind == CalloutKind::Spotted),
        "someone calls a contact: {:?}",
        a.said.len()
    );
    for (_, _, c) in &a.said {
        assert!(t.line(c.kind, c.line).is_some(), "{c:?} has a line");
    }
    // No two lines of one squad closer than the voice gap (a grenade warning apart).
    for (i, (at, squad, c)) in a.said.iter().enumerate() {
        for (bt, other, d) in &a.said[..i] {
            if c.kind != CalloutKind::Grenade && squad.is_some() && squad == other {
                assert!(at - bt >= t.squads.voice_s - 0.05, "{d:?} at {bt:.2} and {c:?} at {at:.2}");
            }
        }
    }
}

/// The table for AI_REWORK.md section 10: `before` is the first footwork, `after` the whole brain.
#[test]
#[ignore = "prints the arena table; run with --ignored --nocapture"]
fn arena_table() {
    let dt = crate::GameData::embedded().tick_dt();
    for legacy in [true, false] {
        let tag = if legacy { "BEFORE" } else { "AFTER" };
        println!("\n######## {tag} ########");
        println!("== duels in the open (two bots, 90 s, 3 seeds): the share of fight time strafing / moving at all ==");
        for skill in BotSkill::ALL {
            for gap in [7.0, 12.0, 25.0, 40.0] {
                let mut s = Stats::default();
                for base in [100, 300, 500] {
                    let o = duel(skill, gap, 90.0, base, legacy);
                    s.fight += o.fight;
                    s.strafe += o.strafe;
                    s.fight_moving += o.fight_moving;
                    s.fight_far += o.fight_far;
                    s.strafe_far += o.strafe_far;
                    s.kills += o.kills;
                    for (k, v) in &o.plans {
                        *s.plans.entry(k).or_default() += v;
                    }
                }
                let total: u32 = s.plans.values().sum();
                let mut top: Vec<(&str, u32)> = s.plans.iter().map(|(k, v)| (*k, *v)).collect();
                top.sort_by(|a, b| b.1.cmp(&a.1));
                let top: Vec<String> = top
                    .iter()
                    .take(5)
                    .map(|(k, v)| format!("{k} {:.0}%", *v as f32 * 100.0 / total.max(1) as f32))
                    .collect();
                println!(
                    "{:<8} {:>4.0} m  strafing {}  (beyond 20 m {})  moving {}  kills {:>3}   {}",
                    skill.label(),
                    gap,
                    pct(s.strafe_share()),
                    pct(s.strafe_far_share()),
                    pct(s.fight_moving_share()),
                    s.kills,
                    top.join(", ")
                );
            }
        }
        println!("== team matches (REGULAR, 180 s) ==");
        let maps: [(&str, crate::level::Level, usize); 2] =
            [("yard 4v4", yard(), 4), ("harbour_yard 5v5", crate::maps::by_name("harbour_yard").expect("the map"), 5)];
        for (name, level, n) in maps {
            let a = team_match(level, n, BotSkill::Regular, 180.0, 100, legacy);
            let s = a.pooled();
            let reached: Vec<f32> = s.hit_to_cover_s.clone();
            println!(
                "{name:<18} fight {} of alive time; strafing {} of fight; out of a fight: {:>5.1} m/min, {} within 2 m \
                 of spawn; first health hit to out of sight: median {:.1} s, {} within 2.5 s (n {}); kills {}, median \
                 kill {:.1} s; throws {}, heals {}, lines {}; the brains: {:.3} ms a tick for {} bots",
                pct(s.fight as f32 / s.alive.max(1) as f32),
                pct(s.strafe_share()),
                s.calm_m_per_min(dt),
                pct(s.at_spawn_share()),
                median(&reached),
                pct(share_under(&reached, 2.5)),
                reached.len(),
                s.kills,
                median(&s.kill_s),
                s.throws,
                s.heals,
                a.said.len(),
                a.brain_ms_per_tick(),
                2 * n,
            );
            let total: u32 = s.plans.values().sum();
            let shares: Vec<String> =
                s.plans.iter().map(|(k, v)| format!("{k} {:.0}%", *v as f32 * 100.0 / total.max(1) as f32)).collect();
            println!("    plans: {}", shares.join(", "));
        }
        println!("== a player hits the bot, then hides behind the crate (12 seeds a skill) ==");
        for skill in BotSkill::ALL {
            let runs: Vec<LostTrack> = (0..12).map(|k| lose_track(skill, 100 + 37 * k, legacy)).collect();
            let n = runs.iter().filter(|r| r.broke).count().max(1) as f32;
            let share = |f: &dyn Fn(&LostTrack) -> bool| runs.iter().filter(|r| r.broke && f(r)).count() as f32 / n;
            println!(
                "{:<8} believes them within 2 m of the truth 6 s on {}  walked to where it last saw them {}  found them \
                 {}  (broke sight in {} of 12)",
                skill.label(),
                pct(share(&|r| r.tracked_through_wall)),
                pct(share(&|r| r.went_to_look)),
                pct(share(&|r| r.found)),
                n
            );
        }
        println!("== first shot to the kill on a still player at 20 m (40 seeds a skill) ==");
        for skill in BotSkill::ALL {
            let k = kill_times(skill, 40, 100, legacy);
            let mut sorted = k.clone();
            sorted.sort_by(|a, b| a.total_cmp(b));
            let q = |f: f32| sorted.get(((sorted.len() as f32 - 1.0) * f) as usize).copied().unwrap_or(f32::NAN);
            println!(
                "{:<8} kills {:>3}  p10 {:.2} s  median {:.2} s  p90 {:.2} s",
                skill.label(),
                k.len(),
                q(0.1),
                q(0.5),
                q(0.9)
            );
        }
    }
}
