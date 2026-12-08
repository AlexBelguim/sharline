"""LF-3 "LANTERNFISH" - energy beam rifle (DIRECTION_LOG 52: "an energy beam rifle"). Re-runnable build from an
empty scene.

Run (CPU only, through the host agent):
  node F:/git/host-agent/tools/with-slot.mjs --cpu --label "new guns models" -- \
      "C:/Program Files/Blender Foundation/Blender 5.2/blender.exe" -b --factory-startup --python-exit-code 1 \
      -P build_lanternfish.py -- [--no-export]
Outputs (this folder): lanternfish.blend, lanternfish_base.glb/.fbx, lanternfish_base_lod1.glb,
LANTERN_cell_std/_hc.glb/.fbx (the power cells = the Mag part), LANTERN_stock_std.glb/.fbx, sockets.json,
tri_counts.json; game copies in game/assets/models/weapons/lanternfish/. Preview renders:
art/mocks/new_guns/render_new_guns.py (ink and cel, CPU Cycles + Freestyle).

Lore: the robot players' own colony tech, a prototype. A beam is focused through a lens of "rime glass" (the glass
halo shields are grown from), so it burns through halo shields; it fires a continuous beam and builds heat.

Design (original, ink-and-cel flat colours: bone main, charcoal details, teal glow):
  - A smooth, rounded bone RECEIVER with a top rail and a charcoal flank inset; a charcoal pistol grip, a teal trigger.
  - A long bone upper SHROUD over the emitter tube, with charcoal HEAT FINS along both sides of its front half and a
    glowing COIL strip in a groove under the fins on both sides, plus three glowing coil rings in the open collar
    behind the lens. A charcoal HANDGUARD under the shroud carries the under rail and the side rails.
  - The VENT HOOD (LANTERN_Vents) caps the fin section; it lifts +Z by stroke_m on overheat and shows the slotted vent.
  - The LANTERN at the front: an octagonal charcoal cage (two rings, four bars) round a faceted teal crystal lens
    (LANTERN_Lens). The beam leaves at the crystal's front facet (the Muzzle socket).
  - The power CELL (the Mag part) is slung horizontally under the receiver, forward of the trigger guard, in a cradle
    (a rear contact block and a front hoop): an octagonal charcoal battery with a gunmetal terminal at the back, a
    bone pull cap at the front and a charge window on both sides with 8 glowing segments (min_rounds like the
    Bison's shells; the game shows a coarse level). The high-capacity cell is longer with a deep booster block.
Glow parts (LANTERN_Coil, LANTERN_Lens, the cell segments) wear their OWN material named exactly LANTERN_glow:
flat light teal and NOT emissive in the export; the game drives the emissive from the heat / charge.
Axes: muzzle -Y, Z up, origin = pistol-grip hand position, beam axis z 0.058, cell axis z -0.016.
Shooter's RIGHT = -X, LEFT = +X.
"""
import json
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "round5"))
import r5lib as R  # noqa: E402
from r5lib import L, bc, bpy  # noqa: E402

PREFIX = "LANTERN"
OUT = HERE
TEXOUT = os.path.join(OUT, "textures")
GAME_SUB = "lanternfish"
BZ = 0.058                      # beam axis
RCV_FRONT, RCV_REAR = -0.205, 0.062
RCV_TOP, RCV_HW = 0.097, 0.024
SH_FRONT, SH_BOT, SH_TOP, SH_HW = -0.530, 0.028, 0.090, 0.024
FIN = (-0.272, -0.502)          # fin section (and the vent hood over it)
HG_BOT, HG_TOP, HG_HW, HG_FRONT = 0.006, 0.034, 0.022, -0.505
CELL_Z = -0.016
CELL_R = 0.021                  # octagon circumradius (flat sides at +-0.0194)
CELL_Y0 = -0.094                # cell rear face = the Mag socket
HOOP = (-0.200, -0.188)
LENS_RING_R = (0.047, 0.036)    # lantern cage octagon (outer, inner circumradius)
CAGE = (-0.646, -0.544)         # front ring face .. rear ring face
MUZZLE_Y = -0.660
STOCK_SOCKET = (0.0, RCV_REAR, 0.054)
MAG_SOCKET = (0.0, CELL_Y0, CELL_Z)
VENT_STROKE = 0.016
TRIGGER_PULL = 10.0

