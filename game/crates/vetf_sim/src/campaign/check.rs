//! The campaign's data check (`design/systems/CAMPAIGN.md` 7.2), as the loot check does for loot: run on every
//! mission file by `cargo test`, and on load ([`shapes`]: the parts that need no map or game data).
//!
//! It refuses an unknown prop, place, role, radio line, intel item, mover, script, wave or spawn list; a stage with no
//! required objective; an objective that needs a later one (or one of another stage); duplicate ids; a mission with no
//! extract (DEFEND STATION); a mission no chapter lists. [`against_game`] adds the guns and parts (`weapons.ron`,
//! `attachments.ron`); [`on_level`] the map: every point on its floor and inside its bounds, not inside anything, and no
//! enemy spawn point that can see the drop zone.

use super::CampaignData;
use super::file::*;
use crate::level::Level;
use glam::Vec3;

/// The checks that need neither the map nor the game's data. `Err` lists every problem found.
pub fn shapes(d: &CampaignData) -> Result<(), String> {
    let mut bad: Vec<String> = Vec::new();
    let c = &d.campaign;
    for diff in Difficulty::ALL {
        if !c.difficulty.contains_key(&diff) {
            bad.push(format!("campaign.ron: no difficulty {}", diff.label()));
        }
    }
    if c.players.min == 0 || c.players.min > c.players.max {
        bad.push("campaign.ron: players min 1 and at most max".into());
    }
    if c.max_alive == 0 {
        bad.push("campaign.ron: max_alive at least 1".into());
    }
    if c.drop.pod.step_out_s >= c.drop.fall_s || crate::royale::landing::PodFall::new(&c.drop.pod_spec()).is_none() {
        bad.push(
            "campaign.ron: the drop's pod cannot fall and brake in fall_s (less height, or a longer fall_s)".into(),
        );
    }
    for ch in &c.chapters {
        for id in &ch.missions {
            // A chapter may list missions not built yet; the built ones must be listed.
            let _ = id;
        }
    }
    let o = &d.objectives;
    let nums = [
        o.zone.above_m,
        o.interact.reach_m,
        o.hold.full_s,
        o.carry.move_mult,
        o.carry.reset_s,
        o.carry.reach_m,
        o.defend.warm_s,
        o.defend.window_s,
        o.defend.radius_m,
        o.defend.pad_m,
        o.intel.reach_m,
    ];
    if nums.iter().any(|x| !x.is_finite() || *x <= 0.0) {
        bad.push("objectives.ron: every reach, time, radius and multiplier above 0".into());
    }
    for (id, m) in &d.missions {
        bad.extend(mission(d, id, m));
    }
    if bad.is_empty() { Ok(()) } else { Err(bad.join("; ")) }
}

