//! The station consoles (DIRECTION_LOG 37: "concosle can be more like this", with a reference from another game's range
//! for its function and layout only; the design is ours, in the fjord's style).
//!
//! - **The prop:** drawn by the game at each station's `console` point (`range_stations.ron`, the screen's centre), on
//!   every map, so a console never depends on the map's geometry (half the fjord's consoles were missing: only its
//!   side-room booths had a console brush, every other station's console point was empty air). An angled screen
//!   sloping back from the shooter at bench height, in a dark frame, with a cream hood over it and a teal strip under
//!   it; on a bench where one is under it, else on a cream column with a dark foot ([`console_parts`]; all sizes and
//!   colours `range_modes.ron` `console`).
//! - **The screen** is a UI drawn into a texture by its own camera (as the boards are): the station's name and state,
//!   one big button (START, STOP, IN USE while someone else's run is on, RESET DUMMIES in the grenade yard), the
//!   results of a finished run, the console's option rows with − and + (`vetf_sim::drill::console`), and ALL OPTIONS
//!   for the full menu ([`screen_content`], [`layout`]).
//! - **Using it:** the view ray meets the screen within reach ([`ScreenFrame::uv`]); the item under the crosshair lights
//!   up and F works it (`range::menu`). Anywhere else on a console, F opens the full menu.

use super::board::{hex, scanline_tile, spawn_surface};
use super::menu::{ConsoleTarget, results_line};
use super::{RangeData, RangeView};
use crate::AppState;
use crate::config::CurrentLevel;
use crate::render::ViewCamera;
use crate::ui_kit::{Face, UiFonts};
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::prelude::*;
use bevy::ui::widget::NodeImageMode;
use lightyear::prelude::Controlled;
use vetf_net::*;
use vetf_sim::drill::console::{ConsoleRow, console_rows, row_value};
use vetf_sim::drill::data::ConsoleSpec;
use vetf_sim::drill::{Phase, RangeModesFile, Setup, StationDef, StationGeo, StationKind, StationState};

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<Consoles>()
        .add_systems(
            Update,
            (build_consoles, fill_screens.after(super::menu::find_console)).chain().run_if(in_state(AppState::InGame)),
        )
        .add_systems(OnExit(AppState::InGame), |mut c: ResMut<Consoles>| *c = Consoles::default());
}

// ---------------------------------------------------------------------------------------------- the screen's frame

/// Where a console's screen is: its centre, the way its face looks (toward the mark, sloping up), its up and right
/// (as the shooter sees it), its size.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScreenFrame {
    pub centre: Vec3,
    pub normal: Vec3,
    pub up: Vec3,
    pub right: Vec3,
    pub size: Vec2,
    /// Level, from the console toward the mark.
    pub toward: Vec3,
}

/// A station's console screen.
pub fn screen_frame(geo: &StationGeo, spec: &ConsoleSpec) -> ScreenFrame {
    let toward = (geo.stand - geo.console).with_y(0.0).try_normalize().unwrap_or(-geo.forward);
    let t = spec.tilt_deg.to_radians();
    let normal = (toward * t.sin() + Vec3::Y * t.cos()).normalize();
    let up = (Vec3::Y * t.sin() - toward * t.cos()).normalize();
    ScreenFrame {
        centre: geo.console,
        normal,
        up,
        right: up.cross(normal),
        size: Vec2::new(spec.screen_w_m, spec.screen_h_m),
        toward,
    }
}

impl ScreenFrame {
    /// The screen quad's place (a `Rectangle` faces +Z: its face looks along the normal, its top is up).
    pub fn transform(&self) -> Transform {
        Transform::from_translation(self.centre).looking_to(-self.normal, self.up)
    }

    /// Where a ray from `origin` along unit `dir` meets the screen's face within `max` (m): the texture's uv (0..1,
    /// v down) and the distance. Nothing from behind or off the screen.
    pub fn uv(&self, origin: Vec3, dir: Vec3, max: f32) -> Option<(Vec2, f32)> {
        let denom = dir.dot(self.normal);
        if denom > -1e-4 {
            return None;
        }
        let t = (self.centre - origin).dot(self.normal) / denom;
        if !(0.0..=max).contains(&t) {
            return None;
        }
        let p = origin + dir * t - self.centre;
        let uv = Vec2::new(p.dot(self.right) / self.size.x + 0.5, 0.5 - p.dot(self.up) / self.size.y);
        (uv.cmpge(Vec2::ZERO).all() && uv.cmple(Vec2::ONE).all()).then_some((uv, t))
    }
}

