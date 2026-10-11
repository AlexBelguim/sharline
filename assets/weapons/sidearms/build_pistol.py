"""Sidearms (design/systems/ROUND5_GUNS.md "Sidearms"): HC-50 MASTIFF hand cannon and FP-57 WREN light pistol.

Run once per gun:
  "C:/Program Files/Blender Foundation/Blender 5.2/blender.exe" -b --factory-startup --python-exit-code 1 \
      -P build_pistol.py -- --gun=mastiff|wren [--no-export] [--render]
Outputs in assets/weapons/hc50_mastiff/ or fp57_wren/: <gun>.blend, <gun>_base.glb/.fbx, <gun>_base_lod1.glb,
<PREFIX>_mag_*.glb/.fbx, sockets.json, tri_counts.json, textures/; game copies in game/assets/models/weapons/<gun>/.

Both are original designs (no real pistol traced):
  MASTIFF: a heavy slab-sided graphite slide with deep 45-degree top chamfers, a long side flute, an exposed spur
           hammer, a squared two-hand trigger guard, sand grip panels, a single-stack .50 magazine (7 / 9);
  WREN:    a slim bone polymer frame and a short graphite slide with two lightening windows over the barrel,
           striker fired, a double-stack 5.7 magazine (20 / 30, the 30 with a bone extension sleeve).
Axes: muzzle -Y, Z up, origin = the grip's hand position (web of the hand). Shooter's RIGHT = -X (ejection port).
Moving nodes: <P>_Slide (translate +Y by travel_m; it carries the Optic socket, so a pistol dot rides it),
<P>_Trigger, MASTIFF_Hammer (rotate about X by cock_deg). Side rails on the dust cover take the shared laser and
flashlight (_Side_R / _Side_L). The magazines are raked with the grip (their geometry, the socket stays unrotated).
"""
import json
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "round5"))
import r5lib as R  # noqa: E402
from r5lib import L, bc, bpy  # noqa: E402

GUN = R.FLAG.get("--gun", "mastiff")
SPEC = {
    "mastiff": dict(prefix="MASTIFF", folder="hc50_mastiff", game="mastiff", bz=0.034,
                    slide=(-0.200, 0.048, 0.016, 0.057), shw=0.0168, top_hw=0.0110, frame_hw=0.0150,
                    frame_front=-0.170, dust_bot=-0.017, barrel_r=0.0110, muzzle=-0.214, thread_r=0.0094,
                    bore_r=0.0066, travel=0.055, rake=14.0, grip_hw=0.0168, grip_bot=-0.112,
                    mag=dict(depth=0.0440, width=0.0190, cart=(0.0069, 0.0400), double=False, stagger=0.0,
                             mags=(("mag_7", 7, 0.130, 0.0), ("mag_9", 9, 0.158, 0.010))),
                    body="graphite", frame="graphite", grip="sand", grip_st="sand_stipple", floor="sand",
                    hammer=True, plate=(-0.012, 0.024), front_post=(-0.158, -0.153)),
    "wren": dict(prefix="WREN", folder="fp57_wren", game="wren", bz=0.026,
                 slide=(-0.172, 0.030, 0.012, 0.042), shw=0.0122, top_hw=0.0106, frame_hw=0.0118,
                 frame_front=-0.150, dust_bot=-0.012, barrel_r=0.0066, muzzle=-0.184, thread_r=0.0060,
                 bore_r=0.0030, travel=0.042, rake=16.0, grip_hw=0.0138, grip_bot=-0.112,
                 mag=dict(depth=0.0440, width=0.0215, cart=(0.0041, 0.0400), double=True, stagger=0.0036,
                          mags=(("mag_20", 20, 0.131, 0.0), ("mag_30", 30, 0.172, 0.004))),
                 body="graphite", frame="bone", grip="bone", grip_st="bone_stipple", floor="graphite",
                 hammer=False, plate=(-0.014, 0.019), front_post=(-0.157, -0.153)),
}[GUN]
PFX = SPEC["prefix"]
OUT = os.path.abspath(os.path.join(HERE, "..", SPEC["folder"]))
TEXOUT = os.path.join(OUT, "textures")
BZ = SPEC["bz"]
SY0, SY1, SZ0, SZ1 = SPEC["slide"]
MAG_Y, MAG_Z = -0.005, 0.003                     # magazine top-front lip (socket)
SIGHT_H = 0.0045                                 # iron sights' height above the slide top
bc.reset_scene()
os.makedirs(OUT, exist_ok=True)
MAGS = [m[0] for m in SPEC["mag"]["mags"]]
COL = {k: bc.collection(k) for k in [f"{PFX}_Base"] + [f"{PFX}_{m}" for m in MAGS]}
BASE = COL[f"{PFX}_Base"]
M = R.Mats(PFX, TEXOUT)


