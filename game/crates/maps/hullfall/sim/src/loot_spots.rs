//! HULLFALL's loot spots (design/systems/LOOT_SPAWNS.md; MAP.md 11): the table `game/assets/maps/hullfall/loot.ron`
//! is written from, each spot given in the frame of the thing it stands in (a hold, the Tail, the Bow at its start, a
//! cabin), and the test that the file's spots stand on floors and fit where they are.
//!
//! The file is the source the game reads; the table here only writes it (`HULLFALL_LOOT=1 cargo test -p vetf_sim
//! write_hullfall_loot -- --ignored`), so an edit by hand or in build mode stays until the next write.

use super::geom::{Frame, bevy};
use super::hulls::{AFT_S, FORE_S, TAIL_S};
use super::layout::*;
use super::{MAP_ID, bow, places};
use crate::build_mode::Placements;
use crate::level::Level;
use glam::{Vec2, Vec3};

/// The containers this map uses and their footprints (length along the way the front faces, width, height; from
/// `val_etf::harbour::containers::CONTAINERS`).
const SIZES: [(&str, f32, f32, f32); 15] = [
    ("cargo_pod", 1.4, 1.9, 1.45),
    ("capsule_locker", 1.15, 1.2, 1.98),
    ("seed_vault", 1.1, 1.1, 0.8),
    ("supply_crate", 1.0, 1.2, 1.55),
    ("ammo_box", 0.55, 0.8, 0.85),
    ("med_case", 0.56, 0.66, 0.6),
    ("weapon_case", 0.62, 1.3, 0.6),
    ("secure_safe", 1.4, 0.8, 1.0),
    ("gang_box", 0.9, 1.3, 1.45),
    ("duffel", 0.55, 1.0, 0.45),
    ("frame_canister", 1.05, 1.2, 1.3),
    ("filing_cabinet", 1.15, 0.52, 1.36),
    ("locker", 0.98, 0.86, 1.92),
    ("cooler", 0.62, 0.95, 1.0),
    ("ewaste_cage", 1.65, 1.25, 1.78),
];
/// `backpack` too (0.8 x 0.56 x 0.38).
const BACKPACK: (&str, f32, f32, f32) = ("backpack", 0.8, 0.56, 0.38);

fn size(id: &str) -> Option<(f32, f32, f32)> {
    SIZES.iter().chain([BACKPACK].iter()).find(|s| s.0 == id).map(|s| (s.1, s.2, s.3))
}

