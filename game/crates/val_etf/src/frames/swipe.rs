//! SCRAP CLAW's claw swipe in a match (DIRECTION_LOG 30; the rules and numbers are `vetf_sim::claw`, the claw's look
//! is `render/claw.rs`).
//!
//! - **The key:** Melee (`settings`, a default key of its own) rides on the input for one tick
//!   (`InputFrame::melee`); the player's tick runs the swipe ([`vetf_sim::claw::ClawState`] in the replicated
//!   `PlayerItems`: the owner predicts it, everyone sees it). On other frames the key does nothing.
//! - **The host** ([`host_swipes`], in the resolve chain): when a swipe lands (`server::simulate_authoritative` sends a
//!   [`ClawSwiped`]), it rewinds the other players to where the swiper saw them (the swiper's interpolation delay, as
//!   lightyear reports it with their inputs; at most `max_rewind_s`, like a shot claim) and hits the nearest enemy in
//!   the swipe's reach and arc: its damage through that zone's halo arc first and then health, the swiper's hit
//!   marker, the victim's damage indicator, and a kill (cause CLAW) on the swiper's account.
//! - **Sounds** ([`claw_sounds`]): a hydraulic hiss when a swipe starts (your own, and another robot's where it
//!   stands) and the claw's whoosh when yours lands. Placeholders: copies of the hatch's hiss and the knife's whoosh
//!   under the claw's own names (`sounds.ron`), so real sounds drop in.

use crate::AppState;
use crate::config::{CurrentLevel, Data};
use crate::server::{PlayerDied, ServerPlayer, hostile, takes_damage};
use crate::shared::LocalPlayerEvents;
use crate::sound::{Play, Sfx, cue};
use bevy::prelude::*;
use lightyear::prelude::*;
use std::collections::HashMap;
use vetf_net::*;
use vetf_sim::claw::{SwipeHit, rewound_targets, swipe_target, view_tick};
use vetf_sim::data::{Core, Ruleset};
use vetf_sim::grenade::blast_hit;
use vetf_sim::level::Team;

pub struct SwipePlugin;

impl Plugin for SwipePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, claw_sounds.run_if(in_state(AppState::InGame)));
    }
}

/// The recap's word for a claw swipe (the death screen prints it as it is).
pub const CLAW: &str = "claw";

/// A claw swipe landed on the host this tick (`server::simulate_authoritative`): who, from where, looking where, and
/// the host's tick it landed on.
#[derive(Message, Debug, Clone, Copy)]
pub struct ClawSwiped {
    pub attacker: Entity,
    pub team: Option<Team>,
    pub eye: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub tick: u32,
}

/// A player as the host's swipes see them.
type SwipeTarget<'a> =
    (Entity, &'a PlayerId, &'a PlayerInfo, &'a PlayerLoadout, &'a mut Vitals, &'a PlayerMove, &'a mut ServerPlayer);

/// How far behind the host's tick a player sees the others (ticks, fractional): the interpolation delay lightyear
/// sends with their inputs (`InterpolationDelay` on their link); none for the host's own player and the bots.
pub fn delay_ticks(delay: Option<&InterpolationDelay>) -> f32 {
    delay.map_or(0.0, |d| d.delay.tick_diff() as f32 + d.delay.overstep().to_f32())
}

/// Host, each tick after the shot claims: every swipe that landed meets the nearest enemy where its swiper saw them,
/// and hurts them (only while shots hurt, and not under spawn protection).
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub(crate) fn host_swipes(
    data: Res<Data>,
    level: Option<Res<CurrentLevel>>,
    time: Res<Time>,
    matches: Query<&MatchState>,
    mut swipes: MessageReader<ClawSwiped>,
    delays: Query<&InterpolationDelay>,
    mut players: Query<SwipeTarget>,
    mut damage: Query<&mut MessageSender<DamageTaken>>,
    mut confirms: Query<&mut MessageSender<HitConfirm>>,
    mut deaths: MessageWriter<PlayerDied>,
) {
    let Some(level) = level else {
        swipes.clear();
        return;
    };
    let m = matches.iter().next();
    let hurts = m.is_none_or(|m| takes_damage(m.phase));
    let rules = m.map_or(Ruleset::FULL, |m| m.rules);
    let now = time.elapsed_secs_f64();
    for s in swipes.read() {
        let Ok((_, attacker, _, lo, _, _, sp)) = players.get(s.attacker) else { continue };
        let Some(claw) = lo.0.frame(&data).claw() else { continue };
        let (attacker, link, spec) = (attacker.0, sp.link, claw.swipe);
        // Where the swiper saw everyone (lag compensation, as a hitscan claim's).
        let view = view_tick(&data, s.tick, delay_ticks(delays.get(link).ok()));
        let targets = {
            let victims: Vec<(u64, &vetf_sim::hitbox::PoseHistory)> = players
                .iter()
                .filter(|(_, id, info, _, v, ..)| id.0 != attacker && !v.health.dead && hostile(s.team, info.team))
                .map(|(_, id, .., sp)| (id.0, &sp.history))
                .collect();
            rewound_targets(&victims, view)
        };
        let Some(hit) = swipe_target(&data, &level, &spec, (s.eye, s.yaw, s.pitch), &targets) else { continue };
        let ctx = Ctx { data: &data, rules, hurts, now };
        claw_player(&ctx, s, attacker, &hit, &spec.damage, &mut players, (&mut damage, &mut confirms), &mut deaths);
    }
}

