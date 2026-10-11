"""HX-9 "HORNET" - compact 9 mm SMG (design/systems/ROUND5_GUNS.md). Re-runnable build from an empty scene.

Run:
  "C:/Program Files/Blender Foundation/Blender 5.2/blender.exe" -b --factory-startup --python-exit-code 1 \
      -P build_hornet.py -- [--no-export] [--render]
Outputs (this folder): hornet.blend, hornet_base.glb/.fbx, hornet_base_lod1.glb, HORNET_mag_30/_45.glb/.fbx,
sockets.json, tri_counts.json, textures/ (baked detail maps); game copies in game/assets/models/weapons/hornet/.

Design (original): the "Vector-style" idea only - a short boxy bone upper with a low in-line bore and a full-length
top rail, a big raked graphite lower that drops in front of the trigger guard and holds a tall vertical magazine
well, a pistol grip behind it, a barrel that barely clears the nose, and a tube-stock adapter on the bore axis
(the shared stock_tube_t1/t2/t3). No real product's outline is traced.
Axes: muzzle -Y, Z up, origin = pistol-grip hand position, bore z 0.045. Shooter's RIGHT = -X (charging-handle knob,
ejection port), LEFT = +X (selector, bolt catch, panel).
"""
import json
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "round5"))
import r5lib as R  # noqa: E402
from r5lib import L, bc, bpy  # noqa: E402

PREFIX = "HORNET"
OUT = HERE
TEXOUT = os.path.join(OUT, "textures")
BZ = 0.045                    # bore height
UP_BOT, UP_TOP, UP_HW = 0.020, 0.080, 0.0225
STOCK_SOCKET = (0.0, 0.230, BZ)
MAG_Y, MAG_Z = -0.1160, 0.022  # mag top-front lip
MUZZLE_Y = -0.262
WELL_BOT = -0.064             # revision 2: a deeper raked lower (was -0.050)
CHIN_Z = 0.000                # the flat chin under the nose carries the under rail
CH_STROKE = 0.060
BOLT_TRAVEL = 0.030

bc.reset_scene()
COL = {k: bc.collection(k) for k in ("HORNET_Base", "HORNET_mag_30", "HORNET_mag_45")}
BASE = COL["HORNET_Base"]
M = R.Mats(PREFIX, TEXOUT)


def log(*a):
    print("[hornet]", *a, flush=True)


# ================================================================================================= base
def build_upper():
    side = [(-0.208, UP_BOT), (0.070, UP_BOT), (0.074, 0.024), (0.074, 0.068), (0.062, UP_TOP),
            (-0.214, UP_TOP), (-0.220, 0.074), (-0.220, 0.034)]
    up = R.two_view("HORNET_Upper", side, R.crect(UP_HW, -0.1, UP_TOP, c_top=0.0055, c_bot=0.003), M("bone"), BASE)
    cuts = []
    # nose vents: three raked slots per side above the side rail
    for yc in (-0.203, -0.189, -0.175):
        pts = [(yc - 0.0060, 0.0585), (yc - 0.0005, 0.0585), (yc + 0.0045, 0.0715), (yc - 0.0010, 0.0715)]
        cuts.append(R.P("_vent", pts, 0.0185, 0.04, M("dark")))
        cuts.append(R.P("_vent", pts, -0.04, -0.0185, M("dark")))
    # charging-handle slot (shooter's right, -X)
    slot = L.stadium_pts(0.074, 0.0085, segs=6, cx=-0.081, cy=0.0670)
    cuts.append(R.P("_chs", slot, -0.04, -0.0175, M("dark")))
    # ejection port (-X)
    port = L.round_poly([(-0.034, 0.030), (0.004, 0.030), (0.004, 0.058), (-0.034, 0.058)], 0.002, 2)
    cuts.append(R.P("_port", port, -0.04, -0.0040, M("dark")))
    # feed opening above the magazine well (the top round sits in it)
    cuts.append(L.box("_feed", -0.0127, 0.0127, -0.1168, -0.0792, UP_BOT - 0.01, 0.031, mat=M("dark")))
    # player-side (+X) recessed panel, same bone
    pan = [(-0.122, 0.035), (-0.050, 0.035), (-0.041, 0.044), (-0.041, 0.067), (-0.113, 0.067), (-0.122, 0.058)]
    cuts.append(R.P("_panel", pan, 0.0216, 0.04, M("bone")))
    # rear chamfer panel line on both sides
    for sx in (1, -1):
        g = [(0.040, 0.030), (0.0425, 0.030), (0.0565, 0.072), (0.054, 0.072)]
        cuts.append(R.P("_pl", g, 0.0219 if sx > 0 else -0.04, 0.04 if sx > 0 else -0.0219, M("dark")))
    L.boolean(up, cuts)
    R.finish(up, bevel=0.0016, segs=1, angle=30, smooth_angle=32)
    return up


