"""Round-5 fit checks, contact sheets and the view-model framing check, built from the EXPORTED .glb files (so the
sheets show exactly what the game loads; parts snap onto the socket nodes read from the gun .glb).

Run:
  "C:/Program Files/Blender Foundation/Blender 5.2/blender.exe" -b --factory-startup --python-exit-code 1 \
      -P render_round5.py -- [--only fit,guns,sidearms,tiers,parts,cross,vm] [--samples 32]
Writes renders/ (PNG), fit_check.json, and the sheets (renders/sheets/*.png) through grid.py (system Python + PIL).
"""
import json
import math
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import r5lib as R  # noqa: E402
from r5lib import bc, bpy, Matrix, Vector  # noqa: E402
import r5render as RR  # noqa: E402
from mathutils.bvhtree import BVHTree  # noqa: E402

W = os.path.join(R.PROJECT, "assets", "weapons")
RD = os.path.join(HERE, "renders")
SD = os.path.join(RD, "sheets")
ONLY = set(R.FLAG["--only"].split(",")) if isinstance(R.FLAG.get("--only"), str) else None
SAMPLES = int(R.FLAG.get("--samples", 32))


def on(k):
    return ONLY is None or k in ONLY


def P(*a):
    return os.path.join(W, *a)


GUNS = {
    "mako": dict(prefix="MAKO", base=P("ar7_mako", "mako_base.glb")),
    "warden": dict(prefix="WARDEN", base=P("vk50_warden", "warden_base.glb")),
    "hornet": dict(prefix="HORNET", base=P("hx9_hornet", "hornet_base.glb")),
    "bison": dict(prefix="BISON", base=P("bk12_bison", "bison_base.glb")),
    "heron": dict(prefix="HERON", base=P("dm4_heron", "heron_base.glb")),
    "mastiff": dict(prefix="MASTIFF", base=P("hc50_mastiff", "mastiff_base.glb")),
    "wren": dict(prefix="WREN", base=P("fp57_wren", "wren_base.glb")),
}
A5 = P("attachments", "round5")
OPT = P("attachments", "optics")
TAC = P("attachments", "tactical")
PART = {
    # existing shared attachments
    "optic_reddot": OPT + "/ATT_optic_reddot.glb", "optic_holo": OPT + "/ATT_optic_holo.glb",
    "optic_projector": OPT + "/ATT_optic_projector.glb", "optic_3x": OPT + "/ATT_optic_3x.glb",
    "optic_thermal": OPT + "/ATT_optic_thermal.glb", "optic_sniper": OPT + "/ATT_optic_sniper.glb",
    "laser_R": TAC + "/ATT_laser_R.glb", "laser_L": TAC + "/ATT_laser_L.glb",
    "flashlight_R": TAC + "/ATT_flashlight_R.glb", "flashlight_L": TAC + "/ATT_flashlight_L.glb",
    "bipod": TAC + "/ATT_bipod.glb",
    # gun-specific
    "mako_stock_standard": P("ar7_mako", "MAKO_stock_standard.glb"), "mako_mag_30": P("ar7_mako", "MAKO_mag_30.glb"),
    "warden_stock_standard": P("vk50_warden", "warden_stock_standard.glb"),
    "warden_mag_5": P("vk50_warden", "warden_mag_5.glb"),
    "hornet_mag_30": P("hx9_hornet", "HORNET_mag_30.glb"), "hornet_mag_45": P("hx9_hornet", "HORNET_mag_45.glb"),
    "bison_tube_6": P("bk12_bison", "BISON_tube_6.glb"), "bison_tube_8": P("bk12_bison", "BISON_tube_8.glb"),
    "heron_mag_10": P("dm4_heron", "HERON_mag_10.glb"), "heron_mag_20": P("dm4_heron", "HERON_mag_20.glb"),
    "heron_stock_std": P("dm4_heron", "HERON_stock_std.glb"), "heron_stock_cheek": P("dm4_heron",
                                                                                     "HERON_stock_cheek.glb"),
    "mastiff_mag_7": P("hc50_mastiff", "MASTIFF_mag_7.glb"), "mastiff_mag_9": P("hc50_mastiff", "MASTIFF_mag_9.glb"),
    "wren_mag_20": P("fp57_wren", "WREN_mag_20.glb"), "wren_mag_30": P("fp57_wren", "WREN_mag_30.glb"),
}
for grp, ids in (("muzzle", ["supp_556", "supp_9mm", "supp_12g", "supp_338", "supp_50", "supp_57", "comp_556_t1",
                             "comp_556_t2", "comp_556_t3", "comp_9mm_t1", "comp_9mm_t2", "comp_9mm_t3",
                             "choke_tight", "choke_wide"]),
                 ("stocks", ["stock_tube_t1", "stock_tube_t2", "stock_tube_t3"]),
                 ("tactical", ["grip_t1", "grip_t2", "grip_t3"]), ("optics", ["optic_4x", "optic_pistol_dot"])):
    for i in ids:
        PART[i] = os.path.join(A5, grp, f"ATT_{i}.glb")
