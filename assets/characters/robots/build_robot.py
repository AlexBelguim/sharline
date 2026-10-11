"""Builds one robot frame: the game GLB (with Rain's clips), the first-person arms GLB, the .blend and the renders.

    blender -b --factory-startup --python-exit-code 1 -P assets/characters/robots/build_robot.py -- r6
    blender -b --factory-startup --python-exit-code 1 -P assets/characters/robots/build_robot.py -- c3

Flags: --quick (no bake, flat zone colours, small renders, nothing exported), --no-render, --no-export,
--views turnaround,hero,poses, --tex 2048, --samples 24.

Renders: the concept sheets' three views (front three-quarter, side, back) side by side and stacked under the concept
(`<id>_vs_concept.jpg`), a hero shot in Rain's jog, and a pose sheet (run, aim, crouch, reload from the front and
from behind) to check that no gap opens between the rigid parts.

Reads `assets/characters/rain/rain.blend` (her skeleton, clips and sockets; her meshes are dropped) and the frame's
`frame_<id>.py`. Writes `game/assets/characters/<id>/<id>.glb` and `<id>_arms.glb`,
`assets/characters/robots/<id>/<id>.blend` and `stats.json`, and `art/briefs/player_robots/models/<id>_*.jpg`.
"""
import importlib
import math
import os
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import bpy  # noqa: E402
from mathutils import Matrix, Vector  # noqa: E402

import robot_lib as R  # noqa: E402

A = R.args()
FID = A.frame.lower()
mod = importlib.import_module(f"frame_{FID}")
P = mod.PREFIX
OUT_DIR = R.HERE / FID
WORK = R.HERE / "_work" / FID
GAME_DIR = R.GAME_CHARS / FID
STATS = {"frame": FID, "prefix": P}

rig = R.open_rain(P)
R.edit_skeleton(rig, getattr(mod, "SKELETON", None))
kit = R.Kit(rig, P, mod.PALETTE)
STATS["skeleton_edits"] = getattr(mod, "SKELETON", {})
mod.build(kit)
R.log("parts:", len(kit.parts))

# ------------------------------------------------------------------------------------------------ meshes
lod0 = kit.build_mesh(f"{P}_LOD0")
R.uv_atlas(lod0, weights=getattr(mod, "UV_WEIGHTS", None))
lod1 = R.lod1_from(lod0, f"{P}_LOD1", mod.LOD1_TRIS)
R.triangulate(lod0)
for ob in (lod0, lod1):
    R.normals(ob)
    R.paint_attributes(ob, mod.PALETTE, kit.zones)
STATS["lod0_tris"], STATS["lod1_tris"] = R.tris(lod0), R.tris(lod1)
# Triangles per bone group (LOD0 is all triangles now), to see where the budget goes.
_groups = {vg.index: vg.name for vg in lod0.vertex_groups}
_per = {}
for poly in lod0.data.polygons:
    v = lod0.data.vertices[poly.vertices[0]]
    name = _groups[v.groups[0].group] if v.groups else "?"
    key = name.split("_")[0] if name.split("_")[0] in ("index", "middle", "ring", "pinky", "thumb") else name
    key = "fingers" if key in ("index", "middle", "ring", "pinky", "thumb") else key.replace("_r", "_l")
    _per[key] = _per.get(key, 0) + 1
STATS["tris_by_bone"] = dict(sorted(_per.items(), key=lambda kv: -kv[1]))
R.log("tris by bone:", STATS["tris_by_bone"])
R.log("LOD0", STATS["lod0_tris"], "tris; LOD1", STATS["lod1_tris"])

# The head's top (for the halo) and the body's bounds.
head_vg = lod0.vertex_groups["head"].index
head_pts = [v.co for v in lod0.data.vertices if v.groups and v.groups[0].group == head_vg]
head_top = max(p.z for p in head_pts)
head_cy = (min(p.y for p in head_pts) + max(p.y for p in head_pts)) / 2
zs = [v.co.z for v in lod0.data.vertices]
xs = [v.co.x for v in lod0.data.vertices]
ys = [v.co.y for v in lod0.data.vertices]
STATS["head_top_m"] = round(head_top, 4)
STATS["bounds"] = [[round(min(xs), 3), round(min(ys), 3), round(min(zs), 3)],
                   [round(max(xs), 3), round(max(ys), 3), round(max(zs), 3)]]
R.log("head top", round(head_top, 3), "bounds", STATS["bounds"])
# Nothing above the head top (no antennas: the halo goes there).
assert max(zs) <= head_top + 1e-4, f"something rises above the head top ({max(zs):.3f} > {head_top:.3f})"

for ob in (lod0, lod1):
    ob.parent = rig
    ob.matrix_parent_inverse = Matrix.Identity(4)
    md = ob.modifiers.new("Armature", "ARMATURE")
    md.object = rig