def build_lower():
    """Revision 2: the Hornet's signature. A bone lower that starts as a flat chin under the nose (the under rail),
    rakes down and back in one long face to a deep, tall magazine well, then steps up to the trigger guard: a short,
    tall outline with its mass hanging forward and low. A teal inset runs along the raked face."""
    side = [(-0.220, 0.024), (0.074, 0.024), (0.074, 0.012), (0.040, -0.004), (-0.062, -0.004),
            (-0.066, WELL_BOT), (-0.128, WELL_BOT), (-0.174, CHIN_Z), (-0.214, CHIN_Z), (-0.220, CHIN_Z + 0.006)]
    lo = R.two_view("HORNET_Lower", side, R.crect(0.0205, -0.2, 0.2, c_bot=0.004), M("bone"), BASE)
    cuts = [L.box("_well", -0.0127, 0.0127, -0.1168, -0.0792, WELL_BOT - 0.02, 0.030, mat=M("dark"))]
    cuts.append(L.loft("_mouth", [(WELL_BOT - 0.0005, [(-0.0160, -0.1200), (0.0160, -0.1200), (0.0160, -0.0760),
                                                       (-0.0160, -0.0760)]),
                                  (WELL_BOT + 0.0065, [(-0.0127, -0.1168), (0.0127, -0.1168), (0.0127, -0.0792),
                                                       (-0.0127, -0.0792)])], "Z", mat=M("dark")))
    cuts.append(L.box("_tslot", -0.0045, 0.0045, -0.050, -0.026, -0.010, 0.014, mat=M("dark")))
    for sx in (1, -1):
        rng = (0.0193, 0.03) if sx > 0 else (-0.03, -0.0193)
        # teal inset along the raked face
        cuts.append(R.P("_inset", [(-0.166, -0.004), (-0.154, -0.004), (-0.126, -0.046), (-0.138, -0.046)],
                        *rng, M("teal")))
        # parting groove between the chin and the drop
        cuts.append(R.P("_pg", [(-0.214, 0.0105), (-0.150, 0.0105), (-0.150, 0.0125), (-0.214, 0.0125)], *rng,
                        M("dark")))
    L.boolean(lo, cuts)
    R.finish(lo, bevel=0.0015, segs=1, angle=30, smooth_angle=32)
    return lo


def build_guard():
    side = [(-0.067, -0.004), (-0.060, -0.004), (-0.060, -0.022), (-0.020, -0.022), (-0.014, -0.010),
            (-0.012, -0.004), (-0.006, -0.004), (-0.008, -0.020), (-0.016, -0.031), (-0.064, -0.031),
            (-0.067, -0.026)]
    g = R.P("HORNET_TriggerGuard", side, -0.0065, 0.0065, M("charcoal"), BASE)
    R.finish(g, bevel=0.0012, segs=1)
    return g


def build_grip():
    side = [(-0.022, 0.000), (-0.015, -0.030), (-0.018, -0.044), (-0.011, -0.058), (-0.004, -0.090),
            (-0.007, -0.101), (0.036, -0.106), (0.034, -0.095), (0.026, -0.050), (0.024, -0.012),
            (0.030, 0.000), (0.033, 0.010), (0.020, 0.012), (-0.010, 0.010)]
    g = R.two_view("HORNET_Grip", side, R.crect(0.0142, -0.2, 0.2), M("charcoal"), BASE)
    cuts = []
    pan = [(-0.010, -0.020), (0.014, -0.020), (0.016, -0.080), (-0.002, -0.084), (-0.008, -0.058)]
    pan = [(y + 0.006, z) for (y, z) in pan]
    cuts.append(R.P("_st", pan, 0.0134, 0.03, M("dark_stipple")))
    cuts.append(R.P("_st", pan, -0.03, -0.0134, M("dark_stipple")))
    L.boolean(g, cuts)
    R.finish(g, bevel=0.0035, segs=2, angle=28, smooth_angle=35)
    return g


