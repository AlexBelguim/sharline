"""Review renders for the texture style pass: each view twice, ORIGINAL and VIBRANT, at player height (Cycles on the
CPU, the maps' own sun, sky and AgX look), for the side-by-side sheets (sheets.py).

  blender -b --factory-startup -P tools/style_pass/render_review.py -- --map extraction [--views a,b] [--samples 16]
  blender -b --factory-startup -P tools/style_pass/render_review.py -- --map wervik_town [--views a,b]
  blender -b --factory-startup -P tools/style_pass/render_review.py -- --map showhome_full [--views a,b]

- extraction: the map's own review scene (assets/maps/extraction/src/blender_build.py: the static kit from
  extraction_static.blend, the terrain with its families and tints, Showhome v3 in its slot, the trees), its review
  views, plus two worksite views found from the extension's own surfaces.
- showhome_full: the Showhome v3 full map (the core, the extension and every prop both placement files place, via
  blender_build.showhome_v3): the street, the worksite yard, the basement, a finished flat and a camp.
- wervik_town: the deployed WERVIK TOWN scenes (houses LOD0, landmarks, ground); the ground-blend surfaces show
  their base layer from the packed albedo array (original or vibrant); views as build_town.py's.
VIBRANT swaps every image that has a copy in a vibrant folder (the paths of game/assets/data/look.ron), as the game
does. Renders go to art/briefs/style_pass/renders/<map>_<view>_<style>.jpg.
"""
import json
import math
import os
import sys
from pathlib import Path

import bpy
import numpy as np
from mathutils import Vector

ROOT = Path(__file__).resolve().parents[2]
ASSETS = ROOT / 'game' / 'assets'
OUT = ROOT / 'art' / 'briefs' / 'style_pass' / 'renders'
ARGS = sys.argv[sys.argv.index('--') + 1:] if '--' in sys.argv else []
FOLDERS = [('maps/wervik/textures', 'maps/wervik/textures_vibrant'),
           ('maps/extraction/textures', 'maps/extraction/textures_vibrant'),
           ('maps/showhome_v3/textures', 'maps/showhome_v3/textures_vibrant')]


def arg(name, default=None):
    return ARGS[ARGS.index(name) + 1] if name in ARGS else default


def norm(p):
    return os.path.normpath(bpy.path.abspath(p)).replace('\\', '/')


ORIGINALS = {}  # image name -> its original absolute path


def restyle(style):
    """Point every image at its ORIGINAL or (where a copy exists) VIBRANT file."""
    swapped = 0
    assets = norm(str(ASSETS))
    for img in bpy.data.images:
        if not img.filepath:
            continue
        orig = ORIGINALS.setdefault(img.name, norm(img.filepath))
        want = orig
        if style == 'vibrant':
            for o, v in FOLDERS:
                pre = f'{assets}/{o}/'
                if orig.startswith(pre):
                    cand = f'{assets}/{v}/{orig[len(pre):]}'
                    if os.path.isfile(cand):
                        want = cand
                    break
        if img.packed_file:
            # the glTF importer packs the images it loads: drop the packed copy, so the file at the path is read
            img.unpack(method='REMOVE')
            img.filepath = orig
            img.reload()
        if norm(img.filepath) != want:
            img.filepath = want
            img.reload()
            swapped += 1
    print(f'style {style}: {swapped} images swapped', flush=True)


def look_colours():
    """look.ron's material_colours (VIBRANT base colour factors by glTF material name), every family."""
    import re
    text = (ASSETS / 'data/look.ron').read_text(encoding='utf-8')
    out = {}
    for m in re.finditer(r'"([A-Za-z0-9_]+)"\s*:\s*\(\s*([0-9.]+)\s*,\s*([0-9.]+)\s*,\s*([0-9.]+)\s*\)', text):
        out[m.group(1)] = (float(m.group(2)), float(m.group(3)), float(m.group(4)))
    return out


def base_name(name):
    head, _, tail = name.rpartition('.')
    return head if head and tail.isdigit() else name


