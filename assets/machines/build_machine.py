"""Builds a machine (`<name>_shapes.py`): one atlas with baked maps, one mesh per piece the game poses.

    blender -b --factory-startup --python-exit-code 1 -P assets/machines/build_machine.py -- hound|skitter [--quick]
        [--draft] [--no-export] [--no-render]

`--quick` skips the bake (flat zone colours), `--draft` bakes small. Writes `game/assets/models/machines/<name>.glb` (the pieces' geometry: the
`shell` material on the atlas, the `sensor` faces apart), its maps `<name>_{base,orm,normal}.jpg` beside it,
`assets/machines/<name>.blend` and the sheets `art/mocks/machines/<name>_*.jpg`. Set VALETF_ROBOT_WORK for the bakes and
VALETF_ROBOT_GPU=1 to bake on the graphics card.
"""
import math
import os
import shutil
import sys
from pathlib import Path
from types import SimpleNamespace

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path[:0] = [str(HERE), str(HERE.parent / "characters" / "robots")]
import bmesh  # noqa: E402
import bpy  # noqa: E402
import numpy as np  # noqa: E402
from mathutils import Matrix, Vector  # noqa: E402

import importlib  # noqa: E402

import frame_a1 as A1  # noqa: E402
import marks  # noqa: E402
import robot_lib as R  # noqa: E402

ARGV = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
NAME = ARGV[0]
H = importlib.import_module(f"{NAME}_shapes")
QUICK = "--quick" in ARGV
OUT = ROOT / "game/assets/models/machines"
SHEETS = ROOT / "art/mocks/machines"
WORK = Path(os.environ.get("VALETF_ROBOT_WORK") or (HERE / "_work")) / NAME
WORK.mkdir(parents=True, exist_ok=True)
SIZE = 512 if QUICK else 2048 if "--draft" in ARGV else H.SIZE
FAR = 0.24  # the distant mesh's share of the triangles

# Port machinery: blackened, oiled steel, with thick faded crane yellow on the outer plates only.
PALETTE = {k: dict(A1.PALETTE[k]) for k in ("tread", "leather", "steel", "graphite")}
PALETTE.update(
    hull=dict(color=(0.050, 0.046, 0.045), rough=0.44, metal=0.45, wear=0.5, vary=0.0),
    paint=dict(color=(0.58, 0.300, 0.030), rough=0.52, metal=0.0, wear=0.8, vary=0.0),
    hazard=dict(color=(0.58, 0.300, 0.030), rough=0.52, metal=0.0, wear=0.8, vary=0.0, pattern=1),
    cell=dict(color=(0.46, 0.075, 0.012), rough=0.5, metal=0.0, wear=0.6, vary=0.02),
    gunmetal=dict(color=(0.110, 0.088, 0.074), rough=0.42, metal=0.7, wear=0.3, vary=0.06),
    taupe=dict(color=(0.170, 0.140, 0.120), rough=0.42, metal=0.6, wear=0.3, vary=0.06),
)
PALETTE["leather"].update(color=(0.045, 0.036, 0.032))
PALETTE["steel"].update(color=(0.30, 0.265, 0.24))
PALETTE["sensor"] = dict(color=(0.08, 0.80, 0.68), rough=0.3, metal=0.0, wear=0.0, vary=0.0, emit=(0.08, 1.0, 0.80))
LOOK = {k: v for k, v in A1.LOOK.items() if k not in ("decals", "sheets", "ink_skip")}


LOOK.update(
    sheets=marks.sheets(HERE / f"{NAME}_sheets", importlib.import_module(f"{NAME}_sheets").VIEWS), dirt_height=0.42, stain_max=0.5, plate_red=((0.048, 0.052), (0.5, 9.0)), stripes=True, stripe_m=0.055,
    stripe_color=(0.022, 0.021, 0.021, 1.0), chip_color=(0.085, 0.052, 0.036, 1.0), rust=0.35, rust_edge=0.012, rust_low=0.25,
    rust_breakup=2.0,
)
LOOK.update(getattr(H, "FINISH", {}))


def kit():
    rest = {b: (H.fwd(*at), H.fwd(*at) - Vector((0, 0, 0.1))) for b, at in H.LAYOUT.items()}
    bones = [SimpleNamespace(name=b, head_local=h, tail_local=t) for b, (h, t) in rest.items()]
    return R.Kit(SimpleNamespace(data=SimpleNamespace(bones=bones)), NAME, PALETTE)


