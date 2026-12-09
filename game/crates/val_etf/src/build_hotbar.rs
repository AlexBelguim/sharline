//! The builder's hotbar and prop browser (art/briefs/showhome_v3_handoff/04_BUILDER_UX.md, sections 1-3): nine
//! slots that each hold a prop or tool *with its settings* (yaw, scale, lootable, a hedge's size), a full-screen
//! browser by catalog category, and middle-click copy of a placed item into the active slot. The data and the
//! rules live here; `build_editor` drives them and `build_editor_ui` draws them. Saved per user
//! (`builder_hotbar.ron` in the config folder), never in the map.
use crate::build_editor::PlaceTool;
use serde::{Deserialize, Serialize};
use vetf_sim::build_mode::{
    BlockoutPiece, BlockoutShape, DecalInstance, EditableItem, ExtractMarker, ExtractParameters, FoliageKind, FoliageVolume, LootSpot, PlayerClip,
    PropCatalog, PropInstance, SpawnMarker,
};

pub const SLOTS: usize = 9;
const FILE: &str = "builder_hotbar.ron";

/// One hotbar slot: what it places, and how.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Slot {
    pub tool: PlaceTool,
    #[serde(default)]
    pub yaw_deg: f64,
    #[serde(default = "one")]
    pub scale: f64,
    #[serde(default)]
    pub lootable: bool,
    /// A hedge's or bush's width / depth / height (design metres); `None`: the tool's default size.
    #[serde(default)]
    pub dims: Option<[f64; 3]>,
}

fn one() -> f64 {
    1.0
}

impl Slot {
    pub fn of(tool: PlaceTool) -> Self {
        Self { tool, yaw_deg: 0.0, scale: 1.0, lootable: false, dims: None }
    }

    /// The slot's name on the bar and in the browser.
    pub fn label(&self) -> String {
        tool_label(&self.tool)
    }
}

/// A tool's short name (a prop's id with spaces).
pub fn tool_label(t: &PlaceTool) -> String {
    match t {
        PlaceTool::Select => "SELECT".into(),
        PlaceTool::Prop(id) => id.replace('_', " "),
        PlaceTool::Hedge => "HEDGE".into(),
        PlaceTool::Bush => "BUSH".into(),
        PlaceTool::SpawnA => "SPAWN A".into(),
        PlaceTool::SpawnB => "SPAWN B".into(),
        PlaceTool::SpawnFfa => "SPAWN FFA".into(),
        PlaceTool::Clip => "PLAYER CLIP".into(),
        PlaceTool::Extract => "EXTRACT".into(),
        PlaceTool::Loot => "LOOT SPOT".into(),
        PlaceTool::Decal(id) => id.trim_start_matches("g_").replace('_', " "),
        PlaceTool::Blockout { shape, paint, .. } => format!("{} {}", shape.to_uppercase(), paint.to_uppercase()),
    }
}

/// The nine slots, the active one, and the browser's state.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Hotbar {
    pub slots: Vec<Option<Slot>>,
    pub active: usize,
    #[serde(skip)]
    pub browser_open: bool,
    #[serde(default = "all_tab")]
    pub tab: String,
    #[serde(skip)]
    pub page: usize,
}

fn all_tab() -> String {
    "all".into()
}

impl Default for Hotbar {
    fn default() -> Self {
        let mut slots = vec![None; SLOTS];
        slots[0] = Some(Slot::of(PlaceTool::Hedge));
        slots[1] = Some(Slot::of(PlaceTool::Bush));
        Self { slots, active: 0, browser_open: false, tab: all_tab(), page: 0 }
    }
}

impl Hotbar {
    /// The player's saved hotbar (a fresh one if there is none or it does not read).
    pub fn load() -> Self {
        let mut h: Hotbar = crate::user_config::load_or_default(FILE);
        h.slots.resize(SLOTS, None);
        h.active = h.active.min(SLOTS - 1);
        h
    }

    pub fn save(&self) {
        if let Err(e) = crate::user_config::save(FILE, self) {
            bevy::log::warn!("builder hotbar not saved: {e}");
        }
    }

    pub fn current(&self) -> Option<&Slot> {
        self.slots.get(self.active).and_then(Option::as_ref)
    }

