"""Demo assembly: a short Wervik street block built only from the kit, rendered for the style check.

  "C:/Program Files/Blender Foundation/Blender 5.2/blender.exe" -b --factory-startup \
      -P assets/maps/wervik/kit/_src/build_demo.py -- [--samples 48] [--res 1600x900] [--views street,...] [--no-render]

Six terraced houses and a corner shop in one row (red, yellow, whitewashed, sooty, rendered and peeling skins;
stepped, spout and pitched gables and cornice roofs; damp strips, boarded and broken windows, an ajar door, a torn
awning), a few houses across the street, the street itself (asphalt with patches, granite kerbs, gutters, concrete
footpath tiles, a setts parking strip, painted markings) and a market-square corner (border-banded large-format
paving, fan-pattern setts, a church-style railing, lamps, bollards, bench, planters, bike rack).
Writes _preview/demo_<view>.png and kit/_demo/wervik_demo.blend. Lighting is the Showhome v3 stage (common.stage:
sun az 188 el 54, warm sky, AgX medium-low contrast), so the renders compare 1:1 with the v3 sheets.
"""
import math
import sys
from pathlib import Path

import bpy
from mathutils import Vector

sys.path.insert(0, str(Path(__file__).resolve().parent))
import kit_common as K  # noqa: E402
import kit_pieces as KP  # noqa: E402
import assemble as A  # noqa: E402

G = K.G
W4, W6 = 6 * G, 9 * G
ROW = [
    dict(width=W4, storeys=2, skin='red_flemish', damp=True, gf=['door', '1w'], uf=['2w'], top='gable_stepped',
         roof='pantile_moss', windows=['sash', 'sash_broken', 'sash'], door='door_front', door_paint='green_faded',
         chimney='left', exposed=['left']),
    dict(width=W6, storeys=3, skin='yellow_flemish', gf=['1w', 'door', '1w'], uf=['3w'], top='cornice', roof='slate',
         windows=['casement', 'casement', 'sash_curtain', 'casement_broken', 'casement', 'casement', 'casement',
                  'sash_curtain', 'casement'],
         door='door_front_red', door_paint='oxblood', dormer='dormer_pitched', chimney='right', downpipe='right',
         lamp=True, lamp_x=3.0),
    dict(width=W4, storeys=2, skin='painted_white', gf=['1w', 'door'], uf=['2w'], top='gable_spout', roof='pantile',
         windows=['boarded', 'sash', 'boarded'], door='door_front_boarded', door_paint='green', frame='green'),
    dict(width=W6, storeys=2, skin='red_soot', damp=True, gf=['carriage', 'door', '1g'], uf=['3w'], top='cornice',
         roof='pantile_moss', windows=['sash', 'sash_broken', 'boarded'], door='door_front', door_paint='oxblood_faded',
         carriage='door_carriage', chimney='left', downpipe='right', dormer='dormer_pitched_broken'),
    dict(width=W4, storeys=3, skin='render_spalled', gf='shop_front_4_broken', awning='shop_awning_4_torn', uf=['2w'],
         top='gable_pitched', roof='slate_moss', windows=['casement_broken', 'casement', 'boarded', 'casement'],
         sign=True, sign_x=.4),
    dict(width=W6, storeys=2, skin='painted_bone_peeling', gf=['1w', 'door', '1w'], uf=['3w'], top='gable_stepped',
         roof='pantile', windows=['sash', 'boarded', 'sash_broken', 'sash', 'sash'], door='door_front_ajar',
         door_paint='oxblood', chimney='right', lamp=True, lamp_x=3.0),
    dict(width=W6, storeys=3, skin='yellow_stained', gf='shop_front_6', awning='shop_awning_6', uf=['3w'], top='hip',
         roof='slate', windows=['sash', 'sash', 'sash_curtain', 'sash', 'casement_broken', 'sash'], sign=True,
         sign_x=.4, chimney='left', door_paint='green',
         side=dict(gf=['shop_front_6_shuttered', '1w'], uf=['3w', '1w'], awning=None)),
]
ACROSS = [
    dict(width=W6, storeys=2, skin='yellow_stretcher', gf=['1w', 'door', '1w'], uf=['3w'], top='cornice', roof='pantile',
         windows=['sash', 'sash', 'boarded'], door='door_front', door_paint='green', exposed=['right']),
    dict(width=W4, storeys=3, skin='red_stretcher', gf=['door', '1w'], uf=['2w'], top='gable_stepped', roof='slate',
         windows=['casement', 'casement_broken'], door='door_front_red', door_paint='oxblood'),
    dict(width=W6, storeys=2, skin='painted_sage', gf=['carriage', 'door', '1g'], uf=['3w'], top='gable_pitched',
         roof='pantile_moss', windows=['sash', 'sash_curtain', 'sash'], carriage='door_shutter_half',
         door='door_front', door_paint='cream'),
    dict(width=W4, storeys=2, skin='render', gf=['1w', 'door'], uf=['2w'], top='gable_spout', roof='pantile',
         windows=['boarded', 'boarded'], door='door_front_boarded', exposed=['left']),
]
VIEWS = {
    'street': ((-4.5, -9.6, 1.7), (24.0, 0.5, 5.0), 22),
    'three_quarter': ((58.0, -21.0, 17.0), (19.0, 3.0, 5.0), 30),
    'aerial': ((78.0, -52.0, 58.0), (30.0, 4.0, 2.0), 32),
    'market_corner': ((53.0, -7.5, 1.7), (36.0, 3.0, 5.0), 22),
}