def recolour():
    """VIBRANT: the named materials take look.ron's base colour factor (as the game's material_colours do)."""
    colours = look_colours()
    n = 0
    for mat in bpy.data.materials:
        rgb = colours.get(base_name(mat.name))
        if not rgb or not mat.node_tree:
            continue
        nt = mat.node_tree
        bsdf = next((x for x in nt.nodes if x.type == 'BSDF_PRINCIPLED'), None)
        if bsdf is None:
            continue
        inp = bsdf.inputs['Base Color']
        if not inp.links:
            inp.default_value = (*rgb, 1.0)
        else:
            src = inp.links[0].from_socket
            mix = nt.nodes.new('ShaderNodeMix')
            mix.data_type = 'RGBA'
            mix.blend_type = 'MULTIPLY'
            mix.inputs['Factor'].default_value = 1.0
            # the importer's own factor node (if any) is replaced: multiply the texture by the new factor
            node = src.node
            if node.type == 'MIX' and getattr(node, 'blend_type', '') == 'MULTIPLY':
                tex = next((i.links[0].from_socket for i in node.inputs if i.links and i.type == 'RGBA'), src)
            else:
                tex = src
            nt.links.new(tex, mix.inputs['A'])
            mix.inputs['B'].default_value = (*rgb, 1.0)
            nt.links.new(mix.outputs['Result'], inp)
        n += 1
    print(f'material colours: {n} materials', flush=True)


SHOWHOME_FALLBACK = {  # showhome_ground.rs fallback(): ground-blend material -> (base layer, repeat m)
    'M_GND_Asphalt': ('asphalt', 4.0), 'M_GND_Ext_Asphalt': ('asphalt', 4.0), 'M_GND_AsphaltOld': ('asphalt_cracked', 4.0),
    'M_GND_Paving': ('paving_slabs', 2.4), 'M_GND_PavingSage': ('paving_slabs', 2.4),
    'M_GND_PavingClay': ('paving_slabs', 2.4), 'M_GND_Grass': ('grass_lawn', 2.0), 'M_GND_Ext_Grass': ('grass_lawn', 2.0),
    'M_GND_Ext_Paving': ('paving_slabs', 2.4), 'M_GND_Ext_Soil': ('worksite_packed_dirt', 6.0),
    'M_GND_Ext_Tracks': ('worksite_mud_tracks', 6.0), 'M_GND_Ext_TrackedEarth': ('worksite_mud_tracks', 6.0),
    'M_GND_Ext_Gravel': ('gravel', 1.0), 'M_GND_Ext_HaulGravel': ('gravel', 1.0), 'M_GND_GrassFar': ('grass_lawn', 5.0),
    'M_GND_Soil': ('garden_soil', 1.0), 'M_GND_SoilFar': ('garden_soil', 3.0), 'M_GND_Gravel': ('gravel', 1.0),
    'M_GND_Sand': ('construction_sand', 6.0), 'M_GND_Concrete': ('concrete_smooth', 2.0),
    'M_GND_Kerb': ('kerb_concrete', 2.0), 'M_GND_Edging': ('edging_strip', 2.0),
    'M_GND_SteelEdging': ('metal_scaffold_tube', 1.0), 'M_GND_Mulch': ('bark_mulch', 1.0),
    'M_GND_PaintSage': ('fibercement_panel', 2.4), 'M_GND_PaintClay': ('fibercement_panel', 2.4),
}


def place(cam, eye, target, lens=None, hfov=None):
    cam.location = Vector(eye)
    cam.rotation_euler = (Vector(target) - Vector(eye)).to_track_quat('-Z', 'Y').to_euler()
    if hfov:
        cam.data.sensor_fit = 'HORIZONTAL'
        cam.data.angle = math.radians(hfov)
    elif lens:
        cam.data.lens = lens


def shoot(path):
    bpy.context.scene.render.filepath = str(path)
    bpy.ops.render.render(write_still=True)
    print('rendered', path.name, flush=True)


# ---------------------------------------------------------------------------------------------- extraction
def bounds(objs):
    pts = [o.matrix_world @ Vector(c) for o in objs for c in o.bound_box]
    lo = Vector((min(p.x for p in pts), min(p.y for p in pts), min(p.z for p in pts)))
    hi = Vector((max(p.x for p in pts), max(p.y for p in pts), max(p.z for p in pts)))
    return lo, hi


