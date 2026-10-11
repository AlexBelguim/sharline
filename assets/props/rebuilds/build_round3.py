"""Library props, round 3 (2026-10-11): props for the extraction map's POIs (art/props_audit/ROUND3_LIST.md).

  blender -b --factory-startup -P assets/props/rebuilds/build_round3.py [-- --only id,id]

Same bar and pipeline as round 2 (build_round2.py, DIRECTION_LOG 21): real parts with depth, the v3 palette and
textures, abandoned touches, no text or logos. Every prop: front at -Y, pivot at the base centre on Z = 0 (wall-hung
ones: the back face on Y = 0, mount = wall), metres, its own COL_ volumes, glb + lod1 + collision.json + metadata.json
through build_library.save_prop, and the catalog entry merged in place by id. Lootable props follow
03_LOOT_CONTAINERS: doors ajar 10-15 deg (OPEN_DOOR_n, axis Z, on the real hinge), drawers out 3-5 cm
(OPEN_DRAWER_n), lids cracked 5-10 deg (OPEN_LID_n), each with its COL_ and a LOOT_SLOT_n inside.

Batch 1, office and IT: filing_cabinet_2, filing_cabinet_4, office_desk, office_desk_l, office_pc, pc_tower,
server_rack, server_rack_open, network_cabinet, printer_copier, water_cooler, locker_bank, key_cabinet,
first_aid_cabinet, floor_safe, office_chair.
"""
import json
import math
import random
import sys
from pathlib import Path

import bpy
from mathutils import Matrix, Vector

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(ROOT / "assets/maps/showhome_v3"))
import common as C  # noqa: E402
import build_library as BL  # noqa: E402
import build_rebuilds as RB  # noqa: E402
import build_round2 as R2  # noqa: E402
from build_rebuilds import BOX_FACES, addmat, at, box, colbox, cyl, lathe, obox, prism  # noqa: E402,F401
from build_round2 import join, attach, drawer, sweep, texmat, tube, leaves  # noqa: E402,F401


# ============================================================================================== helpers
def door(parts, hinge, cols, ajar=12.0, n=0, left=True, open_deg=100):
    """A door on a vertical hinge (axis Z through `hinge`), exported ajar. left: the hinge is on the door's -X edge
    (it opens with negative degrees); otherwise on its +X edge (positive)."""
    ob = join(parts, "Door")
    if left:
        ob = BL.movable(ob, str(n), "OPEN_DOOR", tuple(hinge), RB.R, axis="Z", max_deg=0, ajar=-abs(ajar),
                        min_deg=-open_deg)
    else:
        ob = BL.movable(ob, str(n), "OPEN_DOOR", tuple(hinge), RB.R, axis="Z", max_deg=open_deg, ajar=abs(ajar),
                        min_deg=0)
    attach(ob, cols, hinge)
    return ob


def slot(pos, n):
    return BL.slot(RB.R, pos, n)


def office_mats():
    addmat("office_grey", "OfficeGrey", "sheet_metal", "truck_paint_white", (.50, .51, .50), rough=.5)
    addmat("office_putty", "OfficePutty", "sheet_metal", "truck_paint_white", (.55, .52, .45), rough=.5)
    addmat("rack_black", "RackBlack", "sheet_metal", "truck_paint_white", (.055, .058, .065), rough=.5)
    texmat("laminate", "DeskLaminate", "wood_thick", "worn_paint.png", (.62, .58, .50), .6, .8)
    addmat("plastic_dark", "DarkPlastic", "plastic", None, (.045, .047, .052), rough=.45)
    addmat("plastic_cream", "CreamPlastic", "plastic", "truck_paint_white", (.66, .64, .59), rough=.45)
    addmat("key_grey", "KeyGrey", "plastic", None, (.13, .13, .14), rough=.5)
    addmat("smoked_glass", "SmokedGlass", "glass", None, (.10, .12, .13), rough=.1, alpha=.4)
    addmat("screen", "Screen", "glass", None, (.012, .016, .02), rough=.12)
    addmat("screen_crack", "ScreenCrack", "glass", None, (.17, .19, .20), rough=.2)
    addmat("pcb", "CircuitBoard", "plastic", None, (.06, .16, .10), rough=.5)
    addmat("led_teal", "LedTeal", "plastic", None, (.20, .62, .55), rough=.3)
    addmat("led_ochre", "LedOchre", "plastic", None, (.85, .55, .12), rough=.3)
    addmat("paper", "Paper", "fabric", None, (.80, .78, .72), rough=.85)
    addmat("manila", "ManilaFolder", "fabric", None, (.62, .50, .30), rough=.8)
    addmat("folder_green", "GreenFolder", "fabric", None, (.26, .36, .27), rough=.8)
    addmat("chair_fabric", "ChairFabric", "fabric", "fibercement_panel", (.10, .11, .12), rough=.9)
    addmat("safe_green", "SafeGreen", "metal_heavy", "truck_paint_white", (.18, .23, .20), rough=.45)
    addmat("first_aid", "FirstAidWhite", "sheet_metal", "truck_paint_white", (.80, .80, .76), rough=.45)
    addmat("aid_green", "AidGreen", "sheet_metal", None, (.10, .45, .25), rough=.45)
    addmat("water_glass", "BottlePlastic", "plastic", None, (.55, .70, .78), rough=.15, alpha=.35)
    addmat("water", "StaleWater", "water", None, (.30, .45, .42), rough=.1, alpha=.55)
    addmat("bench_top", "BenchTop", "wood_thick", "wood_boards_stained", (1, .95, .9))


def pull_bar(xc, yf, zc, w=.12, mat="steel"):
    """A bar pull on two stand-offs, in front of a face at y = yf (the face looks toward -Y)."""
    parts = [box("Pull", (xc - w / 2, yf - .03, zc - .007), (xc + w / 2, yf - .018, zc + .007), mat, .004)]
    for dx in (-w / 2 + .012, w / 2 - .012):
        parts.append(box("Pull_Post", (xc + dx - .006, yf - .019, zc - .005), (xc + dx + .006, yf, zc + .005), mat, .0))
    return parts


def office_drawer(n, fx, z0, z1, yb, ix, depth, mat, ajar, front_t=.018, folders=0, seed=0, label=True,
                  slot_index=None, pull="bar", lock=False):
    """One drawer: an overlay front (fx = x0, x1) from z0 to z1 in front of y = yb, a body inside ix = (x0, x1)
    reaching `depth` back. Optional hanging folders in its back two-thirds. Returns the OPEN_DRAWER_n."""
    rng = random.Random(seed)
    xc = (fx[0] + fx[1]) / 2
    parts = [box("Drawer_Front", (fx[0], yb - front_t, z0), (fx[1], yb, z1), mat, .004)]
    hz = min((z1 - z0) * .8, .28)
    b0 = z0 + .01
    parts.append(box("Drawer_Bottom", (ix[0] + .012, yb, b0), (ix[1] - .012, yb + depth, b0 + .01), "lining", .0))
    for xa, xb in ((ix[0], ix[0] + .012), (ix[1] - .012, ix[1])):
        parts.append(box("Drawer_Side", (xa, yb, b0), (xb, yb + depth, b0 + hz), mat, .0))
    parts.append(box("Drawer_Back", (ix[0] + .012, yb + depth - .012, b0), (ix[1] - .012, yb + depth, b0 + hz), mat, .0))
    zc = z1 - min(.055, (z1 - z0) * .32)
    if pull == "bar":
        parts += pull_bar(xc, yb - front_t, zc, min(.14, (fx[1] - fx[0]) * .45))
    else:
        # a pressed cup pull: a steel lip under a dark recess
        parts.append(box("Pull_Recess", (xc - .06, yb - front_t - .002, zc - .014), (xc + .06, yb - front_t + .001,
                                                                                    zc + .012), "graphite", .0))
        parts.append(box("Pull_Lip", (xc - .065, yb - front_t - .016, zc - .018), (xc + .065, yb - front_t, zc - .01),
                         "steel", .003))
    if lock:
        parts.append(cyl("Lock", .011, .01, (fx[1] - .045, yb - front_t - .004, z1 - .03), "steel", "Y", 10))
    if label and z1 - z0 > .12:
        lz = zc + .028
        parts.append(box("Label_Frame", (xc - .045, yb - front_t - .004, lz), (xc + .045, yb - front_t, lz + .032),
                         "steel", .0015))
        parts.append(box("Label", (xc - .038, yb - front_t - .005, lz + .005), (xc + .038, yb - front_t - .003,
                                                                                lz + .027), "paper", .0))
    if folders:
        # hanging rails and folders in the back two-thirds (the front third is left for the loot)
        for xa in (ix[0] + .012, ix[1] - .022):
            parts.append(box("File_Rail", (xa, yb + .02, b0 + hz - .012), (xa + .01, yb + depth - .02, b0 + hz - .004),
                             "steel", .0))
        y = yb + depth * .38
        step = (depth * .58) / folders
        for k in range(folders):
            top = b0 + hz - .006 - rng.uniform(0, .03)
            m = rng.choice(("manila", "manila", "folder_green"))
            parts.append(box("Folder", (ix[0] + .022, y, b0 + .01), (ix[1] - .022, y + .006, top), m, .0))
            if rng.random() < .5:
                tx = rng.uniform(ix[0] + .05, ix[1] - .1)
                parts.append(box("Folder_Tab", (tx, y, top), (tx + .05, y + .006, top + .018), m, .0))
            y += step
    cols = [colbox("Drawer_Front", (fx[0], yb - front_t - .02, z0), (fx[1], yb, z1), "sheet_metal"),
            colbox("Drawer_Bottom", (ix[0] + .012, yb, b0), (ix[1] - .012, yb + depth, b0 + .01), "sheet_metal")]
    slot_pos = (xc, yb + min(.12, depth * .25), b0 + .02)
    return drawer(parts, n, ajar, depth * .85, cols, slot_pos, slot_index)


