//! FRONTLINE on the HUD (DIRECTION_LOG 50; `design/systems/FRONTLINE.md` "HUD"):
//! - the header (the score boxes' place, `hud::update_score`) reads [`header`]: the posts each side holds in the
//!   boxes, the clock (OVERTIME in overtime) over FRONTLINE and the live post's name;
//! - the front bar under it: a pip per post, A's end on the left, in the owners' colours; the live post larger, its
//!   meter filling in the colour of the team it leans to;
//! - in the live zone, a line under the crosshair: CAPTURING, CONTESTED, LOCKED 12 or LOSING;
//! - outside the active area, LINK WEAK with its countdown, then LINK LOST with the damage;
//! - a banner on every capture ("THE YARD TAKEN · FRONT MOVES", "LAST POST") and when overtime starts;
//! - the posts on the minimap and the full map ([`crate::minimap::MinimapObjectives`]).

use super::{chain, frontline, set_local_catch_up};
use crate::AppState;
use crate::hud::HudSafeArea;
use crate::minimap::{MinimapObjectives, Objective};
use crate::settings::Settings;
use crate::ui_kit::{self as kit, Face, UiFonts};
use bevy::prelude::*;
use lightyear::prelude::Controlled;
use vetf_net::*;
use vetf_sim::frontline::{FrontMap, FrontState, clock};
use vetf_sim::level::Team;

pub(super) fn build(app: &mut App) {
    app.init_resource::<FrontHud>().add_systems(
        Update,
        (attach, (update_bar, update_lines, update_banner, update_objectives))
            .chain()
            .run_if(in_state(AppState::InGame)),
    );
}

/// What the HUD remembers between frames: the captures it has bannered, overtime, and how long the local player has
/// been outside the active area.
#[derive(Resource, Debug, Default)]
struct FrontHud {
    captures: Option<u16>,
    overtime: bool,
    banner: Option<(String, f32)>,
    outside_s: f32,
}

/// The header's (posts we hold, posts they hold, title, subline) for a player of `mine` (`None`: a spectator, seen
/// as team A).
pub fn header(s: &FrontState, map: &FrontMap, mine: Option<Team>) -> (u32, u32, String, String) {
    let mine = mine.unwrap_or(Team::A);
    let held = |t: Team| (0..map.posts.len()).filter(|&i| s.owner(i) == Some(t)).count() as u32;
    let title = match s.overtime {
        Some(left) => format!("OVERTIME {}", clock(left)),
        None => clock(s.clock_s),
    };
    let live = &map.posts[s.live()].name;
    (held(mine), held(mine.other()), title, format!("FRONTLINE  /  {live}"))
}

/// The banner for a capture, as seen by a player of `mine`: the post taken, and LAST POST when the front now stands
/// on a team's last post.
pub fn capture_banner(s: &FrontState, map: &FrontMap, mine: Option<Team>) -> Option<String> {
    let c = s.last_capture?;
    let name = &map.posts[c.post as usize].name;
    if let Some(vetf_sim::frontline::FrontEnd::Won(_)) = s.end {
        return Some(format!("{name} TAKEN"));
    }
    let last = [Team::A, Team::B].into_iter().find(|t| map.last_post(*t) == s.live());
    Some(match last {
        Some(t) if Some(t) == mine => format!("{name} TAKEN · DEFEND YOUR LAST POST"),
        Some(_) => format!("{name} TAKEN · THEIR LAST POST"),
        None => format!("{name} TAKEN · FRONT MOVES"),
    })
}

/// The LINK WEAK line for `outside_s` seconds out of the active area (`None` inside it).
pub fn link_line(outside_s: Option<f32>, warn_s: f32, damage_per_s: f32) -> Option<String> {
    let t = outside_s?;
    Some(if t < warn_s {
        format!("LINK WEAK · RETURN TO THE FRONT · {}", (warn_s - t).ceil() as u32)
    } else {
        format!("LINK LOST · -{damage_per_s:.0} HP/S · RETURN TO THE FRONT")
    })
}

#[derive(Component)]
struct FrontBar;
#[derive(Component)]
struct Pip(usize);
#[derive(Component)]
struct PipFill(usize);
#[derive(Component)]
struct ZoneLine;
#[derive(Component)]
struct LinkWarning;
#[derive(Component)]
struct FrontBanner;

