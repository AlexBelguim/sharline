"""WR-8 "WALRUS" - 8 gauge heavy pump shotgun (DIRECTION_LOG 52: "a pump shotgun"). Re-runnable build from an empty
scene.

Run (CPU only, through the host agent):
  node F:/git/host-agent/tools/with-slot.mjs --cpu --label "new guns models" -- \
      "C:/Program Files/Blender Foundation/Blender 5.2/blender.exe" -b --factory-startup --python-exit-code 1 \
      -P build_walrus.py -- [--no-export]
Outputs (this folder): walrus.blend, walrus_base.glb/.fbx, walrus_base_lod1.glb, WALRUS_tube_5/_7.glb/.fbx (the
magazine tubes), WALRUS_stock_std.glb/.fbx, sockets.json, tri_counts.json; game copies in
game/assets/models/weapons/walrus/. Preview renders: art/mocks/new_guns/render_new_guns.py (ink and cel).

Design (original; next to the BK-12 Bison it is slower and harder-hitting, so it is SHORTER and much CHUNKIER):
  - A big boxy deep-red SLAB receiver (one block, heavy chamfers) on a charcoal belly plate: the ejection port and
    the bolt on the shooter's right, the loading port and its gate underneath, brass pins, a brass tang safety.
  - A short thick gunmetal barrel inside a heavy charcoal SHROUD (a rounded square sleeve with big round side ports
    and top slots), ending in a squared gunmetal BRAKE with three big side ports and a brass bead.
  - A very wide, squared-off charcoal PUMP (not grooved wood): two deep finger stops, chunky transverse ribs, a brass
    front band, the under rail. It rides the fat magazine tube on two action bars.
  - A thick solid red stock (WALRUS_stock_std) with a charcoal side panel, a brass spacer and a thick recoil pad.
Colourway: deep red main, charcoal second, brass accent (the Bison is olive + walnut).
The magazine is the tube itself (the swappable Mag part): its origin is the receiver face on the tube axis and it
carries one node per 8 gauge shell with min_rounds (00 nearest the receiver), seen through windows before and after
the pump.
Axes: muzzle -Y, Z up, origin = pistol-grip hand position, bore z 0.070, magazine tube axis z 0.022.
Shooter's RIGHT = -X (ejection port), LEFT = +X.
Pump: WALRUS_Pump slides +Y by stroke_m; the Under and LeftHand sockets are its CHILDREN, so a grip rides it.
"""
import json
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "round5"))
import r5lib as R  # noqa: E402
from r5lib import L, bc, bpy  # noqa: E402

PREFIX = "WALRUS"
OUT = HERE
TEXOUT = os.path.join(OUT, "textures")
GAME_SUB = "walrus"
BZ = 0.070                     # bore
TZ = 0.022                     # magazine tube axis
TUBE_RO, TUBE_RI = 0.0175, 0.0155
RCV_FRONT, RCV_REAR = -0.200, 0.058
RCV_TOP, RCV_HW, RCV_BOT = 0.116, 0.0275, -0.014
BELLY_TOP = 0.022
SH_HW = 0.0255                 # shroud half width (and half height about the bore)
SHROUD_END = -0.540
BRAKE = (-0.600, SHROUD_END)
MUZZLE_Y = BRAKE[0]
STOCK_SOCKET = (0.0, RCV_REAR, 0.056)
MAG_SOCKET = (0.0, RCV_FRONT, TZ)
PUMP = (-0.462, -0.314)        # pump at rest (front, rear)
PUMP_STROKE = 0.100
PUMP_HW, PUMP_BOT, PUMP_TOP = 0.036, TZ - 0.035, TZ + 0.020
SHELL_PITCH, SHELL_R, SHELL_L = 0.067, 0.0142, 0.064
SHELL0 = RCV_FRONT - 0.005     # rear face of shell 0
BAND = (-0.540, -0.522)        # front band: shroud to tube
GATE_OPEN = 32.0
TRIGGER_PULL = 12.0

