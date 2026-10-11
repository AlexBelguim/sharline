"""Sidearms (design/systems/ROUND5_GUNS.md "Sidearms"): HC-50 MASTIFF hand cannon and FP-57 WREN light pistol.

Run once per gun:
  "C:/Program Files/Blender Foundation/Blender 5.2/blender.exe" -b --factory-startup --python-exit-code 1 \
      -P build_pistol.py -- --gun=mastiff|wren [--no-export] [--render]
Outputs in assets/weapons/hc50_mastiff/ or fp57_wren/: <gun>.blend, <gun>_base.glb/.fbx, <gun>_base_lod1.glb,
<PREFIX>_mag_*.glb/.fbx, sockets.json, tri_counts.json, textures/; game copies in game/assets/models/weapons/<gun>/.

Both are original designs (no real pistol traced). Revision 2 (user: "the guns look very similar") gives each its
own silhouette and colourway:
  MASTIFF: a massive slab-sided STEEL slide with a deep nose block that drops over the dust cover, a full-length
           charcoal dust cover, a huge hooked two-hand trigger guard, a big spur hammer, a chunky near-vertical grip
           with a flared magazine well; brass accents (hammer, trigger, controls, magazine base). Single-stack .50.
  WREN:    a slim futuristic WHITE polymer pistol: a short slide sits behind a frame shroud that runs forward past it
           and wraps the muzzle; a rounded trigger guard flows out of the shroud; a long, steeply raked high-capacity
           grip with finger grooves; coral accents (trigger, slide stripe, magazine base). Double-stack 5.7.
Axes: muzzle -Y, Z up, origin = the grip's hand position (web of the hand). Shooter's RIGHT = -X (ejection port).
Moving nodes: <P>_Slide (translate +Y by travel_m; it carries the Optic socket and the iron sights), <P>_Trigger,
MASTIFF_Hammer (rotate about X by cock_deg). Side rails on the dust cover / shroud take the shared laser and
flashlight (_Side_R / _Side_L). The magazines are raked with the grip (their geometry; the socket stays unrotated).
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
    "mastiff": dict(prefix="MASTIFF", folder="hc50_mastiff", game="mastiff", bz=0.040,
                    slide=(-0.238, 0.050, 0.018, 0.068), shw=0.0175, top_hw=0.0115, frame_hw=0.0158,
                    barrel_r=0.0115, muzzle=-0.252, thread_r=0.0098, bore_r=0.0068, travel=0.060, rake=10.0,
                    grip_hw=0.0180, grip_bot=-0.116,
                    mag=dict(depth=0.0440, width=0.0190, cart=(0.0069, 0.0400), double=False, stagger=0.0,
                             mags=(("mag_7", 7, 0.132, 0.0), ("mag_9", 9, 0.160, 0.010))),
                    plate=(-0.012, 0.024), front_post=(-0.176, -0.171),
                    slide_mat="steel", frame_mat="charcoal", grip_mat="charcoal", grip_st="brass_trim",
                    accent="brass_trim", mag_body="steel", mag_floor="brass_trim"),
    "wren": dict(prefix="WREN", folder="fp57_wren", game="wren", bz=0.028,
                 slide=(-0.150, 0.030, 0.014, 0.040), shw=0.0110, top_hw=0.0100, frame_hw=0.0118,
                 barrel_r=0.0064, muzzle=-0.200, thread_r=0.0058, bore_r=0.0030, travel=0.042, rake=18.0,
                 grip_hw=0.0130, grip_bot=-0.128,
                 mag=dict(depth=0.0440, width=0.0215, cart=(0.0041, 0.0400), double=True, stagger=0.0036,
                          mags=(("mag_20", 20, 0.148, 0.0), ("mag_30", 30, 0.188, 0.004))),
                 plate=(-0.014, 0.019), front_post=(-0.134, -0.130),
                 slide_mat="white", frame_mat="white", grip_mat="white", grip_st="white_stipple",
                 accent="coral", mag_body="charcoal", mag_floor="coral"),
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
RK = math.tan(math.radians(SPEC["rake"]))


def log(*a):
    print(f"[{GUN}]", *a, flush=True)


def xs(sx, inner, outer=0.05):
    return (inner, outer) if sx > 0 else (-outer, -inner)


# ================================================================================================= slide
def build_slide():
    shw, thw = SPEC["shw"], SPEC["top_hw"]
    if GUN == "mastiff":
        # slab sides, a deep nose block that drops over the front of the dust cover
        side = [(SY0, 0.004), (SY0 + 0.054, 0.004), (SY0 + 0.058, SZ0), (SY1, SZ0), (SY1, SZ1 - 0.006),
                (SY1 - 0.006, SZ1), (SY0 + 0.010, SZ1), (SY0, SZ1 - 0.010)]
        sec = R.sym([(thw, SZ1 + 0.02), (thw, SZ1), (shw, SZ1 - 0.0055), (shw, 0.0)])
    else:
        # slim, with a forward-swept front face
        side = [(SY0, SZ0), (SY1, SZ0), (SY1 - 0.002, SZ1 - 0.004), (SY1 - 0.007, SZ1), (SY0 + 0.016, SZ1),
                (SY0 + 0.004, SZ1 - 0.010)]
        sec = R.sym([(thw, SZ1 + 0.02), (thw, SZ1), (shw, SZ1 - 0.0028), (shw, SZ0 - 0.01)])
    s = R.two_view(f"{PFX}_Slide", side, sec, M(SPEC["slide_mat"]), BASE)
    cuts = []
    n = 6 if GUN == "mastiff" else 8
    for k in range(n):
        yc = SY1 - 0.008 - k * (0.0058 if GUN == "mastiff" else 0.0046)
        g = [(yc - 0.0011, SZ0 + 0.004), (yc + 0.0011, SZ0 + 0.004), (yc + 0.0031, SZ1 - 0.004),
             (yc + 0.0009, SZ1 - 0.004)]
        for sx in (1, -1):
            cuts.append(R.P("_ser", g, *xs(sx, shw - 0.0012), M("dark")))
    py0, py1 = (-0.082, -0.022) if GUN == "mastiff" else (-0.060, -0.022)
    cuts.append(L.box("_port", -0.04, -0.0012, py0, py1, BZ + 0.004, SZ1 + 0.02, mat=M("dark")))
    cuts.append(L.box("_plate", -thw, thw, SPEC["plate"][0], SPEC["plate"][1], SZ1 - 0.0015, SZ1 + 0.02,
                      mat=M(SPEC["slide_mat"])))
    cuts.append(R.cyl_y("_bch", SPEC["barrel_r"] + 0.0012, SY0 - 0.01, SY0 + 0.03, cz=BZ, segs=20, mat=M("dark")))
    if GUN == "mastiff":
        for sx in (1, -1):     # long side flute + nose serrations
            fl = L.stadium_pts(0.140, 0.0080, segs=6, cx=-0.105, cy=SZ0 + 0.013)
            cuts.append(R.P("_flute", fl, *xs(sx, shw - 0.0014), M("dark")))
            for k in range(3):
                yc = SY0 + 0.012 + k * 0.0075
                cuts.append(R.P("_nser", [(yc - 0.0013, 0.010), (yc + 0.0013, 0.010), (yc + 0.0013, SZ1 - 0.006),
                                          (yc - 0.0013, SZ1 - 0.006)], *xs(sx, shw - 0.0012), M("dark")))
        for yc in (-0.214, -0.196):   # top vent ports in the nose
            w = L.round_poly([(-0.0058, yc - 0.0060), (0.0058, yc - 0.0060), (0.0058, yc + 0.0060),
                              (-0.0058, yc + 0.0060)], 0.002, 2)
            cuts.append(R.T("_vent", w, BZ + 0.006, SZ1 + 0.02, M("dark")))
    else:
        for yc in (-0.118, -0.094):   # two lightening windows over the barrel
            w = L.round_poly([(-0.0062, yc - 0.009), (0.0062, yc - 0.009), (0.0062, yc + 0.009),
                              (-0.0062, yc + 0.009)], 0.002, 2)
            cuts.append(R.T("_lw", w, BZ + 0.004, SZ1 + 0.02, M("dark")))
        for sx in (1, -1):            # coral accent stripe along both flanks
            cuts.append(R.P("_stripe", [(SY0 + 0.012, SZ0 + 0.0085), (SY1 - 0.040, SZ0 + 0.0085),
                                        (SY1 - 0.040, SZ0 + 0.0115), (SY0 + 0.010, SZ0 + 0.0115)],
                            *xs(sx, shw - 0.0007), M("coral")))
    L.boolean(s, cuts)
    R.finish(s, bevel=0.0010, segs=1, angle=30, smooth_angle=32)
    rear = L.box("_rs", -0.0068, 0.0068, SY1 - 0.0085, SY1 - 0.0020, SZ1 - 0.001, SZ1 + SIGHT_H, mat=M("dark"))
    L.boolean(rear, L.box("_notch", -0.0017, 0.0017, SY1 - 0.01, SY1, SZ1 + SIGHT_H - 0.0024, SZ1 + 0.01,
                          mat=M("dark")))
    fp0, fp1 = SPEC["front_post"]
    post = L.box("_fs", -0.0016, 0.0016, fp0, fp1, SZ1 - 0.001, SZ1 + SIGHT_H, mat=M(SPEC["accent"]))
    sights = L.join([rear, post], f"{PFX}_Sights")
    R.finish(sights, bevel=0.0004, segs=1, angle=35)
    L.set_origin(s, (0.0, 0.0, BZ))
    R.parent(sights, s)
    s["travel_m"] = SPEC["travel"]
    s["motion"] = ("translate +Y (glTF -Z) by travel_m on each shot and back; held back on an empty magazine. "
                   "Carries the Optic socket and the iron sights.")
    return s


def build_barrel():
    br = SPEC["barrel_r"]
    front = SY0 + 0.001 if GUN == "mastiff" else -0.192
    b = R.cyl_y(f"{PFX}_Barrel", br, front, -0.020, cz=BZ, segs=20, mat=M("gunmetal"), col=BASE)
    thr = R.lathe("_thr", [(0, 0), (SPEC["thread_r"], 0), (SPEC["thread_r"], abs(SPEC["muzzle"] - front) - 0.0006),
                           (SPEC["thread_r"] - 0.0006, abs(SPEC["muzzle"] - front)), (0, abs(SPEC["muzzle"] - front))],
                  front, -1, cz=BZ, steps=20, mat=M("gunmetal"))
    py0 = -0.082 if GUN == "mastiff" else -0.060
    hood = L.box("_hood", -(br + 0.0010), br + 0.0010, py0 - 0.004, -0.020, BZ - br, BZ + br + 0.0030,
                 mat=M("gunmetal"))
    b = R.union([b, thr, hood], f"{PFX}_Barrel")
    L.boolean(b, R.cyl_y("_bore", SPEC["bore_r"], SPEC["muzzle"] - 0.01, SPEC["muzzle"] + 0.03, cz=BZ, segs=16,
                         mat=M("dark")))
    R.finish(b, bevel=0.0005, segs=1, angle=40, smooth_angle=40)
    return b


# ================================================================================================= frame
def mag_well_cutter(name, z_top, z_bot):
    md, mw = SPEC["mag"]["depth"], SPEC["mag"]["width"]
    w = L.box(name, -(mw / 2 + 0.0006), mw / 2 + 0.0006, MAG_Y - 0.0006, MAG_Y + md + 0.0006, z_bot, z_top,
              mat=M("dark"))
    L.rotate(w, "X", SPEC["rake"], pivot=(0, MAG_Y, MAG_Z))
    return w


def build_frame():
    fhw = SPEC["frame_hw"]
    if GUN == "mastiff":
        # a full-length dust cover tucked behind the slide's nose block
        side = [(SY0 + 0.056, SZ0 + 0.001), (SY1 + 0.002, SZ0 + 0.001), (SY1 + 0.008, SZ0 - 0.004), (SY1, -0.002),
                (-0.084, -0.002), (-0.090, -0.020), (SY0 + 0.056, -0.020)]
        rails_y = (SY0 + 0.060, SY0 + 0.100)
        rz = 0.0
    else:
        # the frame runs forward past the slide as a shroud that wraps the muzzle
        side = [(-0.192, -0.012), (-0.192, 0.030), (-0.182, 0.041), (-0.153, 0.041), (-0.153, SZ0 + 0.001),
                (SY1 + 0.002, SZ0 + 0.001), (SY1 + 0.008, SZ0 - 0.004), (SY1, -0.002), (-0.074, -0.002),
                (-0.082, -0.012)]
        rails_y = (-0.188, -0.158)
        rz = (-0.012 + SZ0) / 2
    f = R.two_view(f"{PFX}_Frame", side, R.crect(fhw, -0.2, 0.2, c_top=0.002, c_bot=0.003), M(SPEC["frame_mat"]),
                   BASE)
    cuts = [L.box("_tslot", -0.0040, 0.0040, -0.054, -0.028, -0.010, SZ0 + 0.002, mat=M("dark")),
            mag_well_cutter("_fwell", MAG_Z + 0.013, -0.03)]
    if GUN == "wren":
        cuts.append(R.cyl_y("_muz", SPEC["barrel_r"] + 0.0012, -0.21, -0.15, cz=BZ, segs=20, mat=M("dark")))
        for sx in (1, -1):    # a sculpted groove sweeping along the shroud
            cuts.append(R.P("_sg", [(-0.188, 0.024), (-0.150, 0.024), (-0.150, 0.026), (-0.186, 0.026)],
                            *xs(sx, fhw - 0.0008), M("coral")))
    L.boolean(f, cuts)
    R.finish(f, bevel=0.0012, segs=1, angle=30, smooth_angle=32)
    sr, sc = R.rail(f"{PFX}_RailSide_R", rails_y[0], rails_y[1], (-fhw, 0, rz), "-X", M(SPEC["frame_mat"]), BASE)
    sl, _ = R.rail(f"{PFX}_RailSide_L", rails_y[0], rails_y[1], (fhw, 0, rz), "+X", M(SPEC["frame_mat"]), BASE)
    return [f, sr, sl], sc, rz


def build_guard():
    if GUN == "mastiff":    # huge squared two-hand guard with a hooked front
        side = [(-0.092, -0.016), (-0.084, -0.016), (-0.084, -0.036), (-0.026, -0.036), (-0.018, -0.018),
                (-0.016, -0.002), (-0.006, -0.002), (-0.008, -0.026), (-0.020, -0.048), (-0.084, -0.048),
                (-0.090, -0.056), (-0.098, -0.052), (-0.098, -0.024)]
        g = R.P(f"{PFX}_TriggerGuard", side, -0.0072, 0.0072, M(SPEC["frame_mat"]), BASE)
    else:                   # rounded, flowing out of the shroud
        outer = L.round_poly([(-0.082, -0.002), (-0.006, -0.002), (-0.012, -0.034), (-0.066, -0.040)], 0.010, 4)
        inner = L.round_poly([(-0.068, -0.006), (-0.018, -0.006), (-0.022, -0.026), (-0.060, -0.030)], 0.006, 4)
        g = R.P(f"{PFX}_TriggerGuard", outer, -0.0062, 0.0062, M(SPEC["frame_mat"]), BASE)
        L.boolean(g, R.P("_in", inner, -0.02, 0.02, M(SPEC["frame_mat"])))
    R.finish(g, bevel=0.0012, segs=1)
    return g


def build_grip():
    gb = SPEC["grip_bot"]
    d = -gb
    rk = RK
    if GUN == "mastiff":    # chunky, near-vertical, flared magazine-well lip
        side = [(-0.012, 0.000), (-0.012 + 0.40 * d * rk, -0.40 * d), (-0.012 + 0.85 * d * rk, -0.85 * d),
                (-0.016 + d * rk, gb + 0.006), (-0.018 + d * rk, gb), (0.058 + d * rk, gb + 0.076 * rk),
                (0.054 + d * rk, gb + 0.076 * rk + 0.010), (0.046, -0.006), (0.049, 0.004), (0.062, 0.012), (0.050, 0.017),
                (0.000, 0.012)]
    else:                   # slim and long, three finger-groove bumps, a sharp beavertail
        side = [(-0.010, 0.000)]
        for k, t in enumerate((0.18, 0.26, 0.34, 0.42, 0.50, 0.58, 0.66, 0.74)):
            side.append((-0.010 + t * d * rk - (0.0035 if k % 2 == 0 else 0.0), -t * d))
        side += [(-0.010 + 0.92 * d * rk, -0.92 * d), (-0.012 + d * rk, gb + 0.004), (-0.010 + d * rk, gb),
                 (0.052 + d * rk, gb + 0.062 * rk), (0.049 + d * rk, gb + 0.062 * rk + 0.008), (0.045, -0.006),
                 (0.048, 0.004), (0.068, 0.014), (0.052, 0.017), (0.000, 0.012)]
    g = R.two_view(f"{PFX}_Grip", side, R.crect(SPEC["grip_hw"], -0.3, 0.3), M(SPEC["grip_mat"]), BASE)
    cuts = [mag_well_cutter("_well", MAG_Z + 0.004, gb - 0.05)]
    pan = [(0.006, -0.020), (0.030, -0.020), (0.030 + 0.06 * rk + 0.004, -0.084), (0.006 + 0.07 * rk, -0.088)]
    for sx in (1, -1):
        cuts.append(R.P("_st", pan, *xs(sx, SPEC["grip_hw"] - 0.0008), M(SPEC["grip_st"])))
    L.boolean(g, cuts)
    R.finish(g, bevel=0.0030, segs=2, angle=28, smooth_angle=35)
    return g


def build_trigger():
    if GUN == "mastiff":
        side = [(-0.0540, 0.004), (-0.0450, 0.004), (-0.0420, -0.010), (-0.0440, -0.024), (-0.0500, -0.028),
                (-0.0520, -0.016), (-0.0535, -0.004)]
        org = (0.0, -0.047, 0.006)
    else:   # flat-faced
        side = [(-0.0420, 0.004), (-0.0360, 0.004), (-0.0350, -0.021), (-0.0410, -0.022), (-0.0420, -0.010)]
        org = (0.0, -0.038, 0.006)
    t = R.P(f"{PFX}_Trigger", side, -0.0028, 0.0028, M(SPEC["accent"]), BASE)
    R.finish(t, bevel=0.0005, segs=1)
    L.set_origin(t, org)
    t["pull_deg"] = 12.0 if GUN == "mastiff" else 8.0
    t["motion"] = "rotate about local X (glTF X) by pull_deg while FIRE is held"
    return t


def build_hammer():
    side = [(0.048, 0.016), (0.057, 0.016), (0.060, 0.034), (0.072, 0.052), (0.070, 0.059), (0.058, 0.054),
            (0.050, 0.038)]
    h = R.P(f"{PFX}_Hammer", side, -0.0048, 0.0048, M(SPEC["accent"]), BASE)
    for k in range(3):
        L.boolean(h, L.box("_hg", -0.01, 0.01, 0.062 + k * 0.0028, 0.0633 + k * 0.0028, 0.046, 0.060,
                           mat=M(SPEC["accent"])))
    R.finish(h, bevel=0.0005, segs=1)
    L.set_origin(h, (0.0, 0.052, 0.018))
    h["cock_deg"] = 55.0
    h["motion"] = ("rotate about local X (glTF X): back (toward +Y / the shooter) by cock_deg to cock, snaps forward "
                   "on the shot")
    return h


def build_smalls():
    out = []
    fhw = SPEC["frame_hw"]
    ss = R.P(f"{PFX}_SlideStop", [(-0.052, SZ0 - 0.004), (-0.020, SZ0 - 0.004), (-0.018, SZ0 + 0.002),
                                  (-0.046, SZ0 + 0.003)], fhw - 0.001, fhw + 0.0022, M(SPEC["accent"]), BASE)
    R.finish(ss, bevel=0.0005, segs=1)
    out.append(ss)
    mr = R.cyl_x(f"{PFX}_MagRelease", 0.0040, SPEC["grip_hw"] - 0.002, SPEC["grip_hw"] + 0.0016, cy=-0.004,
                 cz=-0.012, segs=12, mat=M("gunmetal"), col=BASE)
    R.flat(mr)
    out.append(mr)
    pins = []
    pin_mat = M("brass_trim") if GUN == "mastiff" else M("gunmetal")
    for (yy, zz) in ((-0.030, 0.006), (0.030, 0.008)):
        for sx in (1, -1):
            pins.append(R.cyl_x("_pin", 0.0020, *sorted([sx * (fhw - 0.001), sx * (fhw + 0.0006)]), cy=yy, cz=zz,
                                segs=10, mat=pin_mat))
    if GUN == "mastiff":       # brass grip screws
        for (yy, zz) in ((0.022, -0.030), (0.034, -0.084)):
            for sx in (1, -1):
                pins.append(R.cyl_x("_scr", 0.0030, *sorted([sx * (SPEC["grip_hw"] - 0.0012),
                                                             sx * (SPEC["grip_hw"] + 0.0008)]),
                                    cy=yy, cz=zz, segs=12, mat=pin_mat))
    pn = L.join(pins, f"{PFX}_Pins")
    R.flat(pn)
    out.append(pn)
    return out


# ================================================================================================= main
def main():
    root = L.empty(f"{PFX}_Root", (0, 0, 0), BASE, 0.04, "ARROWS")
    slide = build_slide()
    frame_objs, sc, rz = build_frame()
    base = [slide, build_barrel(), build_guard(), build_grip(), build_trigger()] + frame_objs
    base += [c for c in slide.children]
    if GUN == "mastiff":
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
        parts[key] = R.box_mag(PFX, key, M, COL[f"{PFX}_{key}"], MAG_Y, MAG_Z, mg["depth"], mg["width"], length, cap,
                               cart=mg["cart"], body=SPEC["mag_body"], floor=SPEC["mag_floor"], stagger=mg["stagger"],
                               win_top=0.030, win_bot=0.020, double=mg["double"], rib_top=length + 0.01,
                               rake=SPEC["rake"], floor_bump=bump, ribs=False)
    if GUN == "wren":   # white sleeve on the extended magazine (fills the gap under the grip)
        m = parts["mag_30"]
        top = (MAG_Z - SPEC["grip_bot"]) / math.cos(math.radians(SPEC["rake"])) + 0.002
        sl = R.two_view("WREN_mag_30_Sleeve", [(MAG_Y - 0.004, MAG_Z - top), (MAG_Y + mg["depth"] + 0.004, MAG_Z - top),
                                               (MAG_Y + mg["depth"] + 0.004, MAG_Z - 0.176),
                                               (MAG_Y - 0.004, MAG_Z - 0.176)],
                        R.crect(SPEC["grip_hw"] - 0.0005, -0.3, 0.3, c_bot=0.003), M("white"), COL["WREN_mag_30"])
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
    keep = (f"{PFX}_Trigger", f"{PFX}_Slide", f"{PFX}_Hammer", f"{PFX}_Sights")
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
