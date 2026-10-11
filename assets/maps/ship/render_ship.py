"""Renders of Rain's ship interior (Cycles, GPU). Called by build_ship.py --render, or on its own:
  blender -b assets/maps/ship/ship_interior.blend -P assets/maps/ship/render_ship.py -- [view,...]

The space outside the windows (planet, moons, the twin suns, stars) is RENDER-ONLY: it lives in the _RENDER_ONLY
collection, is never exported, and stands in for the game's shader planet and sky (LAYOUT.md section 7).
"""
import math
import sys
from pathlib import Path

import bpy
from mathutils import Vector

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(HERE.parents[2] / "tools"))
import blender_common as bc  # noqa: E402

OUT = HERE / "renders"

# name: (eye, target, horizontal fov deg, exposure, hide) ; hide = list of name prefixes hidden for the shot
VIEWS = {
    "01_boot_view": ((0.0, 2.42, 1.15), (0.0, -4.0, 1.71), 90, 0.0, []),
    "02_cockpit": ((1.6, 5.6, 1.75), (-1.0, 1.2, 0.9), 84, 0.3, []),
    "03_console": ((0.0, 2.38, 1.13), (0.0, 0.3, 0.41), 80, 0.0, []),
    "04_comms_log": ((-0.6, 3.75, 1.62), (-3.4, 4.55, 1.35), 80, 0.3, []),
    "04b_cab_rear": ((0.4, 1.75, 1.62), (0.9, 6.6, 1.25), 86, 0.4, []),
    "05_lounge": ((2.15, 11.55, 1.65), (4.6, 7.4, 1.0), 84, 0.6, []),
    "06_galley": ((-1.4, 9.7, 1.6), (-4.6, 7.2, 1.05), 84, 0.6, []),
    "07_bunk": ((-1.35, 13.7, 1.55), (-4.6, 11.2, 1.0), 84, 0.6, []),
    "08_locker": ((2.6, 12.45, 1.4), (2.6, 15.6, 1.15), 84, 0.6, []),
    "09_workbench_bay": ((1.3, 16.4, 1.6), (4.6, 20.8, 1.0), 84, 0.9, []),
    "10_hydroponics_bay": ((-1.3, 16.4, 1.6), (-4.2, 21.6, 1.0), 84, 0.9, []),
    "11_hold_lane": ((0.35, 21.7, 1.75), (0.0, 31.5, 0.9), 84, 0.6, []),
    "12_aisle": ((0.0, 6.6, 1.65), (0.0, 22.0, 1.1), 76, 0.5, []),
    "13_overview": ((-13.0, 27.0, 24.0), (0.0, 15.0, 0.0), 58, 0.8, ["ROOFHIDE"]),
}


def setup(scene):
    bc.setup_cycles_gpu(scene, samples=96)
    scene.render.resolution_x = 1600
    scene.render.resolution_y = 900
    scene.render.resolution_percentage = 100
    scene.render.image_settings.file_format = "JPEG"
    scene.render.image_settings.quality = 90
    scene.view_settings.view_transform = "AgX"
    try:
        scene.view_settings.look = "AgX - Medium High Contrast"
    except TypeError:
        pass
    scene.cycles.max_bounces = 6
    scene.cycles.transparent_max_bounces = 16
    scene.cycles.light_sampling_threshold = 0.01


