//! The holo scoreboards (DIRECTION_LOG 35: "the scoreboard can be a hologram"): one at each station's `board`, a
//! panel of dark glass with teal text, faint scanlines and a slight flicker. Everyone sees every board.
//!
//! Each board's text is a small UI tree drawn by its own camera into a texture (as the ship console's screens are,
//! `hub::console::surface`); the camera draws only on the frames after its station's numbers change (ten times a
//! second at most, the clock's tenths), so an idle board costs nothing but its quad. The quad's material is unlit
//! and over-bright (it blooms) and blends with the night behind it; its brightness and alpha wobble a little (the
//! flicker, calmer while a run is live). Boards further than `board.draw_m` from the camera are hidden.
//!
//! What a board shows ([`board_content`]): the station, the drill and its setup, the owner, the phase (READY, the
//! countdown, the clock, DONE) and the numbers (score, best, kills, bots left, headshot share, accuracy, the average
//! time to down). Never rounds left in a magazine.

use super::{RangeData, RangeView};
use crate::AppState;
use crate::render::ViewCamera;
use crate::ui_kit::{Face, UiFonts};
use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::RenderLayers;
use bevy::camera::{ImageRenderTarget, RenderTarget};
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat, TextureUsages};
use bevy::ui::widget::NodeImageMode;
use vetf_net::*;
use vetf_sim::drill::data::BoardSpec;
use vetf_sim::drill::{DrillKind, Phase, RangeModesFile, StationDef, StationKind, StationState};

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<Boards>()
        .add_systems(Update, (build_boards, fill_boards, show_boards).chain().run_if(in_state(AppState::InGame)))
        .add_systems(OnExit(AppState::InGame), |mut b: ResMut<Boards>| *b = Boards::default());
}

/// A render layer nothing else is on: the boards' cameras draw only their UI.
const BOARD_LAYER: usize = 29;

#[derive(Resource, Default)]
struct Boards {
    map: Option<String>,
    list: Vec<Board>,
    scanlines: Option<Handle<Image>>,
}

struct Board {
    index: u16,
    camera: Entity,
    root: Entity,
    quad: Entity,
    material: Handle<StandardMaterial>,
    /// Texture pixels (the UI lays out in them).
    size: UVec2,
    shown: Option<BoardContent>,
    /// Frames its camera still draws for (after a change).
    draw_frames: u8,
    /// Its flicker's phase.
    phase: f32,
    live: bool,
}

/// What a board says.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct BoardContent {
    pub title: String,
    /// The drill and its setup.
    pub drill: String,
    /// The phase: READY, the countdown, the clock, DONE.
    pub big: String,
    pub owner: String,
    /// (label, value) cells.
    pub stats: Vec<(String, String)>,
    pub foot: String,
    pub live: bool,
}

fn pct(x: Option<f32>) -> String {
    x.map_or("--".into(), |x| format!("{:.0}%", x * 100.0))
}

/// A clock: `m:ss.t`.
pub fn clock(s: f32) -> String {
    let s = s.max(0.0);
    let m = (s / 60.0).floor();
    format!("{}:{:04.1}", m as u32, s - m * 60.0)
}