SLOT = {}
for k in PART:
    SLOT[k] = ("Optic" if k.startswith("optic") else "Side_R" if k.endswith("_R") else "Side_L" if k.endswith("_L")
               else "Under" if k.startswith(("grip", "bipod")) else "Stock" if "stock" in k
               else "Mag" if ("mag" in k or "tube_" in k) else "Muzzle")

# what fits where (ROUND5_GUNS.md families; the existing parts' rows; Sidearms)
FITS = {
    "hornet": ["optic_reddot", "optic_holo", "optic_projector", "optic_3x", "laser_R", "laser_L", "flashlight_R",
               "flashlight_L", "hornet_mag_30", "hornet_mag_45", "supp_9mm", "comp_9mm_t1", "comp_9mm_t2",
               "comp_9mm_t3", "stock_tube_t1", "stock_tube_t2", "stock_tube_t3", "grip_t1", "grip_t2", "grip_t3"],
    "bison": ["optic_reddot", "optic_holo", "laser_R", "laser_L", "flashlight_R", "flashlight_L", "bison_tube_6",
              "bison_tube_8", "supp_12g", "choke_tight", "choke_wide", "stock_tube_t1", "stock_tube_t2",
              "stock_tube_t3", "grip_t1", "grip_t2", "grip_t3"],
    "heron": ["optic_reddot", "optic_holo", "optic_projector", "optic_3x", "optic_4x", "optic_thermal", "laser_R",
              "laser_L", "flashlight_R", "flashlight_L", "heron_mag_10", "heron_mag_20", "heron_stock_std",
              "heron_stock_cheek", "supp_556", "comp_556_t1", "comp_556_t2", "comp_556_t3", "grip_t1", "grip_t2",
              "grip_t3", "bipod"],
    "mako": ["supp_556", "comp_556_t1", "comp_556_t2", "comp_556_t3", "stock_tube_t1", "stock_tube_t2",
             "stock_tube_t3", "grip_t1", "grip_t2", "grip_t3"],
    "warden": ["supp_338"],
    "mastiff": ["optic_pistol_dot", "supp_50", "mastiff_mag_7", "mastiff_mag_9", "laser_R", "laser_L",
                "flashlight_R", "flashlight_L"],
    "wren": ["optic_pistol_dot", "supp_57", "wren_mag_20", "wren_mag_30", "laser_R", "laser_L", "flashlight_R",
             "flashlight_L"],
}
# expected, hidden overlaps (not fit errors)
EXPECTED = {
    ("bison", "bison_tube_6"): "the tube's rear 4 mm sits inside the receiver face (hidden seat)",
    ("bison", "bison_tube_8"): "rear seat in the receiver + the tube passes through the barrel band (hidden)",
}


# ------------------------------------------------------------------------------------------------ scene
def clear():
    for o in list(bpy.data.objects):
        if o.name.startswith(("L_", "_RCam")):
            continue
        bpy.data.objects.remove(o, do_unlink=True)
    for coll in (bpy.data.meshes, bpy.data.materials, bpy.data.images):
        for d in list(coll):
            if d.users == 0:
                coll.remove(d)


def load(path):
    before = set(bpy.data.objects)
    bpy.ops.import_scene.gltf(filepath=path)
    new = [o for o in bpy.data.objects if o not in before]
    return new


def find(objs, name):
    for o in objs:
        if o.name == name or o.name.split(".")[0] == name:
            return o
    return None


