"""House furniture sets (2026-10-11): kitchens, dining, living, bedrooms, bathrooms and light fixtures.

  blender -b --factory-startup -P assets/props/furniture_sets/build_furniture_sets.py [-- --only id,id] [--set A|B|C|shared]
          [--group kitchen,dining,living,bedroom,bathroom,lighting]

Three sets so houses differ (fs_styles.py): A "sage modern" (plain ids; it brings the existing v3 ids kitchen_base,
kitchen_wall, kitchen_drawer, dining_table, bed, bookcase, wardrobe, nightstand and dresser up to the second-pass bar,
keeping their ids, OPEN_* parts and LOOT_SLOT_n), B "warm oak family home" (`<item>_oak`) and C "slate loft"
(`<item>_slate`); the bathroom and most light fixtures are shared (lamps have cheap per-set variants).

Each prop goes to assets/props/<category>/<id>/ (glb, lod1, blend, collision.json, metadata.json, QA.json) and its
entry is merged by id into assets/props/catalog.json. Stage into the game with
  python assets/maps/showhome_v3/deploy_props.py --ids <ids>
"""
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import fs_lib as F  # noqa: E402
import fs_styles as ST  # noqa: E402
import fs_kitchen as KI  # noqa: E402
import fs_rooms as RM  # noqa: E402
import fs_bedroom as BE  # noqa: E402
import fs_bath as BA  # noqa: E402
import fs_lighting as LI  # noqa: E402


def spec(pid, group, category, fn, s=None, container=None, size="medium", mount=None, mount_z=None, design=""):
    return dict(pid=pid, group=group, category=category, fn=fn, set=s, container=container, size=size, mount=mount,
                mount_z=mount_z, design=design)


def kitchen_specs():
    out = []
    for s in "ABC":
        S = ST.SETS[s]

        def P(item, s=s):
            return ST.pid(item, s)
        kc = "kitchen_cabinet"
        out += [
            spec(P("kitchen_base"), "kitchen", "containers", lambda S=S: KI.base_doors(S, .9, 2, 11), s, kc, "large",
                 design="2-door floor unit, 0.9 m, worktop at 0.91 m"),
            spec(P("kitchen_base_1door"), "kitchen", "containers", lambda S=S: KI.base_doors(S, .6, 1, 12, knocked=True), s, kc,
                 "medium", design="1-door floor unit, 0.6 m, its plinth knocked loose"),
            spec(P("kitchen_base_narrow"), "kitchen", "containers", lambda S=S: KI.base_doors(S, .3, 1, 13), s, kc, "small",
                 design="narrow 1-door floor unit, 0.3 m"),
            spec(P("kitchen_sink_single"), "kitchen", "containers", lambda S=S: KI.base_sink(S, .6), s, kc, "medium",
                 design="single sink unit, 0.6 m: one bowl, swan-neck tap, trap inside"),
            spec(P("dishwasher"), "kitchen", "containers", lambda S=S: KI.dishwasher(S), s, kc, "medium",
                 design="integrated dishwasher, 0.6 m, drop-down door in the set's front, racks of plates"),
            spec(P("kitchen_wall_narrow"), "kitchen", "containers", lambda S=S: KI.wall_unit(S, .3, 1), s, kc, "small", "wall", 1.45,
                 design="narrow 1-door wall unit, 0.3 m" + (", black-framed glass door" if S["wall_glass"] else "")),
            spec(P("kitchen_drawer"), "kitchen", "containers", lambda S=S: KI.base_drawers(S, .6), s, kc, "medium",
                 design="3-drawer floor unit, 0.6 m, a towel over the open top drawer"),
            spec(P("kitchen_sink"), "kitchen", "containers", lambda S=S: KI.base_sink(S, .9), s, kc, "large",
                 design="double sink unit, 0.9 m: bowl, drainer, swan-neck tap, trap inside, plates left in the bowl"),
            spec(P("kitchen_hob"), "kitchen", "containers", lambda S=S: KI.base_hob(S, .6), s, kc, "medium",
                 design="hob and oven unit, 0.6 m: %s cooktop, drop-down oven door, storage drawer" % S["hob"].replace("_", " ")),
            spec(P("kitchen_corner"), "kitchen", "containers", lambda S=S: KI.base_corner(S), s, kc, "large",
                 design="L corner floor unit, 0.9 x 0.9 m (back-right corner; rotate +90 for back-left)"),
            spec(P("kitchen_wall"), "kitchen", "containers", lambda S=S: KI.wall_unit(S, .9, 2), s, kc, "medium", "wall", 1.45,
                 design="2-door wall unit, 0.9 m" + (", black-framed glass doors" if S["wall_glass"] else "")),
            spec(P("kitchen_wall_1door"), "kitchen", "containers", lambda S=S: KI.wall_unit(S, .6, 1), s, kc, "medium", "wall",
                 1.45, design="1-door wall unit, 0.6 m" + (", black-framed glass door" if S["wall_glass"] else "")),
            spec(P("kitchen_tall"), "kitchen", "containers", lambda S=S: KI.tall_unit(S), s, kc, "large",
                 design="tall larder unit, 0.6 x 2.17 m, two doors, stocked shelves"),
            spec(P("fridge_freezer"), "kitchen", "containers", lambda S=S: KI.fridge(S), s, kc, "large",
                 design="freestanding fridge-freezer, 0.6 x 1.85 m" + (", rounded retro clay" if s == "B" else "")),
            spec(P("extractor_hood"), "kitchen", "furniture", lambda S=S: KI.hood(S), s, None, "medium", "wall", 1.55,
                 design="cooker hood for a 0.6 m hob, chimney to a 2.6 m ceiling"),
            spec(P("worktop_end"), "kitchen", "furniture", lambda S=S: KI.worktop_end(S), s, None, "small",
                 design="run end: 18 mm end panel under a worktop return"),
        ]
    return out