FLAT = {   # key -> (surface, linear colour, rough, metal): flat colours, no detail textures (ink and cel)
    "bone": ("Bone", (0.62, 0.59, 0.52), 0.55, 0.0),
    "bone_dark": ("BoneShade", (0.42, 0.40, 0.355), 0.60, 0.0),
    "charcoal": ("Charcoal", (0.040, 0.043, 0.052), 0.58, 0.10),
    "slate": ("Slate", (0.080, 0.098, 0.120), 0.50, 0.20),
    "gunmetal": ("Gunmetal", (0.13, 0.135, 0.14), 0.35, 0.80),
    "dark": ("Dark", (0.018, 0.019, 0.024), 0.70, 0.0),
    "teal": ("Teal", (0.0, 0.42, 0.37), 0.45, 0.05),
    "rubber": ("Rubber", (0.028, 0.030, 0.034), 0.85, 0.0),
}
GLOW_COL = (0.36, 0.92, 0.84)   # flat light teal


class FlatMats:
    """Flat glTF materials M_<TAG>_<Surface>, plus '<TAG>_glow' (exact name; the game sets its emissive)."""

    def __init__(self, tag):
        self.tag = tag
        self.m = {}
        self.reps = {}

    def __call__(self, key):
        if key in self.m:
            return self.m[key]
        if key == "glow":
            mat = L.gl_material(f"{self.tag}_glow", GLOW_COL, rough=0.25, metal=0.0)
        else:
            surf, col, rough, metal = FLAT[key]
            mat = L.gl_material(f"M_{self.tag}_{surf}", col, rough=rough, metal=metal)
        self.m[key] = mat
        return mat


bc.reset_scene()
COL = {k: bc.collection(k) for k in ("LANTERN_Base", "LANTERN_cell_std", "LANTERN_cell_hc", "LANTERN_stock_std")}
BASE = COL["LANTERN_Base"]
M = FlatMats(PREFIX)


def log(*a):
    print("[lanternfish]", *a, flush=True)


def xs(sx, inner, outer=0.08):
    return (inner, outer) if sx > 0 else (-outer, -inner)


def rp(pts, radii, segs=4):
    return L.round_poly(pts, 0.0, segs, radii=radii)


def octagon(r, cx=0.0, cz=0.0, phase=None):
    return R.poly_n(r, 8, cx, cz, phase)


# ================================================================================================= base
def build_receiver():
    side = rp([(RCV_FRONT, HG_BOT), (RCV_FRONT, SH_TOP), (RCV_FRONT + 0.020, RCV_TOP), (0.016, RCV_TOP),
               (RCV_REAR, 0.082), (RCV_REAR, 0.026), (0.034, 0.000), (-0.080, 0.000), (-0.094, HG_BOT)],
              [0.0, 0.004, 0.010, 0.030, 0.012, 0.022, 0.012, 0.004, 0.004])
    sec = rp([(-RCV_HW, -0.06), (RCV_HW, -0.06), (RCV_HW, RCV_TOP), (-RCV_HW, RCV_TOP)], [0, 0, 0.013, 0.013])
    rc = R.two_view("LANTERN_Receiver", side, sec, M("bone"), BASE)
    pan = rp([(-0.172, 0.036), (-0.040, 0.036), (-0.016, 0.054), (-0.016, 0.078), (-0.150, 0.078),
              (-0.172, 0.064)], [0.008, 0.010, 0.010, 0.008, 0.010, 0.008])
    cuts = []
    for sx in (1, -1):
        cuts.append(R.P("_pan", pan, *xs(sx, RCV_HW - 0.0016), M("charcoal")))
        # a slim seam line along the body
        cuts.append(R.P("_seam", [(RCV_FRONT - 0.01, 0.0215), (0.040, 0.0215), (0.040, 0.0235),
                                  (RCV_FRONT - 0.01, 0.0235)], *xs(sx, RCV_HW - 0.0009), M("dark")))
    cuts.append(L.box("_tslot", -0.0045, 0.0045, -0.054, -0.030, -0.01, 0.012, mat=M("dark")))
    L.boolean(rc, cuts)
    R.finish(rc, bevel=0.0016, segs=1, angle=30, smooth_angle=34)
    # teal status pips on the flank inset (charge / heat lights), both sides; plain teal (not glow)
    pips = []
    for sx in (1, -1):
        for k in range(3):
            pips.append(R.cyl_x("_pip", 0.0032, *sorted([sx * (RCV_HW - 0.0020), sx * (RCV_HW + 0.0004)]),
                                cy=-0.150 + k * 0.012, cz=0.066, segs=10, mat=M("teal")))
    pp = L.join(pips, "LANTERN_Pips")
    R.flat(pp)
    return [rc, pp]