    pub fn current_mut(&mut self) -> Option<&mut Slot> {
        self.slots.get_mut(self.active).and_then(Option::as_mut)
    }

    /// Step the active slot by `delta` (the mouse wheel), wrapping round.
    pub fn step(&mut self, delta: i32) {
        self.active = (self.active as i32 + delta).rem_euclid(SLOTS as i32) as usize;
    }

    /// Put `slot` in slot `i` (0-based) and make it active.
    pub fn assign(&mut self, i: usize, slot: Slot) {
        if i < SLOTS {
            self.slots[i] = Some(slot);
            self.active = i;
        }
    }
}

/// What middle-click copies from a placed item: its tool and its settings (yaw, scale, lootable, a hedge's
/// size). Loot spots, clips and extracts copy their tool only.
pub fn slot_from_item(item: &EditableItem) -> Slot {
    match item {
        EditableItem::Prop(p) => Slot {
            tool: PlaceTool::Prop(p.prop_id.clone()),
            yaw_deg: p.yaw_deg,
            scale: p.scale,
            lootable: p.lootable,
            dims: None,
        },
        EditableItem::Foliage(f) => Slot {
            tool: if f.kind == FoliageKind::Bush { PlaceTool::Bush } else { PlaceTool::Hedge },
            yaw_deg: f.yaw_deg,
            scale: 1.0,
            lootable: false,
            dims: Some(f.dimensions_m),
        },
        EditableItem::Spawn(s) => Slot {
            tool: match (s.mode.as_str(), s.team.as_deref()) {
                ("ffa", _) | (_, None) => PlaceTool::SpawnFfa,
                (_, Some("B")) => PlaceTool::SpawnB,
                _ => PlaceTool::SpawnA,
            },
            yaw_deg: s.yaw_deg,
            ..Slot::of(PlaceTool::SpawnA)
        },
        EditableItem::Clip(_) => Slot::of(PlaceTool::Clip),
        // the builder has no kit tool yet (MAP_KIT.md phase 5): a kit piece copies as a clip of its place
        EditableItem::Kit(k) => Slot { yaw_deg: k.yaw_deg, ..Slot::of(PlaceTool::Clip) },
        EditableItem::Extract(e) => Slot { yaw_deg: e.yaw_deg, ..Slot::of(PlaceTool::Extract) },
        EditableItem::Loot(_) => Slot::of(PlaceTool::Loot),
        EditableItem::Decal(d) => Slot {
            tool: PlaceTool::Decal(d.decal_id.clone()),
            yaw_deg: d.yaw_deg,
            scale: 1.0,
            lootable: false,
            dims: Some([d.size_m[0], d.size_m[1], d.opacity]),
        },
        EditableItem::Blockout(b) => Slot {
            yaw_deg: b.yaw_deg,
            dims: Some(b.dimensions_m),
            ..Slot::of(blockout_tool(b.shape, &b.paint, b.steps.or(b.sides)))
        },
    }
}

