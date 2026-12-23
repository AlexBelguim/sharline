//! A capture job's stand-ins (`cast: (frames: [..], machines: [..])`, design/systems/CAPTURE_MODE.md): player frames
//! and machines put down in the level for a picture. Nobody hosts a capture, so these are plain local entities that
//! carry what the host would send (a player's place, look, loadout and health; a machine's place and status): the
//! game's own drawing picks them up and shows them as it shows any other player or machine (the body and its clips,
//! the flat frame look, the shield tank, the held gun; a machine's pieces, legs and sensor light). Nothing simulates them.

use super::job::{Cast, CastFrame, CastMachine};
use super::view::design_to_bevy;
use crate::AppState;
use crate::config::Data;
use bevy::prelude::*;
use vetf_net::machines::{MachineMove, MachineStatus, MachineTag};
use vetf_net::{MatchMode, PlayerId, PlayerInfo, PlayerItems, PlayerLoadout, PlayerLook, PlayerMove, PlayerWeapon};
use vetf_sim::machines::brain::{Act, Mind, Status};
use vetf_sim::movement::{MoveState, Stance};
use vetf_sim::throwable::{ThrowHand, ThrowStyle, Windup};

/// A stand-in (despawned before the next job's are put down).
#[derive(Component)]
pub struct CastMember;

/// Ids far from any real player's or machine's.
const FIRST_ID: u64 = 0xCA57_0000;

/// A compass heading (0 north, 90 east) as the game's yaw (about +Y, 0 facing -Z).
pub fn yaw_of(heading_deg: f32) -> f32 {
    -heading_deg.to_radians()
}

/// A machine's mind by name.
pub fn mind(name: Option<&str>) -> Result<Mind, String> {
    Ok(match name.map(|s| s.trim().to_ascii_lowercase()).as_deref() {
        None | Some("idle") => Mind::Idle,
        Some("suspicious") => Mind::Suspicious,
        Some("engaged") => Mind::Engaged,
        Some("searching") => Mind::Searching,
        Some("stunned") => Mind::Stunned,
        Some("destroyed") => Mind::Destroyed,
        Some(other) => {
            return Err(format!(
                "cast: unknown mind \"{other}\" (idle, suspicious, engaged, searching, stunned, destroyed)"
            ));
        }
    })
}

/// A machine's act by name.
pub fn act(name: Option<&str>) -> Result<Act, String> {
    Ok(match name.map(|s| s.trim().to_ascii_lowercase()).as_deref() {
        None | Some("none") => Act::None,
        Some("burst") => Act::BurstWindup,
        Some("melee") => Act::MeleeWindup,
        Some(other) => return Err(format!("cast: unknown act \"{other}\" (none, burst, melee)")),
    })
}

/// Checks a cast against the game's data (a job with a wrong one is refused before anything renders).
pub fn check(cast: &Cast, data: &vetf_sim::GameData) -> Result<(), String> {
    if let Some(id) = &cast.mission
        && crate::campaign::data().mission(id).is_none()
    {
        return Err(format!("cast: unknown mission \"{id}\""));
    }
    for f in &cast.frames {
        if data.frames.get(&f.frame).is_none() {
            let ids: Vec<&str> = data.frames.frames.iter().map(|f| f.id.as_str()).collect();
            return Err(format!("cast: unknown frame \"{}\" (one of: {})", f.frame, ids.join(", ")));
        }
        if let Some(w) = &f.weapon
            && data.weapon(w).is_none()
        {
            return Err(format!("cast: unknown weapon \"{w}\""));
        }
        if f.tank.is_some_and(|t| t > 4) {
            return Err("cast: tank is a grade, 0 to 4".into());
        }
        if f.refill.is_some_and(|r| !(1..=4).contains(&r.vial) || !(0.0..=1.0).contains(&r.at)) {
            return Err("cast: refill is a vial, 1 to 4, and how far through it is, 0 to 1".into());
        }
    }
    for m in &cast.machines {
        mind(m.mind.as_deref())?;
        act(m.act.as_deref())?;
    }
    Ok(())
}