def build_shroud():
    sec = rp([(-SH_HW, SH_BOT), (SH_HW, SH_BOT), (SH_HW, SH_TOP), (-SH_HW, SH_TOP)], [0.006, 0.006, 0.014, 0.014])
    side = rp([(RCV_FRONT + 0.004, SH_BOT), (RCV_FRONT + 0.004, SH_TOP), (SH_FRONT, SH_TOP - 0.003),
               (SH_FRONT, SH_BOT + 0.004)], [0, 0, 0.012, 0.010], segs=4)
    sh = R.two_view("LANTERN_Shroud", side, sec, M("bone"), BASE)
    cuts = []
    for sx in (1, -1):   # the coil groove under the fins
        cuts.append(R.P("_grv", [(SH_FRONT + 0.012, 0.036), (RCV_FRONT - 0.010, 0.036), (RCV_FRONT - 0.010, 0.047),
                                 (SH_FRONT + 0.012, 0.047)], *xs(sx, SH_HW - 0.0035), M("dark")))
    for k in range(9):   # vent slots on top, under the hood
        yc = FIN[0] - 0.012 - k * 0.0245
        cuts.append(R.T("_vent", L.stadium_pts(0.034, 0.0085, segs=4, cx=0.0, cy=yc), SH_TOP - 0.010, SH_TOP + 0.01,
                        M("dark")))
    L.boolean(sh, cuts)
    R.finish(sh, bevel=0.0012, segs=1, angle=30, smooth_angle=34)
    # heat fins: charcoal plates along both sides of the front half
    fins = []
    n = 10
    pitch = (FIN[0] - FIN[1] - 0.012) / (n - 1)
    for k in range(n):
        yc = FIN[0] - 0.006 - k * pitch
        prof = rp([(yc - 0.0034, 0.051), (yc + 0.0034, 0.051), (yc + 0.0034, 0.085), (yc - 0.0034, 0.085)],
                  [0.0, 0.0, 0.0012, 0.0012], segs=2)
        for sx in (1, -1):
            fins.append(R.P("_fin", prof, *xs(sx, SH_HW - 0.003, 0.0355), M("charcoal")))
    # a charcoal spine under the fins (the fins stand on it)
    for sx in (1, -1):
        fins.append(R.P("_spine", [(FIN[1], 0.048), (FIN[0], 0.048), (FIN[0], 0.052), (FIN[1], 0.052)],
                        *xs(sx, SH_HW - 0.003, 0.0300), M("charcoal")))
    fn = L.join(fins, "LANTERN_Fins")
    R.finish(fn, bevel=0.0006, segs=1, angle=35)
    return [sh, fn]


def build_vents():
    """The vent hood over the fin section: an inverted U that lifts +Z on overheat (one node)."""
    o = [(-0.0405, 0.081), (-0.0405, 0.094), (-0.030, 0.0995), (0.030, 0.0995), (0.0405, 0.094), (0.0405, 0.081),
         (0.0362, 0.081), (0.0362, SH_TOP), (-0.0362, SH_TOP), (-0.0362, 0.081)]
    hood = R.S("LANTERN_Vents", o, FIN[1] - 0.004, FIN[0] + 0.004, M("bone"))
    # a few shallow lines across the top so the hood reads as a separate plate
    cuts = []
    for k in range(4):
        yc = FIN[0] - 0.040 - k * 0.050
        cuts.append(L.box("_ln", -0.032, 0.032, yc - 0.0012, yc + 0.0012, 0.0985, 0.11, mat=M("charcoal")))
    L.boolean(hood, cuts)
    R.finish(hood, bevel=0.0010, segs=1, angle=30)
    L.set_origin(hood, (0.0, (FIN[0] + FIN[1]) / 2, SH_TOP))
    hood["stroke_m"] = VENT_STROKE
    hood["motion"] = ("translate +Z (glTF +Y) by stroke_m to open the vent slots while the gun is overheated, then "
                      "back down when it has cooled")
    return hood