# ------------------------------------------------------------------------------------------------ sockets
halo = R.socket(rig, f"{P}_SOCKET_Halo", "head", Matrix.Translation((0.0, head_cy, head_top + R.HALO_CLEARANCE)))
R.socket(rig, f"{P}_SOCKET_HeadTop", "head", Matrix.Translation((0.0, head_cy, head_top)))
for name, (bone, at) in getattr(mod, "SOCKETS", {}).items():
    m = at if isinstance(at, Matrix) else Matrix.Translation(at)
    R.socket(rig, f"{P}_SOCKET_{name}", bone, m)
SOCKETS = [o for o in bpy.data.objects if o.type == "EMPTY" and o.name.startswith(f"{P}_SOCKET_")]
STATS["sockets"] = {o.name: [round(x, 4) for x in o.matrix_world.translation] for o in SOCKETS}
R.log("sockets", STATS["sockets"])

# ------------------------------------------------------------------------------------------------ materials
if A.quick:
    mat = R.flat_material(f"M_{P}", mod.EMIT_STRENGTH)
else:
    paths = R.bake_maps(lod0, FID, A.tex, WORK, mod.LOOK, samples=A.samples)
    mat = R.game_material(f"M_{P}", paths, mod.EMIT_STRENGTH)
for ob in (lod0, lod1):
    ob.data.materials.clear()
    ob.data.materials.append(mat)

# ------------------------------------------------------------------------------------------------ arms
ARM_BONES = {b.name for b in rig.data.bones if b.name.split("_")[0] in (
    "upperarm", "lowerarm", "hand", "index", "middle", "ring", "pinky", "thumb")}
arms = kit.build_mesh(f"{P}_Arms", keep=lambda bone, _: bone in ARM_BONES)
R.uv_atlas(arms, weights={f"hand_{s}": 1.5 for s in "lr"})
R.triangulate(arms)
R.normals(arms)
R.paint_attributes(arms, mod.PALETTE, kit.zones)
STATS["arms_tris"] = R.tris(arms)
arms.parent = rig
arms.matrix_parent_inverse = Matrix.Identity(4)
md = arms.modifiers.new("Armature", "ARMATURE")
md.object = rig
if A.quick:
    arms_mat = mat
else:
    apaths = R.bake_maps(arms, f"{FID}_arms", A.tex, WORK, mod.LOOK, samples=A.samples, emit_size=512)
    arms_mat = R.game_material(f"M_{P}_Arms", apaths, mod.EMIT_STRENGTH)
arms.data.materials.clear()
arms.data.materials.append(arms_mat)
arms.hide_render = True
lod1.hide_render = True

# ------------------------------------------------------------------------------------------------ export
if not A.quick and not A.no_export:
    for ob in (lod0, lod1, arms):
        R.strip_attributes(ob)
    R.rest_pose(rig)
    R.export_glb(GAME_DIR / f"{FID}.glb", [rig, lod0, lod1] + SOCKETS, rig, animations=True)
    hand_sockets = [bpy.data.objects[f"{P}_SOCKET_HandR"], bpy.data.objects[f"{P}_SOCKET_HandL"]]
    R.export_glb(GAME_DIR / f"{FID}_arms.glb", [rig, arms] + hand_sockets, rig, animations=False)
    STATS["glb_mb"] = round((GAME_DIR / f"{FID}.glb").stat().st_size / 1e6, 2)
    STATS["arms_glb_mb"] = round((GAME_DIR / f"{FID}_arms.glb").stat().st_size / 1e6, 2)
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    R.write_json(OUT_DIR / "stats.json", STATS)
    bpy.ops.file.pack_all()
    bpy.ops.wm.save_as_mainfile(filepath=str(OUT_DIR / f"{FID}.blend"), compress=True)
    R.log("saved", OUT_DIR / f"{FID}.blend")
R.log("stats", STATS)
# ------------------------------------------------------------------------------------------------ renders
os.environ["VALETF_RENDER_CPU"] = "1"
R.studio()
views = [] if A.no_render else A.views.split(",")
quick = A.quick
out = R.RENDERS if not quick else WORK / "quick"
out.mkdir(parents=True, exist_ok=True)
tmp = WORK / "frames"
tmp.mkdir(parents=True, exist_ok=True)
scale = 0.5 if quick else 1.0
smp = 12 if quick else 64


def res(w, h):
    return (int(w * scale), int(h * scale))


# The Mako for the posed shots (this checkout's, else the main checkout's: an unfetched LFS file is a pointer).
def main_checkout():
    dotgit = R.REPO / ".git"
    if dotgit.is_file():
        line = dotgit.read_text(encoding="utf-8").strip()
        if line.startswith("gitdir:") and "/.git/worktrees/" in line.replace("\\", "/"):
            return Path(line.split(":", 1)[1].strip().replace("\\", "/").split("/.git/worktrees/")[0])
    return R.REPO


