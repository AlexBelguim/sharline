"""Export the full extraction layout (design/maps/extraction/src/layout_data.py) for the map build.

    python export_layout.py

The design folder stays the single source of truth. This script imports it (and the diagram's derived geometry:
crossings, bank-following polygons, towpaths, X5) and writes everything the terrain and Blender builds need into
`../data/layout_build.json`, in the design frame (metres, x east, y north, origin = the playable rect's SW corner).
Nothing here invents layout: widths and kinds that the diagram only draws are named constants below.
"""
import json
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", "..", "..", ".."))
DESIGN = os.path.join(ROOT, "design", "maps", "extraction", "src")
sys.path.insert(0, DESIGN)

import geom as G             # noqa: E402
import layout_data as D      # noqa: E402
import make_diagram as M     # noqa: E402

OUT = os.path.normpath(os.path.join(HERE, "..", "data", "layout_build.json"))

# Road kinds -> carriageway width (m) and surface. The layout gives these in its comments (main 9, street 6.5,
# gravel 4); field paths and cover paths are drawn as dashed / dotted lines, so they get narrow trodden strips.
ROAD_KIND = {
    "main": dict(width=9.0, surface="asphalt", verge=3.0, kerb=False, markings=True),
    "street": dict(width=6.5, surface="asphalt", verge=2.0, kerb=True, markings=True),
    "gravel": dict(width=4.0, surface="gravel", verge=1.5, kerb=False, markings=False),
    "field": dict(width=2.2, surface="dirt", verge=1.0, kerb=False, markings=False),
    "cover": dict(width=1.6, surface="dirt", verge=0.8, kerb=False, markings=False),
}


def resample_keep(P, step):
    """Resample a polyline every `step` metres, keeping its last point."""
    P = np.asarray(P, float)
    R = M.resample(P, step)
    if np.linalg.norm(R[-1] - P[-1]) > 1e-6:
        R = np.vstack([R, P[-1:]])
    return R


def arr(a, nd=2):
    return [[round(float(v), nd) for v in p] for p in np.asarray(a, float)]


def pt(p, nd=2):
    return [round(float(v), nd) for v in p]