def build_coil():
    parts = []
    for sx in (1, -1):   # the glowing strip in the groove, both sides
        parts.append(R.P("_strip", rp([(SH_FRONT + 0.016, 0.0378), (RCV_FRONT - 0.014, 0.0378),
                                       (RCV_FRONT - 0.014, 0.0452), (SH_FRONT + 0.016, 0.0452)],
                                      [0.002, 0.002, 0.002, 0.002], segs=2),
                         *xs(sx, SH_HW - 0.0050, SH_HW - 0.0012), M("glow")))
    for k in range(3):   # coil rings in the open collar behind the lantern
        y = SH_FRONT - 0.0030 - k * 0.0045
        parts.append(R.cyl_y("_ring", 0.0235, y - 0.0014, y + 0.0014, cz=BZ, segs=16, mat=M("glow")))
    c = L.join(parts, "LANTERN_Coil")
    R.flat(c, 40)
    c["glow"] = "emissive set at runtime from the heat (material LANTERN_glow)"
    return c


def build_lantern():
    """The octagonal cage (charcoal rings, bone bars) and its core collar."""
    ro, ri = LENS_RING_R
    ph = math.pi / 8 + math.pi / 2
    out = []
    rings = []
    for (y0, y1, mk) in ((CAGE[0], CAGE[0] + 0.012, "bone"), (CAGE[1] - 0.013, CAGE[1], "charcoal")):
        rings.append(L.tube("_ring", octagon(ro, 0, BZ, ph), octagon(ri, 0, BZ, ph), "Y", y0, y1, mat=M(mk)))
    # the rear ring closes onto a charcoal core (the emitter base) behind the crystal
    core = R.cyl_y("_core", 0.0200, CAGE[1] - 0.004, SH_FRONT + 0.002, cz=BZ, segs=16, mat=M("charcoal"))
    back = R.S("_back", octagon(ri + 0.001, 0, BZ, ph), CAGE[1] - 0.006, CAGE[1] + 0.0005, M("charcoal"))
    cage = R.union(rings + [core, back], "LANTERN_LensHousing")
    R.finish(cage, bevel=0.0012, segs=1, angle=30)
    out.append(cage)
    bars = []
    rb = (ro + ri) / 2
    for k in range(4):
        a = math.radians(45 + 90 * k)
        bars.append(R.cyl_y("_bar", 0.0042, CAGE[0] + 0.006, CAGE[1] - 0.006, cx=rb * math.cos(a),
                            cz=BZ + rb * math.sin(a), segs=8, mat=M("charcoal")))
    br = L.join(bars, "LANTERN_CageBars")
    R.flat(br, 40)
    out.append(br)
    return out


def build_lens():
    ph = math.pi / 2          # a vertex on top: the crystal's facets sit 22.5 deg off the cage's flats
    # a cut gem: a short rear pyramid, a belt, a long front taper ending in a small flat facet (the beam's exit)
    secs = [(CAGE[1] - 0.004, octagon(0.012, 0, BZ, ph)), (CAGE[1] - 0.022, octagon(0.0315, 0, BZ, ph)),
            (CAGE[1] - 0.054, octagon(0.0315, 0, BZ, ph)), (CAGE[0] + 0.006, octagon(0.0165, 0, BZ, ph)),
            (MUZZLE_Y, octagon(0.0070, 0, BZ, ph))]
    ln = L.loft("LANTERN_Lens", secs, "Y", BASE, M("glow"))
    R.flat(ln, 10)
    L.set_origin(ln, (0.0, (CAGE[0] + CAGE[1]) / 2, BZ))
    ln["glow"] = "rime glass emitter; emissive set at runtime from the heat (material LANTERN_glow)"
    return ln