// ---------------------------------------------------------------------------------------------- the prop

/// What a part of a console is made of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PartLook {
    /// The dark frame and housing, the foot, a bench plinth.
    Frame,
    /// The cream hood, back and column.
    Cream,
    /// The teal strip.
    Accent,
    /// The screen (its UI texture): a quad of `size.x` x `size.y`.
    Screen,
}

/// One part of a console: a box of `size` (the screen: a quad) at `at`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Part {
    pub look: PartLook,
    pub size: Vec3,
    pub at: Transform,
}

/// A console's parts for its screen `frame`, standing on the floor (or bench) at height `floor` under it (none found:
/// a column a metre down).
pub fn console_parts(frame: &ScreenFrame, spec: &ConsoleSpec, floor: Option<f32>) -> Vec<Part> {
    let (w, h, b, d) = (frame.size.x, frame.size.y, spec.bezel_m, spec.housing_d_m);
    let tilt = frame.transform().rotation;
    let c = frame.centre;
    let n = frame.normal;
    let mut parts = vec![
        Part {
            look: PartLook::Screen,
            size: Vec3::new(w, h, 1.0),
            at: Transform { translation: c + n * 0.004, ..frame.transform() },
        },
        Part {
            look: PartLook::Frame,
            size: Vec3::new(w + 2.0 * b, h + 2.0 * b, d),
            at: Transform::from_translation(c - n * (d * 0.5)).with_rotation(tilt),
        },
        Part {
            look: PartLook::Cream,
            size: Vec3::new(w + 2.0 * b + 0.03, 0.026, d + 0.03),
            at: Transform::from_translation(c + frame.up * (h * 0.5 + b + 0.011) - n * (d * 0.5 - 0.012))
                .with_rotation(tilt),
        },
        Part {
            look: PartLook::Cream,
            size: Vec3::new(w + 2.0 * b - 0.04, h + 2.0 * b - 0.04, 0.02),
            at: Transform::from_translation(c - n * (d + 0.008)).with_rotation(tilt),
        },
        Part {
            look: PartLook::Accent,
            size: Vec3::new(w * 0.7, (b * 0.35).max(0.006), 0.004),
            at: Transform::from_translation(c - frame.up * (h * 0.5 + b * 0.5) + n * 0.003).with_rotation(tilt),
        },
    ];
    // What it stands on: under the housing's middle, from its lowest edge.
    let low = c - frame.up * (h * 0.5 + b) - n * d;
    let under = (c - n * (d * 0.5)).with_y(0.0);
    let yaw = Transform::IDENTITY.looking_to(-frame.toward, Vec3::Y).rotation;
    let floor_y = floor.unwrap_or(low.y - 1.0);
    let gap = (low.y - floor_y).max(0.0);
    if gap <= spec.on_bench_m {
        // On a bench: a dark plinth under it.
        parts.push(Part {
            look: PartLook::Frame,
            size: Vec3::new(w * 0.6, gap + 0.03, 0.16),
            at: Transform::from_translation(under + Vec3::Y * (floor_y + (gap + 0.03) * 0.5)).with_rotation(yaw),
        });
    } else {
        let (fw, fd, fh) = spec.foot;
        parts.push(Part {
            look: PartLook::Frame,
            size: Vec3::new(fw, fh, fd),
            at: Transform::from_translation(under + Vec3::Y * (floor_y + fh * 0.5)).with_rotation(yaw),
        });
        let col = gap - fh + 0.03;
        parts.push(Part {
            look: PartLook::Cream,
            size: Vec3::new(spec.stand_w_m, col, spec.stand_w_m),
            at: Transform::from_translation(under + Vec3::Y * (floor_y + fh + col * 0.5)).with_rotation(yaw),
        });
    }
    parts
}

// ---------------------------------------------------------------------------------------------- the screen's UI

/// What a console's screen item does (`range::menu` works it on F).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ConsoleItem {
    /// The big button: START, STOP, RESET DUMMIES.
    Main,
    /// An option row stepped back (-1) or on (+1).
    Row(ConsoleRow, i8),
    /// The full menu.
    AllOptions,
}

