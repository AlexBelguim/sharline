//! What a player sees of the battle royale beyond the HUD (DIRECTION_LOG 40):
//! - the camera ([`RoyaleCam`], which `render::update_camera` takes over from the player's eye): high over the map
//!   while the pick runs; chasing your own pod down through the drop and holding at its door until the frame steps
//!   out; behind another robot while you spectate;
//! - spectating: once you are out, SPECTATE on the death screen (a player who joined during the match watches at once)
//!   follows the robots still standing, your killer first; left and right click switch;
//! - the end board: the winner, your place, kills and time survived, the placings, and the clock back to the lobby.

use super::{CamPose, DropClock, RoyaleCam, royale};
use crate::AppState;
use crate::config::{CurrentLevel, Data};
use crate::screens::Screens;
use crate::ui_kit::{self as kit, Face, UiFonts};
use bevy::prelude::*;
use lightyear::prelude::Controlled;
use vetf_net::*;
use vetf_sim::input::view_dir;
use vetf_sim::royale::circle::clock;
use vetf_sim::royale::landing::PodFall;

pub(super) fn build(app: &mut App) {
    app.init_resource::<Spectate>()
        .add_systems(OnEnter(AppState::InGame), |mut s: ResMut<Spectate>| *s = Spectate::default())
        .add_systems(
            Update,
            (follow_spectate, switch_target, camera.before(crate::render::UpdateCameraSet))
                .chain()
                .run_if(in_state(AppState::InGame)),
        )
        .add_systems(
            Update,
            (attach_boards, update_spectate_line, update_end_board).chain().run_if(in_state(AppState::InGame)),
        );
}

/// Spectating in a battle royale: on, and whom.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq)]
pub struct Spectate {
    pub on: bool,
    pub target: Option<u64>,
}

/// The death screen's countdown, title and note for a robot that is out: its place of the robots that dropped.
pub fn out_lines(seat: &RoyaleSeat, s: &RoyaleState) -> (String, String, String) {
    let note = "WATCH THE ROBOTS STILL STANDING · CLICK, ENTER OR SPACE".to_string();
    match seat.placement {
        0 => ("-".into(), "OUT".into(), note),
        p => (format!("#{p}"), format!("OUT · #{p} OF {}", s.entrants), note),
    }
}

/// Whether the local player is out of this match (fell, or joined during it).
fn out_of_match(seat: Option<&RoyaleSeat>, v: &Vitals, s: &RoyaleState) -> bool {
    v.health.dead
        && matches!(s.stage, RoyaleStage::Fight | RoyaleStage::Over)
        && seat.is_none_or(|seat| !seat.entrant || seat.placement > 0)
}

/// Spectating starts with SPECTATE (`death.rs`) or at once for a player who joined during the match, and ends with
/// the match.
fn follow_spectate(
    matches: Query<&MatchState>,
    states: Query<&RoyaleState>,
    me: Query<(&Vitals, Option<&RoyaleSeat>), With<Controlled>>,
    mut spectate: ResMut<Spectate>,
) {
    let m = matches.iter().next();
    let s = states.iter().next();
    let (Some(m), Some(s), Some((v, seat))) = (m, s, me.iter().next()) else {
        if *spectate != Spectate::default() {
            *spectate = Spectate::default();
        }
        return;
    };
    let out = m.mode.is_royale() && m.phase != MatchPhase::Lobby && out_of_match(seat, v, s);
    if !out {
        if *spectate != Spectate::default() {
            *spectate = Spectate::default();
        }
        return;
    }
    // A late joiner has no death screen: straight to watching.
    if seat.is_none_or(|s| !s.entrant) && !spectate.on {
        spectate.on = true;
    }
}

/// The robots one can watch, in order: standing entrants, by id.
fn watchable<'a>(players: impl Iterator<Item = (&'a PlayerId, &'a Vitals, Option<&'a RoyaleSeat>)>) -> Vec<u64> {
    let mut ids: Vec<u64> = players
        .filter(|(_, v, seat)| !v.health.dead && seat.is_some_and(|s| s.entrant && s.placement == 0))
        .map(|(id, ..)| id.0)
        .collect();
    ids.sort_unstable();
    ids
}

/// The next (or previous) robot to watch after `current` (the first when there is none or it is gone).
pub fn cycle(ids: &[u64], current: Option<u64>, forward: bool) -> Option<u64> {
    if ids.is_empty() {
        return None;
    }
    let Some(i) = current.and_then(|c| ids.iter().position(|x| *x == c)) else { return Some(ids[0]) };
    let n = ids.len();
    Some(ids[if forward { (i + 1) % n } else { (i + n - 1) % n }])
}

