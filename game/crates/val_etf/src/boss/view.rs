//! What everyone sees of a boss besides his body (`vetf_net::boss::BossShow`): his arm swinging back, the hook flying on
//! its wire and coming back, the wire he comes down on, and the yard crane's hook sweeping by with its shadow ahead of
//! it. The hook is his own (`assets/characters/robots/export_boss_hook.py`), the crane's the same one bigger.
//!
//! Nothing here is a child of the crane: the wire hangs from where the crane's script says its beam is ([`super::cranes`]).

use super::{Bosses, cranes};
use crate::AppState;
use crate::config::{CurrentLevel, Data};
use crate::render::PlayerVisual;
use crate::render::rain::RainRig;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use lightyear::prelude::*;
use vetf_net::boss::{BossShow, HookShow};
use vetf_net::{MatchClock, PlayerId, PlayerLoadout, PlayerMove};
use vetf_sim::boss::CrewSpec;
use vetf_sim::boss::swing::SwingRun;

const HOOK_GLB: &str = "characters/stevedore/hook.glb";
/// The hook file's height (m), its wire's end at the origin.
const HOOK_H: f32 = 0.40;
/// The crane's hook: this many times his.
const CRANE_SCALE: f32 = 4.6;
/// Its two falls of wire hang this far either side of its middle (m).
const FALLS_M: f32 = 0.16;
/// It is let down from the beam over this much of the tell, and drawn up again in `UP_S` after the last pass.
const DOWN_SHARE: f32 = 0.6;
const UP_S: f32 = 0.9;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Update, (scale_bodies, dress_boss, show_boss).chain().run_if(in_state(AppState::InGame)));
}

/// Where a boss's right hand goes instead of hanging (read by `render::rain`): from the shoulder, in the player's axes
/// (-Z ahead), for a body of no `scale`; how much of the way; and whether his own hook is out of his hand.
#[derive(Component, Debug, Clone, Copy, PartialEq, Default)]
pub struct BossArm {
    pub at: Vec3,
    pub k: f32,
    pub empty: bool,
}

/// What a client keeps to draw a boss: his hook, wires, the crane's hook and its shadow (entities of their own).
#[derive(Component)]
struct BossView {
    hook: Entity,
    wire: Entity,
    crane_hook: Entity,
    falls: [Entity; 2],
    shadow: Entity,
    shadow_mat: Handle<StandardMaterial>,
    shown: HookShow,
    /// Seconds in this phase of the hook.
    since: f32,
    strikes: u8,
    strike_s: f32,
    /// The last swing, kept while its hook is drawn up, and the seconds since it ended.
    swing: Option<(SwingRun, f32)>,
}

/// Marks what belongs to a boss's view, so it goes with him.
#[derive(Component)]
struct BossProp(Entity);

/// Every frame's body at its `scale` (`frames.ron`).
fn scale_bodies(
    game: Res<Data>,
    players: Query<(&PlayerLoadout, &Children), With<PlayerVisual>>,
    mut bodies: Query<&mut Transform, With<crate::render::rain::RainBody>>,
) {
    for (l, children) in &players {
        let want = Vec3::splat(game.frame(&l.0.frame).scale);
        for c in children.iter() {
            if let Ok(mut t) = bodies.get_mut(c)
                && t.scale != want
            {
                t.scale = want;
            }
        }
    }
}

