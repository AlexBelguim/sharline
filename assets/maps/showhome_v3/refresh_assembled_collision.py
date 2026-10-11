"""Rebuild the prop-instance part of collision_assembled_qa.json after library props changed (Blender, headless).

  blender -b --factory-startup -P assets/maps/showhome_v3/refresh_assembled_collision.py

build_core.py writes collision_assembled_qa.json as an independent Blender assembly of the core map: fixed kit
volumes plus every placed prop's convex volumes (placements.generated.json), with closed decor containers. A full
build_core run rebuilds the ground and houses too. This script keeps the fixed rows exactly as they are and redoes
only the instance rows the same way build_core.import_instance does: the instance transform, the closing delta of
OPEN parts for non-lootable containers (doors and lids to 0 deg about their axis, drawers to closed_location), and
an exact convex hull through the exported vertices. The game test
`maps::showhome_v3::tests::transformed_preview_matches_independently_assembled_closed_convex_source` checks it.
"""
import json
import math
import sys
from pathlib import Path

import bmesh
import bpy
from mathutils import Matrix, Vector

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import common as C  # noqa: E402

ROOT = C.ROOT
CAT = {r["id"]: r for r in json.loads((ROOT / "assets/props/catalog.json").read_text())["props"]}
PLACE = json.loads((HERE / "placements.generated.json").read_text())
LAYOUT = json.loads((HERE / "layout.json").read_text())


def hull(vs):
    """Same exact hull as build_core.hull: merge points under 1.8 mm, dissolve coplanar triangles."""
    bm = bmesh.new()
    for p in vs:
        bm.verts.new(p)
    bmesh.ops.remove_doubles(bm, verts=list(bm.verts), dist=0.0018)
    res = bmesh.ops.convex_hull(bm, input=list(bm.verts), use_existing_faces=False)
    for g in res["geom_interior"] + res["geom_unused"]:
        if isinstance(g, bmesh.types.BMVert) and g.is_valid:
            bm.verts.remove(g)
    bmesh.ops.dissolve_limit(bm, angle_limit=0.002, edges=list(bm.edges))
    for x in [x for x in bm.verts if not x.link_faces]:
        bm.verts.remove(x)
    bm.verts.index_update()
    v = [tuple(x.co) for x in bm.verts]
    f = [tuple(x.index for x in p.verts) for p in bm.faces]
    bm.free()
    return v, f


def open_deltas(pid):
    """World-delta per OPEN part that closes a non-lootable container, measured on the imported prop GLB."""
    C.bc.reset_scene()
    bpy.ops.import_scene.gltf(filepath=str(ROOT / "assets" / CAT[pid]["glb"]))
    bpy.context.view_layer.update()
    deltas = {}
    for o in bpy.context.scene.objects:
        if not o.name.startswith("OPEN_") or not o.get("pose"):
            continue
        old = o.matrix_world.copy()
        rotation = o.rotation_quaternion.to_euler("XYZ") if o.rotation_mode == "QUATERNION" else o.rotation_euler.copy()
        o.rotation_mode = "XYZ"
        o.rotation_euler = rotation
        if o.name.startswith("OPEN_DRAWER_"):
            o.location = Vector(o["closed_location"])
        elif "axis" in o:
            o.rotation_euler["XYZ".index(str(o["axis"])[-1])] = 0
        bpy.context.view_layer.update()
        deltas[o.name] = o.matrix_world @ old.inverted()
    return deltas


def main():
    path = HERE / "collision_assembled_qa.json"
    doc = json.loads(path.read_text())
    prefixes = tuple("COL_" + r["id"] + "__" for r in PLACE["instances"])
    fixed = [r for r in doc["volumes"] if not r["name"].startswith(prefixes)]
    closing = {}
    for pid in sorted({r["prop_id"] for r in PLACE["instances"] if CAT[r["prop_id"]]["category"] == "containers"
                       and not r["lootable"]}):
        closing[pid] = open_deltas(pid)
    C.bc.reset_scene()
    maproot = C.empty("SH3_MapOrigin", LAYOUT["origin"])
    for row in PLACE["instances"]:
        T = (Matrix.Translation(Vector(row["position"])) @ Matrix.Rotation(math.radians(row["yaw_deg"]), 4, "Z")
             @ Matrix.Scale(row["scale"], 4))
        deltas = closing.get(row["prop_id"], {}) if not row["lootable"] else {}
        for r in json.loads((ROOT / "assets" / CAT[row["prop_id"]]["collision"]).read_text())["volumes"]:
            delta = deltas.get(r["parent"], Matrix.Identity(4))
            vs = [tuple(T @ delta @ Vector(v)) for v in r["vertices"]]
            v, f = hull(vs)
            co = C.col_mesh(row["id"] + "__" + r["name"], v, f, r["phys"], r["kind"], r["walkable"])
            co["instance_id"] = row["id"]
            ev, ep = C.instance_exact(r, row["position"], row["yaw_deg"], row["scale"],
                                      [list(x) for x in delta] if r["parent"] in deltas else None)
            co["exact"] = json.dumps(dict(v=ev, p=ep))
            C.parent_keep(co, maproot)
    rows = C.collision_rows([o for o in bpy.context.scene.objects if o.name.startswith("COL_")])
    doc["volumes"] = fixed + rows
    C.write(path, doc)
    report = HERE / "phase1_report.json"
    if report.exists():
        data = json.loads(report.read_text())
        data["assembled_collision_volumes"] = len(doc["volumes"])
        C.write(report, data)
    print("ASSEMBLED_REFRESHED fixed", len(fixed), "instance", len(rows), flush=True)


main()