/// The new item a slot places at `point` (design metres), with id `id`. `None` for SELECT.
pub fn new_item(slot: &Slot, id: String, point: [f64; 3], min_scale: f64, max_scale: f64) -> Option<EditableItem> {
    Some(match &slot.tool {
        PlaceTool::Select => return None,
        PlaceTool::Prop(prop_id) => EditableItem::Prop(PropInstance {
            id,
            prop_id: prop_id.clone(),
            position: point,
            yaw_deg: slot.yaw_deg,
            tilt_deg: None,
            scale: slot.scale.clamp(min_scale, max_scale),
            color_variant: None,
            lootable: slot.lootable,
            locked: false,
            mode: "all".into(),
        }),
        PlaceTool::Hedge | PlaceTool::Bush => {
            let bush = slot.tool == PlaceTool::Bush;
            EditableItem::Foliage(FoliageVolume {
                id,
                kind: if bush { FoliageKind::Bush } else { FoliageKind::Hedge },
                position: point,
                yaw_deg: slot.yaw_deg,
                dimensions_m: slot.dims.unwrap_or(if bush { [1.2, 1.2, 0.8] } else { [6., 1.2, 3.] }),
                density: 1.,
                tint: "sage_hedge".into(),
                mode: "all".into(),
                locked: false,
            })
        }
        PlaceTool::SpawnA | PlaceTool::SpawnB | PlaceTool::SpawnFfa => {
            let ffa = slot.tool == PlaceTool::SpawnFfa;
            EditableItem::Spawn(SpawnMarker {
                id,
                position: point,
                yaw_deg: slot.yaw_deg,
                mode: if ffa { "ffa".into() } else { "tdm".into() },
                team: (!ffa).then(|| if slot.tool == PlaceTool::SpawnB { "B" } else { "A" }.into()),
                group: None,
                locked: false,
            })
        }
        PlaceTool::Clip => EditableItem::Clip(PlayerClip {
            id,
            kind: "player_clip".into(),
            phys: "concrete".into(),
            min: [point[0] - 2., point[1] - 0.15, point[2]],
            max: [point[0] + 2., point[1] + 0.15, point[2] + 3.],
            mode: "all".into(),
            locked: false,
        }),
        PlaceTool::Extract => EditableItem::Extract(ExtractMarker {
            id,
            name: "New extract".into(),
            position: point,
            yaw_deg: slot.yaw_deg,
            shape: "sphere".into(),
            radius_m: 2.,
            size_m: None,
            kind: "always".into(),
            parameters: ExtractParameters::default(),
            mode: "extraction".into(),
            locked: false,
        }),
        PlaceTool::Decal(decal_id) => {
            let [w, l, opacity] = slot.dims.unwrap_or([1.5, 1.5, 1.0]);
            EditableItem::Decal(DecalInstance {
                id,
                decal_id: decal_id.clone(),
                position: point,
                yaw_deg: slot.yaw_deg,
                size_m: [w.max(0.05), l.max(0.05)],
                opacity: opacity.clamp(0.05, 1.0),
                normal: [0.0, 0.0, 1.0],
                mode: "all".into(),
                locked: false,
            })
        }
        PlaceTool::Loot => EditableItem::Loot(LootSpot::new(id, point, "residential_common")),
        PlaceTool::Blockout { shape, paint, count } => {
            let shape = BlockoutShape::try_from(shape.clone()).ok()?;
            let mut b = BlockoutPiece::new(id, shape, point, slot.dims.unwrap_or([2.0, 2.0, 1.2]));
            b.yaw_deg = slot.yaw_deg;
            b.paint = paint.clone();
            match shape {
                BlockoutShape::Stairs => b.steps = Some(count.unwrap_or(9).clamp(2, 64)),
                BlockoutShape::Cylinder => b.sides = count.map(|n| n.clamp(3, 64)),
                _ => {}
            }
            EditableItem::Blockout(b)
        }
    })
}

/// The tool that places a blockout piece of `shape` in `paint` (`count`: a staircase's steps or a cylinder's sides).
pub fn blockout_tool(shape: BlockoutShape, paint: &str, count: Option<u32>) -> PlaceTool {
    PlaceTool::Blockout { shape: shape.as_str().into(), paint: paint.into(), count }
}

/// The blockout palette on the bar (DIRECTION_LOG 55): every shape not on it yet goes into an empty slot, in the
/// shapes' order, with `builder.ron`'s default size, so a fresh bar has them at hand.
pub fn add_blockouts(h: &mut Hotbar, data: &vetf_sim::build_mode::BuilderData) {
    for shape in BlockoutShape::ALL {
        let on_bar = h.slots.iter().flatten().any(|s| matches!(&s.tool, PlaceTool::Blockout { shape: n, .. } if n == shape.as_str()));
        if on_bar {
            continue;
        }
        let Some(i) = h.slots.iter().position(Option::is_none) else { return };
        h.slots[i] = Some(blockout_slot(shape, data));
    }
}

/// A slot of `shape` with `builder.ron`'s default size, step or side count, and paint.
pub fn blockout_slot(shape: BlockoutShape, data: &vetf_sim::build_mode::BuilderData) -> Slot {
    let d = data.shape(shape);
    let count = d.and_then(|d| if shape == BlockoutShape::Stairs { d.steps } else { d.sides });
    Slot {
        dims: d.map(|d| [d.dimensions_m.0, d.dimensions_m.1, d.dimensions_m.2]),
        ..Slot::of(blockout_tool(shape, &data.default_paint, count))
    }
}

/// The browser's tabs: ALL, then the catalog's categories in order, then FOLIAGE and MARKERS.
pub fn tabs(cat: Option<&PropCatalog>) -> Vec<String> {
    let mut t = prop_tabs(cat);
    t.extend(["decals".to_string(), "ground".to_string()]);
    t
}