def shell(W, D, z0, H, mat, t=.012, top=True, top_mat=None, inner="lining", phys="sheet_metal", back=True):
    """Sides, back, base and top of a steel cabinet carcass from z0 to H (front open at y = -D/2)."""
    hw, hd = W / 2, D / 2
    box("Side", (-hw, -hd, z0), (-hw + t, hd, H - (t if top else 0)), mat, .003)
    box("Side", (hw - t, -hd, z0), (hw, hd, H - (t if top else 0)), mat, .003)
    if back:
        box("Back", (-hw + t, hd - t, z0), (hw - t, hd, H - (t if top else 0)), mat, .002)
    box("Base", (-hw + t, -hd, z0), (hw - t, hd - t, z0 + t), inner, .002)
    if top:
        box("Top", (-hw - .003, -hd - .003, H - t), (hw + .003, hd + .002, H), top_mat or mat, .004)
    colbox("Side", (-hw, -hd, 0), (-hw + t, hd, H), phys)
    colbox("Side", (hw - t, -hd, 0), (hw, hd, H), phys)
    if back:
        colbox("Back", (-hw + t, hd - t, 0), (hw - t, hd, H), phys)
    colbox("Base", (-hw + t, -hd, 0), (hw - t, hd - t, z0 + t), phys)
    if top:
        colbox("Top", (-hw - .003, -hd - .003, H - t), (hw + .003, hd + .002, H), phys)


def papers(n, area, z, seed, mats=("paper", "paper", "manila")):
    """Loose sheets lying at height z inside area (x0, y0, x1, y1)."""
    rng = random.Random(seed)
    for k in range(n):
        x, y = rng.uniform(area[0], area[2]), rng.uniform(area[1], area[3])
        obox("Sheet", (.21, .297, .002), at((x, y, z + .0015 + k * .0025), rng.uniform(-40, 40)), rng.choice(mats), .0)


# ============================================================================================== batch 1: office and IT
def filing_cabinet(n_drawers, H, ajars, seed):
    """A putty steel filing cabinet: a recessed plinth, overlay drawer fronts with cup pulls and blank label frames,
    hanging folders inside, a lock at the top; the given drawers pulled out (lootable)."""
    W, D = .47, .62
    hw, hd = W / 2, D / 2
    t, P = .012, .045
    box("Plinth", (-hw + .02, -hd + .03, 0), (hw - .02, hd - .02, P), "graphite", .003)
    shell(W, D, P, H, "office_putty", t)
    # rails between the drawer fronts (the face frame), set back behind the fronts
    avail = H - t - P - .006
    hgt = avail / n_drawers
    for k in range(1, n_drawers):
        z = H - t - .003 - k * hgt
        box("Face_Rail", (-hw + t, -hd, z - .006), (hw - t, -hd + .015, z + .003), "office_putty", .0)
    for k in range(n_drawers):
        z1 = H - t - .003 - k * hgt
        z0 = z1 - hgt + .004
        office_drawer(k, (-hw + .004, hw - .004), z0, z1, -hd, (-hw + t + .001, hw - t - .001), D - t - .04,
                      "office_putty", ajars[k], folders=7, seed=seed + k, pull="cup", lock=k == 0)
    papers(2, (-.12, -.15, .12, .15), H, seed)


def build_filing_cabinet_2():
    filing_cabinet(2, .72, [.045, .03], 11)


def build_filing_cabinet_4():
    filing_cabinet(4, 1.32, [.03, .05, .035, .04], 21)


def desk_frame(x0, x1, y0, y1, H, top_t=.028, legs=True):
    """A steel desk frame: square legs on foot bars along Y, a top rail under the top, levelling glides."""
    for x in (x0 + .03, x1 - .03):
        if not legs:
            break
        box("Foot_Bar", (x - .025, y0 + .02, .012), (x + .025, y1 - .02, .045), "graphite", .006, col="sheet_metal")
        for y in (y0 + .06, y1 - .06):
            box("Leg", (x - .02, y - .02, .045), (x + .02, y + .02, H - top_t - .02), "graphite", .004, col="sheet_metal")
            cyl("Glide", .018, .012, (x, y, .006), "plastic_dark", "Z", 10)
        box("Top_Rail", (x - .02, y0 + .04, H - top_t - .035), (x + .02, y1 - .04, H - top_t - .001), "graphite", .004)


def pedestal(x0, x1, y0, y1, z0, z1, heights, ajars, slot0=0, seed=0):
    """A steel drawer pedestal hung from the desk top: carcass and drawers (top first), each OPEN_DRAWER_n."""
    W, D = x1 - x0, y1 - y0
    cx, cy = (x0 + x1) / 2, (y0 + y1) / 2
    t = .012
    box("Ped_Side", (x0, y0, z0), (x0 + t, y1, z1), "office_grey", .003)
    box("Ped_Side", (x1 - t, y0, z0), (x1, y1, z1), "office_grey", .003)
    box("Ped_Back", (x0 + t, y1 - t, z0), (x1 - t, y1, z1), "office_grey", .002)
    box("Ped_Base", (x0 + t, y0, z0), (x1 - t, y1 - t, z0 + t), "lining", .002)
    for x in (x0 + .03, x1 - .03):
        for y in (y0 + .05, y1 - .05):
            cyl("Ped_Glide", .015, z0, (x, y, z0 / 2), "plastic_dark", "Z", 8)
    colbox("Pedestal", (x0, y0 + .03, 0), (x1, y1, z1), "sheet_metal")
    k = (z1 - z0 - t - .004 * len(heights)) / sum(heights)
    z = z1 - .002
    for n, h in enumerate(heights):
        h *= k
        office_drawer(slot0 + n, (x0 + .003, x1 - .003), z - h, z, y0, (x0 + t + .001, x1 - t - .001), D - t - .03,
                      "office_grey", ajars[n], folders=6 if h > .22 else 0, seed=seed + n, label=False)
        z -= h + .004
    return cx, cy


def build_office_desk():
    """A steel-frame PC desk, 1.4 x 0.7 m: a laminate top with a cable grommet, graphite leg frames on foot bars,
    a perforated modesty panel, and a three-drawer pedestal on the right (pencil, box and file drawers; lootable)."""
    W, D, H, tt = 1.40, .70, .74, .028
    hw, hd = W / 2, D / 2
    box("Top", (-hw, -hd, H - tt), (hw, hd, H), "laminate", .006, col="wood_thick")
    box("Top_Edge", (-hw + .002, -hd - .002, H - tt + .004), (hw - .002, -hd + .001, H - .004), "plastic_dark", .0)
    desk_frame(-hw, hw, -hd, hd, H, tt)
    box("Modesty", (-hw + .05, hd - .09, .32), (hw - .05, hd - .08, H - tt - .035), "office_grey", .003,
        col="sheet_metal")
    for k in range(9):
        x = -hw + .2 + k * .125
        box("Modesty_Slot", (x - .035, hd - .0915, .58), (x + .035, hd - .0895, .6), "graphite", .0)
    pedestal(hw - .5, hw - .07, -hd + .03, hd - .1, .04, H - tt - .004, [.10, .14, .30], [.04, .03, .045], seed=31)
    cyl("Grommet", .03, .006, (hw - .12, hd - .1, H + .001), "plastic_dark", "Z", 12)
    papers(3, (-.5, -.2, .1, .15), H, 32)
    lathe("Mug", [(0, H), (.035, H), (.04, H + .09), (.036, H + .09), (.031, H + .006), (0, H + .006)], "plastic_cream",
          12, centre=(-.55, .18))


