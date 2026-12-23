"""The orb rifle: builds orb_rifle_shape.py and bakes its finish (round5/r5rework.py, gunlib).

  sh ../gunlib/blender_run.sh build_orb_rifle.py [--clay] [--dry] [--no-pictures]
orb_rifle_sheets.py (system Python) draws the panel lines first.
--clay: flat colours, no bake and no export: a quick look at the shape."""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "round5"))
import r5rework as W  # noqa: E402
from r5rework import G, R, bpy  # noqa: E402

G.RECIPES["Shell"] = dict(G.RECIPES["White"], base=(0.60, 0.59, 0.57), rough=0.42, wear=0.30, bare=((0.30, 0.30, 0.30), 0.2, 0.45),
                          fine=4e-6, grime=0.45)
G.RECIPES["Frame"] = dict(G.RECIPES["Charcoal"], base=(0.034, 0.035, 0.039), wear=0.45, rough=0.50)
G.RECIPES["Orb"] = dict(G.RECIPES["Dark"], base=(0.004, 0.004, 0.005), metal=0.0, rough=0.07, wear=0.0, fine=0.0)
T = os.path.join(HERE, "textures")
SHEET = G.Sheets(left=os.path.join(T, "sheet_left.png"), right=os.path.join(T, "sheet_right.png"), box=(-0.60, 0.20, -0.13, 0.25))
G.RECIPES["Bright"] = dict(G.RECIPES["Gunmetal"], base=(0.34, 0.335, 0.33), metal=1.0, rough=0.34, wear=0.25)
SHAPE = os.path.join(HERE, "orb_rifle_shape.py")
C = (0, -0.203, 0.055)
SHOTS = [("orb_rifle_right", (-1.55, C[1], C[2]), C, 31), ("orb_rifle_front", (-0.92, -1.10, 0.32), (0, -0.215, 0.045), 37),
         ("orb_rifle_back", (-0.62, 0.72, 0.34), (0, -0.12, 0.06), 40), ("orb_rifle_left", (1.0, -0.95, 0.10), C, 34)]


def principled(m):
    return next(n for n in m.node_tree.nodes if n.type == "BSDF_PRINCIPLED")


def paint_loose():
    """The parts the bake leaves alone: glass, the lamp, the orb's polish."""
    for m in bpy.data.materials:
        if not m.use_nodes or not any(n.type == "BSDF_PRINCIPLED" for n in m.node_tree.nodes):
            continue
        p = principled(m)
        if m.name.endswith("_Orb"):
            p.inputs["Roughness"].default_value = 0.07
        if m.name.endswith("_Glass"):
            p.inputs["Roughness"].default_value, p.inputs["Alpha"].default_value = 0.05, 0.35
        if m.name.endswith("_Glow"):
            p.inputs["Emission Color"].default_value, p.inputs["Emission Strength"].default_value = (0.05, 0.35, 1, 1), 6.0


def glow():
    m = bpy.data.materials.new("Glow")
    m.use_nodes = True
    nt = m.node_tree
    nt.nodes.clear()
    n = lambda t: nt.nodes.new(t)
    out, mix, tr, em, lw, mr = n("ShaderNodeOutputMaterial"), n("ShaderNodeMixShader"), n("ShaderNodeBsdfTransparent"), n("ShaderNodeEmission"), n("ShaderNodeLayerWeight"), n("ShaderNodeMapRange")
    em.inputs[0].default_value, em.inputs[1].default_value = (0.12, 0.38, 1.0, 1), 0.50
    lw.inputs[0].default_value = 0.5
    mr.interpolation_type = "SMOOTHSTEP"
    mr.inputs[1].default_value, mr.inputs[2].default_value, mr.inputs[3].default_value, mr.inputs[4].default_value = 0.50, 0.0, 0.0, 0.85
    nt.links.new(lw.outputs["Facing"], mr.inputs[0])
    geo, mul = n("ShaderNodeNewGeometry"), n("ShaderNodeMath")
    mul.operation = "MULTIPLY"
    nt.links.new(mr.outputs[0], mul.inputs[0])
    lp, m2 = n("ShaderNodeLightPath"), n("ShaderNodeMath")      # seen by the camera only: not mirrored in the orb
    m2.operation = "MULTIPLY"
    nt.links.new(geo.outputs["Backfacing"], m2.inputs[0])
    nt.links.new(lp.outputs["Is Camera Ray"], m2.inputs[1])
    nt.links.new(m2.outputs[0], mul.inputs[1])
    nt.links.new(mul.outputs[0], mix.inputs[0])
    nt.links.new(tr.outputs[0], mix.inputs[1])
    nt.links.new(em.outputs[0], mix.inputs[2])
    nt.links.new(mix.outputs[0], out.inputs[0])
    return m