def room_specs():
    A, B, C = ST.SETS["A"], ST.SETS["B"], ST.SETS["C"]
    one = [([1], 1)]
    return [
        # dining (B's chairs are the core map's oak `dining_chair`)
        spec("dining_table", "dining", "furniture", RM.table_sage, "A", design="pale ash table on splayed legs, 1.8 x 0.9 m"),
        spec("dining_chair_sage", "dining", "furniture", RM.chair_sage, "A", size="small",
             design="ash chair with a sage-grey seat and a curved back rail"),
        spec("dining_table_oak", "dining", "furniture", RM.table_oak, "B",
             design="farmhouse table: oak top with breadboard ends on a cream turned-leg base, 1.8 x 0.9 m"),
        spec("dining_table_slate", "dining", "furniture", RM.table_slate, "C", design="walnut top on black steel U-frames, 2.0 x 0.9 m"),
        spec("dining_chair_slate", "dining", "furniture", RM.chair_slate, "C", size="small",
             design="black square-tube chair, cognac leather seat and back sling"),
        # living
        spec("rug", "living", "furniture", lambda: RM.rug("sage", 2.0, 1.4, 7), "A", design="2.0 x 1.4 m rug, one corner folded"),
        spec("media_unit", "living", "furniture", lambda: RM.media_unit(A, "sage"), "A",
             design="sage media unit on ash legs, open middle shelf, cracked flat TV"),
        spec("sofa_oak", "living", "furniture", RM.sofa_oak, "B", design="clay three-seater, oak bun feet, throw and cushions"),
        spec("armchair_oak", "living", "furniture", RM.armchair_oak, "B", design="exposed oak frame armchair with cushions"),
        spec("rug_oak", "living", "furniture", lambda: RM.rug("oak", 2.0, 1.4, 8), "B", design="2.0 x 1.4 m kilim-style rug"),
        spec("sofa_slate", "living", "furniture", RM.sofa_slate, "C", design="cognac leather sofa on a steel sled base, one cushion slashed"),
        spec("armchair_slate", "living", "furniture", RM.armchair_slate, "C", design="steel tube sling chair in cognac leather"),
        spec("rug_slate", "living", "furniture", lambda: RM.rug("slate", 2.2, 1.6, 9), "C", design="2.2 x 1.6 m striped rug"),
        spec("media_unit_slate", "living", "furniture", lambda: RM.media_unit(C, "slate"), "C",
             design="walnut fluted media unit on a steel frame, cracked flat TV, toppled speaker"),
        # bedroom: set A (the first four keep the old ids' nodes)
        spec("bed", "bedroom", "furniture", lambda: BE.bed("sage", "double", False, 1, throw=True), "A",
             design="double bed: ash frame, sage channel headboard, unmade"),
        spec("bed_single", "bedroom", "furniture", lambda: BE.bed("sage", "single", True, 2), "A", design="single bed, made"),
        spec("kids_bed", "bedroom", "furniture", lambda: BE.bed("kids", "kids", False, 3), "A",
             design="kids' house-frame bed with a guard rail and a teddy"),
        spec("wardrobe", "bedroom", "containers", lambda: BE.wardrobe(A, "sage", 1.4, .6, 2.05), "A", "dresser", "large",
             design="sage two-door wardrobe, rail of clothes, hat shelf"),
        spec("dresser", "bedroom", "containers", lambda: BE.chest(A, "sage", 1.25, .5, 1.0, one * 3, ("tapered", .14), 4,
                                                                   BE.dresser_clutter_sage), "A", "dresser", "medium",
             design="sage three-drawer dresser on ash legs, a standing mirror and a toppled bottle"),
        spec("nightstand", "bedroom", "containers", lambda: BE.chest(A, "sage", .5, .4, .55, one * 3, ("tapered", .12), 5,
                                                                      BE.nightstand_clutter), "A", "dresser", "small",
             design="sage three-drawer nightstand on ash legs"),
        spec("bookcase", "bedroom", "furniture", BE.bookcase, "A", design="ash bookcase, sage back, books leaning and toppled"),
        # bedroom: set B
        spec("bed_oak", "bedroom", "furniture", lambda: BE.bed("oak", "double", True, 4, throw=True, pillows=3), "B",
             design="oak double bed with slatted ends, made, a knitted throw"),
        spec("bed_single_oak", "bedroom", "furniture", lambda: BE.bed("oak", "single", False, 5), "B", design="oak single bed, unmade"),
        spec("bunk_bed_oak", "bedroom", "furniture", BE.bunk_bed, "B", design="oak bunk bed, ladder rungs at the foot"),
        spec("wardrobe_oak", "bedroom", "containers", lambda: BE.wardrobe(B, "oak", 1.2, .6, 1.95), "B", "dresser", "large",
             design="oak wardrobe with cream shaker doors, a cornice and a drawer"),
        spec("dresser_oak", "bedroom", "containers", lambda: BE.chest(B, "oak", 1.0, .48, .92, [([.5, .5], .8), ([1], 1), ([1], 1.1)],
                                                                       ("bun", .08), 6, BE.dresser_clutter_oak), "B", "dresser", "medium",
             design="oak chest: two small and two long drawers on bun feet"),
        spec("nightstand_oak", "bedroom", "containers", lambda: BE.chest(B, "oak", .45, .4, .6, [([1], 1), (None, 1.3)], ("tapered", .2),
                                                                          7, BE.nightstand_clutter_oak), "B", "dresser", "small",
             design="oak nightstand: a drawer over an open shelf"),
        # bedroom: set C
        spec("bed_slate", "bedroom", "furniture", lambda: BE.bed("slate", "double", False, 6), "C",
             design="walnut platform bed, cognac leather channel headboard, unmade"),
        spec("bed_single_slate", "bedroom", "furniture", lambda: BE.bed("metal", "single", True, 7), "C",
             design="black steel tube single bed"),
        spec("wardrobe_slate", "bedroom", "containers", lambda: BE.wardrobe(C, "slate", 1.2, .62, 2.1), "C", "dresser", "large",
             design="slate wardrobe on black steel legs, long black bars"),
        spec("dresser_slate", "bedroom", "containers", lambda: BE.chest(C, "slate", 1.2, .46, .8, [([.5, .5], 1), ([.5, .5], 1)],
                                                                         ("frame", .3), 8, BE.dresser_clutter_slate), "C", "dresser",
             "medium", design="walnut four-drawer chest on a black steel frame with a low shelf"),
        spec("nightstand_slate", "bedroom", "containers", lambda: BE.chest(C, "slate", .45, .38, .52, one, ("frame", .3), 9,
                                                                            BE.nightstand_clutter_slate), "C", "dresser", "small",
             design="walnut drawer on a black steel frame with a low shelf"),
        # bathroom (shared)
        spec("toilet", "bathroom", "furniture", BA.toilet, None, design="close-coupled toilet, lid up"),
        spec("vanity_basin", "bathroom", "containers", BA.vanity, None, "medical", "medium",
             design="cream vanity with an ash top and a vessel basin"),
        spec("bath", "bathroom", "furniture", BA.bath, None, design="built-in bath in a tiled alcove, glass screen, riser shower"),
        spec("shower", "bathroom", "furniture", BA.shower, None, design="0.9 m shower cubicle, tiled walls, door left open"),
    ]


