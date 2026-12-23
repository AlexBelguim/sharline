//! The HUD in `--ui-sheet`'s pictures (`ui_sheet.rs`): a made-up player and match, drawn by the HUD's own systems once
//! each, over a still. Nothing of the match stays behind: only the HUD's nodes, as those systems left them.

use super::*;
use crate::client::LocalControl;
use crate::config::CurrentLevel;
use crate::hud_pieces::{HudTracker, Step, StepState};
use bevy::ecs::system::RunSystemOnce;
use vetf_sim::items::ItemUse;
use vetf_sim::throwable::ThrowHand;
use vetf_sim::weapon::MagCard;

/// What a page shows.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Sample {
    /// A raid with everything well.
    Raid,
    /// Hit hard: no shield, a bleeding leg, a mag check up.
    Hurt,
    /// A deathmatch: scores, a kill feed, a streak, the exact round counter.
    Match,
}

/// The pictures' backdrop.
#[derive(Component)]
struct Backdrop;

pub(crate) fn put_up(world: &mut World, sample: Sample) {
    // what was up before: the menu, or the page before this one
    let old: Vec<Entity> =
        world.query_filtered::<Entity, Or<(With<HudRoot>, With<HudCenter>, With<Backdrop>)>>().iter(world).collect();
    for e in old {
        world.despawn(e);
    }
    let mut roots = world.query_filtered::<&mut Node, Without<ChildOf>>();
    for mut n in roots.iter_mut(world) {
        n.display = Display::None;
    }
    let still = world.resource::<AssetServer>().load("ui/maps/harbour_front.jpg");
    world.spawn((
        Backdrop,
        ImageNode::new(still).with_mode(NodeImageMode::Stretch),
        Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), ..default() },
        GlobalZIndex(-10),
    ));

    let d = vetf_sim::GameData::embedded();
    let raid = sample != Sample::Match;
    let mut lo = vetf_sim::player::Loadout::default_for(&d, MatchMode::Tdm);
    (lo.throws.smoke, lo.throws.grenade) = (1, 2);
    if raid {
        (lo.raid, lo.spares) = (true, [d.shield.tank(2), d.shield.tank(1)]);
    }
    let mut weapon = vetf_sim::weapon::WeaponState::new(&d, &lo.weapon);
    let mut vitals = Vitals {
        health: vetf_sim::combat::Health::new(d.armor.zone_hp),
        shield: vetf_sim::shield::ShieldState::full_set(&lo.tanks()),
        wounds: Default::default(),
        respawn_s: 0.0,
        protected_s: 0.0,
        awaiting_respawn: false,
    };
    let mut items = vetf_sim::items::ItemState { counts: lo.kit.iter().map(|_| 2).collect(), ..default() };
    items.throw = ThrowHand::new(lo.throws);
    let mut feed = Vec::new();
    match sample {
        Sample::Raid => {
            vitals.shield.fuel *= 0.82;
            vitals.shield.off[2].fuel *= 0.5;
            vitals.health.max[Zone::Torso] *= 0.85;
            vitals.health.hp[Zone::Torso] = vitals.health.max[Zone::Torso] * 0.9;
            feed.push(FeedEntry::kill("Mara", "Hound", false));
        }
        Sample::Hurt => {
            vitals.shield.fuel = 0.0;
            for (z, share) in Zone::ALL.into_iter().zip([0.8, 0.45, 0.18, 0.7]) {
                vitals.health.hp[z] *= share;
            }
            vitals.health.bleeding.active[Zone::Arms] = 1.0;
            items.counts[0] = 0;
            weapon.card = Some(MagCard { estimate: MagEstimate::AboutHalf, slot: 0, left: 100 });
            feed.push(FeedEntry::kill("Hound", "Tobi", true));
        }
        Sample::Match => {
            items.using = Some(ItemUse { slot: 0, zone: Some(Zone::Torso), left: 60, total: 240 });
            vitals.health.hp[Zone::Torso] *= 0.6;
            for (a, b, head) in [("Wren", "Orca", false), ("Vesper", "Moth", true), ("Player", "Vesper", false)] {
                feed.push(FeedEntry::kill(a, b, head));
            }
        }
    }
    let at = Vec3::new(121.0, 6.0, -22.0);
    let me = world
        .spawn((
            PlayerId(0),
            PlayerInfo { name: "Player".into(), team: Some(Team::A), bot: false },
            PlayerMove(vetf_sim::movement::MoveState::spawn(at, 1.0)),
            PlayerWeapon(weapon),
            PlayerItems(items),
            PlayerLoadout(lo),
            vitals,
            Score { kills: 9, streak: 5, ..default() },
            Controlled,
        ))
        .id();
    let mut settings = d.rules.tdm.settings();
    settings.raid = raid;
    let state = world
        .spawn(MatchState {
            mode: MatchMode::Tdm,
            map: "harbour_front".into(),
            score_a: 31,
            score_b: 27,
            score_limit: 50,
            time_left_s: if raid { 1122.0 } else { 254.0 },
            phase: MatchPhase::Live,
            lobby_name: String::new(),
            max_players: 10,
            rules: d.rules.rulesets.tdm,
            mag_check: if raid { MagCheckMode::Estimate } else { MagCheckMode::Exact },
            tick_hz: 120,
            snapshot_hz: 60,
            settings,
        })
        .id();
    world.flush();
    world.resource_mut::<LocalControl>().yaw = -78f32.to_radians();
    world.resource_mut::<Feedback>().kills = feed;
    *world.resource_mut::<HudTracker>() = if raid {
        let step = |text: &str, state, at| Step { text: text.into(), state, at, ..default() };
        HudTracker {
            title: Some("Last shift".into()),
            steps: vec![
                step("Reach the canteen", StepState::Done, None),
                step("Search the changing rooms", StepState::Active, Some(at + Vec3::new(90.0, 0.0, -33.0))),
            ],
        }
    } else {
        HudTracker::default()
    };

    let run = |r: Result<(), bevy::ecs::system::RunSystemError>| {
        if let Err(e) = r {
            error!("hud sheet: {e}");
        }
    };
    run(world.run_system_once(spawn_hud));
    crate::minimap::draw_once(world);
    crate::hud_pieces::draw_once(world);
    run(world.run_system_once(update_mag_card));
    run(world.run_system_once(update_gun_name));
    run(world.run_system_once(update_ammo_counter));
    run(world.run_system_once(update_action));
    run(world.run_system_once(update_score));
    run(world.run_system_once(update_crosshair));
    run(world.run_system_once(update_feed));

    world.despawn(me);
    world.despawn(state);
    world.remove_resource::<CurrentLevel>();
    world.resource_mut::<Feedback>().kills.clear();
}
