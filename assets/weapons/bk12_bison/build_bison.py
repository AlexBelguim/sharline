"""BK-12 "BISON" - 12 gauge pump shotgun (design/systems/ROUND5_GUNS.md). Re-runnable build from an empty scene.

Run:
  "C:/Program Files/Blender Foundation/Blender 5.2/blender.exe" -b --factory-startup --python-exit-code 1 \
      -P build_bison.py -- [--no-export] [--render]
Outputs (this folder): bison.blend, bison_base.glb/.fbx, bison_base_lod1.glb, BISON_tube_6/_8.glb/.fbx (the
magazine tubes), sockets.json, tri_counts.json, textures/; game copies in game/assets/models/weapons/bison/.

Design (original): a tall graphite receiver with a full top rail, a perforated heat shield over the barrel, a sand
pump that rides the magazine tube on two action bars, a barrel band near the muzzle that carries the side rails, a
loading port with a hinged gate under the receiver, and a tube-stock adapter on the bore axis (shared tube stocks).
The magazine is the tube itself (the swappable Mag part): its origin is the receiver face on the tube axis and it
carries one node per shell with min_rounds, seen through a slot window between the pump and the barrel band.
Axes: muzzle -Y, Z up, origin = pistol-grip hand position, bore z 0.055, tube axis z 0.015.
Shooter's RIGHT = -X (ejection port), LEFT = +X (action release).
Pump: BISON_Pump slides +Y by stroke_m; the Under and LeftHand sockets are its CHILDREN, so a grip rides it.
"""
import json
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "round5"))
import r5lib as R  # noqa: E402
from r5lib import L, bc, bpy  # noqa: E402

PREFIX = "BISON"
OUT = HERE
TEXOUT = os.path.join(OUT, "textures")
BZ = 0.055                     # bore
TZ = 0.015                     # magazine tube axis
TUBE_RO, TUBE_RI = 0.0135, 0.0118
RCV_FRONT, RCV_TOP, RCV_HW = -0.175, 0.088, 0.0195
STOCK_SOCKET = (0.0, 0.215, BZ)
MAG_SOCKET = (0.0, RCV_FRONT, TZ)
MUZZLE_Y = -0.620
PUMP = (-0.428, -0.268)        # pump at rest
PUMP_STROKE = 0.085
SHELL_PITCH, SHELL_R, SHELL_L = 0.062, 0.0106, 0.060
SHELL0 = RCV_FRONT - 0.005     # rear face of shell 0
BAND = (-0.612, -0.584)        # barrel band (side rails)
GATE_OPEN = 32.0

bc.reset_scene()
COL = {k: bc.collection(k) for k in ("BISON_Base", "BISON_tube_6", "BISON_tube_8")}
BASE = COL["BISON_Base"]
M = R.Mats(PREFIX, TEXOUT)


def log(*a):
    print("[bison]", *a, flush=True)


# ================================================================================================= base
def build_receiver():
    side = [(RCV_FRONT, -0.006), (RCV_FRONT, 0.082), (RCV_FRONT + 0.006, RCV_TOP), (0.036, RCV_TOP),
            (0.060, 0.078), (0.060, 0.032), (0.046, 0.006), (0.030, 0.0), (-0.060, 0.0), (-0.066, -0.006)]
    # section: a narrow rail spine on top, full-width flanks, a 1.7 mm belt step at the loading-port level
    sec = R.sym([(0.0112, RCV_TOP + 0.01), (0.0112, RCV_TOP), (RCV_HW, RCV_TOP - 0.0085), (RCV_HW, 0.034),
                 (RCV_HW - 0.0017, 0.0315), (RCV_HW - 0.0017, 0.002), (RCV_HW - 0.0045, -0.010)])
    rc = R.two_view("BISON_Receiver", side, sec, M("graphite"), BASE)
    cuts = []
    # ejection port (-X), deep so the bolt reads inside
    port = L.round_poly([(-0.126, 0.049), (-0.054, 0.049), (-0.054, 0.077), (-0.126, 0.077)], 0.003, 2)
    cuts.append(R.P("_port", port, -0.04, -0.004, M("dark")))
    # loading port underneath
    cuts.append(L.box("_load", -0.0125, 0.0125, -0.150, -0.068, -0.03, 0.030, mat=M("dark")))
    # trigger slot
    cuts.append(L.box("_tslot", -0.0045, 0.0045, -0.052, -0.028, -0.01, 0.012, mat=M("dark")))
    # +X (player side) recessed flank panel above the belt
    pan = [(-0.160, 0.040), (-0.030, 0.040), (-0.018, 0.052), (-0.018, 0.070), (-0.148, 0.070), (-0.160, 0.058)]
    cuts.append(R.P("_pan", pan, RCV_HW - 0.0009, 0.04, M("graphite")))
    # rear sweep line
    for sx in (1, -1):
        g = [(0.024, 0.008), (0.027, 0.008), (0.045, 0.082), (0.042, 0.082)]
        cuts.append(R.P("_pl", g, RCV_HW - 0.0007 if sx > 0 else -0.04, 0.04 if sx > 0 else -(RCV_HW - 0.0007),
                        M("dark")))
    L.boolean(rc, cuts)
    R.finish(rc, bevel=0.0016, segs=1, angle=30, smooth_angle=32)
    return rc