def log(*a):
    print(f"[{GUN}]", *a, flush=True)


def build_slide():
    shw, thw = SPEC["shw"], SPEC["top_hw"]
    front_ch = 0.012 if GUN == "mastiff" else 0.016
    side = [(SY0, SZ0), (SY1, SZ0), (SY1, SZ1 - 0.006), (SY1 - 0.006, SZ1), (SY0 + front_ch, SZ1),
            (SY0, SZ1 - (0.010 if GUN == "mastiff" else 0.006))]
    if GUN == "wren":   # forward-swept nose
        side = [(SY0 + 0.006, SZ0), (SY1, SZ0), (SY1, SZ1 - 0.005), (SY1 - 0.005, SZ1), (SY0 + front_ch, SZ1),
                (SY0, SZ1 - 0.010), (SY0, SZ0 + 0.006)]
    chamfer = 0.0105 if GUN == "mastiff" else 0.0030
    sec = R.sym([(thw, SZ1 + 0.02), (thw, SZ1), (shw, SZ1 - chamfer), (shw, SZ0 - 0.01)])
    s = R.two_view(f"{PFX}_Slide", side, sec, M(SPEC["body"]), BASE)
    cuts = []
    # rear serrations (both sides), angled
    n = 6 if GUN == "mastiff" else 7
    for k in range(n):
        yc = SY1 - 0.008 - k * 0.0055
        g = [(yc - 0.0011, SZ0 + 0.004), (yc + 0.0011, SZ0 + 0.004), (yc + 0.0031, SZ1 - 0.004),
             (yc + 0.0009, SZ1 - 0.004)]
        cuts.append(R.P("_ser", g, shw - 0.0012, 0.04, M("dark")))
        cuts.append(R.P("_ser", g, -0.04, -(shw - 0.0012), M("dark")))
    # ejection port (top right, -X)
    py0, py1 = (-0.078, -0.022) if GUN == "mastiff" else (-0.062, -0.022)
    cuts.append(L.box("_port", -0.04, -0.0012, py0, py1, BZ + 0.004, SZ1 + 0.02, mat=M("dark")))
    # optic plate recess (rear top)
    cuts.append(L.box("_plate", -thw, thw, SPEC["plate"][0], SPEC["plate"][1], SZ1 - 0.0015, SZ1 + 0.02,
                      mat=M(SPEC["body"])))
    # bore channel at the front
    cuts.append(R.cyl_y("_bch", SPEC["barrel_r"] + 0.0012, SY0 - 0.01, SY0 + 0.03, cz=BZ, segs=20, mat=M("dark")))
    if GUN == "mastiff":
        for sx in (1, -1):     # long side flute
            fl = L.stadium_pts(0.110, 0.0070, segs=6, cx=-0.130, cy=SZ0 + 0.011)
            cuts.append(R.P("_flute", fl, min(sx * (shw - 0.0012), sx * 0.04), max(sx * (shw - 0.0012), sx * 0.04),
                            M("dark")))
        for yc in (-0.184, -0.166):   # two top vent ports at the nose
            w = L.round_poly([(-0.0055, yc - 0.0055), (0.0055, yc - 0.0055), (0.0055, yc + 0.0055),
                              (-0.0055, yc + 0.0055)], 0.002, 2)
            cuts.append(R.T("_vent", w, BZ + 0.006, SZ1 + 0.02, M("dark")))
    else:
        for yc in (-0.142, -0.112):   # two lightening windows over the barrel
            w = L.round_poly([(-0.0065, yc - 0.010), (0.0065, yc - 0.010), (0.0065, yc + 0.010),
                              (-0.0065, yc + 0.010)], 0.002, 2)
            cuts.append(R.T("_lw", w, BZ + 0.004, SZ1 + 0.02, M("dark")))
    L.boolean(s, cuts)
    R.finish(s, bevel=0.0010, segs=1, angle=30, smooth_angle=32)
    # iron sights (a notch at the rear, a post at the front), lower than any optic window; they ride the slide
    rear = L.box("_rs", -0.0068, 0.0068, SY1 - 0.0085, SY1 - 0.0020, SZ1 - 0.001, SZ1 + SIGHT_H, mat=M("dark"))
    L.boolean(rear, L.box("_notch", -0.0017, 0.0017, SY1 - 0.01, SY1, SZ1 + SIGHT_H - 0.0024, SZ1 + 0.01,
                          mat=M("dark")))
    fp0, fp1 = SPEC["front_post"]
    post = L.box("_fs", -0.0016, 0.0016, fp0, fp1, SZ1 - 0.001, SZ1 + SIGHT_H, mat=M("dark"))
    sights = L.join([rear, post], f"{PFX}_Sights")
    R.finish(sights, bevel=0.0004, segs=1, angle=35)
    L.set_origin(s, (0.0, 0.0, BZ))
    R.parent(sights, s)
    s["travel_m"] = SPEC["travel"]
    s["motion"] = ("translate +Y (glTF -Z) by travel_m on each shot and back; held back on an empty magazine. "
                   "Carries the Optic socket.")
    return s