def backdrop(scene):
    """Render-only space: a starry world, the Earth-like planet (lower right of the boot view), four moons and the twin
    suns (upper left). Not exported."""
    if bpy.data.collections.get("_RENDER_ONLY"):
        return
    col = bpy.data.collections.new("_RENDER_ONLY")
    scene.collection.children.link(col)
    w = bpy.data.worlds.new("RenderSpace")
    scene.world = w
    w.use_nodes = True
    nt = w.node_tree
    bg = nt.nodes["Background"]
    tc = nt.nodes.new("ShaderNodeTexCoord")
    vor = nt.nodes.new("ShaderNodeTexVoronoi")
    vor.inputs["Scale"].default_value = 110
    vor.inputs["Randomness"].default_value = 1.0
    nt.links.new(tc.outputs["Generated"], vor.inputs["Vector"])
    ramp = nt.nodes.new("ShaderNodeValToRGB")
    ramp.color_ramp.elements[0].position = 0.0
    ramp.color_ramp.elements[0].color = (3, 3, 3.2, 1)
    ramp.color_ramp.elements[1].position = 0.06
    ramp.color_ramp.elements[1].color = (0.0015, 0.003, 0.010, 1)
    nt.links.new(vor.outputs["Distance"], ramp.inputs["Fac"])
    nt.links.new(ramp.outputs["Color"], bg.inputs["Color"])
    bg.inputs["Strength"].default_value = 1.0
    # light path trick: the world lights the interior a little (the game's ambient), the stars stay small
    def sphere(name, loc, r, mat):
        bpy.ops.mesh.primitive_uv_sphere_add(segments=96, ring_count=48, radius=r, location=loc)
        ob = bpy.context.active_object
        ob.name = name
        for c in ob.users_collection:
            c.objects.unlink(ob)
        col.objects.link(ob)
        bpy.ops.object.shade_smooth()
        ob.data.materials.append(mat)
        ob.visible_shadow = False
        return ob
    # planet material: ocean, an invented hook-shaped land mass from noise, clouds, a blue rim
    pm = bpy.data.materials.new("R_Planet")
    pm.use_nodes = True
    n = pm.node_tree.nodes
    l = pm.node_tree.links
    pb = n["Principled BSDF"]
    gtc = n.new("ShaderNodeTexCoord")
    noise = n.new("ShaderNodeTexNoise")
    noise.inputs["Scale"].default_value = 3.2
    noise.inputs["Detail"].default_value = 8
    noise.inputs["Roughness"].default_value = .55
    l.new(gtc.outputs["Generated"], noise.inputs["Vector"])
    land = n.new("ShaderNodeValToRGB")
    land.color_ramp.elements[0].position = 0.44
    land.color_ramp.elements[0].color = (0.015, 0.07, 0.24, 1)
    land.color_ramp.elements[1].position = 0.52
    land.color_ramp.elements[1].color = (0.16, 0.28, 0.08, 1)
    e = land.color_ramp.elements.new(0.48)
    e.color = (0.06, 0.36, 0.42, 1)
    e = land.color_ramp.elements.new(0.50)
    e.color = (0.55, 0.45, 0.26, 1)
    l.new(noise.outputs["Fac"], land.inputs["Fac"])
    cl = n.new("ShaderNodeTexNoise")
    cl.inputs["Scale"].default_value = 7.5
    cl.inputs["Detail"].default_value = 5
    l.new(gtc.outputs["Generated"], cl.inputs["Vector"])
    cr = n.new("ShaderNodeValToRGB")
    cr.color_ramp.elements[0].position = 0.55
    cr.color_ramp.elements[0].color = (0, 0, 0, 1)
    cr.color_ramp.elements[1].position = 0.7
    cr.color_ramp.elements[1].color = (1, 1, 1, 1)
    l.new(cl.outputs["Fac"], cr.inputs["Fac"])
    mix = n.new("ShaderNodeMix")
    mix.data_type = "RGBA"
    l.new(cr.outputs["Color"], mix.inputs[0])
    l.new(land.outputs["Color"], mix.inputs[6])
    mix.inputs[7].default_value = (0.9, 0.92, 0.95, 1)
    l.new(mix.outputs[2], pb.inputs["Base Color"])
    pb.inputs["Roughness"].default_value = 0.8
    fr = n.new("ShaderNodeLayerWeight")
    fr.inputs["Blend"].default_value = 0.25
    rim = n.new("ShaderNodeMix")
    rim.data_type = "RGBA"
    l.new(fr.outputs["Facing"], rim.inputs[0])
    rim.inputs[6].default_value = (0, 0, 0, 1)
    rim.inputs[7].default_value = (0.25, 0.55, 1.0, 1)
    l.new(rim.outputs[2], pb.inputs["Emission Color"])
    pb.inputs["Emission Strength"].default_value = 1.5
    sphere("R_Planet", (-420, -760, -330), 520, pm)

    def flat(name, color, emit=0.0):
        m = bpy.data.materials.new(name)
        m.use_nodes = True
        p = m.node_tree.nodes["Principled BSDF"]
        p.inputs["Base Color"].default_value = (*color, 1)
        p.inputs["Roughness"].default_value = .9
        if emit:
            p.inputs["Emission Color"].default_value = (*color, 1)
            p.inputs["Emission Strength"].default_value = emit
        return m
    sphere("R_Moon_ocean", (210, -900, 110), 34, flat("R_MoonOcean", (0.06, 0.32, 0.36)))
    sphere("R_Moon_ice", (-60, -950, 240), 40, flat("R_MoonIce", (0.62, 0.70, 0.78)))
    sphere("R_Moon_range", (330, -880, -40), 26, flat("R_MoonRange", (0.20, 0.22, 0.22)))
    sphere("R_Moon_desert", (-300, -880, 60), 30, flat("R_MoonDesert", (0.55, 0.30, 0.10)))
    sphere("R_Sun_white", (420, -1300, 520), 60, flat("R_SunWhite", (1.0, 0.97, 0.9), emit=30))
    sphere("R_Sun_orange", (330, -1300, 450), 22, flat("R_SunOrange", (1.0, 0.45, 0.12), emit=25))
    for name, color, energy, direction in (("R_SunLight_white", (1.0, 0.96, 0.9), 3.2, (420, -1300, 520)),
                                           ("R_SunLight_orange", (1.0, 0.55, 0.28), 0.8, (330, -1300, 450))):
        d = bpy.data.lights.new(name, "SUN")
        d.energy = energy
        d.color = color
        d.angle = math.radians(1.5)
        ob = bpy.data.objects.new(name, d)
        col.objects.link(ob)
        ob.rotation_euler = (-Vector(direction)).normalized().to_track_quat("-Z", "Y").to_euler()
    # the reserved bays have no light sources in the export (doors shut); a soft render-only fill shows them
    for name, loc in (("R_Fill_workbench", (3.0, 19.0, 2.7)), ("R_Fill_hydroponics", (-3.0, 19.0, 2.7))):
        d = bpy.data.lights.new(name, "AREA")
        d.energy = 160
        d.size = 2.5
        d.color = (1.0, 0.9, 0.78)
        ob = bpy.data.objects.new(name, d)
        col.objects.link(ob)
        ob.location = loc
    cam_data = bpy.data.cameras.new("R_Camera")
    cam = bpy.data.objects.new("R_Camera", cam_data)
    col.objects.link(cam)
    scene.camera = cam
    cam_data.clip_start = 0.03
    cam_data.clip_end = 5000


