//! The inventory in `--ui-sheet`'s pictures (`ui_sheet.rs`): made-up kits and containers, over a still.

use super::bench::Bench;
use super::look::{self, Builder, FuelBar, SearchBar, Shown};
use super::screen::{Body, Over, Paint, root, rules_for};
use crate::screens::{Screen, ScreenRoot, Screens};
use crate::ui_kit::UiFonts;
use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;
use vetf_net::{ContainerView, MatchMode};
use vetf_sim::GameData;
use vetf_sim::data::{AmmoChoice, AmmoKind, AttachmentCategory, WeaponClass};
use vetf_sim::inventory::world::{ContainerLook, Search};
use vetf_sim::inventory::{BagSpec, Grid, Item, ItemKind, MagState, Port, RaidInv, Uid, UidGen, default_parts};
use vetf_sim::throwable::ThrowKind;

/// What a page shows.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Sample {
    /// A drawer half searched, with a note.
    Drawer,
    /// A wreck searched through, with the right-click menu; the biggest backpack and safe pocket.
    Wreck,
    /// Opened alone, on the frame's own pockets.
    Alone,
    /// The battle royale: no magazines.
    Royale,
    /// The stash between raids, with the robot packed; scrolled and filtered; and as a new player finds it.
    Stash,
    StashParts,
    StashNew,
}

#[derive(Component)]
struct Backdrop;

struct Kit<'a> {
    d: &'a GameData,
    uids: UidGen,
}

impl Kit<'_> {
    fn item(&mut self, kind: ItemKind, count: u16) -> Item {
        Item { uid: self.uids.fresh(), kind, count }
    }

    fn mag(&mut self, part: &str, rounds: u16, kind: AmmoKind) -> Item {
        let ammo = AmmoChoice { kind, tier: 1 };
        self.item(ItemKind::Mag(MagState { part: part.into(), ammo, rounds }), 1)
    }

    fn gun(&mut self, weapon: &str) -> Item {
        let parts = default_parts(self.d, weapon);
        self.item(ItemKind::Gun { weapon: weapon.into(), parts, mag: None }, 1)
    }

    fn put(&mut self, g: &mut Grid, x: u8, y: u8, kind: ItemKind, count: u16) -> Uid {
        let i = self.item(kind, count);
        let uid = i.uid;
        if g.place(i, x, y, false, &self.d.inventory, self.d).is_err() {
            error!("inventory sheet: nothing fits at {x}, {y}");
        }
        uid
    }
}

fn heal(id: &str) -> ItemKind {
    ItemKind::Heal(id.into())
}

fn scrap(id: &str) -> ItemKind {
    ItemKind::Material(id.into())
}

fn part(id: &str) -> ItemKind {
    ItemKind::Part(id.into())
}

/// A player's things: the upgrade `rig` with everything in its pockets, the backpack `bag` with a few finds.
fn carried(k: &mut Kit, rig: Option<&str>, bag: Option<&BagSpec>, safe: (u8, u8)) -> RaidInv {
    let d = k.d;
    let mut inv = RaidInv::new(&d.inventory, safe);
    let set = |inv: &mut RaidInv, p: Port, i: Item| inv.ports[p.index()] = Some(i);
    if let Some(r) = rig.and_then(|r| d.inventory.rig(r)) {
        inv.pouches.resize(r.mags as usize, None);
        inv.med.resize(r.med as usize, None);
        inv.throws.resize(r.throw as usize, None);
        let (w, h) = r.pouch.unwrap_or((0, 0));
        inv.rig_grid = Grid::new(w, h);
        let i = k.item(ItemKind::Rig(r.id.clone()), 1);
        set(&mut inv, Port::Rig, i);
    }
    let i = k.item(ItemKind::Tank(2), 1);
    set(&mut inv, Port::Tank, i);
    let i = k.item(ItemKind::Tank(1), 1);
    set(&mut inv, Port::Shield2, i);
    for (p, g) in [(Port::Primary, "ar7_mako"), (Port::Primary2, "hx9_hornet"), (Port::Sidearm, "fp57_wren")] {
        let i = k.gun(g);
        set(&mut inv, p, i);
    }
    let mags = [
        k.mag("mag_30", 14, AmmoKind::Standard),
        k.mag("hornet_mag_30", 29, AmmoKind::Standard),
        k.mag("mag_30", 30, AmmoKind::ArmorPiercing),
        k.mag("mag_45", 45, AmmoKind::Standard),
    ];
    for (slot, m) in inv.pouches.iter_mut().zip(mags) {
        *slot = Some(m);
    }
    inv.loaded = [Some(0), Some(1), None];
    for (slot, (id, n)) in inv.med.iter_mut().zip([("vial_2", 2), ("field_dressing", 1), ("gauze", 3)]) {
        *slot = Some(k.item(heal(id), n));
    }
    for (slot, (t, n)) in inv.throws.iter_mut().zip([(ThrowKind::Grenade, 1), (ThrowKind::Smoke, 2)]) {
        *slot = Some(k.item(ItemKind::Throw(t), n));
    }
    k.put(&mut inv.bay, 0, 0, heal("gauze"), 3);
    k.put(&mut inv.link, 0, 0, heal("vial_3"), 1);
    if inv.rig_grid.w > 0 {
        k.put(&mut inv.rig_grid, 0, 0, ItemKind::Throw(ThrowKind::Emp), 1);
    }
    if let Some(b) = bag {
        let mut g = Grid::new(b.grid.0, b.grid.1);
        k.put(&mut g, 0, 0, scrap("machine_part"), 2);
        k.put(&mut g, 2, 0, scrap("scrap"), 7);
        k.put(&mut g, 0, 1, heal("trauma_kit"), 1);
        k.put(&mut g, 2, 1, heal("vial_2"), 2);
        k.put(&mut g, 0, 2, part("supp_556"), 1);
        k.put(&mut g, 3, 1, part("optic_reddot"), 1);
        let ammo = AmmoChoice::STANDARD;
        k.put(&mut g, 3, 0, ItemKind::Rounds { class: WeaponClass::AssaultRifle, ammo }, 40);
        if g.h > 6 {
            k.put(&mut g, 0, 3, scrap("beam_coil"), 1);
            k.put(&mut g, 3, 3, scrap("control_core"), 1);
        }
        let i = k.item(ItemKind::Bag { id: b.id.clone(), grid: g }, 1);
        set(&mut inv, Port::Bag, i);
    }
    inv
}