def build_guard():
    side = [(-0.070, 0.000), (-0.062, 0.000), (-0.062, -0.022), (-0.022, -0.022), (-0.016, -0.010),
            (-0.014, 0.000), (-0.006, 0.000), (-0.008, -0.020), (-0.017, -0.032), (-0.066, -0.032),
            (-0.070, -0.026)]
    g = R.P("BISON_TriggerGuard", side, -0.0068, 0.0068, M("graphite"), BASE)
    sb = R.cyl_x("_safety", 0.0032, -0.0095, 0.0095, cy=-0.056, cz=-0.006, segs=10, mat=M("gunmetal"))
    g = R.union([g, sb], "BISON_TriggerGuard")
    R.finish(g, bevel=0.0012, segs=1)
    return g


def build_grip():
    side = [(-0.024, 0.000), (-0.017, -0.030), (-0.020, -0.046), (-0.012, -0.060), (-0.004, -0.094),
            (-0.008, -0.106), (0.038, -0.112), (0.036, -0.100), (0.028, -0.052), (0.026, -0.012),
            (0.034, 0.002), (0.040, 0.010), (0.022, 0.012), (-0.012, 0.010)]
    g = R.two_view("BISON_Grip", side, R.crect(0.0150, -0.2, 0.2), M("sand"), BASE)
    pan = [(-0.004, -0.020), (0.020, -0.020), (0.022, -0.084), (0.004, -0.090), (-0.002, -0.060)]
    L.boolean(g, [R.P("_st", pan, 0.0142, 0.03, M("sand_stipple")), R.P("_st", pan, -0.03, -0.0142,
                                                                          M("sand_stipple"))])
    R.finish(g, bevel=0.0036, segs=2, angle=28, smooth_angle=35)
    return g


def build_trigger():
    side = [(-0.0465, 0.006), (-0.0380, 0.006), (-0.0355, -0.006), (-0.0370, -0.018), (-0.0425, -0.022),
            (-0.0440, -0.013), (-0.0455, -0.004)]
    t = R.P("BISON_Trigger", side, -0.003, 0.003, M("gunmetal"), BASE)
    R.finish(t, bevel=0.0006, segs=1)
    L.set_origin(t, (0.0, -0.042, 0.008))
    t["pull_deg"] = 12.0
    t["motion"] = "rotate about local X (glTF X) by pull_deg while FIRE is held"
    return t


