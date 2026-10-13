"""Review renders of a robot frame holding guns the way the game seats them (robot_hold.py, a port of the game's
third-person hold). Opens the frame's built .blend (build_robot.py writes it) and writes to
`art/briefs/player_robots/models/`:

    blender -b --factory-startup --python-exit-code 1 assets/characters/robots/<id>/<id>.blend \
        -P assets/characters/robots/render_hold.py -- <id> [--views hero,poses,arms,guns,compare] [--before <old.blend>]

- hero: `<id>_hero.jpg`, the hero shot (frame_<id>.py `HERO`) with the Mako;
- poses: `<id>_poses.jpg`, run, aim, crouch and reload from the front right (the gun's side) and from behind on
  the left, to check the rigid parts and the hold;
- arms: `<id>_arms.jpg`, the first-person arms (their own mesh and maps) on the Mako, from the left and from the
  side (the game hangs them from points by the camera, so only the forearms and hands show);
- guns: `<id>_hold_guns.jpg`, every gun class (Mako, Hornet, Bison, Warden, Heron, Mastiff, Mako with the UGL) in
  idle, aim (looking 20 degrees up), run (jog), crouch and reload from the front right, each tile captioned with
  its numbers, and `<id>_hold_guns.txt`: how far the gun slid back toward the body (`slide`), how far each hand
  misses its grip (`miss_r`, `miss_l`), how many of the stock's 45 sample points are inside a torso shell (`in`) and
  how many torso shells' bounds the stock's bounds overlap (`boxes`, the game's test checks the aim pose);
- compare: `<id>_hold_compare.jpg`, BEFORE (`--before`: an older build of the frame, held at Rain's pocket with no
  offset) above AFTER (this build with its frames.ron `gun_offset`), from the front and the front three-quarter;
- claw (a frame whose left arm is a claw, SCRAP CLAW): `<id>_claw.jpg`, the claw through a swipe and raised as the
  guard, from the front and from above; melee only (DIRECTION_LOG 34) with no gun, the right arm free, and a row of
  the moves: the free arm on the run, the speed burst's lean, the guard on the move;
- portrait: the menus' portrait of the frame that wears this model (`game/assets/ui/frames/<frame id>.png`, 160 px,
  opaque, head and shoulders, three-quarter front on the portraits' light grey; `frames::FramePortraits`).

A reload keeps the gun in the right hand as the clip has it (the game lowers it there), moved by the frame's offset
with the hand following.
"""
import argparse
import importlib
import os
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import bpy  # noqa: E402
import numpy as np  # noqa: E402
from mathutils import Vector  # noqa: E402

import robot_hold as H  # noqa: E402
import robot_lib as R  # noqa: E402

argv = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
ap = argparse.ArgumentParser()
ap.add_argument("frame", help="r6 or c3")
ap.add_argument("--views", default="hero,poses,arms,guns,compare,claw,portrait")
ap.add_argument("--before", default="", help="an older build's .blend for the compare view")
ap.add_argument("--samples", type=int, default=32)
ap.add_argument("--scale", type=float, default=1.0, help="render size")
A = ap.parse_args(argv)
FID = A.frame.lower()
mod = importlib.import_module(f"frame_{FID}")
P = mod.PREFIX
OFFSET = H.gun_offset(FID)
AFTER_BLEND = bpy.data.filepath
OUT = R.RENDERS
TMP = Path(os.environ.get("VALETF_ROBOT_WORK") or (R.HERE / "_work")) / FID / "hold"
TMP.mkdir(parents=True, exist_ok=True)
VIEWS = A.views.split(",")
BG = (0.13, 0.135, 0.15)
os.environ["VALETF_RENDER_CPU"] = "1"


def res(w, h):
    return (int(w * A.scale), int(h * A.scale))


def gun_row(prefix):
    return next(g for g in H.MODELS["guns"] if g["prefix"] == prefix)