def build_barrel():
    br = SPEC["barrel_r"]
    b = R.cyl_y(f"{PFX}_Barrel", br, SY0 + 0.001, -0.020, cz=BZ, segs=20, mat=M("gunmetal"), col=BASE)
    thr = R.lathe("_thr", [(0, 0), (SPEC["thread_r"], 0), (SPEC["thread_r"], abs(SPEC["muzzle"] - SY0) - 0.0006),
                           (SPEC["thread_r"] - 0.0006, abs(SPEC["muzzle"] - SY0)), (0, abs(SPEC["muzzle"] - SY0))],
                  SY0 + 0.001, -1, cz=BZ, steps=20, mat=M("gunmetal"))
    py0 = -0.078 if GUN == "mastiff" else -0.062
    hood = L.box("_hood", -(br + 0.0010), br + 0.0010, py0 - 0.004, -0.020, BZ - br, BZ + br + 0.0030,
                 mat=M("gunmetal"))
    b = R.union([b, thr, hood], f"{PFX}_Barrel")
    L.boolean(b, R.cyl_y("_bore", SPEC["bore_r"], SPEC["muzzle"] - 0.01, SPEC["muzzle"] + 0.03, cz=BZ, segs=16,
                         mat=M("dark")))
    R.finish(b, bevel=0.0005, segs=1, angle=40, smooth_angle=40)
    return b


def build_frame():
    fhw, ff, db = SPEC["frame_hw"], SPEC["frame_front"], SPEC["dust_bot"]
    side = [(ff, SZ0 + 0.001), (SY1 + 0.002, SZ0 + 0.001), (SY1 + 0.008, SZ0 - 0.004), (SY1, -0.002),
            (-0.058, -0.002), (-0.064, db), (ff + 0.004, db), (ff, db + 0.004)]
    f = R.two_view(f"{PFX}_Frame", side, R.crect(fhw, -0.2, 0.2, c_bot=0.0025), M(SPEC["frame"]), BASE)
    cuts = [L.box("_tslot", -0.0040, 0.0040, -0.050, -0.026, -0.010, SZ0 + 0.002, mat=M("dark"))]
    md, mw = SPEC["mag"]["depth"], SPEC["mag"]["width"]
    fw = L.box("_fwell", -(mw / 2 + 0.0006), mw / 2 + 0.0006, MAG_Y - 0.0006, MAG_Y + md + 0.0006, -0.03,
               MAG_Z + 0.013, mat=M("dark"))
    L.rotate(fw, "X", SPEC["rake"], pivot=(0, MAG_Y, MAG_Z))
    cuts.append(fw)
    L.boolean(f, cuts)
    R.finish(f, bevel=0.0012, segs=1, angle=30, smooth_angle=32)
    rz = (db + SZ0) / 2
    sr, sc = R.rail(f"{PFX}_RailSide_R", ff + 0.006, ff + 0.040, (-fhw, 0, rz), "-X", M(SPEC["frame"]), BASE)
    sl, _ = R.rail(f"{PFX}_RailSide_L", ff + 0.006, ff + 0.040, (fhw, 0, rz), "+X", M(SPEC["frame"]), BASE)
    return [f, sr, sl], sc, rz