def far_mesh(ob):
    """The mesh drawn from a distance: the shells decimated on the same atlas, and the state light grown by LIGHT_GROW, so
    its colour still reads when a strip is a pixel or two tall."""
    c = ob.copy()
    c.data = ob.data.copy()
    c.name = NAME + "_far"
    bpy.context.scene.collection.objects.link(c)
    zone = c.data.attributes["zone"].data
    sensor = list(PALETTE).index("sensor")
    bm = bmesh.new()
    bm.from_mesh(c.data)
    bm.faces.ensure_lookup_table()
    bmesh.ops.delete(bm, geom=[f for f in bm.faces if zone[f.index].value == sensor], context="FACES")
    bm.to_mesh(c.data)
    bm.free()
    md = c.modifiers.new("far", "DECIMATE")
    md.ratio = FAR
    R.activate([c])
    bpy.ops.object.modifier_apply(modifier=md.name)
    lights = ob.copy()
    lights.data = ob.data.copy()
    bpy.context.scene.collection.objects.link(lights)
    zone = lights.data.attributes["zone"].data
    bm = bmesh.new()
    bm.from_mesh(lights.data)
    bm.faces.ensure_lookup_table()
    bmesh.ops.delete(bm, geom=[f for f in bm.faces if zone[f.index].value != sensor], context="FACES")
    bmesh.ops.remove_doubles(bm, verts=bm.verts[:], dist=1e-5)
    bm.normal_update()
    grown = [(v, v.co + v.normal * H.LIGHT_GROW) for v in bm.verts]
    for v, co in grown:
        v.co = co
    bm.to_mesh(lights.data)
    bm.free()
    R.activate([c, lights], c)
    bpy.ops.object.join()
    c.data.validate(clean_customdata=False)  # decimating can leave a doubled face
    R.triangulate(c)
    R.normals(c)
    return c


def split(ob, mats, suffix=""):
    """The baked mesh cut into its pieces, each about its pivot, in the machines' axes (front = +Y, right = +X)."""
    me = ob.data
    groups = {vg.index: vg.name for vg in ob.vertex_groups}
    owner = np.array([v.groups[0].group for v in me.vertices])
    zone = np.empty(len(me.polygons), dtype=np.int32)
    me.attributes["zone"].data.foreach_get("value", zone)
    sensor = list(PALETTE).index("sensor")
    me.materials.clear()
    for m in mats:
        me.materials.append(m)
    me.polygons.foreach_set("material_index", (zone == sensor).astype(np.int32))
    turn = Matrix.Rotation(math.pi, 4, "Z")
    out = {}
    for gi, name in groups.items():
        c = ob.copy()
        c.data = me.copy()
        c.name = c.data.name = name + suffix
        bpy.context.scene.collection.objects.link(c)
        R.activate([c])
        c.data.attributes.new("_away", "BOOLEAN", "POINT").data.foreach_set("value", owner != gi)
        md = c.modifiers.new("own", "NODES")
        ng = bpy.data.node_groups.get("_own") or own_nodes()
        md.node_group = ng
        bpy.ops.object.modifier_apply(modifier=md.name)
        c.vertex_groups.clear()
        c.data.transform(turn @ Matrix.Translation(-H.fwd(*H.LAYOUT[name])))
        # the slots no face uses go
        used = {p.material_index for p in c.data.polygons}
        if 1 not in used:
            c.data.materials.pop(index=1)
        if name in H.LIMBS:
            c["len"] = H.LIMBS[name]
        out[name] = c
    return out


def own_nodes():
    """Geometry nodes that drop the points marked `_away` (custom normals survive it)."""
    ng = bpy.data.node_groups.new("_own", "GeometryNodeTree")
    ng.interface.new_socket("Geometry", in_out="INPUT", socket_type="NodeSocketGeometry")
    ng.interface.new_socket("Geometry", in_out="OUTPUT", socket_type="NodeSocketGeometry")
    i, o = ng.nodes.new("NodeGroupInput"), ng.nodes.new("NodeGroupOutput")
    d = ng.nodes.new("GeometryNodeDeleteGeometry")
    d.domain = "POINT"
    a = ng.nodes.new("GeometryNodeInputNamedAttribute")
    a.data_type = "BOOLEAN"
    a.inputs["Name"].default_value = "_away"
    ng.links.new(i.outputs[0], d.inputs["Geometry"])
    ng.links.new(next(s for s in a.outputs if s.enabled), d.inputs["Selection"])
    ng.links.new(d.outputs[0], o.inputs[0])
    return ng