def build_barrel():
    b = R.cyl_y("BISON_Barrel", 0.0115, -0.612, RCV_FRONT + 0.004, cz=BZ, segs=24, mat=M("gunmetal"), col=BASE)
    collar = R.lathe("_collar", [(0, 0), (0.0122, 0), (0.0130, 0.0008), (0.0130, 0.0072), (0.0122, 0.0080),
                                 (0, 0.0080)], MUZZLE_Y + 0.008, -1, cz=BZ, steps=24, mat=M("gunmetal"))
    b = R.union([b, collar], "BISON_Barrel")
    L.boolean(b, R.cyl_y("_bore", 0.0092, MUZZLE_Y - 0.01, MUZZLE_Y + 0.03, cz=BZ, segs=24, mat=M("dark")))
    R.finish(b, bevel=0.0005, segs=1, angle=40, smooth_angle=40)
    # perforated heat shield over the top of the barrel
    n = 14
    a0, a1 = math.radians(-20), math.radians(200)
    outer = [(0.0170 * math.cos(a0 + (a1 - a0) * k / n), BZ + 0.0170 * math.sin(a0 + (a1 - a0) * k / n))
             for k in range(n + 1)]
    inner = [(0.0128 * math.cos(a1 - (a1 - a0) * k / n), BZ + 0.0128 * math.sin(a1 - (a1 - a0) * k / n))
             for k in range(n + 1)]
    hs = R.S("BISON_HeatShield", outer + inner, -0.335, RCV_FRONT - 0.002, M("graphite"), BASE)
    holes = []
    for k in range(5):
        yc = -0.310 + k * 0.0265
        sl = [(x, y) for (y, x) in L.stadium_pts(0.016, 0.0065, segs=6, cx=yc, cy=0.0)]
        for ang in (40, 90, 140):
            c = R.T("_hole", sl, BZ + 0.010, BZ + 0.025, M("dark"))
            L.rotate(c, "Y", 90 - ang, pivot=(0, 0, BZ))      # radial slot at `ang` round the bore
            holes.append(c)
    L.boolean(hs, holes)
    R.finish(hs, bevel=0.0006, segs=1, angle=35)
    # barrel band with side rails
    band_sec = L.round_poly([(-0.0172, TZ - 0.0150), (0.0172, TZ - 0.0150), (0.0172, BZ + 0.0060),
                             (0.0120, BZ + 0.0150), (-0.0120, BZ + 0.0150), (-0.0172, BZ + 0.0060)], 0.004, 2)
    band = R.S("BISON_Band", band_sec, BAND[0], BAND[1], M("graphite"), BASE)
    R.finish(band, bevel=0.0012, segs=1)
    rz = (BZ + TZ) / 2
    sr, sc = R.rail("BISON_RailSide_R", BAND[0] + 0.002, BAND[1] - 0.002, (-0.0172, 0, rz), "-X", M("graphite"),
                    BASE)
    sl_, _ = R.rail("BISON_RailSide_L", BAND[0] + 0.002, BAND[1] - 0.002, (0.0172, 0, rz), "+X", M("graphite"),
                    BASE)
    return [b, hs, band, sr, sl_], sc, rz


def build_rails():
    top, tc = R.rail("BISON_RailTop", -0.166, 0.032, (0, 0, RCV_TOP), "+Z", M("graphite"), BASE)
    return top, tc


def build_rear():
    blk = R.two_view("BISON_StockAdapter",
                     [(0.056, 0.032), (0.076, 0.032), (0.084, 0.040), (0.084, 0.070), (0.076, 0.078),
                      (0.056, 0.078)], R.crect(0.0195, 0.0, 0.2, c_top=0.005, c_bot=0.005), M("graphite"), BASE)
    R.finish(blk, bevel=0.0014, segs=1)
    tube = R.cyl_y("BISON_Tube", R.TUBE_R, 0.083, STOCK_SOCKET[1] - 0.004, cz=BZ, segs=24, mat=M("graphite"),
                   col=BASE)
    cap = R.lathe("_cap", [(0, 0), (R.TUBE_R - 0.0008, 0), (R.TUBE_R, 0.0008), (R.TUBE_R, 0.004), (0, 0.004)],
                  STOCK_SOCKET[1] - 0.004, 1, cz=BZ, steps=24, mat=M("graphite"))
    tube = R.union([tube, cap], "BISON_Tube")
    R.finish(tube, bevel=0.0005, segs=1, angle=40, smooth_angle=40)
    nut = R.lathe("BISON_TubeNut", [(0, 0), (0.0195, 0), (0.0195, 0.007), (0, 0.007)], 0.084, 1, cz=BZ, steps=8,
                  mat=M("gunmetal"), col=BASE)
    R.finish(nut, bevel=0.0008, segs=1)
    return [blk, tube, nut]


