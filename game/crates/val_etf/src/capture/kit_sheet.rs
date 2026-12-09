//! Kit sheets (`design/systems/MAP_KIT.md` 5.2): a capture job that shows kit pieces by themselves on a neutral
//! bench, for the user's approval of a requested piece, the builder's thumbnails and the progress report:
//!
//! ```ron
//! (map: "kit_bench", kit_sheet: (ids: ["jersey_barrier", "crates"], variants: [{}, { "drift": 0.9 }]))
//! ```
//!
//! Each id stands in a row once per variant (its settings over the schema's defaults), with a striped 1.8 m post
//! beside it for scale. The job's pictures: one per piece and variant (`<id>.png`, `<id>_v2.png`), and `sheet.png`
//! with the whole row. An id the kit does not have yet draws as the striped request box (and is listed under
//! `warnings`), so a draft's place on the sheet shows before the piece does. The layout's numbers are `kit.ron`
//! `sheet`.

use super::job::Shot;
use serde::Deserialize;
use vetf_sim::build_mode::KitPiece;
use vetf_sim::kit::{Catalog, Settings};
use vetf_sim::level::{Level, SpawnPoint};
use vetf_sim::movement::collision::{Brush, BrushKind};

/// The bench's map id.
pub const MAP: &str = "kit_bench";

/// `kit_sheet: (..)` in a job.
#[derive(Debug, Clone, PartialEq, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct KitSheet {
    #[serde(default)]
    pub ids: Vec<String>,
    /// Pieces each with its own settings and size, after `ids` (a batch of drafts: every piece with its own
    /// variants). The second showing of an id is `<id>_v2.png`.
    #[serde(default)]
    pub items: Vec<SheetItem>,
    /// Each piece is shown once per variant (default: once, with the schema's defaults).
    #[serde(default)]
    pub variants: Vec<Settings>,
    /// A size for every piece over its default (one piece's sheet at three sizes: three jobs).
    #[serde(default)]
    pub size: Option<(f64, f64, f64)>,
    /// The map's weather for the pieces (default: none).
    #[serde(default)]
    pub env: Option<vetf_sim::kit::Env>,
}

/// One piece of a sheet with its own settings (over the schema's defaults) and size.
#[derive(Debug, Clone, PartialEq, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct SheetItem {
    pub id: String,
    #[serde(default)]
    pub settings: Settings,
    #[serde(default)]
    pub size: Option<(f64, f64, f64)>,
    /// Stand the piece on a block this high (m), its front edge at the block's: a piece that hangs over a drop
    /// (a headframe on its rim) shows what is under its foot.
    #[serde(default)]
    pub rim_m: Option<f64>,
    /// Raise the piece this far off the floor (m), with nothing under it: a canopy at crown height.
    #[serde(default)]
    pub lift_m: Option<f64>,
    /// Other pieces shown with it (trees under a canopy), each placed from the piece's centre on the floor.
    #[serde(default)]
    pub with: Vec<SheetProp>,
    /// Turn the piece (degrees, anticlockwise from above): the camera stands behind its left shoulder, so 200 or
    /// so shows a piece's front.
    #[serde(default)]
    pub yaw_deg: Option<f64>,
}

/// A piece that stands with a sheet's item: where from the item's centre on the floor (m), its size if not the
/// default.
#[derive(Debug, Clone, PartialEq, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct SheetProp {
    pub id: String,
    pub at: (f64, f64, f64),
    /// Its own settings, over the schema's defaults.
    #[serde(default)]
    pub settings: Settings,
    #[serde(default)]
    pub size: Option<(f64, f64, f64)>,
    #[serde(default)]
    pub yaw_deg: Option<f64>,
}

/// The pieces of a sheet where they stand, the 1.8 m posts beside them, and the shots.
pub struct Layout {
    pub pieces: Vec<KitPiece>,
    pub shots: Vec<Shot>,
    /// The row's length (m).
    pub length: f64,
}