/// What the board of station `def` shows for its state (none yet: as idle).
pub fn board_content(def: &StationDef, st: Option<&StationState>, modes: &RangeModesFile) -> BoardContent {
    let title = def.name.clone();
    if def.kind == StationKind::GrenadeYard {
        let armor = st.map_or(modes.yard.armor, |s| s.yard_armor);
        return BoardContent {
            title,
            drill: "THROWABLES TEST".into(),
            big: "THROW AWAY".into(),
            owner: String::new(),
            stats: vec![
                ("DUMMY ARMOR".into(), if armor == 0 { "NONE".into() } else { format!("T{armor}") }),
                ("RESUPPLY".into(), "INSTANT".into()),
            ],
            foot: "THROWABLES REFILL IN THE YARD · F AT THE CONSOLE".into(),
            live: false,
        };
    }
    let Some(st) = st else {
        return BoardContent { title, big: "READY".into(), foot: "F AT THE CONSOLE".into(), ..default() };
    };
    let setup = st.setup.as_ref();
    let drill = setup.and_then(|s| modes.drill(&s.drill));
    let words = match (setup, drill) {
        (Some(s), Some(d)) => {
            let mut w = vec![d.name.clone()];
            if d.kind == DrillKind::Targets {
                w.push(match &s.band {
                    vetf_sim::drill::BandPick::Band(b) => modes.band(b).map_or(b.to_uppercase(), |b| b.name.clone()),
                    vetf_sim::drill::BandPick::Custom { min_m, max_m } => format!("{min_m:.0}-{max_m:.0} M"),
                });
                w.extend(modes.behaviour(&s.behaviour).map(|b| b.name.clone()));
            }
            w.extend(modes.difficulty(&s.difficulty).map(|d| d.name.clone()));
            if d.kill == vetf_sim::drill::KillRule::Player {
                w.push(if s.armor == 0 { "NO ARMOR".into() } else { format!("T{} ARMOR", s.armor) });
            }
            w.join(" · ")
        }
        _ => String::new(),
    };
    let t = &st.tally;
    let big = match st.phase {
        Phase::Idle => "READY".to_string(),
        Phase::Countdown => format!("{}", st.clock_s.ceil().max(1.0) as u32),
        Phase::Running => clock(st.clock_s),
        Phase::Done { stopped: true } => "STOPPED".into(),
        Phase::Done { stopped: false } => "DONE".into(),
    };
    let kind = drill.map_or(DrillKind::Targets, |d| d.kind);
    let mut stats = vec![
        ("SCORE".to_string(), t.score.to_string()),
        ("BEST".to_string(), st.best.map_or("--".into(), |b| b.to_string())),
    ];
    let downs = if t.total > 0 { format!("{}/{}", t.kills, t.total) } else { t.kills.to_string() };
    match kind {
        DrillKind::Targets | DrillKind::Flick => {
            stats.push((if kind == DrillKind::Flick { "HITS" } else { "KILLS" }.into(), downs));
            if let Some(left) = t.left() {
                stats.push(((if kind == DrillKind::Flick { "LEFT" } else { "BOTS LEFT" }).into(), left.to_string()));
            }
            if kind == DrillKind::Targets {
                stats.push(("HS".into(), pct(t.head_share())));
            }
            stats.push(("ACC".into(), pct(t.accuracy())));
            stats.push(("AVG".into(), t.avg_down_s().map_or("--".into(), |s| format!("{s:.2} S"))));
        }
        DrillKind::Grid | DrillKind::Track => {
            stats.push(("HITS".into(), t.hits.to_string()));
            if kind == DrillKind::Track {
                stats.push(("DOWNS".into(), t.kills.to_string()));
            }
            stats.push(("ACC".into(), pct(t.accuracy())));
        }
    }
    let foot = match st.phase {
        Phase::Idle => "F AT THE CONSOLE".to_string(),
        Phase::Done { stopped: false } if st.best == Some(t.score) && t.score > 0 => "NEW BEST".into(),
        Phase::Done { .. } => "F AT THE CONSOLE TO GO AGAIN".into(),
        _ if kind == DrillKind::Targets && drill.is_some_and(|d| d.kill == vetf_sim::drill::KillRule::Headshot) => {
            "HEADSHOTS KILL · BODY SHOTS DO NOT".into()
        }
        _ => drill.map_or(String::new(), |d| d.blurb.to_uppercase()),
    };
    BoardContent {
        title,
        drill: words,
        big,
        owner: if st.phase == Phase::Idle { String::new() } else { st.owner_name.to_uppercase() },
        stats,
        foot,
        live: st.phase.live(),
    }
}

/// The texture's size for a board (pixels): its width at `px_per_m`, at most `max_px` wide, its aspect kept.
pub fn texture_size(spec: &BoardSpec, size_m: Vec2) -> UVec2 {
    let w = (size_m.x * spec.px_per_m).min(spec.max_px as f32).max(64.0);
    let h = (w * size_m.y / size_m.x.max(1e-3)).max(16.0);
    UVec2::new(w.round() as u32, h.round() as u32)
}