/// The screen's items and where they are on it (uv rectangles, v down), for its option `rows`.
pub fn layout(rows: &[ConsoleRow]) -> Vec<(Rect, ConsoleItem)> {
    let mut out = vec![(Rect::new(0.25, 0.17, 0.75, 0.34), ConsoleItem::Main)];
    for (i, row) in rows.iter().take(4).enumerate() {
        let y0 = 0.45 + 0.11 * i as f32;
        let y1 = y0 + 0.095;
        out.push((Rect::new(0.37, y0, 0.47, y1), ConsoleItem::Row(*row, -1)));
        out.push((Rect::new(0.48, y0, 0.84, y1), ConsoleItem::Row(*row, 1)));
        out.push((Rect::new(0.85, y0, 0.95, y1), ConsoleItem::Row(*row, 1)));
    }
    out.push((Rect::new(0.05, 0.9, 0.45, 0.98), ConsoleItem::AllOptions));
    out
}

/// The item at a point of the screen (uv, v down), if any.
pub fn item_at(cells: &[(Rect, ConsoleItem)], uv: Vec2) -> Option<ConsoleItem> {
    cells.iter().find(|(r, _)| r.contains(uv)).map(|(_, i)| *i)
}

/// What a console's screen says.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ScreenContent {
    pub title: String,
    /// READY, STARTS IN 3, the clock (with the owner's name when it is someone else's run), DONE.
    pub state: String,
    /// The big button's word, and whether it does anything for this player.
    pub main: String,
    pub main_on: bool,
    /// A finished run's numbers.
    pub results: String,
    /// The option rows: the row, its label, its value, whether it can be changed now.
    pub rows: Vec<(ConsoleRow, String, String, bool)>,
    pub hover: Option<ConsoleItem>,
}

/// The setup a console shows: its station's (the last run's or the last one set), else the station's default.
pub fn shown_setup(
    modes: &RangeModesFile,
    def: &StationDef,
    geo: &StationGeo,
    st: Option<&StationState>,
) -> Option<Setup> {
    st.and_then(|s| s.setup.clone()).or_else(|| Setup::default_for(modes, def, geo))
}

/// What station `def`'s console shows player `me` (its state `st`, the item `hover` under their crosshair).
pub fn screen_content(
    modes: &RangeModesFile,
    def: &StationDef,
    geo: &StationGeo,
    st: Option<&StationState>,
    me: Option<u64>,
    hover: Option<ConsoleItem>,
) -> ScreenContent {
    let setup = shown_setup(modes, def, geo, st);
    let rows = console_rows(modes, def, setup.as_ref());
    let armor = st.map_or(modes.yard.armor, |s| s.yard_armor);
    if def.kind == StationKind::GrenadeYard {
        return ScreenContent {
            title: def.name.clone(),
            state: "THROWABLES REFILL HERE".into(),
            main: "RESET DUMMIES".into(),
            main_on: true,
            results: String::new(),
            rows: rows
                .iter()
                .map(|r| (*r, r.label(modes, None).to_string(), row_value(modes, *r, None, armor), true))
                .collect(),
            hover,
        };
    }
    let phase = st.map_or(Phase::Idle, |s| s.phase);
    let mine = st.is_some_and(|s| s.owner.is_some() && s.owner == me);
    let others = st.filter(|_| phase.live() && !mine).map(|s| s.owner_name.to_uppercase());
    let clock = st.map_or(0.0, |s| s.clock_s);
    let state = match phase {
        Phase::Idle => "READY".to_string(),
        Phase::Countdown => format!("STARTS IN {}", clock.ceil().max(1.0) as u32),
        Phase::Running => match &others {
            Some(name) => format!("{name} · {}", super::board::clock(clock)),
            None => super::board::clock(clock),
        },
        Phase::Done { stopped: true } => "STOPPED".into(),
        Phase::Done { stopped: false } => "DONE".into(),
    };
    let (main, main_on) = match (phase.live(), mine) {
        (true, true) => ("STOP", true),
        (true, false) => ("IN USE", false),
        _ => ("START", true),
    };
    let results = match (phase, st, setup.as_ref().and_then(|s| modes.drill(&s.drill))) {
        (Phase::Done { .. }, Some(s), Some(d)) => {
            format!("SCORE {}  ·  {}", s.tally.score, results_line(d.kind, &s.tally))
        }
        _ => String::new(),
    };
    let free = !phase.live();
    ScreenContent {
        title: def.name.clone(),
        state,
        main: main.into(),
        main_on,
        results,
        rows: rows
            .iter()
            .map(|r| {
                (*r, r.label(modes, setup.as_ref()).to_string(), row_value(modes, *r, setup.as_ref(), armor), free)
            })
            .collect(),
        hover,
    }
}