def build_trigger():
    side = [(-0.0445, 0.006), (-0.0360, 0.006), (-0.0335, -0.006), (-0.0350, -0.017), (-0.0405, -0.021),
            (-0.0420, -0.013), (-0.0435, -0.004)]
    t = R.P("HORNET_Trigger", side, -0.0028, 0.0028, M("gunmetal"), BASE)
    R.finish(t, bevel=0.0006, segs=1)
    L.set_origin(t, (0.0, -0.040, 0.008))
    t["pull_deg"] = 12.0
    t["motion"] = "rotate about local X (glTF X) by pull_deg while FIRE is held"
    return t


def build_rails():
    top, tc = R.rail("HORNET_RailTop", -0.210, 0.058, (0, 0, UP_TOP), "+Z", M("charcoal"), BASE)
    und, uc = R.rail("HORNET_RailUnder", -0.218, -0.178, (0, 0, CHIN_Z), "-Z", M("charcoal"), BASE)
    sr, sc = R.rail("HORNET_RailSide_R", -0.199, -0.151, (-UP_HW, 0, BZ), "-X", M("charcoal"), BASE)
    sl, _ = R.rail("HORNET_RailSide_L", -0.199, -0.151, (UP_HW, 0, BZ), "+X", M("charcoal"), BASE)
    return [top, und, sr, sl], tc, uc, sc


def build_barrel():
    b = R.cyl_y("HORNET_Barrel", 0.0085, -0.253, -0.205, cz=BZ, segs=20, mat=M("gunmetal"), col=BASE)
    crown = R.lathe("_crown", [(0, 0), (0.0085, 0), (0.0103, 0.0012), (0.0103, 0.0088), (0.0090, 0.0100),
                               (0.0050, 0.0100), (0.0045, 0.0095), (0, 0.0095)], MUZZLE_Y + 0.0100, -1, cz=BZ,
                    steps=24, mat=M("gunmetal"))
    bush = R.lathe("_bush", [(0, 0), (0.0138, 0), (0.0138, 0.005), (0.0125, 0.007), (0, 0.007)], -0.219, -1,
                   cz=BZ, steps=24, mat=M("gunmetal"))
    b = R.union([b, crown, bush], "HORNET_Barrel")
    # muzzle bore
    L.boolean(b, R.cyl_y("_bore", 0.0045, MUZZLE_Y - 0.01, MUZZLE_Y + 0.012, cz=BZ, segs=16, mat=M("dark")))
    R.finish(b, bevel=0.0005, segs=1, angle=40, smooth_angle=40)
    return b


def build_rear():
    blk = R.two_view("HORNET_StockAdapter",
                     [(0.068, 0.014), (0.096, 0.014), (0.105, 0.024), (0.105, 0.068), (0.096, 0.078),
                      (0.068, 0.078)], R.crect(0.0215, 0.0, 0.1, c_top=0.006, c_bot=0.006), M("teal"), BASE)
    knuckle = R.cyl_z("_knuckle", 0.0068, 0.012, 0.080, cx=-0.0200, cy=0.086, segs=14, mat=M("charcoal"))
    blk = R.union([blk, knuckle], "HORNET_StockAdapter")
    L.boolean(blk, [L.box("_seam", -0.04, 0.04, 0.0855, 0.0870, 0.010, 0.09, mat=M("dark"))])
    R.finish(blk, bevel=0.0014, segs=1)
    tube = R.cyl_y("HORNET_Tube", R.TUBE_R, 0.103, STOCK_SOCKET[1] - 0.002, cz=BZ, segs=24, mat=M("charcoal"),
                   col=BASE)
    cap = R.lathe("_cap", [(0, 0), (R.TUBE_R - 0.0008, 0), (R.TUBE_R, 0.0008), (R.TUBE_R, 0.004), (0, 0.004)],
                  STOCK_SOCKET[1], 1, cz=BZ, steps=24, mat=M("charcoal"))
    L.move(cap, (0, -0.004, 0))
    nut = R.lathe("_nut", [(0, 0), (0.0195, 0), (0.0195, 0.006), (0, 0.006)], 0.104, 1, cz=BZ, steps=8,
                  mat=M("gunmetal"))
    tube = R.union([tube, cap], "HORNET_Tube")
    R.finish(tube, bevel=0.0005, segs=1, angle=40, smooth_angle=40)
    R.finish(nut, bevel=0.0008, segs=1)
    nut.name = "HORNET_TubeNut"
    return [blk, tube, nut]


