//! Keyboard and gamepad-style focus on the INVENTORY and GUN EDIT pages: Q / E switch column, the arrow keys move
//! inside a column (Left / Right within a row of items, Up / Down between rows), Enter activates. The focused item
//! gets the teal focus ring (2 px, offset 2), drawn only while the keyboard is in use.
//!
//! - INVENTORY: the frame column (the FRAME row, then each carried weapon port with its EDIT), the middle column
//!   (deathmatch: the ammo row; the gun range: the magazines), the armory (its guns, then the armor tiers or the halo's
//!   core, tiers and arcs) with BACK and CONFIRM as its last row.
//! - GUN EDIT: the weapon column (the slots and guns, then the part cards), then the presets column (SAVE AS) with
//!   BACK under it.

use super::Page;
use super::model::{Draft, parts_for};
use super::{Act, LoadoutEdit, LoadoutUi};
use crate::config::Data;
use crate::screens::{Screen, Screens};
use crate::ui_kit::*;
use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::prelude::*;
use vetf_sim::GameData;
use vetf_sim::Zone;
use vetf_sim::data::AttachmentCategory;
use vetf_sim::weapon::{MAX_MAGS, WeaponSlot};

/// The canonical element of an action (the card, not its hotspot): the focus ring frames it.
#[derive(Component)]
pub struct Focusable;

/// The focus ring overlay.
#[derive(Component)]
pub struct FocusRing;

/// The focusable items of the page: columns of rows of items, and the column focus starts in.
#[derive(Debug, Clone, PartialEq)]
pub struct Columns {
    pub cols: Vec<Vec<Vec<Act>>>,
    pub start: usize,
}

/// The focusable items of each column of `page`, as rows of items, in the order the page shows them.
pub fn columns(draft: &Draft, data: &GameData, arc: Zone, page: Page) -> Columns {
    // The guns the edited slot takes (and NONE for PRIMARY 2 or the SIDEARM).
    let mut guns: Vec<Act> = draft.tab_guns(data).into_iter().map(|(i, _)| Act::Weapon(i)).collect();
    if draft.editing != WeaponSlot::Primary {
        guns.push(Act::NoGun);
    }
    let finish = vec![Act::Back, Act::Confirm];
    if page == Page::GunEdit {
        let mut tabs: Vec<Act> = draft.edit_slots().into_iter().map(Act::EditSlot).collect();
        if tabs.len() < 2 {
            tabs.clear();
        }
        tabs.extend(guns);
        let slots: Vec<Act> = AttachmentCategory::ALL
            .iter()
            .filter(|c| !parts_for(data, draft.gun(), **c).is_empty())
            .map(|c| Act::Slot(*c))
            .collect();
        // A variant's own loadout (SKYSHOT): only the slots it lets players pick, then BACK.
        if draft.locked.is_some() {
            let picks = slots.into_iter().filter(|a| matches!(a, Act::Slot(c) if draft.can_pick(*c))).collect();
            return Columns { cols: vec![vec![picks], vec![vec![Act::CloseGunEdit]]], start: 0 };
        }
        let presets = vec![vec![Act::GunPresetSaveAs], vec![Act::CloseGunEdit]];
        return Columns { cols: vec![vec![tabs, slots], presets], start: 0 };
    }
    // The FRAME row (frames): the frames players may pick; then each carried weapon port and its EDIT.
    let frames: Vec<Act> = crate::frames::picker::row_frames(data).map(|(i, _)| Act::Frame(i)).collect();
    let ports: Vec<Vec<Act>> = WeaponSlot::ALL
        .into_iter()
        .filter(|s| draft.carries(*s) && (draft.locked.is_none() || *s == WeaponSlot::Primary))
        .map(|s| {
            if draft.locked.is_some() { vec![Act::OpenGunEdit(s)] } else { vec![Act::EditSlot(s), Act::OpenGunEdit(s)] }
        })
        .collect();
    let mut left = vec![frames];
    left.extend(ports);
    if draft.locked.is_some() {
        return Columns { cols: vec![left, vec![finish]], start: 0 };
    }
    if let Some(kit) = &draft.fixed {
        // Deathmatch: the ammo row in the middle; the armory's guns, the armor tiers and the buttons on the right.
        let armor = kit.armor_picks().map(|(t, _)| Act::Armor(t)).collect();
        let ammo = draft.ammo_options(data).into_iter().map(Act::Ammo).collect();
        return Columns { cols: vec![left, vec![ammo], vec![guns, armor, finish]], start: 0 };
    }
    // The gun range: the magazines (three a row) in the middle; the guns and the custom halo on the right.
    let shown = draft.mags.len().min(MAX_MAGS - 1) + 1;
    let mags: Vec<Vec<Act>> =
        (0..shown).collect::<Vec<_>>().chunks(3).map(|c| c.iter().map(|i| Act::Mag(*i)).collect()).collect();
    // The picked part's HALO CORES (DIRECTION_LOG 41), then the parts.
    let cores = (1..=draft.max_cores(arc, data.armor.loadout_tier_caps).max(1)).map(Act::Cores).collect();
    let zones = Zone::ALL.map(Act::Zone).to_vec();
    Columns { cols: vec![left, mags, vec![guns, cores, zones, finish]], start: 0 }
}