def ground(B, x_end):
    """Street and square surfaces (piece frame = world)."""
    P = K.Piece('ground', 'ground')
    X0, X1 = -14.0, x_end + 26
    road_z = -.12
    yk, yg, yr = -2.1, -2.25, -2.75   # kerb face, gutter / road edge
    P.box('wv_concrete_tiles', (X0, yk, -.25), (x_end + .03, -.03, 0.0), faces=('+z',))  # meets the plinth face
    P.box('wv_kerb_granite', (X0, yg, -.3), (X1, yk, 0.0), c=.02)
    P.box('wv_gutter_channel', (X0, yr, -.3), (X1, yg, road_z + .005), faces=('+z',))
    P.box('wv_asphalt_patched', (X0, -7.5, -.4), (X0 + 26, yr, road_z), faces=('+z',))
    P.box('wv_asphalt_worn', (X0 + 26, -7.5, -.4), (X1, yr, road_z), faces=('+z',))
    P.box('wv_gutter_channel', (X0, -8.0, -.3), (X1, -7.5, road_z + .005), faces=('+z',))
    P.box('wv_setts_rows_weedy', (X0, -10.2, -.3), (X1, -8.0, road_z + .01), faces=('+z',))
    P.box('wv_kerb_granite', (X0, -10.35, -.3), (X1, -10.2, 0.0), c=.02)
    P.box('wv_concrete_tiles', (X0, -12.4, -.25), (X1, -10.35, 0.0), faces=('+z',))
    # the corner: footpath round the corner shop, then the market square
    P.box('wv_concrete_tiles', (x_end + .03, yk, -.25), (x_end + 2.1, 9.5, 0.0), faces=('+z',))
    P.box('wv_market_slabs', (x_end + 2.1, yk, -.25), (X1, 22.0, 0.0), faces=('+z',))
    P.box('wv_setts_fan', (x_end + 8.4, 3.0, -.25), (x_end + 18.0, 15.0, 0.004), faces=('+z',))
    P.box('wv_concrete_tiles', (X0, 9.5, -.25), (x_end + 2.1, 22.0, 0.0), faces=('+z',))
    P.box('wv_pavers_herringbone', (x_end - 30, 9.6, -.25), (x_end + 2.1, 22.0, 0.003), faces=('+z',))
    P.box('wv_pavers_stretcher', (X0, 22.0, -.25), (X1, 32.0, -.004), faces=('+z',))
    P.box('wv_pavers_stretcher', (X0, -30.0, -.25), (X1, -12.4, -.004), faces=('+z',))
    P.box('wv_concrete_tiles', (X0, 9.0, -.25), (x_end - 30, 22.0, -.002), faces=('+z',))
    B.place(None, (0, 0, 0), piece=P)
    markings(B, X0, X1, road_z)