/// A colour from an sRGB hex and an alpha.
fn hex(rgb: u32, a: f32) -> Color {
    Color::srgba_u8((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8, (a.clamp(0.0, 1.0) * 255.0) as u8)
}

/// The scanlines' tile: a dark line at the bottom of `px` clear rows.
fn scanline_tile(spec: &BoardSpec) -> Image {
    let h = spec.scanline_px.round().max(2.0) as usize;
    let mut data = vec![0u8; 4 * h];
    let a = (spec.scanline_alpha.clamp(0.0, 1.0) * 255.0) as u8;
    data[(h - 1) * 4..].copy_from_slice(&[0, 6, 8, a]);
    Image::new(
        Extent3d { width: 1, height: h as u32, depth_or_array_layers: 1 },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}

/// A board for each station of the match's map (rebuilt when the map changes).
#[allow(clippy::too_many_arguments)]
fn build_boards(
    view: Res<RangeView>,
    rdata: Res<RangeData>,
    ui_scale: Res<UiScale>,
    mut boards: ResMut<Boards>,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut commands: Commands,
) {
    if boards.map == view.map {
        return;
    }
    for b in boards.list.drain(..) {
        for e in [b.camera, b.root, b.quad] {
            commands.entity(e).try_despawn();
        }
    }
    boards.map = view.map.clone();
    let spec = &rdata.modes.board;
    if boards.scanlines.is_none() {
        boards.scanlines = Some(images.add(scanline_tile(spec)));
    }
    let quad_mesh = meshes.add(Rectangle::new(1.0, 1.0));
    for (i, (def, geo)) in view.stations.iter().enumerate() {
        let size = texture_size(spec, geo.board_size);
        let mut image = Image::new_target_texture(size.x, size.y, TextureFormat::Bgra8UnormSrgb, None);
        image.asset_usage = RenderAssetUsages::all();
        image.texture_descriptor.usage =
            TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST | TextureUsages::RENDER_ATTACHMENT;
        let image = images.add(image);
        let camera = commands
            .spawn((
                Name::new(format!("Holo board camera {}", def.id)),
                Camera2d,
                Camera {
                    order: -40,
                    is_active: true,
                    clear_color: ClearColorConfig::Custom(hex(0x02_10_12, spec.glass_alpha)),
                    ..default()
                },
                RenderTarget::Image(ImageRenderTarget {
                    handle: image.clone(),
                    scale_factor: 1.0 / ui_scale.0.max(1e-3),
                }),
                RenderLayers::layer(BOARD_LAYER),
                DespawnOnExit(AppState::InGame),
            ))
            .id();
        let root = commands
            .spawn((
                Node { width: percent(100), height: percent(100), ..default() },
                UiTargetCamera(camera),
                DespawnOnExit(AppState::InGame),
            ))
            .id();
        let material = materials.add(StandardMaterial {
            base_color: LinearRgba::new(spec.glow, spec.glow, spec.glow, 1.0).into(),
            base_color_texture: Some(image),
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            ..default()
        });
        let place = Transform::from_translation(geo.board_centre)
            .looking_to(-geo.board_normal, Vec3::Y)
            .with_scale(Vec3::new(geo.board_size.x, geo.board_size.y, 1.0));
        let quad = commands
            .spawn((
                Name::new(format!("Holo board {}", def.id)),
                Mesh3d(quad_mesh.clone()),
                MeshMaterial3d(material.clone()),
                place,
                NotShadowCaster,
                NotShadowReceiver,
                Visibility::Hidden,
                DespawnOnExit(AppState::InGame),
            ))
            .id();
        boards.list.push(Board {
            index: i as u16,
            camera,
            root,
            quad,
            material,
            size,
            shown: None,
            draw_frames: 2,
            phase: i as f32 * 1.37,
            live: false,
        });
    }
}

/// Lay a board's text out again (its numbers changed).
fn lay_out(
    commands: &mut Commands,
    fonts: &UiFonts,
    spec: &BoardSpec,
    scanlines: Option<Handle<Image>>,
    root: Entity,
    size: UVec2,
    c: &BoardContent,
) {
    let h = size.y as f32;
    let ink = hex(spec.ink, 1.0);
    let dim = hex(spec.dim, 1.0);
    let pad = h * 0.07;
    commands.entity(root).despawn_children().with_children(|r| {
        r.spawn((
            Node {
                width: percent(100),
                height: percent(100),
                padding: UiRect::axes(px(pad * 1.3), px(pad)),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::SpaceBetween,
                border: UiRect::all(px((h * 0.012).max(1.0))),
                ..default()
            },
            BorderColor::all(dim),
        ))
        .with_children(|p| {
            p.spawn(Node {
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Baseline,
                column_gap: px(pad),
                ..default()
            })
            .with_children(|row| {
                row.spawn(fonts.text(&c.title, Face::Display, 700, h * 0.13, ink, 0.08));
                row.spawn(fonts.text(&c.drill, Face::Display, 600, h * 0.075, dim, 0.06));
            });
            p.spawn(Node {
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|row| {
                row.spawn(fonts.text(&c.big, Face::Display, 700, h * 0.27, ink, 0.04));
                row.spawn(fonts.text(&c.owner, Face::Display, 700, h * 0.095, ink, 0.1));
            });
            p.spawn(Node { justify_content: JustifyContent::SpaceBetween, column_gap: px(pad * 0.6), ..default() })
                .with_children(|row| {
                    for (label, value) in &c.stats {
                        row.spawn(Node { flex_direction: FlexDirection::Column, ..default() }).with_children(|cell| {
                            cell.spawn(fonts.text(label, Face::Display, 600, h * 0.06, dim, 0.12));
                            cell.spawn(fonts.text(value, Face::Display, 700, h * 0.12, ink, 0.04));
                        });
                    }
                });
            p.spawn(fonts.text(&c.foot, Face::Display, 600, h * 0.065, dim, 0.1));
        });
        if let Some(tile) = scanlines {
            r.spawn((
                Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), ..default() },
                ImageNode::new(tile).with_mode(NodeImageMode::Tiled { tile_x: true, tile_y: true, stretch_value: 1.0 }),
            ));
        }
    });
}

/// Each board's numbers: laid out again when they change, and drawn on the next frames.
#[allow(clippy::too_many_arguments)]
fn fill_boards(
    view: Res<RangeView>,
    rdata: Res<RangeData>,
    fonts: Res<UiFonts>,
    stations: Query<&RangeStation>,
    mut boards: ResMut<Boards>,
    mut cameras: Query<&mut Camera>,
    mut commands: Commands,
) {
    let spec = rdata.modes.board;
    let scanlines = boards.scanlines.clone();
    for b in &mut boards.list {
        let Some((def, _)) = view.get(b.index) else { continue };
        let st = stations.iter().find(|s| s.0.index == b.index).map(|s| &s.0);
        let content = board_content(def, st, &rdata.modes);
        if b.shown.as_ref() != Some(&content) {
            lay_out(&mut commands, &fonts, &spec, scanlines.clone(), b.root, b.size, &content);
            b.live = content.live;
            b.shown = Some(content);
            b.draw_frames = 3;
        }
        let draw = b.draw_frames > 0;
        b.draw_frames = b.draw_frames.saturating_sub(1);
        if let Ok(mut cam) = cameras.get_mut(b.camera)
            && cam.is_active != draw
        {
            cam.is_active = draw;
        }
    }
}

/// The flicker: a slow shimmer with now and then a short dip (0: steady .. 1: off), at time `t` and `phase`.
pub fn flicker(t: f32, phase: f32) -> f32 {
    let shimmer = 0.5 + 0.5 * ((t * 7.3 + phase).sin() * 0.6 + (t * 13.1 + phase * 2.0).sin() * 0.4);
    let dip = ((t * 0.9 + phase).sin() * (t * 2.3 + phase * 0.5).sin()).max(0.0).powi(8);
    (shimmer * 0.4 + dip * 0.6).clamp(0.0, 1.0)
}

/// Boards near the camera show, flickering a little; far ones hide.
fn show_boards(
    rdata: Res<RangeData>,
    time: Res<Time>,
    boards: Res<Boards>,
    camera: Query<&GlobalTransform, With<ViewCamera>>,
    mut quads: Query<(&GlobalTransform, &mut Visibility)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let spec = &rdata.modes.board;
    let eye = camera.iter().next().map(|c| c.translation());
    let t = time.elapsed_secs();
    for b in &boards.list {
        let Ok((tf, mut vis)) = quads.get_mut(b.quad) else { continue };
        let near = eye.is_some_and(|e| e.distance(tf.translation()) <= spec.draw_m);
        vis.set_if_neq(if near { Visibility::Inherited } else { Visibility::Hidden });
        if !near {
            continue;
        }
        let depth = if b.live { spec.flicker_live } else { spec.flicker };
        let k = 1.0 - depth * flicker(t, b.phase);
        if let Some(mut m) = materials.get_mut(&b.material) {
            m.base_color = LinearRgba::new(spec.glow * k, spec.glow * k, spec.glow * k, k).into();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vetf_sim::drill::{Setup, StationsFile, Tally};

    fn station(id: &str) -> StationDef {
        StationsFile::embedded().for_map("range").iter().find(|s| s.id == id).unwrap().clone()
    }

    #[test]
    fn an_idle_board_says_where_to_start() {
        let modes = RangeModesFile::embedded();
        let c = board_content(&station("lane_3"), None, &modes);
        assert_eq!((c.title.as_str(), c.big.as_str(), c.foot.as_str()), ("LANE 3", "READY", "F AT THE CONSOLE"));
        let yard = board_content(&station("yard"), None, &modes);
        assert!(yard.stats.iter().any(|(l, v)| l == "DUMMY ARMOR" && v == "T2"));
    }

    #[test]
    fn a_round_shows_bots_left_headshots_and_accuracy_but_never_ammo() {
        let modes = RangeModesFile::embedded();
        let def = station("field");
        let geo = def.geo();
        let mut st = StationState::new(8, "field");
        st.setup = Setup::default_for(&modes, &def, &geo);
        st.owner_name = "Wren".into();
        st.phase = Phase::Running;
        st.clock_s = 83.4;
        st.tally = Tally {
            total: 30,
            spawned: 20,
            shots: 40,
            hits: 20,
            head_hits: 15,
            kills: 14,
            escaped: 3,
            score: 1500,
            ..default()
        };
        st.best = Some(2100);
        let c = board_content(&def, Some(&st), &modes);
        assert_eq!(c.big, "1:23.4");
        assert_eq!(c.owner, "WREN");
        assert!(c.drill.starts_with("RANGE ROUND · ARENA · MIXED · NORMAL"), "{}", c.drill);
        let get = |l: &str| c.stats.iter().find(|(x, _)| x == l).map(|(_, v)| v.clone());
        assert_eq!(get("KILLS").as_deref(), Some("14/30"));
        assert_eq!(get("BOTS LEFT").as_deref(), Some("13"));
        assert_eq!(get("HS").as_deref(), Some("75%"));
        assert_eq!(get("ACC").as_deref(), Some("50%"));
        assert_eq!(get("BEST").as_deref(), Some("2100"));
        assert_eq!(c.foot, "HEADSHOTS KILL · BODY SHOTS DO NOT");
        // The genre rule: hits, kills and accuracy, never rounds in a magazine.
        let all = format!("{c:?}").to_uppercase();
        for word in ["AMMO", "ROUNDS", "MAG"] {
            assert!(!all.contains(word), "{word} on the board: {all}");
        }
        st.phase = Phase::Countdown;
        st.clock_s = 2.4;
        assert_eq!(board_content(&def, Some(&st), &modes).big, "3");
        st.phase = Phase::Done { stopped: false };
        st.best = Some(1500);
        let done = board_content(&def, Some(&st), &modes);
        assert_eq!((done.big.as_str(), done.foot.as_str()), ("DONE", "NEW BEST"));
    }

    #[test]
    fn timed_drills_count_down_and_textures_keep_the_boards_shape() {
        assert_eq!(clock(0.0), "0:00.0");
        assert_eq!(clock(5.31), "0:05.3");
        assert_eq!(clock(61.2), "1:01.2");
        let spec = RangeModesFile::embedded().board;
        let s = texture_size(&spec, Vec2::new(3.0, 0.9));
        assert_eq!(s, UVec2::new(600, 180));
        let big = texture_size(&spec, Vec2::new(20.0, 5.0));
        assert_eq!(big.x, spec.max_px, "capped");
        assert_eq!(big.y, spec.max_px / 4);
        for t in 0..400 {
            let f = flicker(t as f32 * 0.037, 1.3);
            assert!((0.0..=1.0).contains(&f));
        }
    }
}