def build_handguard():
    side = rp([(RCV_FRONT + 0.004, HG_BOT), (RCV_FRONT + 0.004, HG_TOP), (HG_FRONT, HG_TOP), (HG_FRONT, 0.022),
               (HG_FRONT + 0.018, HG_BOT)], [0, 0, 0.004, 0.010, 0.010])
    hg = R.two_view("LANTERN_Handguard", side, R.crect(HG_HW, -0.1, 0.2, c_bot=0.0045), M("charcoal"), BASE)
    # three bone grip pads per side (organic dimples the fingers sit in)
    adds = []
    for sx in (1, -1):
        for k in range(3):
            yc = -0.255 - k * 0.026
            adds.append(R.P("_pad", L.stadium_pts(0.018, 0.010, segs=4, cx=yc, cy=0.020), *xs(sx, HG_HW - 0.0012),
                            M("slate")))
    L.boolean(hg, adds)
    R.finish(hg, bevel=0.0012, segs=1, angle=30, smooth_angle=34)
    ur, uc = R.rail("LANTERN_RailUnder", -0.440, -0.315, (0, 0, HG_BOT), "-Z", M("charcoal"), BASE)
    rz = 0.023
    sr, sc = R.rail("LANTERN_RailSide_R", -0.497, -0.437, (-HG_HW, 0, rz), "-X", M("charcoal"), BASE)
    sl, _ = R.rail("LANTERN_RailSide_L", -0.497, -0.437, (HG_HW, 0, rz), "+X", M("charcoal"), BASE)
    return [hg, ur, sr, sl], uc, sc, rz


def build_cell_well():
    ph = math.pi / 8 + math.pi / 2
    blk_side = rp([(CELL_Y0, CELL_Z - 0.022), (CELL_Y0 + 0.014, CELL_Z - 0.022), (CELL_Y0 + 0.016, HG_BOT + 0.002),
                   (CELL_Y0, HG_BOT + 0.002)], [0.004, 0.006, 0, 0])
    blk = R.two_view("LANTERN_CellWell", blk_side, R.crect(0.0215, -0.1, 0.1, c_bot=0.004), M("charcoal"), BASE)
    hoop = L.tube("_hoop", octagon(CELL_R + 0.0055, 0, CELL_Z, ph), octagon(CELL_R + 0.0008, 0, CELL_Z, ph), "Y",
                  HOOP[0], HOOP[1], mat=M("charcoal"))
    hang = L.box("_hang", -0.011, 0.011, HOOP[0], HOOP[1], CELL_Z + CELL_R, HG_BOT + 0.002, mat=M("charcoal"))
    well = R.union([blk, hoop, hang], "LANTERN_CellWell")
    # contacts: two gunmetal studs on the block face
    L.boolean(well, R.cyl_y("_c", 0.0040, CELL_Y0 - 0.002, CELL_Y0 + 0.003, cz=CELL_Z, segs=12, mat=M("gunmetal")))
    R.finish(well, bevel=0.0010, segs=1, angle=30)
    return well


def build_guard():
    side = rp([(-0.074, -0.002), (-0.064, -0.002), (-0.064, -0.024), (-0.022, -0.024), (-0.016, -0.010),
               (-0.014, -0.002), (-0.006, -0.002), (-0.008, -0.022), (-0.020, -0.036), (-0.066, -0.036),
               (-0.076, -0.026)], [0, 0, 0.004, 0.006, 0, 0, 0, 0.006, 0.010, 0.010, 0.006])
    g = R.P("LANTERN_TriggerGuard", side, -0.0072, 0.0072, M("charcoal"), BASE)
    R.finish(g, bevel=0.0012, segs=1)
    return g


def build_grip():
    side = rp([(-0.024, 0.000), (-0.017, -0.030), (-0.021, -0.046), (-0.012, -0.062), (-0.004, -0.096),
               (-0.010, -0.110), (0.040, -0.116), (0.038, -0.102), (0.030, -0.054), (0.028, -0.012),
               (0.040, 0.004), (0.046, 0.010), (0.022, 0.012), (-0.012, 0.010)],
              [0, 0.008, 0.006, 0.010, 0.006, 0.004, 0.006, 0.010, 0.014, 0.008, 0.008, 0, 0, 0])
    sec = rp([(-0.0160, -0.2), (0.0160, -0.2), (0.0160, 0.2), (-0.0160, 0.2)], [0.006] * 4)
    g = R.two_view("LANTERN_Grip", side, sec, M("charcoal"), BASE)
    pan = rp([(-0.004, -0.022), (0.022, -0.022), (0.024, -0.084), (0.004, -0.090), (-0.002, -0.062)],
             [0.004] * 5, segs=2)
    L.boolean(g, [R.P("_st", pan, *xs(1, 0.0150), M("slate")), R.P("_st", pan, *xs(-1, 0.0150), M("slate"))])
    R.finish(g, bevel=0.0030, segs=2, angle=28, smooth_angle=35)
    return g