def loadout(prefix, extra=()):
    """A gun as the game shows it with no attachments chosen: its default magazine and stock (plus `extra`)."""
    g = gun_row(prefix)
    parts = [p for p in (H.default_part("mag", g["weapon"]), H.default_part("stock", g["weapon"])) if p]
    return g, parts + list(extra)


# A frame whose left arm is a claw (SCRAP CLAW) never puts it on the gun; melee only, it carries no gun at all.
ONE = H.one_handed(FID)
MELEE = H.melee_only(FID)
MAIN = "MASTIFF" if ONE else "MAKO"
GUNS = [("MAKO", "MAKO", ()), ("HORNET", "HORNET", ()), ("BISON", "BISON", ()), ("WARDEN", "WARDEN", ()),
        ("HERON", "HERON", ()), ("MASTIFF", "MASTIFF", ()), ("WREN", "WREN", ()), ("MAKO + UGL", "MAKO", ("ugl_launcher",))]


def clip(name, fallback):
    return name if name in bpy.data.actions else fallback


# (label, clip, share of the clip, look pitch in degrees, lowered)
POSES = [("IDLE", "Idle", 0.0, 0.0, False), ("AIM UP 20", "Idle", 0.0, 20.0, False),
         ("RUN", "Jog_F", 0.3, 0.0, False), ("CROUCH", "Crouch_Idle", 0.0, 0.0, False),
         ("RELOAD", "Reload", 0.45, 0.0, True)]


# ------------------------------------------------------------------------------------------------ the scene
class Robot:
    """The open .blend's robot: its rig, its LODs, the hold."""

    def __init__(self):
        R.studio()
        self.rig = bpy.data.objects[f"{P}_Rig"]
        self.lod0 = bpy.data.objects[f"{P}_LOD0"]
        self.arms = bpy.data.objects.get(f"{P}_Arms")
        for o in (bpy.data.objects.get(f"{P}_LOD1"), self.arms):
            if o is not None:
                o.hide_render = True
        self.hold = H.Hold(self.rig, P)

    def pose(self, clip_name, t, pitch=0.0, lowered=False, lean=0.0):
        self.hold.pose_clip(clip(clip_name, "Idle"), t, pitch, lowered, lean, no_gun=MELEE)

    def chest(self):
        return self.hold.world("spine_03").translation.copy()

    def numbers(self, offset, pitch, lowered):
        n = self.hold.hold(offset, pitch, lowered, one_handed=ONE)
        shells = H.torso_shells(self.lod0)
        n["in"] = H.stock_in_torso(self.hold, shells)
        n["boxes"] = H.box_hits(self.hold, shells)
        return n