def build_office_desk_l():
    """An L-shaped desk: a 1.6 x 0.8 m main top along the back and a 0.6 m return down the left side, steel legs, a
    modesty panel, a steel cable tray with a loose cable under the back, and a three-drawer pedestal (lootable)."""
    H, tt = .74, .028
    # main top x -0.8..0.8, y -0.4..0.4; return x -0.8..-0.2, y -1.6..-0.4 (front is -Y)
    box("Top", (-.8, -.4, H - tt), (.8, .4, H), "laminate", .006, col="wood_thick")
    box("Return_Top", (-.8, -1.6, H - tt), (-.2, -.4, H), "laminate", .006, col="wood_thick")
    for x in (.77,):
        box("Foot_Bar", (x - .025, -.38, 0), (x + .025, .38, .045), "graphite", .006, col="sheet_metal")
        for y in (-.34, .34):
            box("Leg", (x - .02, y - .02, .045), (x + .02, y + .02, H - tt - .02), "graphite", .004, col="sheet_metal")
    # the return's outer leg frame (x -0.77) and its far end
    box("Foot_Bar", (-.795, -1.58, 0), (-.745, .38, .045), "graphite", .006, col="sheet_metal")
    for y in (-1.54, .34):
        box("Leg", (-.79, y - .02, .045), (-.75, y + .02, H - tt - .02), "graphite", .004, col="sheet_metal")
    box("Foot_Bar", (-.6, -1.585, 0), (-.2, -1.535, .045), "graphite", .006, col="sheet_metal")
    box("Leg", (-.25, -1.58, .045), (-.21, -1.54, H - tt - .02), "graphite", .004, col="sheet_metal")
    box("Top_Rail", (-.79, -1.56, H - tt - .035), (-.75, .36, H - tt), "graphite", .004)
    box("Top_Rail", (-.75, -1.58, H - tt - .035), (-.21, -1.54, H - tt), "graphite", .004)
    box("Modesty", (-.75, .31, .32), (.75, .32, H - tt - .035), "office_grey", .003, col="sheet_metal")
    # cable tray under the back with a cable hanging out
    box("Tray_Base", (-.6, .2, .6), (.2, .29, .604), "graphite", .0)
    for y0, y1 in ((.2, .204), (.286, .29)):
        box("Tray_Lip", (-.6, y0, .604), (.2, y1, .65), "graphite", .0)
    for x in (-.55, .15):
        box("Tray_Hanger", (x - .01, .2, .65), (x + .01, .29, H - tt), "graphite", .0)
    sweep("Cable", [(-.4, .25, .61), (-.3, .24, .58), (-.2, .2, .4), (-.15, .12, .1), (-.05, .02, .012),
                    (.2, -.1, .012)], .006, "cable", 6)
    pedestal(.27, .7, -.37, .28, .04, H - tt - .004, [.10, .14, .30], [.035, .03, .045], seed=41)
    papers(4, (-.7, -1.3, -.3, -.5), H, 42)
    cyl("Grommet", .03, .006, (-.5, .3, H + .001), "plastic_dark", "Z", 12)


def monitor(x, y, rz=0.0):
    """A flat 24-inch office monitor on a stand: the panel faces -Y, a crack across the screen."""
    m = at((x, y, 0), rz)
    obox("Stand_Base", (.24, .19, .018), m @ Matrix.Translation((0, .03, .009)), "plastic_dark", .006)
    obox("Stand_Neck", (.06, .03, .3), m @ Matrix.Translation((0, .07, .16)) @ Matrix.Rotation(math.radians(-8), 4, "X"),
         "plastic_dark", .008)
    pm = m @ Matrix.Translation((0, .03, .29)) @ Matrix.Rotation(math.radians(-6), 4, "X")
    obox("Panel", (.56, .035, .34), pm, "plastic_dark", .008)
    obox("Panel_Back", (.36, .03, .22), pm @ Matrix.Translation((0, .03, -.02)), "plastic_dark", .015)
    obox("Screen", (.53, .002, .3), pm @ Matrix.Translation((0, -.0185, .012)), "screen", .0)
    ip = (.09, .03)
    shards = [(ip, (ip[0] + L * math.cos(math.radians(a)), ip[1] + L * math.sin(math.radians(a))))
              for a, L in ((10, .12), (75, .07), (140, .1), (200, .15), (255, .08), (310, .11))]
    shards.append(((ip[0] - .147, ip[1] - .026), (ip[0] - .2, ip[1] + .01)))
    for a, b in shards:
        L = math.hypot(b[0] - a[0], b[1] - a[1])
        ang = math.degrees(math.atan2(b[1] - a[1], b[0] - a[0]))
        obox("Crack", (L, .001, .0025), pm @ Matrix.Translation(((a[0] + b[0]) / 2, -.0198, (a[1] + b[1]) / 2 + .012))
             @ Matrix.Rotation(math.radians(-ang), 4, "Y"), "screen_crack", .0)
    C.col_mesh("Monitor", RB.box_corners((.56, .08, .34), pm @ Matrix.Translation((0, .015, 0))), BOX_FACES,
               "plastic").parent = RB.R
    colbox("Monitor_Stand", (x - .12, y - .07, 0), (x + .12, y + .13, .14), "plastic")


def keyboard(x, y, rz=0.0):
    m = at((x, y, 0), rz)
    obox("Keyboard", (.44, .14, .022), m @ Matrix.Translation((0, 0, .011)), "plastic_dark", .006)
    for k in range(5):
        obox("Key_Row", (.40 - (.03 if k == 4 else 0), .02, .006), m @ Matrix.Translation((0, -.05 + k * .025, .024)),
             "key_grey", .002)
    obox("Mouse", (.06, .1, .03), at((x + .32, y + .01, .015), rz + 12), "plastic_dark", .014)


def pc_tower_body(x, y, H=.42, W=.19, D=.42, open_side=False, interior=False):
    """A PC tower standing on (x, y, 0): a steel case, a plastic front with drive bays, vents and a power button."""
    hw, hd = W / 2, D / 2
    for sx in (-1, 1):
        for sy in (-1, 1):
            cyl("Tower_Foot", .012, .012, (x + sx * (hw - .025), y + sy * (hd - .04), .006), "plastic_dark", "Z", 8)
    z0 = .012
    if not open_side:
        box("Case", (x - hw, y - hd + .02, z0), (x + hw, y + hd, z0 + H), "rack_black", .004)
    box("Front", (x - hw, y - hd, z0), (x + hw, y - hd + .022, z0 + H), "plastic_dark", .006)
    for k in range(2):
        z = z0 + H - .06 - k * .05
        box("Drive_Bay", (x - hw + .02, y - hd - .002, z), (x + hw - .02, y - hd + .002, z + .04), "graphite", .0)
    cyl("Power_Button", .012, .006, (x, y - hd - .002, z0 + H - .16), "steel", "Y", 10)
    box("Power_Led", (x - .004, y - hd - .002, z0 + H - .19), (x + .004, y - hd + .001, z0 + H - .185), "led_teal", .0)
    for k in range(6):
        z = z0 + .04 + k * .022
        box("Front_Vent", (x - hw + .03, y - hd - .002, z), (x + hw - .03, y - hd + .001, z + .01), "graphite", .0)
    return z0


def build_office_pc():
    """An office PC on a desk: a cracked flat monitor on its stand, a keyboard and mouse, a black tower standing
    beside the monitor and a cable between them (no loot; pc_tower is the lootable case)."""
    monitor(-.12, .06)
    keyboard(-.14, -.2)
    pc_tower_body(.36, .02, H=.4)
    colbox("Tower", (.36 - .095, .02 - .21, 0), (.36 + .095, .02 + .21, .42), "sheet_metal")
    colbox("Keyboard", (-.36, -.27, 0), (.22, -.13, .03), "plastic")
    sweep("Cable", [(-.12, .14, .2), (-.05, .2, .03), (.15, .2, .005), (.36, .23, .06)], .005, "cable", 6)


