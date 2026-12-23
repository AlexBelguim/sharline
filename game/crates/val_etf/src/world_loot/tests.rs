//! Looting over the network (DIRECTION_LOG 40): a host with `--loot` on the gun range and a joined client.

use super::host::HostLoot;
use super::{SpawnLoot, SpawnWhat};
use crate::app_tests::{free_port, headless, run, state};
use crate::config::{Cli, Data};
use crate::{AppState, net::Role};
use bevy::prelude::*;
use vetf_net::*;
use vetf_sim::inventory::world::ContainerLook;
use vetf_sim::inventory::{Item, ItemKind};

fn settle(apps: &mut [&mut App], frames: usize) {
    run(apps, frames, |_| false);
}

/// The client's own player id, and its position on the host.
fn client_player(host: &mut App, client: &mut App) -> (u64, Vec3) {
    let id = {
        let world = client.world_mut();
        let mut me = world.query_filtered::<&PlayerId, With<lightyear::prelude::Controlled>>();
        me.iter(world).next().expect("the client's player").0
    };
    let world = host.world_mut();
    let mut q = world.query::<(&PlayerId, &PlayerMove)>();
    let pos = q.iter(world).find(|(p, _)| p.0 == id).map(|(_, m)| m.0.pos).expect("on the host");
    (id, pos)
}

fn count<C: Component>(app: &mut App, f: impl Fn(&C) -> bool) -> usize {
    let world = app.world_mut();
    let mut q = world.query::<&C>();
    q.iter(world).filter(|c| f(c)).count()
}

