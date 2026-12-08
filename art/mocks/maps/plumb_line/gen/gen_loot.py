# Writes game/assets/maps/plumb_line/loot.ron (LOOT_SPAWNS.md format) from the lists below.
# Run: python gen_loot.py <path to loot.ron>
import sys

def whole(v):
    return str(int(v)) if float(v).is_integer() else f(v)

def f(v):
    s = f"{v:.3f}".rstrip("0")
    return s + "0" if s.endswith(".") else s

out = []
groups = []

def section(title):
    out.append("")
    out.append(f"        // {title}")

def box(id, x, y, z, yaw, choices, group=None, chance=None, empty=None, mode=None):
    c = ", ".join(f'"{k}": {whole(w)}' for k, w in choices.items())
    s = f'(id: "pl_{id}", position: [{f(x)}, {f(y)}, {f(z)}], yaw_deg: {whole(yaw)}, loot_table: "", choices: {{{c}}}'
    if group: s += f', group: "pl_{group}"'
    if chance is not None: s += f", spawn_chance: {f(chance)}"
    if empty is not None: s += f", part_empty_chance: {f(empty)}"
    if mode: s += f', mode: "{mode}"'
    out.append("        " + s + "),")

def loose(id, x, y, z, table, count=(1, 2), spread=0.2, chance=None):
    s = f'(id: "pl_{id}", position: [{f(x)}, {f(y)}, {f(z)}], loot_table: "{table}", count: ({count[0]}, {count[1]}), spread_m: {f(spread)}'
    if chance is not None: s += f", spawn_chance: {f(chance)}"
    out.append("        " + s + "),")

def group(id, lo, hi):
    groups.append(f'        (id: "pl_{id}", min: {lo}, max: {hi}),')

LOCKERS = {"locker": 3, "cell_locker": 2}
CRATES = {"supply_crate": 3, "ammo_box": 2, "gang_box": 1, "none": 1}

# ------------------------------------------------------------------ the anchor (L4)
section("THE ANCHOR, the ring hall (floor 0): crew lockers against the core, two to four of six each side")
group("ring_w_lockers", 2, 4)
group("ring_e_lockers", 2, 4)
for i, y in enumerate([436.0, 436.95, 437.9, 501.0, 501.95, 502.9]):
    box(f"ring_w_locker_{i+1}", 459.46, y, 0.0, 180.0, LOCKERS, group="ring_w_lockers", empty=0.35)
for i, y in enumerate([436.0, 436.95, 437.9, 446.0, 446.95, 447.9]):
    box(f"ring_e_locker_{i+1}", 540.54, y, 0.0, 0.0, LOCKERS, group="ring_e_lockers", empty=0.35)
box("ring_s_crate", 480.0, 415.0, 0.0, 90.0, {"supply_crate": 3, "frame_canister": 1, "none": 1})
box("ring_s_kit", 520.0, 425.0, 0.0, 270.0, {"tether_kit": 3, "none": 1})
box("ring_n_ammo", 470.0, 525.0, 0.0, 270.0, {"ammo_box": 3, "none": 1})
box("ring_n_med", 478.0, 514.0, 0.0, 270.0, {"med_case": 3, "none": 1})
box("ring_w_weapon", 445.0, 492.0, 0.0, 0.0, {"weapon_case": 1, "none": 2})
loose("ring_floor_w", 450.0, 470.0, 0.0, "ground", spread=0.5)
loose("ring_floor_s", 505.0, 418.0, 0.0, "ground", spread=0.5)

section("The dispatch office: two or three filing cabinets (some drawers empty), the safe, papers on the desks")
group("office_files", 2, 3)
for i, y in enumerate([512.0, 512.6, 513.2, 513.8]):
    box(f"office_file_{i+1}", 540.78, y, 0.0, 0.0, {"filing_cabinet": 1}, group="office_files", empty=0.45)
box("office_safe", 558.7, 511.2, 0.0, 180.0, {"secure_safe": 2, "none": 3}, mode="extraction")
loose("office_desk_1", 546.0, 525.8, 0.76, "desk")
loose("office_desk_2", 553.0, 525.8, 0.76, "desk", chance=0.7)
loose("office_shelf", 559.15, 515.0, 1.5, "shelf", chance=0.7)