/// A new boss gets his props; a gone one's go.
fn dress_boss(
    mut commands: Commands,
    server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    new: Query<(Entity, &BossShow), Without<BossView>>,
    props: Query<(Entity, &BossProp)>,
    bosses: Query<(), With<BossShow>>,
) {
    for (e, p) in &props {
        if !bosses.contains(p.0) {
            commands.entity(e).despawn();
        }
    }
    for (e, show) in &new {
        let wire_mesh = meshes.add(Cylinder::new(1.0, 1.0).mesh().resolution(10));
        let steel = mats.add(StandardMaterial {
            base_color: Color::srgb(0.16, 0.16, 0.17),
            metallic: 0.7,
            perceptual_roughness: 0.5,
            ..default()
        });
        let shadow_mat = mats.add(StandardMaterial {
            base_color: Color::srgba(0.0, 0.0, 0.0, 0.0),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        });
        let hidden = (Transform::default(), Visibility::Hidden, BossProp(e));
        let scene = || WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset(HOOK_GLB)));
        let wire = |c: &mut Commands| {
            c.spawn((
                Mesh3d(wire_mesh.clone()),
                MeshMaterial3d(steel.clone()),
                Transform::default(),
                Visibility::Hidden,
                BossProp(e),
            ))
            .id()
        };
        let view = BossView {
            hook: commands.spawn((scene(), hidden)).id(),
            crane_hook: commands.spawn((scene(), Transform::default(), Visibility::Hidden, BossProp(e))).id(),
            wire: wire(&mut commands),
            falls: [wire(&mut commands), wire(&mut commands)],
            shadow: commands
                .spawn((
                    Mesh3d(meshes.add(Circle::new(1.0).mesh().resolution(40))),
                    MeshMaterial3d(shadow_mat.clone()),
                    Transform::default(),
                    Visibility::Hidden,
                    NotShadowCaster,
                    BossProp(e),
                ))
                .id(),
            shadow_mat,
            shown: show.hook,
            since: 0.0,
            strikes: show.strikes,
            strike_s: f32::MAX,
            swing: None,
        };
        commands.entity(e).insert((view, BossArm::default()));
    }
}

/// A wire `radius` thick from `a` to `b` (its mesh is a cylinder of radius and height 1).
fn wire(a: Vec3, b: Vec3, radius: f32) -> Transform {
    let v = b - a;
    Transform {
        translation: (a + b) * 0.5,
        rotation: Quat::from_rotation_arc(Vec3::Y, v.normalize_or(Vec3::Y)),
        scale: Vec3::new(radius, v.length().max(1e-3), radius),
    }
}

/// A hook `scale` times the file's with its wire coming from the way opposite `out`, its middle at `at`.
fn hung(at: Vec3, out: Vec3, scale: f32) -> Transform {
    Transform {
        translation: at - out * (HOOK_H * 0.5 * scale),
        rotation: Quat::from_rotation_arc(Vec3::NEG_Y, out),
        scale: Vec3::splat(scale),
    }
}