FLAT = {   # key -> (surface, linear colour, rough, metal): flat colours, no detail textures (ink and cel)
    "red": ("Red", (0.235, 0.030, 0.026), 0.55, 0.10),
    "charcoal": ("Charcoal", (0.040, 0.043, 0.052), 0.58, 0.15),
    "gunmetal": ("Gunmetal", (0.12, 0.125, 0.13), 0.35, 0.85),
    "dark": ("Dark", (0.018, 0.019, 0.024), 0.70, 0.0),
    "brass": ("Brass", (0.55, 0.38, 0.10), 0.32, 0.90),
    "hull": ("Hull", (0.62, 0.46, 0.04), 0.55, 0.0),
    "rubber": ("Rubber", (0.028, 0.030, 0.034), 0.85, 0.0),
    "stipple": ("Stipple", (0.065, 0.070, 0.082), 0.88, 0.0),
}


class FlatMats:
    """Flat glTF materials M_<TAG>_<Surface> (no textures)."""

    def __init__(self, tag):
        self.tag = tag
        self.m = {}
        self.reps = {}

    def __call__(self, key):
        if key not in self.m:
            surf, col, rough, metal = FLAT[key]
            self.m[key] = L.gl_material(f"M_{self.tag}_{surf}", col, rough=rough, metal=metal)
        return self.m[key]


bc.reset_scene()
COL = {k: bc.collection(k) for k in ("WALRUS_Base", "WALRUS_tube_5", "WALRUS_tube_7", "WALRUS_stock_std")}
BASE = COL["WALRUS_Base"]
M = FlatMats(PREFIX)


def log(*a):
    print("[walrus]", *a, flush=True)


def xs(sx, inner, outer=0.08):
    return (inner, outer) if sx > 0 else (-outer, -inner)


def rp(pts, radii, segs=3):
    return L.round_poly(pts, 0.0, segs, radii=radii)


# ================================================================================================= base
def build_receiver():
    side = [(RCV_FRONT, RCV_BOT), (RCV_FRONT, RCV_TOP - 0.010), (RCV_FRONT + 0.010, RCV_TOP), (0.020, RCV_TOP),
            (RCV_REAR, 0.096), (RCV_REAR, 0.016), (0.038, -0.002), (-0.066, -0.002), (-0.074, RCV_BOT)]
    sec = R.crect(RCV_HW, -0.1, RCV_TOP, c_top=0.0095, c_bot=0.003)
    rc = R.two_view("WALRUS_Receiver", side, sec, M("red"), BASE)
    cuts = []
    # big ejection port on the shooter's right (-X), deep so the bolt reads inside
    port = L.round_poly([(-0.150, 0.056), (-0.060, 0.056), (-0.060, 0.096), (-0.150, 0.096)], 0.004, 2)
    cuts.append(R.P("_port", port, *xs(-1, 0.004), M("dark")))
    # +X: a big raised-looking slab panel (a recessed border round it)
    for sx in (1, -1):
        frame = [(-0.186, 0.030), (0.030, 0.030), (0.030, 0.0325), (-0.186, 0.0325)]
        cuts.append(R.P("_belt", frame, *xs(sx, RCV_HW - 0.0010), M("dark")))
    border = [(-0.182, 0.044), (-0.020, 0.044), (-0.008, 0.056), (-0.008, 0.102), (-0.170, 0.102), (-0.182, 0.090)]
    inner = L.offset_poly(border, 0.0030)
    ring = R.P("_bd", border, *xs(1, RCV_HW - 0.0012), M("dark"))
    L.boolean(ring, R.P("_in", inner, -0.2, 0.2, M("dark")))
    cuts.append(ring)
    cuts.append(L.box("_tslot", -0.0050, 0.0050, -0.056, -0.030, -0.03, 0.012, mat=M("dark")))
    cuts.append(L.box("_load", -0.0150, 0.0150, -0.170, -0.084, -0.04, BELLY_TOP - 0.004, mat=M("dark")))
    L.boolean(rc, cuts)
    R.finish(rc, bevel=0.0020, segs=1, angle=30, smooth_angle=32)
    return rc