def decal(P, cell, x, y, z, rot=0.0, scale=1.0):
    """A quad showing one road-marking atlas cell, laid on the road at (x, y) (cell's x along +X by default)."""
    c0, r0, c1, r1 = KP_MARK[cell]
    w, h = (c1 - c0) * scale, (r1 - r0) * scale
    ca, sa = math.cos(math.radians(rot)), math.sin(math.radians(rot))
    pts = []
    uvs = []
    for (u, v), (lx, ly) in (((c0, r1), (-w / 2, -h / 2)), ((c1, r1), (w / 2, -h / 2)), ((c1, r0), (w / 2, h / 2)),
                             ((c0, r0), (-w / 2, h / 2))):
        pts.append((x + lx * ca - ly * sa, y + lx * sa + ly * ca, z))
        uvs.append((u / 4.0, 1 - v / 4.0))
    P.poly('wv_road_markings', pts, uv=uvs, outward=(x, y, z - 1))


KP_MARK = {}


def markings(B, X0, X1, z):
    KP_MARK.update(K.FAMILIES['wv_road_markings']['atlas_cells_m'])
    P = K.Piece('markings', 'ground')
    x = X0 + 1
    while x < X1 - 3:
        decal(P, 'centre_dash_3m', x + 1.5, -5.1, z + .004)
        x += 9.0
    x = X0
    while x < X1:
        decal(P, 'edge_line_4m_tiling', x + 2, -2.95, z + .004)
        x += 4.0
    xe = 37.1
    for k in range(7):  # zebra crossing in front of the square
        decal(P, 'zebra_bar' if k % 3 else 'zebra_bar_worn', xe + 4.0 + k * 1.0, -5.1, z + .005, 0, 2.4)
    decal(P, 'yield_teeth', xe + 1.2, -4.2, z + .004, 90)
    decal(P, 'arrow_straight', 6.0, -6.3, z + .004, -90, 1.6)
    decal(P, 'stop_line', xe + 1.9, -5.1, z + .004, 90, 1.0)
    x = X0
    while x < 20:
        decal(P, 'kerb_line_yellow_tiling', x + 2, -2.33, z + .006, 0, 1.0)
        x += 4.0
    B.place(None, (0, 0, 0), piece=P)


