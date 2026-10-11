"""Preview sheets for the Wervik materials and kit (called by build_materials.py --sheet, or run directly):

  python assets/maps/wervik/kit/_src/render_sheets.py materials     # Blender swatches (the v3 sheet setup) + flat sheet
  python assets/maps/wervik/kit/_src/render_sheets.py kit           # kit lineup from _preview/kit_thumbs
  python assets/maps/wervik/kit/_src/render_sheets.py style <v3 render> <v3 families sheet>   # side-by-side check

The material swatches use exactly the Showhome v3 family sheet scene (Cycles CPU, sun az 188 el 54 warm white,
camera az 150, 400 x 284 tiles, metre UVs at each family repeat), so the two sheets compare 1:1.
"""
import json
import os
import subprocess
import sys
import tempfile
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

HERE = Path(__file__).resolve().parent
KIT = HERE.parent
TEX = KIT / 'textures'
PREVIEW = KIT / '_preview'
BLENDER = r'C:/Program Files/Blender Foundation/Blender 5.2/blender.exe'
GROUP_ORDER = ['roads', 'facades', 'roofs', 'street']

BLENDER_SCRIPT = r'''
import bpy, bmesh, json, math, sys
from mathutils import Vector
cfg = json.load(open(sys.argv[sys.argv.index('--') + 1]))
sc = bpy.context.scene
sc.render.engine = 'CYCLES'
sc.cycles.device = 'CPU'
sc.cycles.samples = cfg['samples']
sc.cycles.use_denoising = True
sc.render.resolution_x, sc.render.resolution_y = cfg['w'], cfg['h']
sc.render.resolution_percentage = 100
try:
    sc.view_settings.view_transform = 'Standard'
except TypeError:
    pass
sc.render.image_settings.file_format = 'PNG'

def clear():
    for o in list(bpy.data.objects):
        bpy.data.objects.remove(o, do_unlink=True)
    for coll in (bpy.data.meshes, bpy.data.materials, bpy.data.images, bpy.data.lights, bpy.data.cameras):
        for d in list(coll):
            coll.remove(d)

def material(name, tex, rep, alpha=False):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    nt = m.node_tree
    bsdf = next(n for n in nt.nodes if n.type == 'BSDF_PRINCIPLED')
    def img(path, data):
        n = nt.nodes.new('ShaderNodeTexImage')
        n.image = bpy.data.images.load(path)
        n.image.colorspace_settings.is_data = data
        return n
    a = img(tex + '.png', False)
    nm = img(tex + '_normal.png', True)
    orm = img(tex + '_orm.png', True)
    nt.links.new(a.outputs['Color'], bsdf.inputs['Base Color'])
    if alpha:
        nt.links.new(a.outputs['Alpha'], bsdf.inputs['Alpha'])
    nmap = nt.nodes.new('ShaderNodeNormalMap')
    nt.links.new(nm.outputs['Color'], nmap.inputs['Color'])
    nt.links.new(nmap.outputs['Normal'], bsdf.inputs['Normal'])
    sep = nt.nodes.new('ShaderNodeSeparateColor')
    nt.links.new(orm.outputs['Color'], sep.inputs['Color'])
    nt.links.new(sep.outputs[1], bsdf.inputs['Roughness'])
    nt.links.new(sep.outputs[2], bsdf.inputs['Metallic'])
    return m

def box(sx, sy, sz, rep, mat, z0=0.0, v0=0.0):
    """Box with metre UVs per face: U to the right seen from outside, V up (top face: U=x, V=y)."""
    me = bpy.data.meshes.new('b')
    bm = bmesh.new()
    bmesh.ops.create_cube(bm, size=1.0)
    for v in bm.verts:
        v.co = Vector((v.co.x * sx, v.co.y * sy, v.co.z * sz + sz / 2 + z0))
    uv = bm.loops.layers.uv.new('UVMap')
    for f in bm.faces:
        n = f.normal
        for l in f.loops:
            p = l.vert.co
            if abs(n.z) > .5:
                u, v = p.x, p.y * (1 if n.z > 0 else -1)
            elif abs(n.x) > .5:
                u, v = p.y * (1 if n.x > 0 else -1), p.z - z0 + v0
            else:
                u, v = p.x * (-1 if n.y > 0 else 1), p.z - z0 + v0
            l[uv].uv = (u / rep, v / rep)
    bm.to_mesh(me)
    bm.free()
    ob = bpy.data.objects.new('box', me)
    sc.collection.objects.link(ob)
    me.materials.append(mat)
    return ob

def roof(rep, mat):
    me = bpy.data.meshes.new('r')
    bm = bmesh.new()
    w, run, rise = 2.2, 1.6, 1.1
    vs = [bm.verts.new(c) for c in [(-w / 2, -run / 2, 0), (w / 2, -run / 2, 0), (w / 2, run / 2, rise),
                                     (-w / 2, run / 2, rise)]]
    f = bm.faces.new(vs)
    uv = bm.loops.layers.uv.new('UVMap')
    slope = math.hypot(run, rise)
    for l in f.loops:
        p = l.vert.co
        l[uv].uv = (p.x / rep, (p.y + run / 2) / run * slope / rep)
    bm.to_mesh(me)
    bm.free()
    ob = bpy.data.objects.new('roof', me)
    sc.collection.objects.link(ob)
    me.materials.append(mat)
    return ob

for job in cfg['jobs']:
    clear()
    world = bpy.data.worlds.new('w') if not bpy.data.worlds else bpy.data.worlds[0]
    sc.world = world
    world.use_nodes = True
    bg = next(n for n in world.node_tree.nodes if n.type == 'BACKGROUND')
    bg.inputs['Color'].default_value = (0.52, 0.6, 0.75, 1)
    bg.inputs['Strength'].default_value = 0.55
    sun = bpy.data.objects.new('sun', bpy.data.lights.new('sun', 'SUN'))
    sun.data.energy = 3.6
    sun.data.color = (1.0, 0.93, 0.82)
    sun.data.angle = math.radians(1.5)
    az, el = math.radians(188), math.radians(54)
    to_sun = Vector((math.sin(az) * math.cos(el), math.cos(az) * math.cos(el), math.sin(el)))
    sun.rotation_euler = to_sun.to_track_quat('Z', 'Y').to_euler()
    sc.collection.objects.link(sun)
    gm = bpy.data.materials.new('ground')
    gm.use_nodes = True
    gb = next(n for n in gm.node_tree.nodes if n.type == 'BSDF_PRINCIPLED')
    gb.inputs['Base Color'].default_value = (0.32, 0.3, 0.28, 1)
    gb.inputs['Roughness'].default_value = 0.9
    box(12, 12, .02, 1, gm, -.02)
    mat = material(job['name'], job['tex'], job['repeat'], job.get('alpha', False))
    if job['kind'] == 'wall':
        box(1.8, .5, 1.9, job['repeat'], mat, 0, job.get('v0', 0.0))
        target, dist, elev = Vector((0, 0, .9)), 4.3, 16
    elif job['kind'] == 'roof':
        roof(job['repeat'], mat)
        target, dist, elev = Vector((0, 0, .55)), 4.6, 28
    elif job['kind'] == 'decal':
        under = material('under', job['under'], 6.0)
        box(2.6, 2.6, .12, 6.0, under)
        b = box(2.6, 2.6, .002, job['repeat'] * .5, mat, .126)
        target, dist, elev = Vector((0, 0, .1)), 4.6, 42
    else:
        box(2.6, 2.6, .12, job['repeat'], mat)
        target, dist, elev = Vector((0, 0, .1)), 4.6, 42
    cam = bpy.data.objects.new('cam', bpy.data.cameras.new('cam'))
    cam.data.lens = 50
    caz = math.radians(cfg['cam_az'])
    ce = math.radians(elev)
    cam.location = target + dist * Vector((math.sin(caz) * math.cos(ce), math.cos(caz) * math.cos(ce), math.sin(ce)))
    cam.rotation_euler = (target - cam.location).to_track_quat('-Z', 'Y').to_euler()
    sc.collection.objects.link(cam)
    sc.camera = cam
    sc.render.filepath = job['out']
    bpy.ops.render.render(write_still=True)
'''