def build_belly():
    """The charcoal belly plate under the slab: a separate, slightly wider band (the tube seat and loading port)."""
    side = [(RCV_FRONT - 0.002, RCV_BOT - 0.002), (RCV_FRONT - 0.002, BELLY_TOP), (0.034, BELLY_TOP),
            (0.050, 0.010), (0.036, -0.0035), (-0.066, -0.0035), (-0.075, RCV_BOT - 0.002)]
    b = R.two_view("WALRUS_Belly", side, R.crect(RCV_HW + 0.0012, -0.1, 0.1, c_bot=0.004, c_top=0.0015),
                   M("charcoal"), BASE)
    cuts = [L.box("_load", -0.0150, 0.0150, -0.170, -0.084, -0.04, BELLY_TOP + 0.002, mat=M("dark")),
            L.box("_tslot", -0.0050, 0.0050, -0.056, -0.030, -0.03, 0.012, mat=M("dark"))]
    cuts.append(L.loft("_mouth", [(RCV_BOT - 0.003, [(-0.0185, -0.174), (0.0185, -0.174), (0.0185, -0.080),
                                                    (-0.0185, -0.080)]),
                                  (RCV_BOT + 0.003, [(-0.0150, -0.170), (0.0150, -0.170), (0.0150, -0.084),
                                                     (-0.0150, -0.084)])], "Z", mat=M("dark")))
    L.boolean(b, cuts)
    R.finish(b, bevel=0.0015, segs=1, angle=30)
    return b


def build_guard():
    side = [(-0.076, -0.002), (-0.066, -0.002), (-0.066, -0.026), (-0.022, -0.026), (-0.016, -0.012),
            (-0.014, -0.002), (-0.004, -0.002), (-0.006, -0.024), (-0.016, -0.038), (-0.070, -0.038),
            (-0.078, -0.030)]
    g = R.P("WALRUS_TriggerGuard", side, -0.0085, 0.0085, M("charcoal"), BASE)
    R.finish(g, bevel=0.0014, segs=1)
    return g


def build_grip():
    side = [(-0.026, 0.000), (-0.019, -0.030), (-0.023, -0.046), (-0.014, -0.062), (-0.006, -0.098),
            (-0.012, -0.112), (0.044, -0.118), (0.042, -0.104), (0.034, -0.054), (0.032, -0.012),
            (0.042, 0.004), (0.050, 0.010), (0.024, 0.012), (-0.012, 0.010)]
    g = R.two_view("WALRUS_Grip", side, R.crect(0.0185, -0.2, 0.2, c_top=0.004, c_bot=0.004), M("charcoal"), BASE)
    pan = [(-0.004, -0.020), (0.026, -0.020), (0.028, -0.086), (0.004, -0.092), (-0.002, -0.062)]
    L.boolean(g, [R.P("_st", pan, *xs(1, 0.0172), M("stipple")), R.P("_st", pan, *xs(-1, 0.0172), M("stipple"))])
    R.finish(g, bevel=0.0032, segs=2, angle=28, smooth_angle=35)
    cap = R.two_view("WALRUS_GripCap", [(-0.013, -0.110), (0.044, -0.116), (0.045, -0.125), (-0.014, -0.118)],
                     R.crect(0.0190, -0.2, 0.2, c_bot=0.003), M("brass"), BASE)
    R.finish(cap, bevel=0.0012, segs=1)
    return [g, cap]


def build_trigger():
    side = [(-0.0480, 0.004), (-0.0385, 0.004), (-0.0360, -0.008), (-0.0375, -0.021), (-0.0435, -0.026),
            (-0.0452, -0.016), (-0.0468, -0.006)]
    t = R.P("WALRUS_Trigger", side, -0.0035, 0.0035, M("brass"), BASE)
    R.finish(t, bevel=0.0006, segs=1)
    L.set_origin(t, (0.0, -0.043, 0.006))
    t["pull_deg"] = TRIGGER_PULL
    t["motion"] = "rotate about local X (glTF X) by pull_deg while FIRE is held"
    return t