/// What every swipe this tick shares.
struct Ctx<'a> {
    data: &'a vetf_sim::GameData,
    rules: Ruleset,
    /// Damage counts (a live match).
    hurts: bool,
    now: f64,
}

/// A swipe on a player: an enemy takes the swipe's damage on the zone it met, through that arc first like a blast;
/// the swiper gets the hit marker and the kill (cause CLAW), the victim the damage indicator. Nobody takes anything
/// while shots do not hurt, nor under spawn protection.
#[allow(clippy::too_many_arguments)]
fn claw_player(
    c: &Ctx,
    s: &ClawSwiped,
    attacker: u64,
    hit: &SwipeHit,
    table: &vetf_sim::ZoneTable<f32>,
    players: &mut Query<SwipeTarget>,
    (damage, confirms): (&mut Query<&mut MessageSender<DamageTaken>>, &mut Query<&mut MessageSender<HitConfirm>>),
    deaths: &mut MessageWriter<PlayerDied>,
) {
    let attacker_link = players.get(s.attacker).map(|p| p.6.link).ok();
    let Some((e, id, _, lo, mut v, _, mut sp)) = players.iter_mut().find(|p| p.1.0 == hit.victim) else { return };
    if !c.hurts || v.health.dead || v.protected_s > 0.0 {
        return;
    }
    let zone = hit.zone;
    let spec = lo.0.halo;
    let Vitals { health, halo, wounds, .. } = &mut *v;
    let out = blast_hit(zone, table[zone], &c.data.weapons.spill_to_torso, &spec, halo, health);
    wounds.sync(health, &c.rules);
    if out.to_hp > 0.0 && spec.core != Some(Core::Phase) {
        wounds.tag_slow_s = c.data.combat.wounded.tag_slow_s;
    }
    sp.last_attacker = Some(s.attacker);
    let record = Hit {
        shooter: attacker,
        victim: id.0,
        victim_life: sp.life.number,
        weapon: CLAW,
        zone,
        shield: out.absorbed,
        health: out.to_hp,
        range_m: hit.dist,
        from: s.eye,
        at_s: c.now,
    };
    sp.life.took(&record);
    if let Ok(mut tx) = damage.get_mut(sp.link) {
        tx.send::<ReliableChannel>(DamageTaken { from: s.eye, zone, shield: out.absorbed > 0.0 });
    }
    if out.died {
        deaths.write(PlayerDied { victim: e, killer: Some(s.attacker), zone: Some(zone), cause: DeathCause::Claw });
    }
    let kind = if out.died {
        HitKind::Kill
    } else if out.absorbed > 0.0 && out.to_hp <= 0.0 {
        HitKind::Shield
    } else {
        HitKind::Health
    };
    let confirm = HitConfirm {
        victim: id.0,
        zone,
        kind,
        shield_broke: out.shield_broke,
        seq: u32::MAX,
        point: hit.point,
        pellets: 1,
        tier: HitConfirm::shield_tier(spec.tiers[zone], out.absorbed),
    };
    if let Some(mut tx) = attacker_link.and_then(|l| confirms.get_mut(l).ok()) {
        tx.send::<ReliableChannel>(confirm);
    }
    if let Ok((.., v, _, mut asp)) = players.get_mut(s.attacker) {
        asp.life.dealt(&record);
        asp.recap_due |= v.health.dead;
    }
}

// ---------------------------------------------------------------------------------------------- sounds

/// The claw's sounds: your own swipe's hiss when it starts and its whoosh when it lands (not spatial), and the hiss of
/// another robot's swipe where it stands (a new swipe is its replicated swipe count going up).
fn claw_sounds(
    mut own: MessageReader<LocalPlayerEvents>,
    others: Query<(Entity, &PlayerItems, &PlayerMove), Without<Controlled>>,
    mut seen: Local<HashMap<Entity, u16>>,
    mut sfx: Sfx,
) {
    for e in own.read() {
        if e.events.claw.started {
            sfx.play(Play::new(cue::CLAW_HISS));
        }
        if e.events.claw.swiped {
            sfx.play(Play::new(cue::CLAW_SWIPE));
        }
    }
    for (e, items, mv) in &others {
        let count = items.0.claw.count;
        if seen.insert(e, count).is_some_and(|before| before != count) && items.0.claw.swipe.is_some() {
            sfx.play(Play::new(cue::CLAW_HISS).at(Some(mv.0.eye_pos())));
        }
    }
    seen.retain(|e, _| others.contains(*e));
}