const PIP: (f32, f32) = (22.0, 8.0);
const LIVE_PIP: (f32, f32) = (40.0, 12.0);
const MAX_PIPS: usize = 7;

fn attach(
    mut commands: Commands,
    fonts: Res<UiFonts>,
    area: Query<Entity, With<HudSafeArea>>,
    have: Query<(), With<FrontBar>>,
) {
    if !have.is_empty() {
        return;
    }
    let Some(area) = area.iter().next() else { return };
    let bar = commands
        .spawn((
            FrontBar,
            Node {
                position_type: PositionType::Absolute,
                top: px(40),
                width: percent(100),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                column_gap: px(6),
                ..default()
            },
            Visibility::Hidden,
            Pickable::IGNORE,
            ChildOf(area),
        ))
        .id();
    for i in 0..MAX_PIPS {
        commands.spawn((
            Pip(i),
            Node { width: px(PIP.0), height: px(PIP.1), display: Display::None, ..default() },
            BackgroundColor(kit::TEXT_HI.with_alpha(0.3)),
            ChildOf(bar),
            children![(
                PipFill(i),
                Node { width: percent(0), height: percent(100), ..default() },
                BackgroundColor(Color::NONE)
            )],
        ));
    }
    let line = |top: f32| Node {
        position_type: PositionType::Absolute,
        top: percent(top),
        width: percent(100),
        justify_content: JustifyContent::Center,
        ..default()
    };
    let text = |size: f32, color: Color| (fonts.text("", Face::Display, 700, size, color, 0.08), TextLayout::no_wrap());
    commands.spawn((
        ZoneLine,
        line(54.0),
        Visibility::Hidden,
        Pickable::IGNORE,
        ChildOf(area),
        children![text(18.0, kit::TEXT_HI)],
    ));
    commands.spawn((
        LinkWarning,
        line(60.0),
        Visibility::Hidden,
        Pickable::IGNORE,
        ChildOf(area),
        children![text(20.0, kit::BAD)],
    ));
    commands.spawn((
        FrontBanner,
        line(18.0),
        Visibility::Hidden,
        Pickable::IGNORE,
        ChildOf(area),
        children![text(28.0, kit::TEXT_HI)],
    ));
}

/// The match's front and its map, with the local player's team, if the match is FRONTLINE.
fn front<'a>(
    matches: &'a Query<(&MatchState, &FrontlineState)>,
) -> Option<(&'a MatchState, FrontState, &'static FrontMap)> {
    let (m, s) = matches.iter().next()?;
    chain(&m.map).filter(|_| m.mode.is_frontline()).map(|c| (m, s.0, c))
}

#[allow(clippy::type_complexity)]
fn update_bar(
    matches: Query<(&MatchState, &FrontlineState)>,
    me: Query<&PlayerInfo, With<Controlled>>,
    settings: Res<Settings>,
    mut bars: Query<&mut Visibility, With<FrontBar>>,
    mut pips: Query<(&Pip, &mut Node, &mut BackgroundColor), Without<PipFill>>,
    mut fills: Query<(&PipFill, &mut Node, &mut BackgroundColor), Without<Pip>>,
) {
    let f = front(&matches);
    let shown = f.is_some();
    for mut v in &mut bars {
        let want = if shown { Visibility::Inherited } else { Visibility::Hidden };
        if *v != want {
            *v = want;
        }
    }
    let Some((_, s, map)) = f else {
        set_local_catch_up(0);
        return;
    };
    let mine = me.iter().next().and_then(|i| i.team);
    set_local_catch_up(mine.map_or(0, |t| s.catch_up(t, map, frontline())));
    let (ally, enemy) = settings.team_colors();
    let colour = |t: Option<Team>| match t {
        None => kit::TEXT_HI.with_alpha(0.3),
        Some(t) if Some(t) == mine || (mine.is_none() && t == Team::A) => ally,
        Some(_) => enemy,
    };
    for (p, mut node, mut bg) in &mut pips {
        let on = p.0 < map.posts.len();
        let live = p.0 == s.live();
        let (w, h) = if live { LIVE_PIP } else { PIP };
        let display = if on { Display::Flex } else { Display::None };
        if node.display != display || node.width != px(w) || node.height != px(h) {
            node.display = display;
            node.width = px(w);
            node.height = px(h);
        }
        let c = if live { kit::BG0.with_alpha(0.8) } else { colour(s.owner(p.0)) };
        if bg.0 != c {
            bg.0 = c;
        }
    }
    for (p, mut node, mut bg) in &mut fills {
        let live = p.0 == s.live() && p.0 < map.posts.len();
        let k = if live { s.meter.abs() / vetf_sim::frontline::METER_FULL } else { 0.0 };
        if node.width != percent(k * 100.0) {
            node.width = percent(k * 100.0);
        }
        let c = if s.lock_s > 0.0 { kit::TEXT_HI.with_alpha(0.35) } else { colour(s.leaning()) };
        if bg.0 != c {
            bg.0 = c;
        }
    }
}