fn ease(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// The places his hook hand goes: behind him, over his head, thrown out, pulling, reeling in, and struck down.
const BACK: Vec3 = Vec3::new(0.30, 0.22, 0.46);
const OVER: Vec3 = Vec3::new(0.16, 0.58, 0.12);
const OUT: Vec3 = Vec3::new(-0.02, 0.02, -0.68);
const DRAG: Vec3 = Vec3::new(0.12, -0.06, -0.30);
const REEL: Vec3 = Vec3::new(0.05, -0.05, -0.50);
const DOWN: Vec3 = Vec3::new(-0.10, -0.25, -0.62);
/// All of them (his hitboxes have to hold the arm in each: `render::rain`'s tests).
#[cfg(test)]
pub(crate) const ARM_PLACES: [Vec3; 6] = [BACK, OVER, OUT, DRAG, REEL, DOWN];

/// Where his hook hand goes, `since` seconds into a phase, and how fast it gets there (a second's share).
fn arm_for(show: HookShow, spec: &CrewSpec, strike_s: f32) -> (Vec3, f32, f32) {
    match show {
        HookShow::Windup => (BACK, 1.0, 7.0),
        HookShow::Fly { .. } => (OUT, 1.0, 26.0),
        HookShow::Drag { .. } => (DRAG, 1.0, 6.0),
        HookShow::Reel { .. } => (REEL, 1.0, 8.0),
        HookShow::Rest if strike_s < spec.strike.windup_s => (OVER, 1.0, 9.0),
        HookShow::Rest if strike_s < spec.strike.windup_s + 0.25 => (DOWN, 1.0, 24.0),
        HookShow::Rest => (OUT, 0.0, 5.0),
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn show_boss(
    time: Res<Time>,
    fixed: Res<Time<Fixed>>,
    timeline: Option<Res<LocalTimeline>>,
    bosses: Res<Bosses>,
    level: Option<Res<CurrentLevel>>,
    clocks: Query<&MatchClock>,
    game: Res<Data>,
    mut list: Query<(&BossShow, &mut BossView, &mut BossArm, &PlayerLoadout, &GlobalTransform, &Children)>,
    rigs: Query<&RainRig>,
    everyone: Query<(&PlayerId, Option<&PlayerMove>, &GlobalTransform)>,
    places: Query<&GlobalTransform>,
    mut props: Query<(&mut Transform, &mut Visibility), (With<BossProp>, Without<BossShow>)>,
    mut mats: ResMut<Assets<StandardMaterial>>,
) {
    let Some(level) = level else { return };
    let dt = time.delta_secs();
    let hz = (1.0 / fixed.timestep().as_secs_f32().max(1e-4)).round();
    let (tick, frac) = (timeline.map_or(0, |t| t.tick().0), fixed.overstep_fraction());
    let clock = clocks.iter().next().map(|c| c.0).unwrap_or_default();
    for (show, mut view, mut arm, loadout, body, children) in &mut list {
        let Some(spec) = bosses.crews.values().nth(show.crew as usize) else { continue };
        let view = &mut *view;
        let same = std::mem::discriminant(&show.hook) == std::mem::discriminant(&view.shown);
        view.since = if same { view.since + dt } else { 0.0 };
        view.shown = show.hook;
        view.strike_s = if view.strikes == show.strikes { view.strike_s + dt } else { 0.0 };
        view.strikes = show.strikes;
        // ---- his arm
        let (at, k, rate) = arm_for(show.hook, spec, view.strike_s);
        let step = 1.0 - (-rate * dt).exp();
        let empty = matches!(show.hook, HookShow::Fly { .. } | HookShow::Drag { .. } | HookShow::Reel { .. });
        let next = BossArm { at: arm.at.lerp(at, step), k: arm.k + (k - arm.k) * step, empty };
        arm.set_if_neq(next);
        // ---- his hook on its wire
        let scale = game.frame(&loadout.0.frame).scale;
        let hand = children
            .iter()
            .find_map(|c| rigs.get(c).ok())
            .and_then(|r| places.get(r.right_hand()).ok())
            .map_or(body.translation() + Vec3::Y * spec.hook.muzzle_up_m, |t| t.translation());
        let out = match show.hook {
            HookShow::Rest | HookShow::Windup => None,
            HookShow::Fly { from, dir } => {
                let d = (view.since * spec.hook.speed_mps).min(spec.hook.range_m.max(60.0));
                Some((from + dir * d, dir))
            }
            HookShow::Drag { victim } => everyone.iter().find(|p| p.0.0 == victim).map(|(_, _, t)| {
                let at = t.translation() + Vec3::Y * 1.1;
                (at, (at - hand).normalize_or(Vec3::NEG_Y))
            }),
            HookShow::Reel { from, dir, dist } => {
                let d = dist - view.since * spec.hook.reel_mps;
                (d > 0.3).then(|| (from + dir * d, dir))
            }
        };
        // (coming down: the wire runs up from his back to the crane)
        let down = show.descending.then(|| {
            let from = body.translation() + Vec3::Y * 1.9;
            let up = level.world.raycast(from + Vec3::Y * 0.5, Vec3::Y, 30.0).map_or(12.0, |(d, _)| d + 0.5);
            (from + Vec3::Y * up, from)
        });
        let mut put = |e: Entity, t: Option<Transform>| {
            let Ok((mut at, mut vis)) = props.get_mut(e) else { return };
            vis.set_if_neq(if t.is_some() { Visibility::Inherited } else { Visibility::Hidden });
            if let Some(t) = t {
                *at = t;
            }
        };
        put(view.hook, out.map(|(at, dir)| hung(at, dir, scale)));
        let line = out.map(|(at, dir)| (hand, at - dir * (HOOK_H * 0.5 * scale))).or(down);
        put(view.wire, line.map(|(a, b)| wire(a, b, 0.012)));
        // ---- the crane's
        match show.swing {
            Some(run) => view.swing = Some((run, 0.0)),
            None => {
                if let Some((_, over)) = &mut view.swing {
                    *over += dt;
                    if *over > UP_S {
                        view.swing = None;
                    }
                }
            }
        }
        let crane = spec.swing.as_ref().zip(view.swing).and_then(|(s, (run, over))| {
            let t = (tick.saturating_sub(run.start_tick) as f32 + frac) / hz;
            let t = if over > 0.0 { s.total_s() } else { t.min(s.total_s()) };
            let pivot = run.pivot(&cranes::beams(&level.name, &clock, tick, frac, hz))?;
            let at = s.hook_at(pivot, run.ground_y, run.dir(), t);
            let reach = ease(t / (s.tell_s * DOWN_SHARE)) * (1.0 - ease(over / UP_S));
            let at = pivot + (at - pivot) * (0.12 + 0.88 * reach);
            let (mark, dark) = s.shadow_at(pivot, run.ground_y, run.dir(), t);
            Some((pivot, at, mark, if over > 0.0 { 0.0 } else { dark }, s.radius_m, run.dir()))
        });
        put(
            view.crane_hook,
            crane.map(|(pivot, at, .., dir)| {
                let mut t = hung(at, (at - pivot).normalize_or(Vec3::NEG_Y), CRANE_SCALE);
                // Its open side to the front of the swing.
                t.rotation *= Quat::from_rotation_y((-dir.z).atan2(dir.x));
                t
            }),
        );
        for (i, e) in view.falls.into_iter().enumerate() {
            put(
                e,
                crane.map(|(pivot, at, .., dir)| {
                    let side = dir.cross(Vec3::Y) * FALLS_M * if i == 0 { 1.0 } else { -1.0 };
                    let v = (at - pivot).normalize_or(Vec3::NEG_Y);
                    wire(pivot + side, at - v * (HOOK_H * 0.42 * CRANE_SCALE) + side, 0.022)
                }),
            );
        }
        put(
            view.shadow,
            crane.filter(|c| c.3 > 0.01).map(|(_, _, mark, _, r, _)| {
                // On whatever is there: a kerb, a pallet.
                let from = mark + Vec3::Y * 1.5;
                let y = level.world.raycast(from, Vec3::NEG_Y, 4.0).map_or(mark.y, |(d, _)| from.y - d);
                Transform::from_translation(Vec3::new(mark.x, y + 0.04, mark.z))
                    .with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2))
                    .with_scale(Vec3::splat(r * 1.25))
            }),
        );
        if let Some((.., dark, _, _)) = crane
            && let Some(mut m) = mats.get_mut(&view.shadow_mat)
        {
            m.base_color = Color::srgba(0.0, 0.0, 0.0, 0.62 * dark);
        }
    }
}

/// A capture's boss (player `him`) put to work on player `victim` (`capture/cast.rs`): his hook's phase, and the crane's
/// swing `swing_s` into itself at the shot's tick.
pub fn pose(world: &mut World, him: u64, victim: u64, hook: Option<&str>, swing_s: Option<f32>) {
    let mut q = world.query::<(Entity, &PlayerId, &PlayerMove)>();
    let mut at = |id: u64, world: &World| q.iter(world).find(|p| p.1.0 == id).map(|p| (p.0, p.2.0.pos));
    let (Some((e, from)), Some((_, to))) = (at(him, world), at(victim, world)) else { return };
    let hook = match hook {
        Some("windup") => HookShow::Windup,
        Some("drag") => HookShow::Drag { victim },
        _ => HookShow::Rest,
    };
    let swing = swing_s.and_then(|s| {
        let spec = world.resource::<Bosses>().crews.values().next()?.swing.clone()?;
        let level = world.get_resource::<CurrentLevel>()?.0.clone();
        let hz = (1.0 / world.resource::<Time<Fixed>>().timestep().as_secs_f32()).round();
        let tick = world.get_resource::<LocalTimeline>().map_or(0, |t| t.tick().0);
        let beams = cranes::beams(&level.name, &Default::default(), tick, 0.0, hz);
        let start = tick.saturating_sub((s * hz) as u32);
        let run = vetf_sim::boss::swing::plan(&spec, &level.world, &beams, from, to, start);
        info!("capture: the crane's swing at {to:?}: {run:?}");
        run
    });
    world.entity_mut(e).insert(BossShow { hook, swing, ..default() });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wire_ends_where_it_should() {
        let (a, b) = (Vec3::new(1.0, 5.0, -2.0), Vec3::new(4.0, 1.0, 3.0));
        let t = wire(a, b, 0.02);
        assert!(t.transform_point(Vec3::Y * 0.5).distance(b) < 1e-4);
        assert!(t.transform_point(Vec3::Y * -0.5).distance(a) < 1e-4);
        let h = hung(a, Vec3::X, 2.0);
        assert!(h.transform_point(Vec3::ZERO).x < a.x && h.transform_point(Vec3::NEG_Y * HOOK_H).x > a.x);
    }

    #[test]
    fn the_hook_is_there() {
        let path = crate::config::assets_root().join(HOOK_GLB);
        assert!(path.exists(), "{}: run assets/characters/robots/export_boss_hook.py", path.display());
    }
}
