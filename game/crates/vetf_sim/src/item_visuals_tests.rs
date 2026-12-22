use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use super::*;
use crate::data::GameData;

fn assets() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets")
}

/// A PNG's (width, height) from its header.
fn png_size(path: &Path) -> Option<(u32, u32)> {
    let bytes = std::fs::read(path).ok()?;
    if bytes.get(..8)? != b"\x89PNG\r\n\x1a\n" {
        return None;
    }
    let w = u32::from_be_bytes(bytes.get(16..20)?.try_into().ok()?);
    let h = u32::from_be_bytes(bytes.get(20..24)?.try_into().ok()?);
    Some((w, h))
}

/// A GLB's JSON chunk, or None for a Git LFS pointer (the file is not checked out).
fn glb_json(path: &Path) -> Option<serde_json::Value> {
    let bytes = std::fs::read(path).ok()?;
    if bytes.get(..4)? != b"glTF" {
        return None;
    }
    let len = u32::from_le_bytes(bytes.get(12..16)?.try_into().ok()?) as usize;
    serde_json::from_slice(bytes.get(20..20 + len)?).ok()
}

fn names(json: &serde_json::Value, key: &str) -> Vec<String> {
    json.get(key)
        .and_then(|v| v.as_array())
        .map(|a| a.iter().filter_map(|n| n.get("name").and_then(|s| s.as_str()).map(str::to_string)).collect())
        .unwrap_or_default()
}

/// The rigs' and bags' ids in inventory.ron, when the inventory's data is in this checkout.
fn gear_ids(prefix: &str) -> Option<Vec<String>> {
    let text = std::fs::read_to_string(assets().join("data/inventory.ron")).ok()?;
    let needle = format!("(id: \"{prefix}");
    Some(text.match_indices(&needle).filter_map(|(i, _)| text[i + 6..].split('"').next().map(str::to_string)).collect())
}

/// Every (class, kind, tier) of loose rounds the ammo data allows.
fn rounds_variants(data: &GameData) -> Vec<(WeaponClass, AmmoKind, u8)> {
    let mut out = Vec::new();
    for class in data.ammo.classes.keys() {
        for (kind, spec) in &data.ammo.types {
            if !spec.loads(*class) {
                continue;
            }
            for tier in 1..=spec.tiers.len() as u8 {
                out.push((*class, *kind, tier));
            }
        }
    }
    out
}

#[test]
fn the_manifest_parses_and_matches_the_grid() {
    let v = ItemVisuals::embedded();
    assert_eq!(v.px_per_cell, 64, "icons are drawn at 64 px a cell (a 5 x 2 rifle is 320 x 128)");
    let on_disk = ItemVisuals::load_dir(&assets().join("data")).expect("item_visuals.ron loads from disk");
    assert_eq!(&on_disk, v);
}

/// The brief's rule: every item id in the game's lists has a visual entry or is listed as pending, never both, and
/// the manifest names no id the game does not have.
#[test]
fn every_item_has_a_visual_or_is_pending() {
    let data = GameData::embedded();
    let v = ItemVisuals::embedded();
    let pending: BTreeSet<&str> = v.pending.iter().map(String::as_str).collect();
    assert_eq!(pending.len(), v.pending.len(), "no id is pending twice");
    let mut missing = Vec::new();
    let mut both = Vec::new();
    let mut check = |key: String, has: bool| match (has, pending.contains(key.as_str())) {
        (false, false) => missing.push(key),
        (true, true) => both.push(key),
        _ => {}
    };
    for h in &data.items.items {
        check(format!("heal:{}", h.id), v.heals.contains_key(&h.id));
    }
    for k in ThrowKind::ALL {
        check(format!("throw:{k:?}"), v.throws.contains_key(&k));
    }
    for w in &data.weapons.weapons {
        check(format!("gun:{}", w.id), v.guns.contains_key(&w.id));
    }
    for a in &data.attachments.attachments {
        check(format!("part:{}", a.id), v.parts.contains_key(&a.id));
    }
    for k in &data.loot.keys {
        check(format!("key:{}", k.id), v.key.is_some());
    }
    for m in &data.inventory.materials {
        check(format!("material:{}", m.id), v.materials.contains_key(&m.id));
    }
    check("rounds".into(), v.rounds.is_some());
    for g in 1..=crate::shield::GRADES {
        check(format!("tank:{g}"), v.tanks.contains_key(&g));
    }
    for (prefix, map) in [("rig_", &v.rigs), ("bag_", &v.bags)] {
        if let Some(ids) = gear_ids(prefix) {
            for id in &ids {
                check(format!("{}:{id}", prefix.trim_end_matches('_')), map.contains_key(id));
            }
            let unknown: Vec<_> = map.keys().filter(|k| !ids.contains(k)).collect();
            assert!(unknown.is_empty(), "visuals for {prefix}* ids inventory.ron does not have: {unknown:?}");
        }
    }
    assert!(missing.is_empty(), "items with no visual and not pending: {missing:?}");
    assert!(both.is_empty(), "items with a visual that are still pending: {both:?}");

    let heals: BTreeSet<_> = data.items.items.iter().map(|h| h.id.as_str()).collect();
    let guns: BTreeSet<_> = data.weapons.weapons.iter().map(|w| w.id.as_str()).collect();
    let parts: BTreeSet<_> = data.attachments.attachments.iter().map(|a| a.id.as_str()).collect();
    assert!(v.heals.keys().all(|k| heals.contains(k.as_str())), "a heal visual names an unknown heal");
    assert!(v.guns.keys().all(|k| guns.contains(k.as_str())), "a gun visual names an unknown gun");
    assert!(v.parts.keys().all(|k| parts.contains(k.as_str())), "a part visual names an unknown part");
    if let Some(r) = &v.rounds {
        for class in data.ammo.classes.keys() {
            assert!(r.classes.contains_key(class), "no ammo box for {class:?}");
        }
        for kind in data.ammo.types.keys() {
            assert!(r.kinds.contains_key(kind), "no band colour for {kind:?}");
        }
    }
}