// ---------------------------------------------------------------------------------------------- spawning and drawing

#[derive(Resource, Default)]
struct Consoles {
    map: Option<String>,
    list: Vec<ConsoleEntry>,
    scanlines: Option<Handle<Image>>,
}

struct ConsoleEntry {
    index: u16,
    camera: Entity,
    ui: Entity,
    size: UVec2,
    centre: Vec3,
    shown: Option<ScreenContent>,
    draw_frames: u8,
}

/// A console prop's root (its parts are its children).
#[derive(Component, Debug, Clone, Copy)]
pub struct ConsoleLook {
    /// Its station (the map's list index): for tests and inspectors, nothing reads it at run time.
    #[allow(dead_code)]
    pub index: u16,
}

/// A console's materials, one per look.
fn materials_for(
    spec: &ConsoleSpec,
    screen: Handle<Image>,
    mats: &mut Assets<StandardMaterial>,
) -> [(PartLook, Handle<StandardMaterial>); 4] {
    let cream = hex(spec.cream, 1.0);
    let accent = hex(spec.accent, 1.0).to_linear();
    [
        (
            PartLook::Frame,
            mats.add(StandardMaterial {
                base_color: hex(spec.frame, 1.0),
                perceptual_roughness: 0.55,
                metallic: 0.3,
                ..default()
            }),
        ),
        (PartLook::Cream, mats.add(StandardMaterial { base_color: cream, perceptual_roughness: 0.6, ..default() })),
        (
            PartLook::Accent,
            mats.add(StandardMaterial {
                base_color: hex(spec.accent, 1.0),
                emissive: LinearRgba::rgb(accent.red * 3.0, accent.green * 3.0, accent.blue * 3.0),
                ..default()
            }),
        ),
        (
            PartLook::Screen,
            mats.add(StandardMaterial {
                base_color: LinearRgba::new(spec.glow, spec.glow, spec.glow, 1.0).into(),
                base_color_texture: Some(screen),
                unlit: true,
                ..default()
            }),
        ),
    ]
}

/// A console for each station of the match's map (rebuilt when the map changes, once its level is in).
#[allow(clippy::too_many_arguments)]
fn build_consoles(
    view: Res<RangeView>,
    rdata: Res<RangeData>,
    level: Option<Res<CurrentLevel>>,
    ui_scale: Option<Res<UiScale>>,
    mut consoles: ResMut<Consoles>,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    mut commands: Commands,
) {
    if consoles.map == view.map {
        return;
    }
    let Some(level) = level else { return };
    for e in consoles.list.drain(..) {
        commands.entity(e.camera).try_despawn();
        commands.entity(e.ui).try_despawn();
    }
    consoles.map = view.map.clone();
    let spec = rdata.modes.console;
    if consoles.scanlines.is_none() {
        consoles.scanlines = Some(images.add(scanline_tile(&rdata.modes.board)));
    }
    let (cube, quad) = (meshes.add(Cuboid::new(1.0, 1.0, 1.0)), meshes.add(Rectangle::new(1.0, 1.0)));
    let scale = ui_scale.map_or(1.0, |s| s.0);
    for (i, (def, geo)) in view.stations.iter().enumerate() {
        let frame = screen_frame(geo, &spec);
        let low = frame.centre - frame.up * (frame.size.y * 0.5 + spec.bezel_m) - frame.normal * spec.housing_d_m;
        let floor = level.world.raycast(low + Vec3::Y * 0.01, Vec3::NEG_Y, 3.0).map(|(d, _)| low.y + 0.01 - d);
        let size = UVec2::new(
            (frame.size.x * spec.px_per_m).round().max(64.0) as u32,
            (frame.size.y * spec.px_per_m).round().max(32.0) as u32,
        );
        let (camera, ui, image) = spawn_surface(
            &mut commands,
            &mut images,
            size,
            scale,
            hex(spec.glass, 1.0),
            &format!("Console {}", def.id),
        );
        let looks = materials_for(&spec, image, &mut mats);
        let root = commands
            .spawn((
                Name::new(format!("Console {}", def.id)),
                ConsoleLook { index: i as u16 },
                Transform::IDENTITY,
                Visibility::Inherited,
                DespawnOnExit(AppState::InGame),
            ))
            .id();
        for p in console_parts(&frame, &spec, floor) {
            let mat = looks.iter().find(|(l, _)| *l == p.look).map(|(_, m)| m.clone()).unwrap_or_default();
            let mesh = if p.look == PartLook::Screen { quad.clone() } else { cube.clone() };
            let mut part = commands.spawn((
                Mesh3d(mesh),
                MeshMaterial3d(mat),
                Transform { scale: p.size, ..p.at },
                Visibility::Inherited,
                ChildOf(root),
            ));
            if matches!(p.look, PartLook::Screen | PartLook::Accent) {
                part.insert((NotShadowCaster, NotShadowReceiver));
            }
        }
        consoles.list.push(ConsoleEntry {
            index: i as u16,
            camera,
            ui,
            size,
            centre: frame.centre,
            shown: None,
            draw_frames: 2,
        });
    }
}

