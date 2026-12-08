//! The bots' cost on the host (AI_TECH 9 step 1: "host tick cost with 11 bots on Harbour Yard rises by 0.2 ms at
//! most"): 12 players on Harbour Yard (the host and 11 bots, six a side) walking from their spawns into the middle and
//! strafing there, a minute of ticks. It times what the host does for the bots each tick, the new way (every player's
//! body, their footsteps, then each bot's senses, memory, aim and strafe probe) against the old way (every player's head,
//! then each bot's line of sight to every enemy head, every tick), and prints both with the rays they cast.
//!
//! ```text
//! node F:/git/host-agent/tools/with-slot.mjs --cpu --label "bot tick bench" -- cargo test -p vetf_sim --release -- --ignored bot_tick_cost --nocapture
//! ```

use super::{Body, BotSkill, Gait, Noise, move_noise};
use crate::GameData;
use crate::bot::{BotBrain, BotSees, BotTuning, BotWorld};
use crate::hitbox::{Pose, zone_center};
use crate::level::Team;
use crate::movement::{MoveState, Stance};
use crate::rng::SplitMix;
use crate::weapon::{WeaponAction, WeaponLoadout, WeaponState};
use crate::zone::Zone;
use glam::Vec3;
use std::cell::Cell;
use std::time::Instant;

struct Player {
    id: u64,
    team: Team,
    from: Vec3,
    to: Vec3,
    yaw: f32,
    phase: f32,
}

/// Where everyone stands at `secs`: 25 s walking from the spawn to a spot near the middle, then strafing there.
fn place(p: &Player, secs: f32) -> (Vec3, Vec3) {
    let k = (secs / 25.0).min(1.0);
    let walk = (p.to - p.from) / 25.0;
    let side = Vec3::new(walk.z, 0.0, -walk.x).normalize_or_zero();
    let sway = (secs * 2.0 + p.phase).sin() * 2.0;
    let pos = p.from.lerp(p.to, k) + side * sway;
    let vel = if k < 1.0 { walk } else { side * (secs * 2.0 + p.phase).cos() * 4.0 };
    (pos, vel)
}

