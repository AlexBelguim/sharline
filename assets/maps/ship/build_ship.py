"""Build Rain's ship interior (the menu hub) and export it for the game.

Run (headless Blender 5.2, from the repo root):
  "C:/Program Files/Blender Foundation/Blender 5.2/blender.exe" -b --factory-startup -P assets/maps/ship/build_ship.py
  [-- --render all|<view,...>] [--no-export]

Writes:
  game/assets/maps/ship/ship_interior.glb   meshes (one per room and material), KHR lights, sockets (empties)
  game/assets/maps/ship/collision.json      convex volumes, design frame, inside dot(n, p) <= d (Showhome v3 schema 1)
  game/assets/maps/ship/foliage.json        FOL_ volumes for the foliage system (schema 1, like Showhome v3)
  game/assets/maps/ship/sockets.json        every socket with design and Bevy positions and forward vectors
  assets/maps/ship/ship_interior.blend, assets/maps/ship/build_report.json
"""
import json
import sys
import time
from pathlib import Path

import bpy

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
for m in [k for k in list(sys.modules) if k.startswith("ship_")]:
    del sys.modules[m]

import ship_lib as L  # noqa: E402
import ship_shell as S  # noqa: E402
import ship_cockpit as CK  # noqa: E402

ARGS = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []


def opt(name, default=None):
    if name in ARGS:
        i = ARGS.index(name)
        return ARGS[i + 1] if i + 1 < len(ARGS) and not ARGS[i + 1].startswith("--") else True
    return default


def build():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.context.scene.unit_settings.system = "METRIC"
    L.root()
    S.build_walls()
    S.build_rooms_floors_ceilings()
    S.build_aisle()
    CK.build()
    for mod in ("ship_living", "ship_stations", "ship_bays", "ship_hold"):
        try:
            m = __import__(mod)
        except ModuleNotFoundError:
            continue
        m.build()
    objs = L.finish_meshes()
    return objs


def export(objs):
    out = L.OUT_GAME
    out.mkdir(parents=True, exist_ok=True)
    root = L.root()
    sel = [root] + list(root.children_recursive)
    bpy.ops.object.select_all(action="DESELECT")
    for o in sel:
        o.select_set(True)
    bpy.context.view_layer.objects.active = root
    glb = out / "ship_interior.glb"
    bpy.ops.export_scene.gltf(filepath=str(glb), export_format="GLB", use_selection=True, export_apply=True,
                              export_yup=True, export_normals=True, export_tangents=True, export_extras=True,
                              export_lights=True, export_cameras=False, export_image_format="AUTO",
                              export_import_convert_lighting_mode="RAW", export_animations=False)
    # images go to content-hashed files beside the GLB (like Showhome v3): rebuilds only re-upload what changed
    sys.path.insert(0, str(L.ROOT / "assets/maps/showhome_v3"))
    import gltf_shared
    for old in (out / "textures").glob("*.png") if (out / "textures").exists() else []:
        old.unlink()
    for old in (out / "textures").glob("*.jpg") if (out / "textures").exists() else []:
        old.unlink()
    gltf_shared.externalize(glb, out / "textures")
    L.write_json(out / "collision.json", dict(
        schema=1, frame="design: Blender metres, X port(+)/starboard(-), Y nose 0 -> tail 32, Z up (deck at 0); "
                        "Bevy = (x, z, -y)",
        plane_convention="inside: dot(normal,point) <= d", instances_are_separate=False, volumes=L.COL))
    L.write_json(out / "foliage.json", dict(schema=1, volumes=[{k: v for k, v in f.items() if k != "room"} for f in L.FOLIAGE]))
    L.write_json(out / "sockets.json", dict(
        schema=1, frame="design (Blender) and bevy = (x, z, -y). Every socket node's Bevy Transform::forward() (-Z) is "
                        "forward_bevy and its +Y is up.", sockets=L.SOCKETS, lights=L.LIGHTS))
    return glb


def report(objs, glb, t0):
    tris, prims, per_room = L.stats(objs)
    lights = [o for o in L.root().children_recursive if o.type == "LIGHT"]
    rep = dict(
        triangles=tris, draw_calls_mesh_primitives=prims, mesh_nodes=len([o for o in objs if o.type == "MESH"]),
        lights=len(lights), shadowed_lights=[o.name for o in lights if o.get("shadows")],
        sockets=len(L.SOCKETS), collision_volumes=len(L.COL), foliage_volumes=len(L.FOLIAGE),
        triangles_per_room=dict(sorted(per_room.items(), key=lambda kv: -kv[1])),
        props=L.PROP_LOG, glb_bytes=glb.stat().st_size if glb and glb.exists() else None,
        build_seconds=round(time.time() - t0, 1))
    L.write_json(HERE / "build_report.json", rep)
    print("SHIP tris=%d prims=%d lights=%d sockets=%d col=%d fol=%d" % (tris, prims, len(lights), len(L.SOCKETS), len(L.COL),
                                                                        len(L.FOLIAGE)))
    return rep


if __name__ == "__main__":
    t0 = time.time()
    objs = build()
    glb = None
    if not opt("--no-export"):
        glb = export(objs)
    rep = report(objs, glb, t0)
    bpy.ops.wm.save_as_mainfile(filepath=str(HERE / "ship_interior.blend"), compress=True)
    views = opt("--render")
    if views:
        import render_ship
        render_ship.render(None if views is True or views == "all" else views.split(","))