def street_props(B, x_end):
    for x in (2.2, 14.2, 26.2):
        B.place('lamp_post', (x, -1.6, 0), 0)
    for x in (4.0, 20.0):
        B.place('lamp_post', (x, -11.0, 0), 180)
    sq = x_end + 2.1
    for k in range(9):
        B.place('bollard_iron', (sq + .8 + k * 1.6, -1.65, 0), 0)
    B.place('lamp_post', (sq + 6.0, 2.0, 0), 0)
    B.place('lamp_post', (sq + 15.5, 16.0, 0), 0)
    # church-style railing round a small raised green with a plinth (a lost monument)
    cx, cy, s = sq + 13.0, 9.0, 4.0
    for k in range(2):
        B.place('iron_fence_2m', (cx - s / 2 + 2 * k, cy - s / 2, 0), 0)
        B.place('iron_fence_2m', (cx + s / 2 - 2 * k, cy + s / 2, 0), 180)
        B.place('iron_fence_2m', (cx - s / 2, cy + s / 2 - 2 * k, 0), -90)
        B.place('iron_fence_2m', (cx + s / 2, cy - s / 2 + 2 * k, 0), 90)
    for dx in (-1, 1):
        for dy in (-1, 1):
            B.place('iron_fence_post', (cx + dx * s / 2, cy + dy * s / 2, 0), 0)
    P = K.Piece('green', 'ground')
    P.box('soil', (cx - s / 2 + .2, cy - s / 2 + .2, 0), (cx + s / 2 - .2, cy + s / 2 - .2, .22))
    P.box('bluestone', (cx - .6, cy - .6, .22), (cx + .6, cy + .6, 1.0), c=.03)
    P.box('bluestone', (cx - .75, cy - .75, .22), (cx + .75, cy + .75, .4), c=.03)
    B.place(None, (0, 0, 0), piece=P)
    B.place('bench', (cx, cy - s / 2 - 1.6, 0), 180)
    B.place('bench', (sq + 4.0, 7.5, 0), 90)
    for p in ((sq + 1.2, 1.0), (sq + 1.2, 6.0), (cx - 4.0, cy + 4.0)):
        B.place('planter', (p[0], p[1], 0), 0)
    B.place('bike_rack', (x_end + 1.0, 4.5, 0), 90)
    B.place('bollard_stone', (sq + 8.0, 17.0, 0), 0)
    B.place('bollard_stone', (sq + 10.0, 17.0, 0), 0)


def main():
    a = sys.argv[sys.argv.index('--') + 1:] if '--' in sys.argv else []
    samples = int(a[a.index('--samples') + 1]) if '--samples' in a else 48
    rx, ry = (int(v) for v in (a[a.index('--res') + 1] if '--res' in a else '1600x900').split('x'))
    views = a[a.index('--views') + 1].split(',') if '--views' in a else list(VIEWS)
    K.bc.reset_scene()
    B = A.Builder('WV_Demo')
    x = 0.0
    tops = []
    for i, spec in enumerate(ROW):
        hr, top = A.house(B, dict(spec, x0=x), f'R{i + 1}')
        tops.append(top)
        x += spec['width']
    x_end = x + G  # outer face of the corner shop's side facade
    xa = 2.0
    for i, spec in enumerate(ACROSS):
        # far side of the street, facing +Y: the house frame is turned 180 deg about its own origin
        A.house(B, dict(spec, x0=0.0), f'A{i + 1}', loc=(xa + spec['width'], -12.4, 0), yaw=180)
        xa += spec['width']
    ground(B, x_end)
    street_props(B, x_end)
    A.world_uv([o for o in bpy.data.objects if o.type == 'MESH'])
    for o in bpy.data.objects:
        if o.name.startswith('COL_') or o.name.startswith('FOL_'):
            o.hide_render = True
    print('DEMO built', len(B.roots), 'piece instances, x_end', round(x_end, 3), flush=True)
    out_dir = K.KIT / '_demo'
    out_dir.mkdir(exist_ok=True)
    if '--no-render' not in a:
        cam = K.C.stage()
        sc = bpy.context.scene
        sc.cycles.samples = samples
        sc.render.resolution_x, sc.render.resolution_y = rx, ry
        for v in views:
            eye, tgt, lens = VIEWS[v]
            cam.location = eye
            cam.rotation_euler = (Vector(tgt) - Vector(eye)).to_track_quat('-Z', 'Y').to_euler()
            cam.data.type = 'PERSP'
            cam.data.lens = lens
            sc.render.filepath = str(K.KIT / '_preview' / f'demo_{v}.png')
            bpy.ops.render.render(write_still=True)
            print('RENDER', v, flush=True)
    if '--save' in a:
        bpy.ops.wm.save_as_mainfile(filepath=str(out_dir / 'wervik_demo.blend'), compress=True)
    print('DEMO_READY', flush=True)


if __name__ == '__main__':
    main()
