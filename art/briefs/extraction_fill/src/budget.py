"""Triangle and draw-call budget per proposal (catalog props, the tree kit, the v3 homes).

    python budget.py        prints the table quoted in PLAN.md and writes ../data/budget.json

LOD0 triangles if everything in a zone were in view at once. Draw calls: catalog props are instanced per (mesh,
material), so a zone costs about one draw per unique prop material in view (measured: about 2 per prop), plus the
procedural pieces merged per 128 m map chunk and kit material (as the plant). Shadows double both.
"""
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import proposals as P  # noqa: E402

CAT = {p["id"]: p for p in json.load(open(os.path.join(P.ROOT, "assets", "props", "catalog.json"),
                                            encoding="utf-8"))["props"]}
# props on integrate-r1 (the camps batch) not yet on main: triangles from that catalog
CAT_EXTRA = dict(tent_dome=784, tent_dome_collapsed=526, tarp_lean_to=1604, cardboard_shelter=1072,
                 sleeping_bag_pile=452, mattress_dirty=456, fire_barrel=1664, camp_stove=632, crate_table=836,
                 camp_sofa_wrecked=2400, laundry_line_camp=652, generator_camp=1096, string_lights=1116,
                 barricade_car_doors=5060, barricade_sheet_metal=2236, barricade_pallet_wall=2460,
                 watchtower_scrap=4700, loot_stash_tarped=1640, car_on_blocks_kit=916, car_door_loose=404,
                 car_wheel_loose=1768, shopping_trolley_tipped=1172)
SPECIES = json.load(open(os.path.join(P.ROOT, "game", "assets", "maps", "extraction", "trees", "species.json"),
                         encoding="utf-8"))


def tree_tris(vid):
    for v in SPECIES.get("variants", []):
        if v.get("id") == vid:
            return v.get("lod0_triangles") or v.get("lod0_tris") or v.get("triangles") or 9000
    return 9000


# zone -> (catalog props {id: count}, procedural LOD0 triangles, procedural kit materials, new trees {variant: n},
#          new textures)
PLAN = {
    1: (dict(pickup_truck=1, panel_van=1, burnt_car=1, sedan_car=1, concrete_barrier=10, water_barrier=6, guard_hut=1,
             tarp_lean_to=1, tent_dome=1, light_tower=1, boom_barrier=1, traffic_cone=8, gang_box=1, ammo_box=1,
             backpack=1, duffel_bag=1, first_aid_cabinet=1),
        2500, 2, dict(apple=len([p for p in P.ZONES[0]["pieces"] if p[0] == "tree"])), "beehive prop (request)"),
    2: (dict(pickup_truck=1, feed_silo=2, hay_bale_round=10, tyre_stack=2, drum_cluster=1, jerry_cans=2, tool_chest=1,
             scrap_heap=1, ibc_tank=2, gang_box=1, toolbox=1),
        14000, 6, {}, "none (plant families: PSteel, PRoofSheet, PConcrete, PYard)"),
    3: (dict(pickup_truck=1, feed_silo=1, hay_bale_round=6, water_trough=2, wheelbarrow=1, garden_tools=1,
             chest_of_drawers=1, kitchen_drawer=1, toolbox=1, duffel_bag=1, compost_bin=1),
        26000, 8, dict(apple=12), "brick farmhouse trims (from the farm's art pass)"),
    4: (dict(tent_dome=3, tent_dome_collapsed=1, tarp_lean_to=2, cardboard_shelter=1, sleeping_bag_pile=2,
             mattress_dirty=2, fire_barrel=3, camp_stove=1, crate_table=1, camp_sofa_wrecked=1, laundry_line_camp=1,
             generator_camp=1, string_lights=2, barricade_car_doors=1, barricade_sheet_metal=2,
             barricade_pallet_wall=2, watchtower_scrap=1, loot_stash_tarped=2, car_on_blocks_kit=1,
             shopping_trolley_tipped=2),
        1500, 1, {}, "none"),
    5: (dict(greenhouse=1, raised_bed_sleeper=6, ibc_tank=3, rain_tank=1, pickup_truck=1, wheelbarrow=1, garden_tools=2,
             plant_pots=2, box_stack=2, toolbox=1),
        14000, 4, {}, "polytunnel film (torn, alpha mask) 1k"),
    6: (dict(power_transformer=3, substation_gantry=1, isolator_switch=1, control_kiosk=1, control_cabinet=1,
             moving_truck=1, metal_crate=1, cable_drum=2),
        9000, 3, {}, "none (palisade from the plant)"),
    7: (dict(foresters_hut=1, log_stack=4, woodpile=2, log_pile_small=3, hunting_stand=1, pickup_truck=1, site_office=1,
             fuel_tank_bunded=1, jerry_cans=1, generator_site=1, gang_box=1, cable_drum=1),
        1000, 1, {}, "none (a clearing removes about 40 forest plants)"),
    8: (dict(shuttle_stop=1, sedan_car=1, panel_van=1, litter_bin=2, road_sign_direction=2, crate_table=1, box_stack=1),
        2000, 2, {}, "none"),
    "M": (dict(hay_bale_round=12, hay_bale_stack=1, panel_van=1, cable_drum=2, moving_truck=1, burnt_car=1,
               flytip_pile=2, scrap_heap=1, tyre_stack=1),
          6000, 2, dict(hawthorn=40, hazel=30), "pollard-willow tree variant (tree kit)"),
}