/// Keep a living target (the killer first), and left / right click or the arrow keys switch.
fn switch_target(
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    screens: Res<Screens>,
    death: Res<crate::death::DeathState>,
    players: Query<(&PlayerId, &Vitals, Option<&RoyaleSeat>), Without<Controlled>>,
    mut spectate: ResMut<Spectate>,
) {
    if !spectate.on {
        return;
    }
    let ids = watchable(players.iter());
    let gone = spectate.target.is_none_or(|t| !ids.contains(&t));
    if gone {
        let killer = death.recap.as_ref().and_then(|r| r.killer).filter(|k| ids.contains(k));
        spectate.target = killer.or_else(|| cycle(&ids, None, true));
    }
    if !screens.is_empty() {
        return;
    }
    let next = mouse.just_pressed(MouseButton::Left) || keys.just_pressed(KeyCode::ArrowRight);
    let back = mouse.just_pressed(MouseButton::Right) || keys.just_pressed(KeyCode::ArrowLeft);
    if next || back {
        spectate.target = cycle(&ids, spectate.target, next);
    }
}

/// Where a chase camera sits behind a pod `t` seconds into its fall (or at its door once down), and where it looks.
pub fn pod_cam(fall: &PodFall, step_out_m: f32, step_s: f32, landing: Vec3, t: f32, facing: Vec3) -> (Vec3, Vec3) {
    let pod = fall.position(landing, t);
    let front = fall.door_dir();
    let side = Vec3::Y.cross(front);
    let dt = t - fall.fall_s();
    let approach = ease((dt + 2.5) / 1.5);
    let exit = ease((dt / step_s.max(0.01) - 0.18) / 0.82);
    let chase = pod + front * 16.0 + Vec3::Y * 9.0;
    let wide = landing + front * 4.0 + side * 4.5 + Vec3::Y * 2.4;
    let door = landing + front * step_out_m.max(1.5) + Vec3::Y * 1.6;
    let eye = chase.lerp(wide, approach).lerp(door, exit);
    let focus = pod + (fall.heading() * 40.0).lerp(Vec3::Y * 1.45, approach);
    // Rotate around the open side. Interpolating aim points would look straight through the hinge.
    let look = Transform::from_translation(eye).looking_at(focus, Vec3::Y).rotation;
    let out = Transform::default().looking_to(facing, Vec3::Y).rotation;
    (eye, eye + look.slerp(out, exit) * Vec3::NEG_Z * eye.distance(focus).max(10.0))
}

pub(crate) fn ease(x: f32) -> f32 {
    let u = x.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// The camera for this frame: the pick's overview, the pod's chase cam, or the spectate cam; none while playing.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn camera(
    data: Res<Data>,
    level: Option<Res<CurrentLevel>>,
    clock_: Res<DropClock>,
    spectate: Res<Spectate>,
    matches: Query<&MatchState>,
    states: Query<&RoyaleState>,
    me: Query<(&Vitals, Option<&RoyaleSeat>), With<Controlled>>,
    players: Query<(&PlayerId, &PlayerMove, &PlayerLook, &Vitals), Without<Controlled>>,
    mut cam: ResMut<RoyaleCam>,
) {
    // The campaign drives the same camera itself (`campaign::pods`).
    if matches.iter().next().is_some_and(|m| m.mode.is_campaign()) {
        return;
    }
    let want = (|| {
        let m = matches.iter().next().filter(|m| m.mode.is_royale() && m.phase != MatchPhase::Lobby)?;
        let s = states.iter().next()?;
        let (v, seat) = me.iter().next()?;
        let r = royale();
        let fov = 80.0;
        let look = |from: Vec3, at: Vec3| CamPose {
            transform: Transform::from_translation(from).looking_at(at, Vec3::Y),
            fov_deg: fov,
        };
        match s.stage {
            RoyaleStage::Pick if seat.is_some_and(|s| s.entrant) => {
                let c = s.circle.now.centre;
                let centre = Vec3::new(c.x, 0.0, c.y);
                Some(look(centre + Vec3::new(0.0, 420.0, 380.0), centre))
            }
            RoyaleStage::Drop => {
                let landing = seat.filter(|s| s.entrant).and_then(|s| s.landing)?;
                let fall = PodFall::new(&r.drop)?;
                let (from, at) =
                    pod_cam(&fall, r.drop.step_out_m, r.drop.step_out_s, landing, clock_.t, fall.door_dir());
                Some(look(from, at))
            }
            _ if spectate.on && v.health.dead && m.phase != MatchPhase::Lobby => {
                let target = spectate.target?;
                let (_, mv, l, tv) = players.iter().find(|(id, ..)| id.0 == target)?;
                if tv.health.dead {
                    return None;
                }
                let eye = mv.0.eye_pos();
                let dir = view_dir(l.yaw, l.pitch);
                let (_, right) = vetf_sim::input::yaw_basis(l.yaw);
                let want = eye - dir * 3.2 + Vec3::Y * 0.5 + right * 0.6;
                let at = match &level {
                    Some(level) => crate::render::clear_view_eye(&level.world, eye, want, 0.18),
                    None => want,
                };
                let rotation = Quat::from_euler(EulerRot::YXZ, l.yaw, l.pitch, 0.0);
                let _ = &data;
                Some(CamPose { transform: Transform { translation: at, rotation, ..default() }, fov_deg: fov })
            }
            _ => None,
        }
    })();
    if cam.0 != want {
        cam.0 = want;
    }
}