def build_barrel():
    b = R.cyl_y("WALRUS_Barrel", 0.0178, MUZZLE_Y + 0.004, RCV_FRONT + 0.004, cz=BZ, segs=24, mat=M("gunmetal"),
                col=BASE)
    L.boolean(b, R.cyl_y("_bore", 0.0140, MUZZLE_Y - 0.01, MUZZLE_Y + 0.03, cz=BZ, segs=24, mat=M("dark")))
    R.finish(b, bevel=0.0005, segs=1, angle=40, smooth_angle=40)
    # the heavy ported shroud: a rounded-square sleeve
    sq = L.round_poly([(-SH_HW, BZ - SH_HW), (SH_HW, BZ - SH_HW), (SH_HW, BZ + SH_HW), (-SH_HW, BZ + SH_HW)],
                      0.007, 3)
    sh = R.S("WALRUS_Shroud", sq, SHROUD_END, RCV_FRONT + 0.002, M("charcoal"), BASE)
    cuts = [R.cyl_y("_in", 0.0205, SHROUD_END - 0.01, RCV_FRONT + 0.01, cz=BZ, segs=24, mat=M("dark"))]
    for k in range(5):
        yc = -0.252 - k * 0.050
        cuts.append(R.cyl_x("_port", 0.0098, -0.05, 0.05, cy=yc, cz=BZ, segs=16, mat=M("dark")))
        if k < 4:   # top slots between the side ports
            sl = [(x, y) for (y, x) in L.stadium_pts(0.026, 0.0105, segs=4, cx=yc - 0.025, cy=0.0)]
            cuts.append(R.T("_slot", sl, BZ + 0.012, BZ + 0.05, M("dark")))
    L.boolean(sh, cuts)
    R.finish(sh, bevel=0.0010, segs=1, angle=30, smooth_angle=34)
    # a red collar where the shroud meets the slab
    col_sq = L.round_poly([(-SH_HW - 0.003, BZ - SH_HW - 0.003), (SH_HW + 0.003, BZ - SH_HW - 0.003),
                           (SH_HW + 0.003, BZ + SH_HW + 0.003), (-SH_HW - 0.003, BZ + SH_HW + 0.003)], 0.008, 3)
    collar = R.S("WALRUS_Collar", col_sq, RCV_FRONT - 0.020, RCV_FRONT + 0.002, M("red"), BASE)
    R.finish(collar, bevel=0.0012, segs=1)
    # the brake: a squared gunmetal block, three big side ports, a brass bead on top
    bk = L.round_poly([(-0.0300, BZ - 0.029), (0.0300, BZ - 0.029), (0.0300, BZ + 0.026), (0.0200, BZ + 0.032),
                       (-0.0200, BZ + 0.032), (-0.0300, BZ + 0.026)], 0.004, 2)
    brake = R.S("WALRUS_Brake", bk, BRAKE[0], BRAKE[1] + 0.002, M("gunmetal"), BASE)
    cuts = [R.cyl_y("_bore", 0.0150, BRAKE[0] - 0.01, BRAKE[1] + 0.01, cz=BZ, segs=24, mat=M("dark"))]
    for k in range(3):
        yc = BRAKE[0] + 0.012 + k * 0.0175
        cuts.append(R.P("_bp", L.round_poly([(yc - 0.0050, BZ - 0.019), (yc + 0.0050, BZ - 0.019),
                                             (yc + 0.0050, BZ + 0.019), (yc - 0.0050, BZ + 0.019)], 0.003, 2),
                        -0.05, 0.05, M("dark")))
    L.boolean(brake, cuts)
    bead = R.cyl_z("_bead", 0.0030, BZ + 0.031, BZ + 0.038, cx=0.0, cy=BRAKE[0] + 0.010, segs=10, mat=M("brass"))
    brake = R.union([brake, bead], "WALRUS_Brake")
    R.finish(brake, bevel=0.0010, segs=1, angle=30)
    # front band from the shroud down round the tube
    band_sec = L.round_poly([(-0.0215, TZ - 0.0215), (0.0215, TZ - 0.0215), (0.0215, BZ - 0.010),
                             (-0.0215, BZ - 0.010)], 0.006, 2)
    band = R.S("WALRUS_Band", band_sec, BAND[0], BAND[1], M("charcoal"), BASE)
    L.boolean(band, R.cyl_y("_hole", TUBE_RO + 0.0004, BAND[0] - 0.01, BAND[1] + 0.01, cz=TZ, segs=24,
                            mat=M("dark")))
    R.finish(band, bevel=0.0012, segs=1)
    sr, sc = R.rail("WALRUS_RailSide_R", -0.530, -0.468, (-SH_HW, 0, BZ), "-X", M("charcoal"), BASE)
    sl_, _ = R.rail("WALRUS_RailSide_L", -0.530, -0.468, (SH_HW, 0, BZ), "+X", M("charcoal"), BASE)
    return [b, sh, collar, brake, band, sr, sl_], sc


def build_rails():
    top, tc = R.rail("WALRUS_RailTop", RCV_FRONT + 0.012, 0.014, (0, 0, RCV_TOP), "+Z", M("charcoal"), BASE)
    return top, tc