def build_pc_tower():
    """A desktop PC tower on the floor with its side panel swung ajar (pc_case, lootable). The open side faces the
    prop's front (-Y); the PC's own front (drive bays, power button, vents) faces +X. A black steel case, a dark
    front bezel; inside a motherboard on the far wall, a cooler, RAM, a graphics card, a power supply and a drive cage,
    with the loot slot on the floor of the case."""
    W, D, H = .2, .44, .44                       # W across Y (the PC's width), D along X (its depth)
    hw, hd = W / 2, D / 2
    t = .008
    for sx in (-1, 1):
        for sy in (-1, 1):
            cyl("Tower_Foot", .012, .012, (sx * (hd - .04), sy * (hw - .025), .006), "plastic_dark", "Z", 8)
    z0 = .012
    xf = hd - .022                               # the case behind the front bezel
    box("Case_Side", (-hd, hw - t, z0), (xf, hw, z0 + H), "office_putty", .003)
    box("Case_Top", (-hd, -hw, z0 + H - t), (xf, hw - t, z0 + H), "office_putty", .003)
    box("Case_Bottom", (-hd, -hw, z0), (xf, hw - t, z0 + t), "office_putty", .003)
    box("Case_Back", (-hd, -hw, z0 + t), (-hd + t, hw - t, z0 + H - t), "office_putty", .002)
    box("Front", (xf, -hw, z0), (hd, hw, z0 + H), "plastic_dark", .006)
    for k in range(2):
        z = z0 + H - .06 - k * .05
        box("Drive_Bay", (hd - .002, -hw + .02, z), (hd + .002, hw - .02, z + .04), "graphite", .0)
    cyl("Power_Button", .012, .006, (hd + .002, 0, z0 + H - .16), "steel", "X", 10)
    box("Power_Led", (hd - .001, -.004, z0 + H - .19), (hd + .002, .004, z0 + H - .185), "led_teal", .0)
    for k in range(6):
        z = z0 + .04 + k * .022
        box("Front_Vent", (hd - .001, -hw + .03, z), (hd + .002, hw - .03, z + .01), "graphite", .0)
    for k in range(4):
        box("Slot_Cover", (-hd - .002, -hw + .04 + k * .028, z0 + .06), (-hd + .002, -hw + .055 + k * .028, z0 + .2),
            "steel", .0)
    # inside, on the far wall
    yw = hw - t
    box("Motherboard", (-hd + .02, yw - .004, z0 + .1), (xf - .1, yw, z0 + H - .03), "pcb", .0)
    box("Cooler", (-.02, yw - .09, z0 + .26), (.07, yw - .004, z0 + .35), "steel", .004)
    for k in range(4):
        box("Ram", (.09 + k * .012, yw - .04, z0 + .24), (.095 + k * .012, yw - .004, z0 + .37), "plastic_dark", .0)
    box("Graphics_Card", (-hd + .03, yw - .09, z0 + .17), (xf - .12, yw - .004, z0 + .2), "plastic_dark", .003)
    box("Psu", (-hd + t, -hw + .01, z0 + t), (-hd + .17, yw, z0 + .1), "graphite", .004)
    box("Drive_Cage", (xf - .14, -hw + .01, z0 + t), (xf, yw, z0 + .14), "steel", .003)
    sweep("Psu_Cable", [(-hd + .17, .0, z0 + .07), (-.02, -.01, z0 + .14), (.0, yw - .03, z0 + .22)], .008, "cable", 6)
    colbox("Case", (-hd, -hw + .002, 0), (hd, hw, z0 + H), "sheet_metal")
    # the side panel on the -Y face, hinged on its back edge (-X)
    parts = [box("Side_Panel", (-hd + .002, -hw - .003, z0 + .002), (xf - .002, -hw + .003, z0 + H - .002),
                 "office_putty", .002),
             box("Panel_Vent", (-.12, -hw - .004, z0 + .16), (.08, -hw - .003, z0 + .36), "graphite", .0)]
    pc = colbox("Side_Panel", (-hd, -hw - .006, z0), (xf, -hw + .003, z0 + H), "sheet_metal")
    door(parts, (-hd + .002, -hw + .003, 0), [pc], ajar=13, n=0, left=True)
    slot((0, -.02, z0 + t + .01), 0)


def rack_frame(W, D, H, closed=True):
    """A 42U rack frame: corner posts, a top with a fan plate, a plinth with levelling feet, 19-inch rails."""
    hw, hd = W / 2, D / 2
    for sx in (-1, 1):
        for sy in (-1, 1):
            box("Post", (sx * hw - (.04 if sx > 0 else 0), sy * hd - (.04 if sy > 0 else 0), .08),
                (sx * hw + (0 if sx > 0 else .04), sy * hd + (0 if sy > 0 else .04), H - .03), "rack_black", .004)
            cyl("Leveller", .022, .03, (sx * (hw - .05), sy * (hd - .06), .015), "steel", "Z", 10)
    box("Plinth", (-hw, -hd, .03), (hw, hd, .08), "rack_black", .004)
    box("Top", (-hw, -hd, H - .03), (hw, hd, H), "rack_black", .006)
    for k in range(2):
        cyl("Fan_Plate", .055, .004, (-.12 + k * .24, .1, H + .001), "graphite", "Z", 14)
    for y in (-hd + .09, hd - .12):
        for sx in (-1, 1):
            box("Rail", (sx * .235 - .012, y, .08), (sx * .235 + .012, y + .025, H - .03), "steel", .0)
    if closed:
        for sx in (-1, 1):
            box("Side_Panel", (sx * hw - (.012 if sx > 0 else 0), -hd + .04, .08),
                (sx * hw + (0 if sx > 0 else .012), hd - .04, H - .03), "rack_black", .003)
        box("Rear_Door", (-hw + .04, hd - .012, .08), (hw - .04, hd, H - .03), "rack_black", .003)


def rack_gear(H, seed, pulled=None, full=True):
    """Servers, a switch, patch panels and a UPS on the rails (bezels in front of the rails at y F); `pulled` slides
    that unit 6 cm out on its rails and leaves a 2U gap above it. full=False: bezels only (a closed rack, where the
    chassis would never be seen). Returns (the top of the stack, the pulled unit's (z0, z1))."""
    rng = random.Random(seed)
    U = .0445
    F = -.43
    z = .12
    kinds = ["ups", "ups", "blank", "server2", "server2", "server1", "server1", "server2", "gap2", "server1",
             "storage", "storage", "storage", "switch", "patch", "blank", "patch", "server1", "server2", "blank"]
    pz = None
    for k, kind in enumerate(kinds):
        u = {"ups": 2, "server2": 2, "server1": 1, "storage": 3, "switch": 1, "patch": 1, "blank": 1, "gap2": 2}[kind]
        h = u * U - .003
        dy = -.06 if pulled == k else 0.0
        y0 = F + dy
        if kind == "gap2":
            pass
        elif kind != "blank":
            depth = {"ups": .6, "server2": .7, "server1": .7, "storage": .7, "switch": .3, "patch": .12}[kind]
            if full or pulled == k:
                box("Chassis", (-.22, y0 + .02, z), (.22, y0 + depth, z + h), "graphite", .003)
            box("Bezel", (-.24, y0, z), (.24, y0 + .02, z + h), "plastic_dark" if kind != "ups" else "rack_black", .003)
            if kind in ("server1", "server2", "storage"):
                nb = 6 if kind == "storage" else 4
                for b in range(nb):
                    bx = -.17 + b * (.3 / (nb - 1))
                    box("Drive", (bx - .022, y0 - .002, z + .006), (bx + .022, y0 + .001, z + min(h - .006, .035)),
                        "graphite", .0)
                if rng.random() < .7:
                    box("Led", (.2, y0 - .002, z + h - .012), (.206, y0 + .001, z + h - .006),
                        rng.choice(("led_teal", "led_ochre")), .0)
            else:
                for b in range(12):
                    bx = -.19 + b * .028
                    box("Port", (bx, y0 - .002, z + .012), (bx + .018, y0 + .001, z + .03), "graphite", .0)
            if pulled == k:
                pz = (z, z + h)
                for sx in (-1, 1):
                    box("Slide_Rail", (sx * .226 - .006, y0 + .02, z + .004), (sx * .226 + .006, F + .66, z + .016),
                        "steel", .0)
        else:
            box("Blank", (-.24, F + .015, z), (.24, F + .02, z + h), "rack_black", .0)
        z += u * U
    box("Shelf", (-.247, F + .02, z), (.247, F + .62, z + .004), "steel", .0)
    if full:
        for dx in (0, .02):
            sweep("Cable_Bundle", [(.21 - dx, -.36, H - .12), (.21 - dx, -.32, H * .6), (.2 - dx, -.34, .2),
                                   (.17 - dx, -.24, .1)], .009, "cable", 6)
    return z, pz