/// Anti-ESP (DIRECTION_LOG 40): a loot box's contents do not exist until someone opens it, then go only to who has it
/// open (their own inventory entity, which only they receive); loose loot reaches a client only near its player. Also:
/// a [`SpawnLoot`] lays boxes and loose items, F's helper opens a box, and the opener's search reveals its items.
#[test]
fn loot_contents_go_only_to_the_opener_and_loose_loot_only_nearby() {
    let _only_us = crate::user_config::TEST_CONFIG_DIR.lock().unwrap_or_else(|e| e.into_inner());
    let dir = std::env::temp_dir().join(format!("vetf_app_tests_loot_{}", std::process::id()));
    // SAFETY: tests that touch VETF_CONFIG_DIR hold TEST_CONFIG_DIR while they run.
    unsafe { std::env::set_var("VETF_CONFIG_DIR", &dir) };

    let port = free_port();
    let cli = Cli { host: Some("range".into()), live: true, loot: true, port: Some(port), ..Cli::default() };
    let mut host = headless(cli);
    assert!(run(&mut [&mut host], 600, |a| state(a[0]) == AppState::InGame), "the host never got in game");
    let mut client = headless(Cli { join: Some(format!("127.0.0.1:{port}")), ..Cli::default() });
    assert!(run(&mut [&mut host, &mut client], 900, |a| state(a[1]) == AppState::InGame), "the client never joined");
    assert_eq!(client.world().resource::<crate::net::Session>().role, Role::Client);
    settle(&mut [&mut host, &mut client], 30);
    let (me, at) = client_player(&mut host, &mut client);

    // A supply crate and a medical box beside the client, a gauze near it and one far off.
    let gauze = |n| Item { uid: 0, kind: ItemKind::Heal("gauze".into()), count: n };
    for (what, off, id) in [
        (SpawnWhat::Box("crate".into()), Vec3::new(1.5, 0.0, 0.0), "test_crate"),
        (SpawnWhat::Box("medical_box".into()), Vec3::new(-1.5, 0.0, 0.0), "test_med"),
        (SpawnWhat::Items { items: vec![gauze(2)], container: None }, Vec3::new(0.0, 0.0, 3.0), "near"),
        (SpawnWhat::Items { items: vec![gauze(1)], container: None }, Vec3::new(600.0, 0.0, 0.0), "far"),
        (
            SpawnWhat::Table { table: "plant_medical".into(), tier: vetf_sim::loot::Tier::L2, container: None },
            Vec3::new(-600.0, 0.0, 0.0),
            "far_table",
        ),
    ] {
        host.world_mut().write_message(SpawnLoot { at: at + off + Vec3::Y, yaw: 0.0, what, id: id.into() });
    }
    settle(&mut [&mut host, &mut client], 90);
    {
        let loot = host.world().resource::<HostLoot>();
        assert_eq!(loot.containers.len(), 2);
        assert!(loot.containers.iter().all(|c| c.pending.is_some() && c.grid.items.is_empty()), "nothing rolled yet");
        assert!(loot.loose.len() >= 3, "two gauzes and the table's roll: {}", loot.loose.len());
    }
    // The client sees the boxes (not their contents) and the near gauze only.
    assert_eq!(count::<WorldContainer>(&mut client, |c| c.look == ContainerLook::Crate && !c.empty), 2);
    assert_eq!(count::<WorldItem>(&mut client, |_| true), 1, "only the loose loot near the client");
    let all = host.world().resource::<HostLoot>().loose.len();
    assert_eq!(count::<WorldItem>(&mut host, |_| true), all, "the host has it all (a listen server)");
    // Its own inventory only.
    assert_eq!(count::<PlayerInventory>(&mut client, |_| true), 1);
    assert_eq!(count::<PlayerInventory>(&mut client, |p| p.player == me && p.open.is_none()), 1);

    // The client opens the crate: it is rolled now, and its contents go to the client's view.
    let crate_id = host.world().resource::<HostLoot>().containers.iter().find(|c| c.name == "SUPPLY CRATE").unwrap().id;
    {
        let data = host.world().resource::<Data>().0.clone();
        host.world_mut().resource_mut::<HostLoot>().open_container(&data, me, crate_id);
    }
    settle(&mut [&mut host, &mut client], 30);
    let rolled = {
        let loot = host.world().resource::<HostLoot>();
        let c = loot.containers.iter().find(|c| c.id == crate_id).unwrap();
        assert!(c.pending.is_none(), "rolled on first open");
        let other = loot.containers.iter().find(|c| c.id != crate_id).unwrap();
        assert!(other.pending.is_some(), "the medical box still is not");
        c.grid.items.len()
    };
    assert!(rolled >= 1);
    let world = client.world_mut();
    let mut q = world.query::<&PlayerInventory>();
    let view = q.iter(world).next().and_then(|p| p.open.clone()).expect("the opener gets the view");
    assert_eq!((view.id, view.name.as_str(), view.grid.items.len()), (crate_id, "SUPPLY CRATE", rolled));
    // The host's own player did not open it: its inventory has no view.
    let world = host.world_mut();
    let mut q = world.query::<&PlayerInventory>();
    assert!(q.iter(world).filter(|p| p.player != me).all(|p| p.open.is_none()));
    // The search reveals the items one by one.
    settle(&mut [&mut host, &mut client], 60 * 8);
    let world = client.world_mut();
    let mut q = world.query::<&PlayerInventory>();
    let view = q.iter(world).next().and_then(|p| p.open.clone()).expect("still open");
    assert_eq!(view.seen.len(), view.grid.items.len(), "all searched");

    drop((host, client));
    let _ = std::fs::remove_dir_all(&dir);
    // SAFETY: as above.
    unsafe { std::env::remove_var("VETF_CONFIG_DIR") };
}