fn prop_tabs(cat: Option<&PropCatalog>) -> Vec<String> {
    let mut cats: Vec<String> = cat.map(|c| c.props.iter().map(|p| p.category.clone()).collect()).unwrap_or_default();
    cats.sort();
    cats.dedup();
    let mut t = vec![all_tab(), "blockout".to_string()];
    t.extend(cats);
    t.extend(["foliage".to_string(), "markers".to_string()]);
    t
}

/// One tile in the browser.
#[derive(Clone, Debug, PartialEq)]
pub struct Tile {
    pub tool: PlaceTool,
    pub label: String,
    /// The prop's thumbnail under the assets folder (`props/_thumbs/<id>.png`, rendered by
    /// `tools/render_prop_thumbs.py`), if it is there.
    pub thumb: Option<String>,
}

/// The tiles of a tab, filtered by the search words (id, category and tags), sorted by name.
pub fn tiles(
    cat: Option<&PropCatalog>,
    decals: &crate::build_decals::DecalCatalog,
    tab: &str,
    search: &str,
) -> Vec<Tile> {
    let words: Vec<String> = search.split_whitespace().map(str::to_lowercase).collect();
    let matches = |hay: &str| words.iter().all(|w| hay.to_lowercase().contains(w));
    let mut out = Vec::new();
    if tab == "decals" || tab == "ground" {
        let kind = if tab == "ground" { "ground" } else { "decal" };
        for d in decals.decals.iter().filter(|d| d.kind == kind && matches(&format!("{} {}", d.id, d.name))) {
            out.push(Tile {
                tool: PlaceTool::Decal(d.id.clone()),
                label: d.name.to_lowercase(),
                thumb: Some(crate::build_decals::texture_path(&d.id)),
            });
        }
        return out;
    }
    if tab == "blockout" {
        for shape in BlockoutShape::ALL {
            let label = shape.as_str().to_string();
            if matches(&label) {
                out.push(Tile { tool: blockout_tool(shape, "grey", None), label, thumb: None });
            }
        }
        return out;
    }
    if tab != "foliage" && tab != "markers" {
        for p in cat.map(|c| c.props.as_slice()).unwrap_or_default() {
            if (tab == "all" || p.category == tab) && matches(&format!("{} {} {}", p.id, p.category, p.tags.join(" ")))
            {
                out.push(Tile {
                    tool: PlaceTool::Prop(p.id.clone()),
                    label: p.id.replace('_', " "),
                    thumb: Some(format!("props/_thumbs/{}.png", p.id)),
                });
            }
        }
        out.sort_by(|a, b| a.label.cmp(&b.label));
    }
    let extra: &[PlaceTool] = match tab {
        "foliage" => &[PlaceTool::Hedge, PlaceTool::Bush],
        "markers" => &[
            PlaceTool::SpawnA,
            PlaceTool::SpawnB,
            PlaceTool::SpawnFfa,
            PlaceTool::Clip,
            PlaceTool::Extract,
            PlaceTool::Loot,
        ],
        _ => &[],
    };
    for t in extra {
        let label = tool_label(t);
        if matches(&label) {
            out.push(Tile { tool: t.clone(), label, thumb: None });
        }
    }
    out
}

/// While a held left button drags a row: place the next item once the cursor's point is a grid step from the
/// last one (across the ground; height does not count).
pub fn row_step_due(last: [f64; 3], now: [f64; 3], step: f64) -> bool {
    let (dx, dy) = (now[0] - last[0], now[1] - last[1]);
    (dx * dx + dy * dy).sqrt() >= step * 0.999
}

/// The model of the prop the active slot would place, under the cursor (one at a time; gone when not placing).
#[derive(bevy::prelude::Component)]
pub struct Ghost(pub String);