def rack_door(W, D, H, hinge_left=True, with_col=True):
    """The perforated front door: a steel frame with vertical vent slats (the dark interior shows between them), a
    swing handle and a lock."""
    hw, hd = W / 2, D / 2
    y0, y1 = -hd - .02, -hd
    z0, z1 = .085, H - .035
    x0, x1 = -hw + .004, hw - .004
    parts = [box("Door_Frame", (x0, y0, z0), (x0 + .04, y1, z1), "rack_black", .003),
             box("Door_Frame", (x1 - .04, y0, z0), (x1, y1, z1), "rack_black", .003),
             box("Door_Frame", (x0 + .04, y0, z1 - .05), (x1 - .04, y1, z1), "rack_black", .003),
             box("Door_Frame", (x0 + .04, y0, z0), (x1 - .04, y1, z0 + .05), "rack_black", .003)]
    for k in range(4):
        z = z0 + .05 + (k + 1) * (z1 - z0 - .1) / 5
        parts.append(box("Door_Stiffener", (x0 + .04, y0 + .004, z - .012), (x1 - .04, y1, z + .012), "rack_black", .0))
    n = 15
    pitch = (x1 - x0 - .08) / n
    for k in range(n):
        x = x0 + .04 + (k + .5) * pitch
        parts.append(box("Door_Slat", (x - pitch * .32, y0 + .006, z0 + .05), (x + pitch * .32, y1 - .004, z1 - .05),
                         "rack_black", .0))
    hx = x1 - .02 if hinge_left else x0 + .02
    parts.append(box("Door_Handle", (hx - .012, y0 - .03, H * .5 - .1), (hx + .012, y0 - .012, H * .5 + .06), "steel",
                     .004))
    parts.append(box("Handle_Base", (hx - .018, y0 - .012, H * .5 - .12), (hx + .018, y0, H * .5 + .08), "graphite",
                     .003))
    col = colbox("Front_Door", (x0, y0 - .03, z0), (x1, y1, z1), "sheet_metal") if with_col else None
    return parts, col, (x0 if hinge_left else x1, y1, 0)


def build_server_rack():
    """A closed 42U server rack (decor): black frame and side panels, a perforated front door you can see the dark
    servers through, a rear door, levelling feet, fan plates on top."""
    W, D, H = .6, 1.0, 2.0
    rack_frame(W, D, H, closed=True)
    rack_gear(H, 51, full=False)
    rack_door(W, D, H, with_col=False)
    colbox("Rack", (-W / 2, -D / 2 - .03, 0), (W / 2, D / 2, H), "sheet_metal")


def build_server_rack_open():
    """An open 42U rack (pc_case, lootable): the front door swung ajar, no side panel on the +X side, servers, a
    switch, patch panels and a UPS on the rails, one server pulled out on its slides, cable bundles and a dangling
    patch cable. Loot slots on the pulled-out server and on the empty shelf above the gear."""
    W, D, H = .6, 1.0, 2.0
    hw, hd = W / 2, D / 2
    rack_frame(W, D, H, closed=False)
    box("Side_Panel", (-hw, -hd + .04, .08), (-hw + .012, hd - .04, H - .03), "rack_black", .003)
    box("Rear_Door", (-hw + .04, hd - .012, .08), (hw - .04, hd, H - .03), "rack_black", .003)
    top, (pz0, pz1) = rack_gear(H, 52, pulled=7)
    sweep("Patch_Cable", [(-.1, -.45, 1.1), (-.12, -.5, .9), (-.05, -.47, .6), (.02, -.52, .45)], .004, "led_teal", 6)
    colbox("Side", (-hw, -hd, 0), (-hw + .04, hd, H), "sheet_metal")
    colbox("Back", (-hw, hd - .04, 0), (hw, hd, H), "sheet_metal")
    colbox("Side_Posts", (hw - .04, -hd, 0), (hw, hd, H), "sheet_metal")
    colbox("Plinth", (-hw, -hd, 0), (hw, hd, .12), "sheet_metal")
    colbox("Top", (-hw, -hd, H - .03), (hw, hd, H), "sheet_metal")
    colbox("Gear", (-.24, -.43, .12), (.24, .3, top + .004), "sheet_metal")
    colbox("Pulled_Server", (-.24, -.49, pz0), (.24, -.43, pz1), "sheet_metal")
    parts, col, hinge = rack_door(W, D, H)
    door(parts, hinge, [col], ajar=14, n=0, left=True)
    slot((0, -.3, pz1 + .01), 0)
    slot((0, -.15, top + .01), 1)


def build_network_cabinet():
    """A wall-hung 12U network cabinet (electrical_box, lootable): a steel body with vent slots, a glazed door in a
    steel frame swung ajar, a patch panel, a switch with a few lit ports and a loose cable loop inside. Mount: wall
    (the back face on Y = 0)."""
    W, D, H = .6, .45, .64
    hw = W / 2
    y0, y1 = -D, 0.0
    t = .012
    RB.R["mount"] = "wall"
    box("Side", (-hw, y0, 0), (-hw + t, y1, H), "rack_black", .003)
    box("Side", (hw - t, y0, 0), (hw, y1, H), "rack_black", .003)
    box("Back", (-hw + t, y1 - t, 0), (hw - t, y1, H), "rack_black", .002)
    box("Bottom", (-hw + t, y0, 0), (hw - t, y1 - t, t), "rack_black", .002)
    box("Top", (-hw + t, y0, H - t), (hw - t, y1 - t, H), "rack_black", .002)
    for sx in (-1, 1):
        for k in range(5):
            z = .18 + k * .06
            xa, xb = sorted((sx * (hw - .002), sx * (hw + .001)))
            box("Side_Vent", (xa, -.32, z), (xb, -.12, z + .012), "graphite", .0)
    for sx in (-1, 1):
        box("Rail", (sx * .235 - .01, y0 + .06, t), (sx * .235 + .01, y0 + .08, H - t), "steel", .0)
    for z, kind in ((.45, "patch"), (.38, "switch")):
        box("Unit", (-.24, y0 + .06, z), (.24, y0 + (.15 if kind == "patch" else .3), z + .042), "graphite", .003)
        for b in range(12):
            bx = -.2 + b * .03
            box("Port", (bx, y0 + .058, z + .012), (bx + .018, y0 + .061, z + .03),
                "led_ochre" if kind == "switch" and b % 5 == 1 else "plastic_dark", .0)
    for k in range(6):
        x = -.19 + k * .06
        sweep("Patch_Lead", [(x + .009, y0 + .062, .465), (x + .02, y0 + .035, .44), (x + .03, y0 + .03, .415),
                             (x + .039, y0 + .062, .395)], .004, ("led_teal", "led_ochre", "bone")[k % 3], 5)
    for k in range(3):
        box("Roof_Vent", (-.2 + k * .14, -D + .12, H - .001), (-.1 + k * .14, -.12, H + .002), "graphite", .0)
    colbox("Body", (-hw, y0 + .02, 0), (hw, y1, H), "sheet_metal")
    # glazed door, hinged on its -X edge
    dz0, dz1 = .006, H - .006
    x0, x1 = -hw + .002, hw - .002
    yd0, yd1 = y0 - .022, y0
    parts = [box("Door_Frame", (x0, yd0, dz0), (x0 + .04, yd1, dz1), "rack_black", .003),
             box("Door_Frame", (x1 - .04, yd0, dz0), (x1, yd1, dz1), "rack_black", .003),
             box("Door_Frame", (x0 + .04, yd0, dz1 - .04), (x1 - .04, yd1, dz1), "rack_black", .003),
             box("Door_Frame", (x0 + .04, yd0, dz0), (x1 - .04, yd1, dz0 + .04), "rack_black", .003),
             box("Door_Glass", (x0 + .04, yd0 + .008, dz0 + .04), (x1 - .04, yd1 - .008, dz1 - .04), "smoked_glass", .0),
             box("Door_Lock", (x1 - .03, yd0 - .016, H / 2 - .04), (x1 - .012, yd0, H / 2 + .04), "steel", .003)]
    col = colbox("Door", (x0, yd0 - .016, dz0), (x1, yd1, dz1), "glass")
    door(parts, (x0, yd1, 0), [col], ajar=12, n=0, left=True)
    slot((0, y0 + .2, t + .01), 0)