def build_pump():
    y0, y1 = PUMP
    side = [(y0, PUMP_BOT - 0.010), (y0 + 0.014, PUMP_BOT - 0.010), (y0 + 0.020, PUMP_BOT),
            (y1 - 0.020, PUMP_BOT), (y1 - 0.014, PUMP_BOT - 0.012), (y1, PUMP_BOT - 0.012),
            (y1, PUMP_TOP), (y0, PUMP_TOP)]
    sec = L.round_poly([(-PUMP_HW, PUMP_BOT - 0.03), (PUMP_HW, PUMP_BOT - 0.03), (PUMP_HW, PUMP_TOP),
                        (-PUMP_HW, PUMP_TOP)], 0.007, 2)
    pm = R.two_view("WALRUS_Pump", side, sec, M("charcoal"), BASE)
    cuts = [R.cyl_y("_bore", TUBE_RO + 0.0004, y0 - 0.02, y1 + 0.02, cz=TZ, segs=24, mat=M("dark"))]
    # chunky transverse ribs: vertical slots between the finger stops (both sides)
    for k in range(5):
        yc = y0 + 0.034 + k * 0.020
        g = [(yc - 0.0030, PUMP_BOT + 0.006), (yc + 0.0030, PUMP_BOT + 0.006), (yc + 0.0030, PUMP_TOP - 0.008),
             (yc - 0.0030, PUMP_TOP - 0.008)]
        cuts.append(R.P("_rib", g, *xs(1, PUMP_HW - 0.0035), M("dark")))
        cuts.append(R.P("_rib", g, *xs(-1, PUMP_HW - 0.0035), M("dark")))
    L.boolean(pm, cuts)
    R.finish(pm, bevel=0.0018, segs=1, angle=30, smooth_angle=34)
    # brass front band
    bsec = L.round_poly([(-PUMP_HW - 0.0012, PUMP_BOT - 0.011), (PUMP_HW + 0.0012, PUMP_BOT - 0.011),
                         (PUMP_HW + 0.0012, PUMP_TOP + 0.0012), (-PUMP_HW - 0.0012, PUMP_TOP + 0.0012)], 0.007, 2)
    fb = R.S("WALRUS_PumpBand", bsec, y0 - 0.001, y0 + 0.008, M("brass"), BASE)
    L.boolean(fb, R.cyl_y("_bore", TUBE_RO + 0.0004, y0 - 0.02, y1 + 0.02, cz=TZ, segs=24, mat=M("dark")))
    R.finish(fb, bevel=0.0008, segs=1)
    rail, uc = R.rail("WALRUS_RailPump", y0 + 0.030, y1 - 0.030, (0, 0, PUMP_BOT), "-Z", M("charcoal"), BASE)
    bars = []
    for sx in (1, -1):
        bars.append(L.box("_bar", sx * 0.0125 - 0.0020, sx * 0.0125 + 0.0020, y1 - 0.004, RCV_FRONT - 0.010,
                          TZ - 0.0040, TZ + 0.0040, mat=M("gunmetal")))
    bar = L.join(bars, "WALRUS_ActionBars")
    R.finish(bar, bevel=0.0004, segs=1)
    pivot = (0.0, (y0 + y1) / 2, TZ)
    L.set_origin(pm, pivot)
    pm["stroke_m"] = PUMP_STROKE
    pm["motion"] = ("translate +Y (glTF -Z) by stroke_m and back to cycle; WALRUS_Bolt rides the same stroke. "
                    "Its children (front band, action bars, pump rail, the Under and LeftHand sockets) move with it.")
    return pm, [fb, rail, bar], uc


def build_bolt():
    b = L.box("WALRUS_Bolt", -0.0150, 0.0, -0.146, -0.064, 0.0600, 0.0920, mat=M("gunmetal"))
    L.boolean(b, [L.box("_ext", -0.025, -0.0130, -0.145, -0.130, 0.070, 0.082, mat=M("gunmetal")),
                  L.box("_grv", -0.025, -0.0132, -0.122, -0.074, 0.0745, 0.0775, mat=M("dark"))])
    R.finish(b, bevel=0.0006, segs=1)
    L.set_origin(b, (-0.0150, -0.105, 0.076))
    b["travel_m"] = PUMP_STROKE
    b["motion"] = "translate +Y (glTF -Z) by travel_m together with WALRUS_Pump (open on the pump's back stroke)"
    return b


