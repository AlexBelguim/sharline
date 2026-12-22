//! HOST GAME's COMING cards (ink and cel, mockup 01): CANON 3's maps that are being built, shown after the
//! registry's maps with a flat placeholder picture and a COMING chip. They cannot be picked. A card goes away once its
//! map is registered (`game/assets/data/play_coming.ron`).

use super::Ctx;
use crate::hub::maps::MapRegistry;
use crate::ui_kit::*;
use bevy::prelude::*;
use serde::Deserialize;
use std::sync::OnceLock;

const EMBEDDED: &str = include_str!("../../../../assets/data/play_coming.ron");

/// One COMING card.
#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct ComingMap {
    /// The map ids it may be registered under (its folder and its proposed code id).
    pub ids: Vec<String>,
    /// CANON's card name.
    pub name: String,
    /// One rule line under the name.
    pub line: String,
    /// The placeholder picture's sky and ground paints ("#RRGGBB").
    pub sky: String,
    pub ground: String,
}

/// The built-in list.
pub fn coming() -> &'static [ComingMap] {
    static DATA: OnceLock<Vec<ComingMap>> = OnceLock::new();
    DATA.get_or_init(|| ron::from_str(EMBEDDED).expect("game/assets/data/play_coming.ron is valid"))
}

/// The cards still to show: those whose map is not registered yet (a retired or hidden map is registered: it is built).
pub fn still_coming<'a>(list: &'a [ComingMap], reg: &MapRegistry) -> Vec<&'a ComingMap> {
    list.iter().filter(|c| !c.ids.iter().any(|id| reg.map(id).is_some())).collect()
}

/// A COMING tile's height: a strip of them sits under the map cards, so the page still fits 1080 (mockup 01 shows
/// them as full cards; with eight registered maps there is no room for two more rows).
pub const TILE_H: f32 = 108.0;
/// The gap between tiles.
pub const TILE_GAP: f32 = 12.0;
const TILE_PAD: f32 = 6.0;
const PICTURE_H: f32 = 46.0;

/// Each tile's width when `n` tiles share a row `row_w` wide with [`TILE_GAP`] between them.
pub fn tile_w(row_w: f32, n: usize) -> f32 {
    if n == 0 {
        return 0.0;
    }
    ((row_w - TILE_GAP * (n - 1) as f32) / n as f32).max(0.0)
}

/// A COMING tile: the flat picture (sky over ground, an ink line between) with a COMING chip, then the name and its
/// line on the paper. Not a map card: no pick, no focus.
pub fn coming_card(t: &mut ChildSpawnerCommands, ctx: &Ctx, c: &ComingMap, w: f32) {
    let fonts = ctx.fonts;
    let g = &theme().geometry;
    let sky = parse_hex(&c.sky).unwrap_or(SKY_2);
    let ground = parse_hex(&c.ground).unwrap_or(CONCRETE);
    t.spawn((
        Node {
            width: px(w),
            height: px(TILE_H),
            flex_shrink: 0.0,
            padding: UiRect::all(px(TILE_PAD)),
            flex_direction: FlexDirection::Column,
            overflow: Overflow::clip(),
            ..default()
        },
        // a paper card at rest: no hover, no pick
        InkBox::panel("base"),
        BackgroundColor(PAPER_2),
        Pickable::IGNORE,
    ))
    .with_children(|card| {
        card.spawn((
            Node {
                width: percent(100),
                height: px(PICTURE_H),
                flex_shrink: 0.0,
                flex_direction: FlexDirection::Column,
                border: UiRect::all(px(g.line_thin)),
                border_radius: BorderRadius::all(px(g.radius_small)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(sky),
            BorderColor::all(INK_COLOR),
        ))
        .with_children(|img| {
            img.spawn((Node { flex_grow: 1.0, ..default() }, BackgroundColor(sky)));
            img.spawn((
                Node { height: percent(38), border: UiRect::top(px(g.line_thin)), ..default() },
                BackgroundColor(ground),
                BorderColor::all(INK_COLOR),
            ));
            img.spawn((abs(None, Some(4.0), Some(4.0), None), children![ink_chip(fonts, "Coming", INK_COLOR, ON_INK)]));
        });
        card.spawn((
            fonts.text(c.name.to_uppercase(), Face::Display, 700, 17.0, ON_PAPER_MID, 0.03),
            TextLayout::no_wrap(),
            Node { margin: UiRect::top(px(5)), ..default() },
        ));
        card.spawn((
            fonts.text(c.line.to_uppercase(), Face::Display, 600, 11.0, ON_PAPER_LOW, 0.12),
            TextLayout::no_wrap(),
        ));
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The list parses, uses CANON 3's card names (not the mockup's working names) and valid paints.
    #[test]
    fn coming_maps_use_canon_names() {
        let list = coming();
        let names: Vec<&str> = list.iter().map(|c| c.name.as_str()).collect();
        for want in ["Harbour Front", "HOLLOW SUN", "RIMEWELL", "HULLFALL", "OPALINE", "LANTERN REEF", "PLUMB LINE"] {
            assert!(names.contains(&want), "{want} missing: {names:?}");
        }
        for retired in ["REDWALL REACTOR", "TETHER ANCHOR", "SHIPFALL", "RIME STATION", "GRAND MERIDIAN", "DEEPWELL"] {
            assert!(!names.iter().any(|n| n.eq_ignore_ascii_case(retired)), "{retired} is a retired name");
        }
        for c in list {
            assert!(parse_hex(&c.sky).is_some() && parse_hex(&c.ground).is_some(), "{}", c.name);
            assert!(!c.ids.is_empty(), "{}", c.name);
        }
        let disk = std::fs::read_to_string(crate::config::assets_root().join("data").join("play_coming.ron")).unwrap();
        assert!(ron::from_str::<Vec<ComingMap>>(&disk).is_ok());
    }

    /// A card goes away once its map is registered under any of its ids.
    #[test]
    fn a_registered_map_drops_its_coming_card() {
        let file: crate::hub::maps::MapsFile = ron::from_str(
            r#"(bodies: [(id: "a", name: "A", orbit: 0.0, angle_deg: 0.0, size: 1.0, color: 0, color2: 0)],
                modes: [(id: "tdm", name: "TDM", short: "TDM", mode: Tdm, lobby: true)],
                maps: [(id: "hollow_sun", name: "Hollow Sun", body: "a", thumbnail: "x.jpg", modes: ["tdm"], max_players: 10)])"#,
        )
        .unwrap();
        let reg = MapRegistry::from_files([file], |_| true);
        let left = still_coming(coming(), &reg);
        assert!(!left.iter().any(|c| c.name == "HOLLOW SUN"), "registered as hollow_sun");
        assert!(left.iter().any(|c| c.name == "RIMEWELL"));
        assert_eq!(left.len(), coming().len() - 1);
    }

    /// The tiles and their gaps fill the row exactly, and nothing goes negative.
    #[test]
    fn coming_tiles_fill_their_row() {
        let row = 278.0 * 4.0 + 16.0 * 3.0;
        for n in 1..=9 {
            let w = tile_w(row, n);
            assert!(w > 0.0);
            assert!((w * n as f32 + TILE_GAP * (n - 1) as f32 - row).abs() < 0.01, "{n} tiles");
        }
        assert_eq!(tile_w(row, 0), 0.0);
        assert_eq!(tile_w(10.0, 5), 0.0, "too narrow clamps to zero");
        // seven tiles leave room for a two-word name at 17 px
        assert!(tile_w(row, 7) > 140.0);
    }
}