class Build:
    """A gun from its .glb with parts snapped on its socket nodes."""

    def __init__(self, gun, parts=()):
        self.gun = gun
        self.prefix = GUNS[gun]["prefix"]
        self.base = load(GUNS[gun]["base"])
        self.root = find(self.base, f"{self.prefix}_Root") or [o for o in self.base if o.parent is None][0]
        self.parts = {}
        for p in parts:
            self.add(p)

    def socket(self, slot):
        return find(self.base, f"{self.prefix}_SOCKET_{slot}")

    def add(self, pid):
        s = self.socket(SLOT[pid])
        if s is None:
            print("NO SOCKET", self.gun, pid, SLOT[pid])
            return []
        new = load(PART[pid])
        bpy.context.view_layer.update()
        for r in [o for o in new if o.parent is None]:
            r.parent = s
            r.matrix_parent_inverse = Matrix()
            r.matrix_basis = Matrix()
        bpy.context.view_layer.update()
        self.parts[pid] = new
        return new

    def meshes(self, with_parts=True):
        objs = [o for o in self.base if o.type == "MESH"]
        if with_parts:
            for v in self.parts.values():
                objs += [o for o in v if o.type == "MESH"]
        return objs


def bvh(objs):
    dg = bpy.context.evaluated_depsgraph_get()
    verts, polys = [], []
    for o in objs:
        ev = o.evaluated_get(dg)
        me = ev.to_mesh()
        me.calc_loop_triangles()
        off = len(verts)
        mw = ev.matrix_world
        verts += [mw @ v.co for v in me.vertices]
        polys += [[off + i for i in t.vertices] for t in me.loop_triangles]
        ev.to_mesh_clear()
    return BVHTree.FromPolygons(verts, polys, epsilon=0.0), verts


def penetration(a_objs, b_objs):
    """Deepest vertex of a inside b (and of b inside a), metres; plus overlapping triangle pairs."""
    ta, va = bvh(a_objs)
    tb, vb = bvh(b_objs)

    pairs = len(ta.overlap(tb))
    if pairs == 0:          # no crossing triangles: nothing can be inside (thin / open parts would fool the test)
        return 0.0, 0, None

    dirs = [Vector(d).normalized() for d in ((0.31, 0.17, 0.93), (-0.6, 0.5, -0.62), (0.7, -0.71, 0.05))]

    def parity(tree, v):
        votes = 0
        for d in dirs:
            n, o = 0, v.copy()
            for _ in range(64):
                hit = tree.ray_cast(o, d)
                if hit[0] is None:
                    break
                n += 1
                o = hit[0] + d * 1e-6
            votes += n % 2
        return votes >= 2

    def deepest(vs, tree):
        worst, at = 0.0, None
        for v in vs:
            loc, nrm, _i, d = tree.find_nearest(v)
            if loc is not None and d > 2e-5 and d > worst and (v - loc).dot(nrm) < 0 and parity(tree, v):
                worst, at = d, v
        return worst, at
    a = deepest(va, tb)
    b = deepest(vb, ta)
    w = a if a[0] >= b[0] else b
    return w[0], pairs, (None if w[1] is None else [round(c, 4) for c in w[1]])