def build_pump():
    y0, y1 = PUMP
    side = [(y0 - 0.004, TZ - 0.024), (y0 + 0.004, TZ - 0.024), (y0 + 0.012, TZ - 0.0215), (y1 - 0.010, TZ - 0.0215),
            (y1, TZ - 0.0195), (y1, TZ + 0.0175), (y1 - 0.006, TZ + 0.0225), (y0 + 0.008, TZ + 0.0225),
            (y0 - 0.004, TZ + 0.0255), (y0 - 0.006, TZ + 0.020)]
    sec = L.round_poly([(-0.0215, TZ - 0.030), (0.0215, TZ - 0.030), (0.0215, TZ + 0.012), (0.0120, TZ + 0.026),
                        (-0.0120, TZ + 0.026), (-0.0215, TZ + 0.012)], 0.004, 2)
    pm = R.two_view("BISON_Pump", side, sec, M("sand"), BASE)
    cuts = [R.cyl_y("_bore", TUBE_RO + 0.0004, y0 - 0.02, y1 + 0.02, cz=TZ, segs=24, mat=M("dark"))]
    # grip ribs (both sides)
    for k in range(7):
        yc = y0 + 0.030 + k * 0.016
        g = [(yc - 0.0025, TZ - 0.012), (yc + 0.0025, TZ - 0.012), (yc + 0.0025, TZ + 0.012),
             (yc - 0.0025, TZ + 0.012)]
        cuts.append(R.P("_rib", g, 0.0198, 0.04, M("sand_stipple")))
        cuts.append(R.P("_rib", g, -0.04, -0.0198, M("sand_stipple")))
    L.boolean(pm, cuts)
    R.finish(pm, bevel=0.0020, segs=2, angle=30, smooth_angle=35)
    rail, uc = R.rail("BISON_RailPump", -0.386, -0.326, (0, 0, TZ - 0.0215), "-Z", M("graphite"), BASE)
    bars = []
    for sx in (1, -1):
        bars.append(L.box("_bar", sx * 0.0098 - 0.0016, sx * 0.0098 + 0.0016, y1 - 0.004, RCV_FRONT - 0.010,
                          TZ - 0.0035, TZ + 0.0035, mat=M("gunmetal")))
    bar = L.join(bars, "BISON_ActionBars")
    R.finish(bar, bevel=0.0004, segs=1)
    pivot = (0.0, (y0 + y1) / 2, TZ)
    L.set_origin(pm, pivot)
    pm["stroke_m"] = PUMP_STROKE
    pm["motion"] = ("translate +Y (glTF -Z) by stroke_m and back to cycle; BISON_Bolt rides the same stroke. "
                    "Its children (action bars, pump rail, the Under and LeftHand sockets) move with it.")
    return pm, [rail, bar], uc


def build_bolt():
    b = L.box("BISON_Bolt", -0.0120, 0.0, -0.124, -0.040, 0.0505, 0.0755, mat=M("gunmetal"))
    L.boolean(b, [L.box("_ext", -0.020, -0.0102, -0.123, -0.112, 0.058, 0.068, mat=M("gunmetal")),
                  L.box("_grv", -0.020, -0.0105, -0.100, -0.060, 0.0618, 0.0642, mat=M("dark"))])
    R.finish(b, bevel=0.0006, segs=1)
    L.set_origin(b, (-0.012, -0.082, 0.063))
    b["travel_m"] = PUMP_STROKE
    b["motion"] = "translate +Y (glTF -Z) by travel_m together with BISON_Pump (open on the pump's back stroke)"
    return b


def build_gate():
    g = L.box("BISON_LoadingGate", -0.0112, 0.0112, -0.146, -0.074, -0.0040, -0.0012, mat=M("gunmetal"))
    L.boolean(g, L.box("_lip", -0.006, 0.006, -0.080, -0.072, -0.008, 0.0, mat=M("gunmetal")), )
    R.finish(g, bevel=0.0005, segs=1)
    L.set_origin(g, (0.0, -0.146, -0.0026))
    g["open_deg"] = GATE_OPEN
    g["motion"] = ("rotate about local X (glTF X) so the rear edge swings UP into the receiver by open_deg while a "
                   "shell is pushed in, then spring back")
    return g


def build_smalls():
    out = []
    ar = R.P("BISON_ActionRelease", [(-0.070, -0.002), (-0.056, -0.002), (-0.054, 0.006), (-0.066, 0.008)],
             RCV_HW - 0.004, RCV_HW + 0.0004, M("gunmetal"), BASE)
    R.finish(ar, bevel=0.0005, segs=1)
    out.append(ar)
    pins = []
    for (yy, zz) in ((-0.030, 0.008), (0.040, 0.020), (-0.160, 0.018)):
        for sx in (1, -1):
            pins.append(R.cyl_x("_pin", 0.0026, sx * (RCV_HW - 0.0040), sx * (RCV_HW - 0.0010), cy=yy, cz=zz,
                                segs=10, mat=M("gunmetal")))
    pn = L.join(pins, "BISON_Pins")
    R.flat(pn)
    out.append(pn)
    return out