section("The platform (+12): a row of climber cell lockers by the bridge (three to five of six), kits and a pod")
group("platform_cells", 3, 5)
for i, x in enumerate([462.5, 463.8, 465.1, 466.4, 467.7, 469.0]):
    box(f"platform_cell_{i+1}", x, 504.5, 12.0, 270.0, {"cell_locker": 1}, group="platform_cells", empty=0.3)
box("platform_kit_se", 530.0, 500.0, 12.0, 180.0, {"tether_kit": 2, "none": 1})
box("platform_kit_sw", 470.0, 440.0, 12.0, 0.0, {"tether_kit": 2, "none": 1})
box("platform_pod", 520.0, 446.0, 12.0, 90.0, {"climber_pod": 2, "none": 1})
loose("platform_ground", 475.0, 465.0, 12.0, "ground", spread=0.5, chance=0.6)

section("The collar's gallery (+24) and the pit's tunnel")
box("gallery_kit_n", 500.0, 482.5, 24.0, 270.0, {"tether_kit": 3, "none": 1})
box("gallery_kit_w", 488.0, 462.0, 24.0, 0.0, {"tether_kit": 3, "none": 2})
loose("tunnel_ground", 500.0, 445.0, 9.0, "ground", spread=0.4, chance=0.6)

# ------------------------------------------------------------------ the Tension Hall (L3)
section("THE TENSION HALL (floor -6): two or three maintenance kits along the aisle, the galleries, the booth")
group("hall_kits", 2, 3)
for i, (x, y, yaw) in enumerate([(497.0, 630.0, 0.0), (503.0, 645.0, 180.0), (497.0, 660.0, 0.0), (503.0, 615.0, 180.0)]):
    box(f"hall_kit_{i+1}", x, y, -6.0, yaw, {"tether_kit": 3, "supply_crate": 1}, group="hall_kits", empty=0.3)
box("hall_cells", 493.0, 680.0, -6.0, 180.0, {"cell_locker": 2, "none": 1})
box("hall_crate_s", 508.0, 556.0, -6.0, 0.0, {"supply_crate": 2, "ammo_box": 1, "none": 1})
box("hall_gallery_w", 474.2, 630.0, 0.0, 0.0, {"ammo_box": 2, "none": 1})
box("hall_gallery_e", 525.8, 600.0, 0.0, 180.0, {"duffel": 2, "locker": 1, "none": 1})
box("booth_files", 486.25, 701.0, -6.0, 270.0, {"filing_cabinet": 1}, empty=0.5)
loose("booth_console", 481.0, 698.5, -4.9, "desk")
loose("hall_floor", 500.0, 590.0, -6.0, "ground", spread=0.5)
box("hall_roof", 500.0, 650.0, 4.4, 90.0, {"ammo_box": 1, "none": 2})

# ------------------------------------------------------------------ the Dispatch Tower (L4)
section("THE DISPATCH TOWER: each office floor has one or two of a locker, a cabinet and a case, papers on its desks")
for lvl in [0.0, 6.0, 12.0, 18.0, 24.0]:
    n = int(lvl)
    group(f"tower_{n}", 1, 2)
    box(f"tower_{n}_locker", 330.0, 509.54, lvl, 90.0, {"locker": 1}, group=f"tower_{n}", empty=0.4)
    box(f"tower_{n}_files", 325.375, 503.0, lvl, 180.0, {"filing_cabinet": 1}, group=f"tower_{n}", empty=0.45)
    box(f"tower_{n}_case", 337.0, 494.0, lvl, 90.0, {"ammo_box": 2, "med_case": 2, "duffel": 1}, group=f"tower_{n}")
    loose(f"tower_{n}_desk_w", 319.0, 505.8, lvl + 0.76, "desk", chance=0.6)
    loose(f"tower_{n}_desk_e", 340.0, 503.8, lvl + 0.76, "desk", chance=0.6)
    loose(f"tower_{n}_shelf", 330.0, 500.45, lvl + 1.5, "shelf", chance=0.5)