def build_guard():
    side = [(-0.068, -0.002), (-0.060, -0.002), (-0.060, -0.022), (-0.022, -0.022), (-0.016, -0.010),
            (-0.014, -0.002), (-0.006, -0.002), (-0.008, -0.020), (-0.017, -0.032), (-0.064, -0.032),
            (-0.070, -0.026), (-0.070, -0.012)]
    if GUN == "mastiff":   # squared two-hand guard with a finger hook
        side = [(-0.074, -0.002), (-0.064, -0.002), (-0.064, -0.023), (-0.022, -0.023), (-0.016, -0.010),
                (-0.014, -0.002), (-0.006, -0.002), (-0.008, -0.022), (-0.017, -0.034), (-0.068, -0.034),
                (-0.072, -0.040), (-0.077, -0.036), (-0.076, -0.012)]
    g = R.P(f"{PFX}_TriggerGuard", side, -0.0065, 0.0065, M(SPEC["frame"]), BASE)
    R.finish(g, bevel=0.0012, segs=1)
    return g


def build_grip():
    rk = math.tan(math.radians(SPEC["rake"]))
    gb = SPEC["grip_bot"]
    d = -gb
    # front strap parallel to the rake (a finger swell bump), back strap 5 mm behind the magazine well
    side = [(-0.011, 0.000), (-0.011 + 0.30 * d * rk, -0.30 * d), (-0.014 + 0.45 * d * rk, -0.45 * d),
            (-0.010 + 0.60 * d * rk, -0.60 * d), (-0.011 + d * rk, gb + 0.004), (-0.009 + d * rk, gb),
            (0.050 + d * rk, gb + 0.059 * rk), (0.047 + d * rk, gb + 0.059 * rk + 0.008), (0.045, -0.006),
            (0.048, 0.004),
            (0.056, 0.011), (0.046, 0.016), (0.000, 0.012)]
    g = R.two_view(f"{PFX}_Grip", side, R.crect(SPEC["grip_hw"], -0.3, 0.3), M(SPEC["grip"]), BASE)
    # magazine well along the rake (bottom open)
    md = SPEC["mag"]["depth"]
    mw = SPEC["mag"]["width"]
    well = L.box("_well", -(mw / 2 + 0.0006), mw / 2 + 0.0006, MAG_Y - 0.0006, MAG_Y + md + 0.0006, gb - 0.05,
                 MAG_Z + 0.004, mat=M("dark"))
    L.rotate(well, "X", SPEC["rake"], pivot=(0, MAG_Y, MAG_Z))
    cuts = [well]
    pan = [(0.004, -0.018), (0.028, -0.018), (0.028 + 0.06 * rk + 0.004, -0.082), (0.004 + 0.07 * rk, -0.086)]
    cuts.append(R.P("_st", pan, SPEC["grip_hw"] - 0.0008, 0.04, M(SPEC["grip_st"])))
    cuts.append(R.P("_st", pan, -0.04, -(SPEC["grip_hw"] - 0.0008), M(SPEC["grip_st"])))
    L.boolean(g, cuts)
    R.finish(g, bevel=0.0030, segs=2, angle=28, smooth_angle=35)
    return g


def build_trigger():
    side = [(-0.0440, 0.004), (-0.0360, 0.004), (-0.0340, -0.007), (-0.0355, -0.018), (-0.0405, -0.021),
            (-0.0420, -0.012), (-0.0432, -0.004)]
    if GUN == "wren":    # flat-faced
        side = [(-0.0420, 0.004), (-0.0360, 0.004), (-0.0350, -0.019), (-0.0410, -0.020), (-0.0420, -0.010)]
    t = R.P(f"{PFX}_Trigger", side, -0.0028, 0.0028, M("gunmetal"), BASE)
    R.finish(t, bevel=0.0005, segs=1)
    L.set_origin(t, (0.0, -0.038, 0.006))
    t["pull_deg"] = 12.0 if GUN == "mastiff" else 8.0
    t["motion"] = "rotate about local X (glTF X) by pull_deg while FIRE is held"
    return t