def build_printer_copier():
    """A floor-standing office copier: a base cabinet on casters with two paper trays (the top one pulled out, paper
    inside), the print body with an output bay, a scanner lid propped up over the glass, a tilted control panel with
    a dark screen and blank buttons, a side output tray with a few sheets."""
    W, D = .62, .62
    hw, hd = W / 2, D / 2
    for sx in (-1, 1):
        for sy in (-1, 1):
            cyl("Caster", .025, .03, (sx * (hw - .05), sy * (hd - .05), .025), "plastic_dark", "X", 10)
    box("Base_Lower", (-hw, -hd, .05), (hw, hd, .292), "plastic_cream", .008)
    for sx in (-1, 1):
        box("Base_Side", (sx * hw - (.02 if sx > 0 else 0), -hd, .292), (sx * hw + (0 if sx > 0 else .02), hd, .48),
            "plastic_cream", .004)
    box("Base_Back", (-hw + .02, .2, .292), (hw - .02, hd, .48), "plastic_cream", .004)
    box("Base_Top", (-hw, -hd, .48), (hw, hd, .52), "plastic_cream", .008)
    box("Cavity", (-hw + .02, .19, .292), (hw - .02, .2, .48), "plastic_dark", .0)
    # the lower tray, closed
    box("Tray_Front", (-hw + .02, -hd - .015, .1), (hw - .02, -hd + .002, .27), "plastic_cream", .006)
    box("Tray_Handle", (-.1, -hd - .03, .22), (.1, -hd - .015, .245), "plastic_dark", .004)
    # the upper tray, pulled out 14 cm with its paper
    out = .14
    yf = -hd - out
    box("Tray_Front", (-hw + .02, yf - .015, .3), (hw - .02, yf + .002, .47), "plastic_cream", .006)
    box("Tray_Handle", (-.1, yf - .03, .42), (.1, yf - .015, .445), "plastic_dark", .004)
    box("Tray_Floor", (-hw + .03, yf + .002, .293), (hw - .03, .15, .303), "plastic_dark", .0)
    for sx in (-1, 1):
        box("Tray_Side", (sx * (hw - .03) - (.008 if sx > 0 else 0), yf + .002, .303),
            (sx * (hw - .03) + (0 if sx > 0 else .008), .15, .353), "plastic_dark", .0)
    box("Paper_Stack", (-.15, yf + .03, .303), (.15, .1, .35), "paper", .002)
    box("Body", (-hw, -hd + .02, .52), (hw, hd, .66), "plastic_cream", .008)
    box("Body_Upper", (-hw, -hd + .02, .78), (hw, hd, .9), "plastic_cream", .008)
    box("Body_Back", (-hw, .1, .66), (hw, hd, .78), "plastic_cream", .006)
    box("Body_Side", (hw - .1, -hd + .02, .66), (hw, .1, .78), "plastic_cream", .006)
    box("Exit_Bay", (-hw + .01, -hd + .03, .66), (hw - .1, .1, .662), "plastic_dark", .0)
    papers(2, (-.15, -.12, .05, .0), .662, 71)
    box("Scanner_Glass", (-hw + .04, -hd + .06, .9), (hw - .04, hd - .06, .904), "screen", .0)
    pv = Vector((0, hd - .01, .905))
    lidm = Matrix.Translation(pv) @ Matrix.Rotation(math.radians(-18), 4, "X") @ Matrix.Translation(-pv)
    obox("Scanner_Lid", (W - .02, D - .04, .05), lidm @ Matrix.Translation((0, .01, .93)), "plastic_cream", .008)
    for x in (-.2, .2):
        box("Lid_Hinge", (x - .03, hd - .045, .895), (x + .03, hd - .005, .935), "plastic_dark", .004)
    pm = at((.17, -hd + .02 - .062, .87)) @ Matrix.Rotation(math.radians(25), 4, "X")
    obox("Panel", (.26, .13, .03), pm, "plastic_cream", .006)
    obox("Panel_Screen", (.1, .06, .004), pm @ Matrix.Translation((-.05, 0, .0165)), "screen", .0)
    for k in range(6):
        obox("Panel_Button", (.022, .018, .006), pm @ Matrix.Translation((.04 + (k % 3) * .03, -.025 + (k // 3) * .035,
                                                                           .018)), "plastic_dark", .002)
    box("Side_Tray", (-hw - .2, -.18, .7), (-hw, .18, .71), "plastic_cream", .004)
    papers(3, (-hw - .12, -.06, -hw - .1, .06), .71, 72)
    colbox("Body", (-hw, -hd, 0), (hw, hd, .9), "plastic")
    colbox("Tray", (-hw + .02, yf - .03, .3), (hw - .02, -hd, .47), "plastic")
    colbox("Lid", (-hw, -hd + .02, .9), (hw, hd, .98), "plastic")


def build_water_cooler():
    """A bottle water cooler: a cream cabinet with a recessed tap bay, two taps and a drip grid, a paper-cup tube on
    the side (empty), the 19 l bottle upside down on top with stale water a third up, a cup knocked over on the floor."""
    W, D, H = .31, .33, .95
    hw, hd = W / 2, D / 2
    box("Cabinet", (-hw, -hd, .02), (hw, hd, H), "plastic_cream", .012)
    box("Feet", (-hw + .02, -hd + .02, 0), (hw - .02, hd - .02, .02), "plastic_dark", .004)
    box("Tap_Bay", (-hw + .03, -hd - .001, .72), (hw - .03, -hd + .06, .86), "plastic_dark", .006)
    box("Drip_Grid", (-hw + .04, -hd - .02, .72), (hw - .04, -hd + .04, .735), "steel", .003)
    for x, m in ((-.06, "led_teal"), (.06, "pg_clay")):
        box("Tap", (x - .018, -hd - .03, .79), (x + .018, -hd + .01, .83), m, .008)
    tube("Cup_Tube", (hw + .04, 0, .45), (hw + .04, 0, .7), .04, "plastic_cream", 12)
    box("Cup_Bracket", (hw, -.015, .66), (hw + .01, .015, .69), "plastic_cream", .002)
    lathe("Collar", [(0, H), (.09, H), (.1, H + .03), (0, H + .03)], "plastic_dark", 16)
    bz = H + .03
    prof = [(0, bz), (.03, bz), (.035, bz + .06), (.13, bz + .12), (.135, bz + .2), (.13, bz + .35), (.135, bz + .4),
            (.12, bz + .46), (0, bz + .47)]
    lathe("Bottle", prof, "water_glass", 20)
    lathe("Water", [(0, bz + .005), (.025, bz + .005), (.03, bz + .06), (.125, bz + .12), (.128, bz + .16),
                    (0, bz + .16)], "water", 16)
    lathe("Cup", [(0, 0), (.025, 0), (.035, .09), (0, .09)], "paper", 12).data.transform(
        Matrix.Translation((-.25, -.3, .035)) @ Matrix.Rotation(math.radians(90), 4, "Y") @ Matrix.Translation((0, 0, -.045)))
    colbox("Cabinet", (-hw, -hd, 0), (hw, hd, H + .03), "plastic")
    RB.ngon_prism_col("Bottle", 0, 0, .135, bz, bz + .46, "plastic", 10)


def locker_bank_parts(n, W1, D, H, P, ajars):
    hw = n * W1 / 2
    hd = D / 2
    t = .01
    box("Plinth", (-hw + .02, -hd + .03, 0), (hw - .02, hd - .02, P), "graphite", .003)
    box("Top", (-hw, -hd, H - t), (hw, hd, H), "office_grey", .004)
    box("Back", (-hw + t, hd - t, P), (hw - t, hd, H - t), "office_grey", .002)
    for k in range(n + 1):
        x = -hw + k * W1
        xa, xb = (x, x + t) if k == 0 else ((x - t, x) if k == n else (x - t / 2, x + t / 2))
        box("Divider", (xa, -hd, P), (xb, hd - t, H - t), "office_grey", .002)
        colbox("Divider", (xa, -hd, 0), (xb, hd, H), "sheet_metal")
    colbox("Back", (-hw, hd - t, 0), (hw, hd, H), "sheet_metal")
    colbox("Top", (-hw, -hd, H - t), (hw, hd, H), "sheet_metal")
    for k in range(n):
        x0 = -hw + k * W1 + t / 2
        x1 = x0 + W1 - t
        box("Floor", (x0, -hd, P), (x1, hd - t, P + t), "lining", .002)
        colbox("Floor", (x0, -hd, 0), (x1, hd - t, P + t), "sheet_metal")
        box("Shelf", (x0, -hd + .02, H - .32), (x1, hd - t, H - .305), "office_grey", .002)
        box("Hook_Rail", (x0, hd - .06, H - .36), (x1, hd - .05, H - .35), "steel", .0)
        dx0, dx1 = x0 + .003, x1 - .003
        y0, y1 = -hd - .018, -hd
        z0, z1 = P + .006, H - t - .006
        parts = [box("Door", (dx0, y0, z0), (dx1, y1, z1), "office_grey", .003)]
        for zl in (z1 - .18, z0 + .08):
            for j in range(4):
                parts.append(box("Louvre", (dx0 + .05, y0 - .004, zl + j * .022), (dx1 - .05, y0, zl + j * .022 + .01),
                                 "office_grey", .002))
        parts.append(box("Number_Plate", ((dx0 + dx1) / 2 - .035, y0 - .003, z1 - .27), ((dx0 + dx1) / 2 + .035, y0,
                                                                                          z1 - .23), "bone", .0))
        parts.append(box("Latch", (dx1 - .05, y0 - .025, H * .5 - .06), (dx1 - .03, y0, H * .5 + .06), "steel", .004))
        parts.append(box("Hasp", (dx1 - .045, y0 - .035, H * .5 + .07), (dx1 - .035, y0, H * .5 + .1), "steel", .002))
        col = colbox("Door", (dx0, y0 - .025, z0), (dx1, y1, z1), "sheet_metal")
        door(parts, (dx0, y0, 0), [col], ajar=ajars[k], n=k, left=True)
        slot(((x0 + x1) / 2, -.1, P + t + .01), 2 * k)
        slot(((x0 + x1) / 2, -.05, H - .3), 2 * k + 1)
    return hw, hd


def build_locker_bank():
    """Three steel changing-room lockers (site_locker, lootable): louvred doors each swung ajar on the left hinge, a
    blank number plate, a latch and a hasp, a shelf and a hook rail inside, a jacket left in the middle one and boots
    on its floor; a recessed plinth."""
    W1, D, H, P = .32, .46, 1.82, .1
    locker_bank_parts(3, W1, D, H, P, [11, 14, 10])
    # the jacket and boots in the middle locker
    obox("Jacket", (.24, .1, .5), at((0, .135, H - .6)), "chair_fabric", .03)
    obox("Jacket_Sleeve", (.06, .08, .42), at((-.1, .1, H - .66), 0, 8), "chair_fabric", .02)
    for x in (-.06, .06):
        obox("Boot", (.09, .24, .12), at((x, .07, P + .07)), "rubber", .02)


def build_key_cabinet():
    """A wall key cabinet (filing_cabinet, lootable): a steel box with its door ajar on the left hinge, hook rows inside
    with a few keys on coloured tags, a lock. Mount: wall."""
    W, D, H = .38, .08, .46
    hw = W / 2
    y0, y1 = -D, 0.0
    t = .008
    RB.R["mount"] = "wall"
    box("Side", (-hw, y0, 0), (-hw + t, y1, H), "office_grey", .002)
    box("Side", (hw - t, y0, 0), (hw, y1, H), "office_grey", .002)
    box("Top", (-hw + t, y0, H - t), (hw - t, y1, H), "office_grey", .002)
    box("Bottom", (-hw + t, y0, 0), (hw - t, y1, t), "office_grey", .002)
    box("Back", (-hw + t, y1 - t, t), (hw - t, y1, H - t), "lining", .0)
    rng = random.Random(81)
    tags = ("ochre", "led_teal", "pg_clay", "bone")
    for r in range(4):
        z = H - .07 - r * .095
        box("Hook_Strip", (-hw + .02, y1 - t - .004, z - .006), (hw - .02, y1 - t, z + .006), "steel", .0)
        for c in range(4):
            x = -hw + .07 + c * .08
            box("Hook", (x - .002, y1 - t - .025, z - .002), (x + .002, y1 - t - .004, z + .002), "steel", .0)
            if rng.random() < .45:
                box("Key", (x - .006, y1 - t - .022, z - .045), (x + .006, y1 - t - .018, z - .004), "steel", .001)
                box("Key_Tag", (x - .01, y1 - t - .016, z - .07), (x + .01, y1 - t - .012, z - .035),
                    rng.choice(tags), .001)
    colbox("Body", (-hw, y0, 0), (hw, y1, H), "sheet_metal")
    parts = [box("Door", (-hw + .002, y0 - .012, .002), (hw - .002, y0, H - .002), "office_grey", .003),
             box("Lock", (hw - .04, y0 - .02, H / 2 - .02), (hw - .025, y0 - .012, H / 2 + .02), "steel", .002)]
    col = colbox("Door", (-hw, y0 - .02, 0), (hw, y0, H), "sheet_metal")
    door(parts, (-hw + .002, y0, 0), [col], ajar=13, n=0, left=True)
    slot((0, y0 + .04, t + .01), 0)


def build_first_aid_cabinet():
    """A white wall first-aid cabinet (medical, lootable) with a green cross on the door (never a red one), the door
    ajar, two shelves with boxes and bottles inside. Mount: wall."""
    W, D, H = .42, .16, .5
    hw = W / 2
    y0, y1 = -D, 0.0
    t = .01
    RB.R["mount"] = "wall"
    box("Side", (-hw, y0, 0), (-hw + t, y1, H), "first_aid", .003)
    box("Side", (hw - t, y0, 0), (hw, y1, H), "first_aid", .003)
    box("Top", (-hw + t, y0, H - t), (hw - t, y1, H), "first_aid", .003)
    box("Bottom", (-hw + t, y0, 0), (hw - t, y1, t), "first_aid", .003)
    box("Back", (-hw + t, y1 - t, t), (hw - t, y1, H - t), "first_aid", .0)
    box("Shelf", (-hw + t, y0 + .01, .24), (hw - t, y1 - t, .25), "first_aid", .0)
    box("Pack", (-.15, -.12, t), (-.03, -.03, .1), "first_aid", .004)
    box("Pack", (.02, -.1, .25), (.16, -.03, .33), "bone", .004)
    for k in range(3):
        lathe("Bottle", [(0, 0), (.022, 0), (.022, .08), (.01, .095), (.01, .11), (0, .11)], "led_teal" if k else "bone",
              10, centre=(-.12 + k * .055, -.07)).data.transform(Matrix.Translation((0, 0, .25)))
    colbox("Body", (-hw, y0, 0), (hw, y1, H), "sheet_metal")
    parts = [box("Door", (-hw + .002, y0 - .016, .002), (hw - .002, y0, H - .002), "first_aid", .004),
             box("Cross_V", (-.035, y0 - .019, H / 2 - .11), (.035, y0 - .016, H / 2 + .11), "aid_green", .0),
             box("Cross_H", (-.11, y0 - .019, H / 2 - .035), (-.035, y0 - .016, H / 2 + .035), "aid_green", .0),
             box("Cross_H", (.035, y0 - .019, H / 2 - .035), (.11, y0 - .016, H / 2 + .035), "aid_green", .0),
             box("Catch", (hw - .04, y0 - .028, H / 2 - .03), (hw - .025, y0 - .016, H / 2 + .03), "steel", .002)]
    col = colbox("Door", (-hw, y0 - .028, 0), (hw, y0, H), "sheet_metal")
    door(parts, (-hw + .002, y0, 0), [col], ajar=12, n=0, left=True)
    slot((.05, y0 + .07, t + .005), 0)
    slot((-.08, y0 + .07, .255), 1)


def build_floor_safe():
    """A small floor safe (safe, lootable): a thick green-steel body on feet, a heavy door ajar on two barrel hinges,
    a dial and a three-spoke handle wheel, a shelf inside."""
    W, D, H = .46, .46, .56
    hw, hd = W / 2, D / 2
    t = .05
    fy = -hd + .05                       # the body's front face; the door slab sits in front of it
    for sx in (-1, 1):
        for sy in (-1, 1):
            box("Foot", (sx * (hw - .05) - .025, sy * (hd - .05) - .025, 0), (sx * (hw - .05) + .025,
                                                                             sy * (hd - .05) + .025, .03), "graphite", .004)
    z0 = .03
    box("Side", (-hw, fy, z0), (-hw + t, hd, z0 + H), "safe_green", .01)
    box("Side", (hw - t, fy, z0), (hw, hd, z0 + H), "safe_green", .01)
    box("Back", (-hw + t, hd - t, z0), (hw - t, hd, z0 + H), "safe_green", .006)
    box("Top", (-hw + t, fy, z0 + H - t), (hw - t, hd - t, z0 + H), "safe_green", .006)
    box("Bottom", (-hw + t, fy, z0), (hw - t, hd - t, z0 + t), "safe_green", .006)
    box("Inner", (-hw + t, fy + .04, z0 + t), (hw - t, hd - t, z0 + t + .004), "lining", .0)
    box("Shelf", (-hw + t, fy + .06, z0 + .28), (hw - t, hd - t, z0 + .29), "steel", .0)
    for z in (z0 + .1, z0 + H - .12):
        cyl("Hinge_Barrel", .018, .07, (-hw - .006, fy, z), "steel", "Z", 10)
    colbox("Side", (-hw, fy, 0), (-hw + t, hd, z0 + H), "metal_heavy")
    colbox("Side", (hw - t, fy, 0), (hw, hd, z0 + H), "metal_heavy")
    colbox("Back", (-hw + t, hd - t, 0), (hw - t, hd, z0 + H), "metal_heavy")
    colbox("Top", (-hw + t, fy, z0 + H - t), (hw - t, hd - t, z0 + H), "metal_heavy")
    colbox("Bottom", (-hw + t, fy, 0), (hw - t, hd - t, z0 + t), "metal_heavy")
    # the door: a thick slab in front of the body and a stepped plug that fills the opening
    y0 = -hd
    parts = [box("Door", (-hw + .004, y0, z0 + .004), (hw - .004, fy - .001, z0 + H - .004), "safe_green", .01),
             box("Door_Plug", (-hw + t + .004, fy - .001, z0 + t + .004), (hw - t - .004, fy + .04, z0 + H - t - .004),
                 "graphite", .004)]
    cx, cz = .04, z0 + H * .58
    parts.append(cyl("Dial", .045, .02, (cx - .12, y0 - .01, cz), "graphite", "Y", 18, .003))
    parts.append(cyl("Dial_Ring", .052, .006, (cx - .12, y0 - .002, cz), "steel", "Y", 18))
    parts.append(cyl("Wheel_Hub", .02, .03, (cx + .06, y0 - .015, cz - .1), "steel", "Y", 10))
    for k in range(3):
        a = math.radians(90 + k * 120)
        b = Vector((cx + .06 + .07 * math.cos(a), y0 - .03, cz - .1 + .07 * math.sin(a)))
        parts.append(tube("Wheel_Spoke", (cx + .06, y0 - .03, cz - .1), tuple(b), .007, "steel", 6))
        knob = lathe("Spoke_Knob", [(0, -.012), (.012, -.012), (.012, .012), (0, .012)], "plastic_dark", 8)
        knob.data.transform(Matrix.Translation(b) @ Matrix.Rotation(math.radians(90), 4, "X"))
        parts.append(knob)
    col = colbox("Door", (-hw, y0 - .04, z0), (hw, fy, z0 + H), "metal_heavy")
    door(parts, (-hw - .006, fy, 0), [col], ajar=12, n=0, left=True)
    slot((0, .02, z0 + t + .01), 0)
    slot((0, .02, z0 + .3), 1)


def build_office_chair():
    """A swivel office chair left turned and reclined: a five-star base on casters, a gas lift in a shroud, a padded
    seat and back on a steel spine, two T armrests."""
    for k in range(5):
        a = math.radians(18 + k * 72)
        e = Vector((.31 * math.cos(a), .31 * math.sin(a), .085))
        tube("Star_Leg", (0, 0, .11), tuple(e), .022, "plastic_dark", 8)
        box("Caster_Fork", (e.x - .02, e.y - .02, .05), (e.x + .02, e.y + .02, .085), "plastic_dark", .004)
        cyl("Caster", .028, .03, (0, 0, 0), "plastic_dark", "X", 12, mtx=at((e.x + .01, e.y, .028), math.degrees(a)))
    cyl("Hub", .05, .06, (0, 0, .11), "plastic_dark", "Z", 14)
    cyl("Gas_Lift", .022, .26, (0, 0, .27), "steel", "Z", 12)
    cyl("Shroud", .032, .14, (0, 0, .2), "plastic_dark", "Z", 12)
    m = at((0, 0, 0), 24)
    obox("Seat_Plate", (.3, .3, .04), m @ Matrix.Translation((0, 0, .41)), "plastic_dark", .01)
    obox("Seat", (.48, .46, .08), m @ Matrix.Translation((0, -.01, .47)), "chair_fabric", .035)
    back = m @ Matrix.Translation((0, .24, .44)) @ Matrix.Rotation(math.radians(-14), 4, "X")
    R2.bar("Spine", tuple(m @ Vector((0, .12, .42))), tuple(back @ Vector((0, .04, .32))), .05, "plastic_dark")
    obox("Back", (.44, .07, .5), back @ Matrix.Translation((0, 0, .46)), "chair_fabric", .03)
    for sx in (-1, 1):
        obox("Arm_Post", (.03, .05, .2), m @ Matrix.Translation((sx * .25, .04, .55)), "plastic_dark", .008)
        obox("Arm_Pad", (.07, .25, .03), m @ Matrix.Translation((sx * .25, .0, .66)), "plastic_dark", .012)
    tips = [(.33 * math.cos(math.radians(18 + k * 72)), .33 * math.sin(math.radians(18 + k * 72))) for k in range(5)]
    vs = [(x, y, 0) for x, y in tips] + [(x, y, .12) for x, y in tips]
    fs = [(4, 3, 2, 1, 0), (5, 6, 7, 8, 9)] + [(k, (k + 1) % 5, 5 + (k + 1) % 5, 5 + k) for k in range(5)]
    C.col_mesh("Base", vs, fs, "plastic").parent = RB.R
    C.col_mesh("Seat", RB.box_corners((.5, .48, .14), m @ Matrix.Translation((0, 0, .46))), BOX_FACES, "fabric").parent = RB.R
    C.col_mesh("Back", RB.box_corners((.46, .08, .52), back @ Matrix.Translation((0, 0, .46))), BOX_FACES,
               "fabric").parent = RB.R


# ============================================================================================== driver
SPECS = {
    # id: (category, builder, container, size, tags, note)
    "filing_cabinet_2": ("containers", build_filing_cabinet_2, "filing_cabinet", "medium", ("office",),
                         "2-drawer steel filing cabinet"),
    "filing_cabinet_4": ("containers", build_filing_cabinet_4, "filing_cabinet", "large", ("office",),
                         "4-drawer steel filing cabinet"),
    "office_desk": ("containers", build_office_desk, "filing_cabinet", "medium", ("office",),
                    "steel-frame PC desk with a drawer pedestal"),
    "office_desk_l": ("containers", build_office_desk_l, "filing_cabinet", "large", ("office",),
                      "L-shaped desk with a drawer pedestal"),
    "office_pc": ("furniture", build_office_pc, None, None, ("office", "electronics"), "office PC: monitor, tower, keyboard"),
    "pc_tower": ("containers", build_pc_tower, "pc_case", "small", ("office", "electronics"),
                 "PC tower with its side panel ajar"),
    "server_rack": ("furniture", build_server_rack, None, None, ("office", "electronics"), "closed 42U server rack"),
    "server_rack_open": ("containers", build_server_rack_open, "pc_case", "large", ("office", "electronics"),
                         "open 42U server rack, door ajar"),
    "network_cabinet": ("containers", build_network_cabinet, "electrical_box", "small", ("office", "electronics"),
                        "wall-hung network cabinet"),
    "printer_copier": ("furniture", build_printer_copier, None, None, ("office",), "floor-standing office copier"),
    "water_cooler": ("furniture", build_water_cooler, None, None, ("office",), "bottle water cooler"),
    "locker_bank": ("containers", build_locker_bank, "site_locker", "large", ("office",), "three steel lockers"),
    "key_cabinet": ("containers", build_key_cabinet, "filing_cabinet", "small", ("office",), "wall key cabinet"),
    "first_aid_cabinet": ("containers", build_first_aid_cabinet, "medical", "small", ("office",),
                          "wall first-aid cabinet (green cross)"),
    "floor_safe": ("containers", build_floor_safe, "safe", "small", ("office",), "small floor safe"),
    "office_chair": ("furniture", build_office_chair, None, None, ("office",), "swivel office chair"),
}


def main():
    argv = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
    only = set(argv[argv.index("--only") + 1].split(",")) if "--only" in argv else None
    done = []
    for pid, (cat, fn, container, size, tags, note) in SPECS.items():
        if only and pid not in only:
            continue
        RB.begin(pid, cat, container, size or "medium")
        RB.R["rebuilt"] = "2026-10-11 round 3 (art/props_audit/ROUND3_LIST.md), assets/props/rebuilds/build_round3.py"
        R2.common_mats()
        R2.play_mats()
        R2.street_mats()
        office_mats()
        R2.FOL_NAMES.clear()
        fn()
        RB.merge_static(keep=set(R2.FOL_NAMES))
        source = "original procedural, round 3 2026-10-11 (assets/props/rebuilds/build_round3.py): " + note
        entry = RB.save(pid, cat, source, container)
        for t in tags + ("extraction",):
            if t not in entry["tags"]:
                entry["tags"].append(t)
        if "mount" in RB.R.keys():
            entry["mount"] = RB.R["mount"]
        if R2.FOL_NAMES:
            entry["foliage_volumes"] = sorted(R2.FOL_NAMES)
        C.write(ROOT / "assets/props" / cat / pid / "metadata.json", entry)
        done.append(entry)
        print("ROUND3", pid, entry["triangles"], "tris", entry["collision_volumes"], "volumes",
              [round(v, 2) for v in entry["size_m"]], flush=True)
    RB.merge_catalog(done)
    print("ROUND3_DONE", len(done), flush=True)


if __name__ == "__main__":
    main()
