//! The boss in a real (headless) match on Harbour Front: he comes in, hooks a player, drags them, and his finishing
//! hook ends them.

use super::host::{Boss, BossCrew, BossFinished, health_share};
use super::spawn::{Entrance, Spawns, boss, docker, loadout_of};
use crate::AppState;
use crate::app_tests::{headless, run, settle, state};
use crate::bots::Bot;
use crate::config::{Cli, CurrentLevel};
use crate::server::ServerPlayer;
use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;
use vetf_net::boss::{BossShow, HookShow};
use vetf_net::{MatchMode, PlayerId, PlayerInfo, PlayerMove, Vitals};
use vetf_sim::boss::BossesFile;
use vetf_sim::level::Team;

/// Every crew member has a loadout in every mode it can be met in.
#[test]
fn the_crew_is_armed() {
    let data = vetf_sim::GameData::embedded();
    for c in BossesFile::embedded().crews.values() {
        for m in std::iter::once(&c.boss).chain(&c.dockers) {
            for mode in [MatchMode::Ffa, MatchMode::Tdm, MatchMode::Campaign] {
                let (_, l) = loadout_of(&data, m, mode).unwrap();
                assert_eq!(l.frame, m.frame);
                assert_eq!(l.weapon.weapon, data.weapon_index(&m.weapon).unwrap() as u8);
            }
        }
    }
}

#[test]
fn he_hooks_drags_and_finishes_a_player() {
    let _only_us = crate::user_config::TEST_CONFIG_DIR.lock().unwrap_or_else(|e| e.into_inner());
    let dir = std::env::temp_dir().join(format!("vetf_boss_tests_{}", std::process::id()));
    // SAFETY: tests that touch VETF_CONFIG_DIR hold TEST_CONFIG_DIR while they run.
    unsafe { std::env::set_var("VETF_CONFIG_DIR", &dir) };
    vetf_maps::register();
    let mut app =
        headless(Cli { host: Some("harbour_front".into()), live: true, offline: true, ..Cli::default() });
    assert!(run(&mut [&mut app], 1800, |a| state(a[0]) == AppState::InGame), "never got in game");
    settle(&mut [&mut app], 60);
    let world = app.world_mut();
    // Him at one of his places on the ground (the freight deck is too short for a long throw), and the player 9 to 13 m
    // out in the open before him.
    let bosses = BossesFile::embedded();
    let (id, spec) = bosses.on_map("harbour_front").unwrap();
    let level = world.resource::<CurrentLevel>().0.clone();
    let (at, open) = spec.spots[1..]
        .iter()
        .flat_map(|s| {
            let at = super::spawn::ground(&level.world, s.boss);
            (0..32 * 5).map(move |i| {
                let turn = Quat::from_rotation_y((i % 32) as f32 * std::f32::consts::TAU / 32.0);
                (at, at + turn * (Vec3::NEG_Z * (13.0 - (i / 32) as f32)))
            })
        })
        .find(|(at, p)| {
            vetf_sim::boss::clear(&level.world, *at + Vec3::Y * 1.5, *p + Vec3::Y * 1.5, 0.5)
                && level.world.raycast(*p + Vec3::Y, Vec3::NEG_Y, 1.3).is_some()
        })
        .expect("nowhere open before him at any of his places");
    let far = at.distance(open);
    let me = world.query_filtered::<Entity, (With<ServerPlayer>, Without<Bot>)>().single(world).unwrap();
    let my_id = world.get::<PlayerId>(me).unwrap().0;
    let place = |world: &mut World| {
        let mut mv = world.get_mut::<PlayerMove>(me).unwrap();
        mv.0.pos = open + Vec3::Y * 0.05;
        mv.0.vel = Vec3::ZERO;
        let mut v = world.get_mut::<Vitals>(me).unwrap();
        v.health.hp = v.health.max;
        // (no fuel: every hit on them is felt)
        v.shield.fuel = 0.0;
        v.protected_s = 0.0;
    };
    place(world);
    let id = id.to_string();
    let him = world
        .run_system_once(move |mut s: Spawns| {
            let how = Entrance { at, yaw: 0.0, from_above_m: 0.0, second: None, unbeatable: true };
            boss(&mut s, MatchMode::Campaign, &id, how, Team::C)
        })
        .unwrap()
        .unwrap();
    // ---- a throw: the tell, the hook in them, and the wire pulling them closer
    let mut seen = [false; 3];
    let mut nearest = f32::MAX;
    for _ in 0..60 * 12 {
        app.update();
        let world = app.world();
        match world.get::<BossShow>(him).unwrap().hook {
            HookShow::Windup => seen[0] = true,
            HookShow::Fly { .. } => seen[1] = true,
            HookShow::Drag { victim } => {
                assert_eq!(victim, my_id);
                // (the wire pulls from the tick after the catch)
                seen[2] |= world.get::<Vitals>(me).unwrap().wounds.drag.length() > 1.0;
            }
            _ => {}
        }
        if seen[2] {
            nearest = nearest.min(world.get::<PlayerMove>(me).unwrap().0.pos.distance(at));
            if world.get::<Vitals>(me).unwrap().wounds.drag == Vec3::ZERO {
                break;
            }
        }
    }
    assert_eq!(seen, [true; 3], "windup, flight, drag");
    assert!(nearest < far - 3.0, "dragged from {far} m to {nearest}");
    assert!(health_share(app.world().get::<Vitals>(me).unwrap()) < 1.0, "the hook hurts");
    // ---- he takes no seat, and cannot be beaten in the quest
    {
        let world = app.world_mut();
        let crew = world.query_filtered::<&PlayerInfo, With<BossCrew>>().iter(world).count();
        assert_eq!(crew, 1);
        let data = world.resource::<crate::config::Data>().0.clone();
        let mut v = world.get_mut::<Vitals>(him).unwrap();
        for _ in 0..200 {
            let Vitals { health, shield, .. } = &mut *v;
            shield.fuel = 0.0;
            let spill = &data.weapons.spill_to_torso;
            vetf_sim::grenade::blast_hit(vetf_sim::Zone::Head, 100.0, spill, shield, health);
            vetf_sim::grenade::blast_hit(vetf_sim::Zone::Torso, 100.0, spill, shield, health);
        }
        assert!(!v.health.dead && health_share(&v) > 0.2, "{:?}", v.health);
        // ---- the end of quest 3, from full health
        place(world);
        world.get_mut::<Boss>(him).unwrap().finish(my_id);
    }
    let mut ended = false;
    for _ in 0..60 * 20 {
        app.update();
        let world = app.world_mut();
        let msgs = world.resource::<Messages<BossFinished>>();
        ended |= msgs.iter_current_update_messages().any(|m| *m == BossFinished { boss: him, player: my_id });
        if ended {
            break;
        }
    }
    assert!(ended, "the finishing hook never landed");
    assert!(app.world().get_entity(me).is_err() || app.world().get::<Vitals>(me).unwrap().health.dead);
    // ---- a docker alone, for quest 2
    let world = app.world_mut();
    let d = world
        .run_system_once(move |mut s: Spawns| docker(&mut s, MatchMode::Campaign, "stevedore", 1, open, 0.0, Team::B))
        .unwrap()
        .unwrap();
    assert_eq!(world.get::<PlayerInfo>(d).unwrap().team, Some(Team::B));
    settle(&mut [&mut app], 30);
    assert!(app.world().get::<PlayerMove>(d).is_some());
    drop(app);
    let _ = std::fs::remove_dir_all(&dir);
    // SAFETY: as above.
    unsafe { std::env::remove_var("VETF_CONFIG_DIR") };
}