#[test]
#[ignore = "a timing bench: run on purpose (release), see the module docs"]
fn bot_tick_cost() {
    let d = GameData::embedded();
    let t = BotTuning::embedded();
    let level = crate::maps::by_name("harbour_yard").expect("Harbour Yard");
    let world = &level.world;
    let side = |team: Team| level.spawns.iter().filter(move |s| s.team == Some(team)).collect::<Vec<_>>();
    let (a, b) = (side(Team::A), side(Team::B));
    assert!(!a.is_empty() && !b.is_empty(), "Harbour Yard has team spawns");
    let mid = level.spawns.iter().map(|s| s.pos).sum::<Vec3>() / level.spawns.len() as f32;
    let mut rng = SplitMix::from_parts(&[7, 7]);
    let players: Vec<Player> = (0..12u64)
        .map(|i| {
            let (team, spawns) = if i % 2 == 0 { (Team::A, &a) } else { (Team::B, &b) };
            let s = spawns[(i as usize / 2) % spawns.len()];
            let off = Vec3::new(rng.next_signed() * 18.0, 0.0, rng.next_signed() * 18.0);
            let to = Vec3::new(mid.x + off.x, s.pos.y, mid.z + off.z);
            Player { id: i, team, from: s.pos, to, yaw: s.yaw, phase: rng.next_f32() * 6.0 }
        })
        .collect();
    let dt = d.tick_dt();
    let ticks = (60.0 / dt) as u32;
    let loadout = WeaponLoadout::default_for(&d);
    let round = d.round(loadout.spec(&d), loadout.ammo(0));
    let half = Vec3::new(d.movement.capsule.radius, d.movement.capsule.height_stand * 0.5, d.movement.capsule.radius);
    let speed = &d.movement.speed;
    let rays = Cell::new(0u64);

    // The new way: player 0 is the host, 1..=11 are bots.
    let run_new = || {
        let mut brains: Vec<BotBrain> = players.iter().map(|p| BotBrain::new(p.yaw, 0.0, 100 + p.id)).collect();
        let mut w = WeaponState::new(&d, &loadout);
        w.action = WeaponAction::Ready;
        rays.set(0);
        let mut fights = 0u32;
        let started = Instant::now();
        for tick in 0..ticks {
            let secs = tick as f32 * dt;
            let mut bodies: Vec<(Team, Body)> = Vec::with_capacity(players.len());
            let mut noises: Vec<Noise> = Vec::new();
            for p in &players {
                let (pos, vel) = place(p, secs);
                let mut mv = MoveState::spawn(pos, 0.0);
                mv.vel = vel;
                let pose = Pose::new(pos, p.yaw, Stance::Stand);
                bodies.push((p.team, Body::of_pose(&d, p.id, &pose, vel, Gait::of(&mv, speed.jog))));
                let r = move_noise(&d.movement.noise_radius_m, &mv, speed.walk, speed.jog, false);
                if r > 0.0 {
                    noises.push(Noise { from: p.id, at: pos, radius_m: r });
                }
            }
            for (i, p) in players.iter().enumerate().skip(1) {
                let (pos, _) = place(p, secs);
                let eye = pos + Vec3::Y * d.movement.eye_height.stand;
                let enemies: Vec<Body> = bodies.iter().filter(|(team, _)| *team != p.team).map(|(_, b)| *b).collect();
                let heard: Vec<Noise> =
                    noises.iter().filter(|n| players[n.from as usize].team != p.team).copied().collect();
                let mut sight = |x: Vec3, y: Vec3| {
                    rays.set(rays.get() + 1);
                    world.line_of_sight(x, y)
                };
                let pierce = |x: Vec3, y: Vec3| {
                    rays.set(rays.get() + 1);
                    let len = x.distance(y);
                    len > 0.0 && d.penetration.trace(world, x, (y - x) / len, len, round).alive_at(len)
                };
                let s = BotSees {
                    eye,
                    moving: true,
                    enemies: &enemies,
                    noises: &heard,
                    hit: None,
                    blind: false,
                    engage_m: t.range_m,
                    capacity: loadout.mag_capacity,
                };
                let mut bw = BotWorld { sight: &mut sight, pierce: &pierce };
                let brain = &mut brains[i];
                let input = brain.think(&t, BotSkill::Regular, &s, &mut bw, &w, None, false, dt);
                if brain.fight_legs(&t, BotSkill::Regular, world, pos, half, t.legs.keep_for(t.range_m), dt).is_some() {
                    rays.set(rays.get() + 2);
                    fights += 1;
                }
                std::hint::black_box(input);
            }
            let loaded = w.loaded as usize;
            w.rounds[loaded] = loadout.mag_capacity;
        }
        (started.elapsed().as_secs_f64() * 1000.0 / ticks as f64, rays.get() as f64 / ticks as f64, fights)
    };

    // The old way: every head each tick, and each bot's line of sight to every enemy head (`pick_target_through`).
    let run_old = || {
        rays.set(0);
        let started = Instant::now();
        let mut current: Vec<Option<u64>> = vec![None; players.len()];
        for tick in 0..ticks {
            let secs = tick as f32 * dt;
            let heads: Vec<(u64, Team, Vec3)> = players
                .iter()
                .filter_map(|p| {
                    let (pos, _) = place(p, secs);
                    let pose = Pose::new(pos, p.yaw, Stance::Stand);
                    zone_center(&d, &pose, Zone::Head).map(|h| (p.id, p.team, h))
                })
                .collect();
            for (i, p) in players.iter().enumerate().skip(1) {
                let (pos, _) = place(p, secs);
                let eye = pos + Vec3::Y * d.movement.eye_height.stand;
                let mut best: Option<(u64, f32)> = None;
                for (id, team, h) in &heads {
                    if *team == p.team {
                        continue;
                    }
                    rays.set(rays.get() + 1);
                    let mut line = world.line_of_sight(eye, *h);
                    if !line && current[i] == Some(*id) {
                        rays.set(rays.get() + 1);
                        let len = eye.distance(*h);
                        line = d.penetration.trace(world, eye, (*h - eye) / len, len, round).alive_at(len);
                    }
                    let dist = h.distance(eye);
                    if line && dist <= t.range_m && best.is_none_or(|(_, b)| dist < b) {
                        best = Some((*id, dist));
                    }
                }
                current[i] = best.map(|(id, _)| id);
                std::hint::black_box(current[i]);
            }
        }
        (started.elapsed().as_secs_f64() * 1000.0 / ticks as f64, rays.get() as f64 / ticks as f64)
    };

    let mut new = (f64::MAX, 0.0, 0);
    let mut old = (f64::MAX, 0.0);
    for _ in 0..3 {
        let n = run_new();
        if n.0 < new.0 {
            new = n;
        }
        let o = run_old();
        if o.0 < old.0 {
            old = o;
        }
    }
    println!(
        "Harbour Yard, 12 players (11 bots), {ticks} ticks at {:.0} Hz, best of 3:\n  new: {:.3} ms a tick, {:.1} rays a tick \
         ({} bot-ticks in a fight)\n  old: {:.3} ms a tick, {:.1} rays a tick\n  rise: {:+.3} ms a tick",
        1.0 / dt,
        new.0,
        new.1,
        new.2,
        old.0,
        old.1,
        new.0 - old.0
    );
    assert!(new.2 > 0, "the bots met and fought (the bench measures fights, not an empty map)");
    assert!(new.0 - old.0 <= 0.2, "the bots' tick cost rose by {:.3} ms (budget 0.2)", new.0 - old.0);
}
