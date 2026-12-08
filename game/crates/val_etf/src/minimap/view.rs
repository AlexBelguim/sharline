//! The minimap and full map widgets in the world: spawning them, the Map key, the gunfire pings, the snapshot of the
//! match the markers are made from, and drawing it all each frame.

use super::markers::{self, ExtractMark, Glyph, Key, Layout, MapIcon, Me, Other, Palette, Snapshot, Spec, ViewKind};
use super::{HudScramble, MapMaterial, MapState, MapUniform, MinimapLook, MinimapObjectives};
use crate::AppState;
use crate::client::{BindDevices, Feedback, LocalControl};
use crate::config::{Cli, CurrentLevel, Data};
use crate::extraction::CurrentExtraction;
use crate::hud::HudSafeArea;
use crate::render::ViewCamera;
use crate::screens::Screens;
use crate::settings::{Action, Minimap as MinimapSetting, Settings};
use crate::ui_kit::{self as kit, Face, UiFonts};
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use lightyear::prelude::*;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use vetf_net::*;
use vetf_sim::level::Team;
use vetf_sim::minimap::{MinimapData, Profile, ProfileRules, Shape, WidgetFrame, ping_for};

/// Over the HUD and the world markers, under the scoreboard (50) and the hub screens (100+).
const FULL_MAP_Z: i32 = 40;

// ---------------------------------------------------------------------------------------------- components

/// The HUD minimap (the material node in the HUD's safe area).
#[derive(Component)]
pub(crate) struct MinimapWidget;

/// The line under the minimap: the map's name, and NORTH UP / ROTATING.
#[derive(Component)]
struct FooterRow;
#[derive(Component)]
struct FooterMap;
#[derive(Component)]
struct FooterMode;

/// The full map overlay, its map node, its title, its legend and its extract list.
#[derive(Component)]
pub(crate) struct FullMapRoot;
#[derive(Component)]
pub(crate) struct FullMapNode;
#[derive(Component)]
struct FullMapTitle;
#[derive(Component)]
struct FullMapSub;
#[derive(Component)]
struct FullMapHint;
#[derive(Component)]
struct Legend;
#[derive(Component)]
struct SidePanel;

/// The layer a view's markers live in.
#[derive(Component)]
pub(crate) struct MarkerLayer(pub ViewKind);

/// One marker: its anchor (at the point) and its glyph (the icon, or the label's text).
#[derive(Component)]
struct Marker {
    view: ViewKind,
    key: Key,
    glyph: Entity,
    text: bool,
}

#[derive(Component)]
struct GlyphNode;

/// The marker icons.
#[derive(Resource, Default)]
pub(crate) struct MapIcons(HashMap<MapIcon, Handle<Image>>);

impl MapIcons {
    fn get(&self, i: MapIcon) -> Handle<Image> {
        self.0.get(&i).cloned().unwrap_or_default()
    }
}

pub(super) fn load_icons(mut commands: Commands, server: Res<AssetServer>) {
    let icons = MapIcon::ALL.iter().map(|i| (*i, server.load(format!("ui/minimap/{}.png", i.file())))).collect();
    commands.insert_resource(MapIcons(icons));
}

// ---------------------------------------------------------------------------------------------- the snapshot

/// What the views draw this frame (built once, read by both).
#[derive(Resource, Default)]
pub(crate) struct Snap {
    /// A match with a picture: something to draw.
    pub ready: bool,
    pub profile: Option<Profile>,
    /// The mode has the minimap (its rule).
    pub shown: bool,
    pub data: Option<Snapshot>,
    pub map_title: String,
    pub extracts: Vec<ExtractInfo>,
}

/// An extract as the full map's side panel lists it.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ExtractInfo {
    pub name: String,
    pub kind: String,
    pub condition: String,
    pub open: bool,
    pub distance_m: Option<f32>,
}

/// The extraction placements' kind as the side panel writes it.
pub(crate) fn extract_kind_label(kind: &str, opens_at_s: Option<f64>) -> String {
    match kind {
        "always" => "ALWAYS OPEN".into(),
        "timed" => match opens_at_s {
            Some(s) => format!("TIMED · OPENS AT {:02}:{:02}", (s / 60.0) as u32, (s % 60.0) as u32),
            None => "TIMED".into(),
        },
        "paid" => "PAID".into(),
        "conditional" => "CONDITIONAL".into(),
        k => k.to_uppercase(),
    }
}

/// The condition's player-facing part (the placements note who it serves in brackets: "(E spawns: ...)").
pub(crate) fn extract_condition(text: &str) -> String {
    let main = text.split(" (").next().unwrap_or(text).trim();
    let side = text
        .split_once(" (")
        .and_then(|(_, rest)| rest.split_once(" spawns:"))
        .map(|(who, _)| who.trim())
        .filter(|who| matches!(*who, "E" | "W" | "ALL"));
    let mut out = main.to_string();
    if let Some(first) = out.get_mut(0..1) {
        first.make_ascii_uppercase();
    }
    match side {
        Some("ALL") => format!("{out} · every spawn"),
        Some("E") => format!("{out} · east spawns"),
        Some("W") => format!("{out} · west spawns"),
        _ => out,
    }
}