def with_material(prefixes):
    return [o for o in bpy.data.objects if o.type == 'MESH' and any(
        s.material and s.material.name.startswith(prefixes) for s in o.material_slots)]


def worksite_views(bb):
    """Two views of the extension's worksite, found from its own surfaces: the earthworks yard from its south-west
    corner, and the basement parking along its floor."""
    views = {}
    earth = with_material(('M_EXT_EarthDirt', 'M_EXT_EarthSite', 'M_EXT_EarthGravel', 'M_EXT_EarthClay'))
    if earth:
        def area(o):
            lo, hi = bounds([o])
            return (hi.x - lo.x) * (hi.y - lo.y)
        lo, hi = bounds([max(earth, key=area)])  # the biggest open earth surface: the site yard
        c = (lo + hi) / 2
        ex, ey = lo.x + 0.12 * (hi.x - lo.x), lo.y + 0.12 * (hi.y - lo.y)
        views['worksite_yard'] = ((ex, ey, hi.z + 1.7), (c.x, c.y, hi.z + 1.0), 22)
    floor = with_material(('M_EXT_GarageFloor',))
    if floor:
        lo, hi = bounds(floor)
        z = lo.z + 1.7
        if hi.x - lo.x > hi.y - lo.y:
            y = (lo.y + hi.y) / 2
            views['worksite_basement'] = ((lo.x + 4.0, y, z), (hi.x, y, z - 0.4), 20)
        else:
            x = (lo.x + hi.x) / 2
            views['worksite_basement'] = ((x, lo.y + 4.0, z), (x, hi.y, z - 0.4), 20)
    return views


def extraction(views, samples, res):
    src = ROOT / 'assets' / 'maps' / 'extraction' / 'src'
    sys.path.insert(0, str(src))
    import blender_build as bb
    bpy.ops.wm.open_mainfile(filepath=str(ROOT / 'assets' / 'maps' / 'extraction' / 'extraction_static.blend'))
    bb.terrain_object(2)
    bb.showhome_v3(True)
    colls = bb.tree_collections()
    inst = bb.tree_instances(colls)
    cam = bb.setup_world(samples, res)
    table = {}
    for name, (eye, tgt, lens, *rest) in bb.VIEWS.items():
        ex, ey, ez = eye[:3]
        if len(eye) == 3:
            ez = bb.ground_z(ex, ey) + ez
        tz = tgt[2] if len(tgt) > 3 else bb.ground_z(tgt[0], tgt[1]) + tgt[2]
        table[name] = ((ex, ey, ez), (tgt[0], tgt[1], tz), lens, rest[0] if rest else {})
    for name, (eye, tgt, lens) in worksite_views(bb).items():
        table[name] = (eye, tgt, lens, {})
    views = views or ['fields', 'road', 'forest', 'river', 'plant_gate', 'plant_pump', 'cp_gate', 'cp_courtyard',
                      'storage_gate', 'showhome', 'worksite_yard', 'worksite_basement']
    OUT.mkdir(parents=True, exist_ok=True)
    for style in ('original', 'vibrant'):
        restyle(style)
        if style == 'vibrant':
            recolour()
        for name in views:
            if name not in table:
                print('no view', name, flush=True)
                continue
            eye, tgt, lens, opts = table[name]
            bpy.context.scene.view_settings.exposure = opts.get('exposure', 0.0)
            place(cam, eye, tgt, lens=lens)
            bb.set_lod(inst, colls, np.array(eye), near=120.0)
            shoot(OUT / f'extraction_{name}_{style}.jpg')


# ---------------------------------------------------------------------------------------------- showhome full
def camp_centre():
    """A camp on the full map: the first tent and the props round it (the extension's placements)."""
    cat = {p['id']: p for p in json.loads((ASSETS / 'props/catalog.json').read_text(encoding='utf-8'))['props']}
    rows = []
    for f in ('placements.reference.json', 'extension/placements.reference.json'):
        rows += json.loads((ASSETS / 'maps/showhome_v3' / f).read_text(encoding='utf-8'))['instances']
    camp = [r for r in rows if cat.get(r['prop_id'], {}).get('category') == 'camp'
            and r.get('mode', 'all') in ('all', 'extraction')]
    tents = [r for r in camp if r['prop_id'].startswith('tent')] or camp
    t = Vector(tents[0]['position'])
    near = [Vector(r['position']) for r in camp if (Vector(r['position']) - t).length < 12]
    c = sum(near, Vector((0, 0, 0))) / max(len(near), 1)
    return t, c