def font(size):
    try:
        return ImageFont.load_default(size=size)
    except TypeError:
        return ImageFont.load_default()


def manifest():
    return json.loads((TEX / 'manifest.json').read_text(encoding='utf-8'))['materials']


def kind_of(name, e):
    if e.get('alpha'):
        return 'decal'
    if e['group'] == 'roofs' and not name.startswith('wv_zinc'):
        return 'roof'
    if e['group'] == 'roads':
        return 'floor'
    return 'wall'


def materials(names=None, samples=40):
    man = manifest()
    names = [n for n in (names or man) if n in man]
    names.sort(key=lambda n: (GROUP_ORDER.index(man[n]['group']), list(man).index(n)))
    tmp = Path(tempfile.gettempdir()) / 'wervik_material_sheet'
    tmp.mkdir(exist_ok=True)
    jobs = []
    for n in names:
        e = man[n]
        j = dict(name=n, tex=str(TEX / n), repeat=e['repeat_m'], kind=kind_of(n, e), out=str(tmp / f'{n}.png'))
        if j['kind'] == 'decal':
            j.update(alpha=True, under=str(TEX / 'wv_asphalt_worn'))
        if e.get('tiling') == 'u_only':
            j['v0'] = .45   # damp strips: show them above a 0.45 m plinth line, as on a wall
        jobs.append(j)
    redo = set(filter(None, os.environ.get('WV_SHEET_REDO', '').split(',')))
    todo = [j for j in jobs if j['name'] in redo or not Path(j['out']).exists()] if os.environ.get('WV_SHEET_REUSE')         else jobs
    cfg = dict(jobs=todo, w=400, h=284, samples=samples, cam_az=150)
    (tmp / 'cfg.json').write_text(json.dumps(cfg), encoding='utf-8')
    (tmp / 'sheet.py').write_text(BLENDER_SCRIPT, encoding='utf-8')
    subprocess.run([BLENDER, '-b', '--factory-startup', '-P', str(tmp / 'sheet.py'), '--', str(tmp / 'cfg.json')],
                   check=True, stdout=subprocess.DEVNULL)
    cols, tw, th, lab = 5, 400, 284, 24
    rows = []
    for g in GROUP_ORDER:
        gn = [n for n in names if man[n]['group'] == g]
        for i in range(0, len(gn), cols):
            rows.append((g if i == 0 else None, gn[i:i + cols]))
    head = 30
    sheet = Image.new('RGB', (cols * tw, 34 + sum(th + lab + (head if g else 0) for g, _ in rows)), (28, 31, 35))
    d = ImageDraw.Draw(sheet)
    d.text((10, 8), 'Wervik town material families | Cycles, albedo + normal + ORM roughness | sun az 188 el 54 warm '
           'white | metre UVs at each family repeat (the Showhome v3 sheet setup)', fill=(236, 227, 210), font=font(15))
    y = 34
    for g, rn in rows:
        if g:
            d.text((10, y + 6), g.upper(), fill=(214, 180, 120), font=font(17))
            y += head
        for i, n in enumerate(rn):
            x = i * tw
            sheet.paste(Image.open(tmp / f'{n}.png').convert('RGB'), (x, y + lab))
            e = man[n]
            d.text((x + 8, y + 4), n, fill=(240, 232, 214), font=font(15))
            d.text((x + tw - 8, y + 7), f"{e['repeat_m']:g} m | {e['height_range_m'] * 1000:g} mm",
                   fill=(170, 176, 182), font=font(12), anchor='ra')
        y += th + lab
    PREVIEW.mkdir(exist_ok=True)
    sheet.save(PREVIEW / 'materials_sheet.png', optimize=True)
    flat(names, man)
    print('sheets written', flush=True)