def build_trigger():
    side = [(-0.0465, 0.004), (-0.0380, 0.004), (-0.0355, -0.008), (-0.0370, -0.020), (-0.0425, -0.024),
            (-0.0440, -0.015), (-0.0455, -0.006)]
    t = R.P("LANTERN_Trigger", side, -0.003, 0.003, M("teal"), BASE)
    R.finish(t, bevel=0.0006, segs=1)
    L.set_origin(t, (0.0, -0.042, 0.006))
    t["pull_deg"] = TRIGGER_PULL
    t["motion"] = "rotate about local X (glTF X) by pull_deg while FIRE is held"
    return t


def build_rails():
    top, tc = R.rail("LANTERN_RailTop", RCV_FRONT + 0.012, 0.010, (0, 0, RCV_TOP), "+Z", M("charcoal"), BASE)
    return top, tc


def build_smalls():
    out = []
    sel = R.P("LANTERN_Selector", rp([(-0.010, 0.030), (0.012, 0.030), (0.012, 0.040), (-0.010, 0.040)],
                                     [0.004] * 4, segs=2), RCV_HW - 0.002, RCV_HW + 0.0022, M("teal"), BASE)
    R.finish(sel, bevel=0.0005, segs=1)
    out.append(sel)
    pins = []
    for (yy, zz) in ((-0.030, 0.010), (0.040, 0.018), (-0.186, 0.016)):
        for sx in (1, -1):
            pins.append(R.cyl_x("_pin", 0.0026, *sorted([sx * (RCV_HW - 0.0030), sx * (RCV_HW + 0.0006)]), cy=yy,
                                cz=zz, segs=10, mat=M("gunmetal")))
    pn = L.join(pins, "LANTERN_Pins")
    R.flat(pn)
    out.append(pn)
    return out


# ================================================================================================= cells
def build_cell(key, cap, col, hc):
    """A power cell along -Y from the Mag socket (its rear face): octagonal charcoal body, gunmetal terminal, bone pull
    cap, a charge window on both flat sides with 8 glowing segments (00 at the back: the last to go out)."""
    ph = math.pi / 8 + math.pi / 2
    flat_x = CELL_R * math.cos(math.radians(22.5))
    body_end = CELL_Y0 - (0.200 if hc else 0.128)
    parts = []
    body = R.S(f"LANTERN_{key}", octagon(CELL_R, 0, CELL_Z, ph), body_end, CELL_Y0 - 0.008, M("charcoal"), col)
    term = R.S("_term", octagon(CELL_R - 0.004, 0, CELL_Z, ph), CELL_Y0 - 0.009, CELL_Y0 - 0.0005, M("gunmetal"))
    parts.append(term)
    if hc:
        # the booster: deeper below the axis, forward of the hoop
        pts = [(x, z if z >= CELL_Z else z - 0.013) for (x, z) in octagon(CELL_R + 0.002, 0, CELL_Z, ph)]
        boost = R.S("_boost", pts, body_end, HOOP[0] - 0.003, M("charcoal"))
        band = R.S("_band", [(x * 1.03, CELL_Z + (z - CELL_Z) * 1.03) for (x, z) in pts], HOOP[0] - 0.030,
                   HOOP[0] - 0.020, M("teal"))
        parts += [boost, band]
    cap_y = body_end
    capb = R.S("_cap", octagon(CELL_R - 0.002 + (0.002 if hc else 0), 0, CELL_Z, ph), cap_y - 0.010, cap_y + 0.001,
               M("bone"))
    tab = L.box("_tab", -0.008, 0.008, cap_y - 0.016, cap_y - 0.004, CELL_Z - 0.006, CELL_Z + 0.006, mat=M("bone"))
    parts += [capb, tab]
    body = R.union([body] + parts, f"LANTERN_{key}")
    # charge window: a recess on both flat sides
    w0, w1 = CELL_Y0 - 0.012, CELL_Y0 - 0.090
    cuts = []
    win = rp([(w1, CELL_Z - 0.0078), (w0, CELL_Z - 0.0078), (w0, CELL_Z + 0.0078), (w1, CELL_Z + 0.0078)],
             [0.002] * 4, segs=2)
    for sx in (1, -1):
        cuts.append(R.P("_win", win, *xs(sx, flat_x - 0.0032), M("dark")))
    L.boolean(body, cuts)
    R.finish(body, bevel=0.0010, segs=1, angle=30, smooth_angle=34)
    stack = R.empty(f"LANTERN_{key}_Stack", MAG_SOCKET, col, 0.01)
    stack["capacity"] = cap
    stack["segments"] = 8
    stack["rule"] = ("Each child LANTERN_<cell>_Stack_NN is one charge segment in the window (NN = 00 at the back: "
                     "the last to go out). Show it while the charge (rounds_in_mag) >= its min_rounds.")
    nodes = []
    seg_pitch = (w0 - w1 - 0.002) / 8
    for i in range(8):
        y_hi = w0 - 0.0015 - i * seg_pitch
        y_lo = y_hi - seg_pitch + 0.0022
        s = L.box(f"LANTERN_{key}_Stack_{i:02d}", -(flat_x - 0.0018), flat_x - 0.0018, y_lo, y_hi,
                  CELL_Z - 0.0062, CELL_Z + 0.0062, col=col, mat=M("glow"))
        R.flat(s, 30)
        L.set_origin(s, (0.0, (y_lo + y_hi) / 2, CELL_Z))
        s["min_rounds"] = int(math.ceil((i + 1) * cap / 8))
        s["round_index"] = i
        nodes.append(s)
    L.set_origin(body, MAG_SOCKET)
    for s in nodes:
        R.parent(s, stack)
    R.parent(stack, body)
    body["capacity"] = cap
    body["kind"] = "power cell (the Mag part): a charge window with 8 segments, a coarse level"
    return body