def flat_view():
    """Inside a finished flat: the laminate floor of a flat-sized room, from one corner to the other."""
    best = None
    for o in with_material(('M_EXT_FloorLaminate',)):
        lo, hi = bounds([o])
        w, d = hi.x - lo.x, hi.y - lo.y
        if 3.5 < w < 16 and 3.5 < d < 16 and (best is None or lo.z > best[0].z):
            best = (lo, hi)
    if best is None:
        return None
    lo, hi = best
    z = hi.z + 1.6
    return (lo.x + 0.5, lo.y + 0.5, z), (hi.x - 0.5, hi.y - 0.5, z - 0.5), 18


def showhome_full(views, samples, res):
    src = ROOT / 'assets' / 'maps' / 'extraction' / 'src'
    sys.path.insert(0, str(src))
    import blender_build as bb
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bb.showhome_v3(True)  # the core, the extension and every placed prop, as the full map places them
    # the standalone map's far field stands round the campus: a plain lawn-coloured ground in its place
    bpy.ops.mesh.primitive_plane_add(size=3000, location=(400, 750, -3.5))  # below the pits and the basement
    ground = bpy.context.object
    m = bpy.data.materials.new('FarField')
    m.use_nodes = True
    bsdf = next(n for n in m.node_tree.nodes if n.type == 'BSDF_PRINCIPLED')
    bsdf.inputs['Base Color'].default_value = (0.24, 0.33, 0.12, 1)
    ground.data.materials.append(m)
    blend = ground_blend_materials(SHOWHOME_FALLBACK)  # drawn from the Showhome arrays in game (the reference)
    layers = array_layers('original', 'maps/showhome')
    for tex, fam in blend.values():
        if fam in layers:
            tex.image = layers[fam]
    cam = bb.setup_world(samples, res)
    table = {}
    # the core street, from the front street (render_final_views.py's street view): the reference
    table['street'] = ((370.0, 677.0, 1.6), (370.0, 647.0, 3.0), 30, {})
    # daylight views of the extension (positions from extension/report.json)
    table['apartment_facades'] = ((384.0, 742.0, 1.7), (372.0, 790.0, 7.0), 22, {})
    table['courtyard_deck'] = ((384.0, 748.0, 1.7), (386.0, 830.0, 4.0), 24, {})
    table['pits_and_heaps'] = ((449.0, 741.0, 1.9), (460.0, 754.0, -1.6), 22, {})
    table['ramp_mouth'] = ((447.0, 836.0, 1.7), (447.0, 866.0, -2.2), 24, {})
    table['parking_deck'] = ((436.0, 812.0, 1.7), (398.0, 815.0, 2.0), 24, {})
    table['estate_garden'] = ((310.0, 679.0, 1.7), (310.0, 660.0, 2.5), 26, {})
    table['basement_by_ramp'] = ((443.0, 888.0, -1.6), (447.0, 866.0, -1.0), 20, {'exposure': 1.0})
    for name, (e, t, lens) in worksite_views(bb).items():
        e = (e[0], e[1], max(e[2], 1.7)) if name == 'worksite_yard' else e
        table[name] = (e, t, lens, {'exposure': 1.2} if name == 'worksite_basement' else {})
    fv = flat_view()
    if fv:
        table['finished_flat'] = (*fv, {'exposure': 2.2})
    tent, centre = camp_centre()
    d = tent - centre
    d = Vector((d.x, d.y, 0)).normalized() if d.length > 0.5 else Vector((1, 0, 0))
    e = centre - d * 2.5 + Vector((0, 0, 1.7))  # inside the camp, across from its tent
    table['camp'] = (tuple(e), (tent.x, tent.y, tent.z + 0.6), 18, {'exposure': 1.6 if tent.z < -1 else 0.0})
    views = views or ['street', 'worksite_yard', 'pits_and_heaps', 'apartment_facades', 'courtyard_deck',
                      'estate_garden', 'ramp_mouth', 'parking_deck', 'basement_by_ramp']
    OUT.mkdir(parents=True, exist_ok=True)
    for style in ('original', 'vibrant'):
        restyle(style)
        if style == 'vibrant':
            recolour()
        for name in views:
            if name not in table:
                print('no view', name, flush=True)
                continue
            e, t, lens, opts = table[name]
            bpy.context.scene.view_settings.exposure = opts.get('exposure', 0.0)
            place(cam, e, t, lens=lens)
            shoot(OUT / f'showhome_full_{name}_{style}.jpg')