/// Show `line` on the line nodes `roots` (their text child), hidden when `None`; `color` recolours it.
fn set_line<F: bevy::ecs::query::QueryFilter>(
    roots: &mut Query<(&mut Visibility, &Children), F>,
    texts: &mut Query<(&mut Text, &mut TextColor)>,
    line: Option<String>,
    color: Option<Color>,
) {
    for (mut vis, kids) in roots.iter_mut() {
        let want = if line.is_some() { Visibility::Inherited } else { Visibility::Hidden };
        if *vis != want {
            *vis = want;
        }
        for k in kids.iter() {
            if let Ok((mut t, mut c)) = texts.get_mut(k) {
                let s = line.clone().unwrap_or_default();
                if t.0 != s {
                    t.0 = s;
                }
                if let Some(color) = color
                    && c.0 != color
                {
                    c.0 = color;
                }
            }
        }
    }
}

#[allow(clippy::type_complexity)]
fn update_lines(
    time: Res<Time>,
    matches: Query<(&MatchState, &FrontlineState)>,
    me: Query<(&PlayerInfo, &PlayerMove, &Vitals), With<Controlled>>,
    mut hud: ResMut<FrontHud>,
    mut zone_roots: Query<(&mut Visibility, &Children), (With<ZoneLine>, Without<LinkWarning>)>,
    mut link_roots: Query<(&mut Visibility, &Children), (With<LinkWarning>, Without<ZoneLine>)>,
    mut texts: Query<(&mut Text, &mut TextColor)>,
) {
    let f = front(&matches).filter(|(m, s, _)| m.phase == MatchPhase::Live && s.end.is_none());
    let me = me.iter().next().filter(|(.., v)| !v.health.dead);
    let (zone, link) = match (f, me) {
        (Some((_, s, map)), Some((info, mv, _))) => {
            let post = &map.posts[s.live()];
            let zone = info
                .team
                .filter(|_| post.contains(mv.0.pos, frontline().capture.zone_height_m))
                .map(|t| s.zone_line(t))
                .filter(|l| !l.is_empty());
            let outside = !map.in_area(mv.0.pos, s.live());
            if outside {
                hud.outside_s += time.delta_secs();
            } else {
                hud.outside_s = 0.0;
            }
            let a = frontline().active_area;
            (zone, link_line(outside.then_some(hud.outside_s), a.warn_s, a.damage_per_s))
        }
        _ => {
            hud.outside_s = 0.0;
            (None, None)
        }
    };
    let pulse = kit::BAD.with_alpha(0.65 + 0.35 * (time.elapsed_secs() * 5.0).sin().abs());
    set_line(&mut zone_roots, &mut texts, zone, None);
    set_line(&mut link_roots, &mut texts, link, Some(pulse));
}