def render(names=None):
    scene = bpy.context.scene
    setup(scene)
    backdrop(scene)
    OUT.mkdir(parents=True, exist_ok=True)
    cam = scene.camera
    hidden_roof = []
    for name, (eye, target, fov, exposure, hide) in VIEWS.items():
        if names and not any(name.startswith(n) or n in name for n in names):
            continue
        for o in hidden_roof:
            o.hide_render = False
        hidden_roof = []
        if "ROOFHIDE" in hide:
            hidden_roof = roof_parts()
            for o in hidden_roof:
                o.hide_render = True
        cam.location = eye
        cam.rotation_euler = (Vector(target) - Vector(eye)).to_track_quat("-Z", "Y").to_euler()
        cam.data.sensor_fit = "HORIZONTAL"
        cam.data.angle = math.radians(fov)
        scene.view_settings.exposure = exposure
        scene.render.filepath = str(OUT / (name + ".jpg"))
        bpy.ops.render.render(write_still=True)
        print("rendered", name)
    for o in hidden_roof:
        o.hide_render = False


def roof_parts():
    """The roof group (every ceiling), the cab shell and canopy frame, and the canopy glass: hidden for the cutaway."""
    out = []
    for o in bpy.data.objects:
        if o.type != "MESH":
            continue
        if o.name.startswith("roof_") or o.name.startswith("cockpitroof_") or o.name == "GLASS_canopy":
            out.append(o)
    return out


if __name__ == "__main__" and "build_ship.py" not in " ".join(sys.argv):
    args = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
    render(args or None)