# ---------------------------------------------------------------------------------------------- wervik town
TOWN_VIEWS = {  # build_town.py's: (x, y, eye height, heading, pitch, h-fov)
    'town_hall_square': (47.0, 41.0, 1.7, 222.0, 6.0, 90.0),
    'leiestraat': (-64.7, -78.9, 1.7, 255.0, 12.0, 90.0),
    'market_square': (58.0, 198.0, 1.7, 322.0, 5.0, 90.0),
    'church_square': (-68.0, -114.0, 1.7, 290.0, 14.0, 90.0),
}


def array_layers(style, mapdir='maps/wervik'):
    """A ground array's colour layers as in-memory images (original or vibrant), by family name."""
    info = json.loads((ASSETS / mapdir / 'ground_arrays/arrays.json').read_text(encoding='utf-8'))
    folder = 'ground_arrays' if style == 'original' else 'ground_arrays_vibrant'
    src = bpy.data.images.load(str(ASSETS / mapdir / folder / 'albedo_array.png'))
    w, h = src.size
    px = np.empty(w * h * 4, np.float32)
    src.pixels.foreach_get(px)
    px = px.reshape(h, w, 4)
    lh = h // info['colour_rows']
    out = {}
    for name, e in info['materials'].items():
        i = e['index']
        rows = px[h - (i + 1) * lh: h - i * lh]  # Blender's rows run bottom up; the layers stack top down
        im = bpy.data.images.new(f'{style}_{name}', w, lh, alpha=True)
        im.pixels.foreach_set(np.ascontiguousarray(rows).ravel())
        out[name] = im
    bpy.data.images.remove(src)
    return out


def ground_blend_materials(fallback=None):
    """Each ground-blend material (its base layer drawn from the array in game): an image node on world XY / repeat."""
    nodes = {}
    for m in bpy.data.materials:
        raw = m.get('showhome_ground_blend')
        if raw:
            c = json.loads(raw) if isinstance(raw, str) else dict(raw)
        elif fallback and base_name(m.name) in fallback:
            tex, rep = fallback[base_name(m.name)]
            c = dict(base_texture=tex, base_repeat_m=rep)
        else:
            continue
        if m.node_tree:
            for n in list(m.node_tree.nodes):
                if n.type not in ('BSDF_PRINCIPLED', 'OUTPUT_MATERIAL'):
                    m.node_tree.nodes.remove(n)
        m.use_nodes = True
        nt = m.node_tree
        bsdf = next(n for n in nt.nodes if n.type == 'BSDF_PRINCIPLED')
        geo = nt.nodes.new('ShaderNodeNewGeometry')
        scale = nt.nodes.new('ShaderNodeVectorMath')
        scale.operation = 'SCALE'
        scale.inputs['Scale'].default_value = 1.0 / float(c['base_repeat_m'])
        nt.links.new(geo.outputs['Position'], scale.inputs[0])
        tex = nt.nodes.new('ShaderNodeTexImage')
        nt.links.new(scale.outputs['Vector'], tex.inputs['Vector'])
        nt.links.new(tex.outputs['Color'], bsdf.inputs['Base Color'])
        bsdf.inputs['Roughness'].default_value = 0.85
        nodes[m.name] = (tex, c['base_texture'])
    return nodes