#[allow(clippy::type_complexity)]
fn update_banner(
    time: Res<Time>,
    matches: Query<(&MatchState, &FrontlineState)>,
    me: Query<&PlayerInfo, With<Controlled>>,
    mut hud: ResMut<FrontHud>,
    mut roots: Query<(&mut Visibility, &Children), With<FrontBanner>>,
    mut texts: Query<(&mut Text, &mut TextColor)>,
) {
    let Some((_, s, map)) = front(&matches) else {
        *hud = FrontHud::default();
        set_line(&mut roots, &mut texts, None, None);
        return;
    };
    let mine = me.iter().next().and_then(|i| i.team);
    // A capture since the last frame (the first sight of the front banners nothing).
    if hud.captures.is_some_and(|c| c != s.captures)
        && let Some(line) = capture_banner(&s, map, mine)
    {
        hud.banner = Some((line, 3.0));
    }
    hud.captures = Some(s.captures);
    if s.overtime.is_some() && !hud.overtime && s.end.is_none() {
        hud.banner = Some(("OVERTIME · THE NEXT CAPTURE WINS".into(), 3.0));
    }
    hud.overtime = s.overtime.is_some();
    let line = match &mut hud.banner {
        Some((text, left)) => {
            *left -= time.delta_secs();
            (*left > 0.0).then(|| text.clone())
        }
        None => None,
    };
    if line.is_none() {
        hud.banner = None;
    }
    set_line(&mut roots, &mut texts, line, None);
}

fn update_objectives(
    matches: Query<(&MatchState, &FrontlineState)>,
    modes: Query<&MatchState>,
    me: Query<&PlayerInfo, With<Controlled>>,
    settings: Res<Settings>,
    mut objectives: ResMut<MinimapObjectives>,
) {
    let Some((_, s, map)) = front(&matches) else {
        // The campaign marks its own objectives (`campaign::hud`).
        if !objectives.0.is_empty() && !modes.iter().next().is_some_and(|m| m.mode.is_campaign()) {
            objectives.0.clear();
        }
        return;
    };
    let mine = me.iter().next().and_then(|i| i.team);
    let (ally, enemy) = settings.team_colors();
    let want: Vec<Objective> = map
        .posts
        .iter()
        .enumerate()
        .map(|(i, p)| Objective {
            at: p.centre(),
            label: p.name.clone(),
            color: match s.owner(i) {
                None => kit::TEXT_HI,
                Some(t) if Some(t) == mine || (mine.is_none() && t == Team::A) => ally,
                Some(_) => enemy,
            },
        })
        .collect();
    if objectives.0 != want {
        objectives.0 = want;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vetf_sim::frontline::{Capture, FrontEnd};

    fn state() -> (FrontState, &'static FrontMap) {
        let map = chain("harbour_front").unwrap();
        (FrontState::start(map, frontline(), 900.0), map)
    }

    #[test]
    fn the_header_counts_posts_from_your_side() {
        let (mut s, map) = state();
        assert_eq!(header(&s, map, Some(Team::A)), (2, 2, "15:00".into(), "FRONTLINE  /  THE YARD".into()));
        s.live = 3;
        assert_eq!(header(&s, map, Some(Team::A)).0, 3);
        assert_eq!(header(&s, map, Some(Team::B)).0, 1);
        s.overtime = Some(65.0);
        assert_eq!(header(&s, map, None).2, "OVERTIME 1:05");
    }

    #[test]
    fn banners_name_the_post_and_a_last_stand() {
        let (mut s, map) = state();
        assert_eq!(capture_banner(&s, map, Some(Team::A)), None);
        s.last_capture = Some(Capture { post: 2, team: Team::A });
        s.live = 3;
        assert_eq!(capture_banner(&s, map, Some(Team::A)).unwrap(), "THE YARD TAKEN · FRONT MOVES");
        s.last_capture = Some(Capture { post: 3, team: Team::A });
        s.live = 4;
        assert_eq!(capture_banner(&s, map, Some(Team::B)).unwrap(), "THE BLOCK TAKEN · DEFEND YOUR LAST POST");
        assert_eq!(capture_banner(&s, map, Some(Team::A)).unwrap(), "THE BLOCK TAKEN · THEIR LAST POST");
        s.last_capture = Some(Capture { post: 4, team: Team::A });
        s.end = Some(FrontEnd::Won(Team::A));
        assert_eq!(capture_banner(&s, map, Some(Team::A)).unwrap(), "THE SHIP TAKEN");
    }

    #[test]
    fn the_link_warns_then_hurts() {
        assert_eq!(link_line(None, 3.0, 25.0), None);
        assert_eq!(link_line(Some(0.2), 3.0, 25.0).unwrap(), "LINK WEAK · RETURN TO THE FRONT · 3");
        assert_eq!(link_line(Some(3.5), 3.0, 25.0).unwrap(), "LINK LOST · -25 HP/S · RETURN TO THE FRONT");
    }
}