def main():
    X = M.derive()
    out = dict(
        source="design/maps/extraction/src/layout_data.py (v0.2), exported by assets/maps/extraction/src/export_layout.py",
        frame="design metres: x east, y north, z up, origin SW corner of the playable rect; bevy = (x, z, -y)",
        playable=[0.0, 0.0, D.MAP_W, D.MAP_H],
        speeds=D.SPEED,
    )
    out["river"] = dict(line=arr(resample_keep(X["river"], 4.0)), half_width=D.RIVER_HALF_W, bank=D.RIVER_BANK_W,
                        towpath_offset=D.TOWPATH_OFF)
    out["highway"] = dict(line=arr(resample_keep(X["hw"], 4.0)), deck_half=D.HW_DECK_HALF, slope=D.HW_SLOPE_W,
                          cutting_north_of_y=D.HW_CUT_ABOVE_Y, embankment_south_of_y=D.HW_EMB_BELOW_Y,
                          gantry_y=D.HW_GANTRY_Y, lorry_y=D.HW_LORRY_Y)
    roads = []
    for r in D.ROADS:
        line = X["roads"][r["id"]]["line"]
        roads.append(dict(id=r["id"], name=r["name"], kind=r["kind"], **ROAD_KIND[r["kind"]],
                          line=arr(resample_keep(line, 2.0))))
    for p in D.PATHS:
        line = G.catmull_rom(p["pts"], samples=8)
        roads.append(dict(id=p["id"], name=p["id"], kind=p["kind"], **ROAD_KIND[p["kind"]],
                          line=arr(resample_keep(line, 2.0))))
    for i, t in enumerate(X["tow"]):
        roads.append(dict(id=f"TOWPATH_{t['side']}{i}", name=f"towpath ({t['side']} bank)", kind="field",
                          **ROAD_KIND["field"], line=arr(resample_keep(t["line"], 2.0))))
    out["roads"] = roads
    cross = {}
    for cid, c in X["cross"].items():
        deck_w = next((k.get("deck_w") for k in D.RIVER_CROSSINGS if k["id"] == cid), None)
        cross[cid] = dict(name=c["name"], at=pt(c["at"]), dir=pt(c["dir"], 4), a=pt(c["a"]), b=pt(c["b"]),
                          span=round(float(c["span"]), 2), deck_w=deck_w, note=c["note"])
    out["crossings"] = cross
    out["forests"] = [dict(id=f["id"], name=f["name"], poly=arr(f["poly"])) for f in X["forests"]]
    out["clearings"] = [pt(c, 1) for c in D.CLEARINGS]
    out["fields"] = [dict(id=f["id"], poly=arr(f["pts"]), stripe=f["stripe"]) for f in D.FIELDS]
    out["nursery"] = D.NURSERY
    out["hedgerows"] = [arr(h) for h in D.HEDGEROWS]
    out["ditches"] = [arr(resample_keep(G.catmull_rom(d, 8), 2.0)) for d in D.DITCHES]
    out["hay"] = arr(D.HAY)
    out["powerline"] = arr(D.POWERLINE)
    out["field_structures"] = [dict(id=f["id"], name=f["name"], rect=pt(f["rect"]), style=f["style"])
                               for f in D.FIELD_STRUCTURES]
    structs = []
    for s in D.STRUCTURES:
        d = dict(style=s["style"], poi=s.get("poi"))
        if "rect" in s:
            d["rect"] = pt(s["rect"])
        else:
            d["circle"] = pt(s["circle"])
        structs.append(d)
    out["structures"] = structs
    pois = []
    for p in D.POIS:
        if p.get("fill"):
            continue                       # the fill's places: named in the design, built by fill.py
        d = dict(id=p["id"], name=p["name"], tier=p["tier"], kind=p["kind"], group=p["group"], node=pt(p["node"]),
                 poly=arr(M.poi_poly(p)))
        if "rect" in p:
            d["rect"] = pt(p["rect"])
        if "circle" in p:
            d["circle"] = pt(p["circle"])
        pois.append(d)
    out["pois"] = pois
    out["tdm"] = dict(rect=pt(D.TDM["rect"]))
    out["inset"] = pt(D.INSET_EXT)
    # DIRECTION_LOG 21 (2026-10-11): extraction raids hold 16 players and use all eight zones, so S7 and S8 are
    # always open (the v0.2 layout still marks them "16 players only").
    out["raid_players"] = 16
    out["spawns"] = [dict({k: v for k, v in s.items() if k != "only16"}, rect=pt(s["rect"]), open="always")
                     for s in D.SPAWNS]
    out["extracts"] = [dict(id=e["id"], name=e["name"], kind=e["kind"], cond=e["cond"], for_side=e["for_side"],
                            note=e["note"], at=pt(X["ext"][e["id"]]), radius=D.EXTRACT_R) for e in D.EXTRACTS]
    out["landmarks"] = [{k: (pt(v) if isinstance(v, tuple) else v) for k, v in lm.items()} for lm in D.LANDMARKS]
    out["ziplines"] = [dict(z, a=pt(z["a"]), b=pt(z["b"])) for z in D.ZIPLINES]
    out["chokepoints"] = [dict(k, at=pt(M.choke_at(X, k))) for k in D.CHOKEPOINTS]
    out["sightlines"] = [dict(id=s["id"], note=s["note"], a=pt(X["sight"][s["id"]][0]), b=pt(X["sight"][s["id"]][1]))
                         for s in D.SIGHTLINES]
    os.makedirs(os.path.dirname(OUT), exist_ok=True)
    with open(OUT, "w", encoding="utf-8", newline="\n") as f:
        json.dump(out, f, indent=1, ensure_ascii=False)
        f.write("\n")
    print("wrote", OUT, f"({os.path.getsize(OUT) / 1024:.0f} KiB)")


if __name__ == "__main__":
    main()