# ------------------------------------------------------------------------------------------------ labels
def label(text, w, h, size=0.5, color=(1, 1, 1)):
    """White text on the sheet's dark ground, `w` pixels wide and `h` (times --scale) tall (a pixel array, rows
    bottom-up); `size` is the text's height as a share of the strip's."""
    h = max(8, int(h * A.scale))
    sc = bpy.data.scenes.get("_Label") or bpy.data.scenes.new("_Label")
    for o in list(sc.collection.objects):
        bpy.data.objects.remove(o, do_unlink=True)
    cu = bpy.data.curves.new("_lbl", "FONT")
    cu.body = text
    cu.align_x, cu.align_y = "LEFT", "CENTER"
    width = 10.0
    height = width * h / w
    cu.size = height * size
    ob = bpy.data.objects.new("_lbl", cu)
    ob.location = (-width / 2 + height * 0.25, 0, 0)
    sc.collection.objects.link(ob)
    m = bpy.data.materials.get("_LabelMat") or bpy.data.materials.new("_LabelMat")
    m.use_nodes = True
    nt = m.node_tree
    for n in list(nt.nodes):
        nt.nodes.remove(n)
    em = nt.nodes.new("ShaderNodeEmission")
    em.inputs[0].default_value = (*color, 1)
    em.inputs[1].default_value = 1.0
    out = nt.nodes.new("ShaderNodeOutputMaterial")
    nt.links.new(em.outputs[0], out.inputs[0])
    cu.materials.append(m)
    cd = bpy.data.cameras.get("_LblCam") or bpy.data.cameras.new("_LblCam")
    cd.type = "ORTHO"
    cd.ortho_scale = width
    cam = bpy.data.objects.get("_LblCam") or bpy.data.objects.new("_LblCam", cd)
    if cam.name not in sc.collection.objects:
        sc.collection.objects.link(cam)
    cam.location = (0, 0, 5)
    cam.rotation_euler = (0, 0, 0)
    sc.camera = cam
    sc.render.engine = "CYCLES"
    sc.cycles.samples = 4
    sc.cycles.device = "CPU"
    sc.render.resolution_x, sc.render.resolution_y = w, h
    sc.render.resolution_percentage = 100
    sc.render.film_transparent = True
    sc.render.image_settings.file_format = "PNG"
    sc.render.image_settings.color_mode = "RGBA"
    sc.view_settings.view_transform = "Standard"
    path = TMP / "_label.png"
    sc.render.filepath = str(path)
    bpy.ops.render.render(write_still=True, scene=sc.name)
    px = R.load_pixels(path)
    a = px[..., 3:4]
    px[..., :3] = px[..., :3] * a + np.array(BG, dtype=np.float32) * (1 - a)
    px[..., 3] = 1
    return px


def blank(w, h):
    px = np.ones((h, w, 4), dtype=np.float32)
    px[..., :3] = BG
    return px


def hcat(ims):
    h = max(i.shape[0] for i in ims)
    return np.concatenate([np.concatenate([blank(i.shape[1], h - i.shape[0]), i], axis=0) if i.shape[0] < h else i
                           for i in ims], axis=1)


def vcat(ims):
    """Top to bottom (Blender's pixel rows run bottom-up)."""
    w = max(i.shape[1] for i in ims)
    ims = [np.concatenate([i, blank(w - i.shape[1], i.shape[0])], axis=1) if i.shape[1] < w else i for i in ims]
    return np.concatenate(list(reversed(ims)), axis=0)


def shot(path, direction, center, height, size, lens=50, samples=None):
    return R.load_pixels(R.shoot(path, direction, center, height, res=res(*size), lens=lens,
                                 samples=samples or A.samples))


def fmt(n):
    return (f"slide {n['slide'] * 100:.0f} cm, miss L {n['miss_l'] * 100:.0f} R {n['miss_r'] * 100:.0f} cm, "
            f"stock in torso {n['in']}")


# ------------------------------------------------------------------------------------------------ views
FRONT_R = (-0.75, -1.0, 0.28)  # front three-quarter from the robot's right (the gun's side)
FRONT = (0.0, -1.0, 0.12)


def compare_tiles(robot, offset, tag):
    """The upper body from the front and the front three-quarter, holding the Mako in the aim (idle) pose."""
    robot.pose("Idle", 0.0)
    g, parts = loadout(MAIN)
    robot.hold.assemble(g, parts)
    n = robot.numbers(offset, 0.0, False)
    c = robot.chest() + Vector((0, -0.12, 0.02))
    tiles = [shot(TMP / f"cmp_{tag}_{v}.png", d, c, 1.2, (760, 820), lens=60)
             for v, d in (("front", FRONT), ("front34", FRONT_R))]
    robot.hold.clear()
    return tiles, n