#[derive(SystemParam)]
pub(super) struct Inputs<'w, 's> {
    data: Res<'w, Data>,
    level: Option<Res<'w, CurrentLevel>>,
    extraction: Option<Res<'w, CurrentExtraction>>,
    /// An extraction raid on a code-built map (`crate::raid`): its extracts, and the extraction's rules.
    raid: Option<Res<'w, crate::raid::RaidView>>,
    control: Option<Res<'w, LocalControl>>,
    objectives: Res<'w, MinimapObjectives>,
    matches: Query<'w, 's, &'static MatchState>,
    royale: Query<'w, 's, &'static RoyaleState>,
    me: Query<'w, 's, (&'static PlayerId, &'static PlayerInfo, &'static PlayerMove), With<Controlled>>,
    others: Query<
        'w,
        's,
        (
            &'static PlayerId,
            &'static PlayerInfo,
            &'static PlayerMove,
            Option<&'static PlayerLook>,
            &'static Vitals,
            Option<&'static Score>,
        ),
        Without<Controlled>,
    >,
    camera: Query<'w, 's, &'static Transform, With<ViewCamera>>,
}

/// The gunfire this client heard of: an enemy's unsuppressed shot close enough pings.
pub(super) fn track_pings(
    time: Res<Time>,
    data: Res<Data>,
    level: Option<Res<CurrentLevel>>,
    mut feedback: ResMut<Feedback>,
    mut state: ResMut<MapState>,
    matches: Query<&MatchState>,
    me: Query<(&PlayerId, &PlayerInfo, &PlayerMove), With<Controlled>>,
    players: Query<(&PlayerId, &PlayerInfo)>,
    raid: Option<Res<crate::raid::RaidView>>,
) {
    let shots = std::mem::take(&mut feedback.gunfire);
    let (Some(m), Some(level)) = (matches.iter().next(), level) else {
        state.pings.clear();
        return;
    };
    let raid = raid.is_some_and(|r| r.active);
    let rules = *data.rules.minimap.get(raid_profile(m.mode, &level.name, raid));
    if let Some((my_id, my_info, my_move)) = me.iter().next() {
        for shot in shots {
            let theirs = players.iter().find(|(id, _)| id.0 == shot.shooter).and_then(|(_, i)| i.team);
            let hostile = shot.shooter != my_id.0 && !markers::is_ally(m.has_teams(), my_info.team, theirs);
            if ping_for(&rules, &shot, my_move.0.pos, hostile) {
                state.pings.add(shot.shooter, shot.at);
            }
        }
    }
    state.pings.tick(time.delta_secs(), rules.ping_s);
}

/// The minimap's profile: an extraction raid on a code-built map (`crate::raid`) plays by the extraction's rules.
fn raid_profile(mode: vetf_net::MatchMode, map: &str, raid: bool) -> Profile {
    if raid { Profile::Extraction } else { Profile::of(mode, map) }
}

/// The match as the markers need it.
pub(super) fn build_snapshot(
    inputs: &Inputs,
    pings: &vetf_sim::minimap::Pings,
) -> Option<(Profile, ProfileRules, Snapshot, Vec<ExtractInfo>, String)> {
    let level = inputs.level.as_ref()?;
    let m = inputs.matches.iter().next()?;
    let raid = inputs.raid.as_deref().filter(|r| r.active);
    let profile = raid_profile(m.mode, &level.name, raid.is_some());
    let rules = *inputs.data.rules.minimap.get(profile);
    let yaw = inputs.control.as_ref().map(|c| c.yaw);
    let me = match inputs.me.iter().next() {
        Some((id, info, mv)) => Some(Me { id: id.0, pos: mv.0.pos, yaw: yaw.unwrap_or(0.0), team: info.team }),
        None => inputs.camera.iter().next().map(|t| {
            let f = t.forward();
            Me { id: u64::MAX, pos: t.translation, yaw: (-f.x).atan2(-f.z), team: None }
        }),
    };
    let streaks = &inputs.data.rules.streaks;
    let others = inputs
        .others
        .iter()
        .map(|(id, info, mv, look, vitals, score)| Other {
            id: id.0,
            name: info.name.clone(),
            team: info.team,
            pos: mv.0.pos,
            yaw: look.map_or(0.0, |l| l.yaw),
            dead: vitals.health.dead,
            bounty: score.is_some_and(|s| streaks.reveal_for(m.mode, s.streak, false).is_some()),
        })
        .collect();
    let mut extracts = Vec::new();
    let mut info = Vec::new();
    if let Some(r) = raid {
        for x in &r.marks {
            extracts.push(ExtractMark { name: x.name.clone(), at: x.at, open: x.open });
            info.push(ExtractInfo {
                name: x.name.to_uppercase(),
                kind: x.kind.clone(),
                condition: x.condition.clone(),
                open: x.open,
                distance_m: me.map(|me| Vec2::new(me.pos.x - x.at.x, me.pos.z - x.at.z).length()),
            });
        }
        info.sort_by(|a, b| a.distance_m.unwrap_or(0.0).total_cmp(&b.distance_m.unwrap_or(0.0)));
    } else if let Some(x) =
        inputs.extraction.as_ref().filter(|_| vetf_sim::maps::extraction::is_extraction(&level.name))
    {
        let p = &x.0.placements;
        for e in p.extracts.iter().filter(|e| e.mode == "all" || e.mode == "extraction") {
            let b = vetf_sim::build_mode::collision::design_to_bevy(e.position, p.origin);
            let at = Vec3::new(b[0] as f32, b[1] as f32, b[2] as f32);
            let open = e.kind == "always";
            extracts.push(ExtractMark { name: e.name.clone(), at, open });
            info.push(ExtractInfo {
                name: e.name.to_uppercase(),
                kind: extract_kind_label(&e.kind, e.parameters.opens_at_seconds),
                condition: extract_condition(e.parameters.condition.as_deref().unwrap_or("")),
                open,
                distance_m: me.map(|me| Vec2::new(me.pos.x - at.x, me.pos.z - at.z).length()),
            });
        }
        info.sort_by(|a, b| a.distance_m.unwrap_or(0.0).total_cmp(&b.distance_m.unwrap_or(0.0)));
    }
    let mut spawns = Vec::new();
    for team in [Team::A, Team::B] {
        let points: Vec<Vec3> = level.spawns.iter().filter(|s| s.team == Some(team)).map(|s| s.pos).collect();
        if !points.is_empty() {
            spawns.push((team, points.iter().copied().sum::<Vec3>() / points.len() as f32));
        }
    }
    let snapshot = Snapshot {
        rules,
        teams: m.has_teams(),
        me,
        others,
        pings: pings.0.iter().map(|p| (p.shooter, p.at, p.age_s, rules.ping_s)).collect(),
        extracts,
        spawns,
        objectives: inputs.objectives.0.clone(),
    };
    Some((profile, rules, snapshot, info, crate::showhome_v3::map_title(&level.name).to_uppercase()))
}

// ---------------------------------------------------------------------------------------------- widgets

fn lin(c: Color) -> Vec4 {
    let l = c.to_linear();
    Vec4::new(l.red, l.green, l.blue, l.alpha)
}

fn hex(c: vetf_sim::minimap::Hex) -> Color {
    let [r, g, b] = c.rgb_f32();
    Color::srgba(r, g, b, c.alpha())
}

/// The minimap, once the HUD's safe area is there: top left, the picture and a layer for its markers, the footer.
pub(super) fn attach_widget(
    mut commands: Commands,
    look: Res<MinimapLook>,
    fonts: Res<UiFonts>,
    state: Res<MapState>,
    mut materials: ResMut<Assets<MapMaterial>>,
    area: Query<Entity, With<HudSafeArea>>,
    have: Query<(), With<MinimapWidget>>,
) {
    if !have.is_empty() {
        return;
    }
    let Some(area) = area.iter().next() else { return };
    let w = &look.widget;
    let column = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(4),
                ..kit::abs(Some(0.0), None, Some(0.0), None)
            },
            Pickable::IGNORE,
            ChildOf(area),
        ))
        .id();
    let material = materials.add(MapMaterial { u: MapUniform::default(), map: state.image.clone() });
    let widget = commands
        .spawn((
            MinimapWidget,
            MaterialNode(material),
            Node { width: px(w.size_px), height: px(w.size_px), overflow: Overflow::clip(), ..default() },
            Visibility::Hidden,
            Pickable::IGNORE,
            ChildOf(column),
        ))
        .id();
    // Ink and cel: an ink frame over the picture's edge (a child, so it hides with the map; no fill, no pick).
    let g = &kit::theme().geometry;
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            border: UiRect::all(px(g.line)),
            border_radius: BorderRadius::all(px(g.radius_small)),
            ..default()
        },
        BorderColor::all(kit::INK_COLOR),
        Pickable::IGNORE,
        ChildOf(widget),
    ));
    commands.spawn((
        MarkerLayer(ViewKind::Mini),
        Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), ..default() },
        Pickable::IGNORE,
        ChildOf(widget),
    ));
    commands.spawn((
        FooterRow,
        Node {
            width: px(w.size_px),
            justify_content: JustifyContent::SpaceBetween,
            padding: UiRect::axes(px(6), px(2)),
            display: if w.footer { Display::Flex } else { Display::None },
            ..default()
        },
        BackgroundColor(kit::PANEL.with_alpha(0.72)),
        Visibility::Hidden,
        Pickable::IGNORE,
        ChildOf(column),
        children![
            (FooterMap, fonts.text("", Face::Display, 600, 11.0, kit::TEXT_MID, 0.16), TextLayout::no_wrap()),
            (FooterMode, fonts.text("", Face::Display, 600, 11.0, kit::TEXT_MID, 0.16), TextLayout::no_wrap()),
        ],
    ));
}