# ================================================================================================= stock
def build_stock(col):
    """An organic bone stock: a swept top comb, a big rounded thumbhole-like window, a teal spacer, a charcoal pad."""
    y0, z = STOCK_SOCKET[1], STOCK_SOCKET[2]
    side = rp([(y0, z - 0.030), (y0, z + 0.026), (y0 + 0.060, z + 0.030), (y0 + 0.236, z + 0.024),
               (y0 + 0.240, z - 0.108), (y0 + 0.212, z - 0.110), (y0 + 0.110, z - 0.060), (y0 + 0.040, z - 0.034)],
              [0.002, 0.004, 0.030, 0.010, 0.010, 0.014, 0.040, 0.020], segs=5)
    sec = R.crect(0.0150, z - 0.2, z + 0.031, c_top=0.0065)
    st = R.two_view("LANTERN_stock_std", side, sec, M("bone"), col)
    hole = rp([(y0 + 0.070, z + 0.004), (y0 + 0.196, z + 0.004), (y0 + 0.206, z - 0.074), (y0 + 0.176, z - 0.076),
               (y0 + 0.110, z - 0.040), (y0 + 0.070, z - 0.020)], [0.012, 0.014, 0.012, 0.014, 0.020, 0.010], segs=5)
    cuts = [R.P("_hole", hole, -0.05, 0.05, M("bone_dark"))]
    for sx in (1, -1):
        cuts.append(R.P("_ln", [(y0 + 0.010, z + 0.012), (y0 + 0.050, z + 0.016), (y0 + 0.050, z + 0.018),
                                (y0 + 0.010, z + 0.014)], *xs(sx, 0.0140), M("charcoal")))
    L.boolean(st, cuts)
    R.finish(st, bevel=0.0022, segs=2, angle=30, smooth_angle=36)
    sp = R.two_view("LANTERN_stock_std_Spacer", rp([(y0 + 0.238, z - 0.110), (y0 + 0.246, z - 0.110),
                                                     (y0 + 0.246, z + 0.024), (y0 + 0.238, z + 0.024)],
                                                    [0.004, 0.004, 0.004, 0.004], segs=2),
                    R.crect(0.0156, -0.4, 0.4), M("teal"), col)
    R.finish(sp, bevel=0.0007, segs=1)
    pad = R.two_view("LANTERN_stock_std_Pad", rp([(y0 + 0.245, z - 0.114), (y0 + 0.266, z - 0.112),
                                                   (y0 + 0.268, z + 0.022), (y0 + 0.245, z + 0.028)],
                                                  [0.004, 0.008, 0.008, 0.004], segs=3),
                     R.crect(0.0166, -0.4, 0.4, c_top=0.004, c_bot=0.004), M("rubber"), col)
    R.finish(pad, bevel=0.0018, segs=2, angle=30)
    return st, [sp, pad]