fn view(name: &str, look: ContainerLook, grid: Grid, seen: Vec<Uid>) -> ContainerView {
    ContainerView { id: 1, of: 1, name: name.into(), tier: None, look, grid, seen, search: Search::default() }
}

fn draw(
    In(sample): In<Sample>,
    mut commands: Commands,
    paint: Paint,
    layers: Query<(Entity, Has<Over>), Or<(With<Body>, With<Over>)>>,
) {
    let d = &**paint.data;
    let Some(fonts) = paint.fonts.as_deref() else { return };
    let mut k = Kit { d, uids: UidGen(1) };
    let bag = |id: &str| d.inventory.bag(id);
    let mut told = None;
    let mut stash = None;
    let (inv, open) = match sample {
        Sample::Stash | Sample::StashParts | Sample::StashNew => {
            let s = crate::stash::sample(d, sample != Sample::StashNew);
            let mut packing = super::screen::Packing::default();
            packing.read(&s, d);
            let (top, filter) = if sample == Sample::StashParts { (3, 2) } else { (0, 0) };
            stash = Some(look::StashPage { top, filter, over: packing.over });
            let kit = packing.kit.unwrap_or_else(|| unreachable!("it was just read"));
            (kit.inv, kit.open)
        }
        Sample::Drawer => {
            let inv = carried(&mut k, Some("rig_patrol"), bag("bag_daypack"), (2, 2));
            told = inv
                .bag_grid()
                .and_then(|g| g.items.iter().find(|i| i.item.kind == part("optic_reddot")))
                .map(|i| i.item.clone());
            let mut g = Grid::new(4, 2);
            let seen = vec![k.put(&mut g, 1, 0, scrap("scrap"), 4), k.put(&mut g, 2, 0, heal("vial_2"), 1)];
            k.put(&mut g, 0, 1, ItemKind::Key("key_canteen".into()), 1);
            (inv, Some(view("DRAWER 1", ContainerLook::Prop, g, seen)))
        }
        Sample::Wreck => {
            let inv = carried(&mut k, Some("rig_assault"), bag("bag_hauler"), (3, 3));
            let mut g = Grid::new(8, 7);
            let parts = default_parts(d, "vk50_warden");
            k.put(&mut g, 0, 0, ItemKind::Gun { weapon: "vk50_warden".into(), parts, mag: None }, 1);
            let empty =
                bag("bag_satchel").map(|b| ItemKind::Bag { id: b.id.clone(), grid: Grid::new(b.grid.0, b.grid.1) });
            for (x, y, kind, n) in [
                (0, 2, ItemKind::Rig("rig_medic".into()), 1),
                (2, 2, ItemKind::Rig("rig_courier".into()), 1),
                (6, 0, ItemKind::Tank(3), 1),
                (7, 0, heal("vial_3"), 2),
                (6, 1, ItemKind::Throw(ThrowKind::Grenade), 2),
                (7, 1, ItemKind::Throw(ThrowKind::Gas), 1),
                (0, 4, heal("trauma_kit"), 1),
                (2, 4, scrap("scrap"), 6),
                (3, 4, part("optic_thermal"), 1),
            ] {
                k.put(&mut g, x, y, kind, n);
            }
            if let Some(b) = empty {
                k.put(&mut g, 5, 2, b, 1);
            }
            let seen = g.items.iter().map(|i| i.item.uid).collect();
            (inv, Some(view("WRECK", ContainerLook::Wreck, g, seen)))
        }
        Sample::Alone => (carried(&mut k, None, None, (1, 2)), None),
        Sample::Royale => {
            let mut inv = carried(&mut k, Some("rig_courier"), bag("bag_field"), (1, 2));
            inv.loose_rounds = true;
            inv.pouches.fill(None);
            inv.loaded = [None; 3];
            for (p, m) in [(Port::Primary, "mag_30"), (Port::Primary2, "hornet_mag_30"), (Port::Sidearm, "wren_mag_20")]
            {
                if let Some(ItemKind::Gun { mag, .. }) = inv.ports[p.index()].as_mut().map(|i| &mut i.kind) {
                    *mag = Some(MagState { part: m.into(), ammo: AmmoChoice::STANDARD, rounds: 12 });
                }
            }
            (inv, None)
        }
    };
    let rules = rules_for(d, "android", MatchMode::Tdm, false);
    let rules = vetf_sim::inventory::raid::Rules { primary2: true, sidearm: true, ..rules };
    let full = Port::SHIELDS.map(|p| inv.port(p).is_some() as u8 as f32 * if stash.is_some() { 1.0 } else { 0.8 });
    commands.insert_resource(Fuel(full));
    let shown = Shown {
        inv: &inv,
        open: open.as_ref(),
        rules: &rules,
        frame: "android",
        keys: ["B".into(), "4".into()],
        stash,
    };
    for (e, over) in &layers {
        commands.entity(e).with_children(|p| {
            if !over {
                let mut b: Builder = paint.builder(fonts);
                b.build(p, &shown);
            } else if let Some(i) = &told {
                look::note(&paint.builder(fonts), p, &inv, i, Vec2::new(1030.0, 660.0));
            } else if sample == Sample::Wreck {
                look::menu(p, fonts, Vec2::new(1520.0, 300.0), &["Equip", "Take"], Some(0));
            }
        });
    }
}

