//! Which markers the minimap and the full map show, where and how: a pure function of a [`Snapshot`] of the match,
//! so the rules are tested without a window. The views (`view.rs`) draw what [`specs`] returns.
//!
//! The rule that matters: **an enemy is never a marker**. Other players show only as teammates (the same side, in a
//! mode with sides), as a free-for-all bounty (already revealed through walls), or as a gunfire ping (an enemy's
//! unsuppressed shot within the ping radius, `vetf_sim::minimap::ping_for`).

use bevy::prelude::*;
use vetf_sim::level::Team;
use vetf_sim::minimap::{
    MinimapBounds, MinimapData, ProfileRules, Shape, WidgetFrame, clockwise_from_up, ping_alpha, plane,
};

/// A mode's objectives or zones to mark (a capture point, a zone that closes in). None of today's modes has one;
/// a mode that does fills this and the minimap and full map show each as a ring (and its label on the full map).
#[derive(Resource, Debug, Clone, Default, PartialEq)]
pub struct MinimapObjectives(pub Vec<Objective>);

#[derive(Debug, Clone, PartialEq)]
pub struct Objective {
    pub at: Vec3,
    pub label: String,
    pub color: Color,
}

/// Which widget a marker is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ViewKind {
    Mini,
    Full,
}

/// The marker icons (`game/assets/ui/minimap/<name>.png`, white, tinted).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MapIcon {
    Arrow,
    Dot,
    Ring,
    Extract,
    Spawn,
    Bounty,
    Cone,
}

impl MapIcon {
    pub const ALL: [MapIcon; 7] =
        [MapIcon::Arrow, MapIcon::Dot, MapIcon::Ring, MapIcon::Extract, MapIcon::Spawn, MapIcon::Bounty, MapIcon::Cone];

    pub fn file(self) -> &'static str {
        match self {
            MapIcon::Arrow => "arrow",
            MapIcon::Dot => "dot",
            MapIcon::Ring => "ring",
            MapIcon::Extract => "extract",
            MapIcon::Spawn => "spawn",
            MapIcon::Bounty => "bounty",
            MapIcon::Cone => "cone",
        }
    }
}

/// What a marker stands for (one entity per key and view).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Key {
    Cone,
    Me,
    Player(u64),
    Name(u64),
    Ping(u64),
    PingRing(u64),
    Extract(usize),
    ExtractName(usize),
    Spawn(u8),
    Bounty(u64),
    North,
    Poi(usize),
    Objective(usize),
    ObjectiveName(usize),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Glyph {
    Icon(MapIcon),
    Text(String),
}

/// One marker: where (widget units, -1..1 edge to edge, y down), turned how far clockwise, how big (px at 1080p),
/// in what colour, and (labels) how far below the point.
#[derive(Debug, Clone, PartialEq)]
pub struct Spec {
    pub key: Key,
    pub glyph: Glyph,
    pub n: Vec2,
    pub angle: f32,
    pub size: f32,
    pub color: Color,
    pub dy: f32,
}

/// You.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Me {
    pub id: u64,
    pub pos: Vec3,
    pub yaw: f32,
    pub team: Option<Team>,
}

/// Another player as this client knows them.
#[derive(Debug, Clone, PartialEq)]
pub struct Other {
    pub id: u64,
    pub name: String,
    pub team: Option<Team>,
    pub pos: Vec3,
    pub yaw: f32,
    pub dead: bool,
    /// On a revealed kill streak bounty (`StreakRules::reveal_for`).
    pub bounty: bool,
}

/// An extract: where, and whether it is open (always open; the others open on a timer, a fee or a condition).
#[derive(Debug, Clone, PartialEq)]
pub struct ExtractMark {
    pub name: String,
    pub at: Vec3,
    pub open: bool,
}

/// What the markers are made from this frame.
#[derive(Debug, Clone, PartialEq)]
pub struct Snapshot {
    pub rules: ProfileRules,
    /// The mode has sides (team deathmatch; the extraction mode's squads later).
    pub teams: bool,
    pub me: Option<Me>,
    pub others: Vec<Other>,
    /// Gunfire pings: shooter, where, age and life (s).
    pub pings: Vec<(u64, Vec3, f32, f32)>,
    pub extracts: Vec<ExtractMark>,
    /// Each side's spawn area (the middle of its spawn points).
    pub spawns: Vec<(Team, Vec3)>,
    pub objectives: Vec<Objective>,
}