/// Every model and icon the manifest names exists, and every icon is its footprint at px_per_cell.
#[test]
fn every_file_exists_and_icons_fit_their_cells() {
    let v = ItemVisuals::embedded();
    let root = assets();
    for f in v.files() {
        assert!(root.join(&f).is_file(), "missing {f}");
    }
    let px = v.px_per_cell;
    let fits = |icon: &str, cells: (u8, u8)| {
        let size = png_size(&root.join(icon)).unwrap_or_else(|| panic!("{icon} is not a PNG"));
        assert_eq!(size, (cells.0 as u32 * px, cells.1 as u32 * px), "{icon} is not {cells:?} cells");
    };
    for map in [&v.heals, &v.materials, &v.rigs, &v.bags, &v.parts] {
        for vis in map.values() {
            fits(&vis.icon, vis.cells);
        }
    }
    for vis in v.throws.values().chain(v.tanks.values()).chain(&v.key) {
        fits(&vis.icon, vis.cells);
    }
    for g in v.guns.values() {
        fits(&g.icon, g.cells);
        fits(&g.icon_no_mag, g.cells);
    }
    if let Some(r) = &v.rounds {
        let data = GameData::embedded();
        for (class, kind, tier) in rounds_variants(&data) {
            let icon = v.rounds_icon(class, kind, tier).expect("rounds icons");
            assert!(root.join(&icon).is_file(), "missing {icon}");
            fits(&icon, r.classes[&class].cells);
        }
    }
}

/// The GLBs carry what the manifest drives: every ammo box has its band material and three tier pips, and every
/// `ground_hide` suffix names a node.
#[test]
fn models_carry_the_nodes_the_manifest_drives() {
    let v = ItemVisuals::embedded();
    let root = assets();
    if let Some(r) = &v.rounds {
        for (class, c) in &r.classes {
            let Some(json) = glb_json(&root.join(&c.model)) else { continue };
            assert!(names(&json, "materials").contains(&r.band_material), "{class:?}: no {}", r.band_material);
            let nodes = names(&json, "nodes");
            for t in 1..=3 {
                let suffix = format!("{}{t}", r.pip_suffix);
                assert!(nodes.iter().any(|n| n.ends_with(&suffix)), "{class:?}: no node *{suffix}");
            }
        }
    }
    let all = v.heals.values().chain(v.throws.values()).chain(v.tanks.values()).chain(&v.key);
    for vis in all.chain(v.rigs.values()).chain(v.bags.values()) {
        let (Some(model), false) = (&vis.model, vis.ground_hide.is_empty()) else { continue };
        let Some(json) = glb_json(&root.join(model)) else { continue };
        let nodes = names(&json, "nodes");
        for s in &vis.ground_hide {
            assert!(nodes.iter().any(|n| n.ends_with(s.as_str())), "{model}: no node *{s}");
        }
    }
}

/// Every model stands on the ground: its lowest point at y = 0 (glTF, Y up), within a millimetre.
#[test]
fn models_stand_on_the_ground() {
    let v = ItemVisuals::embedded();
    let root = assets();
    let mut models: Vec<&str> = Vec::new();
    for vis in v.heals.values().chain(v.throws.values()).chain(v.tanks.values()).chain(&v.key) {
        models.extend(vis.model.as_deref());
    }
    for vis in v.materials.values().chain(v.rigs.values()).chain(v.bags.values()) {
        models.extend(vis.model.as_deref());
    }
    if let Some(r) = &v.rounds {
        models.extend(r.classes.values().map(|c| c.model.as_str()));
    }
    for m in models.into_iter().filter(|m| m.starts_with("models/items/")) {
        let Some(json) = glb_json(&root.join(m)) else { continue };
        // Item exports carry no node transforms below the root, so the accessors' min Y is the model's lowest point.
        let accessors = json["accessors"].as_array().expect("accessors");
        let low = json["meshes"]
            .as_array()
            .expect("meshes")
            .iter()
            .flat_map(|mesh| mesh["primitives"].as_array().into_iter().flatten())
            .filter_map(|p| p["attributes"]["POSITION"].as_u64())
            .filter_map(|i| accessors[i as usize]["min"][1].as_f64())
            .fold(f64::INFINITY, f64::min);
        assert!(low.abs() < 1e-3, "{m}: lowest point at y = {low}");
    }
}