def view_compare():
    if not A.before or not Path(A.before).exists():
        R.log("compare: no --before blend; skipped")
        return None
    bpy.ops.wm.open_mainfile(filepath=A.before)
    before, nb = compare_tiles(Robot(), (0.0, 0.0, 0.0), "before")
    bpy.ops.wm.open_mainfile(filepath=AFTER_BLEND)
    robot = Robot()
    after, na = compare_tiles(robot, OFFSET, "after")
    w = before[0].shape[1] * 2
    rows = [label(f"{P}  BEFORE: at Rain's shoulder pocket, the old arms", w, 50, size=0.5),
            label(f"Mako, aim: {fmt(nb)}", w, 36, size=0.5), hcat(before),
            label(f"{P}  AFTER: frames.ron gun_offset {OFFSET}, arms 12-14 cm longer", w, 50, size=0.5),
            label(f"Mako, aim: {fmt(na)}", w, 36, size=0.5), hcat(after)]
    out = OUT / f"{FID}_hold_compare.jpg"
    R.save_jpeg(vcat(rows), out)
    R.log("compare", "before", nb, "after", na)
    return robot, out


PORTRAIT_BG = (225 / 255, 228 / 255, 232 / 255)   # the other portraits' ground (sRGB)


def view_portrait(robot):
    """The frame portrait for the menus: Rain's idle without a gun (a claw at rest), head and shoulders from the
    front on the robot's right, a little above, rendered at 3x and averaged down to 160 px."""
    import OpenImageIO as oiio
    ids = [f["id"] for f in H.FRAMES if f.get("model") == FID]
    if not ids:
        return None
    robot.hold.clear()
    robot.pose("Idle", 0.0)
    if ONE:
        robot.hold.pose_jaws(H.ANIM["claw"]["rest_deg"])
    c = robot.hold.world("head").translation + Vector((0.0, 0.0, 0.0))
    tile = TMP / "portrait.png"
    studio = R.BG_SRGB
    R.BG_SRGB = PORTRAIT_BG                       # R.shoot composites the render on this ground
    try:
        R.shoot(tile, (-0.32, -1.0, 0.16), c, 0.68, res=(480, 480), lens=70, samples=max(48, A.samples))
    finally:
        R.BG_SRGB = studio
    px = R.load_pixels(tile)[..., :3]
    small = px.reshape(160, 3, 160, 3, 3).mean((1, 3))[::-1]          # rows top-down
    out = R.REPO / "game" / "assets" / "ui" / "frames" / f"{ids[0]}.png"
    a = (np.clip(small, 0, 1) * 255 + 0.5).astype(np.uint8)
    o = oiio.ImageOutput.create(str(out))
    o.open(str(out), oiio.ImageSpec(160, 160, 3, "uint8"))
    o.write_image(np.ascontiguousarray(a))
    o.close()
    return out