def build_hammer():
    side = [(0.046, 0.014), (0.054, 0.014), (0.056, 0.030), (0.066, 0.044), (0.064, 0.050), (0.054, 0.046),
            (0.048, 0.034)]
    h = R.P(f"{PFX}_Hammer", side, -0.0042, 0.0042, M("gunmetal"), BASE)
    for k in range(3):
        L.boolean(h, L.box("_hg", -0.01, 0.01, 0.058 + k * 0.0025, 0.0592 + k * 0.0025, 0.040, 0.052,
                           mat=M("gunmetal")))
    R.finish(h, bevel=0.0005, segs=1)
    L.set_origin(h, (0.0, 0.050, 0.016))
    h["cock_deg"] = 55.0
    h["motion"] = ("rotate about local X (glTF X): back (toward +Y / the shooter) by cock_deg to cock, snaps forward "
                   "on the shot")
    return h


def build_smalls():
    out = []
    ss = R.P(f"{PFX}_SlideStop", [(-0.050, SZ0 - 0.004), (-0.020, SZ0 - 0.004), (-0.018, SZ0 + 0.002),
                                  (-0.044, SZ0 + 0.003)], SPEC["frame_hw"] - 0.001, SPEC["frame_hw"] + 0.0022,
             M("gunmetal"), BASE)
    R.finish(ss, bevel=0.0005, segs=1)
    out.append(ss)
    mr = R.cyl_x(f"{PFX}_MagRelease", 0.0040, SPEC["grip_hw"] - 0.002, SPEC["grip_hw"] + 0.0016, cy=-0.004,
                 cz=-0.012, segs=12, mat=M("gunmetal"), col=BASE)
    R.flat(mr)
    out.append(mr)
    pins = []
    for (yy, zz) in ((-0.030, 0.006), (0.030, 0.008)):
        for sx in (1, -1):
            pins.append(R.cyl_x("_pin", 0.0020, sx * (SPEC["frame_hw"] - 0.001), sx * (SPEC["frame_hw"] + 0.0006),
                                cy=yy, cz=zz, segs=10, mat=M("gunmetal")))
    pn = L.join(pins, f"{PFX}_Pins")
    R.flat(pn)
    out.append(pn)
    return out