/// A focus move.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Move {
    PrevColumn,
    NextColumn,
    Left,
    Right,
    Up,
    Down,
}

/// Where focus goes from `current` (None = the first item of the weapon column).
pub fn step(columns: &Columns, current: Option<Act>, m: Move) -> Option<Act> {
    let cols = &columns.cols;
    let find = |a: Act| {
        cols.iter().enumerate().find_map(|(c, rows)| {
            rows.iter().enumerate().find_map(|(r, items)| items.iter().position(|x| *x == a).map(|i| (c, r, i)))
        })
    };
    let Some((c, r, i)) = current.and_then(find) else {
        return cols.get(columns.start)?.first().and_then(|row| row.first()).copied();
    };
    let at = |c: usize, r: usize, i: usize| {
        let rows = cols.get(c)?;
        let row = rows.get(r.min(rows.len().saturating_sub(1)))?;
        row.get(i.min(row.len().saturating_sub(1))).copied()
    };
    match m {
        Move::PrevColumn => at(c.saturating_sub(1), 0, 0),
        Move::NextColumn => at((c + 1).min(cols.len().saturating_sub(1)), 0, 0),
        Move::Left => at(c, r, i.saturating_sub(1)),
        Move::Right => at(c, r, i + 1),
        Move::Up => at(c, r.saturating_sub(1), i),
        Move::Down => at(c, r + 1, i),
    }
}

/// Q / E / arrows / Enter (the popover and the name fields have their own keys).
pub fn keyboard_focus(
    keys: Res<ButtonInput<KeyCode>>,
    motion: Res<AccumulatedMouseMotion>,
    mouse: Res<ButtonInput<MouseButton>>,
    edit: Res<LoadoutEdit>,
    mut ui: ResMut<LoadoutUi>,
    data: Res<Data>,
    screens: Res<Screens>,
) {
    if motion.delta != Vec2::ZERO || mouse.get_just_pressed().next().is_some() {
        if ui.keyboard {
            ui.keyboard = false;
        }
        return;
    }
    if ui.pop.is_some() || ui.save_as || ui.gun_name {
        return;
    }
    let page = if screens.top() == Some(Screen::GunEdit) { Page::GunEdit } else { Page::Inventory };
    let shift = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
    let moves = [
        (KeyCode::KeyQ, Move::PrevColumn),
        (KeyCode::KeyE, Move::NextColumn),
        (KeyCode::ArrowLeft, Move::Left),
        (KeyCode::ArrowRight, Move::Right),
        (KeyCode::ArrowUp, Move::Up),
        (KeyCode::ArrowDown, Move::Down),
    ];
    for (k, m) in moves {
        // Shift + Left / Right moves a magazine instead.
        if keys.just_pressed(k) && !(shift && matches!(m, Move::Left | Move::Right)) {
            let cols = columns(&edit.draft, &data, ui.arc, page);
            let next = if ui.keyboard { step(&cols, ui.focus, m) } else { ui.focus.or_else(|| step(&cols, None, m)) };
            ui.focus = next;
            ui.keyboard = true;
        }
    }
    if keys.just_pressed(KeyCode::Enter)
        && ui.keyboard
        && let Some(a) = ui.focus
    {
        ui.activate = Some(a);
    }
}