/// The full map overlay (hidden until the Map key): the dim, a column with the title, the map and the legend, and
/// beside it the extract list (extraction rules).
pub(super) fn spawn_full_map(
    mut commands: Commands,
    fonts: Res<UiFonts>,
    look: Res<MinimapLook>,
    state: Res<MapState>,
    mut materials: ResMut<Assets<MapMaterial>>,
) {
    let root = commands
        .spawn((
            FullMapRoot,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                column_gap: px(18),
                ..default()
            },
            BackgroundColor(hex(look.full_map.dim)),
            GlobalZIndex(FULL_MAP_Z),
            Visibility::Hidden,
            Pickable::IGNORE,
            DespawnOnExit(AppState::InGame),
        ))
        .id();
    let column = commands
        .spawn((Node { flex_direction: FlexDirection::Column, row_gap: px(8), ..default() }, ChildOf(root)))
        .id();
    commands.spawn((
        Node { justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::FlexEnd, ..default() },
        ChildOf(column),
        children![
            (
                Node { flex_direction: FlexDirection::Column, ..default() },
                children![
                    (FullMapTitle, fonts.text("", Face::Display, 700, 30.0, kit::TEXT_HI, 0.06)),
                    (FullMapSub, fonts.text("", Face::Display, 600, 13.0, kit::TEXT_MID, 0.18)),
                ]
            ),
            (FullMapHint, fonts.text("", Face::Display, 600, 13.0, kit::TEXT_MID, 0.16)),
        ],
    ));
    let material = materials.add(MapMaterial { u: MapUniform::default(), map: state.image.clone() });
    let map = commands
        .spawn((
            FullMapNode,
            MaterialNode(material),
            Node { width: px(look.full_map.height_px), height: px(look.full_map.height_px), ..default() },
            Pickable::IGNORE,
            ChildOf(column),
        ))
        .id();
    commands.spawn((
        MarkerLayer(ViewKind::Full),
        Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), ..default() },
        Pickable::IGNORE,
        ChildOf(map),
    ));
    commands.spawn((
        Legend,
        Node { column_gap: px(18), align_items: AlignItems::Center, ..default() },
        ChildOf(column),
    ));
    commands.spawn((
        SidePanel,
        kit::panel(Node {
            flex_direction: FlexDirection::Column,
            width: px(look.full_map.side_px),
            padding: UiRect::all(px(14)),
            row_gap: px(10),
            display: Display::None,
            ..default()
        }),
        ChildOf(root),
    ));
}