box("tower_ops_weapon", 320.0, 495.0, 30.0, 90.0, {"weapon_case": 2, "secure_safe": 1}, mode="extraction")
loose("tower_ops_console", 339.0, 515.5, 31.1, "desk")

# ------------------------------------------------------------------ the Visitor Centre (L2)
section("THE VISITOR CENTRE: the shop's counter and shelves, the admin desks upstairs, the roof and the terrace")
loose("vc_counter", 546.0, 270.6, 1.05, "desk")
loose("vc_shelf_1", 550.0, 277.3, 1.5, "shelf")
loose("vc_shelf_2", 550.0, 281.3, 1.5, "shelf", chance=0.6)
box("vc_duffel", 560.0, 230.0, 0.0, 90.0, {"duffel": 2, "backpack": 1, "none": 1})
box("vc_med", 505.0, 285.0, 0.0, 270.0, {"med_case": 2, "none": 1})
loose("vc_desk_1", 562.0, 235.8, 6.76, "desk")
loose("vc_desk_2", 562.0, 241.8, 6.76, "desk", chance=0.6)
box("vc_files", 570.0, 236.0, 6.0, 180.0, {"filing_cabinet": 1}, empty=0.5)
box("vc_roof", 540.0, 270.0, 12.0, 0.0, {"backpack": 1, "none": 1})
box("vc_terrace", 480.0, 260.0, 6.0, 0.0, {"duffel": 1, "none": 1})

section("The Processional")
box("proc_backpack", 500.0, 330.0, 0.0, 90.0, {"backpack": 1, "none": 1})
loose("proc_bench", 511.3, 305.9, 0.85, "ground", count=(1, 1), spread=0.15, chance=0.5)

# ------------------------------------------------------------------ the yards (L2)
section("THE YARDS: three to five of seven cargo pods between the tracks and on a wagon, crates, the gantry")
group("yard_pods", 3, 5)
for i, (x, y, z, yaw) in enumerate([(700.0, 425.0, 0.0, 90.0), (765.0, 395.0, 0.0, 90.0), (790.0, 470.0, 0.0, 0.0),
                                     (640.0, 365.0, 0.0, 0.0), (750.0, 440.0, 1.3, 90.0), (800.0, 515.0, 0.0, 180.0),
                                     (680.0, 485.0, 0.0, 0.0)]):
    box(f"yard_pod_{i+1}", x, y, z, yaw, {"climber_pod": 1}, group="yard_pods", empty=0.25)
box("yard_crate_1", 662.0, 432.0, 0.0, 0.0, CRATES)
box("yard_crate_2", 705.0, 470.0, 0.0, 90.0, CRATES)
box("yard_crate_3", 725.0, 470.0, 0.0, 270.0, CRATES)
box("yard_cells", 640.0, 395.0, 0.0, 0.0, {"cell_locker": 1, "none": 2})
box("gantry_ammo", 657.0, 400.0, 10.0, 0.0, {"ammo_box": 2, "none": 1})
loose("yard_ground_1", 700.0, 395.0, 0.0, "ground", spread=0.5)
loose("yard_ground_2", 770.0, 485.0, 0.0, "ground", spread=0.5)

# ------------------------------------------------------------------ Spindle (L1-L2, the clinic L3)
section("SPINDLE (the lower terrace, -14): two to four of the market's stalls, the alleys, the clinic")
group("market", 2, 4)
for i, (x, y, yaw, ch) in enumerate([(250.0, 180.0, 0.0, {"supply_crate": 2, "duffel": 1}), (262.0, 196.0, 90.0, {"duffel": 2, "backpack": 1}),
                                     (270.0, 172.0, 180.0, {"gang_box": 1, "supply_crate": 1}), (245.0, 200.0, 270.0, {"med_case": 1, "cooler": 1}),
                                     (275.0, 190.0, 0.0, {"cooler": 2, "ammo_box": 1})]):
    box(f"market_{i+1}", x, y, -14.0, yaw, ch, group="market")
