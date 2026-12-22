"""Builds the packs of `pack_shapes.py`: one mesh, a distant mesh and one atlas each.

    blender -b --factory-startup --python-exit-code 1 -P assets/characters/packs/build_packs.py -- field|module_m|module_l [--quick]

Run `pack_sheets.py` first when a sheet changed. Writes `game/assets/characters/packs/<name>.glb` (`<name>_LOD0`, `<name>_LOD1`), its
origin where the pack plugs into `<P>_SOCKET_Back`, in the frames' axes (front = -Y in Blender), and `<name>.blend` beside this
file. `--quick`: flat zone colours, into the work folder only. Set VALETF_ROBOT_WORK for the bakes and VALETF_ROBOT_GPU=1 to bake on
the graphics card.
"""
import os
import sys
from pathlib import Path
from types import SimpleNamespace

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path[:0] = [str(HERE), str(HERE.parent / "robots")]
import bpy  # noqa: E402
from mathutils import Matrix, Vector  # noqa: E402

import frame_a1 as A1  # noqa: E402
import frame_kin as KIN  # noqa: E402
import pack_shapes as S  # noqa: E402
import pack_sheets  # noqa: E402
import robot_lib as R  # noqa: E402

ARGV = sys.argv[sys.argv.index("--") + 1:]
NAME, QUICK = ARGV[0], "--quick" in ARGV
WORK = Path(os.environ.get("VALETF_ROBOT_WORK") or (HERE / "_work")) / f"pack_{NAME}"
WORK.mkdir(parents=True, exist_ok=True)
OUT = ROOT / "game/assets/characters/packs"
SOCKET = Vector(KIN.SOCKETS["Back"][1])
FAR = 2600
CASE = 0.112  # the case's red: `plate_red` lays the marks on it
PALETTE = {z: dict(A1.PALETTE[z]) for z in ("orange", "cloth", "web", "web_dk", "strap", "steel", "graphite", "gunmetal")}
PALETTE.update(
    case=dict(color=(CASE, 0.119, 0.042), rough=0.50, metal=0.1, wear=0.75, vary=0.0),
    brass=dict(color=(0.42, 0.27, 0.10), rough=0.34, metal=0.75, wear=0.1, vary=0.04),
    cell=dict(color=(0.05, 0.50, 0.42), rough=0.25, metal=0.0, wear=0.0, vary=0.0, emit=(0.03, 0.80, 0.62)),
    roll=dict(color=(0.098, 0.088, 0.031), rough=0.92, metal=0.0, wear=0.0, vary=0.02, pattern=3),
    roll_dk=dict(color=(0.034, 0.030, 0.012), rough=0.95, metal=0.0, wear=0.0, vary=0.0, pattern=3),
)
PALETTE["gunmetal"].update(wear=0.45)
PALETTE["strap"].update(color=(0.115, 0.042, 0.022))
LOOK = {k: v for k, v in A1.LOOK.items() if k not in ("decals", "ink_skip")}
LOOK.update(sheets=pack_sheets.sheets(NAME), plate_red=((CASE - 0.002, CASE + 0.002),), dirt_height=0.0, rust=0.2, chip_color=(0.12, 0.08, 0.05, 1.0))
EMIT = 1.8


def main():
    for o in list(bpy.data.objects):
        bpy.data.objects.remove(o)
    bone = SimpleNamespace(name=S.B, head_local=SOCKET.copy(), tail_local=SOCKET + Vector((0, 0, 0.1)))
    k = R.Kit(SimpleNamespace(data=SimpleNamespace(bones=[bone])), NAME, PALETTE)
    S.PACKS[NAME](S.Kit(k))
    A1.finish(k)
    ob = k.build_mesh(f"{NAME}_LOD0")
    R.triangulate(ob)
    R.uv_atlas(ob)
    R.normals(ob)
    R.paint_attributes(ob, PALETTE, k.zones)
    far = R.lod1_from(ob, f"{NAME}_LOD1", FAR)
    far.data.validate(clean_customdata=False)
    R.normals(far)
    far.hide_render = True
    c = [v.co for v in ob.data.vertices]
    R.log(NAME, R.tris(ob), "tris, far", R.tris(far), "| x", [round(f(p.x for p in c), 3) for f in (min, max)], "y", [round(f(p.y for p in c), 3) for f in (min, max)],
          "z", [round(f(p.z for p in c), 3) for f in (min, max)])
    if QUICK:
        mat = R.flat_material(f"M_{NAME}", EMIT)
    else:
        paths = R.bake_maps(ob, NAME, 2048, WORK, LOOK, samples=32, emit_size=1024)
        mat = R.game_material(f"M_{NAME}", paths, EMIT)
    for o in (ob, far):
        o.data.materials.clear()
        o.data.materials.append(mat)
        o.vertex_groups.clear()
        o.data.transform(Matrix.Translation(-SOCKET))
    if QUICK:
        bpy.ops.wm.save_as_mainfile(filepath=str(WORK / f"{NAME}_quick.blend"), compress=True)
        return
    for o in (ob, far):
        R.strip_attributes(o)
    OUT.mkdir(parents=True, exist_ok=True)
    R.activate([ob, far])
    props = {p.identifier for p in bpy.ops.export_scene.gltf.get_rna_type().properties}
    want = dict(filepath=str(OUT / f"{NAME}.glb"), export_format="GLB", use_selection=True, export_yup=True, export_apply=True, export_texcoords=True,
                export_normals=True, export_tangents=True, export_materials="EXPORT", export_image_format="AUTO", export_animations=False, export_skins=False,
                export_morph=False, export_extras=False, export_cameras=False, export_lights=False, export_vertex_color="NONE")
    bpy.ops.export_scene.gltf(**{a: b for a, b in want.items() if a in props})
    bpy.ops.file.pack_all()
    bpy.ops.wm.save_as_mainfile(filepath=str(HERE / f"{NAME}.blend"), compress=True)
    R.log("saved", NAME, (OUT / f"{NAME}.glb").stat().st_size // 1000, "kB")


main()