/// Lay a console's screen out again.
fn lay_out(
    commands: &mut Commands,
    fonts: &UiFonts,
    spec: &ConsoleSpec,
    scanlines: Option<Handle<Image>>,
    ui: Entity,
    size: UVec2,
    c: &ScreenContent,
) {
    let h = size.y as f32;
    let (ink, dim, fill, glass) = (hex(spec.ink, 1.0), hex(spec.dim, 1.0), hex(spec.hover, 1.0), hex(spec.glass, 1.0));
    let cells = layout(&c.rows.iter().map(|r| r.0).collect::<Vec<_>>());
    let at = |r: Rect| Node {
        position_type: PositionType::Absolute,
        left: percent(r.min.x * 100.0),
        top: percent(r.min.y * 100.0),
        width: percent(r.width() * 100.0),
        height: percent(r.height() * 100.0),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        border: UiRect::all(px((h * 0.006).max(1.0))),
        ..default()
    };
    let rect_of = |item: ConsoleItem| cells.iter().find(|(_, i)| *i == item).map(|(r, _)| *r);
    commands.entity(ui).despawn_children().with_children(|r| {
        r.spawn((
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                border: UiRect::all(px((h * 0.008).max(1.0))),
                ..default()
            },
            BorderColor::all(dim),
        ));
        r.spawn((Node { position_type: PositionType::Absolute, left: percent(5), top: percent(3), ..default() },))
            .with_children(|t| {
                t.spawn(fonts.text(&c.title, Face::Display, 700, h * 0.075, ink, 0.12));
            });
        r.spawn((Node { position_type: PositionType::Absolute, right: percent(5), top: percent(4), ..default() },))
            .with_children(|t| {
                t.spawn(fonts.text(&c.state, Face::Display, 600, h * 0.06, dim, 0.1));
            });
        // A button or a step cell: its frame, lit when the crosshair is on it.
        let cell = |r: &mut ChildSpawnerCommands, rect: Rect, text: &str, size_k: f32, on: bool, hovered: bool| {
            let (bg, fg, border) = match (on, hovered) {
                (true, true) => (fill, glass, fill),
                (true, false) => (Color::NONE, ink, dim),
                (false, _) => (Color::NONE, dim.with_alpha(0.5), dim.with_alpha(0.35)),
            };
            r.spawn((at(rect), BackgroundColor(bg), BorderColor::all(border))).with_children(|b| {
                b.spawn(fonts.text(text, Face::Display, 700, h * size_k, fg, 0.1));
            });
        };
        if let Some(rect) = rect_of(ConsoleItem::Main) {
            cell(r, rect, &c.main, 0.1, c.main_on, c.hover == Some(ConsoleItem::Main));
        }
        if !c.results.is_empty() {
            r.spawn(Node {
                position_type: PositionType::Absolute,
                left: percent(5),
                top: percent(36),
                width: percent(90),
                justify_content: JustifyContent::Center,
                ..default()
            })
            .with_children(|t| {
                t.spawn(fonts.text(&c.results, Face::Display, 600, h * 0.05, ink, 0.06));
            });
        }
        for (i, (row, label, value, on)) in c.rows.iter().enumerate().take(4) {
            let y0 = 0.45 + 0.11 * i as f32;
            r.spawn(Node {
                position_type: PositionType::Absolute,
                left: percent(5),
                top: percent(y0 * 100.0),
                width: percent(31),
                height: percent(9.5),
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|t| {
                t.spawn(fonts.text(label, Face::Display, 600, h * 0.055, dim, 0.12));
            });
            for (item, text) in [(ConsoleItem::Row(*row, -1), "−"), (ConsoleItem::Row(*row, 1), "+")] {
                let rect = cells.iter().filter(|(_, x)| *x == item).map(|(r, _)| *r).min_by(|a, b| {
                    // the − and + boxes are the narrow ones (the value cell steps on too)
                    a.width().total_cmp(&b.width())
                });
                if let Some(rect) = rect {
                    cell(r, rect, text, 0.08, *on, c.hover == Some(item));
                }
            }
            if let Some((rect, _)) = cells.iter().find(|(rc, x)| *x == ConsoleItem::Row(*row, 1) && rc.width() > 0.2) {
                cell(r, *rect, value, 0.065, *on, false);
            }
        }
        if let Some(rect) = rect_of(ConsoleItem::AllOptions) {
            cell(r, rect, "ALL OPTIONS", 0.05, true, c.hover == Some(ConsoleItem::AllOptions));
        }
        r.spawn(Node { position_type: PositionType::Absolute, right: percent(5), top: percent(91), ..default() })
            .with_children(|t| {
                t.spawn(fonts.text("LOOK + F", Face::Display, 600, h * 0.045, dim, 0.14));
            });
        if let Some(tile) = scanlines {
            r.spawn((
                Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), ..default() },
                ImageNode::new(tile).with_mode(NodeImageMode::Tiled { tile_x: true, tile_y: true, stretch_value: 1.0 }),
            ));
        }
    });
}