def build_gate():
    g = L.box("WALRUS_LoadingGate", -0.0135, 0.0135, -0.166, -0.090, RCV_BOT + 0.0030, RCV_BOT + 0.0062,
              mat=M("brass"))
    L.boolean(g, L.box("_lip", -0.007, 0.007, -0.096, -0.088, RCV_BOT - 0.002, RCV_BOT + 0.008, mat=M("brass")))
    R.finish(g, bevel=0.0005, segs=1)
    L.set_origin(g, (0.0, -0.166, RCV_BOT + 0.0046))
    g["open_deg"] = GATE_OPEN
    g["motion"] = ("rotate about local X (glTF X) so the rear edge swings UP into the receiver by open_deg while a "
                   "shell is pushed in, then spring back")
    return g


def build_smalls():
    out = []
    ar = R.P("WALRUS_ActionRelease", [(-0.076, 0.004), (-0.058, 0.004), (-0.056, 0.012), (-0.072, 0.014)],
             RCV_HW - 0.002, RCV_HW + 0.0022, M("brass"), BASE)
    R.finish(ar, bevel=0.0005, segs=1)
    out.append(ar)
    ts = L.box("WALRUS_TangSafety", -0.0060, 0.0060, 0.024, 0.042, RCV_TOP - 0.006, RCV_TOP + 0.0045,
               mat=M("brass"), col=BASE)
    R.finish(ts, bevel=0.0008, segs=1)
    out.append(ts)
    pins = []
    for (yy, zz) in ((-0.030, 0.010), (0.042, 0.012), (-0.188, 0.008)):
        for sx in (1, -1):
            pins.append(R.cyl_x("_pin", 0.0030, *sorted([sx * (RCV_HW - 0.0030), sx * (RCV_HW + 0.0020)]), cy=yy,
                                cz=zz, segs=10, mat=M("brass")))
    for (yy, zz) in ((-0.190, 0.106), (-0.190, 0.040), (0.046, 0.090), (0.046, 0.040)):
        for sx in (1, -1):
            pins.append(R.cyl_x("_pin", 0.0030, *sorted([sx * (RCV_HW - 0.0030), sx * (RCV_HW + 0.0008)]), cy=yy,
                                cz=zz, segs=10, mat=M("brass")))
    pn = L.join(pins, "WALRUS_Pins")
    R.flat(pn)
    out.append(pn)
    return out


# ================================================================================================= tubes
def shell(name, col):
    """8 gauge shell lying along -Y from y = 0 (brass head) to -SHELL_L (crimp): fat, a yellow hull."""
    prof = [(0, 0), (SHELL_R + 0.0007, 0), (SHELL_R + 0.0007, 0.0020), (SHELL_R, 0.0025), (SHELL_R, 0.0140),
            (SHELL_R * 0.97, SHELL_L - 0.004), (SHELL_R * 0.78, SHELL_L), (0, SHELL_L)]
    s = L.lathe_y(name, prof, 0.0, -1, c=(0, 0), steps=12, col=col, mat=M("brass"))
    s.data.materials.append(M("hull"))
    for p in s.data.polygons:
        if p.center.y < -0.0135:
            p.material_index = 1
    return s