# ================================================================================================= tubes
def shell(name, col):
    """12 gauge shell lying along -Y from y = 0 (brass head) to -SHELL_L (crimp)."""
    prof = [(0, 0), (SHELL_R + 0.0006, 0), (SHELL_R + 0.0006, 0.0016), (SHELL_R, 0.0020), (SHELL_R, 0.0110),
            (SHELL_R * 0.97, SHELL_L - 0.004), (SHELL_R * 0.80, SHELL_L), (0, SHELL_L)]
    s = L.lathe_y(name, prof, 0.0, -1, c=(0, 0), steps=12, col=col, mat=M("brass"))
    s.data.materials.append(M("hull"))
    for p in s.data.polygons:
        if p.center.y < -0.0105:
            p.material_index = 1
    return s


def build_tube(key, n, col):
    y_end = SHELL0 - n * SHELL_PITCH - 0.020          # spring / follower room
    cap_y = (y_end, y_end - 0.014)
    t = R.ring_y(f"BISON_{key}", TUBE_RO, TUBE_RI, y_end, RCV_FRONT + 0.004, cz=TZ, segs=24, mat=M("gunmetal"),
                 col=col)
    cap = R.lathe("_cap", [(0, 0), (0.0150, 0), (0.0156, 0.0010), (0.0156, 0.0105), (0.0140, 0.0140), (0, 0.0140)],
                  cap_y[0] + 0.0005, -1, cz=TZ, steps=24, mat=M("graphite"))
    # follower plug just behind the cap (closes the tube visually)
    plug = R.cyl_y("_plug", TUBE_RI + 0.0002, y_end + 0.006, y_end - 0.001, cz=TZ, segs=24, mat=M("dark"))
    t = R.union([t, cap, plug], f"BISON_{key}")
    # shell windows (both sides): between the pump at rest and the band, and ahead of the band on long tubes
    wins = [(PUMP[0] - 0.008, min(BAND[1] - 0.006, y_end + 0.010))]
    if y_end < BAND[0] - 0.02:
        wins.append((BAND[0] - 0.006, y_end + 0.010))
    cuts = []
    for (a, b) in wins:
        if a - b < 0.02:
            continue
        pts = L.stadium_pts(a - b, 0.0085, segs=8, cx=(a + b) / 2, cy=TZ)
        cuts.append(R.P("_win", pts, 0.004, 0.03, M("dark")))
        cuts.append(R.P("_win", pts, -0.03, -0.004, M("dark")))
    L.boolean(t, cuts)
    R.finish(t, bevel=0.0006, segs=1, angle=35, smooth_angle=40)
    stack = R.empty(f"BISON_{key}_Stack", MAG_SOCKET, col, 0.01)
    stack["capacity"] = n
    stack["visible_rounds"] = n
    stack["rule"] = ("Each child BISON_<tube>_Stack_NN is one shell in the tube (NN = 00 nearest the receiver: the "
                     "spring keeps the shells at the back). Show it while rounds_in_mag >= its min_rounds.")
    nodes = []
    for i in range(n):
        s = shell(f"BISON_{key}_Stack_{i:02d}", col)
        y = SHELL0 - i * SHELL_PITCH
        L.move(s, (0, y, TZ))
        R.flat(s, 40)
        L.set_origin(s, (0, y - SHELL_L / 2, TZ))
        s["min_rounds"] = i + 1
        s["round_index"] = i
        nodes.append(s)
    L.set_origin(t, MAG_SOCKET)
    for s in nodes:
        R.parent(s, stack)
    R.parent(stack, t)
    t["capacity"] = n
    t["kind"] = "tube magazine, loaded shell by shell through the loading gate"
    return t


