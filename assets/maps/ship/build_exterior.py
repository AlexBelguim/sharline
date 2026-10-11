"""Build Rain's ship exterior (LOD0 and LOD1) and the drop pod, and export them for the game.

Run (headless Blender 5.2, from the repo root):
  "C:/Program Files/Blender Foundation/Blender 5.2/blender.exe" -b --factory-startup -P assets/maps/ship/build_exterior.py
  [-- --render all|<view,...>]

Writes into game/assets/maps/ship/:
  ship_exterior.glb       the hull, canopy, greenhouse strip, engines, belly collar; POD_DOCK, CAM_launch_*,
                          POD_DROP_*, ENGINE_* sockets
  ship_exterior_lod1.glb  the same at far-view detail (no sockets but POD_DOCK)
  drop_pod.glb            the pod: DOOR_pod, HATCH_pod_top, SEAT_pod, CAM_pod_inside, THRUSTER_*, a cabin light
  ship_exterior_sockets.json, drop_pod_sockets.json
and assets/maps/ship/ship_exterior.blend, drop_pod.blend, exterior_report.json.
The images share the hashed textures/ folder with the interior.
"""
import sys
import time
from pathlib import Path

import bpy

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
for m in [k for k in list(sys.modules) if k.startswith("ship_") or k == "render_exterior"]:
    del sys.modules[m]

import ship_lib as L  # noqa: E402
import ship_exterior as X  # noqa: E402
try:
    import ship_pod as POD  # noqa: E402
except ModuleNotFoundError:
    POD = None

ARGS = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
FRAME = "design metres, the interior's frame: X port(+)/starboard(-), Y nose -> tail, Z up; glTF/Bevy = (x, z, -y)"
POD_FRAME = ("pod-local metres: origin = the docking point (the ship's POD_DOCK), axis along Y, nose -Y, top +Z; "
             "glTF/Bevy = (x, z, -y)")


def sockets_json(path, note):
    L.write_json(path, dict(schema=1, frame=note + ". Every socket node's Bevy Transform::forward() (-Z) is forward_bevy "
                                            "and its +Y is up.", sockets=L.SOCKETS, lights=L.LIGHTS))


def exterior(detail):
    L.reset("SHIP_Exterior", FRAME)
    X.DETAIL[0] = detail
    X.build()
    if not detail:
        # LOD1 keeps only the pod dock
        keep = {"POD_DOCK"}
        for o in list(L.root().children):
            if o.type == "EMPTY" and o.name not in keep and not o.name.startswith("ROOM_"):
                bpy.data.objects.remove(o, do_unlink=True)
        L.SOCKETS[:] = [s for s in L.SOCKETS if s["name"] in keep]
    return L.finish_meshes()


def pod():
    L.reset("DROP_Pod", POD_FRAME)
    POD.build()
    return L.finish_meshes()


if __name__ == "__main__":
    t0 = time.time()
    out = L.OUT_GAME
    rep = {}
    objs = exterior(1)
    L.export_glb(out / "ship_exterior.glb")
    sockets_json(out / "ship_exterior_sockets.json", FRAME)
    tris, prims, per = L.stats(objs)
    rep["exterior"] = dict(triangles=tris, primitives=prims, triangles_per_part=per, sockets=[s["name"] for s in L.SOCKETS])
    bpy.ops.wm.save_as_mainfile(filepath=str(HERE / "ship_exterior.blend"), compress=True)
    objs = exterior(0)
    L.export_glb(out / "ship_exterior_lod1.glb")
    tris, prims, per = L.stats(objs)
    rep["exterior_lod1"] = dict(triangles=tris, primitives=prims)
    if POD is not None:
        objs = pod()
        L.export_glb(out / "drop_pod.glb")
        sockets_json(out / "drop_pod_sockets.json", POD_FRAME)
        tris, prims, per = L.stats(objs)
        rep["drop_pod"] = dict(triangles=tris, primitives=prims, sockets=[s["name"] for s in L.SOCKETS],
                               lights=[x["name"] for x in L.LIGHTS])
        bpy.ops.wm.save_as_mainfile(filepath=str(HERE / "drop_pod.blend"), compress=True)
    L.prune_textures(out)
    rep["build_seconds"] = round(time.time() - t0, 1)
    L.write_json(HERE / "exterior_report.json", rep)
    print("EXTERIOR", {k: (v.get("triangles"), v.get("primitives")) for k, v in rep.items() if isinstance(v, dict)})
    if "--render" in ARGS:
        i = ARGS.index("--render")
        views = ARGS[i + 1] if i + 1 < len(ARGS) else "all"
        import render_exterior
        render_exterior.render(None if views == "all" else views.split(","))