def lighting_specs():
    out = []
    for v, suf, s in (("sage", "", None), ("oak", "_oak", "B"), ("slate", "_slate", "C")):
        out += [
            spec("pendant_dome" + suf, "lighting", "lighting", lambda v=v: LI.pendant_dome(v), s, mount="ceiling",
                 design="dome pendant (%s), shade bottom 0.64 m below the ceiling" % v),
            spec("wall_sconce" + suf, "lighting", "lighting", lambda v=v: LI.wall_sconce(v), s, size="small", mount="wall",
                 mount_z=1.65, design="up-and-down wall sconce (%s)" % v),
            spec("floor_lamp" + suf, "lighting", "lighting", lambda v=v: LI.floor_lamp(v), s,
                 design="floor lamp with a drum shade (%s)" % v + (", oak tripod" if v == "oak" else "")),
            spec("table_lamp" + suf, "lighting", "lighting", lambda v=v: LI.table_lamp(v), s, size="small",
                 design="table lamp (%s)" % v),
        ]
    out += [
        spec("pendant_cage", "lighting", "lighting", LI.pendant_cage, None, mount="ceiling", design="black cage pendant, exposed bulb"),
        spec("flush_light", "lighting", "lighting", LI.flush_light, None, mount="ceiling", design="round flush ceiling light, opal dome"),
        spec("desk_lamp", "lighting", "lighting", LI.desk_lamp, None, size="small", design="articulated desk lamp, clay"),
        spec("wall_lantern", "lighting", "lighting", LI.wall_lantern, None, size="small", mount="wall", mount_z=1.75,
             design="outdoor wall lantern, frosted panes"),
        spec("led_panel", "lighting", "lighting", LI.led_panel, None, mount="ceiling", design="1.2 x 0.3 m garage LED panel"),
    ]
    return out


def all_specs():
    return kitchen_specs() + room_specs() + lighting_specs()


def main():
    argv = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []

    def arg(name):
        return set(argv[argv.index(name) + 1].split(",")) if name in argv else None
    only, sets, groups = arg("--only"), arg("--set"), arg("--group")
    done = []
    for sp in all_specs():
        if only and sp["pid"] not in only:
            continue
        if sets and (sp["set"] or "shared") not in sets:
            continue
        if groups and sp["group"] not in groups:
            continue
        S = ST.SETS[sp["set"]] if sp["set"] else None
        F.begin(sp["pid"], sp["category"], S["key"] if S else None, sp["container"], sp["size"], sp["mount"], sp["mount_z"],
                sp["design"])
        ST.setup(sp["set"] or "A")
        sp["fn"]()
        entry = F.finish(sp["pid"], sp["category"], sp["container"])
        done.append(entry)
        print("FURNITURE", sp["pid"], entry["triangles"], "tris", entry["collision_volumes"], "volumes",
              [round(v, 2) for v in entry["size_m"]], flush=True)
    F.RB.merge_catalog(done)
    print("FURNITURE_DONE", len(done), flush=True)


if __name__ == "__main__":
    main()