def flat(names, man):
    """Flat contact sheet: each family's albedo 2 x 2 wrapped, under a grey test light from its normal map."""
    import numpy as np
    t, cols = 256, 6
    rows = (len(names) + cols - 1) // cols
    sheet = Image.new('RGB', (cols * t, 30 + rows * (t + 34)), (28, 31, 35))
    d = ImageDraw.Draw(sheet)
    d.text((8, 8), 'Wervik material families | albedo 2 x 2 wrap lit by its own normal map (test light) | '
           'name, repeat, relief', fill=(236, 227, 210), font=font(14))
    light = np.array([-.35, .55, .76])
    light /= np.linalg.norm(light)
    for i, n in enumerate(names):
        im = Image.open(TEX / f'{n}.png')
        if im.mode == 'RGBA':
            im = Image.alpha_composite(Image.new('RGBA', im.size, (70, 68, 72, 255)), im)
        a = np.asarray(im.convert('RGB'), np.float32) / 255
        nrm = np.asarray(Image.open(TEX / f'{n}_normal.png').convert('RGB'), np.float32) / 255 * 2 - 1
        lit = np.clip(a * (.35 + .8 * np.clip(nrm @ light, 0, 1)[..., None]), 0, 1)
        lit = np.concatenate([np.concatenate([lit, lit], 1)] * 2, 0)
        tile = Image.fromarray((lit * 255).astype(np.uint8)).resize((t, t), Image.Resampling.LANCZOS)
        x, y = (i % cols) * t, 30 + (i // cols) * (t + 34)
        sheet.paste(tile, (x, y + 34))
        e = man[n]
        d.text((x + 4, y + 3), n, fill=(240, 232, 214), font=font(13))
        d.text((x + 4, y + 18), f"{e['repeat_m']:g} m, {e['height_range_m'] * 1000:g} mm, {e['group']}"
               + (', V strip' if e.get('tiling') == 'u_only' else ''), fill=(160, 166, 172), font=font(11))
    sheet.save(PREVIEW / 'materials_flat.jpg', quality=90)


def kit_sheet():
    man = json.loads((KIT / 'pieces/kit_manifest.json').read_text(encoding='utf-8'))['pieces']
    thumbs = PREVIEW / 'kit_thumbs'
    order = ['walls', 'corners', 'windows', 'doors', 'shop', 'gables', 'roofs', 'details', 'street']
    names = sorted(man, key=lambda n: (order.index(man[n]['category']), list(man).index(n)))
    t, cols = 240, 8
    rows = []
    for c in order:
        cn = [n for n in names if man[n]['category'] == c]
        for i in range(0, len(cn), cols):
            rows.append((c if i == 0 else None, cn[i:i + cols]))
    lab, head = 30, 26
    sheet = Image.new('RGB', (cols * t, 36 + sum(t + lab + (head if c else 0) for c, _ in rows)), (28, 31, 35))
    d = ImageDraw.Draw(sheet)
    d.text((10, 10), f'Wervik modular facade kit: {len(names)} pieces | grid {0.675} m x 0.075 m courses | front -Y | '
           'COL_ volumes per piece | default skin red Flemish bond', fill=(236, 227, 210), font=font(15))
    y = 36
    for c, rn in rows:
        if c:
            d.text((10, y + 4), c.upper(), fill=(214, 180, 120), font=font(16))
            y += head
        for i, n in enumerate(rn):
            x = i * t
            p = thumbs / f'{n}.png'
            if p.exists():
                sheet.paste(Image.open(p).convert('RGB').resize((t, t), Image.Resampling.LANCZOS), (x, y + lab))
            e = man[n]
            d.text((x + 4, y + 2), n, fill=(240, 232, 214), font=font(13))
            sx, sy, sz = e['size_m']
            d.text((x + 4, y + 16), f"{sx:g} x {sz:g} m | {e['triangles']} tris | {e['collision_volumes']} COL",
                   fill=(160, 166, 172), font=font(11))
        y += t + lab
    sheet.save(PREVIEW / 'kit_lineup.png', optimize=True)
    print('kit sheet', PREVIEW / 'kit_lineup.png', flush=True)


def style(v3_render, v3_sheet):
    """Side by side: Wervik demo renders next to Showhome v3 renders and sheets, same lighting setups."""
    W = 1600

    def fit(p, w):
        im = Image.open(p).convert('RGB')
        return im.resize((w, round(im.height * w / im.width)), Image.Resampling.LANCZOS)
    half = W // 2 - 6
    a = fit(PREVIEW / 'demo_street.png', half)
    b = fit(v3_render, half)
    hh = max(a.height, b.height)
    c = fit(PREVIEW / 'materials_sheet.png', half)
    e = fit(v3_sheet, half)
    hh2 = max(c.height, e.height)
    q = fit(PREVIEW / 'demo_three_quarter.png', half)
    r = fit(PREVIEW / 'demo_market_corner.png', half)
    hh3 = max(q.height, r.height)
    out = Image.new('RGB', (W, 40 + 30 + hh + 30 + hh3 + 30 + hh2 + 12), (28, 31, 35))
    d = ImageDraw.Draw(out)
    d.text((10, 10), 'Style match: Wervik kit (left) next to Showhome v3 (right). Same sun (az 188, el 54), sky and AgX '
           'look for scenes; same Cycles swatch setup for the material sheets.', fill=(236, 227, 210), font=font(16))
    y = 40
    d.text((10, y + 6), 'Wervik demo, street level (kit pieces + town families only)', fill=(214, 180, 120), font=font(14))
    d.text((W // 2 + 6, y + 6), 'Showhome v3 core render (branch worktree-agent-a9edf02d...)', fill=(214, 180, 120),
           font=font(14))
    y += 30
    out.paste(a, (0, y))
    out.paste(b, (W // 2 + 6, y))
    y += hh + 30
    d.text((10, y - 24), 'Wervik three-quarter and market corner', fill=(214, 180, 120), font=font(14))
    out.paste(q, (0, y))
    out.paste(r, (W // 2 + 6, y))
    y += hh3 + 30
    d.text((10, y - 24), 'Wervik material families (swatches)', fill=(214, 180, 120), font=font(14))
    d.text((W // 2 + 6, y - 24), 'Showhome v3 material families (v3_families_sheet.png)', fill=(214, 180, 120),
           font=font(14))
    out.paste(c, (0, y))
    out.paste(e, (W // 2 + 6, y))
    out.save(PREVIEW / 'style_match_vs_showhome_v3.png', optimize=True)
    print('style sheet written', flush=True)


def main(names=None):
    materials(names)


if __name__ == '__main__':
    cmd = sys.argv[1] if len(sys.argv) > 1 else 'materials'
    if cmd == 'materials':
        materials([a for a in sys.argv[2:]] or None)
    elif cmd == 'kit':
        kit_sheet()
    elif cmd == 'style':
        style(sys.argv[2], sys.argv[3])