/// Keep the ring on the focused element (rebuilt sections replace their entities, so it is looked up each
/// frame).
pub fn place_ring(
    ui: Res<LoadoutUi>,
    targets: Query<(&Act, &ComputedNode, &UiGlobalTransform), With<Focusable>>,
    mut ring: Query<(&mut Node, &mut Visibility), With<FocusRing>>,
) {
    let Ok((mut node, mut vis)) = ring.single_mut() else { return };
    let target = ui.focus.filter(|_| ui.keyboard).and_then(|f| targets.iter().find(|(a, ..)| **a == f));
    let Some((_, n, t)) = target else {
        if *vis != Visibility::Hidden {
            *vis = Visibility::Hidden;
        }
        return;
    };
    let size = n.size() * n.inverse_scale_factor;
    let top_left = (t.translation - n.size() / 2.0) * n.inverse_scale_factor;
    // Outline width 2, offset 2.
    node.left = px(top_left.x - 4.0);
    node.top = px(top_left.y - 4.0);
    node.width = px(size.x + 8.0);
    node.height = px(size.y + 8.0);
    if *vis != Visibility::Inherited {
        *vis = Visibility::Inherited;
    }
}

/// The ring node (spawned once with the page).
pub fn ring() -> impl Bundle {
    (
        FocusRing,
        // Ink and cel: a crane ring with an ink keyline outside it, rounded like the boxes it rings.
        Node {
            position_type: PositionType::Absolute,
            border: UiRect::all(px(3)),
            border_radius: BorderRadius::all(px(theme().geometry.radius + 4.0)),
            ..default()
        },
        BorderColor::all(ACCENT_FOCUS),
        Outline::new(px(2), px(0), INK_COLOR),
        Visibility::Hidden,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    fn draft(mode: Option<vetf_net::MatchMode>) -> (GameData, Draft) {
        let d = GameData::embedded();
        let c = crate::config::loadout_choice(&crate::loadout::tests::plain_cli(), &d);
        let kit = mode.and_then(|m| d.rules.fixed_loadout(m).cloned());
        let dr = Draft::from_choice(&c, &BTreeMap::new(), &d, kit);
        let dr = match mode {
            Some(m) => dr.for_mode(&d, m),
            None => dr,
        };
        (d, dr)
    }

    /// The INVENTORY in team deathmatch: the frames and the weapon ports (PRIMARY and SIDEARM; no PRIMARY 2), the
    /// ammo row, then the armory's guns, the armor tiers and the buttons.
    #[test]
    fn the_inventory_focuses_ports_ammo_then_the_armory() {
        use vetf_sim::data::AmmoChoice;
        let (d, dr) = draft(Some(vetf_net::MatchMode::Tdm));
        let cols = columns(&dr, &d, Zone::Torso, Page::Inventory);
        assert_eq!(cols.cols.len(), 3);
        let left = &cols.cols[0];
        assert_eq!(
            left[0],
            [Act::Frame(0), Act::Frame(1), Act::Frame(3), Act::Frame(4), Act::Frame(5)],
            "STANDARD, REARVIEW, WORKFRAME, ANDROID, SCRAP CLAW"
        );
        assert_eq!(left[1], [Act::EditSlot(WeaponSlot::Primary), Act::OpenGunEdit(WeaponSlot::Primary)]);
        assert_eq!(left[2], [Act::EditSlot(WeaponSlot::Sidearm), Act::OpenGunEdit(WeaponSlot::Sidearm)]);
        assert_eq!(left.len(), 3, "no PRIMARY 2 in team deathmatch");
        assert_eq!(cols.cols[1][0][0], Act::Ammo(AmmoChoice::STANDARD));
        let right = &cols.cols[2];
        assert_eq!(
            right[0],
            [
                Act::Weapon(0),
                Act::Weapon(1),
                Act::Weapon(4),
                Act::Weapon(5),
                Act::Weapon(6),
                Act::Weapon(9),
                Act::Weapon(10)
            ],
            "the primaries (the new guns, NEW_GUNS.md, last)"
        );
        assert_eq!(right[1], (0..=4).map(Act::Armor).collect::<Vec<_>>(), "NO HALO and T1-T4");
        assert_eq!(right[2], [Act::Back, Act::Confirm]);
        let start = step(&cols, None, Move::Down);
        assert_eq!(start, Some(Act::Frame(0)));
        assert_eq!(step(&cols, start, Move::Down), Some(Act::EditSlot(WeaponSlot::Primary)));
        assert_eq!(
            step(&cols, Some(Act::EditSlot(WeaponSlot::Primary)), Move::Right),
            Some(Act::OpenGunEdit(WeaponSlot::Primary))
        );
        assert_eq!(step(&cols, start, Move::NextColumn), Some(Act::Ammo(AmmoChoice::STANDARD)));
        assert_eq!(step(&cols, Some(Act::Weapon(0)), Move::Down), Some(Act::Armor(0)));
        // editing the SIDEARM: the armory lists the pistols and NONE
        let mut side = dr.clone();
        assert!(side.set_editing(WeaponSlot::Sidearm));
        let gun = |id: &str| Act::Weapon(d.weapon_index(id).unwrap());
        assert_eq!(
            columns(&side, &d, Zone::Torso, Page::Inventory).cols[2][0],
            [gun("hc50_mastiff"), gun("fp57_wren"), Act::NoGun]
        );
    }

    /// The gun range: three weapon ports, the magazines three a row with the + ADD MAG slot, and the custom halo.
    #[test]
    fn the_range_inventory_has_the_magazines_and_the_halo() {
        let (d, dr) = draft(None);
        let cols = columns(&dr, &d, Zone::Legs, Page::Inventory);
        assert_eq!(cols.cols[0].len(), 4, "the frames and three ports");
        assert_eq!(
            cols.cols[1],
            [vec![Act::Mag(0), Act::Mag(1), Act::Mag(2)], vec![Act::Mag(3), Act::Mag(4)]],
            "four mags and + ADD MAG"
        );
        let right = &cols.cols[2];
        assert_eq!(right[1], [Act::Cores(1), Act::Cores(2)], "legs cap at T2: two cores");
        assert_eq!(right.last().unwrap(), &vec![Act::Back, Act::Confirm]);
        assert_eq!(step(&cols, Some(Act::Mag(1)), Move::Down), Some(Act::Mag(4)), "clamped to the row");
    }

    /// GUN EDIT: the slots and the edited slot's guns, the part cards, then SAVE AS and BACK.
    #[test]
    fn gun_edit_focuses_the_gun_and_its_parts_then_the_presets() {
        let (d, dr) = draft(Some(vetf_net::MatchMode::Tdm));
        let cols = columns(&dr, &d, Zone::Torso, Page::GunEdit);
        let edit = [Act::EditSlot(WeaponSlot::Primary), Act::EditSlot(WeaponSlot::Sidearm)];
        assert_eq!(&cols.cols[0][0][..2], &edit[..]);
        assert!(cols.cols[0][1].contains(&Act::Slot(AttachmentCategory::Mag)));
        assert_eq!(cols.cols[1], [vec![Act::GunPresetSaveAs], vec![Act::CloseGunEdit]]);
        let optic = Some(Act::Slot(AttachmentCategory::Optic));
        assert_eq!(step(&cols, step(&cols, None, Move::Down), Move::Down), optic);
        assert_eq!(step(&cols, optic, Move::NextColumn), Some(Act::GunPresetSaveAs));
        // SKYSHOT's own Warden: only its optic, then BACK
        let v = d.rules.variant(vetf_sim::data::Variant::Skyshot).and_then(|r| r.fixed_loadout.as_ref()).unwrap();
        let sky = Draft::for_variant(v, &BTreeMap::new(), &d, "kestrel");
        let c = columns(&sky, &d, Zone::Torso, Page::GunEdit);
        assert_eq!(c.cols, [vec![vec![Act::Slot(AttachmentCategory::Optic)]], vec![vec![Act::CloseGunEdit]]]);
        let inv = columns(&sky, &d, Zone::Torso, Page::Inventory);
        assert_eq!(inv.cols[0][1], [Act::OpenGunEdit(WeaponSlot::Primary)], "the port opens the optic pick");
    }
}
