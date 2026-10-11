"""A colour variant of a processed TRELLIS vehicle as its own catalog prop (Blender 5.2, headless).

  blender -b --factory-startup -P assets/props/vehicles/_trellis/build_variant.py -- <base_id> <variant_id> <basecolor.jpg>
      [--note "<catalog source note>"]

Opens assets/props/vehicles/<base_id>/<base_id>.blend (written by process_vehicle.py), swaps the base-colour image
for the recoloured one (recolour.py), renames the root, mesh and material to the variant id and exports it through
the v3 library pipeline (build_library.save_prop): the same mesh, LOD1 and collision, its own texture. The game has
no per-instance texture swap (color_variant only tints the city car's M_CarSilver in showhome_kit.rs), so each
colour is a catalog id. New ids are appended to assets/props/catalog.json with the base id's tags.
"""
import json
import sys
from pathlib import Path

import bpy

argv = sys.argv[sys.argv.index("--") + 1:]
BASE, VID, TEX = argv[0], argv[1], argv[2]
NOTE = argv[argv.index("--note") + 1] if "--note" in argv else None
HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
sys.path.insert(0, str(ROOT / "assets/maps/showhome_v3"))

bpy.ops.wm.open_mainfile(filepath=str(ROOT / "assets/props/vehicles" / BASE / f"{BASE}.blend"))
import common as C  # noqa: E402
import build_library as BL  # noqa: E402

root = bpy.data.objects["PROP_" + BASE]
mesh = bpy.data.objects["VEH_" + BASE]
root.name = "PROP_" + VID
root["id"] = VID
mesh.name = "VEH_" + VID
swapped = 0
for slot in mesh.material_slots:
    m = slot.material
    if m is None or not m.use_nodes:
        continue
    m.name = m.name.replace(BASE, VID)
    for n in m.node_tree.nodes:
        if n.type == "TEX_IMAGE" and n.image is not None and n.image.colorspace_settings.name == "sRGB":
            img = bpy.data.images.load(TEX)
            img.colorspace_settings.name = "sRGB"
            n.image = img
            swapped += 1
assert swapped == 1, ("expected one sRGB base-colour image", swapped)
base_entry = json.loads((ROOT / "assets/props/vehicles" / BASE / "metadata.json").read_text())
src = NOTE or (base_entry.get("source", "") + f"; colour variant of {BASE} (recolour.py)")
BL.save_prop(root, VID, "vehicles", src)
entry = BL.CATALOG[-1]
cat_path = ROOT / "assets/props/catalog.json"
data = json.loads(cat_path.read_text())
if VID == BASE:  # an in-place repaint (e.g. suv_car_open matched to suv_car's sage): keep the id's own tags
    entry["tags"] = base_entry.get("tags", entry["tags"])
    if base_entry.get("variant_of"):
        entry["variant_of"] = base_entry["variant_of"]
else:
    entry["tags"] = list(dict.fromkeys(base_entry.get("tags", entry["tags"]) + ["colour_variant"]))
    entry["variant_of"] = BASE
data["props"] = [r for r in data["props"] if r["id"] != VID] + [entry]
C.write(cat_path, data)
C.write(ROOT / "assets/props/vehicles" / VID / "metadata.json", entry)
print("[VARIANT]", VID, entry["triangles"], "tris", entry["collision_volumes"], "volumes", flush=True)