/// The Map key opens and closes the full map; a hub screen over the match closes it.
pub(super) fn toggle_full_map(
    mut devices: BindDevices,
    settings: Res<Settings>,
    screens: Res<Screens>,
    snap: Res<Snap>,
    mut state: ResMut<MapState>,
) {
    if !screens.is_empty() || !snap.shown {
        state.full_open = false;
        return;
    }
    if settings.keybinds.just_pressed(Action::Map, &devices.read()) {
        state.full_open = !state.full_open;
    }
}

/// `--demo-ui map` holds the full map open; `--demo-ui minimap-emp` scrambles the HUD for 3 s in every 6.
pub(super) fn demo(cli: Res<Cli>, mut state: ResMut<MapState>, mut scramble: ResMut<HudScramble>) {
    match cli.demo_ui.as_deref() {
        Some("map") => state.full_open = true,
        Some("minimap-emp") if state.clock % 6.0 < 3.0 && scramble.left_s <= 0.0 => scramble.hit(1.0, 3.0),
        _ => {}
    }
}

#[derive(SystemParam)]
pub(super) struct Ui<'w, 's> {
    commands: Commands<'w, 's>,
    fonts: Res<'w, UiFonts>,
    icons: Res<'w, MapIcons>,
    materials: ResMut<'w, Assets<MapMaterial>>,
    mini: Query<
        'w,
        's,
        (&'static MaterialNode<MapMaterial>, &'static mut Visibility),
        (With<MinimapWidget>, Without<FullMapNode>, Without<FullMapRoot>, Without<FooterRow>),
    >,
    footer: Query<'w, 's, &'static mut Visibility, (With<FooterRow>, Without<MinimapWidget>, Without<FullMapRoot>)>,
    footer_text: Query<'w, 's, (&'static mut Text, Has<FooterMap>), Or<(With<FooterMap>, With<FooterMode>)>>,
    full_root: Query<'w, 's, &'static mut Visibility, (With<FullMapRoot>, Without<MinimapWidget>, Without<FooterRow>)>,
    full_map: Query<
        'w,
        's,
        (&'static MaterialNode<MapMaterial>, &'static mut Node),
        (With<FullMapNode>, Without<Marker>, Without<GlyphNode>, Without<SidePanel>),
    >,
    titles: Query<
        'w,
        's,
        (&'static mut Text, Has<FullMapTitle>, Has<FullMapSub>),
        (Or<(With<FullMapTitle>, With<FullMapSub>, With<FullMapHint>)>, Without<FooterMap>, Without<FooterMode>),
    >,
    legend: Query<'w, 's, Entity, With<Legend>>,
    side: Query<
        'w,
        's,
        (Entity, &'static mut Node),
        (With<SidePanel>, Without<Marker>, Without<GlyphNode>, Without<FullMapNode>),
    >,
    layers: Query<
        'w,
        's,
        (Entity, &'static MarkerLayer, &'static mut Visibility),
        (Without<MinimapWidget>, Without<FullMapRoot>, Without<FooterRow>),
    >,
    markers: Query<
        'w,
        's,
        (Entity, &'static Marker, &'static mut Node),
        (Without<GlyphNode>, Without<FullMapNode>, Without<SidePanel>),
    >,
    glyphs: Query<
        'w,
        's,
        (
            &'static mut Node,
            Option<&'static mut ImageNode>,
            Option<&'static mut Text>,
            Option<&'static mut TextColor>,
            &'static mut UiTransform,
        ),
        (
            With<GlyphNode>,
            Without<Marker>,
            Without<FullMapNode>,
            Without<SidePanel>,
            Without<FooterMap>,
            Without<FooterMode>,
            Without<FullMapTitle>,
            Without<FullMapSub>,
            Without<FullMapHint>,
        ),
    >,
}

/// The last list the full map's side panel and legend were built from (rebuilt when it changes).
#[derive(Default)]
pub(super) struct Built {
    side: String,
    legend: String,
}

/// Each frame: the snapshot, then the minimap (its picture, frame and markers) and, while open, the full map.
#[allow(clippy::too_many_arguments)]
pub(super) fn update_views(
    time: Res<Time>,
    look: Res<MinimapLook>,
    settings: Res<Settings>,
    screens: Res<Screens>,
    scramble: Res<HudScramble>,
    inputs: Inputs,
    mut state: ResMut<MapState>,
    mut ui: Ui,
    mut built: Local<Built>,
    mut snap: ResMut<Snap>,
) {
    state.clock += time.delta_secs();
    match build_snapshot(&inputs, &state.pings) {
        Some((profile, rules, data, extracts, title)) => {
            snap.ready = state.bounds.is_some();
            snap.profile = Some(profile);
            snap.shown = inputs.data.rules.minimap.shown(profile, None) && rules.minimap;
            snap.data = Some(data);
            snap.extracts = extracts;
            snap.map_title = title;
        }
        None => *snap = Snap::default(),
    }
    let sc = look.scramble.clone();
    let scrambled = scramble.level(sc.fade_s);
    let markers_hidden = scrambled > sc.hide_above;
    let (ally, enemy) = settings.team_colors();
    let c = &look.colors;
    let pal = Palette {
        ally,
        enemy,
        you: hex(c.you),
        extract: hex(c.extract),
        extract_closed: hex(c.extract_closed),
        bounty: hex(c.bounty),
        north: hex(c.north),
        label: hex(c.poi_label),
    };
    let north_up = settings.hud.minimap == MinimapSetting::NorthUp;
    let (Some(bounds), Some(data), Some(profile)) = (state.bounds.clone(), snap.data.clone(), snap.profile) else {
        for (_, mut v) in &mut ui.mini {
            v.set_if_neq(Visibility::Hidden);
        }
        for mut v in &mut ui.footer {
            v.set_if_neq(Visibility::Hidden);
        }
        for mut v in &mut ui.full_root {
            v.set_if_neq(Visibility::Hidden);
        }
        return;
    };

    // The battle royale's circles (none in other modes).
    let royale = inputs.matches.iter().next().filter(|m| m.mode.is_royale()).and(inputs.royale.iter().next());
    let zones = crate::royale::map::zone_uniforms(&bounds, royale);

    // --- the minimap
    let mini_on = snap.ready && snap.shown && settings.hud.show_minimap;
    let w = &look.widget;
    let half = w.size_px * 0.5;
    let zoom = look.zoom.get(profile);
    let centre = data.me.map_or(Vec2::ZERO, |me| Vec2::new(me.pos.x, me.pos.z));
    let turn = if north_up { 0.0 } else { data.me.map_or(0.0, |me| me.yaw) };
    let mini_frame = WidgetFrame::view(&bounds, centre, turn, Vec2::splat(zoom * 0.5));
    let outside = hex(c.outside);
    let (shape_kind, corner) = match w.shape {
        Shape::Circle => (0.0, 0.0),
        Shape::RoundedSquare { corner } => (1.0, corner),
    };
    for (node, mut vis) in &mut ui.mini {
        vis.set_if_neq(if mini_on { Visibility::Inherited } else { Visibility::Hidden });
        if !mini_on {
            continue;
        }
        if let Some(mut m) = ui.materials.get_mut(&node.0) {
            m.u = MapUniform {
                centre: mini_frame.centre_uv.extend(0.0).extend(0.0),
                axes: Vec4::new(mini_frame.axis_x.x, mini_frame.axis_x.y, mini_frame.axis_y.x, mini_frame.axis_y.y),
                shape: Vec4::new(shape_kind, corner, w.edge_fade_px / half, w.border_px / half),
                fx: Vec4::new(scrambled, state.clock, 1.0, 0.0),
                outside: lin(outside).with_w(1.0),
                border: lin(hex(c.border)),
                zone_now: zones.0,
                zone_next: zones.1,
                zone_fx: zones.2,
            };
            if m.map != state.image {
                m.map = state.image.clone();
            }
        }
    }
    for mut v in &mut ui.footer {
        v.set_if_neq(if mini_on { Visibility::Inherited } else { Visibility::Hidden });
    }
    for (mut text, is_map) in &mut ui.footer_text {
        let want = if is_map {
            snap.map_title.clone()
        } else if north_up {
            "NORTH UP".to_string()
        } else {
            "ROTATING".to_string()
        };
        if text.0 != want {
            text.0 = want;
        }
    }

    // --- the full map
    let full_on = snap.ready && snap.shown && state.full_open && screens.is_empty();
    for mut v in &mut ui.full_root {
        v.set_if_neq(if full_on { Visibility::Inherited } else { Visibility::Hidden });
    }
    let fm = &look.full_map;
    let aspect = bounds.size[0] as f32 / bounds.size[1].max(1) as f32;
    let (mut fw, mut fh) = (fm.height_px * aspect, fm.height_px);
    if fw > fm.max_width_px {
        (fw, fh) = (fm.max_width_px, fm.max_width_px / aspect);
    }
    if full_on {
        for (node, mut n) in &mut ui.full_map {
            if n.width != px(fw) || n.height != px(fh) {
                n.width = px(fw);
                n.height = px(fh);
            }
            if let Some(mut m) = ui.materials.get_mut(&node.0) {
                let f = WidgetFrame::whole();
                m.u = MapUniform {
                    centre: f.centre_uv.extend(0.0).extend(0.0),
                    axes: Vec4::new(f.axis_x.x, f.axis_x.y, f.axis_y.x, f.axis_y.y),
                    shape: Vec4::new(1.0, 0.012, 0.004, 0.003),
                    fx: Vec4::new(scrambled, state.clock, 1.0, 0.0),
                    outside: lin(outside).with_w(1.0),
                    border: lin(hex(c.border)),
                    zone_now: zones.0,
                    zone_next: zones.1,
                    zone_fx: zones.2,
                };
                if m.map != state.image {
                    m.map = state.image.clone();
                }
            }
        }
        let key = settings.keybinds.slot(Action::Map, 0).map_or("MAP".to_string(), |b| b.label());
        let profile_label = match profile {
            Profile::Tdm => "TEAM DEATHMATCH",
            Profile::Ffa => "FREE-FOR-ALL",
            Profile::Range => "GUN RANGE",
            Profile::Extraction => "EXTRACTION",
            Profile::Br => "BATTLE ROYALE",
            Profile::Frontline => "FRONTLINE",
        };
        for (mut text, title, sub) in &mut ui.titles {
            let want = if title {
                snap.map_title.clone()
            } else if sub {
                format!("{profile_label} · NORTH UP · {:.0} M ACROSS", bounds.extent().x)
            } else {
                format!("{key}  CLOSE")
            };
            if text.0 != want {
                text.0 = want;
            }
        }
        update_side_and_legend(&mut ui, &mut built, &look, &snap, &data.rules, data.teams, &pal);
    }

    // --- markers
    let jitter = |key: &Key| -> Vec2 {
        if scrambled <= 0.0 {
            return Vec2::ZERO;
        }
        let mut h = std::collections::hash_map::DefaultHasher::new();
        key.hash(&mut h);
        ((state.clock * 12.0) as u64).hash(&mut h);
        let v = h.finish();
        let a = (v & 0xFFFF) as f32 / 65535.0 - 0.5;
        let b = ((v >> 16) & 0xFFFF) as f32 / 65535.0 - 0.5;
        Vec2::new(a, b) * 2.0 * sc.jitter_px * scrambled
    };
    let layers: Vec<(Entity, ViewKind)> = ui.layers.iter().map(|(e, l, _)| (e, l.0)).collect();
    for (layer, kind) in layers {
        let on = match kind {
            ViewKind::Mini => mini_on,
            ViewKind::Full => full_on,
        } && !markers_hidden;
        if let Ok((_, _, mut vis)) = ui.layers.get_mut(layer) {
            vis.set_if_neq(if on { Visibility::Inherited } else { Visibility::Hidden });
        }
        if !on {
            continue;
        }
        let layout = match kind {
            ViewKind::Mini => Layout {
                kind,
                bounds: &bounds,
                frame: mini_frame,
                shape: w.shape,
                inset: w.rim_inset_px / half,
                scale: 1.0,
                north_up,
            },
            ViewKind::Full => Layout {
                kind,
                bounds: &bounds,
                frame: WidgetFrame::whole(),
                shape: Shape::RoundedSquare { corner: 0.0 },
                inset: 0.0,
                scale: look.markers.full_map_scale,
                north_up: true,
            },
        };
        let specs = markers::specs(&data, &layout, &look, &pal);
        sync_layer(&mut ui, layer, kind, &specs, &jitter);
    }
}

/// Spawns, moves and removes one view's markers to match `specs`.
fn sync_layer(ui: &mut Ui, layer: Entity, kind: ViewKind, specs: &[Spec], jitter: &dyn Fn(&Key) -> Vec2) {
    let mut have: HashMap<Key, (Entity, Entity, bool)> = HashMap::new();
    for (e, m, _) in ui.markers.iter() {
        if m.view == kind {
            have.insert(m.key.clone(), (e, m.glyph, m.text));
        }
    }
    let mut keep: Vec<Entity> = Vec::with_capacity(specs.len());
    for (order, s) in specs.iter().enumerate() {
        let (x, y) = ((s.n.x + 1.0) * 50.0, (s.n.y + 1.0) * 50.0);
        let j = jitter(&s.key);
        let is_text = matches!(s.glyph, Glyph::Text(_));
        match have.get(&s.key).copied().filter(|(_, _, t)| *t == is_text) {
            Some((anchor, glyph, _)) => {
                keep.push(anchor);
                if let Ok((_, _, mut node)) = ui.markers.get_mut(anchor)
                    && (node.left != percent(x) || node.top != percent(y))
                {
                    node.left = percent(x);
                    node.top = percent(y);
                }
                if let Ok((mut node, image, text, color, mut tf)) = ui.glyphs.get_mut(glyph) {
                    place_glyph(&mut node, s, j);
                    let rot = UiTransform::from_rotation(Rot2::radians(s.angle));
                    if *tf != rot {
                        *tf = rot;
                    }
                    if let Some(mut image) = image {
                        if let Glyph::Icon(i) = &s.glyph {
                            let h = ui.icons.get(*i);
                            if image.image != h {
                                image.image = h;
                            }
                        }
                        if image.color != s.color {
                            image.color = s.color;
                        }
                    }
                    if let (Some(mut text), Glyph::Text(t)) = (text, &s.glyph)
                        && text.0 != *t
                    {
                        text.0 = t.clone();
                    }
                    if let Some(mut color) = color
                        && color.0 != s.color
                    {
                        color.0 = s.color;
                    }
                }
            }
            None => {
                // (a marker whose glyph changed kind is replaced: the old one goes below, as it is not kept)
                let anchor = ui
                    .commands
                    .spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: percent(x),
                            top: percent(y),
                            width: px(0),
                            height: px(0),
                            ..default()
                        },
                        ZIndex(order as i32),
                        Pickable::IGNORE,
                        ChildOf(layer),
                    ))
                    .id();
                let (left, top, width, height) = glyph_box(s, j);
                let node = Node { position_type: PositionType::Absolute, left, top, width, height, ..default() };
                let rot = UiTransform::from_rotation(Rot2::radians(s.angle));
                let glyph = match &s.glyph {
                    Glyph::Icon(i) => ui
                        .commands
                        .spawn((
                            GlyphNode,
                            node,
                            ImageNode::new(ui.icons.get(*i)).with_color(s.color),
                            rot,
                            Pickable::IGNORE,
                            ChildOf(anchor),
                        ))
                        .id(),
                    Glyph::Text(t) => ui
                        .commands
                        .spawn((
                            GlyphNode,
                            ui.fonts.text(t.clone(), Face::Display, 700, s.size, s.color, 0.08),
                            TextLayout::justify(Justify::Center),
                            TextShadow { offset: Vec2::splat(1.0), color: Color::BLACK.with_alpha(0.8) },
                            node,
                            rot,
                            Pickable::IGNORE,
                            ChildOf(anchor),
                        ))
                        .id(),
                };
                ui.commands.entity(anchor).insert(Marker { view: kind, key: s.key.clone(), glyph, text: is_text });
                keep.push(anchor);
            }
        }
    }
    for (e, m, _) in ui.markers.iter() {
        if m.view == kind && !keep.contains(&e) {
            ui.commands.entity(e).despawn();
        }
    }
}

