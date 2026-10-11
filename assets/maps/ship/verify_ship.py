"""Check the exported ship interior against the game's rules (plain Python, no Blender).

Run:  python assets/maps/ship/verify_ship.py
- collision.json: schema 1, allowed phys, >= 4 planes, unit normals, every vertex inside every plane (2 mm), as
  vetf_sim::build_mode::collision::CollisionDocument::validate does;
- foliage.json: schema 1 volumes with positive sizes;
- ship_interior.glb: every socket in sockets.json is a node, and the node's Bevy forward (-Z of its rotation) and
  position match; lights (KHR_lights_punctual), mesh primitives and triangles are counted.
Writes assets/maps/ship/verify_report.json and exits non-zero on a failure.
"""
import json
import math
import struct
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
GAME = ROOT / "game/assets/maps/ship"
PHYS = {"glass", "wood_thin", "wood_thick", "sheet_metal", "metal_heavy", "drywall", "concrete", "brick", "cladding",
        "foliage_thin", "foliage_dense", "fabric", "plastic", "soil", "grass", "gravel", "sand", "asphalt", "paving",
        "water"}


def glb_json(path):
    raw = path.read_bytes()
    n, t = struct.unpack_from("<II", raw, 12)
    assert t == 0x4E4F534A
    return json.loads(raw[20:20 + n])


def qrot(q, v):
    x, y, z, w = q
    # v' = q v q*
    ux, uy, uz = x, y, z
    dot_uv = ux * v[0] + uy * v[1] + uz * v[2]
    dot_uu = ux * ux + uy * uy + uz * uz
    cx = uy * v[2] - uz * v[1]
    cy = uz * v[0] - ux * v[2]
    cz = ux * v[1] - uy * v[0]
    return [2 * dot_uv * u + (w * w - dot_uu) * vv + 2 * w * c for u, vv, c in zip((ux, uy, uz), v, (cx, cy, cz))]


def world_transforms(doc):
    nodes = doc["nodes"]
    parent = {}
    for i, n in enumerate(nodes):
        for c in n.get("children", []):
            parent[c] = i

    def local(n):
        return (n.get("translation", [0, 0, 0]), n.get("rotation", [0, 0, 0, 1]), n.get("scale", [1, 1, 1]))

    def qmul(a, b):
        ax, ay, az, aw = a
        bx, by, bz, bw = b
        return [aw * bx + ax * bw + ay * bz - az * by, aw * by - ax * bz + ay * bw + az * bx,
                aw * bz + ax * by - ay * bx + az * bw, aw * bw - ax * bx - ay * by - az * bz]
    out = {}

    def get(i):
        if i in out:
            return out[i]
        t, r, s = local(nodes[i])
        if i in parent:
            pt, pr = get(parent[i])
            t = [a + b for a, b in zip(pt, qrot(pr, t))]
            r = qmul(pr, r)
        out[i] = (t, r)
        return out[i]
    for i in range(len(nodes)):
        get(i)
    return out


def main():
    problems = []
    rep = {}
    # ---- collision
    col = json.loads((GAME / "collision.json").read_text(encoding="utf8"))
    assert col["schema"] == 1
    names = set()
    for v in col["volumes"]:
        if v["name"] in names:
            problems.append("duplicate collision name " + v["name"])
        names.add(v["name"])
        if v["phys"] not in PHYS or len(v["planes"]) < 4 or len(v["vertices"]) < 4 or not v["thickness_m"] > 0:
            problems.append("invalid volume " + v["name"])
        for p in v["planes"]:
            if math.sqrt(p[0] ** 2 + p[1] ** 2 + p[2] ** 2) < .99:
                problems.append("plane not unit in " + v["name"])
        for q in v["vertices"]:
            if not all(p[0] * q[0] + p[1] * q[1] + p[2] * q[2] <= p[3] + .002 for p in v["planes"]):
                problems.append("vertex outside planes in " + v["name"])
                break
    rep["collision_volumes"] = len(col["volumes"])
    rep["walkable_volumes"] = sum(1 for v in col["volumes"] if v.get("walkable"))
    rep["player_clips"] = sum(1 for v in col["volumes"] if v.get("kind") == "player_clip")
    # ---- foliage
    fol = json.loads((GAME / "foliage.json").read_text(encoding="utf8"))
    assert fol["schema"] == 1
    for f in fol["volumes"]:
        lo, hi = f["aabb"]["min"], f["aabb"]["max"]
        if not all(b > a for a, b in zip(lo, hi)) or f["foliage"] not in ("hedge", "bush", "tree", "climber"):
            problems.append("bad foliage volume " + f["name"])
    rep["foliage_volumes"] = len(fol["volumes"])
    # ---- glb
    doc = glb_json(GAME / "ship_interior.glb")
    nodes = doc["nodes"]
    by_name = {n.get("name"): i for i, n in enumerate(nodes)}
    wt = world_transforms(doc)
    sockets = json.loads((GAME / "sockets.json").read_text(encoding="utf8"))
    for s in sockets["sockets"]:
        i = by_name.get(s["name"])
        if i is None:
            problems.append("socket missing in glb: " + s["name"])
            continue
        t, r = wt[i]
        fwd = qrot(r, [0, 0, -1])
        if max(abs(a - b) for a, b in zip(t, s["position_bevy"])) > 1e-3:
            problems.append("socket position mismatch " + s["name"])
        if max(abs(a - b) for a, b in zip(fwd, s["forward_bevy"])) > 2e-3:
            problems.append("socket forward mismatch %s %s %s" % (s["name"], [round(x, 3) for x in fwd], s["forward_bevy"]))
    for f in fol["volumes"]:
        if f["name"] not in by_name:
            problems.append("FOL node missing for " + f["name"])
    lights = doc.get("extensions", {}).get("KHR_lights_punctual", {}).get("lights", [])
    prims = 0
    tris = 0
    for m in doc["meshes"]:
        for p in m["primitives"]:
            prims += 1
            idx = p.get("indices")
            tris += (doc["accessors"][idx]["count"] if idx is not None else doc["accessors"][p["attributes"]["POSITION"]]["count"]) // 3
    mats_no_phys = [m.get("name") for m in doc.get("materials", []) if "phys" not in m.get("extras", {})]
    for im in doc.get("images", []):
        if "uri" in im and not (GAME / im["uri"]).is_file():
            problems.append("missing image " + im["uri"])
    tex_bytes = sum(p.stat().st_size for p in (GAME / "textures").glob("*")) if (GAME / "textures").exists() else 0
    rep["textures_mb"] = round(tex_bytes / 1e6, 2)
    rep.update(nodes=len(nodes), meshes=len(doc["meshes"]), primitives=prims, triangles=tris, lights=len(lights),
               materials=len(doc.get("materials", [])), images=len(doc.get("images", [])),
               materials_without_phys=mats_no_phys, glb_mb=round((GAME / "ship_interior.glb").stat().st_size / 1e6, 2),
               sockets=len(sockets["sockets"]),
               shadowed_lights=[n.get("name") for n in nodes if n.get("extras", {}).get("shadows")])
    rep["problems"] = problems
    (HERE / "verify_report.json").write_text(json.dumps(rep, indent=1) + "\n", encoding="utf8", newline="\n")
    print(json.dumps({k: v for k, v in rep.items() if k != "problems"}, indent=1))
    print("PROBLEMS:", len(problems))
    for p in problems[:40]:
        print("  ", p)
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