/// Takes the last job's stand-ins away and puts this job's down.
pub fn place(world: &mut World, cast: &Cast) {
    let old: Vec<Entity> = world.query_filtered::<Entity, With<CastMember>>().iter(world).collect();
    for e in old {
        world.entity_mut(e).despawn();
    }
    world.insert_resource(crate::render::hit_bones::ShowHitboxes(cast.hitboxes));
    let scan = |s: &super::job::CastScan| (design_to_bevy(s.from.into()), s.t);
    let loot = cast.loot.as_ref().map(|l| (l.seed, l.scan.as_ref().map(scan)));
    crate::world_loot::scanner::lay_for_picture(world, loot);
    if cast.is_empty() {
        return;
    }
    if let Some(id) = &cast.mission {
        let mut state = vetf_net::campaign::CampaignState::default();
        state.run.mission = id.clone();
        world.spawn((CastMember, Name::new(format!("Cast mission {id}")), state, DespawnOnExit(AppState::InGame)));
    }
    let data = world.resource::<Data>().0.clone();
    for (i, f) in cast.frames.iter().enumerate() {
        frame(world, &data, FIRST_ID + i as u64, f);
    }
    for (i, f) in cast.frames.iter().enumerate() {
        if let Some(b) = &f.boss {
            crate::boss::view::pose(world, FIRST_ID + i as u64, FIRST_ID, b.hook.as_deref(), b.swing_s);
        }
    }
    for (i, m) in cast.machines.iter().enumerate() {
        machine(world, FIRST_ID + 0x1000 + i as u64, m);
    }
}

/// The hand of a throw held at `t.act` (`recover` ticks from a grenade's recovery on for `After`).
pub fn hand(t: &super::job::CastThrow, data: &vetf_sim::GameData) -> ThrowHand {
    use super::job::CastThrowAct::*;
    let ticks = |s: f32| vetf_sim::weapon::secs_to_ticks(s, data.net.tick_hz);
    let slash = &data.throwables.knife.slash;
    let mut h = ThrowHand { selected: Some(t.item), ..Default::default() };
    match t.act {
        Hold => {}
        Charge => h.charge_ticks = u16::MAX,
        Fire => h.windup = Some(Windup { kind: t.item, left: 0, style: ThrowStyle::Aimed, charge: u16::MAX }),
        After => (h.selected, h.recover) = (None, ticks(data.throwables.throw.recover_s * 0.8)),
        Stab => h.slash = ticks(slash.total_s - slash.hit_s),
    }
    h
}

fn frame(world: &mut World, data: &vetf_sim::GameData, id: u64, f: &CastFrame) {
    let mut choice = crate::server::default_choice(data);
    choice.frame = f.frame.clone();
    if let Some(w) = &f.weapon {
        choice.weapon = w.clone();
        choice.attachments.clear();
    }
    if let Some(t) = f.tank {
        choice.tank = vetf_sim::gear::TankChoice::new(t);
    }
    // the range's rules: every gun and every tank
    let mode = MatchMode::Range;
    // A body no loadout offers (a boss, his crew): any gun, on the baseline's frame, and the body goes on after the
    // checks, as in the match.
    let hidden = data.frames.get(&f.frame).is_some_and(|b| b.hidden);
    if hidden {
        choice.frame = data.frames.offered_or_default(vetf_sim::frame::STANDARD).into();
        choice.primary2 = None;
        choice.sidearm = None;
    }
    let build = if hidden { crate::server::crew_loadout } else { crate::server::loadout_from_choice };
    let loadout = match build(data, &choice, mode) {
        Ok(l) => l,
        Err(e) => {
            warn!("capture: cast frame {}: its loadout is refused ({e:?}); the frame's default instead", f.frame);
            let mut plain = crate::server::default_choice(data);
            plain.frame = f.frame.clone();
            match crate::server::loadout_from_choice(data, &plain, mode) {
                Ok(l) => l,
                Err(e) => {
                    warn!("capture: cast frame {} left out ({e:?})", f.frame);
                    return;
                }
            }
        }
    };
    let mut loadout = vetf_sim::player::Loadout { pack: f.pack.clone().unwrap_or_default(), ..loadout };
    if hidden {
        loadout.frame = f.frame.clone();
    }
    loadout.spares = [f.spares.0, f.spares.1].map(|g| data.shield.tank(g));
    let mut items = vetf_sim::items::ItemState::for_loadout(&loadout);
    if let Some(r) = f.refill
        && let Some(vial) = data.items.items.iter().position(|i| i.vial == r.vial)
    {
        // Nothing steps it, so the refill stays at its moment.
        const TOTAL: u16 = 1000;
        loadout.kit.push(vetf_sim::items::KitSlot { item: vial as u8, count: 1 });
        items.counts.push(1);
        items.using = Some(vetf_sim::items::ItemUse {
            slot: loadout.kit.len() as u8 - 1,
            zone: None,
            left: ((1.0 - r.at) * f32::from(TOTAL)) as u16,
            total: TOTAL,
        });
    }
    let yaw = yaw_of(f.heading_deg);
    let mut mv = MoveState::spawn(design_to_bevy(Vec3::from(f.at)), 0.0);
    if f.crouched {
        mv.stance = Stance::Crouch;
    }
    mv.vel = Quat::from_rotation_y(yaw) * Vec3::NEG_Z * f.speed;
    if let Some(t) = &f.throw {
        items.throw = hand(t, data);
    }
    let mut member = world.spawn((
        Name::new(format!("Cast {}", f.frame)),
        CastMember,
        PlayerId(id),
        PlayerInfo { name: f.frame.to_uppercase(), team: None, bot: true },
        PlayerMove(mv),
        PlayerLook { yaw, pitch: f.pitch_deg.to_radians() },
        PlayerWeapon(vetf_sim::weapon::WeaponState::new(data, &loadout.weapon)),
        PlayerItems(items),
        crate::server::fresh_vitals(data, &loadout, mode),
        PlayerLoadout(loadout),
        DespawnOnExit(AppState::InGame),
    ));
    if f.own {
        member.insert(lightyear::prelude::Controlled);
        // Our look, which a throw is worked out for (`render/throw_line.rs`).
        if let Some(mut control) = world.get_resource_mut::<crate::client::LocalControl>() {
            (control.yaw, control.pitch) = (yaw, f.pitch_deg.to_radians());
        }
    }
}