enum What {
    Box { choices: &'static str, group: Option<&'static str>, empty: Option<f32>, chance: Option<f32> },
    Loose { table: &'static str, count: (u32, u32), spread: f32 },
}

struct Spot {
    id: String,
    frame: Frame,
    /// Local point on the floor (or the surface) and local yaw (degrees from the frame's x, counter-clockwise).
    at: Vec3,
    yaw: f32,
    what: What,
}

impl Spot {
    fn group(mut self, g: &'static str) -> Self {
        if let What::Box { group, .. } = &mut self.what {
            *group = Some(g);
        }
        self
    }
    fn empty(mut self, e: f32) -> Self {
        if let What::Box { empty, .. } = &mut self.what {
            *empty = Some(e);
        }
        self
    }
    fn chance(mut self, c: f32) -> Self {
        if let What::Box { chance, .. } = &mut self.what {
            *chance = Some(c);
        }
        self
    }
}

fn bx(id: impl Into<String>, frame: Frame, at: (f32, f32, f32), yaw: f32, choices: &'static str) -> Spot {
    let what = What::Box { choices, group: None, empty: None, chance: None };
    Spot { id: id.into(), frame, at: at.into(), yaw, what }
}

fn loose(
    id: impl Into<String>,
    frame: Frame,
    at: (f32, f32, f32),
    table: &'static str,
    count: (u32, u32),
    spread: f32,
) -> Spot {
    Spot { id: id.into(), frame, at: at.into(), yaw: 0.0, what: What::Loose { table, count, spread } }
}

fn ground(id: impl Into<String>, frame: Frame, at: (f32, f32, f32)) -> Spot {
    loose(id, frame, at, "ground", (1, 2), 0.5)
}

/// The design frame at the scar's (s, t) (local z: the scar floor's height there).
fn scar_at(s: f32, t: f32) -> (Frame, (f32, f32, f32)) {
    (super::layout::scar_at(s), (0.0, t, scar_floor(s)))
}

/// The sections of the file: a comment and its spots.
fn sections() -> Vec<(&'static str, Vec<Spot>)> {
    const POD: &str = r#"{"cargo_pod": 1}"#;
    let mut out = Vec::new();

    // ---- Hold Fore
    let f = FORE_S.frame();
    let mut v = Vec::new();
    let pods = [
        (26.0, -2.5, 0.0),
        (36.0, 3.0, 180.0),
        (44.0, -9.0, 90.0),
        (55.0, -1.0, 0.0),
        (66.0, -9.0, 90.0),
        (40.0, 12.3, 270.0),
        (80.0, -3.0, 0.0),
        (13.0, 7.0, 180.0),
    ];
    for (i, (x, y, yaw)) in pods.into_iter().enumerate() {
        v.push(bx(format!("hf_fore_pod_{}", i + 1), f, (x, y, 0.0), yaw, POD).group("hf_fore_pods").empty(0.25));
    }
    v.push(bx("hf_fore_case", f, (30.0, -10.0, 6.0), 90.0, r#"{"weapon_case": 1}"#));
    v.push(bx("hf_fore_cage_case", f, (79.5, 4.0, 6.0), 270.0, r#"{"weapon_case": 2, "ammo_box": 1}"#));
    v.push(bx("hf_fore_cage_safe", f, (82.5, -2.0, 6.0), 180.0, r#"{"secure_safe": 1}"#).empty(0.2));
    v.push(bx("hf_fore_med", f, (40.0, -13.4, 10.0), 90.0, r#"{"med_case": 2, "none": 1}"#));
    for (i, (x, y)) in [(56.0, 12.2), (24.0, 13.0), (70.0, -4.0), (34.0, -12.0)].into_iter().enumerate() {
        v.push(ground(format!("hf_fore_ground_{}", i + 1), f, (x, y, 0.0)));
    }
    out.push((
        "Hold Fore (L3; the cargo master's cage at its fore end, L4): pods where the hold split, the spill downhill",
        v,
    ));

    // ---- Hold Aft
    let f = AFT_S.frame();
    let mut v = Vec::new();
    let pods = [
        (14.0, 6.0, 180.0),
        (32.0, -9.0, 90.0),
        (46.0, 9.0, 270.0),
        (60.0, 9.0, 270.0),
        (64.0, -9.0, 90.0),
        (80.0, 4.0, 180.0),
    ];
    for (i, (x, y, yaw)) in pods.into_iter().enumerate() {
        v.push(bx(format!("hf_aft_pod_{}", i + 1), f, (x, y, 0.0), yaw, POD).group("hf_aft_pods").empty(0.25));
    }
    let crates = [(20.0, -10.0, 90.0), (45.0, -11.0, 90.0), (30.0, 10.0, 270.0), (55.0, 11.0, 270.0)];
    for (i, (x, y, yaw)) in crates.into_iter().enumerate() {
        v.push(
            bx(format!("hf_aft_crate_{}", i + 1), f, (x, y, 6.0), yaw, r#"{"supply_crate": 3, "gang_box": 1}"#)
                .group("hf_aft_crates"),
        );
    }
    v.push(bx("hf_aft_ammo_n", f, (50.0, -13.4, 11.0), 90.0, r#"{"ammo_box": 1}"#));
    v.push(bx("hf_aft_ammo_s", f, (30.0, 13.4, 11.0), 270.0, r#"{"ammo_box": 2, "none": 1}"#));
    v.push(bx("hf_aft_case", f, (79.0, -4.0, 6.0), 90.0, r#"{"weapon_case": 1}"#));
    v.push(ground("hf_aft_ground_1", f, (28.0, 2.5, 0.0)));
    v.push(ground("hf_aft_ground_2", f, (66.0, -3.0, 0.0)));
    out.push((
        "Hold Aft (L3): pods on the tank top, crates on the galleries, ammo on the catwalks, a case by the ramp",
        v,
    ));

    // ---- the Tail
    let f = TAIL_S.frame();
    let mut v = Vec::new();
    for (i, x) in [20.0, 25.0, 30.0, 35.0].into_iter().enumerate() {
        let s = bx(
            format!("hf_tail_cells_{}", i + 1),
            f,
            (x, -17.6, 14.0),
            90.0,
            r#"{"frame_canister": 2, "ewaste_cage": 1}"#,
        );
        v.push(s.group("hf_tail_cells").empty(0.3));
    }
    for (i, (x, y, yaw)) in [(35.0, 10.0, 270.0), (50.0, -8.0, 90.0), (65.0, 12.0, 270.0)].into_iter().enumerate() {
        v.push(bx(format!("hf_tail_crate_{}", i + 1), f, (x, y, 0.0), yaw, r#"{"supply_crate": 1}"#).chance(0.75));
    }
    for (i, (x, y, yaw)) in [(22.0, 0.0, 0.0), (35.0, -12.0, 90.0), (55.0, 8.0, 270.0)].into_iter().enumerate() {
        v.push(bx(format!("hf_tail_ammo_{}", i + 1), f, (x, y, 7.0), yaw, r#"{"ammo_box": 2, "none": 1}"#));
    }
    v.push(bx("hf_tail_case", f, (55.0, -5.0, 14.0), 0.0, r#"{"weapon_case": 1}"#));
    v.push(ground("hf_tail_ground_1", f, (45.0, 0.0, 0.0)));
    v.push(ground("hf_tail_ground_2", f, (60.0, -10.0, 7.0)));
    out.push(("The Tail (L3): the cell bay's racks on deck 14, crates on deck 0, ammo in the drive room", v));

    // ---- the Bow (at its starting pose: these spots ride it, see bow::carried_from_start)
    let f = bow::frame(bow::stage_pose(0));
    let mut v = Vec::new();
    let z = bow::CREW_DECK;
    let cabins: [(&str, &[f32]); 3] = [
        ("hf_bow_cabin_1", &[25.5, 26.8, 28.1]),
        ("hf_bow_cabin_2", &[32.9, 34.2, 35.5, 36.8]),
        ("hf_bow_cabin_3", &[39.9, 41.2, 42.5]),
    ];
    for (g, xs) in cabins {
        for (i, &x) in xs.iter().enumerate() {
            let s = bx(format!("{g}_{}", i + 1), f, (x, 14.75, z), 270.0, r#"{"capsule_locker": 3, "locker": 1}"#);
            v.push(s.group(g).empty(0.35));
        }
    }
    v.push(bx("hf_bow_duffel_1", f, (30.3, 10.5, z), 0.0, r#"{"duffel": 2, "backpack": 1, "none": 1}"#));
    v.push(bx("hf_bow_duffel_2", f, (44.8, 11.0, z), 180.0, r#"{"duffel": 2, "backpack": 1, "none": 1}"#));
    v.push(bx("hf_bow_med_1", f, (20.0, -10.0, z), 90.0, r#"{"med_case": 1}"#));
    v.push(bx("hf_bow_med_2", f, (54.0, 6.0, z), 180.0, r#"{"med_case": 2, "none": 1}"#));
    v.push(bx("hf_bow_ammo_keel", f, (40.0, 0.0, bow::KEEL_WALK), 90.0, r#"{"ammo_box": 1}"#));
    v.push(bx("hf_bow_ammo_hold", f, (56.0, -8.0, bow::KEEL_WALK), 0.0, r#"{"ammo_box": 2, "none": 1}"#));
    v.push(bx("hf_bow_captains_safe", f, (80.0, -8.0, bow::BRIDGE_DECK), 90.0, r#"{"secure_safe": 1}"#).empty(0.15));
    v.push(loose("hf_bow_consoles", f, (87.25, 6.0, bow::BRIDGE_DECK + 1.0), "desk", (1, 2), 0.2));
    v.push(ground("hf_bow_mess", f, (20.0, 6.0, z)));
    out.push((
        "The Bow (L3; the captain's safe on the bridge, L4). Given at the start: they ride the Bow as it settles",
        v,
    ));

    // ---- the Listener's crater
    let w = Frame::WORLD;
    let c = crater();
    let on = |deg: f32, r: f32| {
        let a = deg.to_radians();
        let p = c + Vec2::new(a.cos(), a.sin()) * r;
        (p.x, p.y, CRATER_FLOOR_Z)
    };
    let mut v = Vec::new();
    v.push(bx("hf_listener_ark_1", w, on(115.0, 9.0), 295.0, r#"{"seed_vault": 1}"#).empty(0.1));
    v.push(bx("hf_listener_ark_2", w, on(295.0, 9.0), 115.0, r#"{"seed_vault": 1}"#).empty(0.1));
    for (i, (deg, r)) in [(145.0, 12.0), (265.0, 12.0), (350.0, 12.0), (70.0, 11.0)].into_iter().enumerate() {
        v.push(ground(format!("hf_crater_ground_{}", i + 1), w, on(deg, r)));
    }
    out.push(("The Listener (L4 ark caches beside it, its vault is not built yet; L3 crater floor)", v));

    // ---- Ember Field and the Furrow
    let mut v = Vec::new();
    for (i, (s, t, yaw)) in
        [(125.0, 4.0, 30.0), (145.0, -6.0, 120.0), (168.0, 8.0, 200.0), (198.0, -8.0, 60.0), (228.0, -3.0, 300.0)]
            .into_iter()
            .enumerate()
    {
        let (f, p) = scar_at(s, t);
        v.push(bx(format!("hf_ember_pod_{}", i + 1), f, p, yaw, POD).group("hf_ember_pods").empty(0.3));
    }
    for (i, (s, t)) in [(118.0, -6.0), (132.0, 6.0), (155.0, -10.0), (172.0, -8.0), (210.0, 4.0), (220.0, -10.0)]
        .into_iter()
        .enumerate()
    {
        let (f, p) = scar_at(s, t);
        v.push(ground(format!("hf_ember_ground_{}", i + 1), f, p));
    }
    for (i, (s, t, yaw)) in [(449.5, -1.5, 20.0), (480.0, -6.0, 140.0), (530.0, 4.0, 250.0)].into_iter().enumerate() {
        let (f, p) = scar_at(s, t);
        v.push(bx(format!("hf_furrow_pod_{}", i + 1), f, p, yaw, POD).chance(0.75).empty(0.3));
    }
    for (i, (s, t, yaw)) in [(512.0, -8.0, 0.0), (530.0, -12.0, 90.0)].into_iter().enumerate() {
        let (f, p) = scar_at(s, t);
        v.push(bx(format!("hf_furrow_duffel_{}", i + 1), f, p, yaw, r#"{"duffel": 2, "backpack": 1}"#));
    }
    for (i, (s, t)) in [(455.0, 4.0), (462.0, -4.0), (490.0, 8.0), (505.0, -2.0), (550.0, 8.0)].into_iter().enumerate()
    {
        let (f, p) = scar_at(s, t);
        v.push(ground(format!("hf_furrow_ground_{}", i + 1), f, p));
    }
    out.push((
        "Ember Field and the Furrow (L2): pods thrown from the holds, the recovery crew's bags by the derrick",
        v,
    ));

    // ---- the Recovery Camp
    let f = places::at(CAMP, 0.0);
    let office = f.at(Vec3::new(-10.0, 12.0, 0.0));
    let mut v = Vec::new();
    v.push(bx("hf_camp_office_safe", office, (1.95, 0.3, 0.2), 180.0, r#"{"secure_safe": 1}"#).empty(0.2));
    v.push(
        bx("hf_camp_office_files", office, (-2.1, 0.5, 0.2), 0.0, r#"{"filing_cabinet": 1}"#).empty(0.5).chance(0.8),
    );
    v.push(ground("hf_camp_office_floor", office, (0.0, -0.4, 0.2)));
    for (i, (x, y, yaw)) in
        [(-9.0, -2.0, 0.0), (4.0, -8.0, 90.0), (12.0, 9.0, 180.0), (-18.0, 7.0, 270.0), (30.0, -22.0, 0.0)]
            .into_iter()
            .enumerate()
    {
        v.push(
            bx(format!("hf_camp_crate_{}", i + 1), f, (x, y, 0.0), yaw, r#"{"supply_crate": 3, "gang_box": 1}"#)
                .group("hf_camp_crates"),
        );
    }
    for (i, (x, y, yaw)) in [(-12.0, 16.0, 270.0), (5.0, 14.0, 180.0), (-22.0, -4.0, 0.0)].into_iter().enumerate() {
        v.push(
            bx(format!("hf_camp_duffel_{}", i + 1), f, (x, y, 0.0), yaw, r#"{"duffel": 3, "backpack": 1}"#).chance(0.7),
        );
    }
    v.push(bx("hf_camp_ammo_1", f, (-3.0, -9.0, 0.0), 90.0, r#"{"ammo_box": 1}"#));
    v.push(bx("hf_camp_ammo_2", f, (18.0, 1.0, 0.0), 180.0, r#"{"ammo_box": 2, "none": 1}"#));
    v.push(bx("hf_camp_med_roof", f, (-14.0, 19.25, 5.8), 270.0, r#"{"med_case": 1}"#));
    v.push(bx("hf_camp_depot_case", f, (34.0, -26.0, 0.05), 90.0, r#"{"weapon_case": 1}"#));
    out.push(("The Recovery Camp (L2; the site office, L3)", v));

    // ---- Pinewatch
    let mut v = Vec::new();
    let homes =
        [(-25.0, 10.0, 15.0), (-20.0, 35.0, -10.0), (30.0, -15.0, 5.0), (-5.0, -30.0, 35.0), (-35.0, -15.0, -20.0)];
    for (k, (x, y, deg)) in homes.into_iter().enumerate() {
        let h = places::at(PINEWATCH + Vec2::new(x, y), deg);
        let g = ["hf_pw_home_1", "hf_pw_home_2", "hf_pw_home_3", "hf_pw_home_4", "hf_pw_home_5"][k];
        v.push(
            bx(format!("{g}_locker"), h, (-2.6, 2.2, 0.0), 270.0, r#"{"locker": 2, "cooler": 1}"#).group(g).empty(0.4),
        );
        v.push(
            bx(format!("{g}_bag"), h, (2.6, -1.4, 0.0), 180.0, r#"{"duffel": 2, "supply_crate": 1, "backpack": 1}"#)
                .group(g),
        );
        if k == 0 || k == 3 {
            v.push(ground(format!("{g}_floor"), h, (0.0, 0.5, 0.0)));
        }
    }
    let clinic = places::at(PINEWATCH + Vec2::new(8.0, -16.0), 10.0);
    for (i, x) in [-4.0, -2.5, 3.5].into_iter().enumerate() {
        v.push(
            bx(format!("hf_pw_clinic_med_{}", i + 1), clinic, (x, 3.1, 0.0), 270.0, r#"{"med_case": 1}"#)
                .group("hf_pw_clinic")
                .empty(0.3),
        );
    }
    v.push(
        bx("hf_pw_clinic_cabinet", clinic, (5.0, -2.5, 0.0), 180.0, r#"{"locker": 1, "filing_cabinet": 1}"#).empty(0.5),
    );
    let store = places::at(PINEWATCH + Vec2::new(14.0, 42.0), -5.0);
    v.push(bx("hf_pw_store_crate_1", store, (-4.0, 2.8, 0.0), 270.0, r#"{"supply_crate": 1}"#));
    v.push(bx("hf_pw_store_crate_2", store, (4.0, 2.8, 0.0), 270.0, r#"{"supply_crate": 2, "none": 1}"#));
    v.push(bx("hf_pw_store_cooler", store, (-4.8, -2.5, 0.0), 0.0, r#"{"cooler": 1}"#).empty(0.4));
    v.push(ground("hf_pw_store_floor", store, (0.0, 0.5, 0.0)));
    let pw = places::at(PINEWATCH, 0.0);
    v.push(ground("hf_pw_ground_tower", pw, (-13.0, -6.0, 0.0)));
    v.push(ground("hf_pw_ground_plate", pw, (10.0, 30.0, 0.0)));
    out.push((
        "Pinewatch (L2): one or two things in each home but the one the plate went through, the clinic's cases",
        v,
    ));

    // ---- the Sawmill, the Fire Lookout, the Ranger Post
    let f = places::at(SAWMILL, 15.0);
    let hall = places::mill_frame();
    let mut v = Vec::new();
    for (i, (x, y, yaw)) in
        [(-8.0, -3.6, 90.0), (-3.0, 3.6, 270.0), (4.0, -3.6, 90.0), (8.0, 3.6, 270.0)].into_iter().enumerate()
    {
        v.push(
            bx(format!("hf_saw_crate_{}", i + 1), hall, (x, y, 0.15), yaw, r#"{"supply_crate": 3, "gang_box": 1}"#)
                .group("hf_saw_crates"),
        );
    }
    v.push(bx("hf_saw_ammo", hall, (-8.0, 3.6, 0.15), 270.0, r#"{"ammo_box": 1}"#));
    v.push(loose("hf_saw_bench", hall, (-3.0, 0.0, 1.1), "shelf", (1, 2), 0.25));
    v.push(ground("hf_saw_ground_1", hall, (6.0, -2.5, 0.15)));
    v.push(ground("hf_saw_ground_2", f, (2.0, 15.3, 0.0)));
    v.push(ground("hf_saw_ground_3", f, (-14.0, 13.0, 0.0)));
    out.push(("The Sawmill (L2)", v));

    let f = places::lookout_frame();
    let top = places::LOOKOUT_TOP - f.o.z;
    let v = vec![
        bx("hf_lookout_duffel", f, (-2.0, 0.0, top), 0.0, r#"{"duffel": 1}"#),
        bx("hf_lookout_ammo", f, (2.0, 0.0, top), 180.0, r#"{"ammo_box": 2, "none": 1}"#),
        ground("hf_lookout_ground_1", f, (4.8, 0.0, top)),
        ground("hf_lookout_ground_2", f, (-9.0, 3.0, 0.0)),
    ];
    out.push(("The Fire Lookout (L1-L2): on its platform", v));

    let f = places::at(RANGER, 20.0);
    let post = places::ranger_post();
    let v = vec![
        bx("hf_ranger_crate_1", post, (-2.8, 2.1, 0.0), 270.0, r#"{"supply_crate": 1}"#),
        bx("hf_ranger_crate_2", post, (2.8, 2.1, 0.0), 270.0, r#"{"supply_crate": 2, "none": 1}"#),
        bx("hf_ranger_case", post, (2.9, -1.6, 0.0), 180.0, r#"{"weapon_case": 1}"#),
        ground("hf_ranger_deck", f, (-14.0, 0.0, 4.0)),
        ground("hf_ranger_ground", f, (3.0, -6.0, 0.0)),
    ];
    out.push(("The Ranger Post (L1-L2)", v));

    // ---- the Lifeboat and the strays
    let f = places::at(LIFEBOAT, 20.0);
    let v = vec![
        bx("hf_lifeboat_locker_1", f, (-1.5, -4.6, 0.0), 270.0, r#"{"capsule_locker": 1}"#).empty(0.15),
        bx("hf_lifeboat_locker_2", f, (1.5, -4.6, 0.0), 270.0, r#"{"capsule_locker": 1}"#).empty(0.15),
        bx("hf_lifeboat_med", f, (5.5, 0.0, 0.0), 0.0, r#"{"med_case": 1}"#),
    ];
    out.push(("The Lifeboat (L3): its lockers stand by its hatch (the capsule's inside is not built yet)", v));

    let dish = places::at(DISH, 200.0);
    let landing = places::at(LANDING, 0.0);
    let v = vec![
        bx("hf_stray_pod_dish", dish, (7.5, 0.0, 0.0), 0.0, POD).chance(0.7).empty(0.3),
        bx("hf_stray_pod_landing", landing, (4.0, 6.0, 0.0), 0.0, POD).chance(0.7).empty(0.3),
        ground("hf_stray_ground_dish", dish, (-7.0, 0.0, 0.0)),
        ground("hf_stray_ground_landing", landing, (-2.0, 3.0, 0.0)),
    ];
    out.push(("Freight Pad and First Camp (L1): a pod each, something on the ground", v));
    out.push((
        "The 21 small places (STORY_LAYOUT 7 and 11.5; L1, pods at the two L2 ones): what each was left with, beside          its dressing",
        small_places(),
    ));
    out
}

/// What each small place holds (STORY_LAYOUT 7's loot column): containers (`choices`) or `None` for loose ground loot.
const SMALL_LOOT: [(&str, &[Option<&str>]); 21] = [
    ("p01", &[None]),
    ("p02", &[Some(r#"{"supply_crate": 1}"#)]),
    ("p03", &[Some(r#"{"duffel": 1}"#), None]),
    ("p04", &[None]),
    ("p05", &[Some(r#"{"cargo_pod": 1}"#)]),
    ("p06", &[Some(r#"{"duffel": 1}"#)]),
    ("p07", &[None]),
    ("p08", &[Some(r#"{"supply_crate": 1}"#)]),
    ("p09", &[Some(r#"{"duffel": 1}"#)]),
    ("p10", &[Some(r#"{"duffel": 1}"#)]),
    ("p11", &[Some(r#"{"supply_crate": 1}"#)]),
    ("p12", &[Some(r#"{"duffel": 1}"#)]),
    ("p13", &[Some(r#"{"cargo_pod": 1}"#)]),
    ("p14", &[None]),
    ("p15", &[None]),
    ("p16", &[Some(r#"{"cargo_pod": 1}"#), Some(r#"{"cargo_pod": 1}"#)]),
    ("p17", &[Some(r#"{"duffel": 1}"#)]),
    ("p18", &[Some(r#"{"duffel": 1}"#)]),
    ("p19", &[None]),
    ("p20", &[Some(r#"{"gang_box": 1}"#)]),
    ("p21", &[None]),
];

/// The small places' spots: each beside its dressing (searched round its anchor in rings, on the dressed level, for
/// floor a container fits on with nothing of the dressing in it), facing its middle.
fn small_places() -> Vec<Spot> {
    let s = super::story::Story::get();
    let l = &super::story_tests::dressed_layer().0;
    let mut out = Vec::new();
    for (id, what) in SMALL_LOOT {
        let p = s.small.iter().find(|p| p.id == id).expect("a small place");
        let c = super::story::v(p.at);
        let mut taken: Vec<Vec2> = Vec::new();
        for (k, w) in what.iter().enumerate() {
            let (len, wid, h) = w
                .map(|ch| {
                    let name = ch.split('"').nth(1).expect("a container");
                    size(name).expect("a container size")
                })
                .unwrap_or((0.4, 0.4, 0.4));
            let fits = |q: Vec2, yaw: f32| {
                let a = yaw.to_radians();
                let (fwd, side) = (Vec2::new(a.cos(), a.sin()), Vec2::new(-a.sin(), a.cos()));
                let z = super::terrain::ground(q.x, q.y);
                [-1.0, 0.0, 1.0].iter().all(|i| {
                    [-1.0, 0.0, 1.0].iter().all(|j| {
                        let r = q + fwd * (len * 0.5 + 0.2) * i + side * (wid * 0.5 + 0.2) * j;
                        let top = bevy(r.extend(z + h + 0.3));
                        let t = l.world.trace_box(top, top - glam::Vec3::Y * (h + 1.1), Vec3::ZERO);
                        !t.start_solid && t.hit() && (t.end.y - z).abs() < 0.3
                    })
                }) && taken.iter().all(|o| o.distance(q) > 2.5)
            };
            let spot = (0..12)
                .flat_map(|ring| (0..16).map(move |a| (ring, a)))
                .map(|(ring, a)| {
                    let r = 2.0 + ring as f32 * 1.5;
                    let ang = (a as f32 * 22.5 + ring as f32 * 7.0).to_radians();
                    c + Vec2::new(ang.cos(), ang.sin()) * r
                })
                .find(|q| {
                    let yaw = (c - *q).to_angle().to_degrees();
                    fits(*q, yaw)
                })
                .unwrap_or_else(|| panic!("{id}: no room round {c}"));
            taken.push(spot);
            let f = places::at(spot, 0.0);
            let yaw = (c - spot).to_angle().to_degrees();
            let sid = format!("hf_small_{id}_{}", k + 1);
            out.push(match w {
                Some(ch) => {
                    let b = bx(sid, f, (0.0, 0.0, 0.0), yaw, ch);
                    if ch.contains("cargo_pod") { b.empty(0.3) } else { b.empty(0.25) }
                }
                None => ground(sid, f, (0.0, 0.0, 0.0)),
            });
        }
    }
    out
}

const GROUPS: &[(&str, u32, u32)] = &[
    ("hf_fore_pods", 5, 7),
    ("hf_aft_pods", 3, 5),
    ("hf_aft_crates", 2, 4),
    ("hf_tail_cells", 2, 4),
    ("hf_bow_cabin_1", 2, 3),
    ("hf_bow_cabin_2", 2, 4),
    ("hf_bow_cabin_3", 1, 3),
    ("hf_ember_pods", 3, 5),
    ("hf_camp_crates", 3, 5),
    ("hf_pw_home_1", 1, 2),
    ("hf_pw_home_2", 1, 2),
    ("hf_pw_home_3", 1, 2),
    ("hf_pw_home_4", 1, 2),
    ("hf_pw_home_5", 1, 2),
    ("hf_pw_clinic", 2, 3),
    ("hf_saw_crates", 2, 4),
];

/// The floor under design point `p` (searching from 0.6 m above it), if there is one within 2 m and nothing solid at
/// the start.
fn floor(l: &Level, p: Vec3) -> Option<(f32, Vec3)> {
    let from = bevy(p + Vec3::Z * 0.6);
    let t = l.world.trace_box(from, from - glam::Vec3::Y * 2.6, Vec3::ZERO);
    (t.hit() && !t.start_solid).then_some((t.end.y, t.normal))
}

fn level() -> &'static Level {
    use std::sync::OnceLock;
    static L: OnceLock<Level> = OnceLock::new();
    L.get_or_init(|| super::build().expect("hullfall builds"))
}

/// Writes `loot.ron` from the table (each spot's height taken from the floor under it).
#[test]
#[ignore = "HULLFALL_LOOT=1 cargo test -p vetf_sim write_hullfall_loot -- --ignored"]
fn write_hullfall_loot() {
    assert!(std::env::var("HULLFALL_LOOT").is_ok(), "HULLFALL_LOOT=1 writes game/assets/maps/hullfall/loot.ron");
    let l = level();
    let mut s = String::new();
    s += "// HULLFALL's container and loose-loot spots (design/systems/LOOT_SPAWNS.md; design/maps/colony_wreck/MAP.md 11).\n";
    s += "// Design frame, metres: x east, y north, z up. A container's position is the floor under its footprint's middle;\n";
    s +=
        "// yaw_deg is the way its front faces (0 = east, counter-clockwise). The wreck's own containers: cargo_pod,\n";
    s += "// capsule_locker (the crew's lockers), seed_vault (the Listener's ark caches). Written from vetf_sim\n";
    s += "// maps::new_maps::hullfall::loot_spots (which also checks every spot) and free to edit by hand or in build mode.\n";
    s += "// The `hf_bow_*` spots stand in the Bow at its starting pose and must ride it: bow::carried_from_start(p, stage).\n";
    s += "(\n    schema: 1,\n    map_id: \"hullfall\",\n    loot_spots: [\n";
    for (title, spots) in sections() {
        s += &format!("        // ---- {title}\n");
        for sp in spots {
            let mut p = sp.frame.p(sp.at);
            let (z, _) = floor(l, p).unwrap_or_else(|| panic!("{}: no floor under {p}", sp.id));
            p.z = z;
            let (x, y) = ((p.x * 100.0).round() / 100.0, (p.y * 100.0).round() / 100.0);
            let (z, _) = floor(l, Vec3::new(x, y, p.z)).unwrap();
            let z = (z * 100.0).round() / 100.0;
            match sp.what {
                What::Box { choices, group, empty, chance } => {
                    let d = sp.frame.dir(Vec3::new(sp.yaw.to_radians().cos(), sp.yaw.to_radians().sin(), 0.0));
                    let yaw = d.y.atan2(d.x).to_degrees().rem_euclid(360.0).round() as i32 % 360;
                    s += &format!(
                        "        (id: \"{}\", position: [{x:.2}, {y:.2}, {z:.2}], yaw_deg: {yaw}, loot_table: \"\", choices: {choices}",
                        sp.id
                    );
                    if let Some(c) = chance {
                        s += &format!(", spawn_chance: {c}");
                    }
                    if let Some(g) = group {
                        s += &format!(", group: \"{g}\"");
                    }
                    if let Some(e) = empty {
                        s += &format!(", part_empty_chance: {e}");
                    }
                    s += "),\n";
                }
                What::Loose { table, count, spread } => {
                    s += &format!(
                        "        (id: \"{}\", position: [{x:.2}, {y:.2}, {z:.2}], loot_table: \"{table}\", count: ({}, {}), spread_m: {spread}),\n",
                        sp.id, count.0, count.1
                    );
                }
            }
        }
    }
    s += "    ],\n    loot_groups: [\n";
    for (id, min, max) in GROUPS {
        s += &format!("        (id: \"{id}\", min: {min}, max: {max}),\n");
    }
    s += "    ],\n)\n";
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../assets/maps/hullfall/loot.ron");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, s).unwrap();
}

#[test]
fn every_loot_spot_sits_on_a_floor_or_a_surface_and_fits_where_it_is() {
    let text = include_str!("../../../../../assets/maps/hullfall/loot.ron");
    let doc = Placements::from_ron(text).expect("loot.ron is a Placements doc");
    assert_eq!(doc.map_id, MAP_ID);
    let l = level();
    let mut seen = std::collections::HashSet::new();
    let mut problems = Vec::new();
    for s in &doc.loot_spots {
        assert!(seen.insert(&s.id), "{} twice", s.id);
        let p = Vec3::new(s.position[0] as f32, s.position[1] as f32, s.position[2] as f32);
        // on a floor (or a surface) a player could stand on
        match floor(l, p) {
            Some((z, n)) if (z - p.z).abs() < 0.05 && n.y > 0.69 => {}
            other => {
                problems.push(format!("{} at {p}: the surface under it is {other:?}", s.id));
                continue;
            }
        }
        if s.choices.is_empty() {
            // loose loot: a little clear space over its point
            if !l.world.box_free(bevy(p) + glam::Vec3::Y * 0.3, Vec3::splat(0.12)) {
                problems.push(format!("{} (loose) at {p} is inside something", s.id));
            }
            continue;
        }
        let yaw = s.yaw_deg.expect("a container spot has a yaw") as f32;
        let a = yaw.to_radians();
        let (fwd, side) = (Vec2::new(a.cos(), a.sin()), Vec2::new(-a.sin(), a.cos()));
        for c in s.choices.keys().filter(|c| *c != "none") {
            let Some((len, wid, h)) = size(c) else {
                problems.push(format!("{}: no container {c}", s.id));
                continue;
            };
            // a 3 x 3 grid over the footprint: the column from its top down finds the floor under it, never something
            // in between or nothing
            for i in [-1.0, 0.0, 1.0] {
                for j in [-1.0, 0.0, 1.0] {
                    let q = p.truncate() + fwd * (len * 0.5 - 0.05) * i + side * (wid * 0.5 - 0.05) * j;
                    let top = bevy(q.extend(p.z + h));
                    let t = l.world.trace_box(top, top - glam::Vec3::Y * (h + 0.8), Vec3::ZERO);
                    let ok = !t.start_solid && t.hit() && t.end.y > p.z - 0.6 && t.end.y < p.z + 0.45;
                    if !ok {
                        problems.push(format!(
                            "{} ({c}): at {q} the column finds {:?} (start solid {})",
                            s.id,
                            t.hit().then_some(t.end.y),
                            t.start_solid
                        ));
                    }
                }
            }
        }
        if let Some(g) = &s.group {
            assert!(doc.loot_groups.iter().any(|gr| &gr.id == g), "{}: no group {g}", s.id);
        }
        if s.id.starts_with("hf_bow_") {
            assert!(bow::holds(p, 0), "{} is not in the Bow", s.id);
        }
    }
    assert!(problems.is_empty(), "{} problems:\n{}", problems.len(), problems.join("\n"));
    for g in &doc.loot_groups {
        let members = doc.loot_spots.iter().filter(|s| s.group.as_ref() == Some(&g.id)).count() as u32;
        assert!(g.min <= g.max && g.max <= members, "group {} picks {}..={} of {members}", g.id, g.min, g.max);
    }
    assert!(doc.loot_spots.len() >= 120, "{}", doc.loot_spots.len());
}