pub fn layout(sheet: &KitSheet, catalog: &Catalog) -> Result<Layout, String> {
    if sheet.ids.is_empty() && sheet.items.is_empty() {
        return Err("kit_sheet names no kit ids".into());
    }
    let rules = &catalog.kit.sheet;
    let variants = if sheet.variants.is_empty() { vec![Settings::default()] } else { sheet.variants.clone() };
    let (mut pieces, mut shots) = (Vec::new(), Vec::new());
    let mut x = 0.0f64;
    let fig = rules.figure_m;
    let mut all: Vec<SheetItem> = Vec::new();
    for id in &sheet.ids {
        all.extend(variants.iter().map(|v| SheetItem {
            id: id.clone(),
            settings: v.clone(),
            size: sheet.size,
            ..Default::default()
        }));
    }
    all.extend(sheet.items.iter().cloned());
    let mut seen: std::collections::BTreeMap<String, usize> = Default::default();
    for item in &all {
        let (id, settings) = (&item.id, &item.settings);
        let schema = catalog.get(id);
        {
            let k = *seen.entry(id.clone()).and_modify(|n| *n += 1).or_insert(0);
            let size = item.size.or(sheet.size);
            let d = size.or(schema.map(|s| s.size.default)).unwrap_or(catalog.kit.request.size);
            let name = if k == 0 { id.clone() } else { format!("{id}_v{}", k + 1) };
            let stand = item.rim_m.unwrap_or(0.0).max(0.0);
            let rim = stand + item.lift_m.unwrap_or(0.0).max(0.0);
            let centre = [x + d.0 / 2.0, 0.0, rim];
            for (i, w) in item.with.iter().enumerate() {
                let at = [centre[0] + w.at.0, w.at.1, stand + w.at.2];
                let mut q = KitPiece::new(format!("sheet_{name}_with{i}"), w.id.clone(), at);
                q.settings = w.settings.clone();
                q.dimensions_m = w.size.map(|s| [s.0, s.1, s.2]);
                q.yaw_deg = w.yaw_deg.unwrap_or(0.0);
                pieces.push(q);
            }
            if stand > 0.0 {
                // the block: as long as the piece, from its front edge back
                let deep = d.1 + 8.0;
                let mut block =
                    KitPiece::new(format!("sheet_{name}_rim"), "sheet_snow", [centre[0], -d.1 / 2.0 + deep / 2.0, 0.0]);
                block.dimensions_m = Some([d.0 + 4.0, deep, stand]);
                pieces.push(block);
            }
            let mut p = KitPiece::new(format!("sheet_{name}"), id.clone(), centre);
            p.dimensions_m = size.map(|s| [s.0, s.1, s.2]);
            p.settings = settings.clone();
            p.yaw_deg = item.yaw_deg.unwrap_or(0.0);
            pieces.push(p);
            // the scale post: a kit id that does not exist, so it draws striped
            let mut post =
                KitPiece::new(format!("sheet_{name}_post"), "sheet_scale_post", [x + d.0 + fig.0, -d.1 / 2.0, 0.0]);
            post.dimensions_m = Some([fig.0, fig.1, fig.2]);
            pieces.push(post);
            // a tall piece is seen from further off, so its top is in the picture
            let reach = d.0.max(d.1).max((d.2 + rim) * 1.6) * rules.view_dist + rules.view_back_m;
            let parts = schema.map_or("not in the kit yet".to_string(), |s| {
                s.parts.iter().map(|p| format!("{} = {}", p.name, p.phys)).collect::<Vec<_>>().join(", ")
            });
            shots.push(Shot {
                name,
                eye: Some((
                    (centre[0] - reach * 0.55) as f32,
                    (-reach) as f32,
                    ((d.2 + rim) * 0.5 + reach * rules.view_up) as f32,
                )),
                look_at: Some((centre[0] as f32, 0.0, ((d.2 + rim) * 0.45) as f32)),
                fov: Some(rules.fov_deg),
                note: format!(
                    "{id} {:.2} x {:.2} x {:.2} m, settings {}, materials: {parts}; the striped post is {:.1} m",
                    d.0,
                    d.1,
                    d.2,
                    serde_json::to_string(settings).unwrap_or_default(),
                    fig.2
                ),
                ..Default::default()
            });
            x += d.0 + fig.0 * 2.0 + rules.gap_m;
        }
    }
    let length = (x - rules.gap_m).max(1.0);
    // a snowy sheet stands on snow
    if sheet.env.as_ref().is_some_and(|e| e.snow_m > 0.0) {
        let m = rules.floor_margin_m;
        let mut snow = KitPiece::new("sheet_snow_post", "sheet_snow", [length / 2.0, 0.0, 0.0]);
        snow.dimensions_m = Some([length + 2.0 * m, 2.0 * m, 0.02]);
        pieces.push(snow);
    }
    // far enough back for the row to fit the picture's width, with room at both ends
    let half = (rules.fov_deg as f64).to_radians() / 2.0;
    let back = length / 2.0 / half.tan() * 1.15 + rules.view_back_m;
    shots.push(Shot {
        name: "sheet".into(),
        eye: Some(((length / 2.0) as f32, (-back) as f32, (back * rules.view_up * 0.6 + 1.5) as f32)),
        look_at: Some(((length / 2.0) as f32, 0.0, 1.5)),
        fov: Some(rules.fov_deg),
        note: format!("the whole sheet: {}", seen.keys().cloned().collect::<Vec<_>>().join(", ")),
        ..Default::default()
    });
    Ok(Layout { pieces, shots, length })
}