# ================================================================================================= main
def main():
    root = L.empty("BISON_Root", (0, 0, 0), BASE, 0.05, "ARROWS")
    base = [build_receiver(), build_guard(), build_grip(), build_trigger()]
    bar_objs, sc, rz = build_barrel()
    base += bar_objs
    top, tc = build_rails()
    base.append(top)
    base += build_rear()
    pump, pump_kids, uc = build_pump()
    base.append(pump)
    base += pump_kids
    base += [build_bolt(), build_gate()]
    base += build_smalls()
    log("base")
    for o in base:
        R.to_col(o, BASE)
        R.parent(o, root)
    for k in pump_kids:
        R.parent(k, pump)
    us = R.nearest(uc, -0.356)
    sockets = {
        "BISON_SOCKET_Optic": (0.0, R.nearest(tc, -0.062), RCV_TOP + R.RAIL_H),
        "BISON_SOCKET_Stock": STOCK_SOCKET,
        "BISON_SOCKET_Mag": MAG_SOCKET,
        "BISON_SOCKET_Under": (0.0, us, TZ - 0.0215 - R.RAIL_H),
        "BISON_SOCKET_Side_R": (-(0.0172 + R.RAIL_H), sum(sc) / len(sc), rz),
        "BISON_SOCKET_Side_L": (0.0172 + R.RAIL_H, sum(sc) / len(sc), rz),
        "BISON_SOCKET_Muzzle": (0.0, MUZZLE_Y, BZ),
        "BISON_SOCKET_LeftHand": (0.0, us, TZ - 0.0215 - R.RAIL_H),
    }
    socks = []
    for nm, loc in sockets.items():
        e = R.empty(nm, loc, BASE)
        R.parent(e, pump if nm.endswith(("_Under", "_LeftHand")) else root)
        socks.append(e)
    R.write_sockets(os.path.join(OUT, "sockets.json"), sockets)
    parts = {"tube_6": build_tube("tube_6", 6, COL["BISON_tube_6"]),
             "tube_8": build_tube("tube_8", 8, COL["BISON_tube_8"])}
    log("tubes")
    degen = R.finalize(M.reps)
    log("degenerate faces before -> after:", degen)
    base_m = R.meshes(base)
    stats = {"base": R.tri_count(base_m)}
    for k, m in parts.items():
        stats[k] = R.tri_count(R.descendants(m))
    stats["default_total"] = stats["base"] + stats["tube_6"]
    per = {o.name: R.tri_count([o]) for o in base_m}
    bad = R.mesh_report(base_m + [o for m in parts.values() for o in R.descendants(m)])
    log("TRIS", stats, "issues:", bad or "none")
    mn, mx = bc.world_bounds(base_m + R.descendants(parts["tube_6"]))
    log("BOUNDS", tuple(round(v, 4) for v in mn), tuple(round(v, 4) for v in mx))
    if R.FLAG.get("--render"):
        import r5render as RR
        RR.studio(24)
        objs = base_m + R.meshes(R.descendants(parts["tube_6"]))
        rd = os.path.join(OUT, "_work", "iter")
        for v in ("right", "left", "three_quarter", "fr_right", "low"):
            RR.shoot(objs, os.path.join(rd, f"bison_{v}.png"), v, res=(1300, 700))
    if R.FLAG.get("--no-export"):
        return
    allb = [root] + base + socks
    R.export_set(os.path.join(OUT, "bison_base"), allb)
    R.copy_to_game(os.path.join(OUT, "bison_base.glb"), "bison")
    for key, m in parts.items():
        R.copy_to_game(R.export_part(os.path.join(OUT, f"BISON_{key}"), m), "bison")
    bpy.context.view_layer.layer_collection.children["BISON_tube_8"].hide_viewport = True
    R.save_blend(os.path.join(OUT, "bison.blend"), TEXOUT)
    kept = R.make_lod1(base, ratio=0.45, keep=("BISON_Trigger", "BISON_Bolt", "BISON_LoadingGate"))
    stats["base_lod1"] = R.tri_count(kept)
    R.export_set(os.path.join(OUT, "bison_base_lod1"), [root] + kept + socks, fbx=False)
    R.copy_to_game(os.path.join(OUT, "bison_base_lod1.glb"), "bison")
    with open(os.path.join(OUT, "tri_counts.json"), "w") as f:
        json.dump({"groups": stats, "objects": per}, f, indent=2)
    log("TRIS final", stats)
    if bad:
        raise SystemExit(1)


main()