def town_height():
    t = json.loads((ASSETS / 'maps/wervik_town/terrain.json').read_text(encoding='utf-8'))
    z = np.frombuffer((ASSETS / 'maps/wervik_town/terrain.bin').read_bytes(), '<f4').reshape(t['ny'], t['nx'])

    def tz(x, y):
        c = min(max((x - t['origin'][0]) / t['cell'], 0), t['nx'] - 1.001)
        r = min(max((y - t['origin'][1]) / t['cell'], 0), t['ny'] - 1.001)
        c0, r0 = int(c), int(r)
        fc, fr = c - c0, r - r0
        return float(z[r0, c0] * (1 - fc) * (1 - fr) + z[r0, c0 + 1] * fc * (1 - fr) + z[r0 + 1, c0] * (1 - fc) * fr
                     + z[r0 + 1, c0 + 1] * fc * fr)
    return tz


def stage(samples, res):
    sc = bpy.context.scene
    sc.render.engine = 'CYCLES'
    sc.cycles.device = 'CPU'
    sc.cycles.samples = samples
    sc.cycles.use_denoising = True
    sc.render.resolution_x, sc.render.resolution_y = res
    sc.render.image_settings.file_format = 'JPEG'
    sc.render.image_settings.quality = 88
    sc.view_settings.view_transform = 'AgX'
    try:
        sc.view_settings.look = 'AgX - Medium Low Contrast'
    except TypeError:
        pass
    w = bpy.data.worlds.new('Sky')
    w.use_nodes = True
    bg = next(n for n in w.node_tree.nodes if n.type == 'BACKGROUND')
    sky = ASSETS / 'maps/showhome_v3/sky/sky_equirect.png'
    if sky.exists():
        te = w.node_tree.nodes.new('ShaderNodeTexEnvironment')
        te.image = bpy.data.images.load(str(sky))
        w.node_tree.links.new(te.outputs['Color'], bg.inputs['Color'])
    bg.inputs['Strength'].default_value = 0.7
    sc.world = w
    sun = bpy.data.lights.new('Sun', 'SUN')
    sun.energy, sun.angle, sun.color = 3.2, math.radians(3), (1.0, 0.86, 0.7)
    so = bpy.data.objects.new('Sun', sun)
    sc.collection.objects.link(so)
    az, el = math.radians(188), math.radians(54)
    d = Vector((math.sin(az) * math.cos(el), math.cos(az) * math.cos(el), math.sin(el)))
    so.rotation_euler = (-d).to_track_quat('-Z', 'Y').to_euler()
    cam = bpy.data.objects.new('Cam', bpy.data.cameras.new('Cam'))
    sc.collection.objects.link(cam)
    sc.camera = cam
    cam.data.clip_start, cam.data.clip_end = 0.05, 3000
    return cam


def wervik_town(views, samples, res):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    for f in ('houses_lod0.glb', 'landmarks.glb', 'ground.glb'):
        bpy.ops.import_scene.gltf(filepath=str(ASSETS / 'maps/wervik_town' / f))
    blend = ground_blend_materials()
    layers = {s: array_layers(s) for s in ('original', 'vibrant')}
    tz = town_height()
    cam = stage(samples, res)
    views = views or list(TOWN_VIEWS)
    OUT.mkdir(parents=True, exist_ok=True)
    for style in ('original', 'vibrant'):
        restyle(style)
        if style == 'vibrant':
            recolour()
        for tex, fam in blend.values():
            if fam in layers[style]:
                tex.image = layers[style][fam]
        for name in views:
            x, y, h, head, pitch, hfov = TOWN_VIEWS[name]
            z = tz(x, y) + h
            cam.location = (x, y, z)
            cam.rotation_euler = (math.radians(90 + pitch), 0, math.radians(-head))
            cam.data.sensor_fit = 'HORIZONTAL'
            cam.data.angle = math.radians(hfov)
            shoot(OUT / f'wervik_{name}_{style}.jpg')


def main():
    views = [v for v in (arg('--views') or '').split(',') if v]
    samples = int(arg('--samples', 16))
    res = (int(arg('--w', 1280)), int(arg('--h', 720)))
    which = arg('--map', 'extraction')
    if which == 'extraction':
        extraction(views, samples, res)
    elif which == 'wervik_town':
        wervik_town(views, samples, res)
    elif which == 'showhome_full':
        showhome_full(views, samples, res)
    else:
        raise SystemExit(f'unknown map {which}')


main()