def navy():
    """The painting's light: the studio on dark blue, brighter, with the orb's glow. For the pictures only."""
    paint_loose()
    _studio(0.26)
    o = next(o for o in bpy.data.objects if o.name.startswith("ORBRIFLE_orb"))
    bpy.ops.mesh.primitive_uv_sphere_add(segments=64, ring_count=32, radius=0.043, location=o.matrix_world.translation)
    g = bpy.context.object
    g.data.materials.append(glow())
    for f in g.data.polygons:
        f.use_smooth = True
    vs = bpy.context.scene.view_settings
    vs.exposure = 0.30
    look = next((i.identifier for i in vs.bl_rna.properties["look"].enum_items if i.identifier.endswith("Medium High Contrast")), None)
    try:
        vs.look = look or "AgX - Medium High Contrast"
    except TypeError:
        pass
    nt = bpy.context.scene.world.node_tree
    bg = next(n for n in nt.nodes if n.type == "BACKGROUND")
    nv, lp, mx = nt.nodes.new("ShaderNodeBackground"), nt.nodes.new("ShaderNodeLightPath"), nt.nodes.new("ShaderNodeMixShader")
    nv.inputs[0].default_value, nv.inputs[1].default_value = (0.0030, 0.0055, 0.0140, 1), 1.0
    nt.links.new(lp.outputs["Is Camera Ray"], mx.inputs[0])
    nt.links.new(bg.outputs[0], mx.inputs[1])
    nt.links.new(nv.outputs[0], mx.inputs[2])
    nt.links.new(mx.outputs[0], next(n for n in nt.nodes if n.type == "OUTPUT_WORLD").inputs[0])


_studio = G.studio
G.studio = lambda *a: navy()
if "--clay" in R.ARGS:
    ns = {"__name__": "gun", "__file__": SHAPE}
    R.export_set = lambda p, objs, fbx=True: p + ".glb"
    R.export_part = lambda p, o, fbx=True: p + ".glb"
    R.copy_to_game = lambda a, b: a

    def look(path, tex):
        every = [o for o in bpy.data.objects if o.type == "MESH"]
        for o in every:
            if o.modifiers:
                G.select([o])
        W.join_details(W.details(every))
        every = [o for o in bpy.data.objects if o.type == "MESH"]
        for o in sorted(every, key=lambda o: -R.tri_count([o]))[:12]:
            print("[orb_rifle]", o.name, R.tri_count([o]), flush=True)
        print("[orb_rifle] triangles", R.tri_count(every), flush=True)
        G.studio()
        only = [a.split("=")[1].split(",") for a in R.ARGS if a.startswith("--views=")]
        for name, eye, at, fov in SHOTS:
            if not only or name.split("_")[-1] in only[0]:
                G.shoot(f"C:/vetf-target/guns/shots/clay_{name}.png", eye, at, fov, (1344, 768), 24)
        sys.stdout.flush()
        os._exit(0)
    R.save_blend = look
    exec(compile(open(SHAPE, encoding="utf-8").read(), SHAPE, "exec"), ns)
else:
    R.GAME_MODELS = os.path.join(HERE, "_work")      # not in the game yet
    os.makedirs(os.path.join(R.GAME_MODELS, "orb_rifle"), exist_ok=True)
    W.run(SHAPE, lambda key: SHEET if key.endswith("_base") else None, lambda ns: None, SHOTS)
