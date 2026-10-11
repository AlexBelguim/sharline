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
from build_round2 import join, attach, drawer, sweep, texmat, tube, leaves, bar  # noqa: E402,F401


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


# ============================================================================================== batch 2: power
def power_mats():
    addmat("genset_green", "GensetGreen", "sheet_metal", "truck_paint_white", (.30, .40, .32), rough=.55)
    addmat("genset_frame", "GensetFrame", "sheet_metal", "truck_paint_white", (.15, .17, .16), rough=.55)
    addmat("tyre", "Tyre", "plastic", None, (.03, .03, .032), rough=.9)
    addmat("engine", "EngineGrey", "metal_heavy", None, (.20, .21, .22), rough=.5, metal=.3)
    addmat("dirt_streak", "DirtStreak", "sheet_metal", None, (.36, .33, .27), rough=.9)
    addmat("rust", "RustStreak", "sheet_metal", None, (.33, .17, .08), rough=.85)
    addmat("jerry_red", "JerryRed", "sheet_metal", "truck_paint_white", (.55, .11, .07), rough=.5)
    addmat("jerry_olive", "JerryOlive", "sheet_metal", "truck_paint_white", (.25, .30, .17), rough=.55)
    addmat("footing", "FootingConcrete", "concrete", "concrete_smooth", (.85, .83, .78))
    addmat("oil_stain", "OilStain", "concrete", None, (.06, .06, .055), rough=.4)


def wheel(x, y, zc, r, w, flat=0.0):
    """A trailer wheel turning about Y: a tyre with rounded shoulders, a steel rim and a hub (flat: the tyre's
    bottom pressed flat by that much)."""
    tyre = cyl("Tyre", r, w, (x, y, zc), "tyre", "Y", 20, .03)
    if flat:
        for v in tyre.data.vertices:
            if v.co.z < zc - r + flat:
                v.co.z = zc - r + flat
    cyl("Rim", r * .6, w + .01, (x, y, zc), "steel", "Y", 16, .006)
    cyl("Hub", r * .2, w + .04, (x, y, zc), "graphite", "Y", 10, .004)


def streak(x, top, low, w, yface, mat="dirt_streak", sign=-1):
    """A dirt or rust run down a face in the XZ plane at y = yface (sign: the side it sits on)."""
    pts = [(x - w, top), (x + w, top), (x + w * .45, low + .06), (x, low), (x - w * .45, low + .06)]
    a, b = sorted((yface + sign * .0004, yface + sign * .0016))
    return prism("Streak", pts, "Y", a, b, mat)


def louvre_bank(x0, x1, z0, z1, y, n, mat, sign=-1, depth=.05):
    """Angled louvre blades in an opening of the XZ plane at y (blades along X), a dark plate behind them."""
    a, b = sorted((y - sign * depth, y - sign * (depth + .004)))
    box("Louvre_Back", (x0, a, z0), (x1, b, z1), "graphite", .0)
    for k in range(n):
        z = z0 + (k + .5) * (z1 - z0) / n
        m = Matrix.Translation(((x0 + x1) / 2, y - sign * depth / 2, z)) @ Matrix.Rotation(math.radians(sign * 40), 4, "X")
        obox("Louvre", (x1 - x0, .005, (z1 - z0) / n * 1.25), m, mat, .0)
    for x in (x0, x1):
        box("Louvre_Jamb", (x - .01, min(y, y - sign * depth), z0), (x + .01, max(y, y - sign * depth), z1), mat, .0)


def build_generator_site():
    """A towable site generator (new): a worksite-yellow acoustic canopy on a two-wheel trailer chassis with an A-frame
    drawbar, a tow eye and a jockey wheel, wind-down rear stands, mudguards, intake louvres along the back, a radiator
    grille at the rear end, an exhaust stack with a rain cap and a lifting frame on the roof. Abandoned: the service
    door hangs wide open on the engine and alternator, one tyre is flat, rust and dirt runs, leaves on the roof."""
    power_mats()
    zr = .44
    for y in (-.42, .42):
        box("Chassis_Rail", (-1.05, y - .04, zr), (1.05, y + .04, zr + .1), "genset_frame", .006)
    for x in (-.95, .1, .95):
        box("Cross_Member", (x - .04, -.38, zr), (x + .04, .38, zr + .1), "genset_frame", .006)
    box("Axle", (.06, -.66, .26), (.14, .66, .34), "graphite", .006)
    for sy in (-1, 1):
        box("Spring_Hanger", (.0, sy * .42 - .03, .3), (.2, sy * .42 + .03, zr), "graphite", .004)
        wheel(.1, sy * .72, .3, .3, .17, flat=.04 if sy > 0 else 0.0)
        arc_o = [(.1 + .37 * math.cos(math.radians(a)), .3 + .37 * math.sin(math.radians(a))) for a in range(15, 166, 15)]
        arc_i = [(.1 + .35 * math.cos(math.radians(a)), .3 + .35 * math.sin(math.radians(a))) for a in range(165, 14, -15)]
        y0, y1 = sorted((sy * .62, sy * .82))
        prism("Mudguard", arc_o + arc_i, "Y", y0, y1, "genset_frame", .0)
        box("Guard_Bracket", (.08, min(sy * .46, sy * .62), .62), (.12, max(sy * .46, sy * .62), .66), "graphite", .0)
    for sy in (-1, 1):
        bar("Drawbar", (-1.0, sy * .4, zr + .05), (-1.95, 0, zr + .05), .07, "genset_frame")
    box("Hitch", (-2.1, -.05, zr), (-1.9, .05, zr + .1), "steel", .006)
    sweep("Tow_Eye", [(-2.17 + .06 * math.cos(2 * math.pi * k / 12), .06 * math.sin(2 * math.pi * k / 12), zr + .05)
                      for k in range(12)], .016, "steel", 6, closed=True, caps=False)
    cyl("Jockey_Tube", .03, .62, (-1.62, -.14, .41), "steel", "Z", 10)
    box("Jockey_Clamp", (-1.67, -.19, zr - .01), (-1.57, -.09, zr + .11), "graphite", .004)
    cyl("Jockey_Wheel", .08, .05, (-1.62, -.14, .08), "tyre", "Y", 14, .01)
    for dy in (-.04, .04):
        box("Jockey_Fork", (-1.635, -.14 + dy - .006, .08), (-1.605, -.14 + dy + .006, .12), "steel", .0)
    box("Jockey_Fork_Top", (-1.64, -.19, .12), (-1.6, -.09, .14), "steel", .0)
    tube("Jockey_Crank", (-1.62, -.14, .72), (-1.62, -.3, .72), .012, "steel", 6)
    for y in (-.36, .36):
        cyl("Rear_Stand", .025, zr - .02, (.98, y, zr / 2 + .01), "steel", "Z", 8)
        box("Stand_Foot", (.92, y - .06, 0), (1.04, y + .06, .02), "steel", .002)
    colbox("Chassis", (-1.05, -.46, zr), (1.05, .46, zr + .1), "sheet_metal")
    beam_col = R2.beam_col
    for sy in (-1, 1):
        beam_col("Drawbar", (-1.0, sy * .4, zr + .05), (-1.95, 0, zr + .05), .07, "sheet_metal")
        colbox("Wheel", (-.2, sy * .72 - .09, 0), (.4, sy * .72 + .09, .6), "plastic")
    # the canopy
    z0, z1 = zr + .18, 1.42
    box("Skid", (-1.0, -.47, zr + .1), (1.0, .47, z0), "genset_frame", .006)
    box("Floor", (-.98, -.44, z0), (.98, .44, z0 + .02), "graphite", .0)
    t = .02
    dx0, dx1, dz0, dz1 = -.65, .25, z0 + .08, z1 - .08
    box("Front_Wall", (-1.0, -.46, z0), (dx0, -.46 + t, z1), "yellow", .004)
    box("Front_Wall", (dx1, -.46, z0), (1.0, -.46 + t, z1), "yellow", .004)
    box("Front_Wall", (dx0, -.46, z0), (dx1, -.46 + t, dz0), "yellow", .002)
    box("Front_Wall", (dx0, -.46, dz1), (dx1, -.46 + t, z1), "yellow", .002)
    for xa, xb, za, zb in ((-1.0, -.8, z0, z1), (.7, 1.0, z0, z1), (-.8, .7, z0, .8), (-.8, .7, 1.25, z1)):
        box("Back_Wall", (xa, .46 - t, za), (xb, .46, zb), "yellow", .003)
    louvre_bank(-.8, .7, .8, 1.25, .46, 7, "yellow", sign=1, depth=.05)
    box("End_Wall", (-1.0, -.46 + t, z0), (-1.0 + t, .46 - t, z1), "yellow", .003)
    box("End_Wall", (1.0 - t, -.46 + t, z0), (1.0, .46 - t, .72), "yellow", .003)
    box("End_Wall", (1.0 - t, -.46 + t, 1.32), (1.0, .46 - t, z1), "yellow", .003)
    for k in range(9):
        z = .74 + k * .064
        m = Matrix.Translation((1.0 - .01, 0, z)) @ Matrix.Rotation(math.radians(-38), 4, "Y")
        obox("Radiator_Louvre", (.005, .88, .07), m, "yellow", .0)
    box("Radiator", (.86, -.4, z0 + .02), (.92, .4, 1.3), "graphite", .0)
    box("Control_Door", (-1.012, -.3, .82), (-1.0, .25, 1.3), "yellow", .003)
    box("Control_Window", (-1.016, -.2, 1.05), (-1.012, .1, 1.24), "screen", .0)
    box("Roof", (-1.03, -.49, z1), (1.03, .49, z1 + .05), "yellow", .012)
    for x in (-.25, .25):
        box("Lift_Post", (x - .03, -.03, z1 + .05), (x + .03, .03, z1 + .2), "genset_frame", .004)
    box("Lift_Beam", (-.3, -.035, z1 + .2), (.3, .035, z1 + .25), "genset_frame", .004)
    sweep("Lift_Eye", [(.05 * math.cos(2 * math.pi * k / 10), 0, z1 + .3 + .05 * math.sin(2 * math.pi * k / 10))
                       for k in range(10)], .012, "steel", 6, closed=True, caps=False)
    cyl("Exhaust", .045, .3, (.65, .22, z1 + .2), "steel", "Z", 12)
    obox("Rain_Cap", (.1, .1, .006), Matrix.Translation((.695, .22, z1 + .35)) @ Matrix.Rotation(math.radians(25), 4, "Y")
         @ Matrix.Translation((-.05, 0, .003)), "graphite", .0)
    # inside through the open door: the engine, alternator, a fuel cap and a battery
    box("Engine_Block", (-.55, -.25, z0 + .02), (.05, .2, z0 + .42), "engine", .02)
    box("Cylinder_Head", (-.5, -.18, z0 + .42), (.0, .14, z0 + .52), "engine", .015)
    cyl("Air_Filter", .08, .22, (-.25, -.05, z0 + .595), "genset_frame", "X", 14, .01)
    cyl("Alternator", .17, .32, (.24, -.02, z0 + .19), "genset_green", "X", 18, .015)
    box("Battery", (-.9, -.38, z0 + .02), (-.68, -.2, z0 + .2), "plastic_dark", .006)
    cyl("Fuel_Cap", .04, .03, (.6, -.3, z0 + .035), "steel", "Z", 10)
    # the service door, hanging wide open on its left hinge
    hm = Matrix.Translation((dx0, -.47, 0)) @ Matrix.Rotation(math.radians(-100), 4, "Z") @ \
        Matrix.Translation((-dx0, .47, 0))
    W = dx1 - dx0 - .01
    cx = (dx0 + dx1) / 2
    obox("Service_Door", (W, .02, dz1 - dz0 - .01), hm @ Matrix.Translation((cx, -.47, (dz0 + dz1) / 2)), "yellow", .004)
    for k in range(5):
        obox("Door_Louvre", (W * .6, .012, .025), hm @ Matrix.Translation((cx, -.483, dz0 + .15 + k * .055)), "graphite",
             .0)
    obox("Door_Handle", (.03, .03, .12), hm @ Matrix.Translation((dx1 - .08, -.493, (dz0 + dz1) / 2)), "steel", .004)
    for z in (dz0 + .1, dz1 - .1):
        cyl("Door_Hinge", .014, .08, (dx0, -.47, z), "steel", "Z", 8)
    C.col_mesh("Service_Door", RB.box_corners((W, .03, dz1 - dz0), hm @ Matrix.Translation((cx, -.47, (dz0 + dz1) / 2))),
               BOX_FACES, "sheet_metal").parent = RB.R
    colbox("Canopy", (-1.0, -.46, zr + .1), (1.0, .46, z1 + .05), "sheet_metal")
    # abandoned
    for x, low in ((-.85, 1.05), (.6, 1.12), (.9, .95)):
        streak(x, z1, low, .025, -.46, "rust" if x > 0 else "dirt_streak")
    for x, low in ((-.5, 1.0), (.75, 1.08)):
        streak(x, z1, low, .03, .46, "dirt_streak", sign=1)
    for k in range(6):
        leaves(1, (-.95, -.45, .95, .45), 200 + k, z1 + .05 + k * .0008)


def corrugated(name, x0, x1, y, z0, z1, depth, pitch, mat, sign=-1, t=.003):
    """A closed corrugated steel sheet in the XZ plane at y: trapezoid flutes `depth` deep toward sign*Y, run
    vertically from z0 to z1."""
    prof = []
    n = max(1, round((x1 - x0) / pitch))
    p = (x1 - x0) / n
    for k in range(n):
        xa = x0 + k * p
        prof += [(xa, 0.0), (xa + .15 * p, 0.0), (xa + .35 * p, depth), (xa + .65 * p, depth), (xa + .85 * p, 0.0)]
    prof.append((x1, 0.0))
    m = len(prof)
    verts = []
    for d0 in (0.0, -t):
        for z in (z0, z1):
            verts += [(x, y + sign * (d + d0), z) for x, d in prof]
    o0, o1, i0, i1 = 0, m, 2 * m, 3 * m
    faces = []
    for k in range(m - 1):
        faces += [(o0 + k, o0 + k + 1, o1 + k + 1, o1 + k), (i0 + k + 1, i0 + k, i1 + k, i1 + k + 1),
                  (o0 + k + 1, o0 + k, i0 + k, i0 + k + 1), (o1 + k, o1 + k + 1, i1 + k + 1, i1 + k)]
    faces += [(o0, o1, i1, i0), (o0 + m - 1, i0 + m - 1, i1 + m - 1, o1 + m - 1)]
    ob = C.mesh(name, verts, faces, BL.M[mat], None)
    ob.parent = RB.R
    RB.finish_mesh(ob, 0, smooth=20)
    return ob


def build_generator_standby():
    """A containerised standby generator (new): a 6 m sage-green steel enclosure on a concrete plinth, corrugated sides
    and ends between a dark frame with corner castings, a personnel door and a cable box on the front, intake louvres,
    a big radiator louvre on the +X end, a fuel-fill box, and on the roof a silencer on saddles with its stack and rain
    cap. Abandoned: rust runs, a missing louvre blade, leaves on the plinth and roof."""
    power_mats()
    L, W, H, P = 6.06, 2.44, 2.59, .15
    hl, hw = L / 2, W / 2
    box("Plinth", (-hl - .25, -hw - .3, 0), (hl + .25, hw + .3, P), "footing", .02, col="concrete")
    z0, z1 = P, P + H
    f = .12
    # frame: bottom and top rails, corner posts with castings
    for sy in (-1, 1):
        ya, yb = sorted((sy * hw, sy * (hw - f)))
        box("Bottom_Rail", (-hl, ya, z0), (hl, yb, z0 + .16), "genset_frame", .006)
        box("Top_Rail", (-hl, ya, z1 - .12), (hl, yb, z1), "genset_frame", .006)
    for sx in (-1, 1):
        xa, xb = sorted((sx * hl, sx * (hl - f)))
        box("End_Bottom_Rail", (xa, -hw + f, z0), (xb, hw - f, z0 + .16), "genset_frame", .006)
        box("End_Top_Rail", (xa, -hw + f, z1 - .12), (xb, hw - f, z1), "genset_frame", .006)
        for sy in (-1, 1):
            ya, yb = sorted((sy * hw, sy * (hw - f)))
            box("Corner_Post", (xa, ya, z0 + .16), (xb, yb, z1 - .12), "genset_frame", .006)
            for z in (z0, z1 - .12):
                box("Corner_Casting", (min(xa, xb) - .004, min(ya, yb) - .004, z), (max(xa, xb) + .004,
                                                                                    max(ya, yb) + .004, z + .12),
                    "graphite", .01)
    # corrugated sides (front -Y and back +Y) and ends
    for sy in (-1, 1):
        corrugated("Side_Wall", -hl + f, hl - f, sy * (hw - .05), z0 + .16, z1 - .12, .04, .28, "genset_green", sy)
    # the -X end wall runs along Y: build it along X and turn it by -90 deg
    ob = corrugated("End_Wall", -hw + f, hw - f, 0, z0 + .16, z1 - .12, .04, .28, "genset_green", -1)
    ob.data.transform(Matrix.Translation((-(hl - .05), 0, 0)) @ Matrix.Rotation(math.radians(-90), 4, "Z"))
    ry0, ry1, rz0, rz1 = -hw + .3, hw - .3, z0 + .4, z1 - .35
    for ya, yb, za, zb in ((-hw + f, ry0, z0 + .16, z1 - .12), (ry1, hw - f, z0 + .16, z1 - .12),
                           (ry0, ry1, z0 + .16, rz0), (ry0, ry1, rz1, z1 - .12)):
        box("End_Panel", (hl - .06, ya, za), (hl - .02, yb, zb), "genset_green", .002)
    box("Roof", (-hl + f, -hw + f, z1 - .03), (hl - f, hw - f, z1 - .005), "genset_green", .0)
    # front: personnel door, cable box, intake louvres, fuel fill
    yf = -hw
    box("Door_Frame", (-2.45, yf - .02, z0 + .16), (-1.45, yf + .06, z0 + 2.2), "genset_frame", .006)
    box("Door", (-2.4, yf - .03, z0 + .2), (-1.5, yf - .015, z0 + 2.15), "genset_green", .006)
    box("Door_Handle", (-1.62, yf - .06, z0 + 1.0), (-1.58, yf - .03, z0 + 1.16), "steel", .004)
    for z in (z0 + .5, z0 + 1.8):
        box("Door_Hinge", (-2.43, yf - .045, z), (-2.39, yf - .02, z + .1), "steel", .002)
    box("Step", (-2.4, yf - .45, P), (-1.5, yf - .02, P + .14), "steel", .004, col="sheet_metal")
    box("Cable_Box", (-.9, yf - .18, z0 + .2), (-.3, yf + .02, z0 + .8), "genset_frame", .008)
    for k in range(3):
        cyl("Gland", .03, .05, (-.8 + k * .2, yf - .1, z0 + .19), "graphite", "Z", 10)
    for x0 in (.4, 1.6):
        for xa, xb, za, zb in ((x0 - .04, x0, z0 + .7, z0 + 2.04), (x0 + 1.0, x0 + 1.04, z0 + .7, z0 + 2.04),
                               (x0, x0 + 1.0, z0 + .7, z0 + .74), (x0, x0 + 1.0, z0 + 2.0, z0 + 2.04)):
            box("Louvre_Frame", (xa, yf - .06, za), (xb, yf + .06, zb), "genset_frame", .004)
        louvre_bank(x0, x0 + 1.0, z0 + .74, z0 + 2.0, yf - .06, 10, "genset_green", sign=-1, depth=.05)
    box("Fuel_Box", (2.45, yf - .12, z0 + .5), (2.85, yf + .02, z0 + .9), "genset_frame", .006)
    # radiator louvre on the +X end (one blade missing)
    for ya, yb, za, zb in ((ry0 - .05, ry0, rz0 - .05, rz1 + .05), (ry1, ry1 + .05, rz0 - .05, rz1 + .05),
                           (ry0, ry1, rz0 - .05, rz0), (ry0, ry1, rz1, rz1 + .05)):
        box("Radiator_Frame", (hl - .1, ya, za), (hl + .01, yb, zb), "genset_frame", .004)
    box("Radiator_Core", (hl - .2, ry0, rz0), (hl - .1, ry1, rz1), "graphite", .0)
    n = 14
    for k in range(n):
        if k == 9:
            continue
        z = rz0 + (k + .5) * (rz1 - rz0) / n
        m = Matrix.Translation((hl - .05, 0, z)) @ Matrix.Rotation(math.radians(-40), 4, "Y")
        obox("Radiator_Louvre", (.005, ry1 - ry0, (rz1 - rz0) / n * 1.25), m, "genset_green", .0)
    # roof: silencer on saddles, stack, rain cap
    zs = z1 + .4
    for x in (-1.2, .2):
        box("Saddle", (x - .08, -.3, z1 - .006), (x + .08, .3, zs - .15), "genset_frame", .006)
    cyl("Silencer", .3, 1.8, (-.5, 0, zs), "steel", "X", 18, .02)
    for x in (-1.4, .4):
        cyl("Silencer_Band", .31, .05, (x, 0, zs), "graphite", "X", 18)
    tube("Exhaust_Riser", (-1.6, 0, z1 - .006), (-1.6, 0, zs - .2), .08, "steel", 10)
    tube("Exhaust_Elbow", (-1.6, 0, zs - .2), (-1.35, 0, zs), .08, "steel", 10)
    tube("Stack", (.45, 0, zs), (.7, 0, zs + .1), .09, "steel", 10)
    tube("Stack_Up", (.7, 0, zs + .1), (.7, 0, zs + .75), .09, "steel", 10)
    obox("Rain_Cap", (.2, .2, .008), Matrix.Translation((.79, 0, zs + .75)) @ Matrix.Rotation(math.radians(30), 4, "Y")
         @ Matrix.Translation((-.1, 0, .004)), "graphite", .0)
    colbox("Container", (-hl - .02, -hw - .06, P), (hl + .04, hw + .06, z1), "sheet_metal")
    colbox("Silencer", (-1.4, -.31, zs - .31), (.4, .31, zs + .31), "sheet_metal")
    colbox("Exhaust_Riser", (-1.69, -.09, z1), (-1.51, .09, zs - .1), "sheet_metal")
    colbox("Stack", (.6, -.1, zs + .1), (.8, .1, zs + .75), "sheet_metal")
    colbox("Step", (-2.4, yf - .45, P), (-1.5, yf, P + .14), "sheet_metal")
    for x, low in ((-2.0, z1 - .7), (.9, z1 - .9), (2.2, z1 - .6)):
        streak(x, z1 - .12, low, .04, yf, "rust")
    for k in range(6):
        leaves(1, (-hl - .2, -hw - .28, hl + .2, -hw - .05), 300 + k, P + k * .0008)
    for k in range(5):
        leaves(1, (-hl + .2, -hw + .2, hl - .2, hw - .2), 310 + k, z1 - .005 + k * .0008)


def build_fuel_tank_bunded():
    """A bunded site diesel tank (new): a green steel tank on skids with forklift pockets, a manhole, a fill point, a
    vent with a mushroom cap and a contents gauge on top, lifting eyes, and a dispenser cabinet on the +X end with its
    door hanging open on the hose reel and pump; the hose trails out to a nozzle lying on the ground in a diesel
    stain."""
    power_mats()
    for y in (-.45, .45):
        box("Skid", (-1.05, y - .06, 0), (1.05, y + .06, .1), "genset_frame", .006)
    box("Tank", (-1.0, -.6, .1), (1.0, .6, 1.4), "genset_green", .03, col="sheet_metal")
    for x in (-.55, .55):
        box("Fork_Pocket", (x - .14, -.606, .12), (x + .14, .606, .26), "graphite", .0)
    box("Seam_Band", (-1.004, -.604, .82), (1.004, .604, .86), "genset_green", .004)
    cyl("Manhole", .22, .03, (-.4, 0, 1.415), "genset_frame", "Z", 18, .006)
    for k in range(8):
        a = 2 * math.pi * k / 8
        cyl("Manhole_Bolt", .012, .015, (-.4 + .19 * math.cos(a), .19 * math.sin(a), 1.432), "steel", "Z", 6)
    cyl("Fill_Point", .05, .1, (.3, -.3, 1.45), "steel", "Z", 12)
    cyl("Fill_Cap", .065, .03, (.3, -.3, 1.515), "graphite", "Z", 12, .005)
    tube("Vent", (.6, .35, 1.4), (.6, .35, 1.75), .025, "steel", 8)
    lathe("Vent_Cap", [(0, 1.72), (.08, 1.72), (.08, 1.76), (.03, 1.8), (0, 1.8)], "graphite", 12, centre=(.6, .35))
    cyl("Gauge", .06, .03, (-.8, -.45, 1.415), "steel", "Z", 16)
    cyl("Gauge_Face", .05, .006, (-.8, -.45, 1.432), "bone", "Z", 16)
    obox("Gauge_Needle", (.04, .004, .002), at((-.8, -.45, 1.4365), 60) @ Matrix.Translation((.018, 0, 0)), "jerry_red",
         .0)
    for sx in (-1, 1):
        for sy in (-1, 1):
            sweep("Lift_Eye", [(sx * .9, sy * .5 + .04 * math.cos(2 * math.pi * k / 10), 1.44 + .04 * math.sin(2 * math.pi * k / 10))
                               for k in range(10)], .01, "steel", 6, closed=True, caps=False)
    # the dispenser cabinet on +X, its door swung open toward -Y
    x0, x1 = 1.0, 1.36
    box("Cabinet_Back", (x0, -.45, .1), (x1, -.43, 1.25), "genset_frame", .004)
    box("Cabinet_Side", (x0, .43, .1), (x1, .45, 1.25), "genset_frame", .004)
    box("Cabinet_Top", (x0, -.45, 1.23), (x1 + .02, .45, 1.26), "genset_frame", .004)
    box("Cabinet_Floor", (x0, -.43, .1), (x1, .43, .13), "genset_frame", .004)
    cyl("Hose_Reel", .22, .2, (1.18, .15, .62), "steel", "Y", 18, .01)
    cyl("Hose_Coil", .2, .16, (1.18, .15, .62), "tyre", "Y", 18, .02)
    box("Pump", (1.04, -.4, .13), (1.3, -.12, .45), "engine", .01)
    box("Meter", (1.06, -.38, .45), (1.28, -.16, .6), "graphite", .01)
    hm = Matrix.Translation((x1, -.45, 0)) @ Matrix.Rotation(math.radians(-95), 4, "Z") @ Matrix.Translation((-x1, .45, 0))
    obox("Cabinet_Door", (.02, .9, 1.1), hm @ Matrix.Translation((x1 + .01, 0, .67)), "genset_frame", .004)
    obox("Door_Latch", (.02, .04, .1), hm @ Matrix.Translation((x1 + .025, .38, .7)), "steel", .002)
    for z in (.3, 1.05):
        cyl("Door_Hinge", .014, .1, (x1, -.45, z), "steel", "Z", 8)
    C.col_mesh("Cabinet_Door", RB.box_corners((.03, .9, 1.1), hm @ Matrix.Translation((x1 + .01, 0, .67))), BOX_FACES,
               "sheet_metal").parent = RB.R
    colbox("Cabinet", (x0, -.45, .1), (x1, .45, 1.26), "sheet_metal")
    sweep("Hose", [(1.3, .15, .45), (1.4, .05, .25), (1.45, -.2, .03), (1.35, -.55, .03), (1.0, -.75, .03),
                   (.7, -.8, .03)], .022, "tyre", 8)
    m = at((.62, -.82, .035), 160)
    obox("Nozzle", (.2, .05, .05), m, "graphite", .01)
    obox("Nozzle_Spout", (.14, .022, .022), m @ Matrix.Translation((-.16, 0, -.01)), "steel", .004)
    obox("Nozzle_Lever", (.12, .02, .015), m @ Matrix.Translation((.0, 0, -.035)), "jerry_red", .004)
    prism("Stain", [(.3, -.95), (.75, -1.0), (1.0, -.85), (.9, -.62), (.5, -.6), (.32, -.72)], "Z", .0, .0015,
          "oil_stain")
    streak(-.6, 1.4, 1.05, .03, -.6, "rust")
    streak(.4, 1.4, 1.15, .025, -.6, "dirt_streak")


def jerry_can(m, mat):
    """A 20 l steel jerry can (base centre at the origin of m): pressed X stiffeners on both faces, three handles, a
    spout with its cap."""
    W, D, H = .165, .345, .47
    obox("Can", (W, D, H - .02), m @ Matrix.Translation((0, 0, (H - .02) / 2)), mat, .02)
    for sx in (-1, 1):
        for ang, off in ((52, .002), (-52, .003)):
            mm = m @ Matrix.Translation((sx * (W / 2 + off), 0, (H - .02) / 2)) @ Matrix.Rotation(math.radians(ang), 4, "X")
            obox("Stiffener", (.008, .03, .4), mm, mat, .004)
    for y in (-.08, 0, .08):
        obox("Handle", (W * .8, .016, .016), m @ Matrix.Translation((0, y, H + .012)), mat, .004)
        for sx in (-1, 1):
            obox("Handle_Post", (.012, .014, .03), m @ Matrix.Translation((sx * W * .36, y, H - .01)), mat, .0)
    obox("Spout", (.05, .05, .05), m @ Matrix.Translation((0, -D / 2 + .05, H - .01)), mat, .01)
    obox("Spout_Cap", (.06, .06, .025), m @ Matrix.Translation((0, -D / 2 + .05, H + .025)), "graphite", .008)
    C.col_mesh("Can", RB.box_corners((W, D, H), m @ Matrix.Translation((0, 0, H / 2))), BOX_FACES, "sheet_metal").parent = RB.R


def build_jerry_cans():
    """Three 20 l jerry cans (new): a red and an olive one standing, a faded green one tipped over on its side."""
    power_mats()
    jerry_can(at((-.22, .05, 0), 4), "jerry_red")
    jerry_can(at((.0, .12, 0), -12), "jerry_olive")
    jerry_can(at((.32, -.12, .0825), 70, 0, 90), "genset_green")


# ============================================================================================== batch 3: farm, industrial
def farm_mats():
    power_mats()
    texmat("straw", "Straw", "soil", "fabric_soft.png", (.80, .62, .30), .95, .35)
    texmat("straw_end", "StrawEnd", "soil", "fabric_soft.png", (.66, .48, .22), .95, .25)
    addmat("net_wrap", "NetWrap", "fabric", None, (.74, .70, .58), rough=.7)
    addmat("silo_concrete", "SiloConcrete", "concrete", "concrete_smooth", (.92, .90, .86))
    addmat("galv", "Galvanised", "sheet_metal", "truck_paint_white", (.52, .54, .53), rough=.4)
    addmat("drum_blue", "DrumBlue", "sheet_metal", "truck_paint_white", (.16, .28, .42), rough=.5)
    addmat("drum_rust", "DrumRust", "sheet_metal", "truck_paint_white", (.36, .17, .08), rough=.7)
    addmat("ibc_bottle", "IbcBottle", "plastic", None, (.78, .78, .74), rough=.45)
    addmat("ibc_liquid", "IbcLiquid", "plastic", None, (.42, .45, .30), rough=.3)
    addmat("water", "StaleWater", "water", None, (.30, .42, .36), rough=.1, alpha=.7)


def axis_prism_col(name, centre, r, half_len, axis, phys, n=8):
    """An n-sided convex prism collision of radius r around a horizontal axis ('X' or 'Y') through centre."""
    cx, cy, cz = centre
    verts = []
    for s in (-1, 1):
        for k in range(n):
            a = 2 * math.pi * (k + .5) / n
            u, w = r * math.cos(a), r * math.sin(a)
            verts.append((cx + s * half_len, cy + u, cz + w) if axis == "X" else (cx + u, cy + s * half_len, cz + w))
    faces = [tuple(reversed(range(n))), tuple(range(n, 2 * n))] + [(k, (k + 1) % n, n + (k + 1) % n, n + k) for k in range(n)]
    co = C.col_mesh(name, verts, faces, phys)
    co.parent = RB.R
    return co


def round_bale(centre, rz=0.0, R=.75, Wd=1.2, ground=True, lite=False):
    """A net-wrapped round bale lying on its side, its axis along the local Y turned by rz: a lathe with rounded
    shoulders, a pressed spiral on the ends and net bands across the barrel. ground: its bottom is pressed flat on
    Z = 0 (centre z is then R minus the sag). lite: fewer segments, rings and net bands (a load of bales)."""
    hw = Wd / 2
    prof = [(0, -hw), (R * .35, -hw - .005), (R * .7, -hw + .005), (R * .93, -hw + .03), (R, -hw + .12), (R, hw - .12),
            (R * .93, hw - .03), (R * .7, hw - .005), (R * .35, hw + .005), (0, hw)]
    ob = lathe("Bale", prof, "straw", 16 if lite else 20)
    m = Matrix.Translation(centre) @ Matrix.Rotation(math.radians(rz), 4, "Z") @ Matrix.Rotation(math.radians(90), 4, "X")
    ob.data.transform(m)
    if ground:
        for v in ob.data.vertices:
            v.co.z = max(v.co.z, 0.0)
    to_world = m @ Matrix.Rotation(math.radians(-90), 4, "X")
    for s in (-1, 1):
        for rr in ((.3, .55) if lite else (.22, .42, .6)):
            pts = [(rr * math.cos(2 * math.pi * j / 16), s * (hw + .004), rr * math.sin(2 * math.pi * j / 16)) for j in range(16)]
            sweep("Bale_Ring", [tuple(to_world @ Vector(p)) for p in pts], .012, "straw_end", 3, closed=True, caps=False)
    nn = 16 if lite else 20
    for k in range(2 if lite else 3):
        y = -hw + .2 + k * (Wd - .4) / (1 if lite else 2)
        pts = [to_world @ Vector((R * 1.004 * math.cos(2 * math.pi * j / nn), y, R * 1.004 * math.sin(2 * math.pi * j / nn)))
               for j in range(nn)]
        pts = [Vector((p.x, p.y, max(p.z, .004))) for p in pts] if ground else pts
        sweep("Net_Band", [tuple(p) for p in pts], .005, "net_wrap", 3, closed=True, caps=False)
    return m


def build_hay_bale_round():
    """A single net-wrapped round bale lying on its side (new), loose straw at its foot."""
    farm_mats()
    R, Wd, sag = .75, 1.2, .05
    round_bale((0, 0, R - sag), 0, R, Wd)
    axis_prism_col("Bale", (0, 0, R - sag), R * .97, Wd / 2, "Y", "soil")
    for k in range(5):
        leaves(1, (-.9, -.8, .9, -.62), 400 + k, k * .0005, ("straw", "straw_end"))


def build_hay_bale_stack():
    """A pyramid of round bales (new), three on the ground and two nested on top, about 2.8 m high: field cover.
    One bale has slumped and its net split."""
    farm_mats()
    R, Wd, sag = .75, 1.2, .05
    xs = [-1.45, 0, 1.45]
    for k, x in enumerate(xs):
        round_bale((x, 0, R - sag), 0, R, Wd)
        axis_prism_col("Bale", (x, 0, R - sag), R * .97, Wd / 2, "Y", "soil")
    zt = R - sag + 2 * R * math.sin(math.radians(60)) - .08
    for k, x in enumerate((-.725, .725)):
        round_bale((x, .05 * (-1) ** k, zt), 2 * (-1) ** k, R, Wd, ground=False)
        axis_prism_col("Bale", (x, .05 * (-1) ** k, zt), R * .97, Wd / 2, "Y", "soil")
    for k in range(8):
        leaves(1, (-2.3, -.9, 2.3, -.62), 410 + k, k * .0005, ("straw", "straw_end"))


def build_grain_silo():
    """A tall concrete stave silo (new, the farm's landmark; layout: about 9 m across and 18 m tall): staves bound by
    steel hoops, a domed steel roof with a vent cap, a caged ladder up the side, a roof rail, a filling pipe on
    brackets, a base hatch and an unloader chute on a footing ring. Abandoned: rust runs from the hoops, the cage
    missing a hoop, leaves."""
    farm_mats()
    Rs, H = 4.5, 16.5
    lathe("Footing", [(0, 0), (Rs + .35, 0), (Rs + .3, .35), (0, .35)], "footing", 32)
    lathe("Staves", [(0, .35), (Rs, .35), (Rs, H), (0, H)], "silo_concrete", 40)
    for k in range(13):
        z = 1.0 + k * 1.2
        lathe("Hoop", [(Rs - .01, z), (Rs + .025, z), (Rs + .025, z + .06), (Rs - .01, z + .06)], "steel", 40)
    lathe("Roof", [(0, H + 1.9), (.4, H + 1.88), (1.6, H + 1.7), (3.0, H + 1.2), (4.0, H + .6), (Rs + .15, H + .05),
                   (Rs + .15, H - .05), (Rs - .05, H - .05)], "galv", 40)
    lathe("Vent_Cap", [(0, H + 1.88), (.45, H + 1.88), (.45, H + 2.2), (.6, H + 2.25), (0, H + 2.5)], "galv", 16)
    # roof rail round the vent
    for k in range(10):
        a = 2 * math.pi * k / 10
        tube("Roof_Rail_Post", (1.2 * math.cos(a), 1.2 * math.sin(a), H + 1.76), (1.2 * math.cos(a), 1.2 * math.sin(a), H + 2.8),
             .02, "steel", 6)
    sweep("Roof_Rail", [(1.2 * math.cos(2 * math.pi * k / 20), 1.2 * math.sin(2 * math.pi * k / 20), H + 2.8) for k in range(20)],
          .02, "steel", 6, closed=True, caps=False)
    # caged ladder on the -Y side, from 2.5 m to the roof edge
    ly = -Rs - .25
    for x in (-.22, .22):
        tube("Ladder_Stile", (x, ly, 2.5), (x, ly, H + .4), .025, "steel", 6)
        for z in (3, 7, 11, 15):
            box("Ladder_Bracket", (x - .03, ly - .03, z), (x + .03, -Rs + .1, z + .04), "steel", .0)
    for k in range(int((H + .2 - 2.6) / .3)):
        z = 2.6 + k * .3
        tube("Ladder_Rung", (-.22, ly, z), (.22, ly, z), .014, "steel", 6)
    cy = ly - .15
    for k in range(int((H - 4.0) / .8)):
        z = 4.0 + k * .8
        if k == 7:
            continue                                  # a missing cage hoop
        pts = [(.22, ly, z)] + [(.36 * math.cos(math.pi * j / 10), cy - .36 * math.sin(math.pi * j / 10), z)
                                for j in range(11)] + [(-.22, ly, z)]
        sweep("Cage_Hoop", pts, .014, "steel", 5)
    for a in (20, 90, 160):
        x, y = .36 * math.cos(math.radians(a)), cy - .36 * math.sin(math.radians(a))
        tube("Cage_Bar", (x, y, 4.0), (x, y, H + .3), .012, "steel", 5)
    # filling pipe on brackets on the +X side
    px = Rs + .25
    tube("Fill_Pipe", (px, .6, 1.2), (px, .6, H + .3), .09, "galv", 10)
    tube("Fill_Elbow", (px, .6, H + .3), (Rs - .4, .6, H + .9), .09, "galv", 10)
    for z in (2, 6, 10, 14):
        box("Pipe_Bracket", (Rs - .1, .55, z), (px + .02, .65, z + .05), "steel", .0)
    # base hatch and unloader chute
    box("Hatch_Frame", (-.6, -Rs - .08, .35), (.6, -Rs + .3, 1.8), "steel", .01)
    box("Hatch", (-.52, -Rs - .1, .43), (.52, -Rs - .06, 1.72), "drum_rust", .01)
    box("Chute", (2.2, -Rs - .4, .35), (2.9, -Rs + .6, 1.1), "galv", .02)
    obox("Chute_Spout", (.4, .9, .1), at((2.55, -Rs - .65, .9), 0, 25), "galv", .01)
    for x, low in ((-1.5, 11.0), (1.0, 7.5), (2.8, 13.2)):
        streak(x, 15.4, low, .05, -math.sqrt(max(Rs * Rs - x * x, 0)) - .005, "rust")
    RB.ngon_prism_col("Silo", 0, 0, Rs + .02, 0, H, "concrete", 16)
    RB.frustum_col("Roof", 0, 0, Rs + .15, H, .6, H + 2.2, "sheet_metal", 16)
    colbox("Chute", (2.2, -Rs - .9, 0), (2.9, -Rs + .6, 1.1), "sheet_metal")
    for k in range(8):
        leaves(1, (-3.5, -5.4, 3.5, -5.0), 420 + k, k * .0005)


def build_feed_silo():
    """A galvanised feed hopper silo on four braced legs (new): a 2.5 m bin with a cone roof and lid, a cone hopper
    into a slide gate, a discharge auger tube running off sideways, a fill pipe down the side, a caged ladder. Dirt and
    rust runs, a spill heap under the gate."""
    farm_mats()
    R, zl, zb, zt = 1.25, 1.9, 3.3, 7.3
    lathe("Hopper", [(.15, zl), (R, zb), (R + .02, zb + .05), (0, zb + .05)], "galv", 24)
    lathe("Bin", [(0, zb), (R, zb), (R, zt), (0, zt)], "galv", 28)
    for k in range(5):
        z = zb + .4 + k * .8
        lathe("Bin_Ring", [(R - .005, z), (R + .02, z), (R + .02, z + .05), (R - .005, z + .05)], "steel", 28)
    lathe("Roof", [(0, zt - .01), (R + .06, zt - .01), (R + .06, zt + .03), (.3, zt + .7), (0, zt + .72)], "galv", 28)
    cyl("Roof_Lid", .32, .1, (0, 0, zt + .75), "steel", "Z", 16, .01)
    box("Slide_Gate", (-.2, -.2, zl - .25), (.2, .2, zl), "steel", .01)
    leg = R * .72
    for sx in (-1, 1):
        for sy in (-1, 1):
            tube("Leg", (sx * leg, sy * leg, 0), (sx * leg, sy * leg, zb + .3), .07, "steel", 8)
            box("Leg_Foot", (sx * leg - .14, sy * leg - .14, 0), (sx * leg + .14, sy * leg + .14, .04), "steel", .004)
    for (ax, ay), (bx, by) in (((-1, -1), (1, -1)), ((1, -1), (1, 1)), ((1, 1), (-1, 1)), ((-1, 1), (-1, -1))):
        tube("Brace", (ax * leg, ay * leg, .3), (bx * leg, by * leg, zl - .1), .025, "steel", 6)
        tube("Brace", (bx * leg, by * leg, .3), (ax * leg, ay * leg, zl - .1), .025, "steel", 6)
        tube("Ring_Beam", (ax * leg, ay * leg, zb - .05), (bx * leg, by * leg, zb - .05), .05, "steel", 6)
    # auger from the gate off to +X
    tube("Auger_Drop", (0, 0, zl - .25), (0, 0, 1.0), .08, "galv", 10)
    tube("Auger", (0, 0, 1.0), (3.2, 0, 2.2), .09, "galv", 10)
    box("Auger_Motor", (3.0, -.18, 2.1), (3.4, .18, 2.45), "genset_green", .02)
    # fill pipe and ladder on the -Y side
    tube("Fill_Pipe", (.5, -R - .15, .8), (.5, -R - .15, zt + .2), .06, "galv", 8)
    tube("Fill_Elbow", (.5, -R - .15, zt + .2), (.3, -.5, zt + .5), .06, "galv", 8)
    for z in (1.0, zb + .5, zb + 2.0, zt - .2):
        box("Pipe_Bracket", (.47, -R - .17, z), (.53, -math.sqrt(R * R - .25) + .08, z + .04), "steel", .0)
    ly = -R - .25
    for x in (-.5, -.1):
        tube("Ladder_Stile", (x, ly, 1.2), (x, ly, zt + .3), .022, "steel", 6)
    for k in range(int((zt - 1.3) / .3)):
        tube("Ladder_Rung", (-.5, ly, 1.3 + k * .3), (-.1, ly, 1.3 + k * .3), .012, "steel", 5)
    for z in (1.3, zb + .3, 5.0, 7.0):
        for x in (-.5, -.1):
            box("Ladder_Bracket", (x - .025, ly - .025, z), (x + .025, -math.sqrt(R * R - x * x) + .08, z + .04), "steel", .0)
    for k in range(5):
        z = 3.5 + k * .8
        pts = [(-.1, ly, z)] + [(-.3 + .3 * math.cos(math.pi * j / 8), ly - .12 - .3 * math.sin(math.pi * j / 8), z)
                                for j in range(9)] + [(-.5, ly, z)]
        sweep("Cage_Hoop", pts, .012, "steel", 5)
    lathe("Spill", [(0, 0), (.6, 0), (.3, .12), (0, .16)], "straw_end", 12)
    for x, low in ((-.6, 4.6), (.8, 5.2)):
        streak(x, zt - .1, low, .04, -math.sqrt(R * R - x * x) - .004, "rust")
    RB.ngon_prism_col("Bin", 0, 0, R + .02, zb, zt + .1, "sheet_metal", 12)
    RB.frustum_col("Hopper", 0, 0, .2, zl - .25, R, zb, "sheet_metal", 12)
    for sx in (-1, 1):
        for sy in (-1, 1):
            colbox("Leg", (sx * leg - .07, sy * leg - .07, 0), (sx * leg + .07, sy * leg + .07, zb), "sheet_metal")
    R2.beam_col("Auger", (0, 0, 1.0), (3.2, 0, 2.2), .18, "sheet_metal")


def drum(m, mat, bungs=True):
    """A 200 l steel drum standing at m (base centre): two rolling hoops, rolled chimes, a tight head with bungs."""
    r, H = .29, .88
    prof = [(0, .0), (r - .01, 0), (r + .012, .012), (r, .03), (r, .28), (r + .012, .3), (r, .32), (r, .56), (r + .012, .58),
            (r, .6), (r, H - .03), (r + .012, H - .012), (r - .01, H), (r - .02, H - .012), (0, H - .012)]
    ob = lathe("Drum", prof, mat, 24)
    ob.data.transform(m)
    if bungs:
        for (x, y, rr) in ((.17, 0, .035), (-.16, .05, .022)):
            c = cyl("Bung", rr, .015, (x, y, H - .005), "steel", "Z", 10)
            c.data.transform(m)
    return ob


def build_drum_cluster():
    """Four tight-head drums on a timber pallet and a fifth tipped over beside it (new): faded blue, rust-brown and
    olive, bungs on top, a rust run and an oil stain where the tipped one leaked."""
    farm_mats()
    box("Pallet_Top", (-.6, -.6, .1), (.6, .6, .125), "wood", .004)
    for y in (-.5, 0, .5):
        box("Pallet_Block", (-.6, y - .05, 0), (.6, y + .05, .1), "wood", .004)
    cols = ("drum_blue", "drum_rust", "drum_blue", "olivepaint")
    for k, (x, y) in enumerate(((-.3, -.3), (.3, -.3), (-.3, .3), (.3, .3))):
        drum(at((x, y, .125), k * 23), cols[k])
    drum(at((1.0, -.15, .302), 0, 0, 90) @ Matrix.Translation((0, 0, -.44)), "drum_rust")
    prism("Stain", [(.8, -.9), (1.4, -1.0), (1.6, -.6), (1.25, -.45), (.85, -.55)], "Z", 0, .0015, "oil_stain")
    streak(-.3, 1.0, .7, .025, -.3 - .29 - .005, "rust")
    colbox("Drums", (-.6, -.6, 0), (.6, .6, 1.005), "sheet_metal")
    axis_prism_col("Tipped_Drum", (1.0, -.15, .302), .29, .44, "X", "sheet_metal", 8)


def build_oil_drum():
    """An open-head 200 l drum (barrel, lootable): faded blue with rolling hoops and rolled chimes, its lid with the
    clamping ring cracked open on the back rim (OPEN_LID_0), dark inside with LOOT_SLOT_0 on the bottom."""
    farm_mats()
    r, H = .29, .86
    prof = [(0, 0), (r - .01, 0), (r + .012, .012), (r, .03), (r, .28), (r + .012, .3), (r, .32), (r, .56),
            (r + .012, .58), (r, .6), (r, H - .03), (r + .012, H - .012), (r - .006, H), (r - .014, H - .01),
            (r - .014, .025), (0, .025)]
    lathe("Drum", prof, "drum_blue", 28)
    cyl("Drum_Floor", r - .016, .003, (0, 0, .0265), "lining", "Z", 24)
    colbox("Drum", (-r, -r, 0), (r, r, .025), "sheet_metal")
    for k in range(8):
        a = 2 * math.pi * (k + .5) / 8
        p0 = (math.cos(a) * (r - .01), math.sin(a) * (r - .01))
        p1 = (math.cos(a + 2 * math.pi / 8) * (r - .01), math.sin(a + 2 * math.pi / 8) * (r - .01))
        nx, ny = math.cos(a + math.pi / 8), math.sin(a + math.pi / 8)
        C.col_mesh("Drum_Wall", [(p0[0], p0[1], 0), (p1[0], p1[1], 0), (p1[0] + nx * .015, p1[1] + ny * .015, 0),
                                  (p0[0] + nx * .015, p0[1] + ny * .015, 0), (p0[0], p0[1], H), (p1[0], p1[1], H),
                                  (p1[0] + nx * .015, p1[1] + ny * .015, H), (p0[0] + nx * .015, p0[1] + ny * .015, H)],
                   BOX_FACES, "sheet_metal").parent = RB.R
    # the lid: a pressed disc with the clamping ring and its lever, hinged on the back (+Y) rim
    parts = [lathe("Lid", [(0, H + .004), (r + .004, H + .004), (r + .014, H + .012), (r + .01, H + .022),
                           (r - .04, H + .02), (r - .06, H + .03), (0, H + .03)], "drum_blue", 28),
             lathe("Clamp_Ring", [(r + .006, H - .008), (r + .02, H - .008), (r + .02, H + .02), (r + .006, H + .02)],
                   "steel", 28),
             box("Clamp_Lever", (-.03, -r - .045, H - .005), (.03, -r - .015, H + .015), "steel", .004)]
    parts.append(cyl("Lid_Bung", .03, .012, (.15, .05, H + .036), "steel", "Z", 10))
    lc = C.col_mesh("Lid", [(math.cos(2 * math.pi * k / 8) * (r + .02), math.sin(2 * math.pi * k / 8) * (r + .02), z)
                            for z in (H - .008, H + .035) for k in range(8)],
                    [tuple(reversed(range(8))), tuple(range(8, 16))] + [(k, (k + 1) % 8, 8 + (k + 1) % 8, 8 + k)
                                                                         for k in range(8)], "sheet_metal")
    lc.parent = RB.R
    R2.lid(parts, Vector((0, r + .02, H - .008)), [lc], ajar=-8)
    slot((0, -.05, .04), 0)
    streak(0, H - .03, .5, .02, -r - .002, "rust")


def build_ibc_tank():
    """A caged 1000 l IBC (new): a cloudy white bottle with a filler cap and a bottom tap, inside a galvanised tube
    cage on a steel pallet; a dark liquid line a third up the bottle, dirt runs."""
    farm_mats()
    W, D, H = 1.2, 1.0, 1.16
    hw, hd = W / 2, D / 2
    box("Pallet_Deck", (-hw, -hd, .1), (hw, hd, .14), "galv", .006)
    for x in (-hw + .06, 0, hw - .06):
        box("Pallet_Foot", (x - .06, -hd, 0), (x + .06, hd, .1), "graphite", .006)
    box("Bottle", (-hw + .04, -hd + .04, .14), (hw - .04, hd - .04, H - .06), "ibc_bottle", .06)
    box("Liquid_Line", (-hw + .037, -hd + .037, .14), (hw - .037, hd - .037, .5), "ibc_liquid", .055)
    cyl("Filler", .075, .05, (0, 0, H - .04), "ibc_bottle", "Z", 16)
    cyl("Filler_Cap", .09, .03, (0, 0, H - .005), "plastic_dark", "Z", 16, .006)
    cyl("Tap_Neck", .05, .1, (0, -hd + .02, .22), "ibc_bottle", "Y", 12)
    box("Tap", (-.06, -hd - .1, .17), (.06, -hd - .03, .27), "plastic_dark", .01)
    box("Tap_Lever", (-.015, -hd - .12, .27), (.015, -hd - .06, .35), "jerry_red", .004)
    # the cage: tubes on all four sides and over the top
    for x in (-hw + .02, hw - .02):
        for y in (-hd + .02, hd - .02):
            tube("Cage_Post", (x, y, .14), (x, y, H), .016, "galv", 6)
    for z in (.4, .7, H - .02):
        for y in (-hd + .02, hd - .02):
            tube("Cage_Rail", (-hw + .02, y, z), (hw - .02, y, z), .012, "galv", 6)
        for x in (-hw + .02, hw - .02):
            tube("Cage_Rail", (x, -hd + .02, z), (x, hd - .02, z), .012, "galv", 6)
    for k in range(1, 5):
        x = -hw + .02 + k * (W - .04) / 5
        for y in (-hd + .02, hd - .02):
            tube("Cage_Bar", (x, y, .14), (x, y, H - .02), .01, "galv", 6)
        tube("Cage_Top", (x, -hd + .02, H - .02), (x, hd - .02, H - .02), .01, "galv", 6)
    for k in range(1, 4):
        y = -hd + .02 + k * (D - .04) / 4
        for x in (-hw + .02, hw - .02):
            tube("Cage_Bar", (x, y, .14), (x, y, H - .02), .01, "galv", 6)
    for x, low in ((-.35, .7), (.2, .8)):
        streak(x, H - .1, low, .03, -hd + .04, "dirt_streak")
    colbox("Ibc", (-hw, -hd - .12, 0), (hw, hd, H + .01), "plastic")


def build_water_trough():
    """A galvanised field water trough (new): a rolled rim, four splayed legs, a float-valve box on one end with its
    pipe, stale green water with a few leaves floating."""
    farm_mats()
    L, W, H = 1.8, .62, .55
    hl, hw = L / 2, W / 2
    for sx in (-1, 1):
        for sy in (-1, 1):
            tube("Leg", (sx * (hl - .15), sy * (hw - .1), .25), (sx * (hl - .1), sy * (hw - .02), 0), .022, "galv", 6)
    t = .012
    box("Trough_Bottom", (-hl + t, -hw + t, .2), (hl - t, hw - t, .2 + t), "galv", .0)
    for s in (-1, 1):
        prism("Trough_Side", [(s * hw, .2), (s * (hw - t), .2), (s * (hw + .03 - t), H), (s * (hw + .03), H)], "X",
              -hl + t, hl - t, "galv")
    for x0, x1 in ((-hl, -hl + t), (hl - t, hl)):
        prism("Trough_End", [(-hw, .2), (hw, .2), (hw + .03, H), (-hw - .03, H)], "X", x0, x1, "galv")
    for sy in (-1, 1):
        tube("Rim", (-hl, sy * (hw + .035), H), (hl, sy * (hw + .035), H), .018, "galv", 6)
    for sx in (-1, 1):
        tube("Rim", (sx * hl, -hw - .035, H), (sx * hl, hw + .035, H), .018, "galv", 6)
    wz = H - .08
    ww = hw + .03 * (wz - .2) / (H - .2) - t + .002
    prism("Water", [(-hw + t - .002, .2 + t), (hw - t + .002, .2 + t), (ww, wz), (-ww, wz)], "X", -hl + t - .002,
          hl - t + .002, "water")
    box("Float_Box", (hl - .25, -hw + .02, H - .1), (hl + .02, hw - .02, H + .12), "galv", .01)
    tube("Feed_Pipe", (hl + .02, 0, H), (hl + .25, 0, H), .02, "steel", 6)
    tube("Feed_Pipe_Down", (hl + .25, 0, H), (hl + .25, 0, 0), .02, "steel", 6)
    for k in range(4):
        leaves(1, (-hl + .1, -hw + .05, hl - .3, hw - .05), 430 + k, H - .08 + k * .0008)
    colbox("Trough", (-hl - .03, -hw - .05, .2), (hl + .02, hw + .05, H + .12), "sheet_metal")


# ============================================================================================== batch 4: street
def street_props_mats():
    farm_mats()
    addmat("hydrant_red", "HydrantRed", "metal_heavy", "truck_paint_white", (.50, .12, .08), rough=.5)
    addmat("hydrant_cream", "HydrantCream", "metal_heavy", "truck_paint_white", (.74, .70, .60), rough=.5)
    addmat("bollard_grey", "BollardGrey", "metal_heavy", "truck_paint_white", (.20, .22, .23), rough=.5)
    addmat("reflector", "Reflector", "plastic", None, (.85, .84, .78), rough=.25)
    addmat("lamp_grey", "LampGrey", "sheet_metal", "truck_paint_white", (.36, .39, .40), rough=.5)
    addmat("lamp_glass", "LampGlass", "glass", None, (.55, .56, .52), rough=.15)
    addmat("bin_green", "BinGreen", "plastic", "truck_paint_white", (.15, .25, .18), rough=.55)
    addmat("bag_black", "BinBagBlack", "fabric", None, (.03, .03, .035), rough=.35)


def build_fire_hydrant():
    """A pillar fire hydrant (new): a faded red barrel on a flanged foot and a ground collar, a cream bonnet with a
    five-sided operating nut, two side outlets and a larger front outlet with capped ends on chains. Abandoned: one
    side cap is gone and hangs on its chain, rust runs down from the bonnet."""
    street_props_mats()
    lathe("Collar", [(0, 0), (.2, 0), (.19, .04), (0, .04)], "footing", 16)
    lathe("Barrel", [(0, .04), (.15, .04), (.15, .07), (.11, .09), (.105, .62), (.13, .64), (.13, .67), (0, .67)],
          "hydrant_red", 20)
    for k in range(6):
        a = 2 * math.pi * k / 6
        cyl("Flange_Bolt", .012, .025, (.135 * math.cos(a), .135 * math.sin(a), .085), "steel", "Z", 6)
    lathe("Bonnet", [(0, .67), (.12, .67), (.115, .72), (.08, .77), (.04, .79), (0, .79)], "hydrant_cream", 20)
    prism("Operating_Nut", [(.025 * math.cos(2 * math.pi * k / 5), .025 * math.sin(2 * math.pi * k / 5)) for k in range(5)],
          "Z", .785, .82, "steel")
    # outlets: two side (+X, -X) and one front (-Y), each a neck and a cap on a chain
    outlets = (((1, 0), .035, .45, True), ((-1, 0), .035, .45, False), ((0, -1), .05, .38, True))
    for (dx, dy), rr, z, capped in outlets:
        a, b = Vector((dx * .09, dy * .09, z)), Vector((dx * .17, dy * .17, z))
        tube("Outlet", tuple(a), tuple(b), rr, "hydrant_red", 12)
        if capped:
            c0, c1 = Vector((dx * .17, dy * .17, z)), Vector((dx * .2, dy * .2, z))
            tube("Outlet_Cap", tuple(c0), tuple(c1), rr + .008, "hydrant_cream", 8)
            sweep("Cap_Chain", [(dx * .19 + dy * .03, dy * .19 - dx * .03, z - rr), (dx * .15 + dy * .07, dy * .15 - dx * .07, z - .1),
                                (dx * .11 + dy * .09, dy * .11 - dx * .09, z - .05)], .004, "steel", 4)
        else:
            cyl("Outlet_Mouth", rr - .008, .004, (dx * .1705, 0, z), "graphite", "X", 10)
            sweep("Cap_Chain", [(dx * .16, -.03, z - rr), (dx * .17, -.05, z - .2), (dx * .15, -.04, z - .3)], .004, "steel", 4)
            lathe("Hanging_Cap", [(0, 0), (.043, 0), (.043, .03), (0, .03)], "hydrant_cream", 8).data.transform(
                Matrix.Translation((dx * .15, -.06, z - .34)) @ Matrix.Rotation(math.radians(70), 4, "Y"))
    streak(.0, .64, .4, .02, -.105 - .004, "rust")
    RB.ngon_prism_col("Hydrant", 0, 0, .14, 0, .82, "metal_heavy", 8)


def build_bollard_steel():
    """A steel tube bollard (new): dark grey with two reflective bands and a domed cap, set in a concrete collar,
    leaning a little after a knock, scuffs at bumper height."""
    street_props_mats()
    lathe("Collar", [(0, 0), (.16, 0), (.15, .03), (0, .03)], "footing", 16)
    lean = at((0, 0, .02), 0, 3)
    for prof, mat in (([(0, 0), (.07, 0), (.07, .96), (.06, 1.0), (.03, 1.02), (0, 1.025)], "bollard_grey"),):
        ob = lathe("Bollard", prof, mat, 16)
        ob.data.transform(lean)
    for z in (.72, .84):
        ob = lathe("Band", [(.068, z), (.0715, z), (.0715, z + .06), (.068, z + .06)], "reflector", 16)
        ob.data.transform(lean)
    for k in range(3):
        obox("Scuff", (.02, .004, .06), lean @ at((.02 * (k - 1), -.071, .45 + k * .03), 0, 0, 30), "steel", .0)
    C.col_mesh("Bollard", [tuple(lean @ Vector((.075 * math.cos(2 * math.pi * k / 8), .075 * math.sin(2 * math.pi * k / 8), z)))
                           for z in (-.02, 1.0) for k in range(8)],
               [tuple(reversed(range(8))), tuple(range(8, 16))] + [(k, (k + 1) % 8, 8 + (k + 1) % 8, 8 + k) for k in range(8)],
               "metal_heavy").parent = RB.R


def build_bollard_concrete():
    """A round precast concrete bollard (new): a chamfered top, a dark band, a chip knocked off the top edge, lichen
    at the foot."""
    street_props_mats()
    lathe("Bollard", [(0, 0), (.2, 0), (.2, .52), (.17, .58), (0, .6)], "footing", 20)
    lathe("Band", [(.198, .38), (.203, .38), (.203, .42), (.198, .42)], "graphite", 20)
    addmat("moss", "Moss", "concrete", None, (.26, .29, .17), rough=.95)
    lathe("Lichen", [(.198, 0), (.204, 0), (.204, .05), (.198, .08)], "moss", 20)
    RB.ngon_prism_col("Bollard", 0, 0, .2, 0, .6, "concrete", 10)


def lamp_column(H, base_r=.11, top_r=.06):
    lathe("Column_Base", [(0, 0), (.2, 0), (.2, .04), (.15, .06), (base_r + .02, .6), (0, .6)], "lamp_grey", 16)
    lathe("Column", [(0, .5), (base_r, .5), (top_r, H), (0, H)], "lamp_grey", 14)
    box("Hatch", (-.05, -base_r - .025, .3), (.05, -base_r + .01, .5), "lamp_grey", .004)
    box("Hatch_Lock", (-.012, -base_r - .032, .38), (.012, -base_r - .024, .42), "steel", .0)
    RB.frustum_col("Column", 0, 0, base_r + .02, 0, top_r, H, "metal_heavy", 8)


def lamp_arm(H, sx, reach=1.3, cracked=False):
    """A curved outreach arm from the column top toward sx*X with a flat luminaire head (glass underneath)."""
    pts = [(0, 0, H - .5), (0, 0, H - .1), (sx * .25, 0, H + .15), (sx * .7, 0, H + .3), (sx * reach, 0, H + .35)]
    sweep("Arm", pts, .04, "lamp_grey", 8)
    hx = sx * (reach + .2)
    obox("Luminaire", (.62, .28, .1), at((hx, 0, H + .33), 0, 0, sx * 5), "lamp_grey", .03)
    obox("Lamp_Glass", (.5, .22, .02), at((hx, 0, H + .27), 0, 0, sx * 5), "graphite" if cracked else "lamp_glass", .005)
    if cracked:
        obox("Glass_Shard", (.2, .12, .015), at((hx + .1, .02, H + .278), 25, 0, sx * 5), "lamp_glass", .002)
    R2.beam_col("Arm", (0, 0, H - .1), (hx, 0, H + .33), .2, "sheet_metal")


def build_street_lamp():
    """A single-arm street lamp (new): a tapered grey column on a flared base with an access hatch, a curved outreach
    arm and a flat luminaire with a photocell. Abandoned: the glass is cracked, a cable hangs from the hatch."""
    street_props_mats()
    H = 6.0
    lamp_column(H)
    lamp_arm(H, 1, 1.3, cracked=True)
    cyl("Photocell", .03, .04, (1.5, 0, H + .4), "plastic_dark" if "plastic_dark" in BL.M else "graphite", "Z", 8)
    sweep("Loose_Cable", [(0, -.135, .32), (.05, -.2, .25), (.1, -.25, .05), (.25, -.3, .012)], .008, "cable", 5)


def build_street_lamp_double():
    """A double-arm lamp column for the highway median (new): an 8 m column with two outreach arms and luminaires,
    one head tilted after a knock."""
    street_props_mats()
    H = 8.0
    lamp_column(H, .13, .07)
    lamp_arm(H, 1, 1.6)
    lamp_arm(H, -1, 1.6, cracked=True)


def build_litter_bin():
    """A post-mounted street litter bin (new): a round green slatted bin on a steel post with a footing, a rolled rim,
    its black liner hanging out over the edge, a few leaves inside."""
    street_props_mats()
    lathe("Footing", [(0, 0), (.14, 0), (.13, .03), (0, .03)], "footing", 12).data.transform(Matrix.Translation((0, .2, 0)))
    cyl("Post", .03, .975, (0, .2, .4875), "bollard_grey", "Z", 10)
    box("Bracket", (-.03, .13, .55), (.03, .2, .75), "bollard_grey", .004)
    r, z0, z1 = .18, .4, .85
    prof = [(0, z0), (r - .01, z0), (r, z0 + .02), (r, z1), (r + .012, z1 + .005), (r + .012, z1 + .02), (r - .012, z1 + .02),
            (r - .012, z0 + .03), (0, z0 + .03)]
    lathe("Bin", prof, "bin_green", 20)
    for k in range(12):
        a = 2 * math.pi * k / 12
        obox("Rib", (.012, .02, z1 - z0 - .06), at((r * math.cos(a), r * math.sin(a), (z0 + z1) / 2), math.degrees(a)), "bin_green", .0)
    # the liner draped over the rim at the front
    pts = [(-.08, z1 + .02), (.08, z1 + .02), (.09, z1 - .04), (.05, z1 - .11), (.0, z1 - .13), (-.05, z1 - .1),
           (-.09, z1 - .03)]
    prism("Liner", pts, "Y", -r - .022, -r - .012, "bag_black", .004)
    box("Liner_Fold", (-.08, -r - .014, z1 + .012), (.08, -r + .03, z1 + .03), "bag_black", .005)
    for k in range(3):
        leaves(1, (-.1, -.1, .1, .1), 500 + k, z0 + .03 + k * .0005)
    RB.ngon_prism_col("Bin", 0, 0, r + .015, z0, z1 + .02, "plastic", 10)
    colbox("Post", (-.035, .165, 0), (.035, .235, .975), "metal_heavy")


def tapered_box(name, lo_size, hi_size, z0, z1, mat, centre=(0, 0)):
    """A closed box tapering from lo_size (x, y) at z0 to hi_size at z1."""
    cx, cy = centre
    v = []
    for (sx, sy), z in ((lo_size, z0), (hi_size, z1)):
        v += [(cx - sx / 2, cy - sy / 2, z), (cx + sx / 2, cy - sy / 2, z), (cx + sx / 2, cy + sy / 2, z), (cx - sx / 2, cy + sy / 2, z)]
    ob = C.mesh(name, v, BOX_FACES, BL.M[mat], None)
    ob.parent = RB.R
    RB.finish_mesh(ob, .015)
    return ob, v


def build_wheelie_bin():
    """A 240 l wheelie bin (barrel, lootable): a tapered dark green body with a hollow inside, a back handle bar, two
    wheels on an axle, the lid cracked open on its back hinge (OPEN_LID_0), LOOT_SLOT_0 on its floor."""
    street_props_mats()
    t = .012
    z0, z1 = .05, 1.0
    lo, hi = (.48, .56), (.58, .72)
    yc = .02
    # walls as four tapered slabs and a floor, so the inside is open
    def wall(name, a, b):
        ob = C.mesh(name, a + b, BOX_FACES, BL.M["bin_green"], None)
        ob.parent = RB.R
        RB.finish_mesh(ob, .004)
        C.col_mesh(name, a + b, BOX_FACES, "plastic").parent = RB.R
    def ring(sx, sy, z, inset=0.0):
        return [(-sx / 2 + inset, yc - sy / 2 + inset, z), (sx / 2 - inset, yc - sy / 2 + inset, z),
                (sx / 2 - inset, yc + sy / 2 - inset, z), (-sx / 2 + inset, yc + sy / 2 - inset, z)]
    ob0, ob1 = ring(*lo, z0), ring(*hi, z1)
    ib0, ib1 = ring(*lo, z0, t), ring(*hi, z1, t)
    for i in range(4):
        j = (i + 1) % 4
        a = [ob0[i], ob0[j], ib0[j], ib0[i]]
        b = [ob1[i], ob1[j], ib1[j], ib1[i]]
        wall("Bin_Wall", a, b)
    floor = [(x, y, z0) for x, y, _ in ib0]
    floor2 = [(x, y, z0 + .02) for x, y, _ in ib0]
    wall("Bin_Floor", floor, floor2)
    box("Rim", (-hi[0] / 2 - .01, yc - hi[1] / 2 - .02, z1 - .03), (hi[0] / 2 + .01, yc - hi[1] / 2 + .005, z1), "bin_green", .006)
    # back: handle bar, wheels
    yb = yc + hi[1] / 2
    for x in (-.24, .24):
        box("Handle_Arm", (x - .02, yb - .02, z1 - .08), (x + .02, yb + .06, z1 - .02), "bin_green", .006)
    tube("Handle", (-.26, yb + .05, z1 - .05), (.26, yb + .05, z1 - .05), .018, "bin_green", 8)
    tube("Axle", (-.3, yc + lo[1] / 2 + .04, .12), (.3, yc + lo[1] / 2 + .04, .12), .012, "steel", 6)
    for x in (-.28, .28):
        cyl("Wheel", .12, .05, (x, yc + lo[1] / 2 + .04, .12), "tyre", "X", 14, .01)
        box("Wheel_Boss", (x * .82 - .03, yc + lo[1] / 2 - .02, .08), (x * .82 + .03, yc + lo[1] / 2 + .05, .2), "bin_green", .004)
    box("Front_Foot", (-.2, yc - lo[1] / 2 - .02, 0), (.2, yc - lo[1] / 2 + .08, z0 + .02), "bin_green", .004)
    # the lid, hinged at the back top
    parts = [box("Lid", (-hi[0] / 2 - .02, yc - hi[1] / 2 - .035, z1 + .002), (hi[0] / 2 + .02, yb + .01, z1 + .03), "bin_green", .01),
             box("Lid_Lip", (-.15, yc - hi[1] / 2 - .05, z1 - .01), (.15, yc - hi[1] / 2 - .03, z1 + .03), "bin_green", .004)]
    lc = colbox("Lid", (-hi[0] / 2 - .02, yc - hi[1] / 2 - .05, z1), (hi[0] / 2 + .02, yb + .01, z1 + .03), "plastic")
    R2.lid(parts, Vector((0, yb + .01, z1 + .002)), [lc], ajar=-8)
    slot((0, yc - .05, z0 + .03), 0)


def bike_wheel(m):
    """A bicycle wheel (rim, tyre, hub, spokes) in the local XZ plane at m, its rim bent out of true."""
    n = 28
    rim, tyre = [], []
    for k in range(n):
        a = 2 * math.pi * k / n
        bend = .05 * max(0.0, math.cos(a - 1.0)) ** 3
        rim.append(tuple(m @ Vector((.31 * math.cos(a), bend, .31 * math.sin(a)))))
        tyre.append(tuple(m @ Vector((.335 * math.cos(a), bend, .335 * math.sin(a)))))
    sweep("Rim", rim, .012, "steel", 4, closed=True, caps=False)
    sweep("Tyre", tyre, .02, "tyre", 5, closed=True, caps=False)
    tube("Hub", tuple(m @ Vector((0, -.05, 0))), tuple(m @ Vector((0, .05, 0))), .025, "steel", 8)
    for k in range(12):
        a = 2 * math.pi * k / 12
        tube("Spoke", tuple(m @ Vector((0, .03 * (-1) ** k, 0))), rim[round(k * n / 12) % n], .0025, "steel", 3)


def build_bike_rack():
    """A row of five steel hoop stands bolted to the paving (new), a bent bicycle wheel still D-locked to one of them,
    the rest of the bike long gone."""
    street_props_mats()
    for k in range(5):
        x = -1.6 + k * .8
        pts = [(x, -.35, 0)] + [(x, -.35 + .35 * (1 - math.cos(math.pi * j / 8)), .75 + .1 * math.sin(math.pi * j / 8))
                                for j in range(9)] + [(x, .35, 0)]
        sweep("Stand", pts, .03, "bollard_grey", 8)
        for y in (-.35, .35):
            box("Foot_Plate", (x - .07, y - .07, 0), (x + .07, y + .07, .012), "steel", .003)
        R2.beam_col("Stand", (x, -.35, 0), (x, -.35, .8), .07, "metal_heavy")
        R2.beam_col("Stand", (x, .35, 0), (x, .35, .8), .07, "metal_heavy")
        R2.beam_col("Stand", (x, -.35, .82), (x, .35, .82), .07, "metal_heavy")
    # the wheel leaning on the second stand, locked to it
    m = Matrix.Translation((-.85, -.05, .36)) @ Matrix.Rotation(math.radians(80), 4, "Z") @ Matrix.Rotation(math.radians(-14), 4, "X")
    bike_wheel(m)
    pts = [(-.82, -.25, .4), (-.82, -.25, .58), (-.8, -.15, .66), (-.8, -.05, .62), (-.8, -.05, .45)]
    sweep("D_Lock", pts, .012, "jerry_red", 6)
    box("Lock_Body", (-.83, -.28, .36), (-.77, -.02, .42), "graphite", .01)


# ============================================================================================== batch 5: junk
def junk_mats():
    street_props_mats()
    addmat("bag_grey", "BinBagGrey", "fabric", None, (.10, .11, .12), rough=.35)
    addmat("bag_blue", "BinBagBlue", "fabric", None, (.10, .16, .24), rough=.4)
    texmat("mattress", "Mattress", "fabric", "fabric_soft.png", (.66, .62, .52), .9, .3)
    addmat("mattress_stain", "MattressStain", "fabric", None, (.42, .35, .22), rough=.9)
    addmat("skip_green", "SkipGreen", "sheet_metal", "truck_paint_white", (.20, .30, .21), rough=.6)
    addmat("skip_yellow", "SkipYellow", "sheet_metal", "metal_painted_yellow", (.95, .9, .8), rough=.6)
    addmat("scrap_dark", "ScrapDark", "sheet_metal", None, (.17, .15, .13), rough=.75)
    addmat("dumpster_grey", "DumpsterGrey", "plastic", "truck_paint_white", (.22, .25, .27), rough=.55)


def blob(name, centre, size, mat, seed, floor=None, rough=.06, sub=2):
    """A soft lumpy body (a bin bag, a heap): an icosphere scaled to size, jittered along its normals, its bottom
    pressed flat on `floor` (default: z 0)."""
    import bmesh
    rng = random.Random(seed)
    bm = bmesh.new()
    bmesh.ops.create_icosphere(bm, subdivisions=sub, radius=1.0)
    for v in bm.verts:
        n = v.co.normalized()
        v.co = n * (1 + rng.uniform(-rough, rough))
        v.co.x *= size[0] / 2
        v.co.y *= size[1] / 2
        v.co.z *= size[2] / 2
        v.co += Vector(centre)
    fl = 0.0 if floor is None else floor
    for v in bm.verts:
        if v.co.z < fl:
            v.co.z = fl
    uvl = bm.loops.layers.uv.new("UVMap")
    c = Vector(centre)
    for f in bm.faces:
        for lp in f.loops:
            d = lp.vert.co - c
            lp[uvl].uv = (math.atan2(d.y, d.x) / (2 * math.pi) * size[0] * 2, d.z)
    me = bpy.data.meshes.new(name)
    bm.to_mesh(me)
    bm.free()
    ob = bpy.data.objects.new(name, me)
    bpy.context.scene.collection.objects.link(ob)
    me.materials.append(BL.M[mat])
    ob.parent = RB.R
    C.bc.shade_smooth(ob, 60)
    return ob


def bin_bag(centre, size, mat, seed, tilt=0.0, floor=None, split=False):
    """A tied bin bag slumped under its own weight: a lumpy body, a gathered tuft and two tied ears on top; split ones
    spill a few scraps."""
    rng = random.Random(seed)
    ob = blob("Bin_Bag", centre, size, mat, seed, floor, rough=.11)
    top = Vector(centre) + Vector((rng.uniform(-.04, .04), rng.uniform(-.04, .04), size[2] / 2 - .03))
    neck = Matrix.Translation(top) @ Matrix.Rotation(math.radians(tilt), 4, "X")
    lathe("Bag_Neck", [(0, 0), (.04, 0), (.018, .04), (.025, .06), (0, .065)], mat, 6).data.transform(neck)
    for s_ in (-1, 1):
        obox("Bag_Ear", (.07, .012, .05), neck @ at((s_ * .04, 0, .07), s_ * 25, 0, s_ * 35), mat, .006)
    if split:
        for k in range(4):
            obox("Scrap", (rng.uniform(.06, .12), rng.uniform(.05, .1), .004),
                 at((centre[0] + rng.uniform(-.35, .35), centre[1] - size[1] / 2 - rng.uniform(.02, .2), .002 + k * .0006),
                    rng.uniform(0, 180)), rng.choice(("paper", "manila", "cardboard")), .0)
    return ob


def build_bin_bag_heap():
    """A heap of tied bin bags (new): black, dark grey and one blue, slumped against each other, one split open with
    scraps spilling out."""
    junk_mats()
    rng = random.Random(51)
    bags = [((-.38, -.12, .15), (.62, .52, .34), "bag_black"), ((.18, -.16, .16), (.66, .56, .36), "bag_grey"),
            ((.66, .06, .14), (.56, .5, .3), "bag_black"), ((-.1, .32, .16), (.6, .54, .34), "bag_blue"),
            ((.4, .38, .15), (.58, .5, .32), "bag_black"), ((-.68, .28, .13), (.52, .46, .28), "bag_grey"),
            ((.02, .1, .4), (.56, .5, .3), "bag_black"), ((-.36, .14, .42), (.5, .46, .28), "bag_grey")]
    for k, (c, sz, mat) in enumerate(bags):
        floor = None if c[2] < .3 else c[2] - sz[2] * .36
        bin_bag(c, sz, mat, 60 + k, rng.uniform(-20, 20), floor, split=(k == 1))
        lo = (c[0] - sz[0] * .45, c[1] - sz[1] * .45, max(0, c[2] - sz[2] / 2))
        hi = (c[0] + sz[0] * .45, c[1] + sz[1] * .45, c[2] + sz[2] / 2)
        colbox("Bag", lo, hi, "fabric")


def broken_chair(m):
    """A wooden kitchen chair with one leg snapped off, at m (seat centre over the origin)."""
    obox("Chair_Seat", (.42, .4, .03), m @ Matrix.Translation((0, 0, .45)), "wood", .006)
    for sx, sy, ok in ((-1, -1, True), (1, -1, True), (-1, 1, True), (1, 1, False)):
        h = .45 if ok else .16
        obox("Chair_Leg", (.035, .035, h), m @ Matrix.Translation((sx * .17, sy * .16, .45 - h / 2)), "wood", .004)
    for sx in (-1, 1):
        obox("Chair_Back_Post", (.035, .035, .45), m @ Matrix.Translation((sx * .17, .18, .69)), "wood", .004)
    for z in (.72, .86):
        obox("Chair_Rail", (.34, .02, .06), m @ Matrix.Translation((0, .18, z)), "wood", .004)


def build_flytip_pile():
    """A fly-tipped pile on a verge (new): a stained mattress folded over cartons, bin bags, a broken chair on its
    side, a split carton, scattered paper."""
    junk_mats()
    # cartons under the mattress
    RB.carton("Carton", (-.6, -.2, 0), (-.05, .3, .42), 8)
    RB.carton("Carton", (-.45, -.15, .42), (-.1, .2, .7), -12, open_flaps=True)
    RB.carton("Carton", (.35, .25, 0), (.85, .7, .35), 30)
    # the mattress: one half flat on the ground, the other folded up over the cartons
    obox("Mattress", (.9, .95, .18), at((.15, -.65, .09), 6), "mattress", .05, "fabric")
    fold = at((.0, -.18, .2), 6) @ Matrix.Rotation(math.radians(38), 4, "X") @ Matrix.Translation((0, .47, .0))
    obox("Mattress_Fold", (.9, .95, .18), fold, "mattress", .05, "fabric")
    obox("Stain", (.3, .22, .004), at((.25, -.6, .181), 20), "mattress_stain", .0)
    for k in range(4):
        obox("Quilt_Line", (.86, .012, .004), at((.15, -.95 + k * .2, .181), 6), "mattress_stain", .0)
    bin_bag((.85, -.3, .15), (.62, .52, .34), "bag_black", 71)
    bin_bag((1.3, .05, .14), (.56, .5, .32), "bag_grey", 72, split=True)
    bin_bag((-.95, .45, .14), (.54, .5, .3), "bag_blue", 73)
    broken_chair(at((-1.1, -.5, .2), 30, 0, 90) @ Matrix.Translation((0, 0, -.2)))
    papers(5, (-1.2, -1.2, 1.4, -.9), 0, 74, ("paper", "manila", "cardboard"))
    for (cx, cy), (sx, sy, sz) in (((.85, -.3), (.62, .52, .34)), ((1.3, .05), (.56, .5, .32)), ((-.95, .45), (.54, .5, .3))):
        colbox("Bag", (cx - sx * .42, cy - sy * .42, 0), (cx + sx * .42, cy + sy * .42, sz * .95), "fabric")


def build_skip():
    """A builders' skip (new): a tapered green steel body with sloped ends, rolled top rails, pressed side ribs, four
    lifting lugs with their chains hanging, skids underneath; empty but for rubble dust and a broken plank, rust on the
    rails."""
    junk_mats()
    Lt, Lb, Wt, Wb, H = 3.7, 2.6, 1.8, 1.6, 1.25
    z0 = .1
    t = .02
    # body: floor plus four walls as closed slabs between the bottom and top outlines
    def outline(L, W, z, inset=0.0):
        return [(-L / 2 + inset, -W / 2 + inset, z), (L / 2 - inset, -W / 2 + inset, z), (L / 2 - inset, W / 2 - inset, z),
                (-L / 2 + inset, W / 2 - inset, z)]
    ob0, ob1 = outline(Lb, Wb, z0), outline(Lt, Wt, z0 + H)
    ib0, ib1 = outline(Lb, Wb, z0, t), outline(Lt, Wt, z0 + H, t)
    for i in range(4):
        j = (i + 1) % 4
        vs = [ob0[i], ob0[j], ib0[j], ib0[i], ob1[i], ob1[j], ib1[j], ib1[i]]
        ob = C.mesh("Skip_Wall", vs, BOX_FACES, BL.M["skip_green"], None)
        ob.parent = RB.R
        RB.finish_mesh(ob, .004)
        C.col_mesh("Skip_Wall", vs, BOX_FACES, "sheet_metal").parent = RB.R
    fl = [(x, y, z0) for x, y, _ in ib0] + [(x, y, z0 + .03) for x, y, _ in ib0]
    ob = C.mesh("Skip_Floor", fl, BOX_FACES, BL.M["skip_green"], None)
    ob.parent = RB.R
    RB.finish_mesh(ob, 0)
    C.col_mesh("Skip_Floor", [(x, y, 0) for x, y, _ in ib0] + [(x, y, z0 + .03) for x, y, _ in ib0], BOX_FACES,
               "sheet_metal").parent = RB.R
    # top rails
    zt = z0 + H
    for sy in (-1, 1):
        tube("Top_Rail", (-Lt / 2, sy * Wt / 2, zt), (Lt / 2, sy * Wt / 2, zt), .035, "skip_green", 8)
    for sx in (-1, 1):
        tube("Top_Rail", (sx * Lt / 2, -Wt / 2, zt), (sx * Lt / 2, Wt / 2, zt), .035, "skip_green", 8)
    # side ribs: vertical pressings following the side slope
    for sy in (-1, 1):
        for k in range(5):
            x = -1.0 + k * .5
            a = (x * Lb / Lt, sy * (Wb / 2 + .02), z0 + .05)
            b = (x, sy * (Wt / 2 + .02), zt - .06)
            bar("Side_Rib", a, b, .05, "skip_green")
    # skids and lugs with chains
    for sy in (-1, 1):
        box("Skid", (-Lb / 2, sy * .55 - .06, 0), (Lb / 2, sy * .55 + .06, z0), "graphite", .006)
    for sx in (-1, 1):
        for sy in (-1, 1):
            x, y = sx * (Lb / 2 + .25), sy * (Wb / 2 + .06)
            box("Lug_Plate", (x - .08, y - .02 * sy - .02, .45), (x + .08, y + .02, .65), "skip_green", .004)
            tube("Lug_Pin", (x, y, .55), (x, y + sy * .1, .55), .03, "steel", 8)
            sweep("Lug_Chain", [(x, y + sy * .1, .55), (x + sx * .02, y + sy * .12, .4), (x - sx * .04, y + sy * .1, .3),
                                (x - sx * .08, y + sy * .06, .33)], .012, "steel", 5)
    obox("Plank", (1.4, .2, .03), at((.2, .1, z0 + .2), 25, 0, -8), "wood", .004)
    lathe("Rubble_Dust", [(0, z0 + .03), (.5, z0 + .03), (.25, z0 + .08), (0, z0 + .09)], "concrete", 10).data.transform(
        Matrix.Translation((-.5, -.2, 0)))


def build_dumpster():
    """A 1100 l four-wheel bin (barrel, lootable): a dark grey body with ribbed sides, side lifting pins and push
    handles, a split lid on a back hinge with one half cracked open (OPEN_LID_0) and the other just off its seat
    (OPEN_LID_1), four casters; dirty inside, LOOT_SLOT_0-1 on the floor."""
    junk_mats()
    W, D, H, z0 = 1.37, 1.07, 1.2, .2
    t = .02
    hw, hd = W / 2, D / 2

    def slab(name, vs):
        ob = C.mesh(name, vs, BOX_FACES, BL.M["dumpster_grey"], None)
        ob.parent = RB.R
        RB.finish_mesh(ob, .004)
        C.col_mesh(name, vs, BOX_FACES, "plastic").parent = RB.R
    lo, hi = (W - .1, D - .1), (W, D)

    def ring(sx, sy, z, inset=0.0):
        return [(-sx / 2 + inset, -sy / 2 + inset, z), (sx / 2 - inset, -sy / 2 + inset, z), (sx / 2 - inset, sy / 2 - inset, z),
                (-sx / 2 + inset, sy / 2 - inset, z)]
    o0, o1, i0, i1 = ring(*lo, z0), ring(*hi, z0 + H), ring(*lo, z0, t), ring(*hi, z0 + H, t)
    for i in range(4):
        j = (i + 1) % 4
        slab("Bin_Wall", [o0[i], o0[j], i0[j], i0[i], o1[i], o1[j], i1[j], i1[i]])
    slab("Bin_Floor", [(x, y, z0) for x, y, _ in i0] + [(x, y, z0 + .03) for x, y, _ in i0])
    zt = z0 + H
    box("Rim", (-hw - .015, -hd - .03, zt - .05), (hw + .015, -hd + .01, zt), "dumpster_grey", .006)
    for k in range(5):
        x = -.5 + k * .25
        box("Front_Rib", (x - .03, -hd - .01, z0 + .1), (x + .03, -hd + .03, zt - .08), "dumpster_grey", .006)
    for sx in (-1, 1):
        tube("Lift_Pin", (sx * (hw - .03), 0, zt - .25), (sx * (hw + .09), 0, zt - .25), .04, "steel", 10)
        for y in (-.3, .3):
            xa, xb = sorted((sx * (hw - .04), sx * (hw + .06)))
            box("Handle_Mount", (xa, y - .03, zt - .5), (xb, y + .03, zt - .44), "dumpster_grey", .004)
        tube("Push_Handle", (sx * (hw + .05), -.33, zt - .47), (sx * (hw + .05), .33, zt - .47), .02, "steel", 8)
    for sx in (-1, 1):
        for sy in (-1, 1):
            x, y = sx * (hw - .15), sy * (hd - .15)
            box("Caster_Plate", (x - .06, y - .06, z0 - .02), (x + .06, y + .06, z0), "steel", .003)
            box("Caster_Fork", (x - .035, y - .015, .1), (x + .035, y + .015, z0 - .02), "steel", .003)
            cyl("Caster_Wheel", .1, .05, (x, y, .1), "tyre", "X", 14, .01)
    # split lid: two halves on the back hinge line
    yb = hd + .01
    for k, (xa, xb, aj) in enumerate(((-hw - .02, -.005, -8), (.005, hw + .02, -5))):
        parts = [box("Lid", (xa, -hd - .04, zt + .002), (xb, yb, zt + .04), "dumpster_grey", .01),
                 box("Lid_Grip", ((xa + xb) / 2 - .12, -hd - .06, zt + .005), ((xa + xb) / 2 + .12, -hd - .04, zt + .035),
                     "dumpster_grey", .004)]
        lc = colbox("Lid", (xa, -hd - .06, zt), (xb, yb, zt + .04), "plastic")
        R2.lid(parts, Vector(((xa + xb) / 2 * 0, yb, zt + .002)), [lc], ajar=aj, name=str(k))
    slot((-.3, -.1, z0 + .04), 0)
    slot((.3, -.1, z0 + .04), 1)
    lathe("Grime", [(0, z0 + .03), (.35, z0 + .03), (0, z0 + .035)], "oil_stain", 10)


def build_scrap_heap():
    """A heap of scrap metal (new): a low rusty mound buried under bent sheets, pipes, angle iron, a wheel rim, a
    radiator panel and a drum lid, a corrugated sheet sliding off the side."""
    junk_mats()
    rng = random.Random(81)
    A, B, Hm = 1.3, 1.0, .75

    def surf(x, y):
        q = 1 - (x / A) ** 2 - (y / B) ** 2
        return Hm * math.sqrt(q) if q > 0 else 0.0
    addmat("scrap_mound", "ScrapMound", "metal_heavy", None, (.17, .11, .07), rough=.85)
    blob("Mound", (0, 0, 0), (2 * A, 2 * B, 2 * Hm), "scrap_mound", 82, rough=.1)
    for k in range(16):
        a, r = rng.uniform(0, 2 * math.pi), math.sqrt(rng.uniform(0, 1)) * .9
        x, y = A * r * math.cos(a), B * r * math.sin(a)
        obox("Scrap_Sheet", (rng.uniform(.5, 1.0), rng.uniform(.35, .6), .012),
             at((x, y, surf(x, y) - .04), rng.uniform(0, 180), rng.uniform(-30, 30), rng.uniform(-30, 30)),
             rng.choice(("rust", "drum_rust", "steel", "scrap_dark", "drum_blue")), .003)
    for k in range(8):
        a, r = rng.uniform(0, 2 * math.pi), math.sqrt(rng.uniform(0, 1)) * .8
        x, y = A * r * math.cos(a), B * r * math.sin(a)
        p = Vector((x, y, surf(x, y)))
        d = Vector((rng.uniform(-1, 1), rng.uniform(-1, 1), rng.uniform(-.25, .25))).normalized() * rng.uniform(.4, .8)
        tube("Scrap_Pipe", tuple(p - d), tuple(p + d), rng.uniform(.02, .05), rng.choice(("steel", "rust", "galv")), 8)
    for k in range(5):
        a, r = rng.uniform(0, 2 * math.pi), math.sqrt(rng.uniform(0, 1)) * .7
        x, y = A * r * math.cos(a), B * r * math.sin(a)
        p = Vector((x, y, surf(x, y) + .02))
        d = Vector((rng.uniform(-1, 1), rng.uniform(-1, 1), 0)).normalized() * .55
        bar("Angle_Iron", tuple(p - d), tuple(p + d), .05, "drum_rust")
    lathe("Wheel_Rim", [(.12, -.09), (.2, -.09), (.2, -.06), (.24, -.05), (.24, .05), (.2, .06), (.2, .09), (.12, .09),
                        (.12, -.09)], "steel", 16).data.transform(at((1.05, -.55, .22), 30, 70))
    box("Radiator_Panel", (-.35, -.02, -.3), (.35, .02, .3), "drum_blue", .006).data.transform(at((-.75, -.55, .38), -20, -35))
    lathe("Drum_Lid", [(0, 0), (.29, 0), (.3, .02), (0, .02)], "drum_blue", 20).data.transform(
        at((-.2, .45, surf(-.2, .45) - .02), 40, 20))
    corrugated("Corrugated_Sheet", -.8, .8, 0, 0, .9, .03, .1, "galv", 1, .002).data.transform(
        at((1.15, .25, .02), 80, 0, -64))
    RB.frustum_col("Heap", 0, 0, 1.15, 0, .45, Hm, "metal_heavy", 10)


def tyre(name, m, r_out=.32, r_in=.19, w=.2, n=20):
    """A car tyre at m (axis Z through the origin, lying flat), tread lugs on the crown."""
    prof = [(r_in + .02, -w / 2 + .01), (r_in + .05, -w / 2), (r_out - .03, -w / 2 + .005), (r_out, -w / 2 + .04),
            (r_out, w / 2 - .04), (r_out - .03, w / 2 - .005), (r_in + .05, w / 2), (r_in + .02, w / 2 - .01), (r_in, 0)]
    verts, faces = [], []
    for k in range(n):
        a = 2 * math.pi * k / n
        for rr, z in prof:
            verts.append((rr * math.cos(a), rr * math.sin(a), z + w / 2))
    m_ = len(prof)
    for k in range(n):
        q = (k + 1) % n
        for j in range(m_):
            jj = (j + 1) % m_
            faces.append((k * m_ + j, q * m_ + j, q * m_ + jj, k * m_ + jj))
    ob = C.mesh(name, [tuple(m @ Vector(v)) for v in verts], faces, BL.M["tyre"], None)
    ob.parent = RB.R
    RB.finish_mesh(ob, 0, smooth=50)
    return ob


def build_tyre_stack():
    """A stack of five old tyres leaning a little, two lying loose and one standing on its tread (new), rainwater and
    leaves in the top one."""
    junk_mats()
    rng = random.Random(91)
    x, y = 0.0, 0.0
    for k in range(5):
        x += rng.uniform(-.03, .03)
        y += rng.uniform(-.03, .03)
        tyre("Tyre", at((x, y, k * .2), rng.uniform(0, 90)))
    cyl("Stack_Water", .2, .004, (x, y, 4 * .2 + .03), "water", "Z", 16)
    tyre("Tyre", at((.72, -.3, 0), 20))
    tyre("Tyre", at((.85, .35, 0), 70))
    tyre("Tyre", at((-.7, .1, .32), 70, 90) @ Matrix.Translation((0, 0, -.1)))
    for k in range(3):
        leaves(1, (x - .12, y - .12, x + .12, y + .12), 600 + k, 4 * .2 + .034 + k * .0005)
    RB.ngon_prism_col("Stack", 0, 0, .33, 0, 1.0, "plastic", 10)
    RB.ngon_prism_col("Loose", .72, -.3, .32, 0, .2, "plastic", 8)
    RB.ngon_prism_col("Loose", .85, .35, .32, 0, .2, "plastic", 8)
    axis_prism_col("Standing_Tyre", (-.7, .1, .32), .32, .1, "X", "plastic", 10)


# ============================================================================================== batch 6: forest
def forest_mats():
    junk_mats()
    addmat("log_wood", "LogWood", "wood_thick", "wood_boards_stained", (1.05, .92, .78), rough=.85)
    addmat("bark", "Bark", "wood_thick", "bark_mulch", (.75, .65, .55), rough=.95)
    addmat("end_grain", "EndGrain", "wood_thick", None, (.62, .48, .30), rough=.85)
    addmat("plank", "WeatheredPlank", "wood_thin", "wood_boards_stained", (1.2, 1.1, 1.0), rough=.85)
    addmat("felt", "RoofFelt", "cladding", None, (.10, .10, .11), rough=.8)
    addmat("cooler_blue", "CoolerBlue", "plastic", "truck_paint_white", (.20, .36, .55), rough=.45)
    addmat("cooler_white", "CoolerWhite", "plastic", "truck_paint_white", (.80, .80, .76), rough=.45)


def log_x(name, x0, x1, y, z, r, mat="log_wood", verts=10):
    """A log along X from x0 to x1 with its axis at (y, z)."""
    return cyl(name, r, x1 - x0, ((x0 + x1) / 2, y, z), mat, "X", verts)


def log_y(name, y0, y1, x, z, r, mat="log_wood", verts=10):
    return cyl(name, r, y1 - y0, (x, (y0 + y1) / 2, z), mat, "Y", verts)


def build_foresters_hut():
    """The forester's hut (new, a small building): a 5 x 4 m log cabin with notched corners and proud log ends, a
    front porch on posts under the roof's extension, a plank door standing open inward, two windows with frames (one
    pane broken), a third in the side, plank gables, a shingle roof on purlins with a ridge board, a stove pipe with a
    rain cap, a plank floor inside left empty for furniture. Enterable; collision walls, floor, porch and roof."""
    forest_mats()
    W, D, He = 5.0, 4.0, 2.4
    hw, hd = W / 2, D / 2
    r = .11
    n = int(He / (2 * r))
    z_floor = .3
    # stone footings and the floor
    for x in (-hw + .1, 0, hw - .1):
        for y in (-hd + .1, hd - .1):
            box("Footing_Stone", (x - .15, y - .15, 0), (x + .15, y + .15, z_floor), "concrete", .03)
    box("Floor", (-hw + r, -hd + r, z_floor), (hw - r, hd - r, z_floor + .05), "plank", .0, col="wood_thick")
    door_x, door_w, door_h = -.6, .9, 2.0
    win = [("front", 1.0, 1.9, .95, 1.7), ("side", -.6, .6, .95, 1.6), ("back", -1.4, -.6, 1.0, 1.6)]
    # wall courses: front/back logs along X, side logs along Y, offset half a log so the corners interlock
    for k in range(n):
        zx = z_floor + r + k * 2 * r
        zy = zx + r
        for sy, wall in ((-1, "front"), (1, "back")):
            cuts = []
            if wall == "front" and zx - r < z_floor + door_h:
                cuts.append((door_x, door_x + door_w))
            for wn, a, b, z0, z1 in win:
                if wn == wall and z0 < zx + r and zx - r < z1:
                    cuts.append((a, b))
            xs = [-hw - .25] + [v for c in sorted(cuts) for v in c] + [hw + .25]
            for a, b in zip(xs[0::2], xs[1::2]):
                if b - a > .05:
                    log_x("Log", a, b, sy * (hd - r), zx, r)
        if zy + r <= z_floor + He + r:
            for sx, wall in ((-1, "left"), (1, "side")):
                cuts = []
                for wn, a, b, z0, z1 in win:
                    if wn == wall and z0 < zy + r and zy - r < z1:
                        cuts.append((a, b))
                ys = [-hd - .25] + [v for c in sorted(cuts) for v in c] + [hd + .25]
                for a, b in zip(ys[0::2], ys[1::2]):
                    if b - a > .05:
                        log_y("Log", a, b, sx * (hw - r), zy, r)
    zt = z_floor + n * 2 * r + r
    # door frame and the door standing open inward
    yf = -hd + r
    for x in (door_x, door_x + door_w):
        box("Door_Jamb", (x - .04, yf - r - .02, z_floor), (x + .04, yf + r + .02, z_floor + door_h), "plank", .006)
    box("Door_Head", (door_x - .04, yf - r - .02, z_floor + door_h), (door_x + door_w + .04, yf + r + .02,
                                                                       z_floor + door_h + .1), "plank", .006)
    hm = Matrix.Translation((door_x + .04, yf + r, 0)) @ Matrix.Rotation(math.radians(72), 4, "Z")
    for k in range(5):
        obox("Door_Plank", (.16, .04, door_h - .04), hm @ Matrix.Translation((.09 + k * .165, .02, z_floor + door_h / 2)), "plank", .004)
    for z in (.4, 1.6):
        obox("Door_Ledge", (.8, .03, .12), hm @ Matrix.Translation((.42, .055, z_floor + z)), "plank", .004)
    C.col_mesh("Door", RB.box_corners((.84, .08, door_h), hm @ Matrix.Translation((.42, .04, z_floor + door_h / 2))),
               BOX_FACES, "wood_thick").parent = RB.R
    # window frames (front and back along X, side along Y), one broken pane
    for wn, a, b, z0, z1 in win:
        if wn in ("front", "back"):
            y = (-1 if wn == "front" else 1) * (hd - r)
            for x in (a, b):
                box("Window_Jamb", (x - .035, y - r - .02, z_floor + z0 - .05), (x + .035, y + r + .02, z_floor + z1 + .05), "plank", .004)
            for z in (z0 - .05, z1):
                box("Window_Sill", (a - .035, y - r - .03, z_floor + z), (b + .035, y + r + .02, z_floor + z + .05), "plank", .004)
            box("Window_Bar", ((a + b) / 2 - .015, y - .015, z_floor + z0), ((a + b) / 2 + .015, y + .015, z_floor + z1), "plank", .0)
            box("Window_Pane", (a + .035, y - .004, z_floor + z0), ((a + b) / 2 - .015, y + .004, z_floor + z1), "glass", .0)
            if wn == "back":
                box("Window_Pane", ((a + b) / 2 + .015, y - .004, z_floor + z0), (b - .035, y + .004, z_floor + z1), "glass", .0)
            else:
                prism("Pane_Shard", [((a + b) / 2 + .015, z_floor + z0), (b - .035, z_floor + z0), (b - .035, z_floor + z0 + .25),
                                     ((a + b) / 2 + .1, z_floor + z0 + .12)], "Y", y - .004, y + .004, "glass")
        else:
            x = hw - r
            for y in (a, b):
                box("Window_Jamb", (x - r - .02, y - .035, z_floor + z0 - .05), (x + r + .02, y + .035, z_floor + z1 + .05), "plank", .004)
            for z in (z0 - .05, z1):
                box("Window_Sill", (x - r - .02, a - .035, z_floor + z), (x + r + .03, b + .035, z_floor + z + .05), "plank", .004)
            box("Window_Pane", (x - .004, a + .035, z_floor + z0), (x + .004, b - .035, z_floor + z1), "glass", .0)
    # wall collision with the door and window gaps
    for sy in (-1, 1):
        y0, y1 = sorted((sy * hd, sy * (hd - 2 * r)))
        if sy < 0:
            colbox("Wall", (-hw, y0, z_floor), (door_x, y1, zt), "wood_thick")
            colbox("Wall", (door_x + door_w, y0, z_floor), (1.0, y1, zt), "wood_thick")
            colbox("Wall", (1.9, y0, z_floor), (hw, y1, zt), "wood_thick")
            colbox("Wall", (1.0, y0, z_floor), (1.9, y1, z_floor + .9), "wood_thick")
            colbox("Wall", (1.0, y0, z_floor + 1.75), (1.9, y1, zt), "wood_thick")
            colbox("Wall", (door_x, y0, z_floor + door_h), (door_x + door_w, y1, zt), "wood_thick")
        else:
            colbox("Wall", (-hw, y0, z_floor), (hw, y1, zt), "wood_thick")
    for sx in (-1, 1):
        x0, x1 = sorted((sx * hw, sx * (hw - 2 * r)))
        if sx < 0:
            colbox("Wall", (x0, -hd, z_floor), (x1, hd, zt), "wood_thick")
        else:
            colbox("Wall", (x0, -hd, z_floor), (x1, -.6, zt), "wood_thick")
            colbox("Wall", (x0, .6, z_floor), (x1, hd, zt), "wood_thick")
            colbox("Wall", (x0, -.6, z_floor), (x1, .6, z_floor + .9), "wood_thick")
            colbox("Wall", (x0, -.6, z_floor + 1.65), (x1, .6, zt), "wood_thick")
    # porch: deck on joists and posts, roof carried forward
    pd = 1.6
    for x in (-hw + .1, 0, hw - .1):
        box("Porch_Footing", (x - .12, -hd - pd + .02, 0), (x + .12, -hd - pd + .26, z_floor - .05), "concrete", .02)
        box("Porch_Joist", (x - .05, -hd - pd, z_floor - .2), (x + .05, -hd, z_floor - .05), "plank", .004)
    for k in range(10):
        y = -hd - pd + .02 + k * .159
        box("Deck_Board", (-hw, y, z_floor - .05), (hw, y + .145, z_floor), "plank", .004)
    colbox("Porch", (-hw, -hd - pd, 0), (hw, -hd, z_floor), "wood_thick")
    for x in (-hw + .15, hw - .15):
        box("Porch_Post", (x - .07, -hd - pd + .07, z_floor), (x + .07, -hd - pd + .21, zt - .39), "log_wood", .02,
            col="wood_thick")
    box("Porch_Beam", (-hw - .1, -hd - pd + .05, zt - .39), (hw + .1, -hd - pd + .23, zt - .21), "log_wood", .02)
    ya, za, yb, zb = -hd + .05, zt + .12, -hd - pd - .25, zt - .22
    pm = Matrix.Translation((0, (ya + yb) / 2, (za + zb) / 2 + .03)) @ Matrix.Rotation(math.atan2(za - zb, ya - yb), 4, "X")
    obox("Porch_Roof", (W + .5, math.hypot(ya - yb, za - zb), .05), pm, "roof", .01, "wood_thick")
    box("Porch_Step", (door_x - .2, -hd - pd - .35, 0), (door_x + door_w + .2, -hd - pd, .15), "plank", .01, col="wood_thick")
    # gables, purlins and the roof (ridge along X)
    pitch = math.radians(32)
    rise = (hd + .3) * math.tan(pitch)
    zr = zt + rise
    for sx in (-1, 1):
        x0, x1 = sorted((sx * (hw - .02), sx * (hw - .06)))
        prism("Gable", [(-hd, zt - .03), (hd, zt - .03), (0, zr - .05)], "X", x0, x1, "plank", .0)
    for y in (-hd + .4, 0.0, hd - .4):
        zz = zt + (hd + .3 - abs(y)) * math.tan(pitch) - .02
        box("Purlin", (-hw - .4, y - .06, zz - .1), (hw + .4, y + .06, zz), "log_wood", .01)
    for sy in (-1, 1):
        run = hd + (.1 if sy < 0 else .3)
        L = run / math.cos(pitch)
        c = Vector((0, sy * run / 2, zr - run / 2 * math.tan(pitch)))
        m = Matrix.Translation(c) @ Matrix.Rotation(-sy * pitch, 4, "X")
        obox("Roof", (W + .9, L, .06), m, "roof", .01, "wood_thick")
        obox("Roof_Fascia", (W + .9, .04, .14), Matrix.Translation(c) @ Matrix.Rotation(-sy * pitch, 4, "X")
             @ Matrix.Translation((0, sy * L / 2, -.04)), "plank", .004)
    box("Ridge_Board", (-hw - .45, -.06, zr - .02), (hw + .45, .06, zr + .06), "plank", .01)
    tube("Stove_Pipe", (1.4, .8, zr - .7), (1.4, .8, zr + .9), .07, "steel", 10)
    cyl("Pipe_Cap", .14, .03, (1.4, .8, zr + .97), "graphite", "Z", 12)
    for x in (1.36, 1.44):
        box("Cap_Stay", (x - .005, .79, zr + .9), (x + .005, .81, zr + .96), "steel", .0)
    for k in range(10):
        leaves(1, (-hw, -hd - pd, hw, -hd), 700 + k, z_floor + k * .0003)


def build_hunting_stand():
    """A hunter's high seat (new): four splayed pole legs with cross braces, a closed plank box at 3.5 m with a
    shooting slot on three sides, a felt-covered mono-pitch roof, a walkable floor, a ladder up the back to a doorway.
    Weathered grey wood, a missing plank, needles on the floor."""
    forest_mats()
    zf = 3.5
    lo, hi = 1.3, .75
    for sx in (-1, 1):
        for sy in (-1, 1):
            tube("Leg", (sx * lo, sy * lo, 0), (sx * hi, sy * hi, zf + 1.3), .07, "log_wood", 8)
            R2.beam_col("Leg", (sx * lo, sy * lo, 0), (sx * hi, sy * hi, zf), .14, "wood_thick")

    def leg_at(sx, sy, z):
        f = z / (zf + 1.3)
        return (sx * (lo + (hi - lo) * f), sy * (lo + (hi - lo) * f), z)
    for (ax, ay), (bx, by) in (((-1, -1), (1, -1)), ((1, -1), (1, 1)), ((1, 1), (-1, 1)), ((-1, 1), (-1, -1))):
        tube("Brace", leg_at(ax, ay, .5), leg_at(bx, by, 2.3), .04, "log_wood", 6)
        tube("Brace", leg_at(bx, by, .5), leg_at(ax, ay, 2.3), .04, "log_wood", 6)
        tube("Ring_Rail", leg_at(ax, ay, zf - .05), leg_at(bx, by, zf - .05), .05, "log_wood", 6)
    # floor and the plank box
    c = hi + .07
    box("Floor", (-c, -c, zf), (c, c, zf + .05), "plank", .004, col="wood_thick")
    zb = zf + .05
    slot_z0, slot_z1 = zb + .85, zb + 1.1
    for k in range(9):
        z = zb + k * .145
        if slot_z0 - .01 < z < slot_z1 - .02:
            continue
        for sy in (-1, 1):
            box("Wall_Plank", (-c, sy * c - (.025 if sy > 0 else 0), z), (c, sy * c + (0 if sy > 0 else .025), z + .14), "plank", .003)
        for sx in (-1, 1):
            if (sx, k) == (1, 2):
                continue                          # a missing plank
            box("Wall_Plank", (sx * c - (.025 if sx > 0 else 0), -c + .025, z), (sx * c + (0 if sx > 0 else .025), c - .025, z + .14),
                "plank", .003)
    zr0 = zb + 9 * .145
    for sx in (-1, 1):
        for sy in (-1, 1):
            box("Corner_Post", (sx * c - .03, sy * c - .03, zb), (sx * c + .03, sy * c + .03, zr0 + .2), "log_wood", .006)
    colbox("Box_Wall", (-c, -c, zb), (c, -c + .025, slot_z0), "wood_thick")
    colbox("Box_Wall", (-c, c - .025, zb), (c, c, slot_z0), "wood_thick")
    colbox("Box_Wall", (-c, -c, zb), (-c + .025, c, slot_z0), "wood_thick")
    colbox("Box_Wall", (c - .025, -c, zb), (c, c, slot_z0), "wood_thick")
    m = at((0, 0, zr0 + .25), 0, -9)
    obox("Roof", (2 * c + .5, 2 * c + .5, .05), m, "felt", .008, "wood_thick")
    obox("Roof_Deck", (2 * c + .45, 2 * c + .45, .03), m @ Matrix.Translation((0, 0, -.04)), "plank", .003)
    # ladder up the back
    for x in (-.25, .25):
        tube("Ladder_Stile", (x, c + 1.2, 0), (x, c + .05, zf + .3), .045, "log_wood", 8)
    for k in range(11):
        f = (k + 1) / 12
        tube("Ladder_Rung", (-.27, c + 1.2 - 1.15 * f, (zf + .3) * f), (.27, c + 1.2 - 1.15 * f, (zf + .3) * f), .025, "log_wood", 6)
    la, lb = Vector((0, c + 1.2, 0)), Vector((0, c + .05, zf + .3))
    lm = Matrix.Translation((la + lb) / 2) @ (lb - la).to_track_quat("Z", "Y").to_matrix().to_4x4()
    C.col_mesh("Ladder", RB.box_corners((.6, .1, (lb - la).length), lm), BOX_FACES, "wood_thick").parent = RB.R
    for k in range(6):
        leaves(1, (-c + .1, -c + .1, c - .1, c - .1), 720 + k, zf + .05 + k * .0005)


def split_log(m, L, r, mat_face="end_grain", mat_bark="bark"):
    """A quarter-split firewood log along local X (length L, radius r) at m: two split faces and a bark back."""
    pts = [(0, 0)] + [(r * math.cos(math.radians(a)), r * math.sin(math.radians(a))) for a in range(0, 91, 30)]
    verts = [(-L / 2, y, z) for y, z in pts] + [(L / 2, y, z) for y, z in pts]
    n = len(pts)
    faces = [tuple(reversed(range(n))), tuple(range(n, 2 * n))] + [(k, (k + 1) % n, n + (k + 1) % n, n + k) for k in range(n)]
    ob = C.mesh("Split_Log", [tuple(m @ Vector(v)) for v in verts], faces, BL.M[mat_bark], None)
    ob.parent = RB.R
    RB.finish_mesh(ob, 0, smooth=40)
    return ob


def build_woodpile():
    """A firewood store (new): split logs stacked on two rails between end posts under a corrugated lean-to roof, a
    chopping block with an axe left in it, chips and bark on the ground."""
    forest_mats()
    L, D = 2.4, .5
    for y in (-.15, .15):
        box("Rail", (-L / 2, y - .05, 0), (L / 2, y + .05, .1), "log_wood", .01)
    rng = random.Random(77)
    rows = 10
    for k in range(rows):
        z = .1 + k * .108
        for j in range(18):
            x = -L / 2 + .07 + j * .13
            ang = rng.choice((0, 90, 180, 270)) + rng.uniform(-15, 15)
            split_log(at((0, rng.uniform(-.02, .02), 0)) @ Matrix.Translation((x, 0, z + .05)) @ Matrix.Rotation(math.radians(90), 4, "Z")
                      @ Matrix.Rotation(math.radians(ang), 4, "X") @ Matrix.Translation((0, -.05, -.05)), D * .9, .13)
    for x in (-L / 2 - .06, L / 2 + .06):
        box("End_Post", (x - .05, -.3, 0), (x + .05, -.2, 1.55), "log_wood", .01)
        box("End_Post", (x - .05, .2, 0), (x + .05, .3, 1.75), "log_wood", .01)
        tube("End_Brace", (x, -.25, .1), (x, .25, .1), .03, "log_wood", 6)
    corrugated("Roof", -L / 2 - .2, L / 2 + .2, 0, -.45, .45, .02, .08, "galv", 1, .002).data.transform(
        Matrix.Translation((0, 0, 1.68)) @ Matrix.Rotation(math.radians(90), 4, "X") @ Matrix.Rotation(math.radians(-13), 4, "X"))
    colbox("Stack", (-L / 2 - .1, -D / 2, 0), (L / 2 + .1, D / 2, 1.25), "wood_thick")
    cyl("Chopping_Block", .22, .45, (1.7, -.6, .225), "log_wood", "Z", 14)
    cyl("Block_Top", .21, .01, (1.7, -.6, .455), "end_grain", "Z", 14)
    obox("Axe_Handle", (.04, .04, .6), at((1.75, -.6, .7), 0, 0, 25), "log_wood", .01)
    obox("Axe_Head", (.16, .03, .09), at((1.66, -.6, .47), 0, 0, 25), "steel", .006)
    RB.ngon_prism_col("Block", 1.7, -.6, .22, 0, .46, "wood_thick", 8)
    for k in range(10):
        leaves(1, (-1.4, -.9, 2.0, -.35), 730 + k, k * .0004, ("end_grain", "bark"))


def build_log_stack():
    """A stack of felled logs (new): nine 5 m trunks in a 4-3-2 pyramid on two skid logs, held by stakes, a chain
    across the top, bark-covered with pale end grain and a spray-painted blank tally mark."""
    forest_mats()
    L = 5.0
    for x in (-1.6, 1.6):
        log_y("Skid", -1.1, 1.1, x, .12, .12, "bark", 10)
    rng = random.Random(81)
    rows = ((4, .26), (3, .25), (2, .24))
    z = .24
    centres = []
    for k, (n, r) in enumerate(rows):
        y0 = -(n - 1) * r
        for j in range(n):
            y = y0 + j * 2 * r
            zc = z + r + (k * -.03)
            rr = r * rng.uniform(.97, 1.03)
            dx = 0.0 if (k, j) == (0, 1) else rng.uniform(-.2, .2)
            if k == 0:
                zc = z + rr - .015
            log_x("Trunk", -L / 2 + dx, L / 2 + dx, y, zc, rr, "bark", 14)
            for sx in (-1, 1):
                cyl("End_Face", rr - .01, .01, (sx * (L / 2 + .005) + dx, y, zc), "end_grain", "X", 14)
            centres.append((y, zc, rr))
        z += 2 * r * .87 - r * .1
    for y in (-1.15, 1.15):
        for x in (-1.6, 1.6):
            tube("Stake", (x, y, 0), (x, y * .95, 1.4), .05, "log_wood", 6)
    yt, zt_, rt = max(centres, key=lambda c: c[1])
    sweep("Chain", [(-.3, -1.15, 1.2), (-.3, -.3, zt_ + rt), (-.3, .3, zt_ + rt), (-.3, 1.15, 1.2)], .012, "steel", 5)
    addmat("tally", "TallyPaint", "wood_thick", None, (.85, .45, .1), rough=.6)
    cyl("Tally", .08, .012, (L / 2 + .02, centres[1][0], centres[1][1]), "tally", "X", 10)
    colbox("Stack", (-L / 2 - .2, -1.1, 0), (L / 2 + .2, 1.1, zt_ + rt), "wood_thick")


def build_log_pile_small():
    """Three loose logs (new): two side by side on the ground, one across them, moss on the bark."""
    forest_mats()
    addmat("moss", "Moss", "concrete", None, (.26, .29, .17), rough=.95)
    for y, L, r in ((-.25, 2.6, .17), (.15, 2.2, .15)):
        log_x("Log", -L / 2, L / 2, y, r, r, "bark", 12)
        for sx in (-1, 1):
            cyl("End_Face", r - .01, .01, (sx * (L / 2 + .005), y, r), "end_grain", "X", 12)
        axis_prism_col("Log", (0, y, r), r, L / 2, "X", "wood_thick", 8)
    m = Matrix.Translation((.3, 0, .3 + .14)) @ Matrix.Rotation(math.radians(80), 4, "Z")
    ob = cyl("Log", .14, 2.0, (0, 0, 0), "bark", "X", 12)
    ob.data.transform(m)
    for sx in (-1, 1):
        e = cyl("End_Face", .13, .01, (sx * 1.005, 0, 0), "end_grain", "X", 12)
        e.data.transform(m)
    C.col_mesh("Log", RB.box_corners((2.0, .26, .26), m), BOX_FACES, "wood_thick").parent = RB.R
    obox("Moss", (.5, .18, .02), at((-.5, -.25, .335), 4), "moss", .008)


def build_cool_box():
    """A camping cool box (cooler, lootable): a blue body with a white lid cracked open on its back hinge (OPEN_LID_0),
    side handles, a latch, a drain plug, a white liner inside with LOOT_SLOT_0."""
    forest_mats()
    W, D, H = .62, .4, .36
    hw, hd = W / 2, D / 2
    t = .03
    box("Cooler_Base", (-hw, -hd, 0), (hw, hd, .03), "cooler_blue", .01)
    for sy in (-1, 1):
        ya, yb = sorted((sy * hd, sy * (hd - t)))
        box("Cooler_Wall", (-hw, ya, .03), (hw, yb, H), "cooler_blue", .01, col="plastic")
    for sx in (-1, 1):
        xa, xb = sorted((sx * hw, sx * (hw - t)))
        box("Cooler_Wall", (xa, -hd + t, .03), (xb, hd - t, H), "cooler_blue", .01, col="plastic")
        box("Handle", (sx * hw - (.0 if sx > 0 else .03), -.1, H - .12), (sx * hw + (.03 if sx > 0 else 0), .1, H - .09), "cooler_white", .006)
    box("Liner", (-hw + t, -hd + t, .03), (hw - t, hd - t, .05), "cooler_white", .0)
    colbox("Base", (-hw, -hd, 0), (hw, hd, .05), "plastic")
    cyl("Drain_Plug", .015, .01, (hw - .06, -hd - .004, .05), "graphite", "Y", 8)
    parts = [box("Lid", (-hw - .005, -hd - .005, H), (hw + .005, hd + .005, H + .05), "cooler_white", .015),
             box("Latch", (-.05, -hd - .02, H - .03), (.05, -hd - .005, H + .03), "graphite", .004)]
    lc = colbox("Lid", (-hw, -hd - .02, H), (hw, hd, H + .05), "plastic")
    R2.lid(parts, Vector((0, hd + .005, H)), [lc], ajar=-8)
    slot((0, 0, .06), 0)


# ============================================================================================== batch 7: building materials
def material_mats():
    forest_mats()
    addmat("block_grey", "ConcreteBlock", "concrete", "concrete_smooth", (.80, .80, .78), rough=.9)
    addmat("block_core", "BlockCore", "concrete", None, (.12, .12, .12), rough=.9)
    addmat("pine", "SawnPine", "wood_thin", "picket_wood_white", (.95, .82, .62), rough=.8)
    addmat("plasterboard", "Plasterboard", "drywall", None, (.82, .82, .80), rough=.9)
    addmat("board_paper", "BoardPaper", "drywall", None, (.70, .64, .52), rough=.9)
    addmat("pvc", "PvcPipe", "plastic", None, (.55, .28, .13), rough=.45)
    addmat("pvc_dark", "PvcInside", "plastic", None, (.18, .09, .05), rough=.6)
    addmat("pipe_concrete", "PipeConcrete", "concrete", "concrete_smooth", (.88, .86, .82), rough=.9)
    addmat("drum_wood", "DrumWood", "wood_thick", "timber_pallets", (1.25, 1.15, 1.0), rough=.85)
    texmat("tarp", "BlueTarp", "fabric", "fabric_ripstop.png", (.14, .27, .46), .7, .5)
    addmat("rope_yellow", "RopeYellow", "fabric", None, (.72, .58, .15), rough=.8)
    addmat("insul_wrap", "InsulationWrap", "plastic", None, (.78, .62, .16), rough=.3)
    texmat("insul_fibre", "InsulationFibre", "fabric", "fabric_soft.png", (.86, .78, .55), .95, .2)


def euro_pallet(x, y, rz=0.0, W=1.2, D=.8):
    """A timber pallet (top boards, nine blocks, three bottom boards) with its top at z 0.144."""
    m = at((x, y, 0), rz)
    for k in range(3):
        yy = -D / 2 + .05 + k * (D - .1) / 2
        obox("Pallet_Bottom", (W, .1, .022), m @ Matrix.Translation((0, yy, .011)), "wood", .003)
        for xx in (-W / 2 + .05, 0, W / 2 - .05):
            obox("Pallet_Block", (.1, .1, .078), m @ Matrix.Translation((xx, yy, .022 + .039)), "wood", .004)
    for k in range(3):
        xx = -W / 2 + .05 + k * (W - .1) / 2
        obox("Pallet_Stringer", (.1, D, .022), m @ Matrix.Translation((xx, 0, .111)), "wood", .003)
    for k in range(5):
        yy = -D / 2 + .05 + k * (D - .1) / 4
        obox("Pallet_Top", (W, .1, .022), m @ Matrix.Translation((0, yy, .133)), "wood", .003)
    C.col_mesh("Pallet", RB.box_corners((W, D, .144), m @ Matrix.Translation((0, 0, .072))), BOX_FACES, "wood_thin").parent = RB.R
    return .144


def strap(points, w=.016):
    """A flat steel packing strap along a closed loop of points."""
    sweep("Strap", points, w / 2, "steel", 4, closed=True, caps=False)


def build_block_pallet():
    """Grey concrete blocks on a pallet (new): five courses of six, the top course showing the two cores of each
    block, two steel straps, one block missing from the top and lying broken on the ground."""
    material_mats()
    z = euro_pallet(0, 0)
    bl, bw, bh = .44, .215, .215
    for k in range(5):
        for i in range(2):
            for j in range(3):
                if (k, i, j) == (4, 1, 2):
                    continue
                x = -bl / 2 - .005 + i * (bl + .01) if k % 2 == 0 else -bl / 2 - .005 + i * (bl + .01)
                y = -bw - .005 + j * (bw + .005)
                box("Block", (x - bl / 2 + .0025, y - bw / 2 + .0025, z), (x + bl / 2 - .0025, y + bw / 2 - .0025, z + bh - .003),
                    "block_grey", .006)
                if k == 4:
                    for cx in (x - .1, x + .1):
                        box("Block_Core", (cx - .07, y - .055, z + bh - .004), (cx + .07, y + .055, z + bh - .002), "block_core", .0)
        z += bh
    top = z
    for x in (-.25, .25):
        strap([(x, -.37, .144), (x, -.37, top + .003), (x, .37, top + .003), (x, .37, .144)])
    obox("Broken_Block", (.25, .215, .2), at((.75, -.5, .1), 30), "block_grey", .02)
    obox("Broken_Block", (.18, .2, .16), at((.95, -.25, .088), 70, 0, 12), "block_grey", .02)
    colbox("Blocks", (-.45, -.33, .144), (.45, .33, top), "concrete")


def build_timber_stack():
    """A banded stack of sawn timber (new): 4.8 m pine boards in six layers separated by sticks, on three bearers, two
    steel bands, a board slipped out at one end."""
    material_mats()
    L = 4.8
    for x in (-1.9, 0, 1.9):
        box("Bearer", (x - .05, -.5, 0), (x + .05, .5, .1), "wood", .006)
    z = .1
    for k in range(6):
        for j in range(6):
            y = -.45 + j * .155
            dx = .35 if (k, j) == (4, 5) else 0.0
            box("Board", (-L / 2 + dx, y, z), (L / 2 + dx, y + .15, z + .047), "pine", .004)
        z += .047
        if k < 5:
            for x in (-1.9, 0, 1.9):
                box("Stick", (x - .022, -.47, z), (x + .022, .47, z + .022), "wood", .003)
            z += .022
    for x in (-1.2, 1.2):
        strap([(x, -.462, .1), (x, -.462, z + .003), (x, .482, z + .003), (x, .482, .1)])
    colbox("Stack", (-L / 2, -.46, 0), (L / 2, .48, z), "wood_thick")


def build_plasterboard_stack():
    """A stack of plasterboard on bearers (new): thirty sheets showing their paper edges, the top sheet with a corner
    snapped off and the broken piece lying across it, dust."""
    material_mats()
    W, D = 2.4, 1.2
    for x in (-1.0, 0, 1.0):
        box("Bearer", (x - .04, -D / 2 - .02, 0), (x + .04, D / 2 + .02, .08), "wood", .006)
    z = .08
    box("Board_Stack", (-W / 2, -D / 2, z), (W / 2, D / 2, z + .3625), "plasterboard", .002)
    for k in range(14):
        zz = z + (2 * k + 1) * .0125
        box("Board_Edge", (-W / 2 - .003, -D / 2 - .003, zz - .003), (W / 2 + .003, D / 2 + .003, zz), "board_paper", .0)
    zt = z + .3625
    prism("Top_Sheet", [(-W / 2, -D / 2), (W / 2, -D / 2), (W / 2, D / 2), (-W / 2 + .45, D / 2), (-W / 2, D / 2 - .4)], "Z", zt,
          zt + .0125, "plasterboard")
    obox("Broken_Corner", (.45, .4, .0125), at((-.2, .1, zt + .02), 35, 0, 6), "plasterboard", .0)
    lathe("Dust", [(0, zt + .0133), (.25, zt + .0133), (0, zt + .017)], "board_paper", 10).data.transform(Matrix.Translation((.6, -.2, 0)))
    colbox("Stack", (-W / 2, -D / 2, 0), (W / 2, D / 2, zt + .0125), "drywall")


def insulation_roll(m, r=.27, h=1.2, torn=False):
    lathe("Roll_Wrap", [(0, 0), (r, 0), (r + .01, .03), (r + .01, h - .03), (r, h), (0, h)], "insul_wrap", 16).data.transform(m)
    if not torn:
        c = cyl("Roll_End", r - .02, .004, (0, 0, h + .002), "insul_fibre", "Z", 16)
        c.data.transform(m)
    if torn:
        for k in range(3):
            rr = .07 + k * .07
            ring = sweep("Roll_Spiral", [(rr * math.cos(2 * math.pi * j / 14), rr * math.sin(2 * math.pi * j / 14), h + .004)
                                          for j in range(14)], .01, "insul_fibre", 3, closed=True, caps=False)
            ring.data.transform(m)
        c = cyl("Roll_Top", r - .015, .01, (0, 0, h - .004), "insul_fibre", "Z", 16)
        c.data.transform(m)


def build_insulation_rolls():
    """Insulation rolls on a pallet (new): four rolls standing in yellow wrap, one more lying beside with its wrap torn
    open on the end."""
    material_mats()
    z = euro_pallet(0, 0, 0, 1.2, 1.0)
    for x in (-.29, .29):
        for y in (-.24, .24):
            insulation_roll(Matrix.Translation((x, y, z)))
    insulation_roll(Matrix.Translation((.2, -.95, .28)) @ Matrix.Rotation(math.radians(90), 4, "Y") @ Matrix.Translation((0, 0, -.6)),
                    torn=True)
    colbox("Rolls", (-.6, -.52, 0), (.6, .52, z + 1.2), "fabric")
    axis_prism_col("Lying_Roll", (.2, -.95, .28), .28, .6, "X", "fabric", 8)


def build_pipe_stack():
    """PVC drain pipes in a timber cradle (new): fifteen 3 m pipes stacked 6-5-4 between two pairs of posts on
    bearers, the dark insides showing, one pipe pulled half out."""
    material_mats()
    L, r = 3.0, .08
    for x in (-1.0, 1.0):
        box("Bearer", (x - .06, -.65, 0), (x + .06, .65, .12), "wood", .006)
        for y in (-.56, .56):
            box("Cradle_Post", (x - .04, y - .04, .12), (x + .04, y + .04, .62), "wood", .006)
    z = .12 + r
    for k, n in enumerate((6, 5, 4)):
        y0 = -(n - 1) * r
        for j in range(n):
            y = y0 + j * 2 * r
            dx = 1.0 if (k, j) == (1, 2) else 0.0
            lathe("Pipe", [(r - .006, -L / 2), (r, -L / 2), (r, L / 2), (r - .006, L / 2), (r - .006, -L / 2)], "pvc", 12).data.transform(
                Matrix.Translation((dx, y, z)) @ Matrix.Rotation(math.radians(90), 4, "Y"))
            for sx in (-1, 1):
                cyl("Pipe_Inside", r - .007, .002, (dx + sx * (L / 2 - .3), y, z), "pvc_dark", "X", 12)
        z += r * 1.73
    colbox("Pipes", (-L / 2, -.52, 0), (L / 2, .52, z + r * .2), "plastic")
    colbox("Pulled_Pipe", (L / 2, -.0 - r, .12 + r + r * 1.73 - r), (L / 2 + 1.0, r, .12 + r + r * 1.73 + r), "plastic")


def build_concrete_pipe():
    """A 1.2 m concrete culvert ring lying on its side (new, crawl-through cover): a thick wall with a socket at one
    end, a lifting hole, mud and grass at its foot. Its collision is a ring of slabs, so it can be crawled through."""
    material_mats()
    ri, ro, L = .6, .72, 2.0
    prof = [(ri, -L / 2), (ro, -L / 2), (ro, L / 2 - .25), (ro + .08, L / 2 - .2), (ro + .08, L / 2), (ri + .06, L / 2), (ri, L / 2 - .1),
            (ri, -L / 2)]
    zc = ro + .08
    lathe("Culvert", prof, "pipe_concrete", 28).data.transform(Matrix.Translation((0, 0, zc)) @ Matrix.Rotation(math.radians(90), 4, "Y"))
    cyl("Lift_Hole", .05, .02, (0, 0, zc + ro + .002), "block_core", "Z", 10)
    lathe("Mud", [(0, 0), (.5, 0), (.3, .04), (0, .05)], "soil", 12).data.transform(Matrix.Translation((.1, 0, .0)))
    n = 10
    for k in range(n):
        a0, a1 = 2 * math.pi * k / n, 2 * math.pi * (k + 1) / n
        pts = []
        for a in (a0, a1):
            for rr in (ri, ro):
                pts.append((math.cos(a) * rr, math.sin(a) * rr))
        vs = [(-L / 2, y, zc + z) for y, z in (pts[0], pts[1], pts[3], pts[2])] + [(L / 2, y, zc + z) for y, z in (pts[0], pts[1], pts[3], pts[2])]
        C.col_mesh("Culvert", vs, BOX_FACES, "concrete").parent = RB.R


def build_cable_drum():
    """A big wooden cable drum standing on its flanges (new): plank flanges with bolts, a core wound with black cable,
    the cable end trailing on the ground, chocks under the flanges."""
    material_mats()
    R, Wd, rc = .7, .9, .38
    zc = R
    for sy in (-1, 1):
        y = sy * (Wd / 2 + .03)
        cyl("Flange", R, .06, (0, y, zc), "drum_wood", "Y", 24, .01)
        for k in range(8):
            a = 2 * math.pi * k / 8
            cyl("Flange_Bolt", .02, .08, (math.cos(a) * .25, y, zc + math.sin(a) * .25), "steel", "Y", 6)
        cyl("Arbor_Hole", .08, .07, (0, y, zc), "block_core", "Y", 12)
    cyl("Core", rc, Wd, (0, 0, zc), "drum_wood", "Y", 20)
    cyl("Cable_Wound", rc + .12, Wd - .02, (0, 0, zc), "tyre", "Y", 24)
    for k in range(9):
        y = -Wd / 2 + .05 + k * (Wd - .1) / 8
        cyl("Cable_Turn", rc + .135, .03, (0, y, zc), "tyre", "Y", 24, .012)
    sweep("Cable_End", [(0, .2, zc - rc - .12), (.3, .25, .08), (.8, .1, .03), (1.3, -.2, .03), (1.6, -.15, .03)], .025, "tyre", 8)
    for sy in (-1, 1):
        for sx in (-1, 1):
            prism("Chock", [(sx * .39, 0), (sx * .62, 0), (sx * .39, .12)], "Y", sy * (Wd / 2 + .03) - .05,
                  sy * (Wd / 2 + .03) + .05, "wood")
    axis_prism_col("Drum", (0, 0, zc), R, Wd / 2 + .06, "Y", "wood_thick", 10)


def build_tarped_stack():
    """A stack of materials under a blue tarp (new): the tarp draped over pallets of stock, sagging between corners,
    tied down with yellow rope to blocks on the hem, one corner blown back showing the pallets underneath."""
    material_mats()
    z = euro_pallet(0, 0, 0, 1.2, 1.0)
    box("Stock", (-.58, -.48, z), (.58, .48, z + .7), "cardboard", .02)
    import bmesh
    bm = bmesh.new()
    bmesh.ops.create_cube(bm, size=1.0)
    bmesh.ops.subdivide_edges(bm, edges=bm.edges[:], cuts=5, use_grid_fill=True)
    W, D, H = 1.32, 1.12, .9
    rng = random.Random(97)
    for v in bm.verts:
        x, y, zz = v.co.x * W, v.co.y * D, (v.co.z + .5) * H
        top = zz > H - .01
        if top:
            sag = .06 * (1 - (2 * abs(v.co.x)) ** 2) * (1 - (2 * abs(v.co.y)) ** 2)
            zz -= sag
        else:
            f = 1 - zz / H
            x *= 1 + .1 * f
            y *= 1 + .1 * f
        x += rng.uniform(-.01, .01)
        y += rng.uniform(-.01, .01)
        if v.co.x > .3 and v.co.y < -.3 and zz < H * .5:
            zz = H * .5 + (zz - H * .5) * .2 + .2   # the blown-back corner
        v.co = Vector((x, y, zz + .02))
    bm.normal_update()
    bmesh.ops.delete(bm, geom=[f for f in bm.faces if f.normal.z < -.9], context="FACES")
    me = bpy.data.meshes.new("Tarp")
    bm.to_mesh(me)
    bm.free()
    ob = bpy.data.objects.new("Tarp", me)
    bpy.context.scene.collection.objects.link(ob)
    me.materials.append(BL.M["tarp"])
    ob.parent = RB.R
    C.uv(ob, .5)
    C.bc.shade_smooth(ob, 40)
    sol = ob.modifiers.new("Thickness", "SOLIDIFY")
    sol.thickness = .006
    C.apply(ob)
    for y in (-.3, .3):
        sweep("Rope", [(-.85, y, .05), (-.7, y, .92), (.7, y, .92), (.85, y, .05)], .008, "rope_yellow", 5)
    for x, y in ((-.85, -.3), (-.85, .3), (.85, .3), (.85, -.3)):
        box("Hem_Block", (x - .1, y - .05, 0), (x + .1, y + .05, .1), "block_grey", .006)
    colbox("Stack", (-.66, -.56, 0), (.66, .56, .9), "fabric")


# ============================================================================================== batch 8: gas station
def station_mats():
    material_mats()
    office_mats()
    addmat("st_cream", "StationCream", "sheet_metal", "truck_paint_white", (.74, .70, .60), rough=.55)
    addmat("st_clay", "StationClay", "sheet_metal", "truck_paint_white", (.58, .28, .18), rough=.55)
    addmat("st_ochre", "StationOchre", "sheet_metal", "truck_paint_white", (.72, .55, .28), rough=.55)
    addmat("st_slate", "StationSlate", "sheet_metal", "truck_paint_white", (.30, .36, .38), rough=.55)
    addmat("membrane", "RoofMembrane", "cladding", None, (.16, .17, .17), rough=.85)
    addmat("grass_tuft", "GrassTuft", "foliage_thin", None, (.30, .38, .16), rough=.9)
    addmat("lens", "LampLens", "glass", None, (.62, .64, .60), rough=.2)


def fuel_pump_at(m, seed=0, nozzle_down=True):
    """One fuel dispenser at m (base centre): a cream cabinet on a plinth, a head with two blank dark displays (one
    cracked), a faded clay band and cap, nozzle holsters on both sides with hoses; one nozzle lies on the ground."""
    W, D = .9, .5
    hw, hd = W / 2, D / 2

    def ob(name, size, loc, mat, bevel=.006):
        return obox(name, size, m @ Matrix.Translation(loc), mat, bevel)
    ob("Pump_Plinth", (W + .1, D + .1, .12), (0, 0, .06), "concrete", .01)
    ob("Pump_Cabinet", (W, D, 1.0), (0, 0, .62), "st_cream", .012)
    ob("Door_Seam", (.006, .004, .9), (0, -hd - .001, .62), "graphite", .0)
    for sx in (-1, 1):
        ob("Door_Lock", (.03, .01, .05), (sx * .1, -hd - .005, .9), "steel", .002)
    ob("Pump_Head", (W - .04, D - .06, .55), (0, 0, 1.4), "st_cream", .012)
    for sy in (-1, 1):
        ob("Display", (.32, .006, .16), (-.18, sy * (hd - .03 + .004), 1.5), "screen", .0)
        ob("Display", (.32, .006, .16), (.18, sy * (hd - .03 + .004), 1.5), "screen", .0)
        ob("Keypad", (.18, .006, .12), (0, sy * (hd - .03 + .004), 1.28), "st_slate", .0)
    ob("Display_Crack", (.25, .002, .006), (-.15, -(hd - .03 + .008), 1.52), "screen_crack", .0)
    ob("Pump_Band", (W + .02, D + .02, .14), (0, 0, 1.74), "st_clay", .01)
    ob("Pump_Cap", (W + .06, D + .06, .05), (0, 0, 1.83), "st_cream", .01)
    for sx in (-1, 1):
        ob("Holster", (.08, .16, .22), (sx * (hw + .04), 0, 1.15), "st_slate", .01)
        nz = Vector((sx * (hw + .09), 0, 1.15))
        if nozzle_down and sx > 0:
            # the nozzle lies on the ground, its hose looping from the cabinet
            gx = m @ Vector((sx * (hw + .5), -.35, .03))
            sweep("Hose", [tuple(m @ Vector((sx * (hw - .04), .1, 1.6))), tuple(m @ Vector((sx * (hw + .25), .15, .9))),
                           tuple(m @ Vector((sx * (hw + .45), 0, .15))), tuple(gx)], .018, "tyre", 6)
            obox("Nozzle", (.24, .05, .06), m @ at((sx * (hw + .62), -.4, .03), 30), "graphite", .01)
        else:
            sweep("Hose", [tuple(m @ Vector((sx * (hw - .04), .1, 1.6))), tuple(m @ Vector((sx * (hw + .3), .1, .9))),
                           tuple(m @ Vector((sx * (hw + .15), .05, .55))), tuple(m @ nz)], .018, "tyre", 6)
            obox("Nozzle", (.06, .05, .2), m @ Matrix.Translation(nz), "graphite", .01)
    C.col_mesh("Pump", RB.box_corners((W, D, 1.87), m @ Matrix.Translation((0, 0, .935))), BOX_FACES, "sheet_metal").parent = RB.R


def build_fuel_pump():
    """A fuel dispenser (new): a faded cream cabinet on a plinth, a head with blank dark displays and keypads on both
    faces (one display cracked), a clay band and cap, holsters and hoses on both ends; one nozzle lies on the
    ground with its hose looped out."""
    station_mats()
    fuel_pump_at(Matrix.Identity(4), 1)


def build_pump_island():
    """A pump island (new, hard cover): a 6 m kerbed concrete island with yellow nose ends, two fuel dispensers, steel
    end bollards, a litter bin and a screen-wash stand; grass in the cracks."""
    station_mats()
    L, W, h = 6.0, 1.3, .18
    box("Island", (-L / 2 + .6, -W / 2, 0), (L / 2 - .6, W / 2, h), "concrete", .02, col="concrete")
    for sx in (-1, 1):
        lathe("Island_Nose", [(0, 0), (W / 2, 0), (W / 2 - .02, h + .006), (0, h + .006)], "skip_yellow", 16).data.transform(
            Matrix.Translation((sx * (L / 2 - .6), 0, 0)))
        RB.ngon_prism_col("Island_Nose", sx * (L / 2 - .6), 0, W / 2, 0, h, "concrete", 8)
        lathe("Bollard", [(0, 0), (.07, 0), (.07, .9), (.05, .95), (0, .96)], "skip_yellow", 12).data.transform(
            Matrix.Translation((sx * (L / 2 - .25), 0, h)))
        RB.ngon_prism_col("Bollard", sx * (L / 2 - .25), 0, .075, h, h + .96, "metal_heavy", 8)
    for x in (-1.4, 1.4):
        fuel_pump_at(Matrix.Translation((x, 0, h)), int(x * 10), nozzle_down=x > 0)
    cyl("Bin", .18, .7, (0, .3, h + .35), "st_slate", "Z", 14, .01)
    box("Wash_Stand", (-.12, -.45, h), (.12, -.25, h + .85), "st_cream", .01)
    lathe("Wash_Bucket", [(0, 0), (.12, 0), (.15, .25), (.13, .25), (.1, .02), (0, .02)], "st_clay", 14).data.transform(
        Matrix.Translation((0, -.35, h + .85)))
    for k in range(6):
        x = -2.3 + k * .9
        prism("Grass", [(-.08, 0), (.08, 0), (.03, .12), (0, .2), (-.04, .1)], "Y", -W / 2 - .005, -W / 2 + .005, "grass_tuft").data.transform(
            Matrix.Translation((x, 0, 0)))


def build_canopy_bay():
    """One 8 x 10 m forecourt canopy module (new; the layout's 32 x 20 m canopy is 4 x 2 of them on canopy_column):
    a deck slab with its top at 5 m, a soffit with recessed lights (one hanging by its cable, lenses cracked), a dark
    membrane top with dirt, puddle stains and grass tufts. No fascia (canopy_fascia clips on the outer edges). The top
    is walkable: a jetpack perch."""
    station_mats()
    X, Y, z0, z1 = 4.0, 5.0, 4.6, 5.0
    box("Deck", (-X, -Y, z0 + .05), (X, Y, z1 - .02), "st_cream", .0, col="concrete")
    box("Soffit", (-X, -Y, z0), (X, Y, z0 + .05), "st_cream", .0)
    box("Membrane", (-X, -Y, z1 - .02), (X, Y, z1), "membrane", .0)
    rng = random.Random(81)
    for i in range(2):
        for j in range(3):
            x, y = -2.0 + i * 4.0, -3.3 + j * 3.3
            if (i, j) == (1, 0):
                box("Light_Housing_Hole", (x - .35, y - .2, z0 - .001), (x + .35, y + .2, z0 + .001), "graphite", .0)
                obox("Light_Fallen", (.7, .4, .08), at((x + .2, y + .3, z0 - .9), 15, 40, 10), "st_slate", .01)
                sweep("Light_Cable", [(x, y, z0), (x + .1, y + .1, z0 - .4), (x + .2, y + .25, z0 - .82)], .008, "cable", 5)
                continue
            box("Light_Housing", (x - .35, y - .2, z0 - .06), (x + .35, y + .2, z0), "st_slate", .006)
            box("Light_Lens", (x - .3, y - .15, z0 - .065), (x + .3, y + .15, z0 - .06), "lens" if rng.random() < .6 else "graphite", .0)
    for k in range(9):
        x, y = rng.uniform(-3.6, 3.6), rng.uniform(-4.6, 4.6)
        prism("Dirt", [(x + .5 * math.cos(a) * rng.uniform(.6, 1.2), y + .4 * math.sin(a) * rng.uniform(.6, 1.2))
                       for a in [2 * math.pi * j / 7 for j in range(7)]], "Z", z1 + k * .0006, z1 + .002 + k * .0006,
              rng.choice(("soil", "oil_stain")))
    for k in range(14):
        x, y = rng.uniform(-3.8, 3.8), rng.uniform(-4.8, 4.8)
        for a in (0, 60, 120):
            prism("Grass", [(-.1, 0), (.1, 0), (.03, .16), (0, .26), (-.04, .14)], "Y", -.004, .004, "grass_tuft").data.transform(
                Matrix.Translation((x, y, z1)) @ Matrix.Rotation(math.radians(a + k * 17), 4, "Z"))


def canopy_fascia(L, m, z0=4.15, z1=5.05, seed=83):
    """A canopy fascia run of length L along local X, its face toward local -Y, placed by m: a deep band in faded
    cream with a clay stripe and an ochre lower edge, a drip lip, peeling patches, an opened panel joint."""
    def ob(name, lo, hi, mat, bevel=.006):
        size = tuple(b - a for a, b in zip(lo, hi))
        c = tuple((a + b) / 2 for a, b in zip(lo, hi))
        return obox(name, size, m @ Matrix.Translation(c), mat, bevel)
    ob("Fascia", (-L / 2, -.15, z0 + .18), (L / 2, 0, z1), "st_cream", .01)
    ob("Fascia_Stripe", (-L / 2, -.153, z0 + .45), (L / 2, -.148, z0 + .62), "st_clay", .0)
    ob("Fascia_Lower", (-L / 2, -.15, z0), (L / 2, 0, z0 + .18), "st_ochre", .01)
    ob("Drip_Lip", (-L / 2, -.18, z1 - .02), (L / 2, .0, z1 + .03), "st_slate", .004)
    rng = random.Random(seed)
    for k in range(5):
        x = rng.uniform(-L / 2 + .4, L / 2 - .4)
        z = rng.uniform(z0 + .25, z1 - .15)
        ob("Peel", (x - .15, -.1545, z - .06), (x + .15, -.1535, z + .06), "st_slate", .0)
    for x in (-L / 4, L / 4):
        ob("Panel_Joint", (x - .004, -.152, z0), (x + .004, -.149, z1), "graphite", .0)
    C.col_mesh("Fascia", RB.box_corners((L, .18, z1 - z0 + .03), m @ Matrix.Translation((0, -.09, (z0 + z1 + .03) / 2))), BOX_FACES,
               "sheet_metal").parent = RB.R


def build_canopy_bay_edge():
    """A canopy bay for the forecourt canopy's long edge (new): canopy_bay with the fascia along its -Y side."""
    build_canopy_bay()
    canopy_fascia(8.0, Matrix.Translation((0, -5.0, 0)))


def build_canopy_bay_corner():
    """A canopy bay for a corner of the forecourt canopy (new): canopy_bay with the fascia along its -Y and -X
    sides, mitred at the corner."""
    build_canopy_bay()
    canopy_fascia(8.0, Matrix.Translation((0, -5.0, 0)))
    canopy_fascia(10.18, Matrix.Translation((-4.0, -.09, 0)) @ Matrix.Rotation(math.radians(-90), 4, "Z"), seed=84)


def build_canopy_column():
    """A forecourt canopy column (new): a clad square column to the canopy soffit (4.6 m) on a concrete plinth with a
    yellow crash collar, panel seams, a rust run at the foot."""
    station_mats()
    s = .25
    box("Plinth", (-.35, -.35, 0), (.35, .35, .15), "concrete", .02)
    box("Column", (-s, -s, .15), (s, s, 4.55), "st_cream", .01)
    for z in (1.4, 2.8):
        box("Seam", (-s - .002, -s - .002, z), (s + .002, s + .002, z + .008), "graphite", .0)
    box("Collar", (-s - .03, -s - .03, .15), (s + .03, s + .03, .75), "skip_yellow", .01)
    box("Cap_Plate", (-s - .05, -s - .05, 4.55), (s + .05, s + .05, 4.6), "steel", .004)
    streak(.05, .74, .3, .03, -s - .03, "rust")
    colbox("Column", (-.35, -.35, 0), (.35, .35, 4.6), "concrete")


def build_price_pylon():
    """The gas station's 12 m price pylon (new, a landmark): a slim blade on a concrete base, a rounded head panel and
    five stacked blank price panels in faded cream, slate, ochre and clay, two sun-bleached, one cracked and hanging
    askew; a service ladder up the back."""
    station_mats()
    W, D = 1.5, .45
    box("Base", (-1.0, -.5, 0), (1.0, .5, .4), "concrete", .03, col="concrete")
    box("Blade", (-W / 2, -D / 2, .4), (W / 2, D / 2, 11.2), "st_slate", .02, col="sheet_metal")
    lathe("Head", [(0, -D / 2 - .025), (W / 2 + .1, -D / 2 - .025), (W / 2 + .1, D / 2 + .025), (0, D / 2 + .025)], "st_cream", 20).data.transform(
        Matrix.Translation((0, 0, 11.2)) @ Matrix.Rotation(math.radians(90), 4, "X"))
    box("Head_Box", (-W / 2 - .1, -D / 2 - .03, 9.6), (W / 2 + .1, D / 2 + .03, 11.2), "st_cream", .03)
    box("Head_Panel", (-W / 2 + .05, -D / 2 - .04, 9.8), (W / 2 - .05, -D / 2 - .03, 11.4), "st_clay", .0)
    mats = ("st_cream", "st_slate", "st_ochre", "st_cream", "st_clay")
    for k, mat in enumerate(mats):
        z = 2.5 + k * 1.35
        if k == 2:
            obox("Price_Panel", (W + .1, .08, 1.1), at((0, -D / 2 - .035, z + .55), 0, 0, 7), mat, .02)
            continue
        box("Price_Panel", (-W / 2 - .05, -D / 2 - .09, z), (W / 2 + .05, -D / 2 + .005, z + 1.15), mat, .02)
        box("Price_Window", (-W / 2 + .1, -D / 2 - .092, z + .25), (W / 2 - .1, -D / 2 - .088, z + .9), "screen", .0)
    for x in (-.2, .2):
        tube("Ladder_Stile", (x, D / 2 + .15, 1.5), (x, D / 2 + .15, 9.4), .02, "steel", 6)
    for k in range(26):
        tube("Ladder_Rung", (-.2, D / 2 + .15, 1.6 + k * .3), (.2, D / 2 + .15, 1.6 + k * .3), .012, "steel", 5)
    for z in (2.0, 5.0, 8.5):
        for x in (-.2, .2):
            box("Ladder_Bracket", (x - .02, D / 2 - .01, z), (x + .02, D / 2 + .15, z + .04), "steel", .0)
    colbox("Head", (-W / 2 - .1, -D / 2 - .05, 9.6), (W / 2 + .1, D / 2 + .05, 12.0), "sheet_metal")


def build_air_water_stand():
    """An air and water stand (new): a slate post cabinet on a plinth with a blank round gauge, a coin slot, an air
    hose coiled on its hook and a water hose hanging to the ground; a puddle stain."""
    station_mats()
    box("Plinth", (-.3, -.25, 0), (.3, .25, .1), "concrete", .01)
    box("Cabinet", (-.2, -.15, .1), (.2, .15, 1.2), "st_slate", .02, col="sheet_metal")
    box("Cap", (-.23, -.18, 1.2), (.23, .18, 1.26), "st_clay", .01)
    cyl("Gauge", .08, .03, (0, -.165, .95), "steel", "Y", 16)
    cyl("Gauge_Face", .065, .004, (0, -.181, .95), "bone", "Y", 16)
    obox("Gauge_Needle", (.05, .002, .006), at((.0, -.184, .95), 0, 0, -40) @ Matrix.Translation((.02, 0, 0)), "jerry_red", .0)
    box("Coin_Slot", (-.04, -.153, .7), (.04, -.149, .74), "graphite", .0)
    box("Hook", (.2, -.03, .85), (.3, .03, .88), "steel", .002)
    for k in range(4):
        pts = [(.27 + .1 * math.cos(2 * math.pi * j / 12), -.02 + k * .012, .7 + .16 * math.sin(2 * math.pi * j / 12)) for j in range(12)]
        sweep("Air_Hose_Coil", pts, .012, "tyre", 5, closed=True, caps=False)
    sweep("Water_Hose", [(-.2, -.05, .9), (-.32, -.1, .6), (-.35, -.3, .2), (-.3, -.55, .02), (.1, -.7, .02)], .014, "bin_green", 6)
    prism("Puddle", [(-.4, -.4), (.2, -.5), (.5, -.8), (0, -1.0), (-.5, -.8)], "Z", 0, .0015, "oil_stain")


def build_shop_shelf():
    """A gondola shop shelf (new): a double-sided unit on a plinth with a pegboard spine, four shelves a side, half
    stocked with blank-labelled boxes, cans and bottles; one shelf collapsed at an angle with its stock spilled."""
    station_mats()
    W, D, H = 1.25, .9, 1.6
    box("Plinth", (-W / 2, -D / 2 + .03, 0), (W / 2, D / 2 - .03, .1), "st_slate", .006)
    box("Spine", (-W / 2, -.02, .1), (W / 2, .02, H), "office_grey", .004)
    for sx in (-1, 1):
        box("Upright", (sx * W / 2 - .02, -.04, 0), (sx * W / 2 + .02, .04, H + .02), "office_grey", .004)
    rng = random.Random(87)
    goods = ("st_clay", "st_ochre", "st_slate", "cardboard", "bone", "jerry_red", "led_teal")
    for sy in (-1, 1):
        for k in range(4):
            z = .12 + k * .38
            ya, yb = sorted((sy * .03, sy * (D / 2 - .02)))
            if (sy, k) == (-1, 2):
                obox("Shelf_Collapsed", (W - .04, D / 2 - .05, .02), at((0, -.24, z - .14), 0, -22), "office_grey", .003)
                for j in range(5):
                    obox("Spilled", (.08, .06, .12), at((rng.uniform(-.5, .5), -.6 - rng.uniform(0, .3), .03), rng.uniform(0, 180), 90),
                         rng.choice(goods), .006)
                continue
            box("Shelf", (-W / 2 + .02, ya, z), (W / 2 - .02, yb, z + .02), "office_grey", .003)
            box("Shelf_Lip", (-W / 2 + .02, sy * (D / 2 - .02) - .01, z + .02), (W / 2 - .02, sy * (D / 2 - .02) + .01, z + .06), "office_grey", .0)
            x = -W / 2 + .06
            while x < W / 2 - .12:
                kind = rng.random()
                if kind < .3:
                    x += rng.uniform(.08, .2)       # gaps: looted
                    continue
                if kind < .65:
                    w, h = rng.uniform(.08, .14), rng.uniform(.12, .26)
                    box("Goods_Box", (x, sy * .08 - .06, z + .02), (x + w, sy * .08 + .06, z + .02 + h), rng.choice(goods), .004)
                    x += w + .01
                else:
                    cyl("Goods_Can", .035, .12, (x + .035, sy * .1, z + .08), rng.choice(goods), "Z", 8)
                    x += .08
    colbox("Shelf", (-W / 2, -D / 2, 0), (W / 2, D / 2, H), "sheet_metal")


def build_shop_counter():
    """The shop's till counter (cash_register, lootable): a laminate-topped counter on a plinth, its closed customer
    panel at the back (+Y) and an open shelf on the cashier's side (-Y, the prop front), a till whose cash drawer is
    out 4 cm toward the cashier (OPEN_DRAWER_0, LOOT_SLOT_0), a dark display, a keypad, papers on the shelf, a glass
    display box on the end with a cracked pane."""
    station_mats()
    W, D, H = 1.8, .7, 1.0
    box("Counter_Plinth", (-W / 2 + .05, -D / 2 + .05, 0), (W / 2 - .05, D / 2 - .05, .1), "graphite", .006)
    box("Counter_Front", (-W / 2 + .03, D / 2 - .03, 0), (W / 2 - .03, D / 2, H - .04), "st_slate", .006)
    for sx in (-1, 1):
        box("Counter_Side", (sx * W / 2 - (.03 if sx > 0 else 0), -D / 2, 0), (sx * W / 2 + (0 if sx > 0 else .03), D / 2, H - .04),
            "st_slate", .006)
    box("Counter_Shelf", (-W / 2 + .03, -D / 2, .45), (W / 2 - .03, D / 2 - .03, .47), "st_slate", .0)
    box("Counter_Top", (-W / 2 - .03, -D / 2 - .02, H - .04), (W / 2 + .03, D / 2 + .04, H), "laminate", .006, col="wood_thick")
    papers(3, (-.6, -.2, .2, .1), .47, 88)
    colbox("Counter_Back", (-W / 2, D / 2 - .03, 0), (W / 2, D / 2, H - .04), "sheet_metal")
    for sx in (-1, 1):
        colbox("Counter_Side", (sx * W / 2 - (.03 if sx > 0 else 0), -D / 2, 0), (sx * W / 2 + (0 if sx > 0 else .03), D / 2, H - .04),
               "sheet_metal")
    colbox("Counter_Shelf", (-W / 2, -D / 2, 0), (W / 2, D / 2, .47), "sheet_metal")
    # the till, facing the cashier
    tx, ty, tz = .2, -.05, H
    box("Till_Base", (tx - .2, ty - .2, tz), (tx + .2, ty + .22, tz + .02), "graphite", .004)
    box("Till_Body_Top", (tx - .2, ty - .2, tz + .14), (tx + .2, ty + .22, tz + .2), "plastic_dark", .01)
    for sx in (-1, 1):
        box("Till_Body_Side", (tx + sx * .2 - (.02 if sx > 0 else 0), ty - .2, tz + .02),
            (tx + sx * .2 + (0 if sx > 0 else .02), ty + .22, tz + .14), "plastic_dark", .004)
    box("Till_Back", (tx - .18, ty + .2, tz + .02), (tx + .18, ty + .22, tz + .14), "plastic_dark", .0)
    obox("Till_Keypad", (.3, .16, .04), at((tx, ty - .1, tz + .22), 0, -18), "key_grey", .006)
    obox("Till_Display", (.24, .03, .12), at((tx, ty + .12, tz + .3), 0, 10), "screen", .006)
    tube("Display_Post", (tx, ty + .12, tz + .2), (tx, ty + .12, tz + .25), .015, "plastic_dark", 6)
    parts = [box("Drawer_Floor", (tx - .18, ty - .2, tz + .02), (tx + .18, ty + .18, tz + .03), "graphite", .0)]
    for sx in (-1, 1):
        parts.append(box("Drawer_Wall", (tx + sx * .18 - (.01 if sx > 0 else 0), ty - .2, tz + .03),
                         (tx + sx * .18 + (0 if sx > 0 else .01), ty + .18, tz + .11), "graphite", .0))
    parts.append(box("Drawer_Wall", (tx - .17, ty + .17, tz + .03), (tx + .17, ty + .18, tz + .11), "graphite", .0))
    for k in range(4):
        parts.append(box("Coin_Cup", (tx - .15 + k * .075, ty - .17, tz + .03), (tx - .09 + k * .075, ty - .1, tz + .045), "steel", .0))
    parts.append(box("Drawer_Front", (tx - .19, ty - .22, tz + .025), (tx + .19, ty - .2, tz + .135), "plastic_dark", .004))
    cols = [colbox("Cash_Drawer", (tx - .19, ty - .22, tz + .025), (tx + .19, ty + .18, tz + .135), "sheet_metal")]
    drawer(parts, 0, .04, .3, cols, (tx, ty - .05, tz + .04), 0)
    # a glass display box at the end, its front pane cracked
    box("Display_Base", (-W / 2 + .05, -D / 2 + .05, H), (-W / 2 + .55, D / 2 - .05, H + .03), "st_slate", .004)
    for xa, xb in ((-W / 2 + .05, -W / 2 + .06), (-W / 2 + .54, -W / 2 + .55)):
        box("Display_Glass", (xa, -D / 2 + .05, H + .03), (xb, D / 2 - .05, H + .3), "glass", .0)
    box("Display_Glass", (-W / 2 + .06, -D / 2 + .05, H + .03), (-W / 2 + .54, -D / 2 + .06, H + .3), "glass", .0)
    box("Display_Lid", (-W / 2 + .05, -D / 2 + .05, H + .3), (-W / 2 + .55, D / 2 - .05, H + .31), "glass", .0)
    obox("Glass_Crack", (.2, .002, .004), at((-W / 2 + .3, -D / 2 + .048, H + .16), 0, 0, 30), "screen_crack", .0)

def build_drinks_fridge():
    """An upright drinks fridge (fridge, lootable): a slate cabinet with a blank lit header, a glass door in a frame
    swung ajar on its left hinge (OPEN_DOOR_0), wire shelves of bottles and cans with gaps where they were taken, a
    grille at the foot; LOOT_SLOT_0-2 on the shelves."""
    station_mats()
    W, D, H = .7, .7, 2.0
    hw, hd = W / 2, D / 2
    t = .04
    box("Fridge_Side", (-hw, -hd, 0), (-hw + t, hd, H), "st_slate", .006)
    box("Fridge_Side", (hw - t, -hd, 0), (hw, hd, H), "st_slate", .006)
    box("Fridge_Back", (-hw + t, hd - t, 0), (hw - t, hd, H), "st_slate", .004)
    box("Fridge_Top", (-hw + t, -hd, H - .25), (hw - t, hd - t, H), "st_slate", .004)
    box("Fridge_Base", (-hw + t, -hd, 0), (hw - t, hd - t, .15), "st_slate", .004)
    box("Header", (-hw + .06, -hd - .004, H - .22), (hw - .06, -hd + .001, H - .04), "st_cream", .0)
    box("Foot_Grille", (-hw + .06, -hd - .004, .03), (hw - .06, -hd + .001, .12), "graphite", .0)
    box("Inner_Back", (-hw + t, hd - t - .005, .15), (hw - t, hd - t, H - .25), "cooler_white", .0)
    for sx in (-1, 1):
        colbox("Side", (sx * hw - (t if sx > 0 else 0), -hd, 0), (sx * hw + (0 if sx > 0 else t), hd, H), "sheet_metal")
    colbox("Back", (-hw, hd - t, 0), (hw, hd, H), "sheet_metal")
    colbox("Top", (-hw, -hd, H - .25), (hw, hd, H), "sheet_metal")
    colbox("Base", (-hw, -hd, 0), (hw, hd, .15), "sheet_metal")
    rng = random.Random(89)
    goods = ("led_teal", "jerry_red", "st_ochre", "bone", "screen")
    for k in range(4):
        z = .2 + k * .38
        box("Wire_Shelf", (-hw + t, -hd + .05, z), (hw - t, hd - t, z + .015), "steel", .0)
        for j in range(6):
            if rng.random() < .4:
                continue
            for i in range(2):
                x = -hw + t + .06 + j * .1
                y = -hd + .12 + i * .2
                if rng.random() < .5:
                    lathe("Bottle", [(0, 0), (.03, 0), (.03, .17), (.012, .22), (.012, .25), (0, .25)], rng.choice(goods), 8,
                          centre=(x, y)).data.transform(Matrix.Translation((0, 0, z + .015)))
                else:
                    cyl("Can", .03, .12, (x, y, z + .075), rng.choice(goods), "Z", 8)
        if k < 3:
            slot((0, 0, z + .03), k)
    # the glass door, hinged on its left edge
    x0, x1 = -hw + .005, hw - .005
    y0, y1 = -hd - .04, -hd
    parts = [box("Door_Frame", (x0, y0, .15), (x0 + .06, y1, H - .25), "st_slate", .004),
             box("Door_Frame", (x1 - .06, y0, .15), (x1, y1, H - .25), "st_slate", .004),
             box("Door_Frame", (x0 + .06, y0, H - .31), (x1 - .06, y1, H - .25), "st_slate", .004),
             box("Door_Frame", (x0 + .06, y0, .15), (x1 - .06, y1, .21), "st_slate", .004),
             box("Door_Glass", (x0 + .06, y0 + .015, .21), (x1 - .06, y1 - .015, H - .31), "glass", .0),
             box("Door_Handle", (x1 - .05, y0 - .04, .8), (x1 - .03, y0, 1.3), "steel", .004)]
    col = colbox("Door", (x0, y0 - .04, .15), (x1, y1, H - .25), "glass")
    door(parts, (x0, y1, 0), [col], ajar=12, n=0, left=True)


# ============================================================================================== batch 9: treatment plant
def plant_mats():
    station_mats()
    addmat("rail_yellow", "RailYellow", "sheet_metal", "metal_painted_yellow", (.95, .9, .8), rough=.55)
    addmat("pipe_silver", "PipeSilver", "metal_heavy", "truck_paint_white", (.62, .64, .64), rough=.35, metal=.5)
    addmat("cabinet_grey", "CabinetGrey", "sheet_metal", "truck_paint_white", (.58, .60, .58), rough=.5)
    addmat("palisade_green", "PalisadeGreen", "metal_heavy", "truck_paint_white", (.20, .30, .22), rough=.55)
    addmat("breaker", "Breaker", "plastic", None, (.75, .74, .70), rough=.5)


def rail_post(x, y, H=1.1):
    box("Post_Plate", (x - .07, y - .07, 0), (x + .07, y + .07, .012), "galv", .003)
    for dx, dy in ((-.045, -.045), (.045, .045)):
        cyl("Plate_Bolt", .01, .02, (x + dx, y + dy, .02), "steel", "Z", 6)
    tube("Rail_Post", (x, y, .012), (x, y, H), .024, "galv", 8)
    cyl("Post_Cap", .03, .02, (x, y, H + .01), "rail_yellow", "Z", 8)
    colbox("Rail_Post", (x - .03, y - .03, 0), (x + .03, y + .03, H), "metal_heavy")


def rail_run(a, b, H=1.1):
    """Rails between two post positions a and b (x, y): a yellow top rail, a knee rail and a yellow toe board."""
    a, b = Vector((a[0], a[1], 0)), Vector((b[0], b[1], 0))
    tube("Top_Rail", tuple(a + Vector((0, 0, H))), tuple(b + Vector((0, 0, H))), .024, "rail_yellow", 8)
    tube("Knee_Rail", tuple(a + Vector((0, 0, .55))), tuple(b + Vector((0, 0, .55))), .02, "galv", 8)
    d = (b - a)
    L = d.length
    ang = math.degrees(math.atan2(d.y, d.x))
    c = (a + b) / 2
    obox("Toe_Board", (L, .012, .1), at((c.x, c.y, .062), ang), "rail_yellow", .002)
    C.col_mesh("Railing", RB.box_corners((L, .06, H), at((c.x, c.y, H / 2), ang)), BOX_FACES, "metal_heavy").parent = RB.R


def build_railing_2m():
    """A 2 m galvanised handrail section (new): one post on a bolted base plate at its -X end (the next section
    supplies the other), a yellow top rail, a knee rail and a yellow toe board; a rust run on the post. Tiles along
    X every 2 m."""
    plant_mats()
    rail_post(-1.0, 0)
    rail_run((-1.0, 0), (1.0, 0))
    streak(-1.0, .9, .4, .012, -.025, "rust")


def build_railing_corner():
    """A railing corner (new): a corner post with 1 m runs along +X and +Y, ready to meet railing_2m sections."""
    plant_mats()
    rail_post(0, 0)
    rail_run((0, 0), (1.0, 0))
    rail_run((0, 0), (0, 1.0))


def flange(x, y, z, r, axis="X", mat="pipe_silver"):
    cyl("Flange", r + .06, .05, (x, y, z), mat, axis, 16, .006)
    for k in range(8):
        a = 2 * math.pi * (k + .5) / 8
        if axis == "X":
            cyl("Flange_Bolt", .014, .09, (x, y + (r + .035) * math.cos(a), z + (r + .035) * math.sin(a)), "steel", "X", 6)
        else:
            cyl("Flange_Bolt", .014, .09, (x + (r + .035) * math.cos(a), y + (r + .035) * math.sin(a), z), "steel", "Z", 6)


def pipe_saddle(x, zc, r):
    """A steel stand with a U-saddle under a pipe at x (pipe along X, centre height zc)."""
    box("Saddle_Base", (x - .2, -.3, 0), (x + .2, .3, .02), "galv", .004)
    for y in (-.2, .2):
        box("Saddle_Leg", (x - .04, y - .04, .02), (x + .04, y + .04, zc - r - .02), "galv", .004)
    box("Saddle_Beam", (x - .05, -.28, zc - r - .07), (x + .05, .28, zc - r), "galv", .004)
    sweep("Saddle_U", [(x, (r + .02) * math.cos(math.pi * k / 8 + math.pi), zc + (r + .02) * math.sin(math.pi * k / 8 + math.pi))
                       for k in range(9)], .012, "steel", 5)
    colbox("Saddle", (x - .2, -.3, 0), (x + .2, .3, zc - r), "metal_heavy")


def build_pipe_run_6m():
    """A 6 m run of 0.5 m process pipe (new): silver steel with a flanged joint in the middle and flanges at both ends,
    on two saddle stands, centre height 0.8 m; rust weeping from the joint."""
    plant_mats()
    r, zc, L = .25, .8, 6.0
    cyl("Pipe", r, L, (0, 0, zc), "pipe_silver", "X", 20)
    for x in (-L / 2 + .03, 0, L / 2 - .03):
        flange(x, 0, zc, r)
    for x in (-1.8, 1.8):
        pipe_saddle(x, zc, r)
    streak(.05, zc - .1, .45, .025, -r - .005, "rust")
    axis_prism_col("Pipe", (0, 0, zc), r + .03, L / 2, "X", "metal_heavy", 10)


def build_pipe_elbow():
    """A 90 degree elbow (new): the pipe comes in along -X at 0.8 m, turns down and drops into a concrete plinth;
    flanges at the joint and the plinth."""
    plant_mats()
    r, zc = .25, .8
    R = .5
    pts = [(-.6, 0, zc)] + [(R * math.sin(math.pi / 2 * k / 8) - 0, 0, zc - R + R * math.cos(math.pi / 2 * k / 8)) for k in range(9)] + [(R, 0, .2)]
    pts = [(p[0] - .1, p[1], p[2]) for p in pts]
    sweep("Elbow", pts, r, "pipe_silver", 20)
    flange(-.67, 0, zc, r)
    box("Plinth", (R - .1 - .5, -.5, 0), (R - .1 + .5, .5, .2), "concrete", .02, col="concrete")
    flange(R - .1, 0, .24, r, axis="Z")
    axis_prism_col("Elbow_Run", (-.35, 0, zc), r + .03, .35, "X", "metal_heavy", 10)
    RB.ngon_prism_col("Elbow_Drop", R - .1, 0, r + .03, .2, zc - .1, "metal_heavy", 10)


def build_pipe_valve():
    """A flanged gate valve on its stand (new): a heavy body between two flanges, a bonnet and a rising stem with a
    handwheel on top, a lock chain; centre height 0.8 m to match pipe_run_6m."""
    plant_mats()
    r, zc = .25, .8
    cyl("Valve_Neck", r, .9, (0, 0, zc), "pipe_silver", "X", 20)
    for x in (-.45, .45):
        flange(x, 0, zc, r)
    box("Valve_Body", (-.25, -.33, zc - .32), (.25, .33, zc + .35), "graphite", .04)
    box("Bonnet", (-.14, -.14, zc + .35), (.14, .14, zc + .7), "graphite", .02)
    cyl("Stem", .03, .6, (0, 0, zc + 1.0), "steel", "Z", 8)
    sweep("Handwheel", [(.32 * math.cos(2 * math.pi * k / 20), .32 * math.sin(2 * math.pi * k / 20), zc + .95) for k in range(20)],
          .025, "jerry_red", 6, closed=True, caps=False)
    for k in range(3):
        a = 2 * math.pi * k / 3
        tube("Wheel_Spoke", (0, 0, zc + .95), (.31 * math.cos(a), .31 * math.sin(a), zc + .95), .015, "jerry_red", 6)
    cyl("Wheel_Hub", .05, .06, (0, 0, zc + .95), "jerry_red", "Z", 10)
    sweep("Lock_Chain", [(.3, 0, zc + .94), (.32, -.05, zc + .6), (.2, -.3, zc + .4)], .008, "steel", 4)
    box("Lock", (.17, -.34, zc + .32), (.23, -.3, zc + .4), "steel", .006)
    for x in (-.18, .18):
        box("Stand_Leg", (x - .05, -.05, 0), (x + .05, .05, zc - .31), "galv", .004)
    box("Stand_Base", (-.45, -.2, 0), (.45, .2, .03), "galv", .004)
    colbox("Valve", (-.5, -.35, 0), (.5, .35, zc + .75), "metal_heavy")
    RB.ngon_prism_col("Wheel", 0, 0, .34, zc + .75, zc + 1.0, "metal_heavy", 8)


def build_control_cabinet():
    """An outdoor electrical control cabinet (electrical_box, lootable): light grey steel on a concrete plinth with a
    sloped rain hood, side vents, a blank yellow warning triangle, its door ajar on the left hinge (OPEN_DOOR_0) on
    rows of breakers, cable trunking and a terminal block; LOOT_SLOT_0 on the floor, LOOT_SLOT_1 on the shelf."""
    plant_mats()
    W, D, H = .8, .4, 1.5
    hw, hd = W / 2, D / 2
    zp = .25
    box("Plinth", (-hw - .05, -hd - .05, 0), (hw + .05, hd + .05, zp), "concrete", .02, col="concrete")
    t = .015
    z0, z1 = zp, zp + H
    box("Side", (-hw, -hd, z0), (-hw + t, hd, z1), "cabinet_grey", .004)
    box("Side", (hw - t, -hd, z0), (hw, hd, z1), "cabinet_grey", .004)
    box("Back", (-hw + t, hd - t, z0), (hw - t, hd, z1), "cabinet_grey", .003)
    box("Floor", (-hw + t, -hd, z0), (hw - t, hd - t, z0 + t), "cabinet_grey", .003)
    box("Top", (-hw + t, -hd, z1 - t), (hw - t, hd - t, z1), "cabinet_grey", .003)
    obox("Hood", (W + .1, D + .12, .03), at((0, 0, z1 + .04), 0, -6), "cabinet_grey", .006)
    for sx in (-1, 1):
        for k in range(4):
            z = z0 + .25 + k * .05
            xa, xb = sorted((sx * (hw - .002), sx * (hw + .002)))
            box("Side_Vent", (xa, -.1, z), (xb, .1, z + .02), "graphite", .0)
    box("Mount_Plate", (-hw + t + .02, hd - t - .01, z0 + .1), (hw - t - .02, hd - t, z1 - .1), "board_paper", .0)
    for k in range(3):
        z = z0 + .5 + k * .3
        box("Din_Rail", (-hw + .08, hd - t - .03, z), (hw - .08, hd - t - .01, z + .035), "steel", .0)
        for j in range(9):
            x = -hw + .1 + j * .066
            box("Breaker", (x, hd - t - .1, z - .03), (x + .055, hd - t - .03, z + .065), "breaker", .004)
    box("Trunking", (-hw + .03, hd - t - .07, z0 + .1), (-hw + .08, hd - t - .01, z1 - .1), "graphite", .004)
    box("Shelf", (-hw + t, -hd + .04, z0 + .32), (hw - t, hd - t - .12, z0 + .335), "cabinet_grey", .0)
    sweep("Cable_Loop", [(-hw + .06, hd - .1, z0 + .2), (-.1, -.05, z0 + .05), (.15, .0, z0 + .2), (.25, hd - .1, z0 + .45)], .012, "cable", 6)
    colbox("Body", (-hw, -hd + .02, z0), (hw, hd, z1 + .06), "sheet_metal")
    parts = [box("Door", (-hw + .003, -hd - .02, z0 + .005), (hw - .003, -hd, z1 - .005), "cabinet_grey", .006),
             box("Door_Handle", (hw - .07, -hd - .045, z0 + .7), (hw - .05, -hd - .02, z0 + .86), "steel", .004),
             prism("Warning", [(-.1, z0 + 1.1), (.1, z0 + 1.1), (0, z0 + 1.28)], "Y", -hd - .023, -hd - .02, "rail_yellow")]
    col = colbox("Door", (-hw, -hd - .045, z0), (hw, -hd, z1), "sheet_metal")
    door(parts, (-hw + .003, -hd, 0), [col], ajar=12, n=0, left=True)
    slot((0, -.05, z0 + t + .01), 0)
    slot((.1, -.05, z0 + .34), 1)


def build_palisade_fence_panel():
    """A 2.4 m steel palisade fence bay (new; plant, self-storage, substation): an I-section post on a concrete
    footing at its -X end, two angle rails and nineteen W-section pales with triple-pointed tops in faded green; one
    pale bent outward. Tiles along X every 2.75 m."""
    plant_mats()
    L, H = 2.75, 2.4
    x0 = -L / 2
    box("Footing", (x0 - .2, -.2, 0), (x0 + .2, .2, .05), "concrete", .02)
    box("Post_Web", (x0 - .01, -.045, 0), (x0 + .01, .045, H + .045), "palisade_green", .002)
    for y in (-.05, .05):
        box("Post_Flange", (x0 - .05, y - .006, 0), (x0 + .05, y + .006, H + .05), "palisade_green", .002)
    colbox("Post", (x0 - .05, -.056, 0), (x0 + .05, .056, H + .05), "metal_heavy")
    for z in (.4, H - .4):
        box("Rail", (x0 + .05, .056, z - .025), (-x0, .1, z + .025), "palisade_green", .003)
        box("Rail_Lip", (x0 + .05, .06, z + .026), (-x0, .096, z + .034), "palisade_green", .0)
    n = 19
    for k in range(n):
        x = x0 + .13 + k * (L - .2) / n
        pts = [(x - .033, 0), (x + .033, 0), (x + .033, H - .1), (x + .022, H - .06), (x + .011, H - .1), (x, H), (x - .011, H - .1),
               (x - .022, H - .06), (x - .033, H - .1)]
        if k == 13:
            m = Matrix.Translation((x, .108, 1.2)) @ Matrix.Rotation(math.radians(5), 4, "Y") @ Matrix.Translation((-x, -.108, -1.2))
            prism("Pale", pts, "Y", .1178, .1338, "palisade_green", mtx=m)
            continue
        prism("Pale", pts, "Y", .1008, .1168, "palisade_green")
    colbox("Pales", (x0 + .05, .05, 0), (-x0, .12, H), "metal_heavy")


# ============================================================================================== batch 10: container park
def park_mats():
    plant_mats()
    addmat("bank_green", "BankGreen", "plastic", "truck_paint_white", (.20, .34, .24), rough=.5)
    addmat("bank_teal", "BankTeal", "sheet_metal", "truck_paint_white", (.20, .40, .42), rough=.5)
    addmat("shard_green", "GlassShardGreen", "glass", None, (.20, .40, .25), rough=.15, alpha=.6)
    addmat("rubble", "Rubble", "concrete", "concrete_smooth", (.70, .66, .60), rough=.95)
    addmat("green_waste", "GreenWaste", "soil", "grass_lawn_dry", (.55, .62, .38), rough=.95)
    addmat("cloth_red", "ClothRed", "fabric", None, (.45, .14, .12), rough=.9)
    addmat("cloth_blue", "ClothBlue", "fabric", None, (.18, .26, .42), rough=.9)
    addmat("crt_grey", "CrtGrey", "plastic", None, (.62, .60, .55), rough=.5)
    addmat("hut_panel", "HutPanel", "cladding", "truck_paint_white", (.72, .70, .62), rough=.6)


def rolloff_skip(colour, fill=None, seed=0):
    """A 6 x 2.5 m roll-off skip (rim at 2.4 m): channel skids, a floor, walls with outside posts, a box top rail, a
    sloped front with the hook frame, rear barn doors with locking bars; optionally filled to 1.6 m with `fill`."""
    L, W, H = 6.0, 2.5, 2.4
    hl, hw = L / 2, W / 2
    t = .04
    z0 = .25
    for y in (-.6, .6):
        box("Skid", (-hl, y - .08, 0), (hl, y + .08, z0), "graphite", .006)
    cyl("Roller", .12, 2.0, (hl - .2, 0, .12), "steel", "Y", 12)
    box("Floor", (-hl + .5, -hw + t, z0), (hl, hw - t, z0 + t), colour, .004)
    colbox("Floor", (-hl + .5, -hw, 0), (hl, hw, z0 + t), "sheet_metal")
    for sy in (-1, 1):
        ya, yb = sorted((sy * hw, sy * (hw - t)))
        prism("Side_Wall", [(-hl + .5, z0), (hl, z0), (hl, H), (-hl, H)], "Y", ya, yb, colour)
        C.col_mesh("Side_Wall", [(x, ya, z) for x, z in ((-hl + .5, z0), (hl, z0), (hl, H), (-hl, H))] +
                   [(x, yb, z) for x, z in ((-hl + .5, z0), (hl, z0), (hl, H), (-hl, H))], BOX_FACES, "sheet_metal").parent = RB.R
        for k in range(6):
            x = -hl + 1.0 + k * .95
            yp = sy * (hw + .04)
            box("Wall_Post", (x - .05, min(yp, sy * hw), z0), (x + .05, max(yp, sy * hw), H - .05), colour, .006)
        tube("Top_Rail", (-hl + .2, sy * (hw + .02), H), (hl, sy * (hw + .02), H), .06, colour, 6)
    # sloped front end (-X) and the hook frame
    slope = math.atan2(.5, H - z0)
    m = Matrix.Translation((-hl + .25 + t / 2, 0, (z0 + H) / 2)) @ Matrix.Rotation(-slope, 4, "Y")
    obox("Front_Wall", (t, W - .02, math.hypot(.5, H - z0)), m, colour, .004, "sheet_metal")
    for y in (-.4, .4):
        bar("Hook_Frame", (-hl + .5, y, z0), (-hl - .05, y * .3, H + .35), .1, colour)
    tube("Hook_Bar", (-hl - .05, -.15, H + .35), (-hl - .05, .15, H + .35), .04, "steel", 8)
    # rear barn doors (+X)
    for sy in (-1, 1):
        box("Rear_Door", (hl, min(0, sy * hw), z0), (hl + t, max(0, sy * hw), H - .02), colour, .006)
        for z in (z0 + .4, H - .4):
            box("Door_Hinge", (hl, sy * hw - .03, z), (hl + .06, sy * hw + .03, z + .1), "steel", .004)
        tube("Lock_Bar", (hl + .055, sy * .15, z0 + .1), (hl + .055, sy * .15, H - .1), .02, "steel", 6)
    colbox("Rear_Door", (hl, -hw, z0), (hl + t, hw, H), "sheet_metal")
    if fill:
        fill(L, W, H, z0, hw, seed)


def _fill_mound(mat, top, hw, L, seed):
    blob("Fill", (.2, 0, top - .55), (L - 1.0, 2 * hw - .12, 1.1), mat, seed, floor=top - .56, rough=.06)
    box("Fill_Base", (-L / 2 + .55, -hw + .045, .29), (L / 2 - .02, hw - .045, top - .55), mat, .0)
    colbox("Fill", (-L / 2 + .7, -hw + .06, 0), (L / 2 - .1, hw - .06, top - .1), "soil")


def fill_z(x, y, top, hw, L):
    """The fill mound's surface height at (x, y) (the ellipsoid _fill_mound makes)."""
    rx, ry, rz = (L - 1.0) / 2, hw - .06, .55
    q = 1 - ((x - .2) / rx) ** 2 - (y / ry) ** 2
    return top - .55 + rz * math.sqrt(max(q, 0.0))


def fill_rubble(L, W, H, z0, hw, seed):
    rng = random.Random(seed)
    top = 2.05
    _fill_mound("rubble", top, hw, L, seed)
    for k in range(14):
        x, y = rng.uniform(-2.0, 2.4), rng.uniform(-hw + .4, hw - .4)
        obox("Rubble_Chunk", (rng.uniform(.2, .5), rng.uniform(.15, .4), rng.uniform(.1, .25)),
             at((x, y, fill_z(x, y, top, hw, L) - .02), rng.uniform(0, 180), rng.uniform(-25, 25), rng.uniform(-25, 25)),
             rng.choice(("block_grey", "rubble", "concrete")), .02)
    for k in range(3):
        xa, ya, xb, yb = rng.uniform(-2, 0), rng.uniform(-.7, .7), rng.uniform(.5, 2.3), rng.uniform(-.7, .7)
        tube("Rebar", (xa, ya, fill_z(xa, ya, top, hw, L) - .02), (xb, yb, fill_z(xb, yb, top, hw, L) + .2), .012, "rust", 5)


def fill_wood(L, W, H, z0, hw, seed):
    rng = random.Random(seed)
    top = 1.95
    _fill_mound("wood", top, hw, L, seed)
    for k in range(18):
        x, y = rng.uniform(-2.0, 2.4), rng.uniform(-hw + .45, hw - .45)
        obox("Plank", (rng.uniform(.8, 1.6), rng.uniform(.1, .2), .025),
             at((x, y, fill_z(x, y, top, hw, L) - .005), rng.uniform(0, 180), rng.uniform(-10, 10), rng.uniform(-10, 10)),
             rng.choice(("wood", "rawwood", "pine", "darkwood")), .004)
    obox("Pallet_Broken", (1.2, .8, .14), at((-.8, .3, fill_z(-.8, .3, top, hw, L) - .02), 25, 0, 12), "wood", .006)


def fill_green(L, W, H, z0, hw, seed):
    rng = random.Random(seed)
    top = 2.1
    _fill_mound("green_waste", top, hw, L, seed)
    for k in range(10):
        x, y = rng.uniform(-2.0, 2.2), rng.uniform(-hw + .4, hw - .4)
        p = Vector((x, y, fill_z(x, y, top, hw, L) - .03))
        d = Vector((rng.uniform(-1, 1), rng.uniform(-1, 1), rng.uniform(.0, .5))).normalized() * rng.uniform(.4, .9)
        tube("Branch", tuple(p - d * .3), tuple(p + d), rng.uniform(.02, .05), "log_wood", 5)


def fill_metal(L, W, H, z0, hw, seed):
    rng = random.Random(seed)
    top = 1.95
    _fill_mound("scrap_mound" if "scrap_mound" in BL.M else "rust", top, hw, L, seed)
    for k in range(12):
        x, y = rng.uniform(-2.0, 2.4), rng.uniform(-hw + .45, hw - .45)
        obox("Scrap_Sheet", (rng.uniform(.5, 1.0), rng.uniform(.3, .6), .012),
             at((x, y, fill_z(x, y, top, hw, L) - .01), rng.uniform(0, 180), rng.uniform(-20, 20), rng.uniform(-20, 20)),
             rng.choice(("rust", "drum_rust", "steel", "drum_blue")), .003)
    for k in range(6):
        x, y = rng.uniform(-2, 2.2), rng.uniform(-.7, .7)
        p = Vector((x, y, fill_z(x, y, top, hw, L)))
        d = Vector((rng.uniform(-1, 1), rng.uniform(-1, 1), rng.uniform(-.2, .3))).normalized() * rng.uniform(.4, .9)
        tube("Scrap_Pipe", tuple(p - d), tuple(p + d), rng.uniform(.02, .05), rng.choice(("steel", "rust", "galv")), 6)
    drum(at((1.5, -.3, fill_z(1.5, -.3, top, hw, L) + .1), 0, 0, 80) @ Matrix.Translation((0, 0, -.44)), "drum_rust", False)


def build_rolloff_skip():
    """An empty 6 m roll-off skip (new; the container park's deck ring): yellow, skids and rear rollers, ribbed walls,
    a sloped front with its hook frame, rear barn doors with locking bars; rubble dust on the floor."""
    park_mats()
    rolloff_skip("skip_yellow")
    lathe("Dust", [(0, .29), (1.0, .29), (.5, .33), (0, .34)], "rubble", 12).data.transform(Matrix.Translation((.5, 0, 0)))


def build_rolloff_skip_rubble():
    """The roll-off skip, rust-brown, filled with broken blocks, concrete chunks and rebar (new)."""
    park_mats()
    rolloff_skip("drum_rust", fill_rubble, 1)


def build_rolloff_skip_wood():
    """The roll-off skip, faded blue, filled with planks and a broken pallet (new)."""
    park_mats()
    rolloff_skip("drum_blue", fill_wood, 2)


def build_rolloff_skip_green():
    """The roll-off skip, green, filled with green waste, branches and leaves (new)."""
    park_mats()
    rolloff_skip("skip_green", fill_green, 3)


def build_rolloff_skip_metal():
    """The roll-off skip, slate grey, filled with scrap sheets, pipes and a drum (new)."""
    park_mats()
    addmat("scrap_mound", "ScrapMound", "metal_heavy", None, (.17, .11, .07), rough=.85)
    rolloff_skip("st_slate", fill_metal, 4)


def build_bottle_bank():
    """A bottle bank igloo (new): a faded green dome with three round apertures and rubber flaps, a lifting knob on
    top, glass shards scattered round its foot."""
    park_mats()
    prof = [(0, 0), (.75, 0), (.76, .05), (.74, .6), (.66, 1.0), (.5, 1.3), (.28, 1.5), (0, 1.56)]
    lathe("Igloo", prof, "bank_green", 24)
    for k in range(3):
        a = math.radians(-90 + (k - 1) * 70)
        x, y = .6 * math.cos(a), .6 * math.sin(a)
        m = Matrix.Translation((x, y, 1.1)) @ Matrix.Rotation(a - math.pi / 2, 4, "Z") @ Matrix.Rotation(math.radians(30), 4, "X")
        sweep("Aperture_Rim", [tuple(m @ Vector((.1 * math.cos(2 * math.pi * j / 12), 0, .1 * math.sin(2 * math.pi * j / 12))))
                                for j in range(12)], .02, "rubber", 5, closed=True, caps=False)
        ob = cyl("Aperture_Flap", .09, .01, (0, 0, 0), "rubber", "Y", 12)
        ob.data.transform(m)
    lathe("Lift_Knob", [(0, 1.54), (.06, 1.54), (.06, 1.68), (.14, 1.72), (.12, 1.76), (0, 1.77)], "steel", 12)
    rng = random.Random(101)
    for k in range(10):
        a = rng.uniform(0, 2 * math.pi)
        r = rng.uniform(.8, 1.1)
        obox("Glass_Shard", (rng.uniform(.03, .07), rng.uniform(.02, .05), .004), at((r * math.cos(a), r * math.sin(a), .0025 + k * .0003),
                                                                                      rng.uniform(0, 180)), "shard_green", .0)
    for (r0, z0), (r1, z1) in zip(prof[1:-1], prof[2:]):
        if z1 > z0:
            RB.frustum_col("Igloo", 0, 0, r0, z0, max(r1, .05), z1, "plastic", 12)


def build_textile_bank():
    """A clothes bank (new): a teal steel cabinet with a sloped roof, a hopper chute hanging open at the front, a
    padlocked service door at the back, clothes bags and a jumper spilled at its foot."""
    park_mats()
    W, D, H = 1.2, 1.0, 1.75
    hw, hd = W / 2, D / 2
    box("Body", (-hw, -hd, .08), (hw, hd, H), "bank_teal", .01, col="sheet_metal")
    prism("Roof", [(-hd - .05, H), (hd + .05, H), (hd + .05, H + .1), (-hd - .05, H + .25)], "X", -hw - .05, hw + .05, "bank_teal")
    for x in (-hw + .1, hw - .1):
        box("Foot", (x - .06, -hd + .06, 0), (x + .06, hd - .06, .08), "graphite", .004)
    box("Chute_Frame", (-.35, -hd - .02, 1.05), (.35, -hd, 1.5), "graphite", .004)
    m = Matrix.Translation((0, -hd - .02, 1.1)) @ Matrix.Rotation(math.radians(55), 4, "X")
    obox("Chute", (.66, .03, .4), m @ Matrix.Translation((0, 0, .2)), "bank_teal", .006)
    obox("Chute_Handle", (.3, .04, .04), m @ Matrix.Translation((0, -.04, .38)), "steel", .006)
    box("Service_Door", (-.4, hd, .3), (.4, hd + .015, 1.4), "bank_teal", .004)
    box("Padlock", (.32, hd + .015, .8), (.38, hd + .04, .88), "steel", .004)
    bin_bag((-.3, -.85, .14), (.5, .44, .28), "bag_grey", 103)
    bin_bag((.35, -.9, .12), (.46, .4, .24), "bag_black", 104, split=True)
    blob("Jumper", (-.05, -1.25, .03), (.5, .4, .07), "cloth_red", 105, rough=.15)
    blob("Jumper", (.5, -1.3, .025), (.4, .35, .06), "cloth_blue", 106, rough=.15)


def mesh_panel(x0, x1, z0, z1, y, pitch=.15, r=.006, axis="X"):
    """A welded mesh panel of thin bars in a plane (along X at y, or along Y at x when axis is 'Y')."""
    def P(u, z):
        return (u, y, z) if axis == "X" else (y, u, z)
    edges = []
    u = x0
    while u <= x1 + 1e-6:
        edges.append((P(u, z0), P(u, z1)))
        u += pitch
    z = z0
    while z <= z1 + 1e-6:
        edges.append((P(x0, z), P(x1, z)))
        z += pitch
    R2.struts("Mesh", edges, r, "galv", 4)


def build_hazmat_cage():
    """The hazardous-waste cage by the gate (new): a galvanised frame with welded mesh sides and a roof, its gate
    swung open; inside drums, gas bottles, paint tins and black bags."""
    park_mats()
    W, D, H = 2.0, 1.2, 2.0
    hw, hd = W / 2, D / 2
    for sx in (-1, 1):
        for sy in (-1, 1):
            box("Cage_Post", (sx * hw - .03, sy * hd - .03, 0), (sx * hw + .03, sy * hd + .03, H), "galv", .004)
    for z in (.05, H - .03):
        for sy in (-1, 1):
            box("Cage_Rail", (-hw, sy * hd - .02, z - .02), (hw, sy * hd + .02, z + .02), "galv", .003)
        for sx in (-1, 1):
            box("Cage_Rail", (sx * hw - .02, -hd, z - .02), (sx * hw + .02, hd, z + .02), "galv", .003)
    mesh_panel(-hw, hw, .05, H - .03, hd)
    mesh_panel(-hd, hd, .05, H - .03, -hw, axis="Y")
    mesh_panel(-hd, hd, .05, H - .03, hw, axis="Y")
    box("Roof", (-hw - .05, -hd - .05, H), (hw + .05, hd + .05, H + .03), "galv", .006)
    # the gate (front, -Y), swung open 100 deg on its left post
    gm = Matrix.Translation((-hw, -hd, 0)) @ Matrix.Rotation(math.radians(-100), 4, "Z")
    edges = []
    for k in range(int(W / .15) + 1):
        u = min(k * .15, W - .02)
        edges.append(((u, 0, .08), (u, 0, H - .06)))
    for k in range(int((H - .14) / .15) + 1):
        z = .08 + k * .15
        edges.append(((0, 0, z), (W - .02, 0, z)))
    edges = [(tuple(gm @ Vector(a)), tuple(gm @ Vector(b))) for a, b in edges]
    R2.struts("Gate_Mesh", edges, .006, "galv", 4)
    for z in (.3, H - .3):
        cyl("Gate_Hinge", .02, .1, (-hw, -hd, z), "steel", "Z", 8)
    obox("Gate_Frame", (W - .02, .03, .04), gm @ Matrix.Translation(((W - .02) / 2, 0, H - .06)), "galv", .004)
    obox("Gate_Frame", (W - .02, .03, .04), gm @ Matrix.Translation(((W - .02) / 2, 0, .08)), "galv", .004)
    obox("Gate_Frame", (.04, .03, H - .14), gm @ Matrix.Translation((W - .04, 0, H / 2)), "galv", .004)
    C.col_mesh("Gate", RB.box_corners((W, .05, H), gm @ Matrix.Translation((W / 2, 0, H / 2))), BOX_FACES, "metal_heavy").parent = RB.R
    # contents
    drum(at((-.55, .2, 0), 10), "drum_blue")
    drum(at((.05, .25, 0), 40), "jerry_red")
    for k, (x, y) in enumerate(((.55, .3), (.7, .05), (.45, .05))):
        lathe("Gas_Bottle", [(0, 0), (.13, 0), (.13, .7), (.08, .82), (.03, .85), (.03, .9), (0, .9)], ("st_ochre", "led_teal", "st_slate")[k],
              12, centre=(x, y))
    for k in range(4):
        lathe("Paint_Tin", [(0, 0), (.09, 0), (.09, .2), (0, .2)], ("bone", "st_clay", "board_paper", "st_slate")[k], 10,
              centre=(-.7 + k * .2, -.35))
    bin_bag((.1, -.25, .15), (.5, .4, .3), "bag_black", 107)
    colbox("Cage_Back", (-hw, hd - .03, 0), (hw, hd + .03, H), "metal_heavy")
    colbox("Cage_End", (-hw - .03, -hd, 0), (-hw + .03, hd, H), "metal_heavy")
    colbox("Cage_End", (hw - .03, -hd, 0), (hw + .03, hd, H), "metal_heavy")
    colbox("Roof", (-hw - .05, -hd - .05, H), (hw + .05, hd + .05, H + .03), "metal_heavy")


def crt_monitor(m):
    obox("Crt_Front", (.4, .06, .34), m @ Matrix.Translation((0, 0, .17)), "crt_grey", .01)
    obox("Crt_Screen", (.32, .004, .25), m @ Matrix.Translation((0, -.031, .18)), "screen", .0)
    lathe("Crt_Back", [(.2, 0), (.08, .32), (0, .32)], "crt_grey", 4).data.transform(
        m @ Matrix.Translation((0, .03, .17)) @ Matrix.Rotation(math.radians(-90), 4, "X") @ Matrix.Rotation(math.radians(45), 4, "Z"))


def build_ewaste_cage():
    """A roll cage of e-waste (pc_case, lootable): mesh sides on castors stacked with old PC towers, CRT monitors and
    keyboards, cables hanging out; its front gate ajar on the left hinge (OPEN_DOOR_0), LOOT_SLOT_0-1 on the shelves."""
    park_mats()
    W, D, H = .8, .7, 1.75
    hw, hd = W / 2, D / 2
    zb = .16
    box("Base", (-hw, -hd, zb - .04), (hw, hd, zb), "galv", .004, col="metal_heavy")
    for sx in (-1, 1):
        for sy in (-1, 1):
            cyl("Castor", .06, .04, (sx * (hw - .08), sy * (hd - .08), .06), "tyre", "X", 10)
            box("Castor_Fork", (sx * (hw - .08) - .03, sy * (hd - .08) - .01, .06), (sx * (hw - .08) + .03, sy * (hd - .08) + .01, zb - .04),
                "steel", .0)
    for sx in (-1, 1):
        for sy in (-1, 1):
            box("Cage_Post", (sx * hw - .015, sy * hd - .015, zb), (sx * hw + .015, sy * hd + .015, H), "galv", .003)
    mesh_panel(-hw, hw, zb, H, hd)
    mesh_panel(-hd, hd, zb, H, -hw, axis="Y")
    mesh_panel(-hd, hd, zb, H, hw, axis="Y")
    box("Shelf", (-hw + .015, -hd + .015, zb + .75), (hw - .015, hd - .015, zb + .77), "galv", .0)
    colbox("Cage_Back", (-hw, hd - .02, zb), (hw, hd + .02, H), "metal_heavy")
    for sx in (-1, 1):
        colbox("Cage_Side", (sx * hw - .02, -hd, zb), (sx * hw + .02, hd, H), "metal_heavy")
    colbox("Shelf", (-hw, -hd, zb + .75), (hw, hd, zb + .77), "metal_heavy")
    # contents
    for k, x in enumerate((-.25, -.02)):
        box("Pc_Tower", (x - .09, -.2, zb), (x + .09, .22, zb + .42), "crt_grey" if k else "rack_black", .006)
        box("Pc_Bay", (x - .07, -.205, zb + .32), (x + .07, -.2, zb + .37), "graphite", .0)
    crt_monitor(at((.2, .05, zb), -15))
    crt_monitor(at((-.15, .05, zb + .77), 10))
    obox("Keyboard_Old", (.44, .15, .03), at((.15, -.1, zb + .785), 25), "crt_grey", .006)
    sweep("Cable_Hang", [(.1, -.1, zb + .8), (.2, -hd + .05, zb + .7), (.25, -hd - .05, zb + .4)], .006, "cable", 5)
    sweep("Cable_Hang", [(-.3, .1, zb + .4), (-.36, -hd + .02, zb + .3), (-.34, -hd - .06, zb + .1)], .006, "cable", 5)
    slot((0, -.15, zb + .45), 0)
    slot((.15, -.1, zb + .8), 1)
    # the gate, hinged on the left front post
    edges = []
    gx0, gx1 = -hw + .02, hw - .02
    for k in range(int((gx1 - gx0) / .15) + 1):
        u = gx0 + k * .15
        edges.append(((u, -hd, zb + .02), (u, -hd, H - .02)))
    for k in range(int((H - zb) / .15) + 1):
        z = zb + .02 + k * .15
        edges.append(((gx0, -hd, z), (gx1, -hd, z)))
    gate = R2.struts("Gate_Mesh", edges, .006, "galv", 4)
    frame = [box("Gate_Frame", (gx0, -hd - .012, zb + .01), (gx1, -hd + .012, zb + .035), "galv", .0),
             box("Gate_Frame", (gx0, -hd - .012, H - .035), (gx1, -hd + .012, H - .01), "galv", .0),
             box("Gate_Frame", (gx1 - .025, -hd - .012, zb + .01), (gx1, -hd + .012, H - .01), "galv", .0),
             box("Gate_Latch", (gx1 - .06, -hd - .04, H * .55), (gx1 - .02, -hd - .012, H * .55 + .05), "steel", .002)]
    col = colbox("Gate", (gx0, -hd - .04, zb), (gx1, -hd + .012, H), "metal_heavy")
    door([gate] + frame, (gx0, -hd, 0), [col], ajar=12, n=0, left=True)


def build_guard_hut():
    """The gate guard hut (new, a small building, enterable): a 2.4 x 2.0 m prefab cabin on a concrete base, cream
    panels, a flat roof with an overhang, windows on three sides (one pane broken), a door standing open, a desk
    shelf under the front window, a stool, a wall heater; collision walls, floor and roof."""
    park_mats()
    W, D, H = 2.4, 2.0, 2.5
    hw, hd = W / 2, D / 2
    t = .06
    zf = .15
    box("Base", (-hw - .05, -hd - .05, 0), (hw + .05, hd + .05, zf), "concrete", .02, col="concrete")
    box("Floor", (-hw + t, -hd + t, zf), (hw - t, hd - t, zf + .02), "st_slate", .0)
    # walls with openings: front (-Y) a window, the door on +X, windows on -X and the back
    wz0, wz1 = zf + 1.0, zf + 2.0
    door_y0, door_y1 = -.6, .25
    walls = [
        ("F", (-hw, -hd, zf), (hw, -hd + t, wz0)), ("F", (-hw, -hd, wz1), (hw, -hd + t, zf + H)),
        ("F", (-hw, -hd, wz0), (-hw + .3, -hd + t, wz1)), ("F", (hw - .3, -hd, wz0), (hw, -hd + t, wz1)),
        ("B", (-hw, hd - t, zf), (hw, hd, wz0)), ("B", (-hw, hd - t, wz1), (hw, hd, zf + H)),
        ("B", (-hw, hd - t, wz0), (-.4, hd, wz1)), ("B", (.4, hd - t, wz0), (hw, hd, wz1)),
        ("L", (-hw, -hd + t, zf), (-hw + t, hd - t, wz0)), ("L", (-hw, -hd + t, wz1), (-hw + t, hd - t, zf + H)),
        ("L", (-hw, -hd + t, wz0), (-hw + t, -.4, wz1)), ("L", (-hw, .4, wz0), (-hw + t, hd - t, wz1)),
        ("R", (hw - t, -hd + t, zf), (hw, door_y0, zf + H)), ("R", (hw - t, door_y1, zf), (hw, hd - t, zf + H)),
        ("R", (hw - t, door_y0, zf + 2.05), (hw, door_y1, zf + H)),
    ]
    for _, lo, hi in walls:
        box("Wall", lo, hi, "hut_panel", .004, col="cladding")
    for x in (-hw + .6, 0, hw - .6):
        box("Panel_Seam", (x - .004, -hd - .003, zf), (x + .004, -hd, zf + H), "graphite", .0)
    # glazing: front pane broken
    prism("Pane_Shard", [(-hw + .3, wz0), (0, wz0), (-.4, wz0 + .5), (-hw + .3, wz0 + .7)], "Y", -hd + .025, -hd + .035, "glass")
    box("Pane", (.05, -hd + .025, wz0), (hw - .3, -hd + .035, wz1), "glass", .0)
    box("Mullion", (0, -hd, wz0), (.05, -hd + t, wz1), "hut_panel", .002)
    box("Pane", (-.4, hd - .035, wz0), (.4, hd - .025, wz1), "glass", .0)
    box("Pane", (-hw + .025, -.4, wz0), (-hw + .035, .4, wz1), "glass", .0)
    # roof
    box("Roof", (-hw - .2, -hd - .2, zf + H), (hw + .2, hd + .2, zf + H + .12), "membrane", .01, col="cladding")
    box("Fascia", (-hw - .2, -hd - .21, zf + H), (hw + .2, -hd - .19, zf + H + .14), "st_clay", .004)
    # the door, standing open outward on its hinge at the +X wall
    dm = Matrix.Translation((hw, door_y0, 0)) @ Matrix.Rotation(math.radians(-95), 4, "Z")
    obox("Door", (.04, door_y1 - door_y0 - .02, 2.0), dm @ Matrix.Translation((.02, (door_y1 - door_y0) / 2, zf + 1.02)), "hut_panel", .006)
    obox("Door_Handle", (.04, .03, .14), dm @ Matrix.Translation((.06, door_y1 - door_y0 - .12, zf + 1.0)), "steel", .004)
    for z in (zf + .3, zf + 1.7):
        cyl("Door_Hinge", .02, .12, (hw, door_y0, z), "steel", "Z", 8)
    C.col_mesh("Door", RB.box_corners((.05, door_y1 - door_y0, 2.0), dm @ Matrix.Translation((.02, (door_y1 - door_y0) / 2, zf + 1.02))),
               BOX_FACES, "cladding").parent = RB.R
    # inside: desk shelf, stool, heater
    box("Desk", (-hw + t, -hd + t, zf + .75), (hw - .35, -hd + .55, zf + .78), "laminate", .004)
    for x in (-hw + .1, hw - .4):
        box("Desk_Bracket", (x - .02, -hd + t, zf + .55), (x + .02, -hd + .5, zf + .75), "steel", .002)
    papers(3, (-.6, -.85, .3, -.55), zf + .78, 108)
    lathe("Stool", [(0, zf), (.18, zf), (.15, zf + .03), (.05, zf + .03), (.05, zf + .6), (.17, zf + .6), (.17, zf + .65), (0, zf + .65)],
          "st_slate", 12, centre=(-.2, -.1))
    box("Heater", (-hw + t, .3, zf + .2), (-hw + t + .1, .9, zf + .6), "bone", .01)


def build_boom_barrier():
    """A gate barrier (new): a slate housing on a plinth with its 5 m arm raised, the arm striped in faded cream and
    clay; the rest post at the far end, its fork empty; a missing stripe segment."""
    park_mats()
    box("Plinth", (-.35, -.35, 0), (.35, .35, .12), "concrete", .02)
    box("Housing", (-.22, -.22, .12), (.22, .22, 1.05), "st_slate", .02, col="sheet_metal")
    box("Housing_Cap", (-.25, -.25, 1.05), (.25, .25, 1.1), "st_clay", .01)
    cyl("Pivot_Hub", .12, .2, (0, -.31, .9), "steel", "Y", 14)
    L = 5.0
    ang = math.radians(80)
    m = Matrix.Translation((0, -.32, .9)) @ Matrix.Rotation(-ang, 4, "Y")
    n = 10
    for k in range(n):
        if k == 6:
            continue
        mat = "st_cream" if k % 2 else "st_clay"
        obox("Arm_Segment", (L / n - .005, .08, .1), m @ Matrix.Translation((.2 + (k + .5) * L / n, 0, 0)), mat, .01)
    obox("Arm_Core", (L + .2, .06, .08), m @ Matrix.Translation((.1 + L / 2, 0, 0)), "steel", .006)
    obox("Counterweight", (.4, .14, .2), m @ Matrix.Translation((-.15, 0, 0)), "graphite", .02)
    x_end = L + .5
    box("Rest_Post", (x_end - .05, -.37, 0), (x_end + .05, -.27, .85), "st_slate", .006, col="sheet_metal")
    for dy in (-.04, .04):
        box("Rest_Fork", (x_end - .03, -.32 + dy - .01, .84), (x_end + .03, -.32 + dy + .01, .95), "steel", .002)
    C.col_mesh("Arm", RB.box_corners((L + .2, .1, .12), m @ Matrix.Translation((.1 + L / 2, 0, 0))), BOX_FACES, "sheet_metal").parent = RB.R


# ============================================================================================== batch 11: substation
def sub_mats():
    park_mats()
    addmat("lattice", "LatticeSteel", "metal_heavy", "truck_paint_white", (.36, .38, .38), rough=.5)
    addmat("kiosk_concrete", "KioskConcrete", "concrete", "concrete_smooth", (.82, .80, .76), rough=.9)


def shed_insulator(name, x, y, z, h, r=.07, sheds=None, mat="insulator"):
    """A porcelain post insulator standing at (x, y, z), h tall, with rain sheds."""
    n = sheds or max(3, int(h / .09))
    prof = [(0, 0), (r * .8, 0)]
    for k in range(n):
        z0 = .03 + k * (h - .08) / n
        prof += [(r * .7, z0), (r * 1.6, z0 + .02), (r * 1.5, z0 + .035), (r * .7, z0 + .05)]
    prof += [(r * .7, h - .03), (r * .9, h - .02), (r * .9, h), (0, h)]
    return lathe(name, prof, mat, 10, centre=(x, y)).data.transform(Matrix.Translation((0, 0, z)))


def build_power_transformer():
    """A substation power transformer (new; metal_heavy cover in the yard grid): a grey tank on a skid and a concrete
    plinth, two radiator banks of vertical fins with headers on each long side, three tall HV and three LV
    bushings in brown porcelain, a conservator tank on brackets with its pipe, a marshalling box, a ladder to the
    lid; rust runs, an oil stain."""
    sub_mats()
    L, W, H = 3.0, 1.8, 2.2
    hl, hw = L / 2, W / 2
    zp = .3
    box("Plinth", (-2.0, -1.6, 0), (2.0, 1.6, zp), "concrete", .03, col="concrete")
    for y in (-.6, .6):
        box("Skid", (-hl - .1, y - .1, zp), (hl + .1, y + .1, zp + .18), "graphite", .006)
    z0 = zp + .18
    box("Tank", (-hl, -hw, z0), (hl, hw, z0 + H), "transformer", .03, col="metal_heavy")
    box("Lid", (-hl - .04, -hw - .04, z0 + H), (hl + .04, hw + .04, z0 + H + .08), "transformer", .01)
    for k in range(16):
        x = -hl + .1 + k * (L - .2) / 15
        box("Lid_Bolt_Row", (x - .015, -hw - .045, z0 + H + .02), (x + .015, -hw - .035, z0 + H + .06), "steel", .0)
    for sy in (-1, 1):
        for bx in (-.75, .75):
            for k in range(10):
                x = bx - .45 + k * .1
                ya, yb2 = sorted((sy * hw, sy * (hw + .55)))
                box("Radiator_Fin", (x - .01, ya, z0 + .25), (x + .01, yb2, z0 + 1.95), "transformer", .0)
            for z in (z0 + .28, z0 + 1.92):
                tube("Radiator_Header", (bx - .5, sy * (hw + .27), z), (bx + .5, sy * (hw + .27), z), .05, "transformer", 8)
            ya, yb2 = sorted((sy * hw, sy * (hw + .55)))
            colbox("Radiator", (bx - .5, ya, z0 + .2), (bx + .5, yb2, z0 + 2.0), "metal_heavy")
    zt = z0 + H + .08
    for k in range(3):
        x = .3 + k * .45
        cyl("Bushing_Turret", .12, .15, (x, 0, zt + .075), "transformer", "Z", 12)
        shed_insulator("HV_Bushing", x, 0, zt + .15, 1.1, .08)
        cyl("Bushing_Cap", .06, .08, (x, 0, zt + 1.29), "steel", "Z", 10)
    for k in range(3):
        x = -1.2 + k * .3
        shed_insulator("LV_Bushing", x, -.2, zt, .5, .06)
        cyl("Bushing_Cap", .045, .05, (x, -.2, zt + .525), "steel", "Z", 8)
    for x in (-1.0, .9):
        box("Conservator_Bracket", (x - .05, .45, zt), (x + .05, .55, zt + .7), "graphite", .004)
    cyl("Conservator", .3, 2.0, (0, .5, zt + .95), "transformer", "X", 16, .03)
    tube("Conservator_Pipe", (-.2, .5, zt + .65), (-.2, .3, zt), .04, "graphite", 8)
    box("Marshalling_Box", (-.5, -hw - .3, z0 + .5), (.2, -hw, z0 + 1.4), "cabinet_grey", .01)
    for z in range(6):
        tube("Ladder_Rung", (hl + .05, -.25, z0 + .3 + z * .3), (hl + .05, .25, z0 + .3 + z * .3), .012, "steel", 5)
    for y in (-.25, .25):
        tube("Ladder_Stile", (hl + .05, y, z0 + .1), (hl + .05, y, zt + .3), .02, "steel", 6)
    for x, low in ((-.9, z0 + 1.2), (1.1, z0 + 1.0)):
        streak(x, z0 + H, low, .04, -hw - .002, "rust")
    prism("Oil_Stain", [(-1.0, -1.5), (.4, -1.55), (.9, -1.3), (-.2, -1.1)], "Z", zp, zp + .002, "oil_stain")
    colbox("Conservator", (-1.05, .2, zt), (1.05, .8, zt + 1.25), "metal_heavy")


def lattice_column(x, y, H, w=.6):
    """A square lattice column: four corner angles, horizontal ties and zig-zag bracing on every face."""
    hw = w / 2
    corners = [(x - hw, y - hw), (x + hw, y - hw), (x + hw, y + hw), (x - hw, y + hw)]
    edges = []
    for cx, cy in corners:
        edges.append(((cx, cy, .3), (cx, cy, H)))
    n = int((H - .3) / .6)
    for k in range(n + 1):
        z = .3 + k * (H - .3) / n
        for i in range(4):
            a, b = corners[i], corners[(i + 1) % 4]
            edges.append(((a[0], a[1], z), (b[0], b[1], z)))
            if k < n:
                z1 = .3 + (k + 1) * (H - .3) / n
                if k % 2 == 0:
                    edges.append(((a[0], a[1], z), (b[0], b[1], z1)))
                else:
                    edges.append(((b[0], b[1], z), (a[0], a[1], z1)))
    R2.struts("Lattice", edges, .025, "lattice", 4)
    box("Column_Footing", (x - hw - .2, y - hw - .2, 0), (x + hw + .2, y + hw + .2, .3), "concrete", .02)
    colbox("Column", (x - hw, y - hw, 0), (x + hw, y + hw, H), "metal_heavy")


def insulator_string(x, y, ztop, n=6):
    """A suspension string of cap-and-pin discs hanging from (x, y, ztop)."""
    tube("String_Link", (x, y, ztop), (x, y, ztop - .1), .015, "steel", 6)
    z = ztop - .1
    for k in range(n):
        lathe("Disc", [(0, 0), (.12, .02), (.13, .035), (.02, .06), (0, .07)], "insulator", 12, centre=(x, y)).data.transform(
            Matrix.Translation((0, 0, z - .07)))
        tube("Disc_Pin", (x, y, z - .07), (x, y, z - .135), .012, "steel", 6)
        z -= .13
    return z


def build_substation_gantry():
    """A substation gantry (new): two lattice columns on footings and a lattice beam 12 m across at 9 m, three
    insulator strings hanging from the beam with their droppers, one string broken and dangling."""
    sub_mats()
    span, H = 12.0, 9.0
    for x in (-span / 2, span / 2):
        lattice_column(x, 0, H + .6)
    # the beam: a rectangular truss along X
    edges = []
    for y in (-.3, .3):
        for z in (H, H + .6):
            edges.append(((-span / 2, y, z), (span / 2, y, z)))
    n = 20
    for k in range(n + 1):
        x = -span / 2 + k * span / n
        edges += [((x, -.3, H), (x, .3, H)), ((x, -.3, H + .6), (x, .3, H + .6)), ((x, -.3, H), (x, -.3, H + .6)),
                  ((x, .3, H), (x, .3, H + .6))]
        if k < n:
            x1 = x + span / n
            edges += [((x, -.3, H), (x1, -.3, H + .6)), ((x, .3, H + .6), (x1, .3, H))]
    R2.struts("Beam_Lattice", edges, .022, "lattice", 4)
    colbox("Beam", (-span / 2, -.3, H), (span / 2, .3, H + .6), "metal_heavy")
    for k, x in enumerate((-3.0, 0.0, 3.0)):
        if k == 2:
            zb = insulator_string(x, 0, H, 3)
            sweep("Dangling_Lead", [(x, 0, zb), (x + .3, .1, zb - 1.5), (x + .6, .2, zb - 3.0)], .015, "cable", 5)
            continue
        zb = insulator_string(x, 0, H, 6)
        sweep("Dropper", [(x, 0, zb), (x + .05, 0, zb - .6), (x + .1, 0, zb - 2.2)], .015, "cable", 5)
    for k in range(4):
        leaves(1, (-span / 2 - .5, -.8, -span / 2 + .5, .8), 940 + k, .3 + k * .0003)


def build_isolator_switch():
    """A three-phase disconnector on its steel stand (new): two posts and a beam at 2.5 m, two post insulators and a
    blade per phase, the middle blade standing open; the operating rod down to a padlocked handle box."""
    sub_mats()
    for x in (-1.3, 1.3):
        box("Stand_Post", (x - .1, -.1, 0), (x + .1, .1, 2.5), "galv", .006, col="metal_heavy")
        box("Stand_Footing", (x - .3, -.3, 0), (x + .3, .3, .2), "concrete", .02)
    box("Stand_Beam", (-1.5, -.6, 2.5), (1.5, .6, 2.6), "galv", .006, col="metal_heavy")
    for k, y in enumerate((-.4, 0, .4)):
        for x in (-.6, .6):
            box("Insulator_Base", (x - .08, y - .08, 2.6), (x + .08, y + .08, 2.66), "steel", .004)
            shed_insulator("Post_Insulator", x, y, 2.66, .9, .07)
            box("Contact", (x - .08, y - .05, 3.56), (x + .08, y + .05, 3.64), "steel", .006)
        if k == 1:
            m = Matrix.Translation((-.6, y, 3.62)) @ Matrix.Rotation(math.radians(-60), 4, "Y") @ Matrix.Translation((.6, 0, 0))
            obox("Blade", (1.2, .04, .06), m, "steel", .006)
        else:
            box("Blade", (-.6, y - .02, 3.59), (.6, y + .02, 3.65), "steel", .006)
    tube("Operating_Rod", (1.3, -.25, 2.5), (1.3, -.25, .9), .03, "steel", 8)
    box("Handle_Box", (1.18, -.4, .6), (1.42, -.18, 1.0), "cabinet_grey", .01)
    box("Handle", (1.25, -.46, .85), (1.35, -.4, .9), "jerry_red", .004)
    box("Padlock", (1.28, -.43, .7), (1.32, -.4, .76), "steel", .002)
    colbox("Insulators", (-.7, -.5, 2.6), (.7, .5, 3.65), "plastic")


def build_substation_fence_panel():
    """A 3 m chain-link bay for the substation yard (new): a galvanised post at its -X end with an outward-cranked arm
    carrying three strands of barbed wire, a top rail, diamond mesh, a bottom tension wire; the mesh bellied in one
    corner. Tiles along X every 3 m."""
    sub_mats()
    L, H = 3.0, 2.4
    x0 = -L / 2
    cyl("Post", .04, H + .02, (x0, 0, (H + .02) / 2), "galv", "Z", 10)
    lathe("Post_Footing", [(0, 0), (.15, 0), (.13, .08), (0, .08)], "concrete", 10, centre=(x0, 0))
    tube("Crank_Arm", (x0, 0, H - .05), (x0, -.35, H + .3), .025, "galv", 6)
    for k in range(3):
        f = (k + 1) / 3
        yb, zb = -.35 * f, H - .05 + .35 * f
        pts = [(x0 + (L * j / 12), yb, zb - .02 * math.sin(math.pi * j / 12)) for j in range(13)]
        sweep("Barbed_Wire", pts, .004, "steel", 4)
        for j in range(12):
            xx = x0 + .12 + j * .24
            obox("Barb", (.03, .004, .004), at((xx, yb, zb - .02 * math.sin(math.pi * (xx - x0) / L)), 45), "steel", .0)
    tube("Top_Rail", (x0, 0, H - .05), (-x0, 0, H - .05), .022, "galv", 8)
    tube("Tension_Wire", (x0, 0, .08), (-x0, 0, .08), .006, "galv", 4)
    # diamond mesh: two families of diagonals between the rail and the tension wire, bellied out near +X
    edges = []
    step = .12
    zb, zt = .08, H - .05
    nh = int((zt - zb) / step) + 1
    for k in range(-nh, int(L / step) + nh + 1):
        for sgn in (1, -1):
            xa = x0 + k * step
            # line x = xa + sgn*(z - zb), clipped to the bay
            za, zb2 = zb, zt
            xa0, xb0 = xa, xa + sgn * (zt - zb)
            if sgn > 0:
                if xb0 > -x0:
                    zb2 = zb + (-x0 - xa)
                    xb0 = -x0
                if xa0 < x0:
                    za = zb + (x0 - xa)
                    xa0 = x0
            else:
                if xb0 < x0:
                    zb2 = zb + (xa - x0)
                    xb0 = x0
                if xa0 > -x0:
                    za = zb + (xa - (-x0))
                    xa0 = -x0
            inside = all(x0 - 1e-6 <= v <= -x0 + 1e-6 for v in (xa0, xb0))
            if inside and zb2 - za > .05:
                edges.append(((xa0, 0, za), (xb0, 0, zb2)))
    def belly(p):
        x, y, z = p
        d = max(0.0, 1 - math.hypot(x - .9, z - .7) / .9)
        return (x, y - .12 * d * d, z)
    edges = [(belly(a), belly(b)) for a, b in edges]
    R2.struts("Chain_Link", edges, .003, "galv", 3)
    colbox("Fence", (x0 - .04, -.05, 0), (-x0, .05, H + .02), "sheet_metal")


def build_control_kiosk():
    """The substation's control kiosk (new, a small building, enterable): a 3 x 2.5 m concrete block kiosk with a
    flat roof slab, a steel door standing open, a barred high window, louvred vents, an air-conditioning unit on its
    side wall; inside a breaker panel with a big lever (the X4 breaker itself is a map object), a desk shelf."""
    sub_mats()
    W, D, H = 3.0, 2.5, 2.6
    hw, hd = W / 2, D / 2
    t = .2
    box("Floor", (-hw, -hd, 0), (hw, hd, .1), "kiosk_concrete", .01, col="concrete")
    dx0, dx1 = -.9, 0.0
    walls = [((-hw, -hd, .1), (dx0, -hd + t, H)), ((dx1, -hd, .1), (hw, -hd + t, H)), ((dx0, -hd, 2.15), (dx1, -hd + t, H)),
             ((-hw, hd - t, .1), (hw, hd, H)), ((-hw, -hd + t, .1), (-hw + t, hd - t, H)), ((hw - t, -hd + t, .1), (hw, hd - t, 1.8)),
             ((hw - t, -hd + t, 1.8), (hw, -.4, H)), ((hw - t, .4, 1.8), (hw, hd - t, H)), ((hw - t, -.4, 2.3), (hw, .4, H))]
    for lo, hi in walls:
        box("Wall", lo, hi, "kiosk_concrete", .006, col="concrete")
    for x in (-.35, -.25, -.15, -.05, .05, .15, .25, .35):
        tube("Window_Bar", (hw - .1, x, 1.8), (hw - .1, x, 2.3), .012, "steel", 5)
    box("Roof", (-hw - .15, -hd - .15, H), (hw + .15, hd + .15, H + .18), "kiosk_concrete", .01, col="concrete")
    # block joints on the outer faces (not across the door or window), a gutter, a downpipe, a step
    for k in range(10):
        z = .35 + k * .23
        for xa, xb in ((-hw, dx0), (dx1, hw)) if z < 2.15 else ((-hw, hw),):
            box("Block_Joint", (xa, -hd - .004, z), (xb, -hd + .001, z + .008), "board_paper", .0)
        box("Block_Joint", (-hw, hd - .001, z), (hw, hd + .004, z + .008), "board_paper", .0)
        box("Block_Joint", (-hw - .004, -hd, z), (-hw + .001, hd, z + .008), "board_paper", .0)
        if not 1.8 <= z <= 2.3:
            box("Block_Joint", (hw - .001, -hd, z), (hw + .004, hd, z + .008), "board_paper", .0)
    for k in range(6):
        x = -hw + .25 + k * .5
        if dx0 - .02 < x < dx1 + .02:
            continue
        box("Block_Perp", (x - .004, -hd - .004, .1), (x + .004, -hd + .001, H), "board_paper", .0)
    tube("Gutter", (-hw - .15, hd + .2, H + .05), (hw + .15, hd + .2, H + .05), .06, "galv", 8)
    tube("Downpipe", (hw + .05, hd + .2, H + .05), (hw + .05, hd + .2, .1), .045, "galv", 8)
    for z in (.6, 1.6):
        box("Pipe_Clip", (hw - .01, hd + .15, z), (hw + .1, hd + .25, z + .04), "galv", .0)
    box("Door_Step", (dx0 - .1, -hd - .4, 0), (dx1 + .1, -hd, .1), "kiosk_concrete", .01, col="concrete")
    box("Cable_Tray", (hw - .3, -hd - .08, .1), (hw - .15, -hd, 2.4), "galv", .004)
    box("Vent", (1.0, -hd - .005, .3), (1.3, -hd + .01, .55), "graphite", .0)
    box("Vent", (-1.3, hd - .01, 1.9), (-.9, hd + .005, 2.2), "graphite", .0)
    # the door standing open outward
    dm = Matrix.Translation((dx0, -hd, 0)) @ Matrix.Rotation(math.radians(-100), 4, "Z")
    obox("Door", (dx1 - dx0 - .02, .05, 2.05), dm @ Matrix.Translation(((dx1 - dx0) / 2, -.025, 1.125)), "cabinet_grey", .006)
    obox("Door_Handle", (.04, .04, .14), dm @ Matrix.Translation((dx1 - dx0 - .12, -.07, 1.1)), "steel", .004)
    for z in (.5, 1.8):
        cyl("Door_Hinge", .025, .12, (dx0, -hd, z), "steel", "Z", 8)
    C.col_mesh("Door", RB.box_corners((dx1 - dx0, .06, 2.05), dm @ Matrix.Translation(((dx1 - dx0) / 2, -.03, 1.125))), BOX_FACES,
               "sheet_metal").parent = RB.R
    # the AC unit on the -X side wall
    box("Ac_Unit", (-hw - .35, -.4, 1.2), (-hw, .4, 1.8), "cabinet_grey", .02)
    cyl("Ac_Fan", .2, .02, (-hw - .355, 0, 1.5), "graphite", "X", 16)
    for z in (1.15, 1.85):
        box("Ac_Bracket", (-hw - .35, -.35, z - .02), (-hw, -.3, z + .02), "steel", .0)
    tube("Ac_Pipe", (-hw - .1, .3, 1.2), (-hw - .1, .3, .9), .015, "foam_black" if "foam_black" in BL.M else "cable", 6)
    # inside: the breaker panel and a shelf
    box("Breaker_Panel", (-.8, hd - t - .25, .6), (.6, hd - t, 2.1), "cabinet_grey", .01)
    box("Breaker_Lever_Base", (.1, hd - t - .3, 1.1), (.3, hd - t - .25, 1.4), "graphite", .004)
    obox("Breaker_Lever", (.05, .05, .4), at((.2, hd - t - .35, 1.4), 0, -30), "jerry_red", .01)
    for k in range(4):
        box("Meter_Window", (-.7 + k * .3, hd - t - .255, 1.7), (-.5 + k * .3, hd - t - .25, 1.9), "screen", .0)
    box("Shelf", (-hw + t, -.6, .9), (-hw + t + .45, .6, .93), "laminate", .004)
    papers(2, (-hw + t + .05, -.4, -hw + t + .4, .4), .93, 110)


# ============================================================================================== batch 12: self-storage
KIT_TEX = ROOT / "game/assets/maps/extraction/textures"
PAINTS = {
    # 2026-10-11 (user: the roll-up doors rendered off-white): the self-storage kit's own teal paint texture at factor 1,
    # so the doors match the kit doors; the variants are that texture recoloured (chips and rust kept).
    "teal": ("RollerTeal", KIT_TEX / "storage_teal_metal.png"),
    "orange": ("RollerOrange", HERE / "textures/roller_paint_orange.png"),
    "blue": ("RollerBlue", HERE / "textures/roller_paint_blue.png"),
}


def paint_mat(key, paint, rough=.55):
    """A painted sheet-metal material from a full-colour paint texture (1 m repeat) with the kit's paint normal map."""
    name, image = PAINTS[paint]
    m = texmat(key, name, "sheet_metal", str(image), (1, 1, 1), rough, 1.0)
    nt = m.node_tree
    p = next(n for n in nt.nodes if n.type == "BSDF_PRINCIPLED")
    ti = nt.nodes.new("ShaderNodeTexImage")
    ti.image = bpy.data.images.load(str(KIT_TEX / "storage_teal_metal_normal.png"), check_existing=True)
    ti.image.colorspace_settings.name = "Non-Color"
    nm = nt.nodes.new("ShaderNodeNormalMap")
    nm.inputs["Strength"].default_value = .65
    nt.links.new(ti.outputs["Color"], nm.inputs["Color"])
    nt.links.new(nm.outputs["Normal"], p.inputs["Normal"])
    return m


def storage_mats(paint="teal"):
    sub_mats()
    paint_mat("door_teal", paint)
    addmat("store_grey", "StorageConcrete", "concrete", "concrete_smooth", (.78, .77, .74), rough=.9)
    addmat("void", "UnitDark", "concrete", None, (.03, .03, .035), rough=.95)


def roller_door_unit(x, raised=0.0, W=2.6, H=2.5, padlock=True, seed=0, interior=None):
    """A roll-up unit door centred at x in the plane y = 0 (the wall face), front at -Y: concrete jambs and a lintel,
    the roll housing, the teal slatted curtain (raised by `raised` m), a bottom rail with a handle and a padlock hasp.
    interior: also a dark unit volume behind it with cartons (for raised doors)."""
    hw = W / 2
    j = .15
    box("Jamb", (x - hw - j, -.05, 0), (x - hw, .2, H + .4), "store_grey", .01, col="concrete")
    box("Jamb", (x + hw, -.05, 0), (x + hw + j, .2, H + .4), "store_grey", .01, col="concrete")
    box("Lintel", (x - hw, -.05, H), (x + hw, .2, H + .4), "store_grey", .01, col="concrete")
    box("Roll_Housing", (x - hw, -.02, H - .02), (x + hw, .02, H + .02), "graphite", .0)
    z0 = raised
    n = int((H - z0) / .1)
    for k in range(n):
        z = z0 + .08 + k * (H - z0 - .08) / n
        box("Slat", (x - hw + .02, .03, z), (x + hw - .02, .06, z + (H - z0 - .08) / n - .008), "door_teal", .004)
    for sx in (-1, 1):
        box("Guide_Rail", (x + sx * (hw - .02) - .02, .02, 0), (x + sx * (hw - .02) + .02, .08, H), "steel", .002)
    box("Bottom_Rail", (x - hw + .02, .02, z0), (x + hw - .02, .065, z0 + .08), "steel", .004)
    box("Door_Handle", (x - .15, .0, z0 + .03), (x + .15, .02, z0 + .06), "steel", .004)
    box("Hasp", (x - .02, -.01, z0 + .02), (x + .02, .02, z0 + .1), "steel", .002)
    box("Unit_Plate", (x - .2, -.06, H + .15), (x + .2, -.05, H + .3), "plate_blank", .0)
    if raised < .05:
        if padlock:
            box("Padlock", (x - .025, -.035, z0 + .01), (x + .025, -.01, z0 + .07), "steel", .004)
        colbox("Door", (x - hw, .02, 0), (x + hw, .08, H), "sheet_metal")
    else:
        colbox("Door", (x - hw, .02, z0), (x + hw, .08, H), "sheet_metal")
        box("Padlock_Dropped", (x + .5, -.4, 0), (x + .56, -.37, .03), "steel", .004)
        rng = random.Random(seed)
        box("Unit_Floor", (x - hw + .02, .08, 0), (x + hw - .02, 1.98, .005), "void", .0)
        box("Unit_Back", (x - hw + .02, 1.98, 0), (x + hw - .02, 2.0, H), "void", .0)
        for sx in (-1, 1):
            box("Unit_Side", (x + sx * hw - (.02 if sx > 0 else 0), .08, 0), (x + sx * hw + (0 if sx > 0 else .02), 2.0, H), "void", .0)
        box("Unit_Ceiling", (x - hw + .02, .08, H - .02), (x + hw - .02, 1.98, H), "void", .0)
        colbox("Unit_Back", (x - hw, 1.98, 0), (x + hw, 2.0, H), "concrete")
        for sx in (-1, 1):
            colbox("Unit_Side", (x + sx * hw - (.02 if sx > 0 else 0), .08, 0), (x + sx * hw + (0 if sx > 0 else .02), 2.0, H), "concrete")
        for k in range(4):
            cx, cy = x + rng.uniform(-1.0, 1.0), rng.uniform(.6, 1.7)
            RB.carton("Carton", (cx - .25, cy - .2, 0), (cx + .25, cy + .2, rng.uniform(.3, .5)), rng.uniform(-20, 20))
        RB.carton("Carton", (x - .9, .3, 0), (x - .45, .65, .35), 15, open_flaps=True)


def build_roller_door():
    """A self-storage unit door (new): a 2.6 m teal roll-up curtain in concrete jambs and a lintel with its roll
    housing and guide rails, a bottom rail with a handle and a padlocked hasp, a blank unit plate. Set its back
    (Y = 0.2) into a wall; front at -Y."""
    storage_mats()
    roller_door_unit(0)


def build_roller_door_ajar():
    """The unit door raised half a metre (new; a unit you can loot: the loot spot goes inside): the padlock lies on
    the ground, and a dark unit volume with cartons sits behind the door."""
    storage_mats()
    roller_door_unit(0, raised=.5, seed=121)


def build_roller_door_orange():
    """Colour variant of the unit door (new, 2026-10-11): the same 2.6 m roll-up door in faded orange paint (the kit's
    teal paint texture recoloured, chips and rust kept); its padlock is missing and the hasp hangs empty."""
    storage_mats("orange")
    roller_door_unit(0, padlock=False)
    # the cut padlock dropped at the foot: body and a snapped shackle
    box("Padlock_Cut", (.32, -.2, 0), (.37, -.175, .055), "steel", .004)
    sweep("Shackle_Cut", [(.335, -.188, .055), (.335, -.188, .075), (.345, -.188, .085), (.36, -.188, .08)], .005, "steel", 6)


def build_roller_door_blue():
    """Colour variant of the unit door (new, 2026-10-11): the 2.6 m roll-up door in faded blue paint, padlocked."""
    storage_mats("blue")
    roller_door_unit(0)


def build_roller_door_strip():
    """A five-unit facade strip for the storage rows (new): five roll-up doors between concrete pilasters under a
    fascia and gutter with downpipes, the fourth door raised half a metre on a dark unit with cartons; rust runs
    from the gutter."""
    storage_mats()
    pitch = 3.2
    for k in range(5):
        x = -2 * pitch + k * pitch
        roller_door_unit(x, raised=.5 if k == 3 else 0.0, seed=130 + k, padlock=k != 1)
    L = 5 * pitch
    for k in range(4):
        x = -2 * pitch + (k + .5) * pitch
        box("Pilaster", (x - (pitch - 2.9) / 2, -.05, 0), (x + (pitch - 2.9) / 2, .2, 2.9), "store_grey", .01, col="concrete")
    for sx in (-1, 1):
        box("End_Pilaster", (sx * L / 2 - (.15 if sx > 0 else 0), -.05, 0), (sx * L / 2 + (0 if sx > 0 else .15), .2, 2.9), "store_grey",
            .01, col="concrete")
    box("Fascia", (-L / 2, -.1, 2.9), (L / 2, .2, 3.1), "door_teal", .01, col="sheet_metal")
    tube("Gutter", (-L / 2, -.17, 3.06), (L / 2, -.17, 3.06), .06, "galv", 8)
    for sx in (-1, 1):
        tube("Downpipe", (sx * (L / 2 - .3), -.17, 3.06), (sx * (L / 2 - .3), -.17, .1), .045, "galv", 8)
        tube("Shoe", (sx * (L / 2 - .3), -.17, .1), (sx * (L / 2 - .3), -.3, .03), .045, "galv", 8)
    for x in (-4.8, 1.6, 4.8):
        streak(x, 2.9, 2.0, .04, -.05, "rust")


def build_wall_ladder():
    """A caged wall ladder for the storage rows' roofs (new): galvanised stiles from the ground to a 3 m roof with
    rungs, wall brackets, the stile tops bent back into the wall just under the roof edge, a cage from 2 m up. Its
    back (the wall) is at Y = 0, the ladder in front.
    2026-10-11 (playtest: the stiles and grab hoops rose 1.1 m above the roof edge and blocked the mantle over it):
    nothing rises above the roof edge now. The mesh and the collision end at Z = 3.0, level with the roof."""
    storage_mats()
    H = 3.0
    y = -.2
    for x in (-.22, .22):
        tube("Stile", (x, y, 0), (x, y, H - .2), .025, "galv", 8)
        # the top return: the stile bends back and is bolted into the wall under the roof edge
        sweep("Stile_Return", [(x, y, H - .2), (x, y, H - .07), (x, y + .04, H - .03), (x, -.04, H - .03), (x, .0, H - .03)], .025,
              "galv", 8)
        box("Top_Bracket", (x - .04, -.012, H - .1), (x + .04, .0, H - .005), "galv", .003)
        for bx in (x - .026, x + .026):
            cyl("Bracket_Bolt", .007, .012, (bx, -.016, H - .075), "steel", "Y", 8)
        for z in (.4, 1.6):
            box("Wall_Bracket", (x - .03, y, z), (x + .03, 0, z + .05), "galv", .004)
        box("Foot_Plate", (x - .06, y - .06, 0), (x + .06, y + .06, .015), "galv", .003)
    for k in range(int((H - .1) / .28)):
        z = .28 + k * .28
        tube("Rung", (-.22, y, z), (.22, y, z), .016, "galv", 6)
    for k in range(3):
        z = 2.0 + k * .44
        pts = [(.22, y, z)] + [(.36 * math.cos(math.pi * j / 10), y - .1 - .36 * math.sin(math.pi * j / 10), z) for j in range(11)] + \
              [(-.22, y, z)]
        sweep("Cage_Hoop", pts, .014, "galv", 5)
    for a in (20, 90, 160):
        x, yy = .36 * math.cos(math.radians(a)), y - .1 - .36 * math.sin(math.radians(a))
        tube("Cage_Bar", (x, yy, 2.0), (x, yy, 2.88), .012, "galv", 5)
    colbox("Ladder", (-.3, y - .05, 0), (.3, y + .05, H), "metal_heavy")
    # the anti-climb shutter at the foot, hanging open on its hinge, its padlock gone
    hm = Matrix.Translation((-.22, y - .03, 0)) @ Matrix.Rotation(math.radians(-80), 4, "Z")
    obox("Shutter", (.5, .012, 1.7), hm @ Matrix.Translation((.25, -.006, 1.2)), "galv", .004)
    for z in (.5, 1.2, 1.9):
        obox("Shutter_Rib", (.46, .02, .03), hm @ Matrix.Translation((.25, -.02, z)), "galv", .002)
    obox("Shutter_Hasp", (.04, .03, .1), hm @ Matrix.Translation((.47, -.025, 1.2)), "steel", .002)
    for z in (.5, 1.9):
        cyl("Shutter_Hinge", .015, .08, (-.22, y - .03, z), "steel", "Z", 8)


# ================================================================================ batch 16: storage yard stand-ins
def yard_mats():
    storage_mats()
    addmat("strap_orange", "StrapOrange", "fabric", None, (.62, .20, .04), rough=.8)
    addmat("castor_grey", "CastorGrey", "plastic", None, (.30, .31, .32), rough=.6)
    addmat("truck_yellow", "PalletTruckYellow", "sheet_metal", "metal_painted_yellow", (.95, .9, .8), rough=.55)
    addmat("wrap", "StretchWrap", "plastic", None, (.80, .84, .86), rough=.25, alpha=.45)


def castor(m, r=.06, w=.032, swivel=True):
    """A trolley castor placed by the 4x4 m: a top plate at local z 2r + .03, a swivel bearing (swivel castors
    trail their wheel by 3 cm), a pressed fork, the wheel (axis X, rolling along Y) on its axle bolt, Z = 0 the floor."""
    top = 2 * r + .03
    obox("Castor_Plate", (.08, .08, .008), m @ Matrix.Translation((0, 0, top - .004)), "steel", .002)
    kz = top - .008
    trail = .03 if swivel else 0.0
    if swivel:
        cyl("Castor_Swivel", .02, .012, (0, 0, kz - .006), "steel", "Z", 10, mtx=m)
        kz -= .012
    obox("Castor_Bridge", (w + .022, trail + .05, .008), m @ Matrix.Translation((0, -trail / 2, kz - .004)), "steel", .002)
    for sx in (-1, 1):
        obox("Castor_Fork", (.006, .05, kz - r), m @ Matrix.Translation((sx * (w / 2 + .006), -trail, (kz + r) / 2)), "steel", .001)
    cyl("Castor_Wheel", r, w, (0, -trail, r), "tyre", "X", 14, .004, mtx=m)
    cyl("Castor_Hub", r * .55, w + .006, (0, -trail, r), "castor_grey", "X", 10, mtx=m)
    cyl("Castor_Axle", .008, w + .026, (0, -trail, r), "steel", "X", 6, mtx=m)


def build_cage_trolley():
    """A roll cage trolley left in a storage corridor (new): a galvanised base frame with a slatted deck on four
    castors (fixed at the back, swivel at the front, one turned across), mesh sides and back between square posts, the
    middle shelf folded up against the back, cartons stacked on the deck (the top one open), an orange load strap
    hanging loose from the front post, a torn scrap of stretch wrap on the right side rail, rust on the base. Open
    front at -Y."""
    yard_mats()
    W, D, H = .8, .7, 1.8
    hw, hd = W / 2, D / 2
    r = .06
    zt = 2 * r + .03            # castor plate top = base frame bottom
    zb = zt + .05               # deck top
    for sx in (-1, 1):
        castor(at((sx * (hw - .07), hd - .08, 0)), r, swivel=False)
    castor(at((-(hw - .07), -(hd - .08), 0), 180), r)
    castor(at((hw - .07, -(hd - .08), 0), 95), r)
    # base frame and deck
    for sy in (-1, 1):
        box("Base_Rail", (-hw, sy * hd - (.04 if sy > 0 else 0), zt), (hw, sy * hd + (0 if sy > 0 else .04), zb - .005), "galv", .003)
    for sx in (-1, 1):
        box("Base_Rail", (sx * hw - (.04 if sx > 0 else 0), -hd + .04, zt), (sx * hw + (0 if sx > 0 else .04), hd - .04, zb - .005), "galv",
            .003)
    box("Base_Cross", (-hw + .04, -.02, zt), (hw - .04, .02, zb - .005), "galv", .003)
    n = 5
    pitch = (D - .02) / n
    for k in range(n):
        y0 = -hd + .01 + k * pitch
        box("Deck_Slat", (-hw + .01, y0 + .006, zb - .005), (hw - .01, y0 + pitch - .006, zb), "galv", .002)
    for x in (-.25, .12, .31):
        streak(x, zb - .006, zt + .008, .025, -hd, "rust")
    # posts, rails and mesh (sides and back)
    p = .03
    for sx in (-1, 1):
        for sy in (-1, 1):
            box("Cage_Post", (sx * hw - (p if sx > 0 else 0), sy * hd - (p if sy > 0 else 0), zb),
                (sx * hw + (0 if sx > 0 else p), sy * hd + (0 if sy > 0 else p), H), "galv", .004)
    for sx in (-1, 1):
        for z0 in (zb, H - .03):
            box("Side_Rail", (sx * hw - (p if sx > 0 else 0), -hd + p, z0), (sx * hw + (0 if sx > 0 else p), hd - p, z0 + .03), "galv", .003)
        mesh_panel(-hd + p, hd - p, zb + .03, H - .03, sx * (hw - p / 2), pitch=.12, r=.005, axis="Y")
    for z0 in (zb, H - .03):
        box("Back_Rail", (-hw + p, hd - p, z0), (hw - p, hd, z0 + .03), "galv", .003)
    mesh_panel(-hw + p, hw - p, zb + .03, H - .03, hd - p / 2, pitch=.12, r=.005)
    # the middle shelf, folded up against the back on its two hinge brackets
    ys0, ys1 = hd - .056, hd - .036
    z0, z1 = zb + .75, zb + 1.33
    for sx in (-1, 1):
        box("Shelf_Frame", (sx * (hw - p) - (.02 if sx > 0 else 0), ys0, z0), (sx * (hw - p) + (0 if sx > 0 else .02), ys1, z1), "galv", .003)
        box("Shelf_Hinge", (sx * (hw - p) - (.03 if sx > 0 else 0), ys0 - .01, z0 - .01), (sx * (hw - p) + (0 if sx > 0 else .03), hd - p, z0 + .05),
            "steel", .002)
    for zz in (z0, z1 - .02):
        box("Shelf_Frame", (-hw + p + .02, ys0, zz), (hw - p - .02, ys1, zz + .02), "galv", .003)
    mesh_panel(-hw + p + .02, hw - p - .02, z0 + .02, z1 - .02, (ys0 + ys1) / 2, pitch=.12, r=.004)
    # cartons on the deck
    RB.carton("Carton", (-.35, -.3, zb), (-.02, .26, zb + .42), 2)
    RB.carton("Carton", (.01, -.31, zb), (.35, .05, zb + .34), -3)
    RB.carton("Carton", (.04, .08, zb), (.34, .27, zb + .3), 0)
    RB.carton("Carton", (-.32, -.24, zb + .42), (-.05, .18, zb + .72), 7, open_flaps=True)
    RB.carton("Carton", (.05, -.27, zb + .34), (.3, .0, zb + .56), 12)
    # the load strap, unhooked, hanging from the left front post, its buckle swinging low
    x0 = -hw + p / 2
    sweep("Load_Strap", [(x0, -hd - .008, 1.25), (x0 + .05, -hd - .03, 1.02), (x0 + .11, -hd - .05, .7), (x0 + .14, -hd - .06, .4),
                         (x0 + .14, -hd - .06, .36)], .008, "strap_orange", 4)
    obox("Strap_Buckle", (.04, .014, .05), at((x0 + .14, -hd - .06, .34)), "steel", .003)
    obox("Strap_Hook", (.03, .02, .04), at((x0, -hd - .012, 1.27)), "steel", .003)

    # a torn scrap of stretch wrap hanging off the right side's top rail
    def wrap(u, v):
        return (hw + .004 + .02 * v * math.sin(7 * u), -.2 + .36 * u, H - .012 - v * (.28 + .14 * math.sin(9 * u + 1)))
    sheet_mesh("Wrap_Scrap", .36, .4, wrap, "wrap", 10, 6, .003)
    # collision: the castors and base, the deck, the sides and the back (the cartons carry their own)
    colbox("Base", (-hw, -hd, 0), (hw, hd, zb), "metal_heavy")
    for sx in (-1, 1):
        colbox("Cage_Side", (sx * hw - (p if sx > 0 else 0), -hd, zb), (sx * hw + (0 if sx > 0 else p), hd, H), "sheet_metal")
    colbox("Cage_Back", (-hw + p, hd - p - .03, zb), (hw - p, hd, H), "sheet_metal")


def build_pallet_truck():
    """A hand pallet truck left in the yard (new): two pressed channel forks lowered, with tip rollers and entry
    rollers, the heel frame with the hydraulic pump on a steering turntable over two wheels, the tiller with a loop
    grip and a release lever, dropped back 25 deg; worn yellow paint scraped off the fork tops, a torn scrap of
    stretch wrap caught on the left fork, an oil stain under the pump. Forks to -Y."""
    yard_mats()
    FW, t, fh = .16, .005, .085
    fx = .19                      # fork centres: outer width .54
    y_tip, y_heel = -.82, .30
    for sx in (-1, 1):
        cx = sx * fx
        prof = [(-FW / 2, .02), (FW / 2, .02), (FW / 2, fh), (-FW / 2, fh)]
        inner = [(-FW / 2 + t, .02), (-FW / 2 + t, fh - t), (FW / 2 - t, fh - t), (FW / 2 - t, .02)]
        pts = [prof[3], prof[0], inner[0], inner[1], inner[2], inner[3], prof[1], prof[2]]
        prism("Fork", [(cx + u, z) for u, z in pts], "Y", y_tip + .1, y_heel, "truck_yellow", .002)
        prism("Fork_Nose", [(y_tip, .02), (y_tip + .1, .02), (y_tip + .1, fh), (y_tip + .03, .05)], "X", cx - FW / 2, cx + FW / 2,
              "truck_yellow", .002)
        # tip rollers in the channel and the entry roller under the nose
        for dx in (-.035, .035):
            cyl("Load_Roller", .035, .05, (cx + dx, y_tip + .19, .035), "castor_grey", "X", 12, .003)
        cyl("Roller_Axle", .008, FW, (cx, y_tip + .19, .035), "steel", "X", 6)
        cyl("Entry_Roller", .015, FW - .04, (cx, y_tip + .05, .02), "castor_grey", "X", 8)
        # paint scraped off the fork top where pallets slide
        rng = random.Random(160 + sx)
        for a, b in ((y_tip + .14, y_tip + .42), (y_tip + .5, y_tip + .62)):
            n = 7
            pts = [(cx + rng.uniform(-.055, -.03), a + (b - a) * k / (n - 1)) for k in range(n)]
            pts += [(cx + rng.uniform(.025, .055), b - (b - a) * k / (n - 1)) for k in range(n)]
            prism("Paint_Scrape", pts, "Z", fh + .0003, fh + .0009, "galv")
        colbox("Fork", (cx - FW / 2, y_tip, 0), (cx + FW / 2, y_heel, fh), "metal_heavy")
    # heel frame, turntable, steering wheels and the pump
    box("Fork_Frame", (-fx - FW / 2, y_heel, .02), (fx + FW / 2, y_heel + .05, .23), "truck_yellow", .006)
    box("Frame_Top", (-.15, y_heel + .05, .21), (.15, y_heel + .30, .23), "truck_yellow", .004)
    py = y_heel + .17
    cyl("Turntable", .12, .02, (0, py, .2), "graphite", "Z", 16, .002)
    for sx in (-1, 1):
        box("Wheel_Yoke", (sx * .095 - .006, py - .05, .07), (sx * .095 + .006, py + .05, .19), "graphite", .002)
        cyl("Steer_Wheel", .09, .05, (sx * .055, py, .09), "castor_grey", "X", 18, .006)
        cyl("Steer_Hub", .04, .056, (sx * .055, py, .09), "steel", "X", 10)
    cyl("Steer_Axle", .012, .2, (0, py, .09), "steel", "X", 8)
    cyl("Pump_Body", .055, .15, (0, py, .305), "truck_yellow", "Z", 16, .004)
    cyl("Pump_Collar", .062, .025, (0, py, .24), "graphite", "Z", 16, .002)
    box("Tiller_Pivot", (-.06, py - .04, .38), (.06, py + .04, .44), "truck_yellow", .004)
    cyl("Pivot_Pin", .014, .16, (0, py, .42), "steel", "X", 8)
    colbox("Heel", (-fx - FW / 2, y_heel, 0), (fx + FW / 2, y_heel + .05, .23), "metal_heavy")
    colbox("Steer", (-.15, y_heel + .05, 0), (.15, y_heel + .30, .23), "metal_heavy")
    colbox("Pump", (-.07, py - .065, .23), (.07, py + .065, .44), "metal_heavy")
    # the tiller, dropped back toward +Y
    L = 1.12
    Mt = Matrix.Translation((0, py, .42)) @ Matrix.Rotation(math.radians(-25), 4, "X")
    for sx in (-1, 1):
        obox("Tiller_Yoke", (.012, .06, .14), Mt @ Matrix.Translation((sx * .07, 0, .03)), "truck_yellow", .003)
    obox("Tiller_Bridge", (.152, .05, .02), Mt @ Matrix.Translation((0, 0, .09)), "truck_yellow", .003)
    tube("Tiller_Tube", tuple(Mt @ Vector((0, 0, .08))), tuple(Mt @ Vector((0, 0, L - .21))), .02, "truck_yellow", 10)
    loop = [(0, L - .22), (-.12, L - .17), (-.15, L - .09), (-.11, L - .01), (0, L), (.11, L - .01), (.15, L - .09), (.12, L - .17)]
    sweep("Tiller_Loop", [tuple(Mt @ Vector((u, 0, s))) for u, s in loop], .016, "truck_yellow", 8, closed=True, caps=False)
    # the grip rubber, its right end split and pushed back
    cyl("Grip_Rubber", .022, .13, (-.025, 0, L - .005), "rubber", "X", 10, .003, mtx=Mt)
    obox("Lever_Pivot", (.03, .03, .022), Mt @ Matrix.Translation((0, 0, L - .026)), "steel", .002)
    obox("Release_Lever", (.075, .012, .012), Mt @ Matrix.Translation((.045, 0, L - .032)) @ Matrix.Rotation(math.radians(-12), 4, "Y"),
         "graphite", .002)
    C.col_mesh("Tiller", RB.box_corners((.33, .06, L - .05), Mt @ Matrix.Translation((0, 0, L / 2 + .03))), BOX_FACES, "metal_heavy",
               walkable=False).parent = RB.R

    # a torn scrap of stretch wrap caught over the left fork
    def wrap(u, v):
        x = -fx + FW / 2 + .005 - u * (FW + .03)
        z = fh + .008 + .004 * math.sin(11 * u + 3 * v)
        if u > .8:
            z -= (u - .8) / .2 * (fh - .02)
            x = -fx - FW / 2 - .01 - .01 * math.sin(5 * v)
        return (x, -.1 + .26 * v + .02 * math.sin(6 * u), z)
    sheet_mesh("Wrap_Scrap", FW, .26, wrap, "wrap", 10, 6, .003)
    # the oil stain under the pump
    rng = random.Random(161)
    stain = [((.16 + rng.uniform(-.03, .03)) * math.cos(2 * math.pi * k / 12) + .03,
              py + .02 + (.12 + rng.uniform(-.03, .03)) * math.sin(2 * math.pi * k / 12)) for k in range(12)]
    prism("Oil_Stain", stain, "Z", .0003, .0009, "oil_stain")


# =================================================================== batch 17: extraction fill (beehives, silage, trailer)
def fill_mats():
    yard_mats()
    addmat("wrap_black", "SilageWrapBlack", "plastic", None, (.022, .024, .026), rough=.28)
    addmat("wrap_black_ridge", "SilageWrapBlackRidge", "plastic", None, (.036, .038, .04), rough=.4)
    addmat("wrap_green", "SilageWrapGreen", "plastic", None, (.06, .15, .06), rough=.3)
    addmat("wrap_green_ridge", "SilageWrapGreenRidge", "plastic", None, (.08, .18, .075), rough=.42)
    addmat("silage", "Silage", "soil", None, (.085, .075, .028), rough=.95)
    addmat("hive_blue", "HiveBlue", "wood_thin", "wood_painted_white_worn", (.46, .62, .74), rough=.8)
    addmat("hive_cream", "HiveCream", "wood_thin", "wood_painted_white_worn", (.86, .78, .58), rough=.8)
    addmat("hive_green", "HiveGreen", "wood_thin", "wood_painted_white_worn", (.50, .64, .46), rough=.8)
    addmat("hive_clay", "HiveClay", "wood_thin", "wood_painted_white_worn", (.80, .52, .40), rough=.8)
    addmat("comb", "OldComb", "wood_thin", None, (.40, .28, .10), rough=.7)
    addmat("trailer_red", "TrailerRed", "sheet_metal", "truck_paint_white", (.36, .10, .07), rough=.55)
    addmat("deck_wood", "TrailerDeck", "wood_thick", "wood_decking_weathered", (1, 1, 1), rough=.85)
    addmat("lamp_red", "LampRed", "plastic", None, (.45, .04, .03), rough=.3)
    addmat("moss", "Moss", "concrete", None, (.26, .29, .17), rough=.95)


WRAP = {"black": ("wrap_black", "wrap_black_ridge"), "green": ("wrap_green", "wrap_green_ridge")}


def wrapped_bale(m, R=.62, Wd=1.2, colour="black", seed=0, torn=False, tail=True, lite=False, ground=True):
    """A film-wrapped silage bale. Local frame: axis Z, centre at the origin (stand it on end with m = at((x, y, Wd / 2)),
    or lay it on its side with a 90 deg turn about X). The film rounds the shoulders and bulges the ends a little; the
    overlapping film bands run over both ends through the centre (the star on each end) and across the barrel. torn: a
    rip in the barrel showing the silage, its flap hanging, and two pecked holes. tail: a loose film tail. lite: fewer
    segments and bands (for stacks). ground: nothing dips below Z = 0."""
    film, ridge = WRAP[colour]
    rng = random.Random(seed)
    hw = Wd / 2
    m = m @ Matrix.Diagonal((1 + rng.uniform(.01, .03), 1, 1, 1))  # a little out of round (it sags)
    prof = [(0, -hw - .012), (R * .5, -hw - .006), (R * .8, -hw + .006), (R * .93, -hw + .035), (R * .985, -hw + .09),
            (R, -hw + .18), (R * 1.015, 0), (R, hw - .18), (R * .985, hw - .09), (R * .93, hw - .035), (R * .8, hw - .006),
            (R * .5, hw + .006), (0, hw + .012)]
    segs, nb = (16, 3) if lite else (28, 5)
    if lite:
        prof = [p for k, p in enumerate(prof) if k not in (2, 4, 8, 10)]

    def rad(z):  # the film radius at height z along the axis (the barrel part)
        pts = [p for p in prof if p[0] > R * .9]
        for (r0, z0_), (r1, z1_) in zip(pts, pts[1:]):
            if z0_ <= z <= z1_:
                return r0 + (r1 - r0) * (z - z0_) / (z1_ - z0_)
        return R
    ob = lathe("Bale_Film", prof, film, segs)
    ob.data.transform(m)
    made = [ob]
    out = [(r * 1.006 + .002 if r else 0, z * 1.004) for r, z in prof]
    for k in range(nb):
        phi = math.pi * (k / nb + rng.uniform(-.03, .03))
        a = [(r * math.cos(phi), r * math.sin(phi), z) for r, z in out]
        b = [(r * math.cos(phi + math.pi), r * math.sin(phi + math.pi), z) for r, z in reversed(out[1:-1])]
        made.append(sweep("Film_Band", [tuple(m @ Vector(p)) for p in a + b], .006, ridge, 3, closed=True, caps=False))
    for z in ((0,) if lite else (-hw + .3, 0, hw - .3)):  # the barrel laps
        pts = []
        for j in range(segs):
            zz = z + .04 * math.sin(2 * math.pi * j / segs)
            rr = rad(zz) * 1.004 + .001
            pts.append((rr * math.cos(2 * math.pi * j / segs), rr * math.sin(2 * math.pi * j / segs), zz))
        made.append(sweep("Film_Lap", [tuple(m @ Vector(p)) for p in pts], .005, ridge, 3, closed=True, caps=False))
    if torn:
        # a ragged rip across the barrel (on a bale lying on its side the angle runs up and down), the film peeled down
        # below it and lying on the barrel, two pecked holes above it
        a0, z0 = math.radians(rng.uniform(25, 45)), rng.uniform(-.2, -.05)

        def rip(u, v):
            a = a0 + (v - .5) * .6 * (.55 + .45 * math.sin(math.pi * u) + .08 * math.sin(13 * u))
            z = z0 + (u - .5) * .42 * (.6 + .4 * math.sin(math.pi * v)) + .02 * math.sin(7 * v)
            r = rad(z) + .004
            return tuple(m @ Vector((r * math.cos(a), r * math.sin(a), z)))
        sheet_mesh("Silage_Rip", .3, .4, rip, "silage", 8, 6, .003)

        def flap(u, v):
            a = a0 - .28 - v * .45
            z = z0 + (u - .5) * (.3 - .08 * v) + .02 * math.sin(5 * u + 2 * v)
            r = rad(z) + .007 + .025 * v
            return tuple(m @ Vector((r * math.cos(a), r * math.sin(a), z)))
        sheet_mesh("Film_Flap", .3, .3, flap, film, 5, 5, .002)
        for k in range(2):
            a = a0 + math.radians(40 + 25 * k)
            z = z0 + .3 - .22 * k
            mm = m @ Matrix.Rotation(a, 4, "Z") @ Matrix.Translation((rad(z) + .001, 0, z)) @ Matrix.Rotation(math.radians(90), 4, "Y")
            cyl("Peck_Hole", .016 + .006 * k, .006, (0, 0, 0), "silage", "Z", 8, mtx=mm)
    if tail:
        a = math.radians(rng.uniform(100, 140))

        def tl(u, v):
            z = hw - .25 - .3 * v
            r = rad(z) + .001 + .05 * v * v
            return tuple(m @ Vector((r * math.cos(a + (u - .5) * .25 + .2 * v), r * math.sin(a + (u - .5) * .25 + .2 * v), z)))
        sheet_mesh("Film_Tail", .12, .3, tl, film, 3, 5, .002)
    if ground:
        for o in made:
            for v in o.data.vertices:
                v.co.z = max(v.co.z, 0.0)
    return ob


def build_silage_bale_wrapped():
    """A wrapped silage bale lying on its side (new): black film with its overlapping bands (a star over each end, laps
    round the barrel), sagging a little out of round; a ragged rip shows the dark silage, the torn film peeled down
    below it, two pecked holes above it, silage spilt on the ground."""
    fill_mats()
    R, Wd = .62, 1.2
    m = Matrix.Translation((0, 0, R)) @ Matrix.Rotation(math.radians(90), 4, "X")
    wrapped_bale(m, R, Wd, "black", seed=171, torn=True, tail=False)
    axis_prism_col("Bale", (0, 0, R), R * .99, Wd / 2 + .01, "Y", "soil", 12)
    leaves(10, (.45, -.5, .85, .4), 172, 0, ("silage",))


def build_silage_bale_stack():
    """A block of wrapped silage bales stored on end (new, field cover about 2.4 m high): two rows of three on the
    ground, the back row stacked two high and one more on the front left, black and green film; the sixth top bale has
    fallen and lies torn at the end, an old tyre weighs a top bale, silage spilt in the grass."""
    fill_mats()
    R, Wd = .62, 1.2
    pitch = 2 * R + .02
    cols = [-pitch, 0.0, pitch]
    rows = [-R - .01, R + .01]
    plan = {(0, 0): "black", (1, 0): "green", (2, 0): "black", (0, 1): "black", (1, 1): "black", (2, 1): "green"}
    top = {(0, 1): "green", (1, 1): "black", (2, 1): "black", (0, 0): "black"}
    rng = random.Random(175)
    k = 0
    for (i, j), colour in plan.items():
        x, y = cols[i] + rng.uniform(-.015, .015), rows[j] + rng.uniform(-.015, .015)
        wrapped_bale(at((x, y, Wd / 2), rng.uniform(0, 90)), R, Wd, colour, seed=176 + k, tail=k % 3 == 0, lite=True)
        RB.frustum_col("Bale", x, y, R * .99, 0, R * .99, Wd, "soil", 12)
        k += 1
    zt = Wd * 1.5 + .024
    for (i, j), colour in top.items():
        x, y = cols[i] + rng.uniform(-.02, .02), rows[j] + rng.uniform(-.02, .02)
        wrapped_bale(at((x, y, zt), rng.uniform(0, 90)), R, Wd, colour, seed=186 + k, tail=k % 2 == 0, lite=True, ground=False)
        RB.frustum_col("Bale", x, y, R * .99, zt - Wd / 2 - .012, R * .99, zt + Wd / 2 + .012, "soil", 12)
        k += 1
        if (i, j) == (0, 0):
            tm = at((x + .05, y - .05, zt + Wd / 2 + .006))
            tyre("Old_Tyre", tm, .34, .2, .2, 16)
            RB.frustum_col("Tyre", x + .05, y - .05, .34, zt + Wd / 2, .34, zt + Wd / 2 + .2, "plastic", 12)
    # the fallen sixth top bale, torn, on its side at the right end
    xf = cols[2] + R + .05 + R
    m = Matrix.Translation((xf, .15, R)) @ Matrix.Rotation(math.radians(90), 4, "X")
    wrapped_bale(m, R, Wd, "green", seed=199, torn=True, tail=False, lite=True)
    axis_prism_col("Bale", (xf, .15, R), R * .99, Wd / 2 + .01, "Y", "soil", 12)
    leaves(8, (xf + .3, -.6, xf + .75, .7), 200, 0, ("silage",))
    leaves(4, (-2.0, -1.5, 2.0, -1.3), 201, 0, ("silage", "straw_end"))


def hive(m, supers=("hive_cream",), brood="hive_blue", roof=True, roof_rz=0.0, block=False, seed=0):
    """A wooden bee hive (original design) placed by the 4x4 m, standing at local z = 0, entrance at -Y: a floor with
    a sloped landing board and the entrance slot, the brood box, the `supers` (each a paint colour), a crown board and
    a telescoping roof with a galvanised cap (turned by roof_rz). Each box has hand-hold recesses on its sides. Without
    a roof the frame top bars show, old comb between them. Returns the top z."""
    rng = random.Random(seed)
    W = .46
    hw = W / 2

    def ob(name, size, loc, mat, bevel=.004, mtx=None):
        return obox(name, size, m @ (mtx or Matrix.Identity(4)) @ Matrix.Translation(loc), mat, bevel)
    ob("Hive_Floor", (W + .02, W + .02, .055), (0, 0, .0275), "wood", .004)
    lb = Matrix.Translation((0, -hw - .01, .05)) @ Matrix.Rotation(math.radians(14), 4, "X")
    ob("Landing_Board", (W - .06, .11, .018), (0, -.055, -.009), "wood", .003, lb)
    z = .055
    boxes = [(brood, .25)] + [(s, .165) for s in supers]
    for k, (mat, h) in enumerate(boxes):
        if k == len(boxes) - 1 and not roof:
            # the open top box: four walls round the frames, its floor dark
            t = .02
            for sx in (-1, 1):
                ob("Hive_Wall", (t, W, h - .003), (sx * (hw - t / 2), 0, z + h / 2), mat, .004)
            for sy in (-1, 1):
                ob("Hive_Wall", (W - 2 * t, t, h - .003), (0, sy * (hw - t / 2), z + h / 2), mat, .004)
            ob("Hive_Inside", (W - 2 * t, W - 2 * t, .006), (0, 0, z + .004), "lining", .0)
            for j in range(10):
                x = -hw + t + .012 + j * (W - 2 * t - .024) / 9
                ob("Frame_Bar", (.022, W - .004, .012), (x, 0, z + h - .016), "wood", .002)
                if j % 3 == 1:
                    ob("Old_Comb", (.012, W - .12, .1), (x + .02, 0, z + h - .07), "comb", .003)
        else:
            ob("Hive_Box", (W, W, h - .003), (rng.uniform(-.004, .004), rng.uniform(-.004, .004), z + h / 2), mat, .005)
        for sx in (-1, 1):
            ob("Hand_Hold", (.004, .13, .035), (sx * (hw + .0015), 0, z + h * .62), "lining", .0)
        if k == 0:
            ob("Entrance", (.22, .004, .018), (0, -hw - .0015, z + .012), "lining", .0)
        z += h
    if roof:
        ob("Crown_Board", (W, W, .012), (0, 0, z + .006), "wood", .002)
        z += .012
        rm = Matrix.Translation((0, 0, z)) @ Matrix.Rotation(math.radians(roof_rz), 4, "Z")
        ob("Roof_Rim", (W + .05, W + .05, .085), (0, 0, .0425 - .03), "wood", .004, rm)
        ob("Roof_Cap", (W + .065, W + .065, .012), (0, 0, .0615), "galv", .003, rm)
        for k in range(3):
            ob("Roof_Moss", (rng.uniform(.05, .1), rng.uniform(.04, .08), .002), (rng.uniform(-.18, .18), rng.uniform(-.18, .18), .0686 + .0005 * k),
               "moss", .0, rm)
        z += .0675
        if block:
            ob("Roof_Block", (.215, .1, .065), (rng.uniform(-.05, .05), rng.uniform(-.05, .05), .0325), "block_grey", .004,
               Matrix.Translation((0, 0, z)) @ Matrix.Rotation(math.radians(rng.uniform(-30, 30)), 4, "Z"))
            z += .065
    return z


def hive_stand(m):
    """A small timber stand for one hive: four legs and two bearers, top at local z .38."""
    for sx in (-1, 1):
        for sy in (-1, 1):
            obox("Stand_Leg", (.05, .05, .33), m @ Matrix.Translation((sx * .2, sy * .2, .165)), "post", .004)
        obox("Stand_Bearer", (.07, .52, .05), m @ Matrix.Translation((sx * .2, 0, .355)), "post", .004)
    obox("Stand_Brace", (.42, .03, .03), m @ Matrix.Translation((0, -.2, .12)), "post", .003)


def build_beehive():
    """A single wooden bee hive on its timber stand (new): the floor with a landing board, a blue brood box and two
    supers (cream and green, the faded paint worn to the wood), a crown board and a roof with a galvanised cap, moss on
    the cap, a concrete block weighing it down; leaves round the legs. Entrance at -Y. Decor (no loot)."""
    fill_mats()
    m = Matrix.Identity(4)
    hive_stand(m)
    top = hive(Matrix.Translation((0, 0, .38)), ("hive_cream", "hive_green"), "hive_blue", True, 4, True, seed=301)
    colbox("Stand", (-.26, -.26, 0), (.26, .26, .38), "wood_thick")
    colbox("Hive", (-.26, -.3, .38), (.26, .26, .38 + top), "wood_thick")
    leaves(12, (-.38, -.4, .38, .38), 302)


def build_beehive_row():
    """An apiary row (new): four hives on two timber rails over concrete blocks, each a different height and paint.
    The second hive's roof sits askew, the third lost its roof (the frame tops and old comb show) and the roof lies
    against the rail, the fourth leans a little; leaves under the rails. Entrances at -Y."""
    fill_mats()
    L = 3.4
    for x in (-1.45, 0, 1.45):
        box("Stand_Block", (x - .22, -.2, 0), (x + .22, .2, .215), "block_grey", .006, col="concrete")
    for y in (-.16, .16):
        box("Stand_Rail", (-L / 2, y - .05, .215), (L / 2, y + .05, .315), "sleeper", .006, col="wood_thick")
    spec = [(-1.2, ("hive_cream", "hive_green"), "hive_blue", True, 0, True),
            (-.4, ("hive_clay",), "hive_cream", True, 9, False),
            (.4, (), "hive_green", False, 0, False),
            (1.2, ("hive_cream",), "hive_blue", True, -3, False)]
    for k, (x, sup, brood, roof, rz, blk) in enumerate(spec):
        m = Matrix.Translation((x, 0, .315)) @ Matrix.Rotation(math.radians((-1.5, 2, 0, -2)[k]), 4, "Z")
        top = hive(m, sup, brood, roof, rz, blk, seed=310 + k)
        colbox("Hive", (x - .26, -.3, .315), (x + .26, .26, .315 + top), "wood_thick")
    # the third hive's roof, leaning against the front rail
    rm = at((.45, -.444, .184), 0, 36)
    obox("Roof_Rim", (.51, .51, .085), rm, "wood", .004, "wood_thick")
    obox("Roof_Cap", (.525, .525, .012), rm @ Matrix.Translation((0, 0, .048)), "galv", .003)
    leaves(30, (-1.8, -.6, 1.8, .5), 320)


def farm_wheel(x, y, r, w, flat=0.0, name="Trailer"):
    """A trailer road wheel turning about X (rolling along Y): a lugged tyre with its bottom on Z = 0 (flat: pressed
    flat by that much), a painted rim and a hub with studs."""
    zc = r - flat * .5
    t = cyl(name + "_Tyre", r, w, (x, y, zc), "tyre", "X", 16, .04)
    if flat:
        for v in t.data.vertices:
            v.co.z = max(v.co.z, 0.0)
    for k in range(10):  # tread lugs, alternating across the crown
        a = 2 * math.pi * (k + .5) / 10
        side = .25 if k % 2 else -.25
        m = Matrix.Translation((x + side * w, y, zc)) @ Matrix.Rotation(a, 4, "X") @ Matrix.Translation((0, 0, r - .01))
        if (m @ Vector((0, 0, 0))).z > .03:
            obox("Tyre_Lug", (w * .42, .06, .035), m, "tyre", .0)
    sx = 1 if x > 0 else -1
    cyl(name + "_Rim", r * .58, w + .01, (x, y, zc), "trailer_red", "X", 16, .006)
    cyl(name + "_Hub", r * .2, w + .05, (x, y, zc), "steel", "X", 10, .004)
    for k in range(5):
        a = 2 * math.pi * k / 5
        cyl("Wheel_Stud", .014, .03, (x + sx * (w / 2 + .03), y + r * .13 * math.cos(a), zc + r * .13 * math.sin(a)), "steel", "X", 6)


def build_bale_trailer():
    """A flatbed bale trailer left in the field (new, for the tractor): a 6 m timber deck on a red steel frame and two
    box beams, a ladder headboard, a tandem axle on leaf springs (one tyre flat), an A-frame drawbar on its parking jack
    with the hitch eye (empty VEH_SOCKET_DRAWBAR_EYE at the eye), rear lamps. Loaded with three round bales lying
    across; the fourth slot is empty (that bale fell off), a deck board is missing, a rope hangs loose, rust runs on the
    tail, hay scraps under it. Front (drawbar) at -Y."""
    fill_mats()
    L, W, zd = 6.0, 2.4, 1.05
    y0, y1 = -L / 2, L / 2
    hw = W / 2
    # chassis: two box beams, cross bearers, the perimeter frame
    for sx in (-1, 1):
        box("Main_Beam", (sx * .5 - .06, y0 + .1, .74), (sx * .5 + .06, y1 - .05, .94), "trailer_red", .006)
    for k in range(9):
        y = y0 + .2 + k * (L - .4) / 8
        box("Cross_Bearer", (-hw + .06, y - .04, .94), (hw - .06, y + .04, zd - .05), "trailer_red", .0)
    for sx in (-1, 1):
        box("Side_Frame", (sx * hw - (.06 if sx > 0 else 0), y0, .94), (sx * hw + (0 if sx > 0 else .06), y1, zd), "trailer_red", .005)
    for y in (y0, y1 - .06):
        box("End_Frame", (-hw + .06, y, .94), (hw - .06, y + .06, zd), "trailer_red", .005)
    # deck boards along the length, one missing
    n = 15
    pitch = (W - .12) / n
    for k in range(n):
        if k == 9:
            continue
        x = -hw + .06 + (k + .5) * pitch
        box("Deck_Board", (x - pitch / 2 + .006, y0 + .06, zd - .05), (x + pitch / 2 - .006, y1 - .06, zd), "deck_wood", .0)
    # rope hooks along the side frames
    for sx in (-1, 1):
        for k in range(6):
            y = y0 + .5 + k * (L - 1.0) / 5
            box("Rope_Hook", (sx * (hw + .002) - .01, y - .02, .955), (sx * (hw + .002) + .01, y + .02, .99), "steel", .0)
    # ladder headboard at the front
    hb0, hb1 = y0 + .06, y0 + .12
    for sx in (-1, 1):
        box("Headboard_Post", (sx * (hw - .03) - .04, hb0, zd), (sx * (hw - .03) + .04, hb1, zd + 1.3), "trailer_red", .005)
    for z in (zd + .02, zd + 1.25):
        box("Headboard_Rail", (-hw + .07, hb0, z), (hw - .07, hb1, z + .05), "trailer_red", .004)
    for k in range(7):
        x = -hw + .35 + k * (W - .7) / 6
        tube("Headboard_Bar", (x, (hb0 + hb1) / 2, zd + .07), (x, (hb0 + hb1) / 2, zd + 1.25), .018, "trailer_red", 8)
    # running gear: tandem axle on leaf springs
    R, tw = .42, .3
    for ya in (.55, 1.45):
        tube("Axle", (-.95, ya, R), (.95, ya, R), .045, "graphite", 10)
        for sx in (-1, 1):
            farm_wheel(sx * .85, ya, R, tw, flat=.1 if (sx, ya) == (1, 1.45) else 0.0)
    for sx in (-1, 1):
        box("Leaf_Spring", (sx * .5 - .04, .25, R + .03), (sx * .5 + .04, 1.75, R + .09), "graphite", .006)
        for ya in (.25, 1.0, 1.75):
            box("Spring_Hanger", (sx * .5 - .03, ya - .04, R + .09), (sx * .5 + .03, ya + .04, .74), "graphite", .0)
    # A-frame drawbar, hitch eye and parking jack
    ey, ez = y0 - 1.45, .5
    for sx in (-1, 1):
        tube("Drawbar", (sx * .5, y0 + .15, .84), (sx * .06, ey + .12, ez), .05, "trailer_red", 10)
    box("Drawbar_Head", (-.08, ey + .05, ez - .05), (.08, ey + .22, ez + .05), "trailer_red", .006)
    sweep("Hitch_Eye", [(.06 * math.cos(2 * math.pi * j / 14), ey - .03 + .06 * math.sin(2 * math.pi * j / 14), ez) for j in range(14)],
          .02, "steel", 8, closed=True, caps=False)
    jy = y0 - .7
    jz = .84 + (ez - .84) * ((y0 + .15 - jy) / (y0 + .15 - ey - .12))
    tube("Jack_Tube", (.25, jy, jz + .25), (.25, jy, .08), .04, "graphite", 10)
    box("Jack_Clamp", (.15, jy - .05, jz - .06), (.31, jy + .05, jz + .06), "graphite", .004)
    box("Jack_Foot", (.16, jy - .09, 0), (.34, jy + .09, .02), "steel", .004)
    tube("Jack_Leg", (.25, jy, .02), (.25, jy, .1), .028, "steel", 8)
    sweep("Jack_Crank", [(.25, jy, jz + .25), (.25, jy, jz + .32), (.38, jy, jz + .32), (.38, jy - .1, jz + .32)], .01, "steel", 6)
    C.empty("VEH_SOCKET_DRAWBAR_EYE", (0, ey - .03, ez), RB.R)
    # rear lamps and a rust run on the tail
    for sx in (-1, 1):
        box("Lamp_Housing", (sx * (hw - .2) - .12, y1, .875), (sx * (hw - .2) + .12, y1 + .05, .945), "graphite", .004)
        box("Lamp_Lens", (sx * (hw - .2) - .1, y1 + .05, .885), (sx * (hw - .2) + .02, y1 + .056, .935), "lamp_red", .002)
    for x in (-.7, .3, .95):
        streak(x, zd - .005, .955, .03, y1, "rust", sign=1)
    # the load: three round bales lying across, the rear slot empty
    Rb, Wb = .7, 1.2
    for k, y in enumerate((y0 + .14 + Rb, y0 + .14 + 3 * Rb + .02, y0 + .14 + 5 * Rb + .04)):
        round_bale((.02 * (-1) ** k, y, zd + Rb - .02), 90 + 3 * (-1) ** k, Rb, Wb, ground=False, lite=True)
        axis_prism_col("Bale", (.02 * (-1) ** k, y, zd + Rb - .02), Rb * .97, Wb / 2, "X", "soil")
    # a loose rope off the side, hay scraps under the trailer
    sweep("Loose_Rope", [(hw + .01, -.4, .97), (hw + .06, -.3, .7), (hw + .1, -.15, .3), (hw + .14, .05, .02), (hw + .3, .3, .015)], .012,
          "rope_yellow", 6)
    leaves(30, (-1.4, -2.6, 1.4, 2.6), 330, 0, ("straw", "straw_end"))
    # collision: the deck, the running gear, the headboard, the drawbar wedge, the jack
    colbox("Deck", (-hw, y0, .94), (hw, y1 + .06, zd), "metal_heavy")
    colbox("Beams", (-.56, y0 + .1, .74), (.56, y1 - .05, .94), "metal_heavy", walkable=False)
    colbox("Springs", (-.56, .21, .42), (.56, 1.79, .74), "metal_heavy", walkable=False)
    for ya in (.55, 1.45):
        axis_prism_col("Wheels", (0, ya, R), R * 1.05, 1.0, "X", "metal_heavy")
    colbox("Headboard", (-hw, y0 + .06, zd), (hw, y0 + .12, zd + 1.3), "sheet_metal")
    v = [(-.1, ey - .1, ez - .07), (.1, ey - .1, ez - .07), (.56, y0, .76), (-.56, y0, .76),
         (-.1, ey - .1, ez + .07), (.1, ey - .1, ez + .07), (.56, y0, .92), (-.56, y0, .92)]
    C.col_mesh("Drawbar", v, BOX_FACES, "metal_heavy").parent = RB.R
    colbox("Jack", (.15, jy - .09, 0), (.35, jy + .09, jz), "metal_heavy", walkable=False)

def highway_mats():
    storage_mats()
    addmat("barrier_concrete", "BarrierConcrete", "concrete", "concrete_smooth", (.86, .84, .80), rough=.9)
    addmat("tyre_mark", "TyreMark", "concrete", None, (.12, .12, .12), rough=.8)
    addmat("sign_green", "SignGreen", "sheet_metal", "truck_paint_white", (.10, .26, .20), rough=.45)
    addmat("sign_blue", "SignBlue", "sheet_metal", "truck_paint_white", (.14, .28, .52), rough=.45)
    addmat("sign_white", "SignWhite", "sheet_metal", "truck_paint_white", (.82, .82, .78), rough=.45)
    addmat("sign_red", "SignRed", "sheet_metal", "truck_paint_white", (.62, .12, .10), rough=.45)
    addmat("grating", "Grating", "sheet_metal", "metal_corrugated_site", (.45, .46, .45), rough=.5)


def build_median_barrier():
    """A 4 m concrete median barrier (new): a stepped safety profile with chamfered joint ends, a lifting recess, black
    tyre scuffs along its face, weeds at the foot."""
    highway_mats()
    L = 4.0
    prof = [(-.3, 0), (.3, 0), (.3, .07), (.2, .1), (.08, .33), (.075, .81), (-.075, .81), (-.08, .33), (-.2, .1), (-.3, .07)]
    prism("Barrier", prof, "X", -L / 2 + .02, L / 2 - .02, "barrier_concrete", .006)
    hull = [(-.3, 0), (.3, 0), (.3, .07), (.075, .81), (-.075, .81), (-.3, .07)]
    n = len(hull)
    vs = [(-L / 2, y, z) for y, z in hull] + [(L / 2, y, z) for y, z in hull]
    fs = [tuple(reversed(range(n))), tuple(range(n, 2 * n))] + [(k, (k + 1) % n, n + (k + 1) % n, n + k) for k in range(n)]
    C.col_mesh("Barrier", vs, fs, "concrete").parent = RB.R
    for sy in (-1, 1):
        box("Lift_Recess", (-.15, sy * .078 - .004, .6), (.15, sy * .078 + .004, .66), "void", .0)
    rng = random.Random(131)
    for k in range(5):
        x = rng.uniform(-1.6, 1.6)
        w = rng.uniform(.4, 1.0)
        box("Tyre_Scuff", (x - w / 2, -.3025 - k * .0007, .015), (x + w / 2, -.3005 - k * .0007, .055), "tyre_mark", .0)
    for k in range(6):
        x = -1.8 + k * .7
        for sy in (-1, 1):
            prism("Weed", [(-.06, 0), (.06, 0), (.02, .14), (0, .22), (-.03, .12)], "X", -.004, .004, "grass_tuft").data.transform(
                Matrix.Translation((x + rng.uniform(-.2, .2), sy * .31, 0)))


def build_guardrail():
    """A 4 m steel W-beam guardrail section (new): the corrugated beam on blockout spacers and two C-posts (the next
    section brings the next post), reflectors, a dent where something hit it, rust at the post feet. Tiles every 4 m."""
    highway_mats()
    L = 4.0
    w = [(0, .45), (.04, .5), (.04, .55), (0, .605), (.04, .66), (.04, .71), (0, .76)]
    prof = w + [(y - .004, z) for y, z in reversed(w)]
    ob = prism("W_Beam", [(-.2 - y, z) for y, z in prof], "X", -L / 2, L / 2, "galv", .0)
    for v in ob.data.vertices:
        d = max(0.0, 1 - abs(v.co.x - 1.0) / .7)
        v.co.y += .06 * d * d
    for x in (-L / 2 + .1, 0.1):
        box("Post", (x - .05, -.08, 0), (x + .05, .0, 1.0), "galv", .004, col="metal_heavy")
        box("Post_Flange", (x - .056, -.08, 0), (x - .046, .02, 1.0), "galv", .0)
        box("Blockout", (x - .04, -.2, .48), (x + .04, -.08, .74), "galv", .003)
        box("Reflector", (x - .03, -.244, .78), (x + .03, -.24, .84), "st_ochre", .0)
        box("Reflector_Arm", (x - .01, -.24, .74), (x + .01, -.2, .84), "galv", .0)
        streak(x, .25, .02, .03, -.08, "rust")
    colbox("Beam", (-L / 2, -.25, .45), (L / 2, -.2, .76), "metal_heavy")


def build_sign_gantry():
    """A motorway sign gantry spanning the 34 m deck (new, a landmark): two lattice columns on footings at +-18 m, a
    box truss at 6.5 m, four blank dark-green sign panels with white borders on its front, a service walkway with a
    rail along the back; one panel hangs askew from a broken bracket."""
    highway_mats()
    S, H = 18.0, 6.5
    for x in (-S, S):
        lattice_column(x, 0, H + 1.0, .8)
    edges = []
    for y in (-.5, .5):
        for z in (H, H + 1.0):
            edges.append(((-S, y, z), (S, y, z)))
    n = 36
    for k in range(n + 1):
        x = -S + k * 2 * S / n
        edges += [((x, -.5, H), (x, .5, H)), ((x, -.5, H + 1.0), (x, .5, H + 1.0)), ((x, -.5, H), (x, -.5, H + 1.0)),
                  ((x, .5, H), (x, .5, H + 1.0))]
        if k < n:
            x1 = x + 2 * S / n
            edges += [((x, -.5, H), (x1, -.5, H + 1.0)), ((x, .5, H + 1.0), (x1, .5, H)), ((x, -.5, H), (x1, .5, H))]
    R2.struts("Truss", edges, .035, "lattice", 4)
    colbox("Truss", (-S, -.5, H), (S, .5, H + 1.0), "metal_heavy")
    # walkway at the back
    box("Walkway", (-S + .5, .5, H - .05), (S - .5, 1.3, H), "grating", .0, col="sheet_metal")
    for k in range(int((2 * S - 1) / 2) + 1):
        x = -S + .5 + k * 2.0
        tube("Walk_Post", (x, 1.28, H), (x, 1.28, H + 1.1), .02, "galv", 6)
    tube("Walk_Rail", (-S + .5, 1.28, H + 1.1), (S - .5, 1.28, H + 1.1), .022, "galv", 6)
    tube("Walk_Rail", (-S + .5, 1.28, H + .55), (S - .5, 1.28, H + .55), .018, "galv", 6)
    # sign panels on the front
    for k, x in enumerate((-11.5, -4.0, 4.0, 11.5)):
        w, h = 5.0, 2.6
        m = at((x, -.62, H + .5))
        if k == 3:
            m = Matrix.Translation((x - w / 2, -.62, H + .5 + h / 2)) @ Matrix.Rotation(math.radians(9), 4, "Y") @ Matrix.Translation((w / 2, 0, -h / 2))
        obox("Sign_Panel", (w, .06, h), m, "sign_green", .02)
        for (sx, sz, dx, dz) in ((w - .1, .06, 0, h / 2 - .1), (w - .1, .06, 0, -h / 2 + .1), (.06, h - .2, w / 2 - .1, 0), (.06, h - .2, -w / 2 + .1, 0)):
            obox("Sign_Border", (sx, .01, sz), m @ Matrix.Translation((dx, -.035, dz)), "sign_white", .0)
        for dx in (-w / 3, w / 3):
            if k == 3 and dx > 0:
                continue
            obox("Sign_Bracket", (.12, .12, h + .3), m @ Matrix.Translation((dx, .07, .15)), "lattice", .004)
        C.col_mesh("Sign", RB.box_corners((w, .08, h), m), BOX_FACES, "sheet_metal").parent = RB.R


def road_sign(kind):
    """A blank road sign on a galvanised post: 'round' (blue disc), 'triangle' (white with a red border) or
    'direction' (a dark-green panel with a white border)."""
    H = 2.6
    lean = at((0, 0, 0), 0, 3, 2) if kind == "triangle" else Matrix.Identity(4)
    ob = cyl("Post", .038, H, (0, 0, H / 2), "galv", "Z", 10)
    ob.data.transform(lean)
    c = cyl("Post_Cap", .042, .03, (0, 0, H + .015), "graphite", "Z", 10)
    c.data.transform(lean)
    lathe("Post_Collar", [(0, 0), (.12, 0), (.1, .05), (0, .05)], "concrete", 10)
    zc = H - .45
    if kind == "round":
        for mat, r, y in (("sign_white", .32, -.05), ("sign_blue", .29, -.056)):
            s = cyl("Sign_Disc", r, .006, (0, y, zc), mat, "Y", 28)
            s.data.transform(lean)
    elif kind == "triangle":
        for mat, r, y in (("sign_red", .45, -.05), ("sign_white", .32, -.056)):
            pts = [(r * math.cos(math.radians(90 + 120 * k)), zc + r * math.sin(math.radians(90 + 120 * k))) for k in range(3)]
            p = prism("Sign_Triangle", pts, "Y", y - .003, y + .003, mat)
            p.data.transform(lean)
    else:
        for mat, w, h, y in (("sign_white", 1.2, .7, -.05), ("sign_green", 1.12, .62, -.056)):
            b = box("Sign_Plate", (-w / 2 + .3, y - .003, zc - h / 2), (w / 2 + .3, y + .003, zc + h / 2), mat, .01)
            b.data.transform(lean)
    for dz in (-.15, .15):
        b = box("Clamp", (-.06, -.047, zc + dz - .02), (.06, .04, zc + dz + .02), "steel", .004)
        b.data.transform(lean)
    C.col_mesh("Post", RB.box_corners((.08, .08, H), lean @ Matrix.Translation((0, 0, H / 2))), BOX_FACES, "metal_heavy").parent = RB.R


def build_road_sign_round():
    """A blank round road sign on a post (new): a blue disc with a white rim, clamps, a concrete collar."""
    highway_mats()
    road_sign("round")


def build_road_sign_triangle():
    """A blank warning triangle on a post (new): white with a red border, the post knocked a little off true."""
    highway_mats()
    road_sign("triangle")


def build_road_sign_direction():
    """A blank direction sign on a post (new): a dark-green panel with a white border, offset on its clamps."""
    highway_mats()
    road_sign("direction")


def build_highway_fence():
    """A 4 m motorway boundary fence bay (new): a galvanised post at its -X end on a footing, a top strained wire and
    a top rail, 2 m chain-link mesh and a bottom wire, the mesh torn open at one corner. Tiles along X every 4 m."""
    highway_mats()
    L, H = 4.0, 2.0
    x0 = -L / 2
    cyl("Post", .035, H + .1, (x0, 0, (H + .1) / 2), "galv", "Z", 10)
    cyl("Post_Cap", .04, .03, (x0, 0, H + .115), "graphite", "Z", 10)
    lathe("Post_Footing", [(0, 0), (.14, 0), (.12, .07), (0, .07)], "concrete", 10, centre=(x0, 0))
    tube("Top_Rail", (x0, 0, H - .03), (-x0, 0, H - .03), .02, "galv", 8)
    tube("Bottom_Wire", (x0, 0, .08), (-x0, 0, .08), .005, "galv", 4)
    edges = []
    step = .12
    zb, zt = .08, H - .03
    nh = int((zt - zb) / step) + 1
    for k in range(-nh, int(L / step) + nh + 1):
        for sgn in (1, -1):
            xa = x0 + k * step
            za, zb2 = zb, zt
            xa0, xb0 = xa, xa + sgn * (zt - zb)
            if sgn > 0:
                if xb0 > -x0:
                    zb2 = zb + (-x0 - xa)
                    xb0 = -x0
                if xa0 < x0:
                    za = zb + (x0 - xa)
                    xa0 = x0
            else:
                if xb0 < x0:
                    zb2 = zb + (xa - x0)
                    xb0 = x0
                if xa0 > -x0:
                    za = zb + (xa - (-x0))
                    xa0 = -x0
            inside = all(x0 - 1e-6 <= v <= -x0 + 1e-6 for v in (xa0, xb0))
            if not (inside and zb2 - za > .05):
                continue
            # the torn corner: skip mesh near the bottom right
            mx, mz = (xa0 + xb0) / 2, (za + zb2) / 2
            if mx > 1.2 and mz < .8:
                continue
            edges.append(((xa0, 0, za), (xb0, 0, zb2)))
    R2.struts("Chain_Link", edges, .003, "galv", 3)
    sweep("Torn_Flap", [(1.2, 0, .8), (1.5, -.15, .5), (1.7, -.3, .2), (1.9, -.25, .1)], .004, "galv", 3)
    colbox("Fence", (x0 - .04, -.04, 0), (-x0, .04, H), "sheet_metal")


# ============================================================================================== batch 14: camps and squatters
def emissive(key, name, color, strength, phys="plastic"):
    """A glowing material (exports as glTF emissive)."""
    m = addmat(key, name, phys, None, color, rough=.6)
    p = next(n for n in m.node_tree.nodes if n.type == "BSDF_PRINCIPLED")
    for nm in ("Emission Color", "Emission"):
        if nm in p.inputs:
            p.inputs[nm].default_value = (*color, 1)
            break
    p.inputs["Emission Strength"].default_value = strength
    return m


def light_marker(name, pos, color, intensity, radius, flicker=0.0):
    """An empty the game can turn into a point light later (no light is exported now): LIGHT_<name> with colour,
    intensity (lumen-ish), radius (m) and flicker (0-1)."""
    e = C.empty("LIGHT_" + name, pos, RB.R)
    e["light_color"] = list(color)
    e["light_intensity"] = intensity
    e["light_radius"] = radius
    e["light_flicker"] = flicker
    return e


def camp_mats():
    highway_mats()
    texmat("tent_green", "TentGreen", "fabric", "fabric_ripstop.png", (.26, .34, .22), .7, .5)
    texmat("tent_orange", "TentOrange", "fabric", "fabric_ripstop.png", (.62, .32, .14), .7, .5)
    texmat("tarp_grey", "TarpGrey", "fabric", "fabric_ripstop.png", (.40, .42, .40), .7, .5)
    texmat("bag_olive", "SleepingBagOlive", "fabric", "fabric_soft.png", (.28, .30, .18), .9, .3)
    texmat("bag_red", "SleepingBagRed", "fabric", "fabric_soft.png", (.48, .14, .10), .9, .3)
    texmat("bag_navy", "SleepingBagNavy", "fabric", "fabric_soft.png", (.10, .14, .26), .9, .3)
    texmat("blanket", "BlanketBrown", "fabric", "fabric_soft.png", (.36, .26, .18), .9, .3)
    texmat("sofa_cloth", "SofaCloth", "fabric", "fabric_soft.png", (.30, .28, .22), .9, .3)
    emissive("ember", "Embers", (1.0, .35, .06), 8.0, "metal_heavy")
    emissive("bulb_warm", "BulbWarm", (1.0, .72, .38), 6.0)
    addmat("bulb_dead", "BulbDead", "glass", None, (.25, .24, .22), rough=.3)
    addmat("char", "Char", "wood_thick", None, (.05, .045, .04), rough=.95)
    addmat("ash", "Ash", "soil", None, (.42, .40, .38), rough=.95)
    addmat("gen_red", "GeneratorRed", "sheet_metal", "truck_paint_white", (.55, .14, .08), rough=.5)
    addmat("rag_cream", "RagCream", "fabric", None, (.62, .58, .48), rough=.9)
    addmat("cinder", "CinderBlock", "concrete", "concrete_smooth", (.62, .62, .60), rough=.95)
    addmat("car_silver", "CarSilver", "sheet_metal", "truck_paint_white", (.55, .56, .56), rough=.35)
    addmat("car_teal", "CarTeal", "sheet_metal", "truck_paint_white", (.20, .38, .40), rough=.35)
    addmat("car_clay", "CarClay", "sheet_metal", "truck_paint_white", (.50, .24, .16), rough=.35)
    addmat("car_glass", "CarGlass", "glass", None, (.20, .24, .25), rough=.1, alpha=.5)
    addmat("trim_black", "TrimBlack", "plastic", None, (.04, .04, .045), rough=.5)


def peg_rope(a, b):
    sweep("Guy_Rope", [a, b], .004, "rope", 4)
    box("Peg", (b[0] - .01, b[1] - .01, 0), (b[0] + .01, b[1] + .01, .06), "steel", .0)


def tent_shell(L, W, H, mat, seed, squash=1.0, rough=.02):
    ob = blob("Tent", (0, 0, 0), (L, W, 2 * H * squash), mat, seed, floor=0.0, rough=rough, sub=3)
    return ob


def build_tent_dome():
    """A pitched dome tent (new): a faded green flysheet over two crossing poles, a zipped door on the front with its
    flap rolled up, a vestibule peg-out, guy ropes to pegs, a muddy groundsheet edge, leaves on the roof."""
    camp_mats()
    L, W, H = 2.1, 1.5, 1.1
    tent_shell(L, W, H, "tent_green", 141)
    for sgn in (1, -1):
        pts = []
        for k in range(13):
            t = -1 + 2 * k / 12
            x, y = t * L / 2 * .98 * .7071 * 1.41, sgn * t * W / 2 * .98
            q = 1 - (x / (L / 2)) ** 2 - (y / (W / 2)) ** 2
            pts.append((x * .98, y * .98, H * math.sqrt(max(q, 0)) + .02))
        sweep("Pole", pts, .009, "graphite", 5)
    # door: a zip arc and the rolled flap on the -Y side
    door = []
    for k in range(9):
        a = math.pi * k / 8
        x, z = .45 * math.cos(a), .1 + .75 * math.sin(a)
        q = 1 - (x / (L / 2)) ** 2 - (z / H) ** 2
        y = -W / 2 * math.sqrt(max(q, 0)) - .006
        door.append((x, y, z))
    sweep("Door_Zip", door, .008, "trim_black", 4)
    q = 1 - (.85 / H) ** 2
    cyl("Door_Roll", .045, .7, (0, -W / 2 * math.sqrt(max(q, 0)) - .03, .85), "tent_green", "X", 10)
    box("Groundsheet", (-L / 2 - .05, -W / 2 - .05, 0), (L / 2 + .05, W / 2 + .05, .004), "trim_black", .0)
    for (x, y), (px, py) in (((-L / 2 * .7, -W / 2 * .7), (-1.5, -1.1)), ((L / 2 * .7, -W / 2 * .7), (1.5, -1.1)),
                             ((L / 2 * .7, W / 2 * .7), (1.5, 1.1)), ((-L / 2 * .7, W / 2 * .7), (-1.5, 1.1))):
        z = H * math.sqrt(max(1 - .49 - .49, 0)) + .02
        peg_rope((x, y, z), (px, py, .02))
    RB.frustum_col("Tent", 0, 0, .95, 0, .35, H, "fabric", 8)


def build_tent_dome_collapsed():
    """A collapsed dome tent (new): the flysheet slumped and creased over its contents, one pole snapped and sticking
    up through the fabric, guy ropes slack, a sleeping bag pulled half out of the door."""
    camp_mats()
    L, W, H = 2.2, 1.6, .5
    tent_shell(L, W, H, "tent_orange", 142, rough=.09)
    sweep("Pole_Snapped", [(-.9, -.5, .05), (-.4, -.2, .4), (.1, .05, .55), (.3, .1, .9)], .009, "graphite", 5)
    sweep("Pole", [(-.9, .6, .05), (0, .1, .48), (.9, -.6, .05)], .009, "graphite", 5)
    blob("Bag_Out", (.1, -.95, .06), (.8, .55, .14), "bag_red", 143, rough=.08)
    for (px, py) in ((-1.5, -1.2), (1.5, 1.2)):
        sweep("Slack_Rope", [(px * .55, py * .5, .12), (px * .8, py * .9, .02), (px, py, .02)], .004, "rope", 4)
        box("Peg", (px - .01, py - .01, 0), (px + .01, py + .01, .06), "steel", .0)
    RB.frustum_col("Tent", 0, 0, 1.0, 0, .5, H, "fabric", 8)


def sheet_mesh(name, w, d, f, mat, nx=10, ny=8, thick=.006):
    """A cloth sheet from a w x d grid with each vertex placed by f(u, v) -> (x, y, z) (u, v in 0..1), solidified."""
    import bmesh
    bm = bmesh.new()
    verts = [[bm.verts.new(f(i / nx, j / ny)) for j in range(ny + 1)] for i in range(nx + 1)]
    for i in range(nx):
        for j in range(ny):
            bm.faces.new((verts[i][j], verts[i + 1][j], verts[i + 1][j + 1], verts[i][j + 1]))
    me = bpy.data.meshes.new(name)
    bm.to_mesh(me)
    bm.free()
    ob = bpy.data.objects.new(name, me)
    bpy.context.scene.collection.objects.link(ob)
    me.materials.append(BL.M[mat])
    ob.parent = RB.R
    C.uv(ob, .5)
    sol = ob.modifiers.new("Thickness", "SOLIDIFY")
    sol.thickness = thick
    C.apply(ob)
    C.bc.shade_smooth(ob, 40)
    return ob


def build_tarp_lean_to():
    """A tarp lean-to (new): a blue tarp tied high to a wall behind (its back edge on Y = 0 at 1.8 m), sloping
    forward onto two poles at 1.2 m and guyed to pegs, sagging between its ties; under it a pallet floor, a crate
    and a sleeping bag. Set its back against a wall."""
    camp_mats()
    W, D = 3.0, 2.0

    def f(u, v):
        x = -W / 2 + u * W
        y = -v * D
        z = 1.8 - .6 * v - .12 * math.sin(math.pi * u) * math.sin(math.pi * v) + .03 * math.sin(7 * u)
        return (x, y, z)
    sheet_mesh("Tarp", W, D, f, "tarp", 12, 8)
    for x in (-W / 2 + .1, W / 2 - .1):
        tube("Pole", (x, -D + .05, 0), (x, -D + .05, 1.22), .022, "rawwood", 6)
        peg_rope((x, -D + .05, 1.2), (x * 1.15, -D - .8, .02))
        colbox("Pole", (x - .03, -D + .02, 0), (x + .03, -D + .08, 1.2), "wood_thin")
    for x in (-1.2, 0, 1.2):
        box("Wall_Tie", (x - .03, -.02, 1.76), (x + .03, .0, 1.84), "steel", .0)
    euro_pallet(-.6, -.8, 90)
    RB.carton("Crate", (.4, -.6, 0), (.9, -.2, .4), 8)
    blob("Sleeping_Bag", (-.6, -.85, .19), (1.8, .7, .12), "bag_olive", 144, rough=.06)
    C.col_mesh("Tarp", [(-W / 2, 0, 1.8), (W / 2, 0, 1.8), (W / 2, -D, 1.2), (-W / 2, -D, 1.2),
                        (-W / 2, 0, 1.85), (W / 2, 0, 1.85), (W / 2, -D, 1.25), (-W / 2, -D, 1.25)], BOX_FACES, "fabric").parent = RB.R


def build_cardboard_shelter():
    """A cardboard shelter (new): flattened boxes leaning into an A-frame over a cardboard floor, taped seams, a grey
    plastic sheet weighed down over the top with bricks, a sleeping mat and a bag inside, one end closed."""
    camp_mats()
    L, H, half = 2.0, .85, .55
    for sy in (-1, 1):
        for k in range(3):
            x = -L / 2 + .35 + k * .65
            m = Matrix.Translation((x, sy * half / 2, H / 2)) @ Matrix.Rotation(math.radians(sy * 33), 4, "X")
            obox("Board", (.68, .01, math.hypot(half / 2 * 2, H) * .98), m, "cardboard", .002)
            obox("Tape", (.06, .012, math.hypot(half, H) * .9), m @ Matrix.Translation((.33, sy * .002, 0)), "tape", .0)
    box("Floor_Board", (-L / 2, -half - .05, 0), (L / 2, half + .05, .01), "cardboard", .002)
    prism("End_Board", [(-half, 0), (half, 0), (0, H)], "X", L / 2 - .01, L / 2, "cardboard")

    def f(u, v):
        x = -L / 2 - .1 + u * (L + .2)
        y = -half - .2 + v * (2 * half + .4)
        z = H + .04 - abs(y) * (H / half) * .95 + .02 * math.sin(9 * u)
        return (x, y, max(z, .02))
    sheet_mesh("Plastic_Sheet", L, 2 * half, f, "tarp_grey", 10, 8, .004)
    for x, y in ((-.8, -.62), (.6, -.65), (.1, .63)):
        box("Brick", (x - .11, y - .05, .0), (x + .11, y + .05, .065), "cinder", .006)
    blob("Mat", (-.1, 0, .03), (1.7, .55, .04), "bag_navy", 145, rough=.03)
    blob("Bag", (.2, .05, .08), (.9, .45, .1), "bag_olive", 146, rough=.06)
    C.col_mesh("Shelter", [(-L / 2, -half, 0), (L / 2, -half, 0), (L / 2, half, 0), (-L / 2, half, 0),
                           (-L / 2, -.05, H), (L / 2, -.05, H), (L / 2, .05, H), (-L / 2, .05, H)], BOX_FACES, "wood_thin").parent = RB.R


def build_sleeping_bag_pile():
    """Sleeping bags dumped in a corner (new): a red bag spread crumpled, an olive one half on top, a navy one still
    rolled in its straps, a pillow."""
    camp_mats()
    blob("Bag_Flat", (0, 0, .07), (2.0, .85, .14), "bag_red", 147, rough=.07)
    blob("Bag_Half", (.3, .25, .17), (1.6, .75, .14), "bag_olive", 148, rough=.08)
    cyl("Bag_Rolled", .2, .55, (-.6, .75, .2), "bag_navy", "X", 14, .05)
    for x in (-.75, -.45):
        cyl("Strap", .205, .03, (x, .75, .2), "trim_black", "X", 14)
    blob("Pillow", (.8, -.1, .2), (.5, .35, .14), "rag_cream", 149, rough=.05)
    colbox("Bags", (-1.0, -.45, 0), (1.0, .95, .3), "fabric")


def build_mattress_dirty():
    """A dirty floor mattress (new; the core's `mattress` is the clean bed one): a thin stained mattress on flattened
    cardboard, a crumpled blanket and a grey pillow, a candle stub and a bottle beside it."""
    camp_mats()
    box("Cardboard", (-1.05, -.55, 0), (1.05, .55, .008), "cardboard", .002)
    box("Mattress", (-.95, -.45, .008), (.95, .45, .18), "mattress", .05, col="fabric")
    rng = random.Random(150)
    for k in range(4):
        x, y = rng.uniform(-.6, .6), rng.uniform(-.25, .25)
        prism("Stain", [(x + .2 * math.cos(a) * rng.uniform(.6, 1.2), y + .15 * math.sin(a) * rng.uniform(.6, 1.2))
                        for a in [2 * math.pi * j / 7 for j in range(7)]], "Z", .18 + k * .0009, .1815 + k * .0009, "mattress_stain")
    blob("Blanket", (.25, .05, .24), (1.2, .85, .14), "blanket", 151, rough=.09)
    blob("Pillow", (-.7, 0, .23), (.45, .32, .12), "tarp_grey", 152, rough=.05)
    lathe("Candle", [(0, 0), (.02, 0), (.02, .06), (0, .065)], "rag_cream", 8, centre=(-1.0, .5)).data.transform(Matrix.Translation((0, 0, .008)))
    lathe("Bottle", [(0, 0), (.035, 0), (.035, .2), (.012, .26), (.012, .3), (0, .3)], "shard_green", 10, centre=(1.15, .4))


def build_fire_barrel():
    """A fire barrel (new): an open drum on two cinder blocks, rows of punched draught holes, a grate across the top,
    glowing embers and charred wood inside (emissive), soot up the side; LIGHT_Fire marks where a warm flickering light
    can go in game."""
    camp_mats()
    for x in (-.15, .15):
        box("Block", (x - .1, -.2, 0), (x + .1, .2, .2), "cinder", .006, col="concrete")
    r, H, z0 = .29, .86, .2
    prof = [(0, z0), (r, z0), (r + .012, z0 + .012), (r, z0 + .03), (r, z0 + .3), (r + .012, z0 + .32), (r, z0 + .34), (r, z0 + .58),
            (r + .012, z0 + .6), (r, z0 + .62), (r, z0 + H - .02), (r + .01, z0 + H), (r - .014, z0 + H), (r - .014, z0 + .03), (0, z0 + .03)]
    lathe("Barrel", prof, "drum_rust", 24)
    for row, z in enumerate((z0 + .12, z0 + .75)):
        for k in range(10):
            a = 2 * math.pi * (k + .5 * row) / 10
            c = cyl("Draught_Hole", .03, .01, (0, 0, 0), "char", "X", 8)
            c.data.transform(Matrix.Translation(((r + .002) * math.cos(a), (r + .002) * math.sin(a), z)) @ Matrix.Rotation(a, 4, "Z"))
    cyl("Embers", r - .02, .02, (0, 0, z0 + H - .2), "ember", "Z", 20)
    rng = random.Random(153)
    for k in range(5):
        obox("Char_Log", (.4, .07, .07), at((rng.uniform(-.08, .08), rng.uniform(-.08, .08), z0 + H - .16), rng.uniform(0, 180), 0,
                                             rng.uniform(-15, 15)), "char", .02)
    for k in range(5):
        x = -.24 + k * .12
        tube("Grate_Bar", (x, -math.sqrt(r * r - x * x), z0 + H + .01), (x, math.sqrt(r * r - x * x), z0 + H + .01), .008, "graphite", 5)
    streak(.0, z0 + H, z0 + .45, .035, -r + .002, "char")
    light_marker("Fire", (0, 0, z0 + H + .25), (1.0, .55, .25), 800, 6, .6)
    RB.ngon_prism_col("Barrel", 0, 0, r + .01, z0, z0 + H, "sheet_metal", 10)


def build_camp_stove():
    """A two-burner camping stove on an upturned crate (new): grates over the burners, a gas canister on its hose, a
    dented kettle on one burner, a tin mug."""
    camp_mats()
    RB.carton("Crate", (-.3, -.22, 0), (.3, .22, .42), 0, tape=False)
    z = .42
    box("Stove", (-.28, -.16, z), (.28, .16, z + .08), "graphite", .01)
    box("Windshield", (-.28, .14, z + .08), (.28, .16, z + .18), "graphite", .004)
    for x in (-.13, .13):
        cyl("Burner", .05, .01, (x, -.02, z + .085), "steel", "Z", 12)
        for a in (0, 60, 120):
            obox("Grate", (.16, .01, .01), at((x, -.02, z + .1), a), "steel", .0)
    lathe("Canister", [(0, 0), (.06, 0), (.06, .18), (.03, .22), (.015, .24), (0, .24)], "jerry_red", 12, centre=(.45, .05))
    sweep("Hose", [(.28, 0, z + .03), (.38, .05, .3), (.43, .05, .24)], .008, "trim_black", 5)
    lathe("Kettle", [(0, 0), (.09, 0), (.1, .05), (.08, .14), (.03, .16), (0, .165)], "steel", 14, centre=(.13, -.02)).data.transform(
        Matrix.Translation((0, 0, z + .11)))
    sweep("Kettle_Handle", [(.07, -.02, z + .27), (.13, -.02, z + .33), (.19, -.02, z + .27)], .008, "steel", 5)
    lathe("Mug", [(0, 0), (.04, 0), (.04, .09), (.035, .09), (.035, .005), (0, .005)], "bone", 10, centre=(-.13, -.02)).data.transform(
        Matrix.Translation((0, 0, z + .1)))


def build_cooking_pot_rack():
    """A fire pit with a cooking tripod (new): a ring of stones round ash and charred logs with a few glowing embers,
    three poles lashed at the top, a chain and a blackened pot hanging over the fire; LIGHT_Fire for a low warm light."""
    camp_mats()
    rng = random.Random(154)
    for k in range(11):
        a = 2 * math.pi * k / 11
        blob("Stone", (.5 * math.cos(a), .5 * math.sin(a), .07), (rng.uniform(.18, .26), rng.uniform(.15, .22), .16), "cinder", 160 + k,
             floor=0.0, rough=.15, sub=1)
    lathe("Ash", [(0, 0), (.42, 0), (.3, .03), (0, .04)], "ash", 14)
    for k in range(4):
        obox("Char_Log", (.5, .07, .07), at((rng.uniform(-.1, .1), rng.uniform(-.1, .1), .06), rng.uniform(0, 180), 0, rng.uniform(-10, 10)),
             "char", .02)
    for k in range(3):
        obox("Ember", (.06, .05, .02), at((rng.uniform(-.15, .15), rng.uniform(-.15, .15), .045), rng.uniform(0, 180)), "ember", .005)
    top = Vector((0, 0, 1.45))
    for k in range(3):
        a = 2 * math.pi * k / 3 + .3
        tube("Tripod_Pole", (.75 * math.cos(a), .75 * math.sin(a), 0), tuple(top + Vector((.08 * math.cos(a), .08 * math.sin(a), .12))), .025,
             "rawwood", 6)
    lathe("Lashing", [(0, 1.4), (.11, 1.42), (.11, 1.52), (0, 1.54)], "rope", 10)
    sweep("Chain", [(0, 0, 1.42), (0, 0, .75)], .007, "steel", 4)
    lathe("Pot", [(0, 0), (.13, 0), (.15, .04), (.15, .18), (.16, .2), (.14, .2), (.14, .02), (0, .02)], "char", 14).data.transform(
        Matrix.Translation((0, 0, .52)))
    sweep("Pot_Bail", [(-.15, 0, .7), (0, 0, .76), (.15, 0, .7)], .006, "steel", 4)
    light_marker("Fire", (0, 0, .3), (1.0, .5, .2), 300, 4, .7)
    RB.ngon_prism_col("Pit", 0, 0, .62, 0, .18, "concrete", 10)


def trolley(m):
    """A shopping trolley at m: a wire basket (struts), a folding child-seat flap, the handle, a base frame with a
    lower tray and four castors."""
    def P(x, y, z):
        return tuple(m @ Vector((x, y, z)))
    edges = []
    # basket: tapered from the back (y .4) to the front (y -.45)
    zb, zt = .45, .95
    for k in range(9):
        y = -.45 + k * .1
        f = (y + .45) / .85
        hw = .22 + .06 * f
        edges += [(P(-hw, y, zb), P(-hw, y, zt)), (P(hw, y, zb), P(hw, y, zt)), (P(-hw, y, zb), P(hw, y, zb))]
    for z in (zb, .7, zt):
        edges += [(P(-.22, -.45, z), P(-.28, .4, z)), (P(.22, -.45, z), P(.28, .4, z))]
    for k in range(1, 6):
        x = -.22 + k * .44 / 6
        edges.append((P(x, -.45, zb), P(x, -.45, zt)))
    edges += [(P(-.22, -.45, zt), P(.22, -.45, zt)), (P(-.28, .4, zt), P(.28, .4, zt))]
    R2.struts("Basket", edges, .005, "galv", 3)
    edges = []
    for x in (-.25, .25):
        edges += [(P(x, -.55, .12), P(x * 1.12, .4, .12)), (P(x * 1.12, .4, .12), P(x * 1.12, .46, 1.0)), (P(x * .88, -.45, .12), P(x * .88, -.45, zb))]
    edges += [(P(-.28, .46, 1.0), P(.28, .46, 1.0)), (P(-.22, -.45, .2), P(.22, -.45, .2)), (P(-.28, .405, .2), P(.28, .405, .2))]
    for k in range(5):
        x = -.2 + k * .1
        edges.append((P(x, -.45, .2), P(x, .405, .2)))
    R2.struts("Frame", edges, .011, "galv", 5)
    obox("Handle_Grip", (.6, .045, .045), m @ Matrix.Translation((0, .46, 1.0)), "jerry_red", .01)
    obox("Seat_Flap", (.5, .02, .28), m @ Matrix.Translation((0, .39, .81)), "galv", .004)
    obox("Basket_Floor", (.5, .86, .008), m @ Matrix.Translation((0, -.03, zb)), "galv", .0)
    for x, y in ((-.24, -.5), (.24, -.5), (-.28, .4), (.28, .4)):
        c = cyl("Castor", .055, .03, (0, 0, 0), "tyre", "X", 10)
        c.data.transform(m @ Matrix.Translation((x, y, .055)))
        obox("Castor_Fork", (.04, .04, .07), m @ Matrix.Translation((x, y, .09)), "galv", .003)


def build_shopping_trolley():
    """A shopping trolley left standing (new): wire basket, red handle grip, child-seat flap, castors, a bag and a
    bottle left in it."""
    camp_mats()
    trolley(Matrix.Identity(4))
    bin_bag((0, -.05, .6), (.36, .3, .3), "bag_black", 155)
    C.col_mesh("Trolley", RB.box_corners((.6, 1.05, 1.0), Matrix.Translation((0, -.04, .5))), BOX_FACES, "sheet_metal").parent = RB.R


def build_shopping_trolley_tipped():
    """A shopping trolley tipped on its side (new), its load of cans and a bag spilled out across the ground."""
    camp_mats()
    m = Matrix.Translation((0, 0, .3)) @ Matrix.Rotation(math.radians(90), 4, "Y")
    trolley(m)
    rng = random.Random(156)
    for k in range(6):
        cyl("Can", .033, .12, (0, 0, 0), rng.choice(("st_clay", "led_teal", "bone")), "X", 8).data.transform(
            at((rng.uniform(.3, 1.1), rng.uniform(-.5, .5), .033), rng.uniform(0, 180)))
    bin_bag((.85, .3, .14), (.42, .36, .26), "bag_grey", 157)
    C.col_mesh("Trolley", RB.box_corners((.6, 1.05, 1.0), m @ Matrix.Translation((0, -.04, .5))), BOX_FACES, "sheet_metal").parent = RB.R


def build_crate_table():
    """A table of crates (new): two crates under an old door for a top, bottles, cans, a candle stub and playing cards
    on it, three stools of upturned buckets and a small crate round it."""
    camp_mats()
    for x in (-.55, .55):
        RB.carton("Crate", (x - .25, -.3, 0), (x + .25, .3, .66), 4 * x, tape=False)
    box("Door_Top", (-1.0, -.42, .66), (1.0, .42, .7), "darkwood", .006, col="wood_thick")
    box("Door_Panel_Line", (-.95, -.002 - .3, .7), (.95, .3, .702), "wood", .0)
    rng = random.Random(158)
    for k in range(4):
        x, y = rng.uniform(-.8, .8), rng.uniform(-.3, .3)
        lathe("Bottle", [(0, 0), (.035, 0), (.035, .2), (.012, .26), (.012, .3), (0, .3)], rng.choice(("shard_green", "st_clay", "bone")), 10,
              centre=(x, y)).data.transform(Matrix.Translation((0, 0, .702)))
    lathe("Candle", [(0, 0), (.02, 0), (.02, .05), (0, .055)], "rag_cream", 8, centre=(.1, .05)).data.transform(Matrix.Translation((0, 0, .702)))
    for k in range(6):
        obox("Card", (.06, .09, .002), at((-.3 + rng.uniform(-.15, .15), rng.uniform(-.15, .15), .7015 + k * .0004), rng.uniform(0, 180)), "bone", .0)
    for x, y, kind in ((-.6, -.85, "bucket"), (.7, -.8, "bucket"), (0, .9, "crate")):
        if kind == "bucket":
            lathe("Bucket_Stool", [(0, .4), (.15, .4), (.13, 0), (.12, 0), (.14, .38), (0, .38)], "st_slate", 14, centre=(x, y))
            RB.ngon_prism_col("Stool", x, y, .15, 0, .4, "plastic", 8)
        else:
            RB.carton("Stool_Crate", (x - .2, y - .15, 0), (x + .2, y + .15, .35), 10, tape=False)


def build_camp_sofa_wrecked():
    """A wrecked sofa dragged into a camp (new): sagging torn cushions with springs showing, a broken arm, a blanket
    thrown over the back, set on pallets to keep it off the wet."""
    camp_mats()
    euro_pallet(-.6, 0, 90, 1.2, .8)
    euro_pallet(.6, 0, 90, 1.2, .8)
    z = .144
    box("Sofa_Base", (-1.0, -.4, z), (1.0, .4, z + .3), "sofa_cloth", .04, col="fabric")
    box("Sofa_Back", (-1.0, .2, z + .3), (1.0, .45, z + .85), "sofa_cloth", .05, col="fabric")
    box("Arm", (-1.1, -.4, z), (-.9, .4, z + .6), "sofa_cloth", .05, col="fabric")
    obox("Arm_Broken", (.2, .8, .4), at((1.0, 0, z + .25), 0, 0, -18), "sofa_cloth", .05)
    blob("Cushion", (-.5, -.08, z + .36), (.95, .62, .16), "sofa_cloth", 159, rough=.06)
    blob("Cushion_Torn", (.45, -.08, z + .33), (.9, .6, .12), "sofa_cloth", 160, rough=.1)
    for k in range(4):
        x = .25 + k * .12
        sweep("Spring", [(x + .03 * math.cos(2 * math.pi * j / 6), -.1 + .03 * math.sin(2 * math.pi * j / 6), z + .33 + j * .015)
                         for j in range(10)], .004, "steel", 3)
    blob("Blanket", (-.2, .32, z + .78), (1.6, .45, .2), "blanket", 161, rough=.08)


def build_laundry_line_camp():
    """A camp washing line (new): a sagging rope between two poles in stone-heaped feet, rags, a shirt and a towel
    pegged on it, one item fallen in the dirt."""
    camp_mats()
    L, H = 4.0, 1.8
    for sx in (-1, 1):
        tube("Pole", (sx * L / 2, 0, 0), (sx * L / 2, 0, H + .1), .03, "rawwood", 6)
        for k in range(4):
            a = 2 * math.pi * k / 4
            blob("Foot_Stone", (sx * L / 2 + .14 * math.cos(a), .14 * math.sin(a), .06), (.16, .14, .14), "cinder", 170 + k + int(sx * 10), floor=0, rough=.15, sub=1)
        colbox("Pole", (sx * L / 2 - .04, -.04, 0), (sx * L / 2 + .04, .04, H + .1), "wood_thin")
    pts = [(-L / 2 + k * L / 12, 0, H - .25 * math.sin(math.pi * k / 12)) for k in range(13)]
    sweep("Line", pts, .006, "rope", 4)

    def sag(x):
        return H - .25 * math.sin(math.pi * (x + L / 2) / L)
    items = ((-1.3, .5, .55, "rag_cream"), (-.5, .6, .7, "bag_navy"), (.4, .4, .45, "cloth_red"), (1.2, .8, .5, "tarp_grey"))
    for x, w, h, mat in items:
        z = sag(x)
        obox("Hanging", (w, .015, h), at((x, 0, z - h / 2 + .01), 0, 0, (x * 2) % 5 - 2.5), mat, .004)
        for dx in (-w / 2 + .05, w / 2 - .05):
            obox("Peg", (.015, .025, .06), at((x + dx, 0, sag(x + dx) - .01)), "rawwood", .0)
    blob("Fallen_Rag", (.9, -.5, .02), (.5, .4, .05), "rag_cream", 175, rough=.12)


def build_generator_camp():
    """A small portable generator (new): a red tank on a black engine in a tube frame, a pull cord, a soot-black
    exhaust, an extension cable snaking off to a multi-plug, a jerry can beside it, an oil stain."""
    camp_mats()
    edges = []
    for x in (-.3, .3):
        edges += [((x, -.22, 0), (x, .22, 0)), ((x, -.22, 0), (x, -.22, .48)), ((x, .22, 0), (x, .22, .48)), ((x, -.22, .48), (x, .22, .48))]
    edges += [((-.3, -.22, .48), (.3, -.22, .48)), ((-.3, .22, .48), (.3, .22, .48))]
    R2.struts("Frame", edges, .016, "graphite", 6)
    box("Skid_Plate", (-.3, -.2, 0), (.3, .2, .03), "graphite", .004)
    box("Engine", (-.18, -.15, .03), (.12, .15, .3), "trim_black", .02)
    cyl("Engine_Cover", .12, .08, (-.05, 0, .3), "graphite", "X", 12)
    box("Tank", (-.22, -.18, .32), (.22, .18, .46), "gen_red", .04)
    cyl("Tank_Cap", .035, .03, (.1, 0, .475), "trim_black", "Z", 10)
    box("Panel", (.1, -.16, .03), (.28, .16, .28), "gen_red", .01)
    for z in (.12, .2):
        cyl("Socket", .025, .01, (.285, -.06, z), "trim_black", "X", 8)
    cyl("Muffler", .05, .2, (-.22, .1, .2), "char", "X", 10)
    sweep("Pull_Cord", [(-.16, -.13, .22), (-.24, -.2, .25)], .005, "trim_black", 3)
    sweep("Extension", [(.29, -.06, .12), (.5, -.2, .02), (1.0, -.4, .02), (1.5, -.2, .02)], .01, "st_ochre", 5)
    box("Multi_Plug", (1.5, -.25, 0), (1.75, -.15, .05), "bone", .01)
    jerry_can(at((-.6, .2, 0), 70), "jerry_red")
    prism("Oil_Stain", [(-.3, -.35), (.2, -.4), (.4, -.25), (0, -.2)], "Z", 0, .0015, "oil_stain")
    streak(-.2, .46, .22, .04, -.181, "char")
    colbox("Generator", (-.32, -.24, 0), (.3, .24, .5), "sheet_metal")


def build_string_lights():
    """String lights (new): a black cable slung 6 m between two poles with a sag, warm bulbs every half metre
    (emissive, two dead, one hanging loose), LIGHT_ markers along it for soft lights later."""
    camp_mats()
    L, H = 6.0, 2.6
    for sx in (-1, 1):
        tube("Pole", (sx * L / 2, 0, 0), (sx * L / 2, 0, H + .1), .035, "rawwood", 6)
        box("Pole_Foot", (sx * L / 2 - .15, -.15, 0), (sx * L / 2 + .15, .15, .2), "cinder", .006)
        colbox("Pole", (sx * L / 2 - .05, -.05, 0), (sx * L / 2 + .05, .05, H + .1), "wood_thin")

    def sag(x):
        return H - .45 * math.sin(math.pi * (x + L / 2) / L)
    sweep("Cable", [(-L / 2 + k * L / 24, 0, sag(-L / 2 + k * L / 24)) for k in range(25)], .006, "trim_black", 4)
    for k in range(11):
        x = -L / 2 + .5 + k * .5
        z = sag(x)
        dead = k in (3, 8)
        loose = k == 6
        drop = .3 if loose else .06
        sweep("Lead", [(x, 0, z), (x, 0, z - drop)], .003, "trim_black", 3)
        lathe("Bulb", [(0, -.07), (.02, -.065), (.03, -.04), (.02, -.01), (.012, 0), (0, 0)], "bulb_dead" if dead else "bulb_warm", 8,
              centre=(x, 0)).data.transform(Matrix.Translation((0, 0, z - drop)))
        if not dead and k % 3 == 1:
            light_marker("String_%d" % k, (x, 0, z - drop - .05), (1.0, .7, .4), 60, 3, .1)


# ---------------------------------------------------------------------------------------------- barricades
def car_door(m, mat="car_silver", glass=True, broken=False):
    """A car door at m (hinge edge at local x 0, door extends +X, outer skin facing -Y, sill at z 0): a pressed panel
    with a crease, a window frame with its glass (or broken out), a handle, a mirror stub."""
    def O(name, size, loc, mt, bevel=.01, rot=None):
        mm = m @ Matrix.Translation(loc)
        if rot:
            mm = mm @ rot
        return obox(name, size, mm, mt, bevel)
    O("Door_Skin", (1.0, .07, .55), (.5, 0, .28), mat, .03)
    O("Door_Crease", (.92, .012, .025), (.5, -.04, .4), mat, .006)
    O("Door_Inner", (.96, .03, .5), (.5, .045, .28), "trim_black", .01)
    for x0, x1 in ((.02, .06), (.86, .9)):
        O("Window_Post", (x1 - x0, .05, .42), ((x0 + x1) / 2, 0, .76), mat, .01)
    O("Window_Top", (.86, .05, .04), (.46, 0, .97), mat, .01)
    if glass and not broken:
        O("Window_Glass", (.8, .006, .38), (.46, -.005, .76), "car_glass", .0)
    elif broken:
        prism("Glass_Shard", [(.08, .57), (.4, .57), (.2, .75)], "Y", -.008, -.002, "car_glass", mtx=m)
    O("Handle", (.14, .025, .03), (.8, -.045, .45), "trim_black", .006)
    O("Mirror_Stub", (.08, .1, .08), (.06, -.05, .6), "trim_black", .01)


def build_barricade_car_doors():
    """A raider wall of car doors (new, full cover): about 4 m of doors in three colours welded between I-section
    posts on footing plates, two rows high, sheet-metal patches over the gaps and a corrugated strip along the top,
    a firing slot; rust runs and spray splashes."""
    camp_mats()
    L, H = 4.0, 2.2
    for x in (-L / 2, -L / 6, L / 6, L / 2):
        box("Post_Web", (x - .015, -.05, 0), (x + .015, .05, H + .1), "graphite", .002)
        for y in (-.05, .05):
            box("Post_Flange", (x - .06, y - .006, 0), (x + .06, y + .006, H + .1), "graphite", .002)
        box("Foot_Plate", (x - .15, -.15, 0), (x + .15, .15, .02), "steel", .002)
    cols = ("car_silver", "car_teal", "car_clay", "car_teal", "car_silver", "car_clay")
    k = 0
    for row in range(2):
        for j in range(3):
            x0 = -L / 2 + .06 + j * (L / 3)
            m = Matrix.Translation((x0, -.09, .05 + row * 1.0))
            car_door(m, cols[k], glass=row == 0, broken=(row, j) == (1, 2))
            k += 1
    for j in range(3):
        xa = -L / 2 + .06 + j * (L / 3) + 1.0
        xb = -L / 2 + (j + 1) * (L / 3) - .06
        box("Infill_Strip", (xa - .01, -.11, .02), (xb + .01, -.07, H), "drum_rust" if j % 2 else "galv", .004)
    for x0, z0, w, h in ((-.7, .55, .5, .4), (.9, 1.1, .4, .45), (-1.8, 1.15, .35, .4)):
        box("Patch", (x0, -.145, z0), (x0 + w, -.124, z0 + h), "drum_rust", .004)
        for dx, dz in ((.03, .03), (w - .03, .03), (.03, h - .03), (w - .03, h - .03)):
            cyl("Rivet", .012, .01, (x0 + dx, -.15, z0 + dz), "steel", "Y", 6)
    corrugated("Top_Strip", -L / 2, L / 2, -.058, H - .1, H + .25, .025, .1, "galv", -1, .002)
    box("Slot_Frame", (-.35, -.15, 1.3), (.35, -.12, 1.42), "graphite", .004)
    for x, low in ((-1.2, .9), (.4, 1.2), (1.6, .6)):
        streak(x, H - .12, low, .04, -.125, "rust")
    colbox("Wall", (-L / 2 - .06, -.2, 0), (L / 2 + .06, .1, H + .25), "metal_heavy")


def build_barricade_sheet_metal():
    """A sheet-metal barricade (new, full cover): corrugated sheets of mixed heights screwed to timber posts and rails,
    braced at the back, a cut peep hole with a sliding cover, ragged tops, rust."""
    camp_mats()
    L = 3.2
    for x in (-L / 2, 0, L / 2):
        box("Post", (x - .05, 0, 0), (x + .05, .1, 2.4), "rawwood", .006)
        box("Brace", (x - .03, .1, 0), (x + .03, .9, .08), "rawwood", .004)
        bar("Brace", (x, .1, 1.6), (x, .9, .05), .06, "rawwood")
    for z in (.4, 1.8):
        box("Rail", (-L / 2, -.02, z - .05), (L / 2, 0, z + .05), "rawwood", .004)
    rng = random.Random(162)
    x = -L / 2
    k = 0
    while x < L / 2 - .1 and k < 8:
        w = min(rng.uniform(.75, 1.05), L / 2 - x)
        if w < .25:
            w = L / 2 - x
        top = rng.uniform(2.05, 2.45)
        corrugated("Sheet", x, x + w, -.02 - .001 * k, .02, top, .025, .08, rng.choice(("galv", "rust", "drum_rust", "galv")), -1, .002)
        x += max(w - .06, .2)
        k += 1
    box("Peep_Hole", (-.15, -.05, 1.45), (.15, -.04, 1.55), "void", .0)
    box("Peep_Cover", (.1, -.07, 1.42), (.4, -.055, 1.58), "steel", .004)
    colbox("Wall", (-L / 2 - .05, -.06, 0), (L / 2 + .05, .1, 2.45), "metal_heavy")


def build_barricade_pallet_wall():
    """A pallet wall (new, full cover): two tiers of pallets stood on edge between driven posts, wired together,
    sandbags along the foot, a gap plugged with a door."""
    camp_mats()
    L = 3.6
    for x in (-L / 2, -L / 6, L / 6, L / 2):
        box("Post", (x - .05, -.05, 0), (x + .05, .05, 2.5), "rawwood", .006)
    for row in range(2):
        for j in range(3):
            x = -L / 2 + .6 + j * 1.2
            if (row, j) == (1, 2):
                obox("Old_Door", (1.16, .04, 1.2), at((x, -.07, 1.2 + .62)), "darkwood", .006)
                continue
            # a pallet stood on edge: its top boards run along X, its blocks stand vertical behind them
            for k in range(5):
                zz = .05 + k * .275
                obox("Pallet_Board", (1.2, .022, .1), Matrix.Translation((x, -.06 if row else .06, row * 1.22 + zz)), "wood", .003)
            for xx in (-.55, 0, .55):
                obox("Pallet_Block", (.1, .078, 1.18), Matrix.Translation((x + xx, (-.02 if row else .1), row * 1.22 + .6)), "wood", .004)
    for k in range(6):
        blob("Sandbag", (-L / 2 + .35 + k * .6, -.35, .1), (.58, .35, .2), "cloth_sand", 163 + k, floor=0, rough=.05, sub=2)
    colbox("Wall", (-L / 2 - .05, -.1, 0), (L / 2 + .05, .2, 2.44), "wood_thick")
    colbox("Sandbags", (-L / 2 + .05, -.53, 0), (L / 2 - .05, -.17, .2), "soil")


def build_watchtower_scrap():
    """A scrap lookout (new, climbable): a 2 x 2 m scaffold tower of tube and clamps, a plank platform at 3.5 m with
    sheet-metal sides 1.1 m high and a gap to see through, a ladder up the inside of the back, a sagging tarp roof
    on poles, sandbags on the deck."""
    camp_mats()
    S, zf = 1.0, 3.5
    edges = []
    for sx in (-1, 1):
        for sy in (-1, 1):
            edges.append(((sx * S, sy * S, 0), (sx * S, sy * S, zf + 2.1)))
    for z in (.15, 1.2, 2.3, zf - .05):
        for (ax, ay), (bx, by) in (((-1, -1), (1, -1)), ((1, -1), (1, 1)), ((1, 1), (-1, 1)), ((-1, 1), (-1, -1))):
            edges.append(((ax * S, ay * S, z), (bx * S, by * S, z)))
    for (ax, ay), (bx, by) in (((-1, -1), (1, -1)), ((1, 1), (-1, 1)), ((1, -1), (1, 1)), ((-1, 1), (-1, -1))):
        edges.append(((ax * S, ay * S, .15), (bx * S, by * S, 2.3)))
    R2.struts("Scaffold", edges, .024, "galv", 6)
    for sx in (-1, 1):
        for sy in (-1, 1):
            box("Base_Plate", (sx * S - .08, sy * S - .08, 0), (sx * S + .08, sy * S + .08, .015), "steel", .002)
            colbox("Leg", (sx * S - .04, sy * S - .04, 0), (sx * S + .04, sy * S + .04, zf + 2.1), "metal_heavy")
    for k in range(9):
        y = -S + .02 + k * .222
        box("Deck_Plank", (-S, y, zf - .03), (S, y + .21, zf + .02), "rawwood", .004)
    colbox("Deck", (-S, -S, zf - .03), (S, S, zf + .02), "wood_thick")
    zs = zf + .02
    for (ya, yb), (xa, xb), name in (((-S - .03, -S - .01), (-S, S), "front"), ((S + .01, S + .03), (-S, -.2), "back"),
                                     ((-S, S), (-S - .03, -S - .01), "left"), ((-S, S), (S + .01, S + .03), "right")):
        if name in ("left", "right"):
            ob = corrugated("Side", -S, S, 0, zs, zs + 1.1, .02, .09, "drum_rust" if name == "left" else "galv", 1, .002)
            ob.data.transform(Matrix.Translation(((xa + xb) / 2, 0, 0)) @ Matrix.Rotation(math.radians(90), 4, "Z"))
        else:
            corrugated("Side", xa, xb, (ya + yb) / 2, zs, zs + 1.1 if name == "back" else zs + .95, .02, .09, "galv", 1 if name == "back" else -1, .002)
        if name == "front":
            colbox("Side", (-S, ya - .02, zs), (S, yb, zs + .95), "metal_heavy")
        elif name == "back":
            colbox("Side", (-S, ya, zs), (-.2, yb + .02, zs + 1.1), "metal_heavy")
        else:
            colbox("Side", (min(xa, xb) - .02, -S, zs), (max(xa, xb) + .02, S, zs + 1.1), "metal_heavy")
    # ladder inside the back (through the gap in the back sheet)
    for x in (.25, .65):
        tube("Ladder_Stile", (x, S - .1, 0), (x, S - .1, zf + 1.0), .022, "galv", 6)
    for k in range(int((zf + .9) / .3)):
        tube("Ladder_Rung", (.25, S - .1, .3 + k * .3), (.65, S - .1, .3 + k * .3), .014, "galv", 5)
    colbox("Ladder", (.2, S - .15, 0), (.7, S - .05, zf + 1.0), "metal_heavy")

    def f(u, v):
        return (-S - .2 + u * (2 * S + .4), -S - .2 + v * (2 * S + .4), zf + 2.1 - .15 * math.sin(math.pi * u) * math.sin(math.pi * v) - .1 * v)
    sheet_mesh("Roof_Tarp", 2 * S, 2 * S, f, "tarp", 8, 8)
    for k in range(3):
        blob("Sandbag", (-.5 + k * .5, -S + .25, zs + .085), (.5, .3, .18), "cloth_sand", 170 + k, floor=zs, rough=.05, sub=2)


def build_loot_stash_tarped():
    """A raider stash under a tarp (hidden_stash, lootable): crates and a metal case under a roped olive tarp whose front
    flap is turned up (OPEN_LID_0, hinged along the top), LOOT_SLOT_0-2 on the crates; tyres weigh the hem."""
    camp_mats()
    RB.carton("Crate", (-.75, -.18, 0), (-.15, .38, .5), 0, tape=False)
    RB.carton("Crate", (.0, -.18, 0), (.7, .38, .45), 3, tape=False)
    box("Metal_Case", (-.6, -.12, .5), (.1, .3, .7), "olivepaint", .02)
    W, D, H = 1.8, 1.0, .9

    def back(u, v):
        x = -W / 2 + u * W
        if v < .7:
            y = -D / 2 + .25 + v / .7 * (D - .25)
            z = H - .08 * v - .05 * math.sin(math.pi * u)
        else:
            y = D / 2 + (v - .7) * .1
            z = H - .08 * .7 - (v - .7) / .3 * (H - .1)
        return (x, y, max(z, .02))
    sheet_mesh("Tarp", W, D, back, "tent_green", 10, 6)
    for sx in (-1, 1):
        def side(u, v, sx=sx):
            return (sx * W / 2, -D / 2 + .25 + u * (D - .25), .02 + v * (H - .1))
        sheet_mesh("Tarp_Side", D, H, side, "tent_green", 5, 4)
    # the front flap, hinged along y = -D/2 + .25 at the top, turned up
    hinge = Vector((0, -D / 2 + .25, H))

    def flap(u, v):
        return (-W / 2 + u * W, -D / 2 + .25 - v * .02, H - v * (H - .03) + .02 * math.sin(math.pi * u))
    fl = sheet_mesh("Flap", W, H, flap, "tent_green", 8, 5)
    fcol = colbox("Flap", (-W / 2, -D / 2 + .2, .03), (W / 2, -D / 2 + .25, H), "fabric")
    R2.lid([fl], hinge, [fcol], ajar=-10)
    for sx in (-1, 1):
        sweep("Rope", [(sx * .5, -D / 2 + .25, H + .01), (sx * .5, D / 2 - .1, H - .1), (sx * .5, D / 2 + .3, .03)], .007, "rope", 4)
    for x in (-.7, .7):
        tyre("Hem_Tyre", at((x, D / 2 + .1, 0)), .3, .18, .18)
    colbox("Stash", (-W / 2, -D / 2 + .25, 0), (W / 2, D / 2, H), "fabric")
    slot((-.45, .0, .5), 0)
    slot((.35, .0, .45), 1)
    slot((-.25, -.0, .7), 2)


def build_spikes_tyre_wall():
    """A tyre wall (new, full cover): tyres stacked three high in a staggered 3.5 m wall, packed with earth, rebar
    spikes jutting from the top and the front; weeds."""
    camp_mats()
    r = .32
    for row in range(3):
        n = 6 if row % 2 == 0 else 5
        for k in range(n):
            x = -1.6 + k * .64 + (.32 if row % 2 else 0)
            for y in (-.2, .2):
                tyre("Tyre", at((x, y, row * .2)), r, .19, .2, 12)
        box("Earth", (-1.6 - .25 + (.32 if row % 2 else 0), -.38, row * .2 + .03), (-1.6 + (n - 1) * .64 + .25 + (.32 if row % 2 else 0), .38, row * .2 + .19),
            "soil", .0)
    rng = random.Random(164)
    for k in range(9):
        x = -1.5 + k * .38
        tube("Spike", (x, rng.uniform(-.2, .2), .5), (x + rng.uniform(-.1, .1), rng.uniform(-.5, -.2), .5 + rng.uniform(.3, .6)), .01, "rust", 4)
    for k in range(6):
        x = rng.uniform(-1.5, 1.5)
        prism("Weed", [(-.06, 0), (.06, 0), (.02, .16), (0, .26), (-.03, .14)], "X", -.004, .004, "grass_tuft").data.transform(
            Matrix.Translation((x, -.52, 0)))
    colbox("Wall", (-1.95, -.52, 0), (1.95, .52, .6), "soil")


# ============================================================================================== batch 15: looted car dressing
def build_car_door_loose():
    """A car door torn off and dropped (new): lying on its inner side with the outer skin up, a crease, the window
    frame with its glass broken out (a shard left in the corner), the handle and a mirror stub, a bent hinge tab."""
    camp_mats()
    m = Matrix.Translation((-.5, -.45, .076)) @ Matrix.Rotation(math.radians(-90), 4, "X")
    m = at((0, 0, 0), 18) @ m
    car_door(m, "car_teal", glass=False, broken=True)
    obox("Hinge_Tab", (.06, .1, .03), m @ Matrix.Translation((-.03, .02, .3)) @ Matrix.Rotation(math.radians(30), 4, "Z"), "steel", .004)
    C.col_mesh("Door", RB.box_corners((1.0, .1, 1.0), m @ Matrix.Translation((.5, .0, .5))), BOX_FACES, "sheet_metal").parent = RB.R


def build_car_bonnet_loose():
    """A car bonnet off its hinges (new): a curved pressed panel with a lip, dented, rust breaking through the paint at
    one corner, propped on a brick at one edge."""
    camp_mats()
    W, D = 1.45, 1.15

    def f(u, v):
        x = -W / 2 + u * W
        y = -D / 2 + v * D
        z = .01 + .08 * math.sin(math.pi * u) * (1 - .4 * v) + .32 * v
        d = max(0.0, 1 - math.hypot(x - .3, y + .1) / .35)
        return (x, y, z - .05 * d * d)
    sheet_mesh("Bonnet", W, D, f, "car_teal", 12, 10, .012)
    box("Brick", (-.15, .35, 0), (.15, .5, .33), "cinder", .006)
    for x in (-.5, .5):
        obox("Hinge_Arm", (.03, .25, .02), at((x, D / 2 - .05, .37), 0, 25), "steel", .004)
    C.col_mesh("Bonnet", [(-W / 2, -D / 2, 0), (W / 2, -D / 2, 0), (W / 2, D / 2, 0), (-W / 2, D / 2, 0),
                          (-W / 2, -D / 2, .15), (W / 2, -D / 2, .15), (W / 2, D / 2, .4), (-W / 2, D / 2, .4)], BOX_FACES, "sheet_metal").parent = RB.R


def alloy_wheel(m, r=.33, w=.22):
    """A car wheel at m (axis along local Z, centred): a tyre and a five-spoke alloy with lug nuts."""
    tyre("Tyre", m @ Matrix.Translation((0, 0, -w / 2)), r, r * .62, w)
    lathe("Rim", [(0, -w / 2 + .03), (r * .62, -w / 2 + .03), (r * .62, w / 2 - .03), (r * .5, w / 2 - .02), (.05, w / 2 - .04), (0, w / 2 - .04)],
          "steel", 20).data.transform(m)
    for k in range(5):
        a = 2 * math.pi * k / 5
        obox("Spoke", (r * .5, .045, .03), m @ Matrix.Rotation(a, 4, "Z") @ Matrix.Translation((r * .3, 0, w / 2 - .03)), "car_silver", .006)
        c = cyl("Lug_Nut", .012, .02, (0, 0, 0), "graphite", "Z", 6)
        c.data.transform(m @ Matrix.Translation((.06 * math.cos(a + .6), .06 * math.sin(a + .6), w / 2 - .025)))
    cyl("Hub_Cap", .04, .015, (0, 0, 0), "trim_black", "Z", 12).data.transform(m @ Matrix.Translation((0, 0, w / 2 - .03)))


def build_car_wheel_loose():
    """A car wheel taken off (new): lying flat, a five-spoke alloy with its lug nuts in a tyre gone flat on one side;
    a second wheel leaning against it."""
    camp_mats()
    alloy_wheel(Matrix.Translation((0, 0, .11)))
    m2 = Matrix.Translation((.58, .15, .33)) @ Matrix.Rotation(math.radians(70), 4, "Z") @ Matrix.Rotation(math.radians(90), 4, "X")
    alloy_wheel(m2)
    RB.ngon_prism_col("Wheel", 0, 0, .33, 0, .22, "plastic", 10)
    C.col_mesh("Wheel_Leaning", RB.box_corners((.66, .66, .22), m2), BOX_FACES, "plastic").parent = RB.R


def build_car_seat_loose():
    """A car seat pulled out (new): a dark bucket seat on its runner rails, side bolsters, a reclined back with a
    headrest on two posts, the cushion slit open with yellow foam showing; tipped back on the ground."""
    camp_mats()
    addmat("foam_yellow", "SeatFoam", "fabric", None, (.78, .66, .32), rough=.95)
    m = at((0, 0, .05), 15, -8)
    box("Rail", (-.22, -.28, 0), (-.18, .28, .04), "steel", .004)
    box("Rail", (.18, -.28, 0), (.22, .28, .04), "steel", .004)
    obox("Seat_Base", (.5, .52, .12), m @ Matrix.Translation((0, 0, .06)), "chair_fabric", .04)
    for sx in (-1, 1):
        obox("Bolster", (.08, .5, .1), m @ Matrix.Translation((sx * .23, 0, .13)), "chair_fabric", .03)
    back = m @ Matrix.Translation((0, .25, .1)) @ Matrix.Rotation(math.radians(-25), 4, "X")
    obox("Back", (.5, .12, .65), back @ Matrix.Translation((0, .03, .33)), "chair_fabric", .05)
    for sx in (-1, 1):
        obox("Back_Bolster", (.08, .14, .55), back @ Matrix.Translation((sx * .23, .0, .3)), "chair_fabric", .03)
        obox("Headrest_Post", (.015, .015, .12), back @ Matrix.Translation((sx * .08, .03, .7)), "steel", .0)
    obox("Headrest", (.28, .1, .18), back @ Matrix.Translation((0, .03, .82)), "chair_fabric", .04)
    obox("Slit_Foam", (.2, .02, .012), m @ Matrix.Translation((.05, -.05, .121)), "foam_yellow", .004)
    C.col_mesh("Seat", RB.box_corners((.56, .56, .2), m @ Matrix.Translation((0, 0, .1))), BOX_FACES, "fabric").parent = RB.R
    C.col_mesh("Back", RB.box_corners((.56, .16, .9), back @ Matrix.Translation((0, .03, .45))), BOX_FACES, "fabric").parent = RB.R


def build_broken_glass_scatter():
    """A scatter of broken car glass (new, a flat decal-like prop): toughened-glass cubes and a few larger shards
    spread over about 1.4 x 1 m, thicker under where the window broke; no collision."""
    camp_mats()
    addmat("glass_chip", "GlassChip", "glass", None, (.62, .70, .70), rough=.15, alpha=.7)
    rng = random.Random(171)
    for k in range(70):
        x, y = rng.gauss(0, .35), rng.gauss(0, .25)
        if abs(x) > .7 or abs(y) > .5:
            continue
        s = rng.uniform(.012, .025)
        obox("Chip", (s, s, .006), at((x, y, .003 + (k % 5) * .0004), rng.uniform(0, 90)), "glass_chip", .0)
    for k in range(6):
        x, y = rng.uniform(-.5, .5), rng.uniform(-.35, .35)
        w = rng.uniform(.06, .14)
        prism("Shard", [(x, y), (x + w, y + rng.uniform(-.02, .03)), (x + rng.uniform(0, w), y + w * .8)], "Z", .001 + k * .0005, .004 + k * .0005,
              "car_glass")
    colbox("Glass", (-.6, -.45, 0), (.6, .45, .006), "glass")


def cinder_stack(x, y, n=2, rz=0.0):
    for k in range(n):
        obox("Cinder_Block", (.44, .215, .2), at((x, y, .1 + k * .2), rz + (90 if k % 2 else 0)), "cinder", .006)
        for dx in (-.1, .1):
            obox("Core", (.12, .1, .003), at((x, y, .2 + k * .2), rz + (90 if k % 2 else 0)) @ Matrix.Translation((dx, 0, .0005)), "void", .0)
    colbox("Stack", (x - .23, y - .23, 0), (x + .23, y + .23, .2 * n), "concrete")


def build_car_on_blocks_kit():
    """Blocks for a car with its wheels gone (new): four stacks of cinder blocks set at a car's jacking points
    (wheelbase 2.6 m, track 1.5 m, tops at 0.4 m), a trolley jack still under one side, a wheel brace and lug nuts
    in the dirt. Place a car on top of it."""
    camp_mats()
    for sx in (-1, 1):
        for sy in (-1, 1):
            cinder_stack(sx * .75, sy * 1.3, 2, rz=90)
    # trolley jack
    box("Jack_Body", (.75 + .1, -.25, .03), (.75 + .25, .45, .14), "jerry_red", .01)
    for y in (-.2, .4):
        cyl("Jack_Wheel", .03, .03, (.75 + .175, y, .03), "graphite", "X", 8)
    obox("Jack_Arm", (.06, .4, .04), at((.75 + .175, -.35, .25), 0, -35), "jerry_red", .006)
    cyl("Jack_Saddle", .05, .03, (.75 + .175, -.51, .38), "graphite", "Z", 10)
    tube("Jack_Handle", (.75 + .175, .45, .1), (.75 + .3, 1.3, .6), .015, "steel", 6)
    # wheel brace and lug nuts
    sweep("Wheel_Brace", [(-.3, -.5, .012), (.1, -.5, .012), (.1, -.35, .012)], .012, "steel", 6)
    rng = random.Random(172)
    for k in range(7):
        cyl("Lug_Nut", .012, .02, (rng.uniform(-.5, .2), rng.uniform(-.8, -.3), .01), "graphite", "Z", 6)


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
    "generator_site": ("industrial", build_generator_site, None, None, ("power", "worksite"),
                       "towable site generator on a trailer"),
    "generator_standby": ("industrial", build_generator_standby, None, None, ("power",),
                          "containerised standby generator"),
    "fuel_tank_bunded": ("industrial", build_fuel_tank_bunded, None, None, ("power", "worksite"), "bunded diesel tank"),
    "jerry_cans": ("industrial", build_jerry_cans, None, None, ("power",), "three jerry cans"),
    "grain_silo": ("farm", build_grain_silo, None, None, ("landmark",), "tall concrete stave silo"),
    "feed_silo": ("farm", build_feed_silo, None, None, (), "feed hopper silo on legs"),
    "ibc_tank": ("industrial", build_ibc_tank, None, None, (), "caged 1000 l IBC"),
    "oil_drum": ("containers", build_oil_drum, "barrel", "medium", ("industrial",), "open-head drum, lid cracked"),
    "drum_cluster": ("industrial", build_drum_cluster, None, None, (), "drums on a pallet"),
    "hay_bale_round": ("farm", build_hay_bale_round, None, None, ("cover",), "round hay bale"),
    "hay_bale_stack": ("farm", build_hay_bale_stack, None, None, ("cover",), "stack of round hay bales"),
    "water_trough": ("farm", build_water_trough, None, None, (), "galvanised water trough"),
    "fire_hydrant": ("utilities", build_fire_hydrant, None, None, ("street",), "pillar fire hydrant"),
    "bollard_steel": ("utilities", build_bollard_steel, None, None, ("street",), "steel bollard"),
    "bollard_concrete": ("utilities", build_bollard_concrete, None, None, ("street",), "concrete bollard"),
    "street_lamp": ("utilities", build_street_lamp, None, None, ("street",), "single-arm street lamp"),
    "street_lamp_double": ("utilities", build_street_lamp_double, None, None, ("street", "highway"),
                           "double-arm median lamp"),
    "litter_bin": ("utilities", build_litter_bin, None, None, ("street",), "post-mounted litter bin"),
    "wheelie_bin_lootable": ("containers", build_wheelie_bin, "barrel", "medium", ("street",),
                             "240 l wheelie bin, lid ajar"),
    "bike_rack": ("utilities", build_bike_rack, None, None, ("street",), "five-stand bike rack"),
    "bin_bag_heap": ("junk", build_bin_bag_heap, None, None, (), "heap of bin bags"),
    "flytip_pile": ("junk", build_flytip_pile, None, None, (), "fly-tipped pile with a mattress"),
    "skip": ("junk", build_skip, None, None, ("worksite",), "builders' skip"),
    "dumpster": ("containers", build_dumpster, "barrel", "large", ("junk",), "1100 l four-wheel bin, lids ajar"),
    "scrap_heap": ("junk", build_scrap_heap, None, None, (), "heap of scrap metal"),
    "tyre_stack": ("junk", build_tyre_stack, None, None, (), "stack of old tyres"),
    "foresters_hut": ("buildings", build_foresters_hut, None, None, ("forest",), "forester's log cabin, enterable"),
    "hunting_stand": ("forest", build_hunting_stand, None, None, (), "hunter's high seat"),
    "woodpile": ("forest", build_woodpile, None, None, (), "firewood store under a lean-to"),
    "log_stack": ("forest", build_log_stack, None, None, (), "stack of felled logs"),
    "log_pile_small": ("forest", build_log_pile_small, None, None, (), "three loose logs"),
    "cool_box": ("containers", build_cool_box, "cooler", "small", ("forest",), "camping cool box, lid ajar"),
    "block_pallet": ("worksite", build_block_pallet, None, None, ("building_materials",), "concrete blocks on a pallet"),
    "timber_stack": ("worksite", build_timber_stack, None, None, ("building_materials",), "banded sawn timber"),
    "plasterboard_stack": ("worksite", build_plasterboard_stack, None, None, ("building_materials",),
                           "plasterboard on bearers"),
    "insulation_rolls": ("worksite", build_insulation_rolls, None, None, ("building_materials",),
                         "insulation rolls on a pallet"),
    "pipe_stack": ("worksite", build_pipe_stack, None, None, ("building_materials",), "PVC pipes in a cradle"),
    "concrete_pipe": ("worksite", build_concrete_pipe, None, None, ("building_materials", "cover"),
                      "1.2 m concrete culvert ring"),
    "cable_drum": ("worksite", build_cable_drum, None, None, ("building_materials",), "wooden cable drum"),
    "tarped_stack": ("worksite", build_tarped_stack, None, None, ("building_materials",), "stack under a blue tarp"),
    "fuel_pump": ("utilities", build_fuel_pump, None, None, ("gas_station",), "fuel dispenser"),
    "pump_island": ("utilities", build_pump_island, None, None, ("gas_station", "cover"), "pump island with two pumps"),
    "canopy_bay": ("utilities", build_canopy_bay, None, None, ("gas_station",), "8 x 10 m forecourt canopy module"),
    "canopy_bay_edge": ("utilities", build_canopy_bay_edge, None, None, ("gas_station",), "canopy module with fascia"),
    "canopy_bay_corner": ("utilities", build_canopy_bay_corner, None, None, ("gas_station",),
                          "canopy corner module with fascia"),
    "canopy_column": ("utilities", build_canopy_column, None, None, ("gas_station",), "canopy column"),
    "price_pylon": ("utilities", build_price_pylon, None, None, ("gas_station", "landmark"), "12 m price pylon"),
    "air_water_stand": ("utilities", build_air_water_stand, None, None, ("gas_station",), "air and water stand"),
    "shop_shelf": ("furniture", build_shop_shelf, None, None, ("gas_station", "shop"), "gondola shop shelf"),
    "shop_counter": ("containers", build_shop_counter, "cash_register", "medium", ("gas_station", "shop"),
                     "till counter, cash drawer out"),
    "drinks_fridge": ("containers", build_drinks_fridge, "fridge", "large", ("gas_station", "shop"),
                      "upright drinks fridge, door ajar"),
    "railing_2m": ("fences", build_railing_2m, None, None, ("treatment_plant",), "2 m galvanised handrail"),
    "railing_corner": ("fences", build_railing_corner, None, None, ("treatment_plant",), "handrail corner"),
    "pipe_run_6m": ("industrial", build_pipe_run_6m, None, None, ("treatment_plant",), "6 m process pipe on saddles"),
    "pipe_elbow": ("industrial", build_pipe_elbow, None, None, ("treatment_plant",), "pipe elbow into the ground"),
    "pipe_valve": ("industrial", build_pipe_valve, None, None, ("treatment_plant",), "gate valve with a handwheel"),
    "control_cabinet": ("containers", build_control_cabinet, "electrical_box", "medium", ("treatment_plant", "industrial"),
                        "outdoor control cabinet, door ajar"),
    "palisade_fence_panel": ("fences", build_palisade_fence_panel, None, None, ("treatment_plant", "self_storage"),
                             "2.4 m steel palisade bay"),
    "rolloff_skip": ("junk", build_rolloff_skip, None, None, ("container_park",), "6 m roll-off skip, empty"),
    "rolloff_skip_rubble": ("junk", build_rolloff_skip_rubble, None, None, ("container_park",), "roll-off skip of rubble"),
    "rolloff_skip_wood": ("junk", build_rolloff_skip_wood, None, None, ("container_park",), "roll-off skip of timber"),
    "rolloff_skip_green": ("junk", build_rolloff_skip_green, None, None, ("container_park",), "roll-off skip of green waste"),
    "rolloff_skip_metal": ("junk", build_rolloff_skip_metal, None, None, ("container_park",), "roll-off skip of scrap metal"),
    "bottle_bank": ("utilities", build_bottle_bank, None, None, ("container_park", "street"), "bottle bank igloo"),
    "textile_bank": ("utilities", build_textile_bank, None, None, ("container_park", "street"), "clothes bank"),
    "hazmat_cage": ("industrial", build_hazmat_cage, None, None, ("container_park",), "hazardous-waste cage"),
    "ewaste_cage": ("containers", build_ewaste_cage, "pc_case", "large", ("container_park", "electronics"),
                    "roll cage of e-waste, gate ajar"),
    "guard_hut": ("buildings", build_guard_hut, None, None, ("container_park",), "gate guard hut, enterable"),
    "boom_barrier": ("utilities", build_boom_barrier, None, None, ("container_park", "street"), "raised gate barrier"),
    "power_transformer": ("industrial", build_power_transformer, None, None, ("substation", "cover"), "yard power transformer"),
    "substation_gantry": ("industrial", build_substation_gantry, None, None, ("substation",), "12 m lattice gantry"),
    "isolator_switch": ("industrial", build_isolator_switch, None, None, ("substation",), "three-phase disconnector"),
    "substation_fence_panel": ("fences", build_substation_fence_panel, None, None, ("substation",),
                               "3 m chain-link bay with barbed wire"),
    "control_kiosk": ("buildings", build_control_kiosk, None, None, ("substation",), "substation control kiosk, enterable"),
    "roller_door": ("buildings", build_roller_door, None, None, ("self_storage",), "storage unit roll-up door"),
    "roller_door_ajar": ("buildings", build_roller_door_ajar, None, None, ("self_storage",), "unit door raised 0.5 m"),
    "roller_door_strip": ("buildings", build_roller_door_strip, None, None, ("self_storage",), "five-unit facade strip"),
    "roller_door_orange": ("buildings", build_roller_door_orange, None, None, ("self_storage",), "unit door, faded orange"),
    "roller_door_blue": ("buildings", build_roller_door_blue, None, None, ("self_storage",), "unit door, faded blue"),
    "cage_trolley": ("industrial", build_cage_trolley, None, None, ("self_storage", "warehouse"), "roll cage trolley with cartons"),
    "pallet_truck": ("industrial", build_pallet_truck, None, None, ("self_storage", "warehouse"), "hand pallet truck"),
    "beehive": ("farm", build_beehive, None, None, ("apiary",), "wooden bee hive on a stand"),
    "beehive_row": ("farm", build_beehive_row, None, None, ("apiary",), "row of four hives on rails"),
    "silage_bale_wrapped": ("farm", build_silage_bale_wrapped, None, None, ("silage",), "wrapped silage bale"),
    "silage_bale_stack": ("farm", build_silage_bale_stack, None, None, ("silage",), "stack of wrapped silage bales"),
    "bale_trailer": ("farm", build_bale_trailer, None, None, ("trailer",), "flatbed bale trailer with bales"),
    "wall_ladder": ("buildings", build_wall_ladder, None, None, ("self_storage",), "caged roof ladder"),
    "median_barrier": ("utilities", build_median_barrier, None, None, ("highway", "cover"), "4 m concrete median barrier"),
    "guardrail": ("utilities", build_guardrail, None, None, ("highway",), "4 m W-beam guardrail"),
    "sign_gantry": ("utilities", build_sign_gantry, None, None, ("highway", "landmark"), "motorway sign gantry, 36 m"),
    "road_sign_round": ("utilities", build_road_sign_round, None, None, ("highway", "street"), "blank round road sign"),
    "road_sign_triangle": ("utilities", build_road_sign_triangle, None, None, ("highway", "street"), "blank warning sign"),
    "road_sign_direction": ("utilities", build_road_sign_direction, None, None, ("highway", "street"), "blank direction sign"),
    "highway_fence": ("fences", build_highway_fence, None, None, ("highway",), "4 m motorway mesh fence bay"),
    "tent_dome": ("camp", build_tent_dome, None, None, (), "pitched dome tent"),
    "tent_dome_collapsed": ("camp", build_tent_dome_collapsed, None, None, (), "collapsed dome tent"),
    "tarp_lean_to": ("camp", build_tarp_lean_to, None, None, (), "tarp lean-to against a wall"),
    "cardboard_shelter": ("camp", build_cardboard_shelter, None, None, (), "cardboard A-frame shelter"),
    "sleeping_bag_pile": ("camp", build_sleeping_bag_pile, None, None, (), "pile of sleeping bags"),
    "mattress_dirty": ("camp", build_mattress_dirty, None, None, (), "dirty floor mattress with bedding"),
    "fire_barrel": ("camp", build_fire_barrel, None, None, ("light",), "fire barrel with embers"),
    "camp_stove": ("camp", build_camp_stove, None, None, (), "camping stove on a crate"),
    "cooking_pot_rack": ("camp", build_cooking_pot_rack, None, None, ("light",), "fire pit with a cooking tripod"),
    "shopping_trolley": ("junk", build_shopping_trolley, None, None, ("camp",), "shopping trolley"),
    "shopping_trolley_tipped": ("junk", build_shopping_trolley_tipped, None, None, ("camp",), "tipped shopping trolley"),
    "crate_table": ("camp", build_crate_table, None, None, (), "crate table with stools"),
    "camp_sofa_wrecked": ("camp", build_camp_sofa_wrecked, None, None, (), "wrecked sofa on pallets"),
    "laundry_line_camp": ("camp", build_laundry_line_camp, None, None, (), "camp washing line"),
    "generator_camp": ("camp", build_generator_camp, None, None, ("power",), "small portable generator"),
    "string_lights": ("camp", build_string_lights, None, None, ("light",), "string lights between poles"),
    "barricade_car_doors": ("camp", build_barricade_car_doors, None, None, ("barricade", "cover"), "wall of car doors"),
    "barricade_sheet_metal": ("camp", build_barricade_sheet_metal, None, None, ("barricade", "cover"), "corrugated barricade"),
    "barricade_pallet_wall": ("camp", build_barricade_pallet_wall, None, None, ("barricade", "cover"), "pallet wall"),
    "watchtower_scrap": ("camp", build_watchtower_scrap, None, None, ("barricade",), "scrap lookout tower"),
    "loot_stash_tarped": ("containers", build_loot_stash_tarped, "hidden_stash", "medium", ("camp",), "stash under a tarp"),
    "spikes_tyre_wall": ("camp", build_spikes_tyre_wall, None, None, ("barricade", "cover"), "tyre wall with spikes"),
    "car_door_loose": ("junk", build_car_door_loose, None, None, ("car_parts",), "loose car door"),
    "car_bonnet_loose": ("junk", build_car_bonnet_loose, None, None, ("car_parts",), "loose car bonnet"),
    "car_wheel_loose": ("junk", build_car_wheel_loose, None, None, ("car_parts",), "two loose car wheels"),
    "car_seat_loose": ("junk", build_car_seat_loose, None, None, ("car_parts",), "loose car seat"),
    "broken_glass_scatter": ("junk", build_broken_glass_scatter, None, None, ("car_parts", "decal"), "broken glass scatter"),
    "car_on_blocks_kit": ("junk", build_car_on_blocks_kit, None, None, ("car_parts",), "cinder blocks and a jack for a car"),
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