def main():
    root = L.empty(f"{PFX}_Root", (0, 0, 0), BASE, 0.04, "ARROWS")
    slide = build_slide()
    frame_objs, sc, rz = build_frame()
    base = [slide, build_barrel(), build_guard(), build_grip(), build_trigger()] + frame_objs
    base += [c for c in slide.children]
    if SPEC["hammer"]:
        base.append(build_hammer())
    base += build_smalls()
    for o in base:
        R.to_col(o, BASE)
        if o.parent is None:
            R.parent(o, root)
    sockets = {
        f"{PFX}_SOCKET_Optic": (0.0, (SPEC["plate"][0] + SPEC["plate"][1]) / 2, SZ1 - 0.0015),
        f"{PFX}_SOCKET_Mag": (0.0, MAG_Y, MAG_Z),
        f"{PFX}_SOCKET_Side_R": (-(SPEC["frame_hw"] + R.RAIL_H), sum(sc) / len(sc), rz),
        f"{PFX}_SOCKET_Side_L": (SPEC["frame_hw"] + R.RAIL_H, sum(sc) / len(sc), rz),
        f"{PFX}_SOCKET_Muzzle": (0.0, SPEC["muzzle"], BZ),
        f"{PFX}_SOCKET_LeftHand": (SPEC["grip_hw"] + 0.004, 0.004, -0.050),
    }
    socks = []
    for nm, loc in sockets.items():
        e = R.empty(nm, loc, BASE)
        R.parent(e, slide if nm.endswith("_Optic") else root)
        socks.append(e)
    R.write_sockets(os.path.join(OUT, "sockets.json"), sockets)
    mg = SPEC["mag"]
    parts = {}
    for key, cap, length, bump in mg["mags"]:
        win_top = 0.030
        parts[key] = R.box_mag(PFX, key, M, COL[f"{PFX}_{key}"], MAG_Y, MAG_Z, mg["depth"], mg["width"], length, cap,
                               cart=mg["cart"], body="graphite", floor=SPEC["floor"], stagger=mg["stagger"],
                               win_top=win_top, win_bot=0.020, double=mg["double"], rib_top=length + 0.01,
                               rake=SPEC["rake"], floor_bump=bump, ribs=False)
    if GUN == "wren":   # bone sleeve on the extended magazine (fills the gap under the grip)
        m = parts["mag_30"]
        # built along the unraked magazine axis (from the grip's base to the floorplate), then raked with it
        sl = R.two_view("WREN_mag_30_Sleeve", [(MAG_Y - 0.004, MAG_Z - 0.1215), (MAG_Y + mg["depth"] + 0.004,
                                                                                  MAG_Z - 0.1215),
                                               (MAG_Y + mg["depth"] + 0.004, MAG_Z - 0.158),
                                               (MAG_Y - 0.004, MAG_Z - 0.158)],
                        R.crect(SPEC["grip_hw"] - 0.0005, -0.3, 0.3, c_bot=0.003), M("bone"), COL["WREN_mag_30"])
        L.rotate(sl, "X", SPEC["rake"], pivot=(0, MAG_Y, MAG_Z))
        R.finish(sl, bevel=0.0020, segs=2)
        R.parent(sl, m)
    degen = R.finalize(M.reps)
    log("degenerate faces before -> after:", degen)
    base_m = R.meshes(base)
    stats = {"base": R.tri_count(base_m)}
    for k, m in parts.items():
        stats[k] = R.tri_count(R.descendants(m))
    stats["default_total"] = stats["base"] + stats[MAGS[0]]
    per = {o.name: R.tri_count([o]) for o in base_m}
    bad = R.mesh_report(base_m + [o for m in parts.values() for o in R.descendants(m)])
    log("TRIS", stats, "issues:", bad or "none")
    mn, mx = bc.world_bounds(base_m + R.descendants(parts[MAGS[0]]))
    log("BOUNDS", tuple(round(v, 4) for v in mn), tuple(round(v, 4) for v in mx))
    if R.FLAG.get("--render"):
        import r5render as RR
        RR.studio(24)
        rd = os.path.join(OUT, "_work", "iter")
        objs = base_m + R.meshes(R.descendants(parts[MAGS[0]]))
        for v in ("right", "left", "three_quarter", "fr_right"):
            RR.shoot(objs, os.path.join(rd, f"{GUN}_{v}.png"), v, res=(900, 700))
        objs = base_m + R.meshes(R.descendants(parts[MAGS[1]]))
        RR.shoot(objs, os.path.join(rd, f"{GUN}_ext_right.png"), "right", res=(900, 700))
    if R.FLAG.get("--no-export"):
        return
    allb = [root] + base + socks
    R.export_set(os.path.join(OUT, f"{GUN}_base"), allb)
    R.copy_to_game(os.path.join(OUT, f"{GUN}_base.glb"), SPEC["game"])
    for key, m in parts.items():
        R.copy_to_game(R.export_part(os.path.join(OUT, f"{PFX}_{key}"), m), SPEC["game"])
    bpy.context.view_layer.layer_collection.children[f"{PFX}_{MAGS[1]}"].hide_viewport = True
    R.save_blend(os.path.join(OUT, f"{GUN}.blend"), TEXOUT)
    keep = (f"{PFX}_Trigger", f"{PFX}_Slide", f"{PFX}_Hammer")
    kept = R.make_lod1(base, ratio=0.5, keep=keep)
    stats["base_lod1"] = R.tri_count(kept)
    R.export_set(os.path.join(OUT, f"{GUN}_base_lod1"), [root] + kept + socks, fbx=False)
    R.copy_to_game(os.path.join(OUT, f"{GUN}_base_lod1.glb"), SPEC["game"])
    with open(os.path.join(OUT, "tri_counts.json"), "w") as f:
        json.dump({"groups": stats, "objects": per}, f, indent=2)
    log("TRIS final", stats)
    if bad:
        raise SystemExit(1)


main()