#[derive(Component)]
struct SpectateLine;
#[derive(Component)]
struct EndBoard;
#[derive(Component)]
struct EndTitle;
#[derive(Component)]
struct EndSub;
#[derive(Component)]
struct EndList;
#[derive(Component)]
struct EndClock;

fn attach_boards(
    mut commands: Commands,
    fonts: Res<UiFonts>,
    area: Query<Entity, With<crate::hud::HudSafeArea>>,
    have: Query<(), With<SpectateLine>>,
) {
    if !have.is_empty() {
        return;
    }
    let Some(area) = area.iter().next() else { return };
    commands.spawn((
        SpectateLine,
        Node {
            position_type: PositionType::Absolute,
            bottom: px(150),
            width: percent(100),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(4),
            ..default()
        },
        Visibility::Hidden,
        Pickable::IGNORE,
        ChildOf(area),
        children![
            (fonts.text("", Face::Display, 700, 24.0, kit::TEXT_HI, 0.08), TextLayout::no_wrap()),
            (fonts.text("", Face::Display, 600, 13.0, kit::TEXT_MID, 0.16), TextLayout::no_wrap()),
        ],
    ));
    commands
        .spawn((
            EndBoard,
            DespawnOnExit(AppState::InGame),
            GlobalZIndex(60),
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: px(12),
                ..default()
            },
            BackgroundColor(kit::BG0.with_alpha(0.7)),
            Visibility::Hidden,
            Pickable::IGNORE,
        ))
        .with_children(|b| {
            b.spawn((EndTitle, fonts.text("", Face::Display, 800, 64.0, kit::TEXT_HI, 0.04)));
            b.spawn((EndSub, fonts.text("", Face::Display, 600, 20.0, kit::TEXT_MID, 0.12)));
            b.spawn((
                EndList,
                Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: px(4),
                    margin: UiRect::top(px(10)),
                    ..default()
                },
            ));
            b.spawn((EndClock, fonts.text("", Face::Display, 600, 14.0, kit::TEXT_MID, 0.16)));
        });
}

/// "WATCHING NAME" over "YOU: #7 OF 16 · 2 KILLS · 6:42 · LEFT / RIGHT CLICK SWITCHES".
#[allow(clippy::type_complexity)]
fn update_spectate_line(
    spectate: Res<Spectate>,
    states: Query<&RoyaleState>,
    me: Query<(Option<&RoyaleSeat>, &Score), With<Controlled>>,
    players: Query<(&PlayerId, &PlayerInfo)>,
    mut lines: Query<(&mut Visibility, &Children), With<SpectateLine>>,
    mut texts: Query<&mut Text>,
) {
    let on = spectate.on && spectate.target.is_some();
    let name = spectate
        .target
        .and_then(|t| players.iter().find(|(id, _)| id.0 == t))
        .map_or(String::new(), |(_, i)| i.name.to_uppercase());
    let mine = match (states.iter().next(), me.iter().next()) {
        (Some(s), Some((Some(seat), score))) if seat.entrant && seat.placement > 0 => format!(
            "YOU: #{} OF {} · {} KILLS · {} · LEFT / RIGHT CLICK SWITCHES",
            seat.placement,
            s.entrants,
            score.kills,
            clock(seat.survived_s)
        ),
        _ => "JOINED DURING THE MATCH · LEFT / RIGHT CLICK SWITCHES".into(),
    };
    for (mut vis, kids) in &mut lines {
        vis.set_if_neq(if on { Visibility::Inherited } else { Visibility::Hidden });
        let want = [format!("WATCHING {name}"), mine.clone()];
        for (k, w) in kids.iter().zip(want) {
            if let Ok(mut t) = texts.get_mut(k)
                && t.0 != w
            {
                t.0 = w;
            }
        }
    }
}

