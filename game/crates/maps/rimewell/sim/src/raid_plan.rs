//! RIMEWELL's raid: its adapter from the map's data (spawns, extracts, the breaker) to a [`RaidPlan`] and its gate (the
//! extract kinds only the map can answer). `vetf_sim::raid::plan_for` finds it through the map registry
//! ([`super::DEF`]).
//!
//! The insertion zones; X1/X2 always, X3 after a core pull (its switch is raid.ron's), X4 FULL power, X5 a RELAY FUSE
//! each; the breaker wired here.

use std::sync::OnceLock;
use vetf_sim::level::{Level, Team};
use vetf_sim::raid::maps::{v3, zoned};
use vetf_sim::raid::switches::{SwitchDef, SwitchKind, SwitchLog};
use vetf_sim::raid::{ExtractDef, ExtractKind, Gate, RaidPlan, World};

pub const RIMEWELL_BREAKER: &str = "rw_breaker";

fn rimewell_data() -> &'static super::data::Data {
    static D: OnceLock<super::data::Data> = OnceLock::new();
    D.get_or_init(super::data::Data::embedded)
}

/// The plan before raid.ron.
pub fn plan(_: &Level) -> RaidPlan {
    rimewell_plan()
}

fn rimewell_plan() -> RaidPlan {
    use super::data::{Breaker, ExtractKind as K, Side};
    let d = rimewell_data();
    let mut p = RaidPlan::new(super::MAP_ID);
    let zones: Vec<String> = d.features.insertion.iter().map(|z| z.id.clone()).collect();
    p.spawns = zoned(super::spawns(), &zones, 4);
    for e in &d.features.extracts {
        let mut x = ExtractDef::new(&e.id, &e.name, v3(e.at), e.radius_m);
        x.for_side = e.for_side.map(|s| match s {
            Side::Sea => Team::A,
            Side::Land => Team::B,
        });
        x.kind = match e.kind {
            K::Always => ExtractKind::Always,
            // the core pull's numbers and switch are raid.ron's
            K::AfterCorePull => ExtractKind::Switch { switch: "rw_core_pull".into(), delay_s: 0.0, open_s: None },
            K::StationPower => ExtractKind::PowerGated,
            K::RelayFuse => ExtractKind::Item { item: "relay_fuse".into(), warm_up_s: 0.0, open_s: 0.0, each: true },
        };
        x.requires_upgrade = e.requires_upgrade.clone();
        p.extracts.push(x);
    }
    let b = super::layout::BREAKER;
    let mut breaker = SwitchDef::new(
        RIMEWELL_BREAKER,
        "STATION BREAKER",
        "Throw the breaker",
        b,
        2.0,
        d.power.hold_s,
        SwitchKind::Toggle,
    );
    breaker.cooldown_s = d.power.cooldown_s;
    breaker.start_on = d.power.start == Breaker::Full;
    p.switches.push(breaker);
    p.gate = rimewell_gate;
    p
}

/// The tick rate the breaker's log is kept in (its `PowerLog` counts ticks).
pub(crate) const POWER_HZ: f32 = 60.0;

/// The station's breaker log from the raid's switch log.
pub fn rimewell_power(log: &SwitchLog, t: f32) -> super::power::PowerState {
    use super::data::Breaker;
    use super::power::{PowerLog, Throw};
    let tick = |s: f32| (s * POWER_HZ).round().max(0.0) as u32;
    let throws = log
        .presses(RIMEWELL_BREAKER, t)
        .map(|e| Throw { tick: tick(e.at_s), to: if e.on { Breaker::Full } else { Breaker::Off } })
        .collect();
    let log = PowerLog { throws };
    // the lifts follow the same log (`scripted_at` has only the tick)
    super::movers::set_power_log(log.clone());
    log.state_at(tick(t), POWER_HZ, &rimewell_data().power)
}

/// X4 (PowerGated): open once FULL power has warmed it up.
fn rimewell_gate(x: &ExtractDef, t: f32, w: &World) -> Gate {
    match x.kind {
        ExtractKind::PowerGated => Gate::open(rimewell_power(w.switches, t).x4 == super::power::X4::Open),
        _ => Gate::SHUT,
    }
}