/// One mission's own consistency (`shapes` runs it on every mission).
pub fn mission(d: &CampaignData, key: &str, m: &MissionFile) -> Vec<String> {
    let mut bad = Vec::new();
    let mut say = |s: String| bad.push(format!("missions/{}: {s}", m.id));
    if key != m.id {
        say(format!("its id is not its name ({key})"));
    }
    if !d.campaign.chapters.iter().any(|c| c.missions.contains(&m.id)) {
        say("no chapter lists it".into());
    }
    if !d.campaign.loaner_kits.contains_key(&m.kit) {
        say(format!("unknown LOANER kit {}", m.kit));
    }
    let mut ids: Vec<&str> = m.props.iter().map(|p| p.id.as_str()).collect();
    ids.extend(m.places.keys().map(String::as_str));
    let mut sorted = ids.clone();
    sorted.sort();
    if sorted.windows(2).any(|w| w[0] == w[1]) {
        say("a prop and a place (or two of either) share an id".into());
    }
    let point = |id: &str| m.point(id).is_some();
    for (mv, _) in &m.movers {
        if crate::movers::scripts_of(&m.map, mv).is_some_and(|s| s.is_empty()) {
            say(format!("{} has no mover {mv}", m.map));
        }
    }
    let script_ok = |mover: &str, script: &str| {
        crate::movers::scripts_of(&m.map, mover).is_none_or(|s| s.iter().any(|(n, _)| *n == script))
    };
    let all_obj: Vec<&str> = m.objectives().map(|(_, o)| o.id.as_str()).collect();
    let mut seen_obj: Vec<&str> = Vec::new();
    for o in all_obj.iter() {
        if seen_obj.contains(o) {
            say(format!("two objectives are called {o}"));
        }
        seen_obj.push(o);
    }
    let tags: Vec<&str> = m
        .waves
        .iter()
        .flat_map(|(w, wave)| std::iter::once(w.as_str()).chain(wave.spawns.iter().filter_map(|s| s.tag.as_deref())))
        .collect();
    let mut extract = false;
    for st in &m.stages {
        if !st.objectives.iter().any(|o| !o.optional) {
            say(format!("stage {} has no required objective", st.id));
        }
        for (k, o) in st.objectives.iter().enumerate() {
            for n in &o.needs {
                match st.objectives.iter().position(|x| x.id == *n) {
                    Some(j) if j < k => {}
                    Some(_) => say(format!("{} needs {n}, which comes after it", o.id)),
                    None => say(format!("{} needs {n}, not an earlier objective of its stage", o.id)),
                }
            }
            match &o.kind {
                ObjectiveKind::Interact { target, .. } => {
                    if !point(target) {
                        say(format!("{}: unknown target {target}", o.id));
                    }
                }
                ObjectiveKind::Hold { mover: Some(mv), .. } => {
                    if crate::movers::scripts_of(&m.map, mv).is_some_and(|s| s.is_empty()) {
                        say(format!("{}: {} has no mover {mv}", o.id, m.map));
                    }
                }
                ObjectiveKind::Carry { from, to, .. } => {
                    if !point(from) || !point(to) {
                        say(format!("{}: unknown place {from} or {to}", o.id));
                    }
                }
                ObjectiveKind::DefendStation { station, .. } => {
                    extract = true;
                    if !m.prop(station).is_some_and(|p| p.prop == PropKind::BeamPad) {
                        say(format!("{}: {station} is not a beam pad", o.id));
                    }
                }
                ObjectiveKind::Survive { waves, .. } => {
                    for w in waves {
                        if !m.waves.contains_key(w) {
                            say(format!("{}: unknown wave {w}", o.id));
                        }
                    }
                }
                ObjectiveKind::Intel { ids } => {
                    for i in ids {
                        if !d.intel.items.contains_key(i) || !m.intel.iter().any(|s| s.id == *i) {
                            say(format!("{}: intel {i} is not in intel.ron or not placed", o.id));
                        }
                    }
                }
                ObjectiveKind::Do(Deed::Search(id)) => {
                    if m.loot_box(id).is_none() {
                        say(format!("{}: unknown loot box {id}", o.id));
                    }
                }
                _ => {}
            }
        }
        for (t, actions) in &st.on {
            match t {
                Trigger::OnObjective(id, _) if !all_obj.contains(&id.as_str()) => {
                    say(format!("stage {}: a trigger on unknown objective {id}", st.id))
                }
                Trigger::OnMover(mv, _) if !m.movers.contains_key(mv) => {
                    say(format!("stage {}: a trigger on mover {mv}, which the mission does not set up", st.id))
                }
                Trigger::OnKilled(tag, _) | Trigger::OnWorn(tag, _) if !tags.contains(&tag.as_str()) => {
                    say(format!("stage {}: unknown enemy tag {tag}", st.id))
                }
                _ => {}
            }
            for a in actions {
                match a {
                    Action::Radio(l) if !d.radio.lines.contains_key(l) => say(format!("unknown radio line {l}")),
                    Action::Spawn(w) if !m.waves.contains_key(w) => say(format!("unknown wave {w}")),
                    Action::Despawn(t) | Action::Finish(t) if !tags.contains(&t.as_str()) => {
                        say(format!("unknown enemy tag {t}"))
                    }
                    Action::StartMover(mv, s) if !m.movers.contains_key(mv) || !script_ok(mv, s) => {
                        say(format!("unknown mover {mv} or script {s}"))
                    }
                    Action::PauseMover(mv) | Action::ResumeMover(mv) if !m.movers.contains_key(mv) => {
                        say(format!("unknown mover {mv}"))
                    }
                    Action::Objective(id, _) if !all_obj.contains(&id.as_str()) => {
                        say(format!("an action on unknown objective {id}"))
                    }
                    Action::Intel(i) if !d.intel.items.contains_key(i) => say(format!("unknown intel {i}")),
                    _ => {}
                }
            }
        }
    }
    if !extract {
        say("no extract (a DEFEND STATION objective)".into());
    }
    for (w, wave) in &m.waves {
        for s in &wave.spawns {
            if !d.campaign.roles.contains_key(&s.role) {
                say(format!("wave {w}: unknown role {}", s.role));
            }
            if s.at.is_empty() || s.at.iter().any(|l| !m.spawn_points.get(l).is_some_and(|v| !v.is_empty())) {
                say(format!("wave {w}: an unknown or empty spawn point list"));
            }
            match &s.behaviour {
                Behaviour::Attack(id) if !all_obj.contains(&id.as_str()) => {
                    say(format!("wave {w}: attacks unknown objective {id}"))
                }
                Behaviour::GuardTag(t) if !tags.contains(&t.as_str()) => {
                    say(format!("wave {w}: guards unknown tag {t}"))
                }
                _ => {}
            }
        }
    }
    for i in &m.intel {
        if !d.intel.items.contains_key(&i.id) {
            say(format!("intel {} is not in intel.ron", i.id));
        }
    }
    bad
}