/// Each console's screen: laid out again when what it says (or the item under our crosshair) changes, drawn on the
/// next frames. Far consoles keep their last picture.
#[allow(clippy::too_many_arguments)]
fn fill_screens(
    view: Res<RangeView>,
    rdata: Res<RangeData>,
    fonts: Res<UiFonts>,
    target: Res<ConsoleTarget>,
    stations: Query<&RangeStation>,
    me: Query<&PlayerId, With<Controlled>>,
    eye: Query<&GlobalTransform, With<ViewCamera>>,
    mut consoles: ResMut<Consoles>,
    mut cameras: Query<&mut Camera>,
    mut commands: Commands,
) {
    let spec = rdata.modes.console;
    let me = me.iter().next().map(|p| p.0);
    let eye = eye.iter().next().map(|e| e.translation());
    let scanlines = consoles.scanlines.clone();
    for c in &mut consoles.list {
        let near = eye.is_none_or(|e| e.distance(c.centre) <= spec.draw_m);
        if near && let Some((def, geo)) = view.get(c.index) {
            let st = stations.iter().find(|s| s.0.index == c.index).map(|s| &s.0);
            let hover = target.item.filter(|_| target.station == Some(c.index));
            let content = screen_content(&rdata.modes, def, geo, st, me, hover);
            if c.shown.as_ref() != Some(&content) {
                lay_out(&mut commands, &fonts, &spec, scanlines.clone(), c.ui, c.size, &content);
                c.shown = Some(content);
                c.draw_frames = 3;
            }
        }
        let draw = c.draw_frames > 0;
        c.draw_frames = c.draw_frames.saturating_sub(1);
        if let Ok(mut cam) = cameras.get_mut(c.camera)
            && cam.is_active != draw
        {
            cam.is_active = draw;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vetf_sim::drill::StationsFile;

    fn fjord() -> Vec<StationDef> {
        StationsFile::embedded().for_map("fjord_range").to_vec()
    }

    #[test]
    fn the_screen_slopes_back_from_the_shooter_and_rays_find_its_items() {
        let modes = RangeModesFile::embedded();
        let spec = modes.console;
        let def = fjord().into_iter().find(|s| s.id == "main").unwrap();
        let geo = def.geo();
        let f = screen_frame(&geo, &spec);
        // It faces the mark, sloping up: the shooter looking down at it sees its face.
        let eye = geo.stand + Vec3::Y * 1.6;
        assert!(f.normal.dot(eye - geo.console) > 0.0 && f.normal.y > 0.5);
        assert!(f.right.dot(geo.right) > 0.99, "its right is the shooter's right");
        let (uv, t) = f.uv(eye, (f.centre - eye).normalize(), 2.2).expect("the middle");
        assert!(uv.abs_diff_eq(Vec2::splat(0.5), 1e-3) && t < 1.5);
        let corner = f.centre + f.up * (f.size.y * 0.49) - f.right * (f.size.x * 0.49);
        let (uv, _) = f.uv(eye, (corner - eye).normalize(), 2.2).unwrap();
        assert!(uv.x < 0.02 && uv.y < 0.02, "top left: {uv}");
        assert!(f.uv(eye, Vec3::NEG_Y, 2.2).is_none(), "the floor is no screen");
        assert!(f.uv(f.centre - f.normal, f.normal, 2.2).is_none(), "nothing from behind");
        // Every item of the main range's screen is under some point of it, and a point finds its item.
        let rows = console_rows(&modes, &def, Setup::default_for(&modes, &def, &geo).as_ref());
        let cells = layout(&rows);
        assert_eq!(cells.len(), 1 + rows.len() * 3 + 1);
        for (r, item) in &cells {
            assert!(r.min.cmpge(Vec2::ZERO).all() && r.max.cmple(Vec2::ONE).all());
            assert_eq!(item_at(&cells, r.center()), Some(*item));
        }
        assert_eq!(item_at(&cells, Vec2::new(0.5, 0.25)), Some(ConsoleItem::Main));
        assert_eq!(item_at(&cells, Vec2::new(0.42, 0.5)), Some(ConsoleItem::Row(ConsoleRow::Drill, -1)));
        assert_eq!(item_at(&cells, Vec2::new(0.9, 0.61)), Some(ConsoleItem::Row(ConsoleRow::Distance, 1)));
        assert_eq!(item_at(&cells, Vec2::new(0.5, 0.05)), None, "the title is no item");
    }

    /// DIRECTION_LOG 37: half the fjord's consoles did not show. Every station's console is the game's own prop now:
    /// a screen, a frame, a cream hood and a stand (a column or a bench plinth) that reaches down to what it stands on.
    #[test]
    fn every_station_console_is_a_whole_prop_on_its_floor() {
        let modes = RangeModesFile::embedded();
        let spec = modes.console;
        let level = vetf_sim::maps::fjord_range();
        for def in fjord() {
            let geo = def.geo();
            let f = screen_frame(&geo, &spec);
            let low = f.centre - f.up * (f.size.y * 0.5 + spec.bezel_m) - f.normal * spec.housing_d_m;
            let floor = level.world.raycast(low + Vec3::Y * 0.01, Vec3::NEG_Y, 3.0).map(|(d, _)| low.y + 0.01 - d);
            let floor_y = floor.unwrap_or_else(|| panic!("{}: nothing under the console", def.id));
            let parts = console_parts(&f, &spec, floor);
            let has = |l: PartLook| parts.iter().filter(|p| p.look == l).count();
            assert_eq!(has(PartLook::Screen), 1, "{}", def.id);
            assert!(has(PartLook::Frame) >= 2 && has(PartLook::Cream) >= 2 && has(PartLook::Accent) == 1, "{}", def.id);
            let bottom = parts
                .iter()
                .filter(|p| p.look != PartLook::Screen)
                .map(|p| p.at.translation.y - p.size.y * 0.5)
                .fold(f32::INFINITY, f32::min);
            assert!((bottom - floor_y).abs() < 0.05, "{}: the stand reaches the floor ({bottom} vs {floor_y})", def.id);
            let bench = parts.iter().any(|p| p.look == PartLook::Frame && p.size.z > 0.15 && p.size.z < 0.17);
            assert_eq!(bench, def.id == "main" || def.id.starts_with("recoil"), "{}: on a bench", def.id);
        }
    }

    #[test]
    fn the_screen_says_start_or_stop_or_in_use_and_locks_its_options_during_a_run() {
        let modes = RangeModesFile::embedded();
        let def = fjord().into_iter().find(|s| s.id == "main").unwrap();
        let geo = def.geo();
        let idle = screen_content(&modes, &def, &geo, None, Some(1), None);
        assert_eq!(
            (idle.title.as_str(), idle.state.as_str(), idle.main.as_str(), idle.main_on),
            ("MAIN RANGE", "READY", "START", true)
        );
        let labels: Vec<&str> = idle.rows.iter().map(|r| r.1.as_str()).collect();
        assert_eq!(labels, ["DRILL", "DISTANCE", "BEHAVIOUR", "DIFFICULTY"]);
        assert_eq!(idle.rows[0].2, "FREE LANE");
        assert!(idle.rows.iter().all(|r| r.3));
        let mut st = StationState::new(0, "main");
        st.setup = Setup::default_for(&modes, &def, &geo);
        st.owner = Some(1);
        st.owner_name = "Wren".into();
        st.phase = Phase::Running;
        st.clock_s = 12.0;
        let mine = screen_content(&modes, &def, &geo, Some(&st), Some(1), Some(ConsoleItem::Main));
        assert_eq!((mine.main.as_str(), mine.main_on, mine.state.as_str()), ("STOP", true, "0:12.0"));
        assert!(mine.rows.iter().all(|r| !r.3), "locked while it runs");
        let theirs = screen_content(&modes, &def, &geo, Some(&st), Some(2), None);
        assert_eq!((theirs.main.as_str(), theirs.main_on, theirs.state.as_str()), ("IN USE", false, "WREN · 0:12.0"));
        st.phase = Phase::Done { stopped: false };
        st.tally.score = 800;
        let done = screen_content(&modes, &def, &geo, Some(&st), Some(2), None);
        assert!(done.results.starts_with("SCORE 800  ·  KILLS"), "{}", done.results);
        assert_eq!(done.main, "START");
        let yard = fjord().into_iter().find(|s| s.id == "yard").unwrap();
        let y = screen_content(&modes, &yard, &yard.geo(), None, None, None);
        assert_eq!((y.main.as_str(), y.rows.len(), y.rows[0].2.as_str()), ("RESET DUMMIES", 1, "T2"));
    }

    /// The consoles spawn as visible meshes for every station of the map (headless: the spawn system alone).
    #[test]
    fn every_station_gets_a_visible_console() {
        let mut app = App::new();
        app.init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .init_resource::<Assets<Image>>()
            .init_resource::<Consoles>()
            .insert_resource(RangeData {
                modes: std::sync::Arc::new(RangeModesFile::embedded()),
                stations: std::sync::Arc::new(StationsFile::embedded()),
            })
            .insert_resource(CurrentLevel(std::sync::Arc::new(vetf_sim::maps::fjord_range())))
            .add_systems(Update, build_consoles);
        let defs = fjord();
        app.insert_resource(RangeView {
            map: Some("fjord_range".into()),
            stations: defs.iter().map(|s| (s.clone(), s.geo())).collect(),
        });
        app.update();
        let world = app.world_mut();
        let mut roots = world.query::<(Entity, &ConsoleLook, &Visibility, &Children)>();
        let roots: Vec<(Entity, u16, Visibility, Vec<Entity>)> =
            roots.iter(world).map(|(e, c, v, ch)| (e, c.index, *v, ch.iter().collect())).collect();
        assert_eq!(roots.len(), defs.len(), "one console per station");
        for (_, index, vis, children) in roots {
            assert_ne!(vis, Visibility::Hidden);
            let meshes = children.iter().filter(|c| world.get::<Mesh3d>(**c).is_some()).count();
            assert!(meshes >= 6, "station {index}: {meshes} meshes");
            assert!(children.iter().all(|c| world.get::<Visibility>(*c) != Some(&Visibility::Hidden)));
            let screen = children
                .iter()
                .filter_map(|c| world.get::<Transform>(*c))
                .any(|t| t.translation.distance(defs[index as usize].geo().console) < 0.01);
            assert!(screen, "station {index}: the screen sits on its console point");
        }
    }
}