def view_claw(robot):
    """A claw frame's claw through a swipe: hanging, drawn back (jaws open), the sweep's start and end (shut), and
    raised as the guard (shut), from the front on its left and from above. Melee only (SCRAP CLAW) there is no gun and
    the right arm is free, and a third row shows the moves from the front on its right: the free arm on the run, the
    speed burst's lean on the sprint, the guard on the run, the guard crouched."""
    if not ONE:
        return None
    c = H.ANIM["claw"]
    if not MELEE:
        g, parts = loadout(MAIN)
        robot.hold.assemble(g, parts)
    tiles, caps = [], []
    steps = [("REST", "rest", c["rest_deg"]), ("WIND-UP", "windup", c["open_deg"]),
             ("SWEEP START", "from", c["open_deg"]), ("SWEEP END", "to", c["shut_deg"])]
    if MELEE:
        steps.append(("GUARD", "guard", c["guard_deg"]))
    n = len(steps)
    for d, tag in (((0.8, -1.0, 0.25), "front"), ((0.15, -0.35, 1.0), "top")):
        for label_, key, deg in steps:
            robot.pose("Idle", 0.0)
            if MELEE:
                robot.hold.free_arm()
            else:
                robot.hold.hold(OFFSET, one_handed=True)
            robot.hold.claw(key, deg)
            c0 = robot.chest() + Vector((0.08, -0.15, -0.15))
            tiles.append(shot(TMP / f"claw_{key}_{tag}.png", d, c0, 1.35, (420, 480), samples=max(12, A.samples // 2)))
            caps.append(label(f"{label_}  jaws {deg:+.0f} deg", tiles[-1].shape[1], 34, size=0.45))
    if MELEE:
        moves = (("FREE ARM, RUN", "Jog_F", 0.3, 0.0, "rest"), ("BURST LEAN, SPRINT", "Sprint_F", 0.3, c["burst_lean_deg"], "rest"),
                 ("GUARD, RUN", "Jog_F", 0.3, 0.0, "guard"), ("GUARD, CROUCH", "Crouch_F", 0.3, 0.0, "guard"),
                 ("FREE ARM, IDLE", "Idle", 0.5, 0.0, "rest"))
        for label_, clip_name, t, lean, key in moves:
            robot.pose(clip_name, t, lean=lean)
            robot.hold.free_arm()
            robot.hold.claw(key)
            c0 = Vector((0, 0, 0.62 if clip_name == "Crouch_F" else 0.9))
            tiles.append(shot(TMP / f"move_{clip_name}_{key}_{int(lean)}.png", FRONT_R, c0, 1.95, (420, 480),
                              samples=max(12, A.samples // 2)))
            caps.append(label(label_, tiles[-1].shape[1], 34, size=0.45))
    robot.hold.clear()
    what = "a swipe and the guard" if MELEE else "a swipe"
    rows = [label(f"{P}  the claw through {what} (player_anim.ron claw; timing frames.ron)", tiles[0].shape[1] * n,
                  44, size=0.45)]
    for r in range(len(tiles) // n):
        rows.append(hcat([vcat([tiles[r * n + i], caps[r * n + i]]) for i in range(n)]))
    out = OUT / f"{FID}_claw.jpg"
    R.save_jpeg(vcat(rows), out)
    return out


def view_guns(robot):
    if MELEE:
        return None  # no guns
    lines = [f"{P} gun_offset {OFFSET}: slide (m), miss_r / miss_l (m), stock points in the torso (of 45), "
             "torso shell boxes the stock's box overlaps"]
    tile = (340, 400)
    tw, side = res(*tile)[0], res(220, 1)[0]
    head = [blank(side, int(44 * A.scale))] + [label(p[0], tw, 44, size=0.5) for p in POSES]
    rows = [label(f"{P}  gun_offset {OFFSET}: every gun in each pose (slide back, hands' misses, stock points "
                  "inside the torso of 45)", side + tw * len(POSES), 44, size=0.45), hcat(head)]
    for name, prefix, extra in (g for g in GUNS if not ONE or g[1] in ("MASTIFF", "WREN")):
        g, parts = loadout(prefix, extra)
        robot.hold.assemble(g, parts)
        row = [vcat([label(name, side, 44, size=0.5), blank(side, res(*tile)[1] + int(34 * A.scale) - int(44 * A.scale))])]
        for plabel, clip_name, t, pitch, lowered in POSES:
            robot.pose(clip_name, t, pitch, lowered)
            n = robot.numbers(OFFSET, pitch, lowered)
            lines.append(f"{name:11s} {plabel:10s} slide {n['slide']:.3f} miss_r {n['miss_r']:.3f} "
                         f"miss_l {n['miss_l']:.3f} in {n['in']:2d} boxes {n['boxes']}")
            R.log(lines[-1])
            c = robot.chest() + Vector((0, -0.15, -0.12))
            px = shot(TMP / f"gun_{prefix}_{len(extra)}_{plabel}.png", FRONT_R, c, 1.15, tile, samples=max(12, A.samples // 2))
            cap = f"lowered, stock in torso {n['in']}" if lowered else fmt(n)
            row.append(vcat([px, label(cap, tw, 34, size=0.42)]))
        rows.append(hcat(row))
        robot.hold.clear()
    out = OUT / f"{FID}_hold_guns.jpg"
    R.save_jpeg(vcat(rows), out)
    (OUT / f"{FID}_hold_guns.txt").write_text("\n".join(lines) + "\n", encoding="utf-8", newline="\n")
    return out


def view_hero(robot):
    clip_name, t, d = mod.HERO
    robot.pose(clip_name, t)
    if MELEE:
        robot.hold.free_arm()
        robot.hold.claw("rest")
    else:
        g, parts = loadout(MAIN)
        robot.hold.assemble(g, parts)
        robot.hold.hold(OFFSET, one_handed=ONE)
    path = R.shoot(TMP / f"{FID}_hero.png", d, Vector((0, -0.05, 0.9)), 1.95, res=res(1100, 1400), lens=50,
                   samples=A.samples * 2)
    robot.hold.clear()
    out = OUT / f"{FID}_hero.jpg"
    R.save_jpeg(R.load_pixels(path), out)
    return out


def view_poses(robot):
    if MELEE:
        return None  # no gun to hold: the claw sheet shows its moves
    shots = []
    g, parts = loadout(MAIN)
    robot.hold.assemble(g, parts)
    for side, d in (("front", FRONT_R), ("back", (0.75, 1, 0.3))):
        for clip_name, t, pitch, lowered, tag in (("Jog_F", 0.3, 0.0, False, "run"), ("Idle", 0.0, 0.0, False, "aim"),
                                                  ("Crouch_F", 0.3, 0.0, False, "crouch"),
                                                  ("Reload", 0.45, 0.0, True, "reload")):
            robot.pose(clip_name, t, pitch, lowered)
            robot.hold.hold(OFFSET, pitch, lowered, one_handed=ONE)
            c = Vector((0, 0, 0.62 if clip_name == "Crouch_F" else 0.88))
            shots.append(R.shoot(TMP / f"{FID}_pose_{tag}_{side}.png", d, c, 1.9, res=res(600, 700), lens=50,
                                 samples=max(16, A.samples // 2)))
    robot.hold.clear()
    return R.sheet(shots, OUT / f"{FID}_poses.jpg", cols=4)


def view_arms(robot):
    """The first-person arms on the Mako, both hands on it as the hold puts them; melee only, the claw raised as the
    guard and the free right hand."""
    if robot.arms is None:
        return None
    robot.pose("Idle", 0.0)
    if MELEE:
        robot.hold.free_arm()
        robot.hold.claw("guard")
    else:
        g, parts = loadout(MAIN)
        robot.hold.assemble(g, parts)
        robot.hold.hold(OFFSET, one_handed=ONE)
    robot.lod0.hide_render = True
    robot.arms.hide_render = False
    hand_r = bpy.data.objects[f"{P}_SOCKET_HandR"].matrix_world.translation
    hand_l = bpy.data.objects[f"{P}_SOCKET_HandL"].matrix_world.translation
    mid = (hand_r + hand_l) * 0.5
    view = mid + Vector((0.38, -0.55, 0.22))
    fp = R.shoot_at(TMP / f"{FID}_arms_fp.png", view, mid, res=res(1600, 900), fov_deg=42.0,
                    samples=max(16, A.samples // 2))
    side = R.shoot_at(TMP / f"{FID}_arms_side.png", hand_r + Vector((-0.42, -0.22, 0.12)), hand_r,
                      res=res(1600, 900), fov_deg=40.0, samples=max(16, A.samples // 2))
    robot.lod0.hide_render = False
    robot.arms.hide_render = True
    robot.hold.clear()
    return R.sheet([fp, side], OUT / f"{FID}_arms.jpg", cols=2)


done = []
robot = None
if "compare" in VIEWS:
    got = view_compare()
    if got:
        robot, out = got
        done.append(out)
if robot is None:
    robot = Robot()
for v, fn in (("guns", view_guns), ("hero", view_hero), ("poses", view_poses), ("arms", view_arms),
              ("claw", view_claw), ("portrait", view_portrait)):
    if v in VIEWS:
        out = fn(robot)
        if out:
            done.append(out)
R.log("renders:", [str(p) for p in done])