def zone_budget(props, proc, mats, trees):
    tris = proc
    n = 0
    for pid, k in props.items():
        t = CAT[pid]["triangles"] if pid in CAT else CAT_EXTRA.get(pid)
        if t is None:
            raise KeyError(pid)
        tris += t * k
        n += k
    tree_t = sum(tree_tris(v) * k for v, k in trees.items())
    draws = 2 * len(props) + mats
    return dict(props=n, unique_props=len(props), prop_tris=tris - proc, proc_tris=proc, tree_tris=tree_t,
                total_lod0=tris + tree_t, draws=draws)


def culdesac_budget(key):
    o = P.OPTIONS[key]
    homes = sum(P.HOUSE_TRIS[h[3]] for h in o["houses"])
    n_ent = sum(1 for h in o["houses"] if h[3] == "enterable")
    furniture = n_ent * 30 * 1700                  # about 30 furniture and loot pieces per furnished home
    cars = sum(12000 for _ in o["cars"])
    sales = 33104 if any(e[0] == "sales" for e in o["extras"]) else 0
    garden = 25000 + 6 * 1500                      # fences, gates, bins, sheds, garden life
    street = 6 * 512 + 8 * 600 + 4000              # lamps, bins and bollards, kerbs and markings
    ground = 15000                                 # new street, bulb, pavements, drives, lawns (kit ribbons)
    return dict(homes=len(o["houses"]), enterable=n_ent, home_tris=homes, furniture_tris=furniture, car_tris=cars,
                sales_tris=sales, garden_tris=garden, street_tris=street, ground_tris=ground,
                total_lod0=homes + furniture + cars + sales + garden + street + ground,
                # homes share the kit's materials (the extension: 12 for 3 homes); merged per material: ~15 draws,
                # plus about 25 for the props; furnished interiors add ~20 each when looked into
                draws=15 + 25 + 20 * n_ent)


if __name__ == "__main__":
    out = {}
    print(f"{'zone':6s} {'props':>5s} {'uniq':>4s} {'prop k':>7s} {'proc k':>7s} {'tree k':>7s} {'total k':>8s} {'draws':>5s}")
    for z, (props, proc, mats, trees, tex) in PLAN.items():
        b = zone_budget(props, proc, mats, trees)
        b["textures"] = tex
        out[str(z)] = b
        print(f"{str(z):6s} {b['props']:5d} {b['unique_props']:4d} {b['prop_tris'] / 1e3:7.1f} {b['proc_tris'] / 1e3:7.1f} "
              f"{b['tree_tris'] / 1e3:7.1f} {b['total_lod0'] / 1e3:8.1f} {b['draws']:5d}   {tex}")
    for k in P.OPTIONS:
        b = culdesac_budget(k)
        out["culdesac_" + k] = b
        print(k, b)
    json.dump(out, open(os.path.join(HERE, "..", "data", "budget.json"), "w"), indent=1)