/// How one widget lays the map out.
#[derive(Debug, Clone, Copy)]
pub struct Layout<'a> {
    pub kind: ViewKind,
    pub bounds: &'a MinimapBounds,
    pub frame: WidgetFrame,
    pub shape: Shape,
    /// Markers beyond the edge ride the rim this far inside it (widget units).
    pub inset: f32,
    /// Marker sizes times this.
    pub scale: f32,
    pub north_up: bool,
}

/// The colours: ally and enemy follow TEAM COLOURS, the rest `minimap.ron`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Palette {
    pub ally: Color,
    pub enemy: Color,
    pub you: Color,
    pub extract: Color,
    pub extract_closed: Color,
    pub bounty: Color,
    pub north: Color,
    pub label: Color,
}

/// The same side, in a mode with sides (as `render::friend_foe::is_ally`).
pub fn is_ally(teams: bool, mine: Option<Team>, theirs: Option<Team>) -> bool {
    teams && mine.is_some() && mine == theirs
}

fn team_index(t: Team) -> u8 {
    match t {
        Team::A => 0,
        Team::B | Team::C => 1,
    }
}

/// Every marker of `s` on the widget `l`, in draw order (later on top).
pub fn specs(s: &Snapshot, l: &Layout, look: &MinimapData, pal: &Palette) -> Vec<Spec> {
    let m = &look.markers;
    let k = l.scale;
    let full = l.kind == ViewKind::Full;
    let mut out = Vec::new();
    // Where a world point shows, and whether it was pulled in to the rim (the minimap); the full map shows what is
    // on its picture. `ride`: a point beyond the edge rides the rim (else it is not shown).
    let place = |p: Vec3, ride: bool| -> Option<(Vec2, bool)> {
        let n = l.frame.n_of_world(l.bounds, plane(p));
        if full {
            return (n.x.abs() <= 1.0 && n.y.abs() <= 1.0).then_some((n, false));
        }
        let (c, clamped) = l.shape.clamp(n, l.inset);
        (!clamped || ride).then_some((c, clamped))
    };
    let arrow_angle = |yaw: f32| clockwise_from_up(l.frame.facing(l.bounds, yaw));
    let label = |key: Key, text: &str, n: Vec2, below: f32, color: Color| Spec {
        key,
        glyph: Glyph::Text(text.to_uppercase()),
        n,
        angle: 0.0,
        size: m.name_font_px * k,
        color,
        dy: below,
    };
    let me_team = s.me.and_then(|me| me.team);

    if s.rules.spawn_zones && s.teams {
        for (team, at) in &s.spawns {
            let Some((n, _)) = place(*at, false) else { continue };
            let color = if Some(*team) == me_team { pal.ally } else { pal.enemy };
            let size = m.spawn_px * k;
            out.push(Spec {
                key: Key::Spawn(team_index(*team)),
                glyph: Glyph::Icon(MapIcon::Spawn),
                n,
                angle: 0.0,
                size,
                color: color.with_alpha(0.8),
                dy: 0.0,
            });
        }
    }
    if full {
        for (i, poi) in l.bounds.pois.iter().enumerate() {
            let n = l.frame.n_of_uv(l.bounds.uv(Vec2::from_array(poi.at)));
            if n.x.abs() <= 1.0 && n.y.abs() <= 1.0 {
                out.push(label(Key::Poi(i), &poi.name, n, 9.0 * k, pal.label));
            }
        }
    }
    for (i, o) in s.objectives.iter().enumerate() {
        let Some((n, _)) = place(o.at, true) else { continue };
        let size = m.spawn_px * k;
        out.push(Spec {
            key: Key::Objective(i),
            glyph: Glyph::Icon(MapIcon::Ring),
            n,
            angle: 0.0,
            size,
            color: o.color,
            dy: 0.0,
        });
        if full {
            out.push(label(Key::ObjectiveName(i), &o.label, n, size * 0.6, o.color));
        }
    }
    if s.rules.extracts {
        for (i, e) in s.extracts.iter().enumerate() {
            let Some((n, _)) = place(e.at, true) else { continue };
            let size = m.extract_px * k;
            let color = if e.open { pal.extract } else { pal.extract_closed };
            out.push(Spec {
                key: Key::Extract(i),
                glyph: Glyph::Icon(MapIcon::Extract),
                n,
                angle: 0.0,
                size,
                color,
                dy: 0.0,
            });
            if full {
                out.push(label(Key::ExtractName(i), &e.name, n, size * 0.6, color));
            }
        }
    }
    if s.rules.gunfire_pings {
        for (shooter, at, age, life) in &s.pings {
            let alpha = ping_alpha(*age, *life);
            if alpha <= 0.0 {
                continue;
            }
            let Some((n, _)) = place(*at, true) else { continue };
            let t = (*age / life.max(1e-3)).clamp(0.0, 1.0);
            let ring = (m.ping_px + (m.ping_ring_px - m.ping_px) * t) * k;
            out.push(Spec {
                key: Key::PingRing(*shooter),
                glyph: Glyph::Icon(MapIcon::Ring),
                n,
                angle: 0.0,
                size: ring,
                color: pal.enemy.with_alpha(alpha * (1.0 - t) * 0.9),
                dy: 0.0,
            });
            out.push(Spec {
                key: Key::Ping(*shooter),
                glyph: Glyph::Icon(MapIcon::Dot),
                n,
                angle: 0.0,
                size: m.ping_px * k,
                color: pal.enemy.with_alpha(alpha),
                dy: 0.0,
            });
        }
    }
    let me_id = s.me.map(|me| me.id);
    if s.rules.bounty {
        for o in s.others.iter().filter(|o| o.bounty && !o.dead && Some(o.id) != me_id) {
            let Some((n, _)) = place(o.pos, false) else { continue };
            out.push(Spec {
                key: Key::Bounty(o.id),
                glyph: Glyph::Icon(MapIcon::Bounty),
                n,
                angle: 0.0,
                size: m.bounty_px * k,
                color: pal.bounty,
                dy: 0.0,
            });
        }
    }
    if s.rules.teammates {
        for o in s.others.iter().filter(|o| !o.dead && Some(o.id) != me_id && is_ally(s.teams, me_team, o.team)) {
            let Some((n, clamped)) = place(o.pos, true) else { continue };
            let size = m.ally_px * k;
            out.push(Spec {
                key: Key::Player(o.id),
                glyph: Glyph::Icon(MapIcon::Arrow),
                n,
                angle: arrow_angle(o.yaw),
                size,
                color: pal.ally,
                dy: 0.0,
            });
            let close = s.me.is_some_and(|me| plane(me.pos).distance(plane(o.pos)) <= m.ally_name_m);
            if full || (close && !clamped) {
                out.push(label(Key::Name(o.id), &o.name, n, size * 0.7, pal.ally));
            }
        }
    }
    if let Some(me) = s.me
        && let Some((n, _)) = place(me.pos, true)
    {
        let angle = arrow_angle(me.yaw);
        let size = m.self_px * k;
        out.push(Spec {
            key: Key::Cone,
            glyph: Glyph::Icon(MapIcon::Cone),
            n,
            angle,
            size: size * 5.0,
            color: pal.you.with_alpha(0.28),
            dy: 0.0,
        });
        out.push(Spec { key: Key::Me, glyph: Glyph::Icon(MapIcon::Arrow), n, angle, size, color: pal.you, dy: 0.0 });
    }
    if !full && !l.north_up {
        // north rides the rim, wherever the view has turned it
        let dir = l.frame.facing(l.bounds, 0.0);
        let (n, _) = l.shape.clamp(dir * 2.0, l.inset);
        out.push(Spec {
            key: Key::North,
            glyph: Glyph::Text("N".into()),
            n,
            angle: 0.0,
            size: m.name_font_px * k,
            color: pal.north,
            dy: -m.name_font_px * k * 0.65,
        });
    }
    out
}