/// One robot's line on the end board.
#[derive(Debug, Clone, PartialEq)]
pub struct Placing {
    pub placement: u16,
    pub name: String,
    pub kills: u16,
    pub survived_s: f32,
    pub me: bool,
}

/// The end board's title and subline for this player: VICTORY for the winner, else the place; the winner named.
pub fn end_lines(s: &RoyaleState, me: Option<&Placing>, winner: Option<&str>) -> (String, String) {
    let title = match me {
        Some(p) if p.placement == 1 && s.winner.is_some() => "VICTORY".to_string(),
        Some(p) if p.placement > 0 => format!("#{} OF {}", p.placement, s.entrants),
        _ => "MATCH OVER".to_string(),
    };
    let who = match (s.winner, winner) {
        (Some(_), Some(name)) => format!("LAST ROBOT STANDING: {}", name.to_uppercase()),
        (Some(_), None) => "LAST ROBOT STANDING".to_string(),
        (None, _) => "NOBODY STANDS: A DRAW".to_string(),
    };
    let sub = match me {
        Some(p) if p.placement > 0 => format!("{who} · {} KILLS · SURVIVED {}", p.kills, clock(p.survived_s)),
        _ => who,
    };
    (title, sub)
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn update_end_board(
    time: Res<Time>,
    fonts: Res<UiFonts>,
    screens: Res<Screens>,
    matches: Query<&MatchState>,
    states: Query<&RoyaleState>,
    players: Query<(&PlayerId, &PlayerInfo, &Score, Option<&RoyaleSeat>, Has<Controlled>)>,
    mut boards: Query<&mut Visibility, With<EndBoard>>,
    mut titles: Query<&mut Text, (With<EndTitle>, Without<EndSub>, Without<EndClock>)>,
    mut subs: Query<&mut Text, (With<EndSub>, Without<EndTitle>, Without<EndClock>)>,
    mut clocks: Query<&mut Text, (With<EndClock>, Without<EndTitle>, Without<EndSub>)>,
    lists: Query<Entity, With<EndList>>,
    mut since: Local<Option<f32>>,
    mut shown: Local<Vec<Placing>>,
    mut commands: Commands,
) {
    let over = matches.iter().next().is_some_and(|m| m.mode.is_royale() && matches!(m.phase, MatchPhase::Ended { .. }));
    let s = states.iter().next().filter(|_| over);
    for mut v in &mut boards {
        v.set_if_neq(if s.is_some() && screens.is_empty() { Visibility::Inherited } else { Visibility::Hidden });
    }
    let Some(s) = s else {
        *since = None;
        shown.clear();
        return;
    };
    let now = time.elapsed_secs();
    let start = *since.get_or_insert(now);
    let mut placings: Vec<Placing> = players
        .iter()
        .filter_map(|(_, info, score, seat, me)| {
            let seat = seat.filter(|s| s.entrant)?;
            Some(Placing {
                placement: seat.placement,
                name: info.name.clone(),
                kills: score.kills,
                survived_s: seat.survived_s,
                me,
            })
        })
        .collect();
    placings.sort_by_key(|p| (if p.placement == 0 { u16::MAX } else { p.placement }, std::cmp::Reverse(p.kills)));
    let mine = placings.iter().find(|p| p.me).cloned();
    let winner = s.winner.and_then(|w| players.iter().find(|p| p.0.0 == w)).map(|p| p.1.name.clone());
    let (title, sub) = end_lines(s, mine.as_ref(), winner.as_deref());
    for mut t in &mut titles {
        if t.0 != title {
            t.0.clone_from(&title);
        }
    }
    for mut t in &mut subs {
        if t.0 != sub {
            t.0.clone_from(&sub);
        }
    }
    let left = (royale().end_s - (now - start)).max(0.0);
    for mut t in &mut clocks {
        let want = format!("BACK TO THE LOBBY IN {}", clock(left));
        if t.0 != want {
            t.0 = want;
        }
    }
    placings.truncate(8);
    if *shown != placings {
        shown.clone_from(&placings);
        for e in &lists {
            commands.entity(e).despawn_children().with_children(|l| {
                for p in &placings {
                    let color = if p.me { kit::WARN } else { kit::TEXT_HI };
                    let place = if p.placement == 0 { "-".to_string() } else { format!("#{}", p.placement) };
                    let cells = [
                        (place, 56.0),
                        (p.name.to_uppercase(), 240.0),
                        (format!("{} KILLS", p.kills), 110.0),
                        (clock(p.survived_s), 70.0),
                    ];
                    l.spawn(Node { column_gap: px(8), ..default() }).with_children(|row| {
                        for (text, w) in cells {
                            row.spawn((
                                Node { width: px(w), ..default() },
                                children![fonts.text(text, Face::Display, 600, 17.0, color, 0.06)],
                            ));
                        }
                    });
                }
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vetf_sim::royale::RoyaleFile;

    /// Switching cycles through the standing robots both ways and starts from the first.
    #[test]
    fn spectating_cycles_through_the_robots_left() {
        let ids = [3, 7, 9];
        assert_eq!(cycle(&ids, None, true), Some(3));
        assert_eq!(cycle(&ids, Some(3), true), Some(7));
        assert_eq!(cycle(&ids, Some(9), true), Some(3));
        assert_eq!(cycle(&ids, Some(3), false), Some(9));
        assert_eq!(cycle(&ids, Some(42), false), Some(3), "a target gone: the first");
        assert_eq!(cycle(&[], Some(3), true), None);
    }

    /// The death screen says where you went out; the end board names the winner and your place, kills and time.
    #[test]
    fn the_out_and_end_lines_read_the_placing() {
        let s = RoyaleState { stage: RoyaleStage::Over, entrants: 16, winner: Some(4), ..Default::default() };
        let seat = RoyaleSeat { entrant: true, landing: None, placement: 7, survived_s: 402.0 };
        assert_eq!(out_lines(&seat, &s).1, "OUT · #7 OF 16");
        assert_eq!(out_lines(&RoyaleSeat { placement: 0, ..seat }, &s).1, "OUT");
        let me = Placing { placement: 7, name: "ASH".into(), kills: 2, survived_s: 402.0, me: true };
        let (title, sub) = end_lines(&s, Some(&me), Some("Bot 3"));
        assert_eq!(title, "#7 OF 16");
        assert_eq!(sub, "LAST ROBOT STANDING: BOT 3 · 2 KILLS · SURVIVED 6:42");
        let won = Placing { placement: 1, ..me };
        assert_eq!(end_lines(&s, Some(&won), Some("ASH")).0, "VICTORY");
        let draw = RoyaleState { winner: None, ..s };
        assert!(end_lines(&draw, Some(&won), None).1.starts_with("NOBODY STANDS"));
    }

    /// The chase cam stays behind and above the pod on the way down, watches the landing at the end, then sits at the
    /// door looking out.
    #[test]
    fn the_pod_cam_follows_the_fall() {
        let d = RoyaleFile::embedded().drop;
        let f = PodFall::new(&d).unwrap();
        let landing = Vec3::new(100.0, 2.0, -300.0);
        let (from, at) = pod_cam(&f, d.step_out_m, d.step_out_s, landing, 1.0, f.door_dir());
        let pod = f.position(landing, 1.0);
        assert!(from.y > pod.y && at.y < pod.y, "above, looking down");
        let (from, _) = pod_cam(&f, d.step_out_m, d.step_out_s, landing, d.fall_s - 1.0, f.door_dir());
        assert!(from.distance(landing) < 20.0, "at the landing for the end");
        let (door, out) = pod_cam(&f, d.step_out_m, d.step_out_s, landing, d.fall_s + d.step_out_s, f.door_dir());
        for i in -300..=150 {
            let t = f.fall_s() + i as f32 * 0.01;
            let (eye, aim) = pod_cam(&f, d.step_out_m, d.step_out_s, landing, t, f.door_dir());
            assert!((eye - f.position(landing, t)).xz().length() >= 1.49);
            assert!(aim.is_finite());
        }
        assert!((door.y - landing.y - 1.6).abs() < 1e-3 && out.distance(door) > 5.0);
    }
}