/// The guns and parts the kits and roles name exist (`weapons.ron`, `attachments.ron`); no gun is hidden (the host
/// refuses a hidden gun: it is out of the game for now).
pub fn against_game(d: &CampaignData, game: &crate::GameData) -> Vec<String> {
    let mut bad = Vec::new();
    for (id, k) in &d.campaign.loaner_kits {
        for w in std::iter::once(&k.weapon).chain(k.sidearm.as_ref()) {
            if game.weapon(w).is_none_or(|w| w.hidden) {
                bad.push(format!("campaign.ron: kit {id}: unknown gun {w}"));
            }
        }
        for a in &k.attachments {
            if game.attachment(a).is_none() {
                bad.push(format!("campaign.ron: kit {id}: unknown part {a}"));
            }
        }
        if k.tank > crate::shield::GRADES {
            bad.push(format!("campaign.ron: kit {id}: no tank of grade {}", k.tank));
        }
    }
    for m in d.missions.values() {
        for b in m.loot.iter().flat_map(|l| &l.boxes) {
            if !game.inventory.containers.keys().any(|k| b.kind.contains(k.as_str())) {
                bad.push(format!("missions/{}: loot box {}: unknown kind {}", m.id, b.id, b.kind));
            }
            for g in b.items.iter().filter(|g| !game.inventory.grant_ok(g, game)) {
                bad.push(format!("missions/{}: loot box {}: {:?} is not a real item", m.id, b.id, g.item));
            }
        }
    }
    for (id, r) in &d.campaign.roles {
        let own_gun = r.machine.is_none() && r.crew.is_none();
        for g in r.carries.iter().filter(|g| !game.inventory.grant_ok(g, game)) {
            bad.push(format!("campaign.ron: role {id}: {:?} is not a real item", g.item));
        }
        for w in std::iter::once(&r.weapon).chain(r.sidearm.as_ref()).filter(|_| own_gun) {
            if game.weapon(w).is_none_or(|w| w.hidden) {
                bad.push(format!("campaign.ron: role {id}: unknown gun {w}"));
            }
        }
        if !(r.health_mult.is_finite() && r.health_mult > 0.0) {
            bad.push(format!("campaign.ron: role {id}: health_mult above 0"));
        }
    }
    bad
}

/// The mission's points on its map: each on walkable floor (a frame dropped from 0.5 m above lands within 0.6 m of it), inside
/// the level's bounds (above its kill plane), not inside anything; and no enemy spawn point in sight of the drop zone.
pub fn on_level(m: &MissionFile, level: &Level) -> Vec<String> {
    let mut bad = Vec::new();
    let half = Vec3::new(0.32, 0.9, 0.32);
    let grounded = |name: &str, p: P3, bad: &mut Vec<String>| {
        let at = bevy(p);
        // from half a metre up (indoors too: a frame fits under a room's ceiling) down past the point
        let c = at + Vec3::Y * (half.y + 0.5);
        let t = level.world.trace_box(c, c - Vec3::Y * 2.5, half);
        if !t.hit() || t.start_solid {
            bad.push(format!("missions/{}: {name} at {p:?} has no floor under it", m.id));
            return;
        }
        let feet = t.end.y - half.y;
        if (feet - at.y).abs() > 0.6 || t.normal.y < 0.7 {
            bad.push(format!("missions/{}: {name} at {p:?} is not on the floor (floor at {feet:.2})", m.id));
        }
        if feet < level.kill_y {
            bad.push(format!("missions/{}: {name} at {p:?} is below the map", m.id));
        }
    };
    // Props stand where their art goes; places and spawn points are where frames stand.
    for (name, p) in &m.places {
        grounded(name, *p, &mut bad);
    }
    for (list, pts) in &m.spawn_points {
        for p in pts {
            grounded(&format!("spawn point {list}"), *p, &mut bad);
        }
    }
    for b in m.loot.iter().flat_map(|l| &l.boxes) {
        grounded(&format!("loot box {}", b.id), b.at, &mut bad);
    }
    for i in &m.intel {
        grounded(&format!("intel {}", i.id), i.at, &mut bad);
    }
    for (k, p) in m.drop.points(4, 3.0).into_iter().enumerate() {
        // back to the design frame: Bevy (x, y, z) is design (x, -z, y)
        grounded(&format!("drop point {k}"), (p.x, -p.z, p.y), &mut bad);
    }
    for pr in &m.props {
        let c = bevy(pr.at);
        let t = level.world.trace_box(c + Vec3::Y * 1.0, c - Vec3::Y * 0.6, Vec3::splat(0.1));
        if !t.hit() || t.start_solid {
            bad.push(format!("missions/{}: prop {} at {:?} does not stand on the floor", m.id, pr.id, pr.at));
        }
    }
    // A wave enemy must not appear in plain sight of the squad's drop.
    let eye = Vec3::Y * 1.6;
    let drop = m.drop.points(5, 4.0);
    for (list, pts) in m.spawn_points.iter().filter(|(l, _)| !m.in_plain_sight.contains(l)) {
        for p in pts {
            let a = bevy(*p) + eye;
            if drop.iter().any(|q| level.world.line_of_sight(a, *q + eye)) {
                bad.push(format!("missions/{}: spawn point {list} {p:?} can see the drop zone", m.id));
            }
        }
    }
    bad
}
