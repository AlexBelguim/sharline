//! OPALINE's extraction raid as builder markers (`build_mode::Placements`) the extraction code can read: the drop-pod
//! points (MAP.md section 9, `opaline.ron` `insertion`) and the four extracts (section 8, `opaline.ron` `extracts`).
//! Container and loot spots are in `game/assets/maps/opaline/loot.ron`.

use super::data::OpalineData;
use crate::build_mode::{ExtractMarker, ExtractParameters, Placements, SpawnMarker};

/// Where the pods face: the atrium, the ship's middle.
const MIDDLE: (f32, f32) = (158.0, 60.0);

/// The extract's kind and parameters, as the builder's markers say them.
fn kind_of(id: &str, data: &OpalineData) -> (&'static str, ExtractParameters) {
    match id {
        // the helipad beam: switched on at its console, warm-up by the power mode, then live for 30 s
        "X1" => (
            "condition",
            ExtractParameters {
                condition: Some("helipad_beam".into()),
                duration_seconds: Some(30.0),
                ..Default::default()
            },
        ),
        // a working lifeboat (port side below the jam angle)
        "X2" => ("condition", ExtractParameters { condition: Some("lifeboat".into()), ..Default::default() }),
        // the tender: aboard when it casts off
        "X3" => (
            "timed",
            ExtractParameters {
                opens_at_seconds: Some(data.tender.first_arrive_s as f64),
                duration_seconds: Some(data.tender.dwell_s as f64),
                ..Default::default()
            },
        ),
        // the funnel uplink: a Receiver Coil, and the power on BEAM
        _ => (
            "item",
            ExtractParameters {
                required_item: Some("receiver_coil".into()),
                condition: Some("power_beam".into()),
                ..Default::default()
            },
        ),
    }
}

/// The extraction placements: every drop pod a spawn (mode `extraction`, grouped by its zone) and every extract.
pub fn placements() -> Placements {
    let data = OpalineData::get();
    let mut p = Placements::empty(super::MAP_ID);
    for ins in &data.insertion {
        for (k, q) in ins.pods.iter().enumerate() {
            let yaw = (MIDDLE.1 - q.1).atan2(MIDDLE.0 - q.0).to_degrees();
            p.spawns.push(SpawnMarker {
                id: format!("{}_{}", ins.id, k + 1),
                position: [q.0 as f64, q.1 as f64, q.2 as f64],
                yaw_deg: yaw as f64,
                mode: "extraction".into(),
                team: None,
                group: Some(ins.id.clone()),
                locked: true,
            });
        }
    }
    for e in &data.extracts {
        let (kind, parameters) = kind_of(&e.id, data);
        p.extracts.push(ExtractMarker {
            id: e.id.clone(),
            name: e.name.clone(),
            position: [e.at.0 as f64, e.at.1 as f64, e.at.2 as f64],
            yaw_deg: 0.0,
            shape: "sphere".into(),
            radius_m: e.radius_m as f64,
            size_m: None,
            kind: kind.into(),
            parameters,
            mode: "extraction".into(),
            locked: true,
        });
    }
    p
}