def build_charging_handle():
    stem = L.box("_stem", -0.0245, -0.0170, -0.1160, -0.1060, 0.0632, 0.0708, mat=M("gunmetal"))
    knob = R.two_view("_knob", [(-0.1205, 0.0600), (-0.1015, 0.0600), (-0.0995, 0.0670), (-0.1015, 0.0740),
                                (-0.1205, 0.0740), (-0.1225, 0.0670)],
                      [(-0.0365, 0.0605), (-0.0225, 0.0605), (-0.0225, 0.0735), (-0.0365, 0.0735)],
                      M("teal"))
    ch = R.union([knob, stem], "HORNET_ChargingHandle")
    for yy in (-0.1170, -0.1120, -0.1070):
        L.boolean(ch, L.box("_gr", -0.040, -0.0350, yy - 0.0011, yy + 0.0011, 0.055, 0.080, mat=M("teal")))
    R.finish(ch, bevel=0.0008, segs=1)
    L.set_origin(ch, (-UP_HW, -0.111, 0.067))
    ch["stroke_m"] = CH_STROKE
    ch["motion"] = "translate +Y (glTF -Z) by stroke_m to charge; it locks back with the bolt on an empty mag"
    return ch


def build_bolt():
    b = L.box("HORNET_Bolt", -0.0135, -0.0030, -0.0330, 0.026, 0.0315, 0.0565, mat=M("gunmetal"))
    L.boolean(b, L.box("_ext", -0.020, -0.0118, -0.031, -0.024, 0.040, 0.047, mat=M("gunmetal")))
    R.finish(b, bevel=0.0006, segs=1)
    L.set_origin(b, (-0.0135, -0.010, 0.044))
    b["travel_m"] = BOLT_TRAVEL
    b["motion"] = "translate +Y (glTF -Z) by travel_m: held open on an empty magazine"
    return b


def build_smalls():
    out = []
    sel = R.P("HORNET_Selector", [(-0.010, 0.032), (0.004, 0.034), (0.004, 0.039), (-0.010, 0.037)], UP_HW - 0.001,
              UP_HW + 0.0022, M("charcoal"), BASE)
    hub = R.cyl_x("_hub", 0.0042, UP_HW - 0.001, UP_HW + 0.0026, cy=0.002, cz=0.0355, segs=12, mat=M("charcoal"))
    sel = R.union([sel, hub], "HORNET_Selector")
    R.finish(sel, bevel=0.0005, segs=1)
    L.set_origin(sel, (UP_HW, 0.002, 0.0355))
    out.append(sel)
    for sx in (1, -1):
        mr = R.cyl_x(f"HORNET_MagRelease_{'L' if sx > 0 else 'R'}", 0.0042, sx * 0.0195, sx * 0.0222, cy=-0.072,
                     cz=-0.012, segs=12, mat=M("gunmetal"), col=BASE)
        R.flat(mr)
        out.append(mr)
    bc_ = R.P("HORNET_BoltCatch", [(-0.064, 0.004), (-0.050, 0.004), (-0.050, 0.014), (-0.060, 0.016)],
              0.0200, 0.0225, M("gunmetal"), BASE)
    R.finish(bc_, bevel=0.0005, segs=1)
    out.append(bc_)
    pins = []
    for (yy, zz) in ((-0.030, 0.008), (0.050, 0.010), (-0.100, 0.012)):
        for sx in (1, -1):
            pins.append(R.cyl_x("_pin", 0.0024, sx * 0.0198, sx * 0.0212, cy=yy, cz=zz, segs=10,
                                mat=M("gunmetal")))
    pn = L.join(pins, "HORNET_Pins")
    R.flat(pn)
    out.append(pn)
    return out