# ================================================================================================= main
def main():
    root = L.empty("LANTERN_Root", (0, 0, 0), BASE, 0.05, "ARROWS")
    base = build_receiver()
    base += build_shroud()
    vents = build_vents()
    base.append(vents)
    base.append(build_coil())
    base += build_lantern()
    base.append(build_lens())
    hg_objs, uc, sc, rz = build_handguard()
    base += hg_objs
    base += [build_cell_well(), build_guard(), build_grip(), build_trigger()]
    top, tc = build_rails()
    base.append(top)
    base += build_smalls()
    log("base")
    for o in base:
        R.to_col(o, BASE)
        R.parent(o, root)
    us = R.nearest(uc, -0.378)
    sockets = {
        "LANTERN_SOCKET_Optic": (0.0, R.nearest(tc, -0.070), RCV_TOP + R.RAIL_H),
        "LANTERN_SOCKET_Stock": STOCK_SOCKET,
        "LANTERN_SOCKET_Mag": MAG_SOCKET,
        "LANTERN_SOCKET_Under": (0.0, us, HG_BOT - R.RAIL_H),
        "LANTERN_SOCKET_Side_R": (-(HG_HW + R.RAIL_H), sum(sc) / len(sc), rz),
        "LANTERN_SOCKET_Side_L": (HG_HW + R.RAIL_H, sum(sc) / len(sc), rz),
        "LANTERN_SOCKET_Muzzle": (0.0, MUZZLE_Y, BZ),
        "LANTERN_SOCKET_LeftHand": (0.0, us, HG_BOT - R.RAIL_H),
    }
    socks = []
    for nm, loc in sockets.items():
        e = R.empty(nm, loc, BASE)
        R.parent(e, root)
        socks.append(e)
    R.write_sockets(os.path.join(OUT, "sockets.json"), sockets)
    parts = {"cell_std": build_cell("cell_std", 60, COL["LANTERN_cell_std"], False),
             "cell_hc": build_cell("cell_hc", 90, COL["LANTERN_cell_hc"], True)}
    st, kids = build_stock(COL["LANTERN_stock_std"])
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
    stats["default_total"] = stats["base"] + stats["cell_std"] + stats["stock_std"]
    per = {o.name: R.tri_count([o]) for o in base_m}
    bad = R.mesh_report(base_m + [o for m in parts.values() for o in R.descendants(m)])
    log("TRIS", stats, "issues:", bad or "none")
    mn, mx = bc.world_bounds(base_m + R.descendants(parts["cell_std"]) + R.descendants(parts["stock_std"]))
    log("BOUNDS", tuple(round(v, 4) for v in mn), tuple(round(v, 4) for v in mx))
    if R.FLAG.get("--no-export"):
        return
    allb = [root] + base + socks
    R.export_set(os.path.join(OUT, "lanternfish_base"), allb)
    R.copy_to_game(os.path.join(OUT, "lanternfish_base.glb"), GAME_SUB)
    for key, m in parts.items():
        R.copy_to_game(R.export_part(os.path.join(OUT, f"LANTERN_{key}"), m), GAME_SUB)
    bpy.context.view_layer.layer_collection.children["LANTERN_cell_hc"].hide_viewport = True
    R.save_blend(os.path.join(OUT, "lanternfish.blend"), TEXOUT)
    kept = R.make_lod1(base, ratio=0.45, keep=("LANTERN_Trigger", "LANTERN_Vents", "LANTERN_Coil", "LANTERN_Lens"))
    stats["base_lod1"] = R.tri_count(kept)
    R.export_set(os.path.join(OUT, "lanternfish_base_lod1"), [root] + kept + socks, fbx=False)
    R.copy_to_game(os.path.join(OUT, "lanternfish_base_lod1.glb"), GAME_SUB)
    with open(os.path.join(OUT, "tri_counts.json"), "w") as f:
        json.dump({"groups": stats, "objects": per}, f, indent=2)
    log("TRIS final", stats)
    if bad:
        raise SystemExit(1)


main()