gun = None
MAKO = "game/assets/models/weapons/mako/mako_base.glb"
for root in (R.REPO, main_checkout()):
    p = root / MAKO
    if p.exists() and p.read_bytes()[:4] == b"glTF":
        before = set(bpy.data.objects)
        bpy.ops.import_scene.gltf(filepath=str(p))
        parts = [o for o in set(bpy.data.objects) - before if o.type == "MESH"]
        for o in parts:
            mw = o.matrix_world.copy()
            o.parent = None
            o.matrix_world = mw
        for o in set(bpy.data.objects) - before:
            if o.type != "MESH":
                bpy.data.objects.remove(o)
        R.activate(parts)
        bpy.ops.object.join()
        gun = bpy.context.view_layer.objects.active
        gun.name = "_Gun"
        bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
        break
hand_r = bpy.data.objects[f"{P}_SOCKET_HandR"]


def hold_gun(show):
    if gun is None:
        return
    gun.hide_render = not show
    bpy.context.view_layer.update()
    gun.matrix_world = hand_r.matrix_world.copy()


done = []
CENTER = Vector((0, 0, 0.88))
turn = []
# The concept turnarounds' three views: front three-quarter (from the robot's left), side (its left), back.
for v, d in (("front34", (0.36, -1, 0.07)), ("side", (1, -0.06, 0.05)), ("back", (0, 1, 0.06))):
    if "turnaround" in views:
        R.a_pose(rig)
        hold_gun(False)
        turn.append(R.shoot(tmp / f"{FID}_{v}.png", d, CENTER, 1.86, res=res(800, 1060), lens=85, samples=smp))
if turn:
    sh = R.sheet(turn, out / f"{FID}_turnaround.jpg", cols=len(turn))
    done.append(sh)
    concept = getattr(mod, "CONCEPT", None)
    if concept and Path(concept).exists() and not quick:
        done.append(R.compare(concept, sh, out / f"{FID}_vs_concept.jpg"))
if "hero" in views:
    clip, t, d = mod.HERO
    R.pose_clip(rig, clip, t)
    hold_gun(True)
    done.append(R.shoot(tmp / f"{FID}_hero.png", d, Vector((0, -0.05, 0.9)), 1.95, res=res(1100, 1400), lens=50,
                        samples=smp))
    R.save_jpeg(R.load_pixels(done[-1]), out / f"{FID}_hero.jpg")
    done[-1] = out / f"{FID}_hero.jpg"
if "poses" in views:
    shots = []
    # Run, aim (the rifle-ready hold every clip lays over its arms), crouch and reload, from the front right (the
    # gun's side) and from behind on the left.
    for side, d in (("front", (-0.75, -1, 0.28)), ("back", (0.75, 1, 0.3))):
        for clip, t, label in (("Jog_F", 0.3, "run"), ("Idle", 0.0, "aim"), ("Crouch_F", 0.3, "crouch"),
                               ("Reload", 0.45, "reload")):
            R.pose_clip(rig, clip, t)
            hold_gun(True)
            c = Vector((0, 0, 0.62 if clip == "Crouch_F" else 0.88))
            shots.append(R.shoot(tmp / f"{FID}_pose_{label}_{side}.png", d, c, 1.9, res=res(600, 700), lens=50,
                                 samples=max(16, smp // 2)))
    done.append(R.sheet(shots, out / f"{FID}_poses.jpg", cols=4))
if "arms" in views:
    # The first-person arms (their own mesh and maps) in the rifle-ready hold: both hands on the gun from the front
    # on the left, and the right hand on the grip from the side. (The game hangs these arms from points below the
    # view, so the shoulders never show; these views look at the forearms and hands it does show.)
    R.pose_clip(rig, "Idle", 0.0)
    hold_gun(True)
    lod0.hide_render = True
    arms.hide_render = False
    pb = rig.pose.bones["head"]
    eye = rig.matrix_world @ (pb.head + (pb.tail - pb.head) * 0.7) + Vector((0.0, -0.08, 0.0))
    hand_l = bpy.data.objects[f"{P}_SOCKET_HandL"].matrix_world.translation
    grip = hand_r.matrix_world.translation
    mid = (grip + hand_l) * 0.5
    ahead = -hand_r.matrix_world.to_3x3().col[1].normalized()
    ahead = Vector((ahead.x, ahead.y, 0.0)).normalized()
    view = mid + ahead * 0.55 + Vector((0.38, 0.0, 0.22))
    fp = R.shoot_at(tmp / f"{FID}_arms_fp.png", view, mid, res=res(1600, 900), fov_deg=42.0,
                    samples=max(16, smp // 2))
    side = R.shoot_at(tmp / f"{FID}_arms_side.png", grip + Vector((-0.42, -0.22, 0.12)), grip, res=res(1600, 900),
                      fov_deg=40.0, samples=max(16, smp // 2))
    done.append(R.sheet([fp, side], out / f"{FID}_arms.jpg", cols=2))
    lod0.hide_render = False
    arms.hide_render = True
R.rest_pose(rig)
R.log("renders:", [str(p) for p in done])