/// The bench: a flat floor under the row, and the layer with the pieces on it.
pub fn level(sheet: &KitSheet) -> Result<(Level, crate::build_layer::MapLayer), String> {
    let root = crate::config::assets_root();
    let catalog = Catalog::try_load(root).map_err(|e| format!("data/kit: {e}"))?;
    let lay = layout(sheet, &catalog)?;
    let m = catalog.kit.sheet.floor_margin_m as f32;
    let mut level = Level { name: MAP.into(), kill_y: -50.0, ..Default::default() };
    level.world.push(Brush::cuboid(
        bevy::math::Vec3::new(-m, -1.0, -m),
        bevy::math::Vec3::new(lay.length as f32 + m, 0.0, m),
        BrushKind::Solid,
    ));
    level.spawns.push(SpawnPoint { pos: bevy::math::Vec3::new(-m * 0.5, 0.1, m * 0.5), yaw: 0.0, team: None });
    let (placed, problems) = vetf_sim::kit::piece::place(&lay.pieces, 1, &catalog, &|_, _| Some(0.0));
    let layer = crate::build_layer::MapLayer {
        level: MAP.into(),
        map: MAP.into(),
        kit: placed,
        kit_problems: problems
            .iter()
            .filter(|p| !p.item_id.ends_with("_post"))
            .map(|p| format!("{} ({}): {}", p.item_id, p.code, p.message))
            .collect(),
        env: sheet.env.clone().unwrap_or_default(),
        ..Default::default()
    };
    Ok((level, layer))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sheet_lays_its_pieces_in_a_row_with_a_shot_each_and_one_of_all() {
        let catalog = Catalog::embedded();
        let sheet = KitSheet {
            ids: vec!["jersey_barrier".into(), "crates".into(), "not_made_yet".into()],
            variants: vec![Settings::default(), Settings::default()],
            ..Default::default()
        };
        let lay = layout(&sheet, &catalog).unwrap();
        assert_eq!(lay.pieces.len(), 12, "three ids, two variants, a scale post each");
        let names: Vec<&str> = lay.shots.iter().map(|s| s.name.as_str()).collect();
        assert_eq!(
            names,
            ["jersey_barrier", "jersey_barrier_v2", "crates", "crates_v2", "not_made_yet", "not_made_yet_v2", "sheet"]
        );
        assert!(lay.shots[0].note.contains("body = concrete"), "{}", lay.shots[0].note);
        assert!(lay.shots[4].note.contains("not in the kit yet"));
        // no two pieces overlap along the row
        let xs: Vec<f64> = lay.pieces.iter().step_by(2).map(|p| p.position[0]).collect();
        assert!(xs.windows(2).all(|w| w[1] > w[0] + 1.0), "{xs:?}");
        assert!(lay.length > xs[5]);
        assert!(layout(&KitSheet::default(), &catalog).is_err(), "no ids: refused");
    }
}