#[test]
fn rounds_look_tints_the_band_and_shows_the_tier() {
    let v = ItemVisuals::embedded();
    let Some(r) = &v.rounds else { return };
    let look =
        v.look(ItemRef::Rounds(WeaponClass::AssaultRifle, AmmoKind::ArmorPiercing, 2)).expect("AP II rifle rounds");
    assert_eq!(look.icon, "ui/items/rounds/assault_rifle_armor_piercing_2.png");
    assert_eq!(look.tint, Some((r.band_material.as_str(), r.kinds[&AmmoKind::ArmorPiercing])));
    assert_eq!(look.pips, Some((r.pip_suffix.as_str(), 2)));
    assert_eq!(look.model, Some(r.classes[&WeaponClass::AssaultRifle].model.as_str()));
}

/// Every ship material has a picture as big as its footprint in the inventory.
#[test]
fn every_material_has_a_look_of_its_size() {
    let v = ItemVisuals::embedded();
    let data = GameData::embedded();
    for m in data.inventory.materials.iter().filter(|m| !v.pending.contains(&format!("material:{}", m.id))) {
        let look = v.look_kind(&ItemKind::Material(m.id.clone())).unwrap_or_else(|| panic!("{} has no look", m.id));
        assert_eq!(look.cells, m.size, "{}", m.id);
        assert!(look.model.is_some(), "{} has no model", m.id);
    }
}

#[test]
fn every_key_is_the_fob() {
    let v = ItemVisuals::embedded();
    let data = GameData::embedded();
    let Some(key) = &v.key else { return };
    for k in &data.loot.keys {
        assert_eq!(v.look(ItemRef::Key(&k.id)).map(|l| l.icon), Some(Cow::Borrowed(key.icon.as_str())));
    }
}

/// The throwables' hand and flight models: every kind but the knife has one, the launched round too, and each turns
/// about a middle inside its model.
#[test]
fn throwables_have_hand_and_flight_models() {
    let v = ItemVisuals::embedded();
    if v.throws.is_empty() {
        return;
    }
    for kind in ThrowKind::ALL {
        let m = v.throw_model(kind, false);
        assert_eq!(m.is_none(), kind == ThrowKind::Knife, "{kind:?}");
        if let Some((_, centre)) = m {
            assert!(centre > 0.01 && centre < 0.2, "{kind:?}: centre {centre}");
        }
    }
    let (model, centre) = v.throw_model(ThrowKind::Grenade, true).expect("the 40 mm round");
    assert!(model.ends_with(".glb") && centre > 0.01, "{model} {centre}");
}

/// The inventory's items resolve through `look_kind`: a gun without a magazine shows its no-magazine icon, a magazine
/// is its part, rounds carry their type and tier.
#[test]
fn inventory_items_resolve_through_look_kind() {
    use crate::data::AmmoChoice;
    use crate::inventory::MagState;
    let v = ItemVisuals::embedded();
    if let Some(g) = v.guns.get("ar7_mako") {
        let bare = ItemKind::Gun { weapon: "ar7_mako".into(), parts: vec![], mag: None };
        assert_eq!(v.look_kind(&bare).map(|l| l.icon), Some(Cow::Borrowed(g.icon_no_mag.as_str())));
        let mag = MagState { part: "mag_30".into(), ammo: AmmoChoice::STANDARD, rounds: 30 };
        let loaded = ItemKind::Gun { weapon: "ar7_mako".into(), parts: vec![], mag: Some(mag.clone()) };
        assert_eq!(v.look_kind(&loaded).map(|l| l.icon), Some(Cow::Borrowed(g.icon.as_str())));
        assert_eq!(v.look_kind(&ItemKind::Mag(mag)), v.look(ItemRef::Part("mag_30")));
    }
    if v.rounds.is_some() {
        let ap2 = AmmoChoice { kind: AmmoKind::ArmorPiercing, tier: 2 };
        let rounds = ItemKind::Rounds { class: WeaponClass::Smg, ammo: ap2 };
        assert_eq!(v.look_kind(&rounds), v.look(ItemRef::Rounds(WeaponClass::Smg, AmmoKind::ArmorPiercing, 2)));
    }
    if v.heals.contains_key("trauma_kit") {
        assert!(v.look_kind(&ItemKind::Heal("trauma_kit".into())).is_some());
    }
}