/// How full the pictured shield is.
#[derive(Resource)]
struct Fuel([f32; 3]);

fn bars(full: Option<Res<Fuel>>, mut q: Query<(&mut Node, Option<&FuelBar>), Or<(With<FuelBar>, With<SearchBar>)>>) {
    for (mut n, fuel) in &mut q {
        n.width = px(fuel.map_or(look::BAR_W * 0.58, |f| {
            look::fuel_width(f.0, full.as_ref().map_or(0.0, |full| full.0[f.0 as usize]))
        }));
    }
}

/// The gun parts page over the stash, as it runs, with `slot` picked and row `hover` under the cursor (`builds`: the
/// saved builds listed instead).
pub(crate) fn gun_parts(world: &mut World, weapon: &str, slot: AttachmentCategory, hover: Option<usize>, builds: bool) {
    clear(world);
    let d = world.resource::<crate::config::Data>().clone();
    let mut s = crate::stash::sample(&d, true);
    s.more(&["grip_t1", "grip_t2", "grip_t3", "comp_556_t2", "stock_tube_t2", "laser", "laser"], &d);
    let inv = s.kit(&d);
    let gun = inv.items().into_iter().find(|(_, i)| matches!(&i.kind, ItemKind::Gun { weapon: w, .. } if w == weapon));
    let Some(gun) = gun.map(|(_, i)| i.uid) else {
        error!("gun parts sheet: no {weapon} on the robot");
        return;
    };
    // (as it is once the stash is up)
    let mut packing = world.resource_mut::<super::screen::Packing>();
    packing.on = true;
    packing.read(&s, &d);
    world.insert_resource(s);
    world.resource_scope(|world, mut bench: Mut<Bench>| {
        let mut screens = world.resource_mut::<Screens>();
        screens.clear();
        screens.push(Screen::Inventory);
        bench.open(gun, &mut screens);
        (bench.slot, bench.hover, bench.list) = (slot, hover, builds);
        bench.sample_builds(&d);
    });
}

/// Takes down what stands from the page before, and hides the menu.
fn clear(world: &mut World) {
    // (quietly: else the next frame takes down the page put up now, whose screen is not in the stack)
    world.resource_mut::<Screens>().bypass_change_detection().clear();
    let mine: Vec<Entity> = world
        .query_filtered::<(Entity, Option<&ScreenRoot>, Has<Backdrop>), Without<ChildOf>>()
        .iter(world)
        .filter(|(_, r, b)| *b || r.is_some_and(|r| matches!(r.0, Screen::Inventory | Screen::GunParts)))
        .map(|x| x.0)
        .collect();
    for e in mine {
        world.despawn(e);
    }
    let mut roots = world.query_filtered::<&mut Node, Without<ChildOf>>();
    for mut n in roots.iter_mut(world) {
        n.display = Display::None;
    }
}

pub(crate) fn put_up(world: &mut World, sample: Sample) {
    clear(world);
    let still = world.resource::<AssetServer>().load("ui/maps/harbour_front.jpg");
    world.spawn((
        Backdrop,
        ImageNode::new(still).with_mode(NodeImageMode::Stretch),
        Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), ..default() },
        GlobalZIndex(-10),
    ));
    root(&mut world.commands(), 40);
    world.flush();
    if !world.contains_resource::<UiFonts>() {
        error!("inventory sheet: no fonts");
    }
    if let Err(e) = world.run_system_once_with(draw, sample) {
        error!("inventory sheet: {e}");
    }
    if let Err(e) = world.run_system_once(bars) {
        error!("inventory sheet: {e}");
    }
}