# ================================================================================================= main
def main():
    os.makedirs(OUT, exist_ok=True)
    root = L.empty("HORNET_Root", (0, 0, 0), BASE, 0.05, "ARROWS")
    base = [build_upper(), build_lower(), build_guard(), build_grip(), build_trigger(), build_barrel()]
    log("body")
    rails, tc, uc, sc = build_rails()
    base += rails
    base += build_rear()
    base += [build_charging_handle(), build_bolt()]
    base += build_smalls()
    for o in base:
        R.to_col(o, BASE)
        R.parent(o, root)
    log("base built")
    sockets = {
        "HORNET_SOCKET_Optic": (0.0, R.nearest(tc, -0.050), UP_TOP + R.RAIL_H),
        "HORNET_SOCKET_Stock": STOCK_SOCKET,
        "HORNET_SOCKET_Mag": (0.0, MAG_Y, MAG_Z),
        "HORNET_SOCKET_Under": (0.0, R.nearest(uc, -0.198), CHIN_Z - R.RAIL_H),
        "HORNET_SOCKET_Side_R": (-(UP_HW + R.RAIL_H), sum(sc) / len(sc), BZ),
        "HORNET_SOCKET_Side_L": (UP_HW + R.RAIL_H, sum(sc) / len(sc), BZ),
        "HORNET_SOCKET_Muzzle": (0.0, MUZZLE_Y, BZ),
        "HORNET_SOCKET_LeftHand": (0.0, R.nearest(uc, -0.198), CHIN_Z - R.RAIL_H),
    }
    socks = []
    for nm, loc in sockets.items():
        e = R.empty(nm, loc, BASE)
        R.parent(e, root)
        socks.append(e)
    R.write_sockets(os.path.join(OUT, "sockets.json"), sockets)
    # magazines
    parts = {}
    for key, cap, length in (("mag_30", 30, 0.184), ("mag_45", 45, 0.250)):
        m = R.box_mag(PREFIX, key, M, COL[f"HORNET_{key}"], MAG_Y, MAG_Z, 0.0360, 0.0244, length, cap,
                      cart=(0.0048, 0.0295), body="charcoal", floor="teal", stagger=0.0042,
                      win_top=MAG_Z - WELL_BOT + 0.006, win_bot=0.016, rib_top=MAG_Z - WELL_BOT + 0.004)
        parts[key] = m
    log("mags")
    degen = R.finalize(M.reps)
    log("degenerate faces before -> after:", degen)
    base_m = R.meshes(base)
    stats = {"base": R.tri_count(base_m)}
    for k, m in parts.items():
        stats[k] = R.tri_count(R.descendants(m))
    stats["default_total"] = stats["base"] + stats["mag_30"]
    per = {o.name: R.tri_count([o]) for o in base_m}
    bad = R.mesh_report(base_m + [o for m in parts.values() for o in R.descendants(m)])
    log("TRIS", stats, "issues:", bad or "none")
    mn, mx = bc.world_bounds(base_m + R.descendants(parts["mag_30"]))
    log("BOUNDS", tuple(round(v, 4) for v in mn), tuple(round(v, 4) for v in mx))
    if R.FLAG.get("--render"):
        import r5render as RR
        RR.studio(24)
        objs = base_m + R.meshes(R.descendants(parts["mag_30"]))
        rd = os.path.join(OUT, "_work", "iter")
        for v in ("right", "left", "three_quarter", "fr_right"):
            RR.shoot(objs, os.path.join(rd, f"hornet_{v}.png"), v, res=(1100, 700))
    if R.FLAG.get("--no-export"):
        return
    allb = [root] + base + socks
    R.export_set(os.path.join(OUT, "hornet_base"), allb)
    R.copy_to_game(os.path.join(OUT, "hornet_base.glb"), "hornet")
    for key, m in parts.items():
        p = R.export_part(os.path.join(OUT, f"HORNET_{key}"), m)
        R.copy_to_game(p, "hornet")
    for cname in ("HORNET_mag_45",):
        bpy.context.view_layer.layer_collection.children[cname].hide_viewport = True
    R.save_blend(os.path.join(OUT, "hornet.blend"), TEXOUT)
    # LOD1 (after the LOD0 files and the .blend are written)
    kept = R.make_lod1(base, ratio=0.45, keep=("HORNET_Trigger", "HORNET_ChargingHandle", "HORNET_Bolt"))
    stats["base_lod1"] = R.tri_count(kept)
    R.export_set(os.path.join(OUT, "hornet_base_lod1"), [root] + kept + socks, fbx=False)
    R.copy_to_game(os.path.join(OUT, "hornet_base_lod1.glb"), "hornet")
    with open(os.path.join(OUT, "tri_counts.json"), "w") as f:
        json.dump({"groups": stats, "objects": per}, f, indent=2)
    log("TRIS final", stats)
    if bad:
        raise SystemExit(1)


main()