# ------------------------------------------------------------------------------------------------ fit
def fit_checks():
    report = {}
    sel = R.FLAG.get("--pairs")
    sel = set(sel.split(",")) if isinstance(sel, str) else None
    for gun, parts in FITS.items():
        for pid in parts:
            if sel and f"{gun}+{pid}" not in sel:
                continue
            clear()
            b = Build(gun)
            new = b.add(pid)
            pm = [o for o in new if o.type == "MESH"]
            gm = b.meshes(False)
            depth, pairs, at = penetration(pm, gm)
            row = {"max_penetration_mm": round(depth * 1000, 2), "tri_pairs": pairs, "at": at}
            if (gun, pid) in EXPECTED:
                row["expected"] = EXPECTED[(gun, pid)]
            report[f"{gun}+{pid}"] = row
            print("FIT", gun, pid, row, flush=True)
    # moving parts: the Mako's charging handle pulled 0.05 against the tube stocks; the Bison's pump stroke with
    # each grip against the receiver; pistol slides back against the optic/rails
    sweeps = {}
    if sel:
        print("FIT (selection only)", flush=True)
        return
    for pid in ("stock_tube_t1", "stock_tube_t2", "stock_tube_t3"):
        clear()
        b = Build("mako")
        new = b.add(pid)
        ch = find(b.base, "MAKO_ChargingHandle")
        ch.location.y += 0.05
        bpy.context.view_layer.update()
        d, pr, _at = penetration([o for o in new if o.type == "MESH"], [ch])
        sweeps[f"mako CH pulled 0.05 vs {pid}"] = round(d * 1000, 2)
    for pid in ("grip_t1", "grip_t2", "grip_t3"):
        clear()
        b = Build("bison")
        new = b.add(pid)
        pump = find(b.base, "BISON_Pump")
        pump.location.y += pump.get("stroke_m", 0.085)
        bpy.context.view_layer.update()
        fixed = [o for o in b.base if o.type == "MESH" and o.name.split(".")[0] not in
                 ("BISON_Pump", "BISON_ActionBars", "BISON_RailPump")]
        d, pr, _at = penetration([o for o in new if o.type == "MESH"], fixed)
        sweeps[f"bison pump back + {pid} vs receiver"] = round(d * 1000, 2)
    report["_sweeps_mm"] = sweeps
    bad = {k: v for k, v in report.items() if not k.startswith("_") and v["max_penetration_mm"] > 0.5
           and "expected" not in v}
    report["_summary"] = {"checked": len([k for k in report if not k.startswith("_")]),
                          "over_0.5mm_unexpected": bad}
    with open(os.path.join(HERE, "fit_check.json"), "w") as f:
        json.dump(report, f, indent=2)
    print("FIT SUMMARY", json.dumps(report["_summary"]), "SWEEPS", json.dumps(sweeps), flush=True)


# ------------------------------------------------------------------------------------------------ renders
def shot(name, objs, view, res=(1400, 800), **kw):
    return RR.shoot(objs, os.path.join(RD, name + ".png"), view, res=res, samples=SAMPLES, **kw)


KITS = {
    "hornet": {"bare": ["hornet_mag_30", "stock_tube_t1"],
               "kitA": ["optic_holo", "stock_tube_t3", "grip_t3", "comp_9mm_t3", "hornet_mag_45", "laser_R",
                        "flashlight_L"],
               "kitB": ["optic_reddot", "stock_tube_t2", "grip_t2", "supp_9mm", "hornet_mag_30", "flashlight_R"]},
    "bison": {"bare": ["bison_tube_6", "stock_tube_t1"],
              "kitA": ["optic_holo", "stock_tube_t3", "grip_t3", "choke_tight", "bison_tube_8", "laser_R",
                       "flashlight_L"],
              "kitB": ["optic_reddot", "stock_tube_t2", "grip_t1", "supp_12g", "bison_tube_8", "flashlight_R"]},
    "heron": {"bare": ["heron_mag_10", "heron_stock_std"],
              "kitA": ["optic_4x", "heron_stock_cheek", "grip_t3", "comp_556_t3", "heron_mag_20", "laser_R"],
              "kitB": ["optic_thermal", "heron_stock_std", "bipod", "supp_556", "heron_mag_20", "flashlight_L"]},
    "mastiff": {"bare": ["mastiff_mag_7"], "kitA": ["optic_pistol_dot", "supp_50", "mastiff_mag_9", "laser_R"]},
    "wren": {"bare": ["wren_mag_20"], "kitA": ["optic_pistol_dot", "supp_57", "wren_mag_30", "flashlight_R"]},
}


def render_guns(names, res):
    out = []
    for g in names:
        for kit, parts in KITS[g].items():
            clear()
            b = Build(g, parts)
            objs = b.meshes()
            views = ("right", "three_quarter") if kit != "kitB" else ("right", "fr_right")
            for v in views:
                out.append(shot(f"{g}_{kit}_{v}", objs, v, res=res))
    return out