/// A glyph's box around its anchor (left, top, width, height): an icon centred on it, a label 200 px wide centred
/// under it.
fn glyph_box(s: &Spec, j: Vec2) -> (Val, Val, Val, Val) {
    match s.glyph {
        Glyph::Icon(_) => (px(-s.size * 0.5 + j.x), px(-s.size * 0.5 + j.y), px(s.size), px(s.size)),
        Glyph::Text(_) => (px(-100.0 + j.x), px(s.dy + j.y), px(200), Val::Auto),
    }
}

/// A glyph's box, written only when it moves. The node is read through `Mut` first: borrowing it mutably alone marks
/// it changed, and every marker was laid out again every frame (DESIGN_DELTAS 95).
fn place_glyph(node: &mut Mut<Node>, s: &Spec, j: Vec2) {
    let b = glyph_box(s, j);
    if (node.left, node.top, node.width, node.height) != b {
        (node.left, node.top, node.width, node.height) = b;
    }
}

/// The full map's legend (what each marker means, for the rules in play) and its extract list.
fn update_side_and_legend(
    ui: &mut Ui,
    built: &mut Built,
    look: &MinimapData,
    snap: &Snap,
    rules: &ProfileRules,
    teams: bool,
    pal: &Palette,
) {
    // legend
    let mut items: Vec<(MapIcon, &str, Color)> = vec![(MapIcon::Arrow, "YOU", pal.you)];
    if rules.teammates && teams {
        items.push((MapIcon::Arrow, "TEAMMATE", pal.ally));
    }
    if rules.spawn_zones && teams {
        items.push((MapIcon::Spawn, "SPAWN AREA", pal.ally));
    }
    if rules.gunfire_pings {
        items.push((MapIcon::Dot, "ENEMY GUNFIRE", pal.enemy));
    }
    if rules.extracts {
        items.push((MapIcon::Extract, "EXTRACT · OPEN", pal.extract));
        items.push((MapIcon::Extract, "EXTRACT · NOT YET", pal.extract_closed));
    }
    if rules.bounty {
        items.push((MapIcon::Bounty, "BOUNTY", pal.bounty));
    }
    // (the entity is part of it: a new match has a new, empty legend)
    let legend = ui.legend.iter().next();
    let sig = format!("{legend:?}") + &items.iter().map(|(i, l, c)| format!("{i:?}{l}{c:?}")).collect::<String>();
    if built.legend != sig
        && let Some(legend) = legend
    {
        built.legend = sig;
        ui.commands.entity(legend).despawn_children();
        for (icon, label, color) in items {
            let item = ui
                .commands
                .spawn((Node { column_gap: px(6), align_items: AlignItems::Center, ..default() }, ChildOf(legend)))
                .id();
            ui.commands.spawn((
                ImageNode::new(ui.icons.get(icon)).with_color(color),
                Node { width: px(16), height: px(16), ..default() },
                ChildOf(item),
            ));
            ui.commands.spawn((ui.fonts.text(label, Face::Display, 600, 12.0, kit::TEXT_MID, 0.16), ChildOf(item)));
        }
    }
    // extract list
    let Some((panel, mut node)) = ui.side.iter_mut().next() else { return };
    let show = rules.extracts && !snap.extracts.is_empty();
    let display = if show { Display::Flex } else { Display::None };
    if node.display != display {
        node.display = display;
    }
    if !show {
        return;
    }
    let sig = format!("{panel:?}")
        + &snap
            .extracts
            .iter()
            .map(|e| format!("{}{}{}{:?}", e.name, e.kind, e.open, e.distance_m.map(|d| (d / 10.0).round() as i32)))
            .collect::<String>();
    if built.side == sig {
        return;
    }
    built.side = sig;
    ui.commands.entity(panel).despawn_children();
    ui.commands.spawn((ui.fonts.lbl("EXTRACTS"), ChildOf(panel)));
    for e in &snap.extracts {
        let color = if e.open { pal.extract } else { pal.extract_closed };
        let row = ui
            .commands
            .spawn((Node { flex_direction: FlexDirection::Column, row_gap: px(2), ..default() }, ChildOf(panel)))
            .id();
        let head = ui
            .commands
            .spawn((Node { column_gap: px(8), align_items: AlignItems::Center, ..default() }, ChildOf(row)))
            .id();
        ui.commands.spawn((
            ImageNode::new(ui.icons.get(MapIcon::Extract)).with_color(color),
            Node { width: px(look.markers.extract_px), height: px(look.markers.extract_px), ..default() },
            ChildOf(head),
        ));
        ui.commands.spawn((
            ui.fonts.text(e.name.clone(), Face::Display, 700, 16.0, kit::TEXT_HI, 0.06),
            Node { flex_grow: 1.0, ..default() },
            ChildOf(head),
        ));
        if let Some(d) = e.distance_m {
            ui.commands.spawn((
                ui.fonts.text(format!("{:.0} M", d), Face::Display, 700, 14.0, kit::TEXT_MID, 0.08),
                ChildOf(head),
            ));
        }
        ui.commands.spawn((ui.fonts.text(e.kind.clone(), Face::Display, 600, 12.0, color, 0.14), ChildOf(row)));
        if !e.condition.is_empty() {
            ui.commands
                .spawn((ui.fonts.text(e.condition.clone(), Face::Body, 500, 13.0, kit::TEXT, 0.0), ChildOf(row)));
        }
    }
}