box("alley_duffel", 203.0, 150.0, -14.0, 90.0, {"duffel": 2, "backpack": 1, "none": 2})
box("alley_backpack", 323.0, 125.0, -14.0, 0.0, {"backpack": 1, "none": 1})
box("rim_crate", 380.0, 300.0, -14.0, 0.0, {"supply_crate": 1, "ewaste_cage": 1, "none": 1})
box("clinic_med", 337.0, 160.0, -14.0, 270.0, {"med_case": 3, "none": 1})
box("clinic_roof", 343.0, 177.0, -7.0, 180.0, {"med_case": 1, "none": 1})
loose("market_ground", 258.0, 186.0, -14.0, "ground", spread=0.5)
loose("street_ground", 203.0, 250.0, -14.0, "ground", spread=0.5)

# ------------------------------------------------------------------ the crew camp (L1)
section("THE CREW CAMP: two to four lockers at the cabins' doors, the canteen's cooler")
group("camp_lockers", 2, 4)
for i, (x, y) in enumerate([(161.5, 583.84), (191.5, 583.84), (221.5, 609.84), (251.5, 609.84), (176.5, 635.84), (236.5, 661.84)]):
    box(f"camp_locker_{i+1}", x, y, 0.0, 90.0, {"locker": 1}, group="camp_lockers", empty=0.4)
box("canteen_cooler", 185.0, 683.0, 0.0, 270.0, {"cooler": 2, "none": 1})
box("camp_duffel", 205.0, 650.0, 0.0, 90.0, {"duffel": 2, "backpack": 1, "none": 1})
loose("camp_ground", 230.0, 600.0, 0.0, "ground", spread=0.5)

# ------------------------------------------------------------------ the outskirts
section("The power plant, the Lamp House, the Pod Works, the Freight Gate, the shore")
box("plant_cells", 697.0, 650.0, 0.0, 180.0, {"cell_locker": 2, "none": 1})
box("plant_cage", 695.0, 680.0, 0.0, 180.0, {"ewaste_cage": 1, "none": 1})
box("lamp_kit", 805.0, 725.0, 0.0, 180.0, {"tether_kit": 2, "none": 1})
box("lamp_disc", 835.0, 745.0, 16.0, 270.0, {"supply_crate": 1, "drop_cache": 1, "none": 1})
box("podworks_crate", 685.0, 200.0, 0.0, 180.0, {"supply_crate": 2, "gang_box": 1})
box("podworks_case", 685.0, 240.0, 0.0, 180.0, {"weapon_case": 1, "none": 1}, mode="extraction")
box("freight_crate", 959.0, 85.0, 0.3, 90.0, {"supply_crate": 1, "none": 1})
box("shore_duffel", 600.0, 830.0, 0.0, 90.0, {"duffel": 1, "none": 2})
box("west_backpack", 40.0, 570.0, 0.0, 0.0, {"backpack": 1, "none": 2})

text = """// SKYFOOT's container and loose-loot spots (design/systems/LOOT_SPAWNS.md, design/maps/tether_base/MAP.md 11).
// Design metres from the map's origin (x east, y north, z up; the plateau is 0, Spindle -14, the platform +12).
// A container spot's position is the floor under its footprint's middle; yaw_deg is the way its front faces
// (0 east, counter-clockwise). Loose loot lies on the surface it names. The map's own containers: climber_pod,
// tether_kit, cell_locker. The car's two CARGO PODs ride the climber (a mover): they are not spots here (BUILD_NOTES).
// The tests in vetf_sim maps/new_maps/plumb_line/tests.rs check every spot stands on a floor and is inside nothing.
// Laid out by a script once; edit it by hand (or in the builder mode) from here on.
(
    schema: 1,
    map_id: "plumb_line",
    loot_spots: [""" + "\n".join(out) + """
    ],
    loot_groups: [
""" + "\n".join(groups) + """
    ],
)
"""
open(sys.argv[1], "w", encoding="utf-8", newline="\n").write(text)
print(sum(1 for l in out if l.strip().startswith("(id")), "spots,", len(groups), "groups")