def render_tiers():
    out = []
    fams = [("comp_556", ["comp_556_t1", "comp_556_t2", "comp_556_t3"], (0.75, -1, 0.35)),
            ("comp_9mm", ["comp_9mm_t1", "comp_9mm_t2", "comp_9mm_t3"], (0.75, -1, 0.35)),
            ("stock_tube", ["stock_tube_t1", "stock_tube_t2", "stock_tube_t3"], (0.9, 0.55, 0.25)),
            ("grip", ["grip_t1", "grip_t2", "grip_t3"], (0.85, -0.6, 0.15))]
    for fam, ids, d in fams:
        clear()
        loaded = {i: [o for o in load(PART[i]) if o.type == "MESH"] for i in ids}
        mn = Vector((1e9,) * 3)
        mx = Vector((-1e9,) * 3)
        for objs in loaded.values():
            a, b = RR.bounds(objs)
            mn = Vector(map(min, mn, a))
            mx = Vector(map(max, mx, b))
        focus = ((mn + mx) / 2, (mx - mn).length / 2)
        for i, objs in loaded.items():
            out.append(shot(f"tier_{i}", objs, d, res=(800, 600), focus=focus, margin=1.05))
    # the Hornet in T1 / T2 / T3 (stock + grip + compensator of one tier each)
    for t in (1, 2, 3):
        clear()
        b = Build("hornet", ["hornet_mag_30", f"stock_tube_t{t}", f"grip_t{t}", f"comp_9mm_t{t}", "optic_holo"])
        out.append(shot(f"tier_hornet_T{t}", b.meshes(), "right", res=(1200, 700)))
        out.append(shot(f"tier_hornet_T{t}_3q", b.meshes(), "three_quarter", res=(1200, 700)))
    return out


def render_parts():
    out = []
    groups = [("supp", ["supp_9mm", "supp_556", "supp_12g", "supp_338", "supp_57", "supp_50"], (0.6, -1, 0.3)),
              ("choke", ["choke_tight", "choke_wide"], (0.6, -1, 0.3)),
              ("optic", ["optic_4x", "optic_pistol_dot"], (0.85, 0.6, 0.35)),
              ("mags", ["hornet_mag_30", "hornet_mag_45", "bison_tube_6", "bison_tube_8", "heron_mag_10",
                        "heron_mag_20", "mastiff_mag_7", "mastiff_mag_9", "wren_mag_20", "wren_mag_30"], (1, 0, 0.05)),
              ("heron_stock", ["heron_stock_std", "heron_stock_cheek"], (1, 0, 0.05))]
    for g, ids, d in groups:
        for i in ids:
            clear()
            objs = [o for o in load(PART[i]) if o.type == "MESH"]
            out.append(shot(f"part_{i}", objs, d, res=(800, 600), margin=1.12))
    return out


def render_cross():
    out = []
    for name, gun, parts in (("cross_mako_T3", "mako", ["mako_mag_30", "stock_tube_t3", "grip_t3", "comp_556_t3",
                                                         "optic_holo"]),
                             ("cross_mako_supp", "mako", ["mako_mag_30", "stock_tube_t1", "grip_t1", "supp_556",
                                                           "optic_reddot"]),
                             ("cross_warden_supp", "warden", ["warden_mag_5", "warden_stock_standard", "supp_338",
                                                               "optic_sniper"])):
        clear()
        b = Build(gun, parts)
        out.append(shot(name, b.meshes(), "right", res=(1400, 700)))
    return out


def render_knife():
    out = []
    kd = P("knife_throw")
    for f, v, nm in (("knife_throw.glb", "right", "knife_held"), ("knife_throw_flight.glb", "three_quarter",
                                                                 "knife_flight"),
                     ("knife_throw_ground.glb", (0.4, -0.6, 0.9), "knife_ground")):
        clear()
        objs = [o for o in load(os.path.join(kd, f)) if o.type == "MESH"]
        out.append(shot(nm, objs, v, res=(1000, 600), margin=1.1))
    return out


# view-model framing (weapon_models.ron conventions; vertical FOV 68 = settings.ron viewmodel_fov)
HIP_RIFLE = ((0.16, -0.205, -0.32), 4.0, 2.0, -5.0)          # the Mako's row
HIP_PISTOL = ((0.12, -0.165, -0.36), 3.0, 1.0, -3.0)          # proposal for the sidearms
NO_OPTIC = {"rifle": (0.07, 0.16)}


def ads_eye(b, optic_pid):
    """Eye point in gun model space: the optic's ADS socket + eye relief behind it, or the bare rail rule."""
    if optic_pid:
        ads = [o for o in b.parts[optic_pid] if o.name.split(".")[0].endswith("_SOCKET_ADS")][0]
        relief = ads.get("eye_relief_m", 0.05)
        p = b.root.matrix_world.inverted() @ ads.matrix_world.translation
        return (p.x, p.y + relief, p.z)
    s = b.socket("Optic")
    p = b.root.matrix_world.inverted() @ s.matrix_world.translation
    if b.gun in ("mastiff", "wren"):
        rear = find(b.base, f"{b.prefix}_Sights")
        top = max((rear.matrix_world @ v.co).z for v in rear.data.vertices)
        return (0.0, p.y + 0.30, top + 0.0012)
    h, bh = NO_OPTIC["rifle"]
    return (0.0, p.y + bh, p.z + h)