/// What a raid brings home reaches the player it belongs to, and their stash (`crate::stash`): what they found when
/// they get out, the link pocket's when they fall, never the kit they were handed. The next raid starts with an empty
/// link pocket. In a raid the fallen robot and a destroyed machine leave scrap.
#[test]
fn a_raid_brings_home_what_was_found() {
    let _only_us = crate::user_config::TEST_CONFIG_DIR.lock().unwrap_or_else(|e| e.into_inner());
    let dir = std::env::temp_dir().join(format!("vetf_app_tests_haul_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    // SAFETY: tests that touch VETF_CONFIG_DIR hold TEST_CONFIG_DIR while they run.
    unsafe { std::env::set_var("VETF_CONFIG_DIR", &dir) };

    let port = free_port();
    let cli = Cli { host: Some("range".into()), live: true, loot: true, port: Some(port), ..Cli::default() };
    let mut host = headless(cli);
    assert!(run(&mut [&mut host], 600, |a| state(a[0]) == AppState::InGame), "the host never got in game");
    let mut client = headless(Cli { join: Some(format!("127.0.0.1:{port}")), ..Cli::default() });
    assert!(run(&mut [&mut host, &mut client], 900, |a| state(a[1]) == AppState::InGame), "the client never joined");
    settle(&mut [&mut host, &mut client], 30);
    let (me, _) = client_player(&mut host, &mut client);

    let raid = |host: &mut App, on: bool| {
        let world = host.world_mut();
        let mut q = world.query::<&mut MatchState>();
        q.iter_mut(world).for_each(|mut m| m.settings.raid = on);
    };
    let dead = |host: &mut App, dead: bool| {
        let world = host.world_mut();
        let mut q = world.query::<(&PlayerId, &mut Vitals)>();
        let (_, mut v) = q.iter_mut(world).find(|(p, _)| p.0 == me).expect("on the host");
        v.health.dead = dead;
        v.awaiting_respawn = dead;
    };
    // A key in the link pocket, another in the bay.
    let find = |host: &mut App| host.world_mut().resource_mut::<HostLoot>().give_for_test(me);
    let keys = |app: &App, id: &str| {
        let items = app.world().resource::<crate::stash::Stash>().items();
        items.iter().filter(|i| i.kind == ItemKind::Key(id.into())).count()
    };

    let count = |app: &App| app.world().resource::<crate::stash::Stash>().items().len();
    let (had, hosts) = (count(&client), count(&host));

    raid(&mut host, true);
    settle(&mut [&mut host, &mut client], 10);
    find(&mut host);
    settle(&mut [&mut host, &mut client], 10);
    dead(&mut host, true);
    settle(&mut [&mut host, &mut client], 30);
    assert_eq!((keys(&client, "pocket"), keys(&client, "bay")), (1, 0), "they fell: the pocket only");
    assert_eq!(count(&client), had + 1, "none of the kit");
    assert_eq!(count(&host), hosts, "not the host's");

    // The wreck holds the robot's own scrap, and a machine's lies beside it.
    let scrap = ItemKind::Material("scrap".into());
    let loot = host.world().resource::<HostLoot>();
    let wreck = loot.containers.iter().find(|c| c.look == ContainerLook::Wreck).expect("a wreck");
    assert!(wreck.grid.items.iter().any(|p| p.item.kind == scrap), "{:?}", wreck.grid.items);
    let drops = vec![vetf_sim::machines::drops::Drop { item: "scrap".into(), count: 3, salvage: false }];
    let at = wreck.pos;
    host.world_mut().spawn((
        vetf_net::machines::MachineMove { pos: at, ..Default::default() },
        vetf_net::machines::MachineWreck(drops),
    ));
    settle(&mut [&mut host, &mut client], 10);
    let world = host.world_mut();
    let mut q = world.query::<&WorldItem>();
    let laid: Vec<_> = q.iter(world).filter(|w| w.0.item.kind == scrap && w.0.pos.distance(at) < 1.5).collect();
    assert_eq!(laid.iter().map(|w| w.0.item.count).collect::<Vec<_>>(), [3]);

    // The next raid: out this time.
    dead(&mut host, false);
    settle(&mut [&mut host, &mut client], 10);
    find(&mut host);
    settle(&mut [&mut host, &mut client], 10);
    host.world_mut().resource_mut::<crate::raid::RaidOut>().0.insert(me);
    dead(&mut host, true);
    settle(&mut [&mut host, &mut client], 30);
    assert_eq!((keys(&client, "pocket"), keys(&client, "bay")), (2, 1), "out: all they found");
    let stash = client.world().resource::<crate::stash::Stash>();
    assert_eq!((stash.items().len(), stash.extracts), (had + 3, 1));

    // Time runs out on the host's own player: a raid without anything found.
    raid(&mut host, false);
    settle(&mut [&mut host, &mut client], 30);
    assert_eq!(count(&host), hosts);
    assert!(dir.join(crate::stash::FILE).is_file(), "saved");

    drop((host, client));
    let _ = std::fs::remove_dir_all(&dir);
    // SAFETY: as above.
    unsafe { std::env::remove_var("VETF_CONFIG_DIR") };
}

/// What a joined client packed onto the robot is what it carries in the raid; it is out of its stash while it is away,
/// and a death leaves only what was in the safe pocket.
#[test]
fn own_gear_goes_into_the_raid_and_is_lost_with_the_robot() {
    let _only_us = crate::user_config::TEST_CONFIG_DIR.lock().unwrap_or_else(|e| e.into_inner());
    let dir = std::env::temp_dir().join(format!("vetf_app_tests_own_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    // SAFETY: tests that touch VETF_CONFIG_DIR hold TEST_CONFIG_DIR while they run.
    unsafe { std::env::set_var("VETF_CONFIG_DIR", &dir) };

    let port = free_port();
    let cli = Cli { host: Some("range".into()), live: true, loot: true, port: Some(port), ..Cli::default() };
    let mut host = headless(cli);
    assert!(run(&mut [&mut host], 600, |a| state(a[0]) == AppState::InGame), "the host never got in game");
    let mut client = headless(Cli { join: Some(format!("127.0.0.1:{port}")), ..Cli::default() });
    assert!(run(&mut [&mut host, &mut client], 900, |a| state(a[1]) == AppState::InGame), "the client never joined");
    settle(&mut [&mut host, &mut client], 30);
    let (me, _) = client_player(&mut host, &mut client);

    let d = vetf_sim::GameData::embedded();
    let packed = crate::stash::sample(&d, true);
    let kinds = |inv: &vetf_sim::inventory::RaidInv| {
        let mut all: Vec<String> = inv
            .items()
            .iter()
            .filter(|(_, i)| !matches!(i.kind, ItemKind::Bag { .. }))
            .map(|(at, i)| format!("{at:?} {:?} {}", i.kind, i.count))
            .collect();
        all.sort();
        all
    };
    let kit = kinds(&packed.kit(&d));
    let stays = packed.items();
    assert!(kit.len() > 5, "a gun, its magazines, a heal and more: {kit:?}");
    *client.world_mut().resource_mut::<crate::stash::Stash>() = packed;

    let phase = |host: &mut App, phase: vetf_net::MatchPhase| {
        let world = host.world_mut();
        let mut q = world.query::<&mut MatchState>();
        q.iter_mut(world).for_each(|mut m| (m.settings.raid, m.phase) = (true, phase));
    };
    phase(&mut host, vetf_net::MatchPhase::Lobby);
    settle(&mut [&mut host, &mut client], 30);
    phase(&mut host, vetf_net::MatchPhase::Live);
    settle(&mut [&mut host, &mut client], 30);
    let world = client.world_mut();
    let mut q = world.query::<&PlayerInventory>();
    let inv = q.iter(world).find(|p| p.player == me).expect("the client's own");
    assert!(inv.own.is_some(), "in with their own gear");
    assert_eq!(kinds(&inv.inv), kit);
    let stash = client.world().resource::<crate::stash::Stash>();
    assert!(!vetf_sim::inventory::kit::packed(&stash.kit(&d)), "it is out of the stash");
    assert_eq!(stash.items(), stays);

    {
        let world = host.world_mut();
        let mut q = world.query::<(&PlayerId, &mut Vitals)>();
        let (_, mut v) = q.iter_mut(world).find(|(p, _)| p.0 == me).expect("on the host");
        (v.health.dead, v.awaiting_respawn) = (true, true);
    }
    settle(&mut [&mut host, &mut client], 30);
    let stash = client.world().resource::<crate::stash::Stash>();
    let pocket: Vec<String> = kit.iter().filter(|k| k.contains("Link")).cloned().collect();
    assert_eq!(kinds(&stash.kit(&d)), pocket);
    assert_eq!((stash.items(), stash.extracts), (stays, 0));

    drop((host, client));
    let _ = std::fs::remove_dir_all(&dir);
    // SAFETY: as above.
    unsafe { std::env::remove_var("VETF_CONFIG_DIR") };
}

/// The loot scanner (DIRECTION_LOG 89): a joined client is told only what its own scan reached or what is about in
/// arm's reach, never what is not in play or out of range, and a second scan straight after gets no answer. No
/// container says it is empty.
#[test]
fn a_scan_tells_a_client_only_what_it_reached() {
    let _only_us = crate::user_config::TEST_CONFIG_DIR.lock().unwrap_or_else(|e| e.into_inner());
    let dir = std::env::temp_dir().join(format!("vetf_app_tests_scan_{}", std::process::id()));
    // SAFETY: tests that touch VETF_CONFIG_DIR hold TEST_CONFIG_DIR while they run.
    unsafe { std::env::set_var("VETF_CONFIG_DIR", &dir) };

    let port = free_port();
    let cli = Cli { host: Some("range".into()), live: true, port: Some(port), ..Cli::default() };
    let mut host = headless(cli);
    assert!(run(&mut [&mut host], 600, |a| state(a[0]) == AppState::InGame), "the host never got in game");
    let mut client = headless(Cli { join: Some(format!("127.0.0.1:{port}")), ..Cli::default() });
    assert!(run(&mut [&mut host, &mut client], 900, |a| state(a[1]) == AppState::InGame), "the client never joined");
    {
        let world = host.world_mut();
        world.query::<&mut MatchState>().single_mut(world).unwrap().settings.raid = true;
    }
    settle(&mut [&mut host, &mut client], 30);
    let rules = host.world().resource::<super::LootRules>();
    assert!(rules.enabled && rules.scanner, "a raid has the scanner");

    let (me, at) = client_player(&mut host, &mut client);
    let boxes = [("near", 1.5), ("shut", -1.5), ("mid", 8.0), ("far", 60.0)];
    for (id, x) in boxes {
        host.world_mut().write_message(SpawnLoot {
            at: at + Vec3::new(x, 1.0, 0.0),
            yaw: 0.0,
            what: SpawnWhat::Box("crate".into()),
            id: id.into(),
        });
    }
    settle(&mut [&mut host, &mut client], 30);
    // which is which, by where it stands; the one at -1.5 is not in play
    let id_at = {
        let mut loot = host.world_mut().resource_mut::<HostLoot>();
        assert_eq!(loot.containers.len(), boxes.len());
        let ids = boxes.map(|(_, x)| {
            let near = |c: &&mut vetf_sim::inventory::world::Container| (c.pos.x - at.x - x).abs() < 1.0;
            let c = loot.containers.iter_mut().find(near).expect("laid");
            if x == -1.5 {
                c.keep_live(&[false]);
                c.pending = None;
            }
            c.id
        });
        ids
    };
    let [near, shut, mid, far] = id_at;
    settle(&mut [&mut host, &mut client], 30);
    assert_eq!(count::<WorldContainer>(&mut client, |c| c.empty), 0, "nothing says it is empty");
    let knows = |client: &App, id: u32| client.world().resource::<super::scanner::LootScan>().near(id, 0);
    assert!(knows(&client, near), "about in reach: the prompt shows without a scan");
    assert!(!knows(&client, shut) && !knows(&client, mid) && !knows(&client, far));

    super::scanner::ask_for_test(client.world_mut(), at);
    settle(&mut [&mut host, &mut client], 30);
    let mut found: Vec<u32> = super::scanner::found_for_test(client.world()).iter().map(|p| p.id).collect();
    found.sort_unstable();
    let mut want = vec![near, mid];
    want.sort_unstable();
    assert_eq!(found, want, "in play and in range (not {shut} or {far})");
    // again at once: the host does not answer
    super::scanner::ask_for_test(client.world_mut(), at);
    settle(&mut [&mut host, &mut client], 30);
    assert!(super::scanner::found_for_test(client.world()).is_empty(), "still resting");

    // the near one, opened and emptied, glows no more for them, but still opens
    {
        let data = host.world().resource::<Data>().0.clone();
        let mut loot = host.world_mut().resource_mut::<HostLoot>();
        loot.open_container(&data, me, near);
        loot.containers.iter_mut().find(|c| c.id == near).unwrap().grid.items.clear();
    }
    settle(&mut [&mut host, &mut client], 30);
    let data = host.world().resource::<Data>().0.clone();
    let loot = host.world().resource::<HostLoot>();
    let ids = |all: bool| -> Vec<u32> {
        loot.reached(me, at + Vec3::Y, data.scanner.range_m, all).iter().map(|p| p.id).collect()
    };
    assert!(!ids(false).contains(&near) && ids(true).contains(&near));
    assert!(ids(false).contains(&mid));

    drop((host, client));
    let _ = std::fs::remove_dir_all(&dir);
    // SAFETY: as above.
    unsafe { std::env::remove_var("VETF_CONFIG_DIR") };
}