fn machine(world: &mut World, id: u64, m: &CastMachine) {
    let (Ok(mind), Ok(act)) = (mind(m.mind.as_deref()), act(m.act.as_deref())) else { return };
    let yaw = yaw_of(m.heading_deg);
    world.spawn((
        Name::new(format!("Cast {}", m.kind.label())),
        CastMember,
        MachineTag { id, kind: m.kind },
        MachineMove {
            pos: design_to_bevy(Vec3::from(m.at)),
            yaw,
            look: m.look_deg.to_radians(),
            crouch: m.crouch.clamp(0.0, 1.0),
        },
        MachineStatus(Status { mind, act, act_tick: 0, broken: m.broken, latch: None }),
        DespawnOnExit(AppState::InGame),
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_heading_is_a_yaw_about_up() {
        let north = Quat::from_rotation_y(yaw_of(0.0)) * Vec3::NEG_Z;
        let east = Quat::from_rotation_y(yaw_of(90.0)) * Vec3::NEG_Z;
        assert!(north.distance(design_to_bevy(Vec3::Y)) < 1e-5, "0 is north");
        assert!(east.distance(design_to_bevy(Vec3::X)) < 1e-5, "90 is east");
    }

    #[test]
    fn a_cast_is_checked_against_the_data() {
        let data = vetf_sim::GameData::embedded();
        let ok: Cast = ron::from_str(
            r#"(frames: [(frame: "android", at: (1, 2, 0), heading_deg: 90, tank: Some(3), refill: Some((vial: 2, at: 0.6)))],
                machines: [(kind: Hound, at: (0, 0, 0), mind: Some("engaged"), act: Some("burst"))])"#,
        )
        .unwrap();
        assert_eq!(check(&ok, &data), Ok(()));
        let mut bad = ok.clone();
        bad.frames[0].frame = "nobody".into();
        assert!(check(&bad, &data).unwrap_err().contains("unknown frame"));
        let mut bad = ok.clone();
        bad.machines[0].mind = Some("angry".into());
        assert!(check(&bad, &data).unwrap_err().contains("unknown mind"));
        let mut bad = ok.clone();
        bad.frames[0].refill = Some(crate::capture::job::CastRefill { vial: 5, at: 0.5 });
        assert!(check(&bad, &data).unwrap_err().contains("refill"));
        let mut bad = ok;
        bad.frames[0].tank = Some(9);
        assert!(check(&bad, &data).is_err());
    }
}