def render_vm():
    out = []
    rows = [("mako", ["mako_mag_30", "mako_stock_standard"], "optic_holo", HIP_RIFLE),
            ("hornet", ["hornet_mag_30", "stock_tube_t1"], "optic_holo", HIP_RIFLE),
            ("bison", ["bison_tube_6", "stock_tube_t1"], "optic_reddot", HIP_RIFLE),
            ("heron", ["heron_mag_10", "heron_stock_std"], "optic_holo", HIP_RIFLE),
            ("mastiff", ["mastiff_mag_7"], "optic_pistol_dot", HIP_PISTOL),
            ("wren", ["wren_mag_20"], "optic_pistol_dot", HIP_PISTOL)]
    for g, parts, optic, hip in rows:
        clear()
        b = Build(g, parts)
        out.append(RR.viewmodel_shot([b.root], RR.view_matrix_hip(hip), os.path.join(RD, f"vm_{g}_hip.png"),
                                     samples=SAMPLES))
        out.append(RR.viewmodel_shot([b.root], RR.view_matrix_ads(ads_eye(b, None)),
                                     os.path.join(RD, f"vm_{g}_ads_bare.png"), samples=SAMPLES))
        b.add(optic)
        out.append(RR.viewmodel_shot([b.root], RR.view_matrix_ads(ads_eye(b, optic)),
                                     os.path.join(RD, f"vm_{g}_ads_{optic}.png"), samples=SAMPLES))
    # the knife's held and melee poses (knife_throw/poses.json)
    poses = json.load(open(P("knife_throw", "poses.json")))
    for k in ("held", "melee_start", "melee_end"):
        clear()
        new = load(P("knife_throw", "knife_throw.glb"))
        root = find(new, "KNIFE_Root")
        p = poses[k]
        out.append(RR.viewmodel_shot([root], RR.view_matrix_hip((tuple(p["pos"]), p["yaw"], p["pitch"], p["roll"])),
                                     os.path.join(RD, f"vm_knife_{k}.png"), samples=SAMPLES))
    return out


def sheet(name, cols, cw, paths, title):
    py = "python"
    subprocess.run([py, os.path.join(HERE, "grid.py"), os.path.join(SD, name), str(cols), str(cw)] + paths +
                   ["--title", title], check=True)


def main():
    bc.reset_scene()
    RR.studio(SAMPLES)
    os.makedirs(SD, exist_ok=True)
    if on("fit"):
        fit_checks()
    if on("guns"):
        p = render_guns(["hornet", "bison", "heron"], (1400, 760))
        sheet("round5_guns.png", 4, 700, p, "Round 5 guns: bare (T1 stock, standard mag) | kit A (T3 parts) | kit B "
              "(suppressed / alt optic)")
    if on("sidearms"):
        p = render_guns(["mastiff", "wren"], (1000, 760)) + render_knife()
        sheet("round5_sidearms.png", 4, 600, p, "Sidearms: HC-50 Mastiff, FP-57 Wren (bare | dot + suppressor + "
              "extended mag + light) and the throwing knife (held / in flight / on the ground)")
    if on("tiers"):
        p = render_tiers()
        sheet("round5_tiers.png", 3, 640, p, "Gear tiers: T1 stamped steel | T2 clean cerakote / bone polymer | "
              "T3 machined + violet accent")
    if on("parts"):
        p = render_parts()
        sheet("round5_parts.png", 6, 400, p, "Suppressors (9mm, 556, 12g, 338, 57, 50), chokes, 4x scope, pistol "
              "dot, magazines, Heron stocks")
    if on("cross"):
        p = render_cross()
        sheet("round5_crossfit.png", 3, 700, p, "Shared parts on the existing guns: Mako T3 kit, Mako suppressed, "
              "Warden + supp_338")
    if on("vm"):
        p = render_vm()
        sheet("round5_viewmodel.png", 3, 640, p, "View-model framing (vertical FOV 68): hip pose | aimed bare | "
              "aimed with an optic; knife held / melee")


if __name__ == "__main__":
    main()