def build_tube(key, n, col):
    y_end = SHELL0 - n * SHELL_PITCH - 0.018          # spring / follower room
    t = R.ring_y(f"WALRUS_{key}", TUBE_RO, TUBE_RI, y_end, RCV_FRONT + 0.004, cz=TZ, segs=24, mat=M("gunmetal"),
                 col=col)
    cap = R.lathe("_cap", [(0, 0), (0.0188, 0), (0.0195, 0.0012), (0.0195, 0.0110), (0.0175, 0.0150), (0, 0.0150)],
                  y_end + 0.0005, -1, cz=TZ, steps=24, mat=M("red"))
    plug = R.cyl_y("_plug", TUBE_RI + 0.0002, y_end + 0.006, y_end - 0.001, cz=TZ, segs=24, mat=M("dark"))
    t = R.union([t, cap, plug], f"WALRUS_{key}")
    # windows: behind the pump (seen with the pump forward) and from the pump to the band / tube end
    wins = [(PUMP[1] - 0.006, RCV_FRONT - 0.012), (PUMP[0] - 0.006, max(BAND[1] + 0.006, y_end + 0.010))]
    if y_end < BAND[0] - 0.03:
        wins.append((BAND[0] - 0.006, y_end + 0.010))
    cuts = []
    for (a, b) in wins:
        lo, hi = min(a, b), max(a, b)
        if hi - lo < 0.02:
            continue
        pts = L.stadium_pts(hi - lo, 0.0100, segs=8, cx=(lo + hi) / 2, cy=TZ)
        cuts.append(R.P("_win", pts, 0.004, 0.03, M("dark")))
        cuts.append(R.P("_win", pts, -0.03, -0.004, M("dark")))
    L.boolean(t, cuts)
    R.finish(t, bevel=0.0006, segs=1, angle=35, smooth_angle=40)
    stack = R.empty(f"WALRUS_{key}_Stack", MAG_SOCKET, col, 0.01)
    stack["capacity"] = n
    stack["visible_rounds"] = n
    stack["rule"] = ("Each child WALRUS_<tube>_Stack_NN is one shell in the tube (NN = 00 nearest the receiver: the "
                     "spring keeps the shells at the back). Show it while rounds_in_mag >= its min_rounds.")
    nodes = []
    for i in range(n):
        s = shell(f"WALRUS_{key}_Stack_{i:02d}", col)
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
    t["kind"] = "tube magazine (8 gauge), loaded shell by shell through the loading gate"
    return t


# ================================================================================================= stock
def build_stock(col):
    """A thick, solid red stock: a straight comb, a deep heel, a charcoal side panel, a brass spacer and a thick pad."""
    y0, z = STOCK_SOCKET[1], STOCK_SOCKET[2]
    side = [(y0, z - 0.040), (y0, z + 0.038), (y0 + 0.020, z + 0.040), (y0 + 0.212, z + 0.034),
            (y0 + 0.216, z - 0.112), (y0 + 0.196, z - 0.114), (y0 + 0.060, z - 0.054), (y0 + 0.020, z - 0.044)]
    side = rp(side, [0.002, 0.003, 0.010, 0.006, 0.006, 0.010, 0.016, 0.010], segs=3)
    st = R.two_view("WALRUS_stock_std", side, R.crect(0.0215, z - 0.3, z + 0.041, c_top=0.0070, c_bot=0.004),
                    M("red"), col)
    pan = rp([(y0 + 0.050, z + 0.012), (y0 + 0.182, z + 0.010), (y0 + 0.186, z - 0.086), (y0 + 0.164, z - 0.090),
              (y0 + 0.068, z - 0.040), (y0 + 0.050, z - 0.022)], [0.010, 0.010, 0.010, 0.012, 0.016, 0.008], segs=3)
    cuts = [R.P("_pan", pan, *xs(sx, 0.0190), M("charcoal")) for sx in (1, -1)]
    cuts.append(R.cyl_x("_qd", 0.0050, -0.05, -0.0150, cy=y0 + 0.176, cz=z - 0.092, segs=14, mat=M("dark")))
    L.boolean(st, cuts)
    R.finish(st, bevel=0.0022, segs=2, angle=30, smooth_angle=34)
    sp = R.two_view("WALRUS_stock_std_Spacer", [(y0 + 0.214, z - 0.113), (y0 + 0.222, z - 0.113),
                                                (y0 + 0.222, z + 0.035), (y0 + 0.214, z + 0.035)],
                    R.crect(0.0222, -0.4, 0.4), M("brass"), col)
    R.finish(sp, bevel=0.0007, segs=1)
    pad = R.two_view("WALRUS_stock_std_Pad", rp([(y0 + 0.221, z - 0.118), (y0 + 0.252, z - 0.120),
                                                  (y0 + 0.256, z + 0.034), (y0 + 0.221, z + 0.040)],
                                                 [0.004, 0.010, 0.010, 0.004], segs=3),
                     R.crect(0.0232, -0.4, 0.4, c_top=0.005, c_bot=0.005), M("rubber"), col)
    for k in range(4):
        zz = z - 0.096 + k * 0.034
        L.boolean(pad, L.box("_pg", -0.04, 0.04, y0 + 0.232, y0 + 0.27, zz - 0.0018, zz + 0.0018, mat=M("dark")))
    R.finish(pad, bevel=0.0022, segs=2, angle=30)
    return st, [sp, pad]