pub fn ghost_preview(
    mut commands: bevy::prelude::Commands,
    server: bevy::prelude::Res<bevy::prelude::AssetServer>,
    active: bevy::prelude::Res<crate::build_editor::EditorActive>,
    state: bevy::prelude::Res<crate::build_editor::EditorState>,
    mut ghosts: bevy::prelude::Query<(bevy::prelude::Entity, &Ghost, &mut bevy::prelude::Transform)>,
) {
    let want = if active.0 { state.ghost() } else { None };
    let mut have = false;
    for (e, g, mut t) in &mut ghosts {
        match &want {
            Some((row, _, origin)) if g.0 == row.prop_id && !have => {
                *t = crate::showhome_kit::preview_prop_transform(row, *origin);
                have = true;
            }
            _ => commands.entity(e).despawn(),
        }
    }
    if let (false, Some((row, d, origin))) = (have, want) {
        let e = crate::showhome_kit::spawn_preview_prop(&mut commands, &server, &row, &d, origin);
        commands.entity(e).insert(Ghost(row.prop_id.clone()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn prop(id: &str, yaw: f64, scale: f64, loot: bool) -> EditableItem {
        EditableItem::Prop(PropInstance {
            id: "user_item_1".into(),
            prop_id: id.into(),
            position: [1., 2., 3.],
            yaw_deg: yaw,
            tilt_deg: None,
            scale,
            color_variant: None,
            lootable: loot,
            locked: false,
            mode: "all".into(),
        })
    }

    #[test]
    fn middle_click_copies_an_item_with_its_settings() {
        let s = slot_from_item(&prop("ammo_box", 37.5, 1.1, true));
        assert_eq!(
            s,
            Slot { tool: PlaceTool::Prop("ammo_box".into()), yaw_deg: 37.5, scale: 1.1, lootable: true, dims: None }
        );
        // ...and placing from that slot makes the same thing somewhere else.
        let EditableItem::Prop(p) = new_item(&s, "user_item_2".into(), [5., 6., 0.], 0.8, 1.25).unwrap() else {
            panic!("a prop")
        };
        assert_eq!(
            (p.prop_id.as_str(), p.yaw_deg, p.scale, p.lootable, p.position),
            ("ammo_box", 37.5, 1.1, true, [5., 6., 0.])
        );
        // A hedge keeps its size.
        let hedge =
            new_item(&Slot { dims: Some([3., 0.8, 2.]), ..Slot::of(PlaceTool::Hedge) }, "h".into(), [0.; 3], 0.8, 1.25);
        let copied = slot_from_item(&hedge.unwrap());
        assert_eq!((copied.tool, copied.dims), (PlaceTool::Hedge, Some([3., 0.8, 2.])));
        // A copied scale outside the allowed range is clamped when placed.
        let big = Slot { scale: 3.0, ..Slot::of(PlaceTool::Prop("ammo_box".into())) };
        let EditableItem::Prop(p) = new_item(&big, "b".into(), [0.; 3], 0.8, 1.25).unwrap() else { panic!() };
        assert_eq!(p.scale, 1.25);
        assert!(new_item(&Slot::of(PlaceTool::Select), "s".into(), [0.; 3], 0.8, 1.25).is_none());
    }

    #[test]
    fn blockout_slots_place_pieces_and_copy_back() {
        let data = vetf_sim::build_mode::BuilderData::embedded();
        let mut h = Hotbar::default();
        add_blockouts(&mut h, &data);
        let shapes: Vec<_> =
            h.slots.iter().flatten().filter(|s| matches!(s.tool, PlaceTool::Blockout { .. })).cloned().collect();
        assert_eq!(shapes.len(), 6, "the palette fills the empty slots");
        assert_eq!(h.slots[0].as_ref().map(|s| s.tool.clone()), Some(PlaceTool::Hedge), "kept what was there");
        add_blockouts(&mut h, &data);
        assert_eq!(h.slots.iter().flatten().count(), 8, "no second copy");
        let stairs = shapes.iter().find(|s| matches!(&s.tool, PlaceTool::Blockout { shape, .. } if shape == "stairs")).unwrap();
        let Some(EditableItem::Blockout(b)) = new_item(stairs, "b1".into(), [3., 4., 0.], 0.8, 1.25) else {
            panic!("a blockout")
        };
        assert_eq!((b.steps, b.paint.as_str(), b.position), (Some(9), "grey", [3., 4., 0.]));
        assert_eq!(b.dimensions_m, [3., 1.5, 1.8]);
        b.validate().unwrap();
        let mut painted = b.clone();
        painted.paint = "teal".into();
        painted.yaw_deg = 30.;
        let copied = slot_from_item(&EditableItem::Blockout(painted.clone()));
        let Some(EditableItem::Blockout(again)) = new_item(&copied, "b2".into(), [0.; 3], 0.8, 1.25) else { panic!() };
        assert_eq!((again.paint, again.yaw_deg, again.steps, again.dimensions_m), ("teal".into(), 30., Some(9), b.dimensions_m));
        // The bar's file keeps them.
        let back: Hotbar = ron::from_str(&ron::to_string(&h).unwrap()).unwrap();
        assert_eq!(back.slots, h.slots);
    }

    #[test]
    fn a_dragged_row_places_one_per_grid_step() {
        assert!(!row_step_due([0., 0., 0.], [0.2, 0., 0.], 0.25));
        assert!(row_step_due([0., 0., 0.], [0.25, 0., 5.], 0.25), "height does not count");
        assert!(row_step_due([0., 0., 0.], [0.18, 0.18, 0.], 0.25), "diagonally too");
    }

    #[test]
    fn spawns_copy_their_team() {
        for tool in [PlaceTool::SpawnA, PlaceTool::SpawnB, PlaceTool::SpawnFfa] {
            let item = new_item(&Slot::of(tool.clone()), "s".into(), [0.; 3], 0.8, 1.25).unwrap();
            assert_eq!(slot_from_item(&item).tool, tool);
        }
    }

    #[test]
    fn the_hotbar_steps_round_and_assigns() {
        let mut h = Hotbar::default();
        assert_eq!(h.slots.len(), SLOTS);
        h.step(-1);
        assert_eq!(h.active, SLOTS - 1);
        h.step(2);
        assert_eq!(h.active, 1);
        h.assign(4, Slot::of(PlaceTool::Loot));
        assert_eq!((h.active, h.current().map(|s| s.tool.clone())), (4, Some(PlaceTool::Loot)));
        h.assign(99, Slot::of(PlaceTool::Clip));
        assert_eq!(h.active, 4, "out of range is ignored");
        // It round-trips through its file format; the browser state is not saved.
        h.browser_open = true;
        let back: Hotbar = ron::from_str(&ron::to_string(&h).unwrap()).unwrap();
        assert_eq!((back.slots, back.active, back.browser_open), (h.slots.clone(), 4, false));
    }

    #[test]
    fn the_browser_has_category_tabs_and_filters() {
        let cat =
            vetf_sim::build_mode::PropCatalog::load(&crate::config::assets_root().join("props/catalog.json")).ok();
        let tabs = tabs(cat.as_ref());
        assert_eq!(tabs.first().map(String::as_str), Some("all"));
        assert_eq!(&tabs[tabs.len() - 4..], ["foliage", "markers", "decals", "ground"]);
        let Some(cat) = cat else { return };
        let none = crate::build_decals::DecalCatalog::default();
        let all = tiles(Some(&cat), &none, "all", "");
        assert_eq!(all.len(), cat.props.len(), "ALL holds every prop");
        let fences = tiles(Some(&cat), &none, "fences", "");
        assert!(
            !fences.is_empty()
                && fences.iter().all(
                    |t| matches!(&t.tool, PlaceTool::Prop(id) if cat.get(id).is_ok_and(|p| p.category == "fences"))
                )
        );
        assert!(tiles(Some(&cat), &none, "fences", "gate").iter().all(|t| t.label.contains("gate")));
        assert_eq!(tiles(Some(&cat), &none, "markers", "").len(), 6);
        assert_eq!(tabs[1], "blockout");
        assert_eq!(tiles(Some(&cat), &none, "blockout", "").len(), 6, "the six blockout shapes");
        assert_eq!(tiles(Some(&cat), &none, "foliage", "bush").len(), 1);
        let decals: crate::build_decals::DecalCatalog = ron::from_str(
            r#"(decals: [(id: "oil_stain", name: "OIL STAIN", kind: "decal", size_m: 1.6), (id: "g_mud", name: "MUD", kind: "ground", phys: Some("dirt"), size_m: 3.0)])"#,
        )
        .unwrap();
        let g = tiles(None, &decals, "ground", "");
        assert_eq!((g.len(), g[0].tool.clone()), (1, PlaceTool::Decal("g_mud".into())));
        assert_eq!(tiles(None, &decals, "decals", "").len(), 1);
    }
}