def export(objs, paths):
    for ob in objs:
        R.strip_attributes(ob)
    OUT.mkdir(parents=True, exist_ok=True)
    bpy.context.view_layer.update()
    for o in bpy.context.scene.objects:
        o.select_set(o in objs)
    bpy.context.view_layer.objects.active = objs[0]
    props = {p.identifier for p in bpy.ops.export_scene.gltf.get_rna_type().properties}
    want = dict(
        filepath=str(OUT / f"{NAME}.glb"), export_format="GLB", use_selection=True, export_yup=True, export_apply=True,
        export_texcoords=True, export_normals=True, export_tangents=True, export_materials="EXPORT",
        export_image_format="NONE", export_animations=False, export_skins=False, export_morph=False, export_extras=True,
        export_cameras=False, export_lights=False, export_vertex_color="NONE",
    )
    bpy.ops.export_scene.gltf(**{k: v for k, v in want.items() if k in props})
    for key in ("base", "orm", "normal"):
        shutil.copyfile(paths[key], OUT / f"{NAME}_{key}.jpg")
    R.log(f"exported {NAME}.glb", (OUT / f"{NAME}.glb").stat().st_size // 1000, "kB")


# ================================================================================================ the pictures
def placed(ob, m):
    c = bpy.data.objects.new(ob.name + "_shown", ob.data)
    c.matrix_world = m
    bpy.context.scene.collection.objects.link(c)
    return c


def stand(obs):
    """The machine as the game stands it."""
    out = [placed(obs[n], Matrix.Translation(at) @ Matrix.Rotation(math.radians(H.LOOK.get(n, 0.0)), 4, "Z"))
           for n, at in H.RIGID.items()]
    for (a, b), hip, foot, bend in H.LEGS:
        hip, foot, bend = Vector(hip), Vector(foot), Vector(bend)
        l1, l2 = H.LIMBS[a], H.LIMBS[b]
        n = (foot - hip).normalized()
        d = min((foot - hip).length, l1 + l2 - 1e-4)
        k = (l1 * l1 - l2 * l2 + d * d) / (2 * d)
        bend = (bend - n * bend.dot(n)).normalized()
        knee = hip + n * k + bend * math.sqrt(max(l1 * l1 - k * k, 0.0))
        for name, p0, p1 in ((a, hip, knee), (b, knee, hip + n * d)):
            z = (p0 - p1).normalized()
            if abs(bend.x) > 0.3:  # a knee that bends outward hinges along the body
                y = Vector((0, 1, 0))
                x = (y - z * y.dot(z)).normalized().cross(z)
            else:
                x = Vector((1, 0, 0))
                x = (x - z * x.dot(z)).normalized()
            m = Matrix((x, z.cross(x), z)).transposed().to_4x4()
            m.translation = p0
            # the pieces are the left leg's: the right one is their mirror image
            out.append(placed(obs[name], m @ Matrix.Scale(-1, 4, (1, 0, 0)) if hip.x > 0 else m))
    return out


def pictures(obs, far):
    os.environ["VALETF_RENDER_CPU"] = "1"
    R.studio()
    for o in list(obs.values()) + list(far.values()):
        o.hide_render = True
    stand(obs)
    out = WORK if QUICK or "--no-export" in ARGV else SHEETS
    s = 0.6 if QUICK else 1.0
    tiles = []
    for v, d in (("front34", (0.80, 1, 0.30)), ("side", (1, 0.04, 0.10)), ("back34", (-0.75, -1, 0.42))):
        tiles.append(R.shoot(WORK / f"{v}.png", d, H.VIEW["centre"], H.VIEW["height"], res=(int(1300 * s), int(1000 * s)), lens=75,
                             samples=16 if QUICK else 64))
    hero = R.shoot(WORK / "hero.png", *H.VIEW["hero"], res=(int(1600 * s), int(1100 * s)), lens=45,
                   samples=16 if QUICK else 96)
    R.sheet(tiles, out / f"{NAME}_turnaround.jpg", cols=3)
    R.sheet([hero], out / f"{NAME}_hero.jpg", cols=1)


def main():
    for o in list(bpy.data.objects):
        bpy.data.objects.remove(o)
    k = kit()
    H.build(k)
    ob = k.build_mesh(NAME)
    R.triangulate(ob)
    R.uv_atlas(ob, weights=H.WEIGHTS)
    R.normals(ob)
    R.paint_attributes(ob, PALETTE, k.zones)
    R.log("triangles", R.tris(ob))
    if QUICK:
        paths = None
        shell = R.flat_material("shell", 2.5)
    else:
        paths = R.bake_maps(ob, NAME, SIZE, WORK, LOOK, samples=24)
        shell = R.game_material("shell", paths, 0.0)
    sensor = bpy.data.materials.new("sensor")
    sensor.use_nodes = True
    P = next(n for n in sensor.node_tree.nodes if n.type == "BSDF_PRINCIPLED")
    P.inputs["Base Color"].default_value = (0.08, 0.8, 0.68, 1)
    P.inputs["Emission Color"].default_value = (0.10, 1.0, 0.82, 1)
    P.inputs["Emission Strength"].default_value = 3.0
    far_ob = far_mesh(ob)
    obs = split(ob, [shell, sensor])
    far = split(far_ob, [shell, sensor], "_far")
    for o in (ob, far_ob):
        bpy.data.objects.remove(o)
    for n, o in obs.items():
        v = np.array([tuple(p.co) for p in o.data.vertices])
        R.log(f"{n:13s} {R.tris(o):6d} tris (far {R.tris(far[n])})", "x", v[:, 0].min().round(3), v[:, 0].max().round(3), "f",
              v[:, 1].min().round(3), v[:, 1].max().round(3), "z", v[:, 2].min().round(3), v[:, 2].max().round(3))
    if not QUICK and "--no-export" not in ARGV:
        export(list(obs.values()) + list(far.values()), paths)
        bpy.ops.wm.save_as_mainfile(filepath=str(HERE / f"{NAME}.blend"), compress=True)
    if "--no-render" not in ARGV:
        pictures(obs, far)


main()