# ================================================================================================= main
def main():
    root = L.empty("WALRUS_Root", (0, 0, 0), BASE, 0.05, "ARROWS")
    base = [build_receiver(), build_belly(), build_guard()] + build_grip() + [build_trigger()]
    bar_objs, sc = build_barrel()
    base += bar_objs
    top, tc = build_rails()
    base.append(top)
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
    us = R.nearest(uc, (PUMP[0] + PUMP[1]) / 2)
    sockets = {
        "WALRUS_SOCKET_Optic": (0.0, R.nearest(tc, -0.070), RCV_TOP + R.RAIL_H),
        "WALRUS_SOCKET_Stock": STOCK_SOCKET,
        "WALRUS_SOCKET_Mag": MAG_SOCKET,
        "WALRUS_SOCKET_Under": (0.0, us, PUMP_BOT - R.RAIL_H),
        "WALRUS_SOCKET_Side_R": (-(SH_HW + R.RAIL_H), sum(sc) / len(sc), BZ),
        "WALRUS_SOCKET_Side_L": (SH_HW + R.RAIL_H, sum(sc) / len(sc), BZ),
        "WALRUS_SOCKET_Muzzle": (0.0, MUZZLE_Y, BZ),
        "WALRUS_SOCKET_LeftHand": (0.0, us, PUMP_BOT - R.RAIL_H),
    }
    socks = []
    for nm, loc in sockets.items():
        e = R.empty(nm, loc, BASE)
        R.parent(e, pump if nm.endswith(("_Under", "_LeftHand")) else root)
        socks.append(e)
    R.write_sockets(os.path.join(OUT, "sockets.json"), sockets)
    parts = {"tube_5": build_tube("tube_5", 5, COL["WALRUS_tube_5"]),
             "tube_7": build_tube("tube_7", 7, COL["WALRUS_tube_7"])}
    st, kids = build_stock(COL["WALRUS_stock_std"])
    L.set_origin(st, STOCK_SOCKET)
    for k in kids:
        L.set_origin(k, STOCK_SOCKET)
        R.parent(k, st)
    parts["stock_std"] = st
    log("parts")
    degen = R.finalize(M.reps)
    log("degenerate faces before -> after:", degen)
    base_m = R.meshes(base)
    stats = {"base": R.tri_count(base_m)}
    for k, m in parts.items():
        stats[k] = R.tri_count(R.descendants(m))
    stats["default_total"] = stats["base"] + stats["tube_5"] + stats["stock_std"]
    per = {o.name: R.tri_count([o]) for o in base_m}
    bad = R.mesh_report(base_m + [o for m in parts.values() for o in R.descendants(m)])
    log("TRIS", stats, "issues:", bad or "none")
    mn, mx = bc.world_bounds(base_m + R.descendants(parts["tube_5"]) + R.descendants(parts["stock_std"]))
    log("BOUNDS", tuple(round(v, 4) for v in mn), tuple(round(v, 4) for v in mx))
    if R.FLAG.get("--no-export"):
        return
    allb = [root] + base + socks
    R.export_set(os.path.join(OUT, "walrus_base"), allb)
    R.copy_to_game(os.path.join(OUT, "walrus_base.glb"), GAME_SUB)
    for key, m in parts.items():
        R.copy_to_game(R.export_part(os.path.join(OUT, f"WALRUS_{key}"), m), GAME_SUB)
    bpy.context.view_layer.layer_collection.children["WALRUS_tube_7"].hide_viewport = True
    R.save_blend(os.path.join(OUT, "walrus.blend"), TEXOUT)
    kept = R.make_lod1(base, ratio=0.45, keep=("WALRUS_Trigger", "WALRUS_Bolt", "WALRUS_LoadingGate"))
    stats["base_lod1"] = R.tri_count(kept)
    R.export_set(os.path.join(OUT, "walrus_base_lod1"), [root] + kept + socks, fbx=False)
    R.copy_to_game(os.path.join(OUT, "walrus_base_lod1.glb"), GAME_SUB)
    with open(os.path.join(OUT, "tri_counts.json"), "w") as f:
        json.dump({"groups": stats, "objects": per}, f, indent=2)
    log("TRIS final", stats)
    if bad:
        raise SystemExit(1)


main()
