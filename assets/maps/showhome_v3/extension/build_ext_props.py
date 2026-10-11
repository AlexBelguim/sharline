"""Reusable props for the extension rebuild: the footed site fence, worksite equipment, brick pallets and
garden life. Original procedural designs on the extension's painted texture families.

Called from build_extension.build_props() (or: blender -b --factory-startup -P build_ext_props.py -- [--only a,b]).
Each prop goes through build_library.begin / save_prop, so it gets the same catalog entry, convex collision, phys
extras and LOD1 as every library prop. Metres, Z up, front -Y, ground-centre pivot.
"""
import math
import random
import sys
from pathlib import Path

import bpy
from mathutils import Matrix, Vector

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent)]
import common as C  # noqa: E402
import build_library as LIB  # noqa: E402
import ext_common as E  # noqa: E402

P = {}


def mats():
    E.reset()
    P.clear()
    P.update({
        'galv': C.material('ExtGalvanised', 'sheet_metal', 'metal_scaffold_tube', (.9, .93, .95), metal=.8),
        'steel': C.material('ExtSteelHeavy', 'metal_heavy', 'metal_scaffold_tube', (.55, .58, .6), metal=.8),
        'block': E.tm('FenceBlock', 'concrete', 'ext_concrete_stained', (1.05, 1.03, 1.0)),
        'rubber': E.tm('FenceRubberFoot', 'plastic', 'ext_rubber'),
        'tarp': E.tm('SiteTarpBlue', 'fabric', 'ext_tarp_blue'),
        'brick': E.tm('BrickStack', 'brick', 'ext_brick_stack'),
        'pallet': C.material('ExtPalletTimber', 'wood_thin', 'timber_pallets'),
        'plywood': E.tm('FormworkPly', 'wood_thin', 'ext_wood_weathered', (1.25, .78, .55)),
        'orange': E.plain('MixerOrange', 'sheet_metal', (.62, .17, .03), .5),
        'yellow': C.material('ExtPlantYellow', 'sheet_metal', 'metal_painted_yellow', (1, 1, 1)),
        'dark': E.plain('PlantGraphite', 'metal_heavy', (.03, .033, .036), .6),
        'tyre': E.plain('TyreRubber', 'plastic', (.018, .018, .02), .85),
        'black_plastic': E.plain('BlackPlastic', 'plastic', (.02, .021, .022), .7),
        'mortar': E.tm('MortarMix', 'concrete', 'ext_concrete_fresh', (.9, .9, .88)),
        'green_plastic': E.plain('BinGreen', 'plastic', (.03, .11, .05), .6),
        'grey_plastic': E.plain('BinGrey', 'plastic', (.10, .11, .12), .62),
        'white_plastic': E.plain('ChairWhite', 'plastic', (.62, .61, .57), .55),
        'teal_fabric': E.plain('ParasolTeal', 'fabric', (.02, .21, .22), .8),
        'coral_fabric': E.plain('ParasolCoral', 'fabric', (.55, .16, .1), .8),
        'cloth_sand': E.plain('ClothSand', 'fabric', (.38, .28, .18), .85),
        'cloth_blue': E.plain('ClothBlue', 'fabric', (.05, .09, .2), .85),
        'cloth_white': E.plain('ClothWhite', 'fabric', (.6, .58, .52), .85),
        'cloth_red': E.plain('ClothRed', 'fabric', (.4, .06, .05), .85),
        'pool_blue': E.plain('PoolVinyl', 'plastic', (.05, .25, .5), .45),
        'water': E.plain('StagnantWater', 'water', (.05, .08, .045), .08),
        'bbq': E.plain('EnamelBlack', 'sheet_metal', (.015, .016, .018), .38, .2),
        'wood': E.tm('GardenWood', 'wood_thin', 'ext_wood_weathered'),
        'concrete': E.tm('PlantConcrete', 'concrete', 'ext_concrete_stained'),
        'glass_dark': E.plain('LampLens', 'glass', (.2, .22, .2), .2),
        'rubble': E.tm('Rubble', 'concrete', 'ext_concrete_cracked'),
        'brick_rubble': E.tm('BrickRubble', 'brick', 'ext_brick'),
    })


def add(name, lo, hi, mat, root, col=True, bevel=.004, kind='solid', walkable=True):
    return E.box(name, lo, hi, P[mat], root, col=col, bevel=bevel, kind=kind, walkable=walkable)


def tube(name, a, b, r, mat, root, col=False, sides=8):
    return E.tube(name, a, b, r, P[mat], root, sides=sides, col=col)


def lathe(name, profile, mat, root, loc=(0, 0, 0), rot=(0, 0, 0), steps=24):
    ob = C.bc.lathe(name, profile, loc=loc, rot=rot, steps=steps, mat=P[mat])
    C.apply(ob)
    rep = P[mat].get('repeat_m', 1)
    if rep != 1:
        for loop in ob.data.uv_layers[0].data:
            loop.uv /= rep
    ob.parent = root
    return ob


def wheel(name, centre, radius, width, root, axis='X', hub='galv'):
    a = Vector(centre)
    d = Vector((width / 2, 0, 0)) if axis == 'X' else Vector((0, width / 2, 0))
    tube(name + '_Tyre', a - d, a + d, radius, 'tyre', root, sides=14)
    tube(name + '_Hub', a - d * 1.08, a + d * 1.08, radius * .5, hub, root, sides=10)


# ------------------------------------------------------------------------------------------------ fence
PANEL_HALF = 1.70     # legs at +-1.70; the next panel's leg sits in the second hole of this panel's +X foot
FOOT_X = 1.80
PITCH = 3.60


def fence_foot(root, x, kind='concrete', name='Foot'):
    if kind == 'concrete':
        # A tapered precast block with two leg holes.
        verts = [(x - .33, -.11, 0), (x + .33, -.11, 0), (x + .33, .11, 0), (x - .33, .11, 0),
                 (x - .27, -.075, .145), (x + .27, -.075, .145), (x + .27, .075, .145), (x - .27, .075, .145)]
        ob = E.mesh(name, verts, E.BOX_FACES, P['block'], root)
        C.col_mesh(name, verts, E.BOX_FACES, 'concrete', parent=root)
    else:
        verts = [(x - .36, -.13, 0), (x + .36, -.13, 0), (x + .36, .13, 0), (x - .36, .13, 0),
                 (x - .32, -.09, .11), (x + .32, -.09, .11), (x + .32, .09, .11), (x - .32, .09, .11)]
        ob = E.mesh(name, verts, E.BOX_FACES, P['rubber'], root)
        C.col_mesh(name, verts, E.BOX_FACES, 'plastic', parent=root)
        for k in (-1, 1):
            add(name + '_Grip', (x + k * .24 - .03, -.10, .11), (x + k * .24 + .03, .10, .125), 'rubber', root, col=False)
    for hx in (x - .1, x + .1):
        add(name + '_Hole', (hx - .028, -.028, .14 if kind == 'concrete' else .105), (hx + .028, .028, .152 if kind == 'concrete' else .117),
            'dark', root, col=False, bevel=0)
    return ob


def fence_panel(root, tarp=None, lean=0.0):
    """Welded mesh panel on two legs. tarp: None, 'full' or 'torn'. lean tips the panel about the X axis (deg)."""
    T = Matrix.Rotation(math.radians(lean), 4, 'X')
    parts = []
    z0, z1 = .16, 2.04
    for x in (-PANEL_HALF, PANEL_HALF):
        parts.append(tube('Fence_Leg', (x, 0, .02), (x, 0, z1 + .02), .021, 'galv', root))
    for z in (z0, z1):
        parts.append(tube('Fence_Rail', (-PANEL_HALF, 0, z), (PANEL_HALF, 0, z), .019, 'galv', root))
    parts.append(tube('Fence_Stay', (-PANEL_HALF, 0, (z0 + z1) / 2), (PANEL_HALF, 0, (z0 + z1) / 2), .012, 'galv', root, sides=6))
    wires = []
    for k in range(1, 14):
        x = -PANEL_HALF + k * 2 * PANEL_HALF / 14
        wires.append(add('Fence_Wire', (x - .0025, -.0025, z0), (x + .0025, .0025, z1), 'galv', root, col=False, bevel=0))
    for k in range(1, 6):
        z = z0 + k * (z1 - z0) / 6
        wires.append(add('Fence_Wire', (-PANEL_HALF, -.006, z - .0025), (PANEL_HALF, -.001, z + .0025), 'galv', root, col=False, bevel=0))
    parts.extend(wires)
    sheet = None
    if tarp:
        nx, nz = 14, 7
        rng = random.Random(7 if tarp == 'full' else 11)
        verts, faces, keep = [], [], set()
        for j in range(nz + 1):
            for i in range(nx + 1):
                u, v = i / nx, j / nz
                x = -PANEL_HALF + .03 + u * (2 * PANEL_HALF - .06)
                z = .24 + v * 1.76
                sag = .035 * math.sin(math.pi * u) * math.sin(math.pi * v) + rng.uniform(-.012, .012)
                if tarp == 'torn' and v < .55 and u > .55:
                    # The torn corner hangs down and outward.
                    z -= (.55 - v) * .2
                    sag += (u - .55) * .25 * (.55 - v)
                verts.append((x, -.03 - sag, z))
        for j in range(nz):
            for i in range(nx):
                if tarp == 'torn' and (i > 9 and j < 3) and not (i == 10 and j == 2):
                    continue
                a = j * (nx + 1) + i
                faces.append((a, a + 1, a + nx + 2, a + nx + 1))
        sheet = E.mesh('Fence_Tarp', verts, faces, P['tarp'], root, uv=None)
        layer = sheet.data.uv_layers.new(name='UVMap')
        rep = P['tarp']['repeat_m']
        for f in sheet.data.polygons:
            for li in f.loop_indices:
                co = sheet.data.vertices[sheet.data.loops[li].vertex_index].co
                layer.data[li].uv = (co.x / rep, co.z / rep)
        sheet.data.polygons.foreach_set('use_smooth', [True] * len(sheet.data.polygons))
        sheet.modifiers.new('solid', 'SOLIDIFY').thickness = .004
        C.apply(sheet)
        sheet.parent = root
        parts.append(sheet)
        for i in range(0, nx + 1, 2):
            for z in (.26, 1.98):
                if tarp == 'torn' and i > 9 and z < 1:
                    continue
                x = -PANEL_HALF + .03 + i / nx * (2 * PANEL_HALF - .06)
                parts.append(add('Fence_TarpTie', (x - .006, -.035, z - .02), (x + .006, .01, z + .02), 'black_plastic', root, col=False, bevel=0))
    if lean:
        for ob in parts:
            ob.data.transform(T)
            ob.data.update()
    # Collision: legs and rails, and one thin solid sheet in the mesh plane (fabric: the lightest material, for
    # when bullets penetrate) that keeps players out. No player clip: the maps keep invisible walls out.
    for x in (-PANEL_HALF, PANEL_HALF):
        C.col_box('Fence_Leg', (x - .021, -.021, .02), (x + .021, .021, z1 + .02), 'sheet_metal', parent=root)
    for z in (z0, z1):
        C.col_box('Fence_Rail', (-PANEL_HALF, -.019, z - .019), (PANEL_HALF, .019, z + .019), 'sheet_metal', parent=root)
    E.col_oriented('Fence_Mesh', (0, 0, 1.08), (2 * PANEL_HALF, .02, 1.84), 0, 'fabric', root, walkable=False)
    if tarp:
        E.col_oriented('Fence_TarpCol', (0, -.03, 1.12 if tarp == 'full' else 1.45), (2 * PANEL_HALF - .1, .012, 1.7 if tarp == 'full' else 1.0), 0, 'fabric', root)
    return parts


def clamp(root, x, z):
    add('Fence_Clamp', (x - .13, -.03, z - .04), (x + .13, .03, z + .04), 'galv', root, col=False, bevel=.006)
    tube('Fence_ClampBolt', (x, -.045, z), (x, .045, z), .009, 'dark', root)


def site_fence_bay(root, foot='concrete', tarp=None):
    fence_panel(root, tarp)
    fence_foot(root, FOOT_X, foot)
    for z in (.55, 1.8):
        clamp(root, FOOT_X, z)
    root['fence_pitch_m'] = PITCH
    root['next_panel_offset_m'] = [PITCH, 0, 0]
    root['run'] = 'local +X: the next panel centre is 3.6 m along +X; its left leg drops into this foot\'s second hole'


def site_fence_foot(root):
    fence_foot(root, 0, 'concrete')


def site_fence_panel_down(root):
    """A panel blown over and lying flat, legs still on, with its foot tipped beside it."""
    fence_panel(root, None)
    for ob in [o for o in bpy.data.objects if o.parent == root and o.type == 'MESH']:
        ob.data.transform(Matrix.Translation((0, .02, .05)) @ Matrix.Rotation(math.radians(-88), 4, 'X'))
        ob.data.update()
    for co in [o for o in bpy.data.objects if o.name.startswith('COL_')]:
        bpy.data.objects.remove(co, do_unlink=True)
    for x in (-PANEL_HALF, PANEL_HALF):
        C.col_box('Fence_DownLeg', (x - .03, -.02, 0), (x + .03, 2.1, .06), 'sheet_metal', walkable=True, parent=root)
    for y in (.18, 2.05):
        C.col_box('Fence_DownRail', (-PANEL_HALF, y - .025, 0), (PANEL_HALF, y + .025, .05), 'sheet_metal', parent=root)
    fence_foot(root, 2.4, 'concrete')


# ------------------------------------------------------------------------------------------------ bricks
def brick_stack(root, x, y, w, d, h, z0, name):
    ob = add(name, (x - w / 2, y - d / 2, z0), (x + w / 2, y + d / 2, z0 + h), 'brick', root, col='brick', bevel=.006)
    return ob


def pallet_base(root, w=1.2, d=1.0):
    for y in (-d / 2 + .05, 0, d / 2 - .05):
        add('Pallet_Block', (-w / 2, y - .05, 0), (w / 2, y + .05, .1), 'pallet', root, col='wood_thick', bevel=.005)
    for k in range(7):
        x = -w / 2 + .085 + k * (w - .17) / 6
        add('Pallet_Board', (x - .05, -d / 2, .1), (x + .05, d / 2, .122), 'pallet', root, col=False, bevel=.003)
    C.col_box('Pallet_Deck', (-w / 2, -d / 2, .1), (w / 2, d / 2, .122), 'wood_thin', parent=root)


def brick_pallet(root, used=False):
    pallet_base(root)
    if used:
        brick_stack(root, -.3, 0, .58, .92, .52, .122, 'Bricks_Full')
        brick_stack(root, .29, -.23, .56, .44, .3, .122, 'Bricks_Part')
        brick_stack(root, .27, .25, .52, .4, .15, .122, 'Bricks_Low')
        for k, (x, y, yaw) in enumerate(((.55, -.6, 20), (.2, -.62, -8), (-.7, .3, 70))):
            E.oriented_box('Brick_Loose_%d' % k, (x, y, .0325), (.215, .102, .065), yaw, P['brick'], root)
    else:
        brick_stack(root, 0, 0, 1.12, .94, .75, .122, 'Bricks')
        for x in (-.32, .32):
            add('Bricks_Strap', (x - .02, -.48, .12), (x + .02, .48, .875), 'black_plastic', root, col=False, bevel=0)
        add('Bricks_Wrap', (-.565, -.475, .7), (.565, .475, .88), 'glass_dark', root, col=False, bevel=.01)


def mortar_tub(root):
    lathe('Tub', [(0, .02), (.36, .02), (.42, .32), (.4, .33), (.34, .05), (0, .05)], 'black_plastic', root)
    lathe('Tub_Mortar', [(0, .2), (.37, .2), (.37, .21), (0, .21)], 'mortar', root)
    E.oriented_box('Tub_Trowel', (.22, .05, .225), (.26, .1, .008), 25, P['steel'], root)
    tube('Tub_TrowelHandle', (.33, .1, .23), (.45, .14, .28), .015, 'wood', root)
    C.col_box('Tub', (-.42, -.42, 0), (.42, .42, .33), 'plastic', parent=root)


# ------------------------------------------------------------------------------------------------ equipment
def wheelbarrow(root, tipped=False):
    parts = []
    tray = lathe('Barrow_Tray', [(0, 0), (.32, 0), (.42, .3), (.44, .31), (0, .31)], 'green_plastic', root, steps=16)
    tray.data.transform(Matrix.Diagonal((1.0, 1.45, 1.0, 1)))
    tray.data.transform(Matrix.Translation((0, 0, .38)))
    parts.append(tray)
    for x in (-.28, .28):
        parts.append(tube('Barrow_Handle', (x, -.15, .4), (x * 1.1, 1.15, .52), .018, 'dark', root))
        parts.append(tube('Barrow_Leg', (x, .45, .4), (x, .5, 0), .016, 'dark', root))
    parts.append(tube('Barrow_Fork', (-.28, -.15, .4), (0, -.62, .2), .016, 'dark', root))
    parts.append(tube('Barrow_Fork', (.28, -.15, .4), (0, -.62, .2), .016, 'dark', root))
    wheel('Barrow_Wheel', (0, -.62, .2), .2, .09, root)
    if tipped:
        for ob in [o for o in bpy.data.objects if o.parent == root and o.type == 'MESH']:
            ob.data.transform(Matrix.Translation((0, 0, .45)) @ Matrix.Rotation(math.radians(-82), 4, 'Y'))
            ob.data.update()
        E.hull_collision('Barrow', [(-.15, -.9, 0), (.5, -.9, 0), (.5, 1.2, 0), (-.15, 1.2, 0), (-.15, -.9, .9), (.5, -.9, .9),
                                    (.5, 1.2, .9), (-.15, 1.2, .9)], 'plastic', root)
        lathe('Barrow_Spill', [(0, 0), (.35, 0), (.22, .07), (0, .09)], 'mortar', root, loc=(.6, -.2, 0))
    else:
        C.col_box('Barrow', (-.46, -.85, 0), (.46, 1.2, .72), 'plastic', parent=root)


def cement_mixer(root):
    drum = lathe('Mixer_Drum', [(0, -.45), (.22, -.45), (.42, -.12), (.42, .05), (.26, .4), (.2, .42), (.2, .46), (0, .46)],
                 'orange', root, steps=20)
    drum.data.transform(Matrix.Translation((0, 0, 1.0)) @ Matrix.Rotation(math.radians(-35), 4, 'X'))
    lathe('Mixer_DrumMortar', [(0, .3), (.21, .3), (.21, .31), (0, .31)], 'mortar', root).data.transform(
        Matrix.Translation((0, 0, 1.0)) @ Matrix.Rotation(math.radians(-35), 4, 'X'))
    for x in (-.3, .3):
        tube('Mixer_Frame', (x, -.5, 0.08), (x, .1, 1.0), .028, 'dark', root)
        tube('Mixer_Frame', (x, .55, 0.25), (x, .1, 1.0), .028, 'dark', root)
    tube('Mixer_Axle', (-.38, -.5, .2), (.38, -.5, .2), .02, 'dark', root)
    wheel('Mixer_WheelL', (-.42, -.5, .2), .2, .08, root)
    wheel('Mixer_WheelR', (.42, -.5, .2), .2, .08, root)
    add('Mixer_Motor', (-.22, .18, .62), (.22, .5, .9), 'orange', root, col=False, bevel=.02)
    tube('Mixer_Handle', (-.3, .55, .25), (-.3, .95, .55), .022, 'dark', root)
    tube('Mixer_Handle', (.3, .55, .25), (.3, .95, .55), .022, 'dark', root)
    tube('Mixer_HandleBar', (-.3, .95, .55), (.3, .95, .55), .022, 'dark', root)
    tube('Mixer_Tip', (.42, .02, 1.0), (.62, .02, 1.25), .018, 'dark', root)
    E.hull_collision('Mixer', [(-.5, -.75, 0), (.5, -.75, 0), (.5, 1.0, 0), (-.5, 1.0, 0), (-.5, -.75, 1.45), (.5, -.75, 1.45),
                               (.5, 1.0, .95), (-.5, 1.0, .95)], 'metal_heavy', root)


def formwork_stack(root):
    for y in (-.5, 0, .5):
        add('Bearer', (-1.25, y - .04, 0), (1.25, y + .04, .08), 'pallet', root, col='wood_thick', bevel=.004)
    rng = random.Random(5)
    for k in range(8):
        dx, dy, yaw = rng.uniform(-.04, .04), rng.uniform(-.03, .03), rng.uniform(-2.5, 2.5)
        E.oriented_box('Ply_%d' % k, (dx, dy, .08 + .0105 + k * .021), (2.44, 1.22, .021), yaw, P['plywood'], root)
    C.col_box('PlyStack', (-1.25, -.64, .08), (1.25, .64, .26), 'wood_thin', parent=root)
    for x in (-1.0, -.2, .6):
        add('Soldier', (x - .04, .7, 0), (x + .04, .78, .1), 'pallet', root, col=False)


def site_generator(root):
    add('Gen_Skid', (-.9, -.45, 0), (.9, .45, .1), 'dark', root, col='metal_heavy', bevel=.01)
    add('Gen_Body', (-.85, -.42, .1), (.85, .42, 1.1), 'yellow', root, col='sheet_metal', bevel=.03)
    add('Gen_Roof', (-.88, -.45, 1.1), (.88, .45, 1.14), 'yellow', root, col=False, bevel=.01)
    for x in (-.6, -.3, 0, .3):
        add('Gen_Louvre', (x, -.43, .5), (x + .2, -.42, .9), 'dark', root, col=False, bevel=0)
    add('Gen_Panel', (.45, -.435, .35), (.75, -.42, .75), 'dark', root, col=False, bevel=.005)
    tube('Gen_Exhaust', (-.6, .2, 1.14), (-.6, .2, 1.35), .04, 'dark', root)
    tube('Gen_LiftEye', (0, 0, 1.14), (0, 0, 1.28), .03, 'galv', root)
    # A cable coil left on the ground.
    for k in range(3):
        lathe('Gen_CableCoil_%d' % k, [(.17 + k * .02, 0), (.2 + k * .02, 0), (.2 + k * .02, .025), (.17 + k * .02, .025)],
              'black_plastic', root, loc=(1.25, -.15, k * .022))


def light_tower(root):
    add('Tower_Chassis', (-.7, -1.4, .3), (.7, 1.4, .95), 'yellow', root, col='sheet_metal', bevel=.04)
    tube('Tower_Drawbar', (0, -1.4, .45), (0, -2.3, .35), .04, 'dark', root)
    for x in (-.78, .78):
        wheel('Tower_Wheel%s' % ('L' if x < 0 else 'R'), (x, .2, .3), .3, .18, root)
    for k, (x, y) in enumerate(((-.6, -1.2), (.6, -1.2), (-.6, 1.2), (.6, 1.2))):
        tube('Tower_Outrigger', (x, y, .5), (x * 1.9, y * 1.1, .04), .03, 'dark', root)
        add('Tower_Pad', (x * 1.9 - .12, y * 1.1 - .12, 0), (x * 1.9 + .12, y * 1.1 + .12, .03), 'dark', root, col=False)
    tube('Tower_Mast', (0, .9, .95), (0, .9, 6.2), .07, 'galv', root, col=True)
    tube('Tower_Mast2', (0, .9, 3.0), (0, .9, 7.0), .05, 'galv', root)
    add('Tower_Bar', (-.95, .82, 6.95), (.95, .98, 7.05), 'dark', root, col=False)
    for k, x in enumerate((-.7, -.24, .24, .7)):
        E.oriented_box('Tower_Lamp_%d' % k, (x, .78, 6.85), (.36, .14, .28), 0, P['dark'], root, pitch_deg=-25)
        E.oriented_box('Tower_Lens_%d' % k, (x, .705, 6.82), (.3, .01, .22), 0, P['glass_dark'], root, pitch_deg=-25)


def debris_pile(root):
    rng = random.Random(3)
    pts = []
    for k in range(18):
        a = rng.uniform(0, 2 * math.pi)
        r = rng.uniform(.0, 1.1)
        x, y = math.cos(a) * r * 1.2, math.sin(a) * r
        z = max(.05, .55 * (1 - r / 1.2)) * rng.uniform(.7, 1)
        size = (rng.uniform(.25, .55), rng.uniform(.18, .4), rng.uniform(.08, .2))
        mat = 'rubble' if k % 3 else 'brick_rubble'
        E.oriented_box('Debris_%d' % k, (x, y, z - size[2] / 2), size, rng.uniform(0, 180), P[mat], root,
                       pitch_deg=rng.uniform(-20, 20), roll_deg=rng.uniform(-20, 20))
        pts.append((x, y, z))
    heap = [(math.cos(a) * 1.35 * (1.2 if k % 2 else 1), math.sin(a) * 1.1, 0) for k, a in enumerate([i * math.pi / 5 for i in range(10)])]
    heap += [(0, 0, .45), (.3, .2, .4), (-.3, -.1, .4)]
    hull = E.hull_collision('Debris', heap, 'concrete', root)
    vs = [tuple(v.co) for v in hull.data.vertices]
    fs = [tuple(p.vertices) for p in hull.data.polygons]
    E.mesh('Debris_Heap', vs, fs, P['rubble'], root, smooth=60)


# ------------------------------------------------------------------------------------------------ garden life
def bbq_kettle(root):
    lathe('BBQ_Bowl', [(0, .62), (.2, .63), (.29, .7), (.31, .82), (.3, .84), (0, .84)], 'bbq', root)
    lathe('BBQ_Grill', [(0, .835), (.29, .835), (.29, .84), (0, .84)], 'galv', root)
    for k in range(3):
        a = 2 * math.pi * k / 3 + .5
        tube('BBQ_Leg', (math.cos(a) * .2, math.sin(a) * .2, .66), (math.cos(a) * .33, math.sin(a) * .33, 0), .014, 'galv', root)
    lathe('BBQ_AshPan', [(0, .2), (.16, .2), (.16, .24), (0, .24)], 'galv', root)
    lid = lathe('BBQ_Lid', [(0, .0), (.31, 0), (.29, .1), (.2, .2), (0, .23)], 'bbq', root)
    lid.data.transform(Matrix.Translation((.42, .1, .33)) @ Matrix.Rotation(math.radians(-80), 4, 'Y'))
    C.col_box('BBQ', (-.33, -.33, 0), (.33, .33, .85), 'sheet_metal', parent=root)
    C.col_box('BBQ_Lid', (.4, -.22, 0), (.66, .42, .62), 'sheet_metal', parent=root)


def patio_table(root, parasol=True):
    lathe('Table_Top', [(0, .70), (.55, .70), (.55, .74), (0, .74)], 'white_plastic', root, steps=28)
    lathe('Table_Base', [(0, 0), (.24, 0), (.24, .03), (.04, .05), (.035, .70), (0, .70)], 'grey_plastic', root)
    C.col_box('Table', (-.55, -.55, .68), (.55, .55, .74), 'plastic', parent=root)
    C.col_box('Table_Leg', (-.05, -.05, 0), (.05, .05, .7), 'plastic', parent=root)
    if parasol:
        tube('Parasol_Pole', (0, 0, .0), (0, 0, 2.45), .02, 'galv', root)
        canopy = lathe('Parasol_Canopy', [(0, 2.5), (1.25, 2.12), (1.25, 2.1), (0, 2.46)], 'teal_fabric', root, steps=8)
        canopy.data.transform(Matrix.Rotation(math.radians(6), 4, 'X'))
        C.col_box('Parasol', (-1.2, -1.2, 2.1), (1.2, 1.2, 2.5), 'fabric', parent=root)


def patio_chair(root, tipped=False):
    parts = []
    parts.append(add('Chair_Seat', (-.24, -.22, .42), (.24, .22, .46), 'white_plastic', root, col=False, bevel=.03))
    parts.append(E.oriented_box('Chair_Back', (0, .25, .72), (.46, .04, .52), 0, P['white_plastic'], root, pitch_deg=-12))
    for x in (-.21, .21):
        for y in (-.19, .19):
            parts.append(tube('Chair_Leg', (x, y, .42), (x * 1.15, y * 1.2, 0), .02, 'white_plastic', root, sides=6))
        parts.append(tube('Chair_Arm', (x, -.18, .64), (x, .22, .66), .018, 'white_plastic', root, sides=6))
        parts.append(tube('Chair_ArmPost', (x, -.18, .45), (x, -.18, .64), .018, 'white_plastic', root, sides=6))
    if tipped:
        for ob in parts:
            ob.data.transform(Matrix.Translation((0, -.05, .25)) @ Matrix.Rotation(math.radians(95), 4, 'X'))
            ob.data.update()
        C.col_box('Chair', (-.3, -.85, 0), (.3, .3, .5), 'plastic', parent=root)
    else:
        C.col_box('Chair', (-.27, -.27, 0), (.27, .3, .98), 'plastic', parent=root)


def washing_line(root):
    tube('Line_Pole', (0, 0, -.1), (0, 0, 1.85), .025, 'galv', root, col=True)
    ends = []
    for k in range(4):
        a = math.pi / 4 + k * math.pi / 2
        end = (math.cos(a) * 1.35, math.sin(a) * 1.35, 1.65)
        ends.append(end)
        tube('Line_Arm', (0, 0, 1.8), end, .014, 'galv', root)
    for r in (.45, .8, 1.15):
        pts = [(math.cos(math.pi / 4 + k * math.pi / 2) * r, math.sin(math.pi / 4 + k * math.pi / 2) * r, 1.8 - r * .11) for k in range(4)]
        for a, b in zip(pts, pts[1:] + pts[:1]):
            tube('Line_Cord', a, b, .004, 'cloth_white', root, sides=4)
    rng = random.Random(9)
    clothes = [('cloth_blue', .55, .7), ('cloth_white', .7, .5), ('cloth_red', .4, .55), ('cloth_sand', .9, .35), ('cloth_white', .5, .45)]
    for k, (mat, w, h) in enumerate(clothes):
        r = (.8, 1.15, .45, 1.15, .8)[k]
        a0 = math.pi / 4 + (k % 4) * math.pi / 2
        a1 = a0 + math.pi / 2
        p0 = Vector((math.cos(a0) * r, math.sin(a0) * r, 1.8 - r * .11))
        p1 = Vector((math.cos(a1) * r, math.sin(a1) * r, 1.8 - r * .11))
        mid = p0.lerp(p1, rng.uniform(.3, .7))
        d = (p1 - p0).normalized()
        yaw = math.degrees(math.atan2(d.y, d.x))
        E.oriented_box('Line_Cloth_%d' % k, (mid.x, mid.y, mid.z - h / 2), (w, .01, h), yaw, P[mat], root, roll_deg=rng.uniform(-6, 6))


def paddling_pool(root):
    lathe('Pool_Ring', [(.72, .0), (.86, .02), (.9, .1), (.86, .19), (.78, .2), (.72, .15), (.72, .0)], 'pool_blue', root, steps=28)
    lathe('Pool_Floor', [(0, 0), (.8, 0), (.8, .01), (0, .01)], 'pool_blue', root, steps=28)
    lathe('Pool_Water', [(0, .05), (.75, .05), (.75, .055), (0, .055)], 'water', root, steps=28)
    C.col_box('Pool', (-.9, -.9, 0), (.9, .9, .2), 'plastic', parent=root)


def trampoline(root):
    r = 1.7
    steps = 16
    pts = [(math.cos(2 * math.pi * k / steps) * r, math.sin(2 * math.pi * k / steps) * r, .78) for k in range(steps)]
    for a, b in zip(pts, pts[1:] + pts[:1]):
        tube('Tramp_Frame', a, b, .025, 'galv', root, sides=6)
    lathe('Tramp_Mat', [(0, .76), (1.45, .76), (1.45, .765), (0, .765)], 'black_plastic', root, steps=steps)
    lathe('Tramp_Pad', [(1.42, .77), (1.75, .78), (1.75, .8), (1.42, .79)], 'teal_fabric', root, steps=steps)
    for k in range(6):
        a = 2 * math.pi * k / 6
        x, y = math.cos(a) * r, math.sin(a) * r
        tube('Tramp_Leg', (x, y, .78), (x * 1.02, y * 1.02, 0), .022, 'galv', root, sides=6)
    C.col_box('Tramp', (-1.6, -1.6, .7), (1.6, 1.6, .8), 'fabric', parent=root)
    for k in range(6):
        a = 2 * math.pi * k / 6
        x, y = math.cos(a) * r, math.sin(a) * r
        C.col_box('TrampLeg', (x - .03, y - .03, 0), (x + .03, y + .03, .78), 'sheet_metal', parent=root)


def wheelie_bin(root, tipped=False):
    body = [(-.29, -.33, .06), (.29, -.33, .06), (.29, .33, .06), (-.29, .33, .06),
            (-.33, -.38, 1.0), (.33, -.38, 1.0), (.33, .38, 1.0), (-.33, .38, 1.0)]
    parts = [E.mesh('Bin_Body', body, E.BOX_FACES, P['green_plastic' if not tipped else 'grey_plastic'], root)]
    lid = add('Bin_Lid', (-.35, -.42, 1.0), (.35, .4, 1.05), 'green_plastic' if not tipped else 'grey_plastic', root, col=False, bevel=.015)
    parts.append(lid)
    parts.append(tube('Bin_Axle', (-.32, .36, .1), (.32, .36, .1), .015, 'dark', root))
    for x in (-.32, .32):
        parts.append(tube('Bin_Wheel', (x - .03, .36, .1), (x + .03, .36, .1), .1, 'tyre', root, sides=12))
    parts.append(tube('Bin_Handle', (-.25, .42, .98), (.25, .42, .98), .018, 'dark', root))
    if tipped:
        lid.data.transform(Matrix.Translation((0, .4, 1.0)) @ Matrix.Rotation(math.radians(-70), 4, 'X') @ Matrix.Translation((0, -.4, -1.0)))
        for ob in parts:
            ob.data.transform(Matrix.Translation((0, 0, .38)) @ Matrix.Rotation(math.radians(-90), 4, 'X'))
            ob.data.update()
        rng = random.Random(4)
        for k in range(6):
            E.oriented_box('Bin_Rubbish_%d' % k, (rng.uniform(-.55, .55), rng.uniform(1.15, 1.8), .06),
                           (rng.uniform(.15, .35), rng.uniform(.12, .3), rng.uniform(.06, .16)), rng.uniform(0, 90),
                           P[rng.choice(['black_plastic', 'cloth_white', 'grey_plastic'])], root)
        C.col_box('Bin', (-.4, -.15, 0), (.4, 1.1, .8), 'plastic', parent=root)
    else:
        C.col_box('Bin', (-.33, -.4, 0), (.33, .4, 1.05), 'plastic', parent=root)


def suitcase(root, open_=False):
    if not open_:
        add('Case_Shell', (-.24, -.13, .06), (.24, .13, .78), 'cloth_blue', root, col='plastic', bevel=.04)
        add('Case_Handle', (-.08, -.02, .78), (.08, .02, .83), 'dark', root, col=False)
        for x in (-.18, .18):
            tube('Case_Wheel', (x, -.1, .03), (x, -.06, .03), .03, 'tyre', root, sides=8)
        return
    add('Case_Base', (-.36, -.24, 0), (.36, .24, .12), 'cloth_red', root, col='plastic', bevel=.03)
    lid = E.oriented_box('Case_Lid', (0, .32, .2), (.72, .08, .46), 0, P['cloth_red'], root, pitch_deg=-28)
    rng = random.Random(12)
    for k in range(5):
        E.oriented_box('Case_Clothes_%d' % k, (rng.uniform(-.25, .25), rng.uniform(-.15, .12), .14),
                       (rng.uniform(.2, .35), rng.uniform(.18, .3), .06), rng.uniform(-20, 20),
                       P[rng.choice(['cloth_white', 'cloth_sand', 'cloth_blue'])], root)
    for k in range(3):
        E.oriented_box('Case_Spill_%d' % k, (rng.uniform(-.6, .6), rng.uniform(-.65, -.35), .02),
                       (rng.uniform(.25, .45), rng.uniform(.2, .35), .03), rng.uniform(0, 180),
                       P[rng.choice(['cloth_white', 'cloth_sand', 'cloth_blue'])], root)
    C.col_box('Case_Lid', (-.36, .26, 0), (.36, .4, .42), 'plastic', parent=root)


def compost_bin(root):
    lathe('Compost', [(0, 0), (.42, 0), (.32, .9), (0, .9)], 'green_plastic', root, steps=16)
    lathe('Compost_Lid', [(0, .9), (.34, .9), (.3, .98), (0, 1.0)], 'green_plastic', root, steps=16)
    C.col_box('Compost', (-.42, -.42, 0), (.42, .42, 1.0), 'plastic', parent=root)


def loose_pipes(root):
    """Galvanised pipes in a loose low stack, open ends, two strays beside it (loose_material_requests.json)."""
    rng = random.Random(14)
    rows = [(-.3, .045, .045), (-.18, .05, .045), (-.06, .04, .045), (.06, .05, .045), (-.24, .04, .13), (-.1, .045, .13)]
    for k, (y, r, z) in enumerate(rows):
        dx = rng.uniform(-.25, .25)
        a, b = (-1.7 + dx, y, z), (1.7 + dx, y + rng.uniform(-.05, .05), z)
        tube('Pipe_%d' % k, a, b, r, 'galv', root, sides=10)
        lathe('PipeBore_%d' % k, [(0, -.001), (r * .78, -.001), (r * .78, .001), (0, .001)], 'dark', root,
              loc=(a[0] - .003, a[1], a[2]), rot=(0, -90, 0), steps=10)
        lathe('PipeBoreB_%d' % k, [(0, -.001), (r * .78, -.001), (r * .78, .001), (0, .001)], 'dark', root,
              loc=(b[0] + .003, b[1], b[2]), rot=(0, 90, 0), steps=10)
    for k, (x, y, yaw) in enumerate(((.4, .42, 12), (-.6, .52, -7))):
        d = Vector((math.cos(math.radians(yaw)), math.sin(math.radians(yaw)), 0)) * 1.5
        tube('PipeStray_%d' % k, Vector((x, y, .04)) - d, Vector((x, y, .04)) + d, .04, 'galv', root, sides=10)
    C.col_box('Pipes', (-1.95, -.36, 0), (1.95, .02, .18), 'metal_heavy', parent=root)
    C.col_box('PipesStray', (-2.1, .36, 0), (2.0, .62, .08), 'metal_heavy', parent=root)


def loose_boards(root):
    rng = random.Random(15)
    for k in range(9):
        L = rng.choice((3.0, 3.0, 2.4, 1.1, 3.0))
        E.oriented_box('Board_%d' % k, (rng.uniform(-.25, .25), rng.uniform(-.35, .35), .0125 + .026 * (k % 4)),
                       (L, .15, .025), rng.uniform(-6, 6), P['wood'], root)
    for k in range(3):
        E.oriented_box('BoardOffcut_%d' % k, (rng.uniform(-1.2, 1.2), rng.uniform(.45, .62), .0125), (rng.uniform(.4, .9), .15, .025),
                       rng.uniform(0, 180), P['wood'], root)
    C.col_box('Boards', (-1.6, -.5, 0), (1.6, .5, .11), 'wood_thin', parent=root)


def block_offcuts(root):
    rng = random.Random(16)
    pts = []
    for k in range(8):
        size = (rng.choice((.44, .22, .3)), .2, .215)
        x, y = rng.uniform(-.6, .6), rng.uniform(-.5, .5)
        z = size[2] / 2 + (.215 if k > 5 else 0)
        mat = 'brick_rubble' if k % 3 == 0 else 'rubble'
        E.oriented_box('Offcut_%d' % k, (x, y, z), size, rng.uniform(0, 180), P[mat], root, roll_deg=rng.uniform(-8, 8))
        pts += [(x - .3, y - .3, 0), (x + .3, y + .3, z + .12)]
    lo = [min(p[k] for p in pts) for k in range(3)]
    hi = [max(p[k] for p in pts) for k in range(3)]
    C.col_box('Offcuts', (lo[0], lo[1], 0), (hi[0], hi[1], .45), 'concrete', parent=root)


def ticket_machine(root):
    """Car park pay station on a kerb plinth: steel body, sloped hood, dark screen, slot, keypad, card reader; no
    text or logos."""
    add('Ticket_Plinth', (-.36, -.3, 0), (.36, .3, .14), 'concrete', root, bevel=.015)
    add('Ticket_Body', (-.27, -.19, .14), (.27, .2, 1.46), 'steel', root, bevel=.02)
    add('Ticket_Hood', (-.31, -.27, 1.46), (.31, .24, 1.53), 'dark', root, col=False, bevel=.01)
    add('Ticket_Screen', (-.17, -.205, 1.08), (.17, -.19, 1.32), 'glass_dark', root, col=False, bevel=.004)
    add('Ticket_Slot', (-.09, -.21, .93), (.09, -.19, .96), 'black_plastic', root, col=False, bevel=0)
    add('Ticket_Reader', (.11, -.215, .72), (.21, -.19, .86), 'yellow', root, col=False, bevel=.006)
    for i in range(3):
        for j in range(3):
            x, z = -.2 + i * .055, .74 + j * .045
            add('Ticket_Key', (x, -.205, z), (x + .04, -.19, z + .032), 'black_plastic', root, col=False, bevel=.003)
    add('Ticket_Tray', (-.12, -.24, .3), (.12, -.19, .42), 'dark', root, col=False, bevel=.006)
    add('Ticket_Door', (-.25, -.2, .2), (.25, -.19, .6), 'steel', root, col=False, bevel=.006)


def shopping_trolley(root, tipped=False):
    """Wire shopping trolley: tapered basket of rods on a castored chassis, plastic handle grip."""
    parts = []
    top = [(-.28, -.45), (.28, -.45), (.28, .45), (-.28, .45)]
    bot = [(-.22, -.33), (.22, -.33), (.22, .4), (-.22, .4)]
    zt, zb = .98, .5
    for i in range(4):
        a, b = top[i], top[(i + 1) % 4]
        parts.append(tube('Trolley_Rim', (a[0], a[1], zt), (b[0], b[1], zt), .009, 'galv', root))
        a, b = bot[i], bot[(i + 1) % 4]
        parts.append(tube('Trolley_Base', (a[0], a[1], zb), (b[0], b[1], zb), .008, 'galv', root))
        parts.append(tube('Trolley_Post', (bot[i][0], bot[i][1], zb), (top[i][0], top[i][1], zt), .008, 'galv', root))
    for k in range(1, 9):
        t = k / 9
        for side in (0, 1):
            xb, xt = (bot[0][0], top[0][0]) if side == 0 else (bot[1][0], top[1][0])
            yb = bot[0][1] + (bot[3][1] - bot[0][1]) * t
            yt = top[0][1] + (top[3][1] - top[0][1]) * t
            parts.append(tube('Trolley_Wire', (xb, yb, zb), (xt, yt, zt), .004, 'galv', root, sides=5))
    for k in range(1, 6):
        t = k / 6
        xb = bot[0][0] + (bot[1][0] - bot[0][0]) * t
        xt = top[0][0] + (top[1][0] - top[0][0]) * t
        parts.append(tube('Trolley_FrontWire', (xb, bot[0][1], zb), (xt, top[0][1], zt), .004, 'galv', root, sides=5))
        parts.append(tube('Trolley_FloorWire', (xb, bot[0][1], zb), (xb, bot[3][1], zb), .004, 'galv', root, sides=5))
    for z in (.66, .82):
        f = (z - zb) / (zt - zb)
        for i in range(4):
            a = [bot[i][q] + (top[i][q] - bot[i][q]) * f for q in (0, 1)]
            b = [bot[(i + 1) % 4][q] + (top[(i + 1) % 4][q] - bot[(i + 1) % 4][q]) * f for q in (0, 1)]
            parts.append(tube('Trolley_Ring', (a[0], a[1], z), (b[0], b[1], z), .005, 'galv', root, sides=5))
    for x in (-.25, .25):
        parts.append(tube('Trolley_Chassis', (x * .8, -.38, .13), (x, .52, .13), .013, 'galv', root))
        parts.append(tube('Trolley_Upright', (x, .52, .13), (x * 1.08, .5, 1.02), .013, 'galv', root))
    parts.append(tube('Trolley_Handle', (-.3, .52, 1.04), (.3, .52, 1.04), .016, 'grey_plastic', root))
    for x, y in ((-.2, -.36), (.2, -.36), (-.25, .48), (.25, .48)):
        parts.append(tube('Trolley_Fork', (x, y, .13), (x, y, .07), .006, 'galv', root, sides=5))
        parts.append(wheel('Trolley_Caster', (x, y, .045), .045, .03, root, axis='X'))
    if tipped:
        T = Matrix.Translation((0, 0, .3)) @ Matrix.Rotation(math.radians(84), 4, 'Y')
        for ob in list(root.children):
            if ob.type == 'MESH' and not ob.name.startswith('COL_'):
                ob.data.transform(T)
                ob.data.update()
        C.col_box('Trolley', (-.12, -.5, 0), (.98, .55, .62), 'sheet_metal', parent=root, walkable=False)
    else:
        C.col_box('Trolley', (-.3, -.47, .05), (.3, .55, 1.0), 'sheet_metal', parent=root, walkable=False)


def extinguisher_cabinet(root):
    """Wall or column mounted extinguisher cabinet (back at y 0, front -Y): red box, glazed door, extinguisher."""
    red = E.plain('ExtinguisherRed', 'sheet_metal', (.42, .03, .025), .45)
    glass = E.plain('CabinetGlass', 'glass', (.25, .3, .3), .08)
    E.box('Ext_CabinetBack', (-.2, -.02, .9), (.2, 0, 1.65), red, root)
    for x in (-.2, .18):
        E.box('Ext_CabinetSide', (x, -.24, .9), (x + .02, 0, 1.65), red, root)
    for z in (.9, 1.63):
        E.box('Ext_CabinetEnd', (-.2, -.24, z), (.2, 0, z + .02), red, root)
    for lo, hi in (((-.2, -.25, .9), (-.17, -.235, 1.65)), ((.17, -.25, .9), (.2, -.235, 1.65)),
                   ((-.2, -.25, .9), (.2, -.235, .95)), ((-.2, -.25, 1.6), (.2, -.235, 1.65))):
        E.box('Ext_CabinetFrame', lo, hi, red, root)
    E.box('Ext_CabinetGlass', (-.17, -.248, .95), (.17, -.24, 1.6), glass, root)
    can = C.bc.lathe('Ext_Extinguisher', [(0, 0), (.075, 0), (.08, .02), (.08, .5), (.05, .56), (.02, .6), (0, .6)],
                     loc=(0, -.12, .95), steps=16, mat=red)
    C.apply(can)
    can.parent = root
    E.box('Ext_ExtinguisherValve', (-.02, -.14, 1.55), (.06, -.1, 1.6), P['dark'], root)
    C.col_box('Ext_Cabinet', (-.2, -.25, .9), (.2, 0, 1.65), 'sheet_metal', parent=root, walkable=False)


def fire_barrel(root):
    """Steel drum burning rubbish: punched air holes, glowing coals and charred wood showing over the rim."""
    rust = E.plain('BarrelRust', 'metal_heavy', (.09, .045, .025), .75, .3)
    glow = E.plain('BarrelEmbers', 'plastic', (.9, .3, .05), .6)
    pn = next(n for n in glow.node_tree.nodes if n.type == 'BSDF_PRINCIPLED')
    pn.inputs['Emission Color'].default_value = (1, .35, .06, 1)
    pn.inputs['Emission Strength'].default_value = 6
    drum = C.bc.lathe('Barrel_Drum', [(0, 0), (.29, 0), (.29, .03), (.3, .05), (.29, .3), (.3, .31), (.29, .58),
                                      (.3, .6), (.29, .62), (.29, .86), (.28, .88), (.27, .88), (.27, .86), (.27, .02),
                                      (0, .02)], loc=(0, 0, 0), steps=20, mat=rust)
    C.apply(drum)
    drum.parent = root
    for k in range(8):
        a = 2 * math.pi * k / 8
        E.box('Barrel_Hole', (math.cos(a) * .292 - .03, math.sin(a) * .292 - .03, .18), (math.cos(a) * .292 + .03, math.sin(a) * .292 + .03, .26),
              glow, root)
    E.box('Barrel_Coals', (-.24, -.24, .7), (.24, .24, .78), glow, root)
    for k in range(4):
        a = math.radians(30 + 50 * k)
        E.tube('Barrel_Charred', (math.cos(a) * .2, math.sin(a) * .2, .72), (math.cos(a + 2.4) * .16, math.sin(a + 2.4) * .16, .98),
               .025, P['bbq'], root, sides=6)
    C.col_box('Barrel', (-.3, -.3, 0), (.3, .3, .88), 'metal_heavy', parent=root, walkable=False)


def site_container(root, tint=(.32, .62, .4)):
    """20 ft store container (6.06 x 2.44 x 2.59 m, length along X), corrugated walls, door end at +X with locking
    bars, corner castings. One solid collision; the roof is walkable (a raised spot)."""
    L, W, H = 6.06, 2.44, 2.59
    wall = E.tm('ContainerSteel%02d' % int(tint[1] * 100), 'sheet_metal', 'ext_corrugated', tint)
    frame = E.plain('ContainerFrame', 'metal_heavy', (tint[0] * .35, tint[1] * .35, tint[2] * .35), .55, .3)
    for y0, y1 in ((-W / 2, -W / 2 + .03), (W / 2 - .03, W / 2)):
        ob = E.box('Container_Side', (-L / 2 + .08, y0, .12), (L / 2 - .08, y1, H - .1), wall, root)
        ob['part'] = 'container'
    E.box('Container_End', (-L / 2, -W / 2 + .08, .12), (-L / 2 + .03, W / 2 - .08, H - .1), wall, root)
    E.box('Container_Roof', (-L / 2 + .05, -W / 2 + .05, H - .1), (L / 2 - .05, W / 2 - .05, H - .06), frame, root)
    E.box('Container_Floor', (-L / 2, -W / 2, 0), (L / 2, W / 2, .12), frame, root)
    for x in (-L / 2, L / 2 - .16):
        for y in (-W / 2, W / 2 - .16):
            E.box('Container_Post', (x, y, 0), (x + .16, y + .16, H), frame, root)
            for z in (0, H - .12):
                E.box('Container_Casting', (x - .01, y - .01, z), (x + .17, y + .17, z + .12), P['dark'], root)
    for y in (-W / 2, W / 2 - .12):
        E.box('Container_TopRail', (-L / 2, y, H - .12), (L / 2, y + .12, H), frame, root)
        E.box('Container_BottomRail', (-L / 2, y, .0), (L / 2, y + .12, .16), frame, root)
    for k, (y0, y1) in enumerate(((-W / 2 + .1, -.01), (.01, W / 2 - .1))):
        E.box('Container_Door', (L / 2 - .04, y0, .16), (L / 2, y1, H - .14), wall, root)
        for yy in (y0 + .25, y1 - .25):
            E.tube('Container_LockBar', (L / 2 + .03, yy, .25), (L / 2 + .03, yy, H - .22), .018, P['galv'], root, sides=6)
            E.box('Container_LockHandle', (L / 2 + .02, yy - .02, 1.1), (L / 2 + .06, yy + .2, 1.16), P['galv'], root)
    C.col_box('Container', (-L / 2, -W / 2, 0), (L / 2, W / 2, H), 'metal_heavy', parent=root)


def rebar_rack(root):
    """Steel A-frame stock rack, 3 m long, three arm levels each holding a bundle of rust-dark bars."""
    rust = E.plain('RebarRust', 'metal_heavy', (.11, .055, .03), .7, .3)
    for x in (-1.3, 0, 1.3):
        for s_ in (-1, 1):
            tube('Rack_Leg', (x, s_ * .6, 0), (x, s_ * .12, 1.85), .035, 'steel', root)
        tube('Rack_Foot', (x, -.65, .04), (x, .65, .04), .04, 'steel', root)
        for z in (.55, 1.05, 1.55):
            f = (z / 1.85)
            yo = .6 - (.6 - .12) * f
            for s_ in (-1, 1):
                tube('Rack_Arm', (x, s_ * yo, z), (x, s_ * (yo + .32), z + .04), .02, 'steel', root)
    tube('Rack_Spine', (-1.4, 0, 1.85), (1.4, 0, 1.85), .04, 'steel', root)
    rng = random.Random(3)
    for z in (.55, 1.05, 1.55):
        f = z / 1.85
        yo = .6 - (.6 - .12) * f
        for s_ in (-1, 1):
            for k in range(7):
                yy = s_ * (yo + .06 + (k % 4) * .055)
                zz = z + .06 + (k // 4) * .045
                E.tube('Rack_Bar', (-1.9 + rng.uniform(-.2, .2), yy, zz), (1.9 + rng.uniform(-.2, .2), yy, zz), .011, rust, root, sides=5)
    C.col_box('Rack_Frame', (-1.45, -.7, 0), (1.45, .7, .5), 'metal_heavy', parent=root, walkable=False)
    C.col_box('Rack_Bars', (-1.95, -.65, .5), (1.95, .65, 1.75), 'metal_heavy', parent=root, walkable=False)


def rebar_cage(root):
    """A column cage, 4 m long, lying on two timber trestles: eight long bars and stirrups every 0.2 m."""
    rust = E.plain('RebarRust', 'metal_heavy', (.11, .055, .03), .7, .3)
    for x in (-1.4, 1.4):
        add('Cage_Trestle', (x - .12, -.45, 0), (x + .12, .45, .4), 'wood', root, col=False, bevel=.01)
    zc, half = .62, .2
    corners = [(-half, -half), (half, -half), (half, half), (-half, half)]
    for y, z in corners + [(0, -half), (0, half), (-half, 0), (half, 0)]:
        E.tube('Cage_Bar', (-2.0, y, zc + z), (2.0, y, zc + z), .014, rust, root, sides=6)
    for k in range(21):
        x = -2.0 + k * .2
        for i in range(4):
            a, b = corners[i], corners[(i + 1) % 4]
            E.tube('Cage_Stirrup', (x, a[0], zc + a[1]), (x, b[0], zc + b[1]), .007, rust, root, sides=4)
    C.col_box('Cage', (-2.05, -.48, 0), (2.05, .48, .86), 'metal_heavy', parent=root, walkable=False)


def scaffold_bundle(root):
    """Scaffold tubes stacked four layers deep on two bearers, strapped: 3 m x 1.0 m x 0.62 m."""
    for x in (-1.0, 1.0):
        add('Bundle_Bearer', (x - .08, -.55, 0), (x + .08, .55, .1), 'wood', root, col=False, bevel=.008)
    for layer in range(4):
        for k in range(10 - (layer % 2)):
            y = -.45 + k * .1 + (.05 if layer % 2 else 0)
            z = .13 + layer * .12
            tube('Bundle_Tube', (-1.5, y, z), (1.5, y, z), .024, 'galv', root, sides=7)
    for x in (-.6, .6):
        add('Bundle_Strap', (x - .02, -.52, .1), (x + .02, .52, .62), 'black_plastic', root, col=False, bevel=0)
    C.col_box('Bundle', (-1.5, -.55, 0), (1.5, .55, .62), 'metal_heavy', parent=root, walkable=False)


def _rock(name, centre, size, rng, mat, root):
    """One low-poly rock: a convex hull of jittered points on an ellipsoid."""
    import bmesh
    pts = []
    for k in range(14):
        t = rng.uniform(0, 2 * math.pi)
        ph = math.acos(rng.uniform(-.2, 1))
        r = rng.uniform(.75, 1.0)
        pts.append((centre[0] + size[0] * r * math.sin(ph) * math.cos(t), centre[1] + size[1] * r * math.sin(ph) * math.sin(t),
                    centre[2] + size[2] * r * math.cos(ph)))
    pts += [(centre[0] + size[0] * math.cos(a), centre[1] + size[1] * math.sin(a), centre[2] - size[2] * .2)
            for a in [2 * math.pi * k / 6 for k in range(6)]]
    bm = bmesh.new()
    for q in pts:
        bm.verts.new(q)
    bmesh.ops.convex_hull(bm, input=list(bm.verts))
    bmesh.ops.delete(bm, geom=[v for v in bm.verts if not v.link_faces], context='VERTS')
    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    me = bpy.data.meshes.new(name)
    bm.to_mesh(me)
    verts = [tuple(v.co) for v in bm.verts]
    bm.free()
    ob = bpy.data.objects.new(name, me)
    bpy.context.scene.collection.objects.link(ob)
    C.bc.assign(ob, mat)
    me.uv_layers.new(name='UVMap')
    E._uv_box(ob, mat.get('repeat_m', 1))
    ob.parent = root
    E.hull_collision(name, verts, mat['phys'], root, walkable=True)
    return ob


def rock_cluster(root):
    """Three to five weathered rocks dug out of the ground, the largest about 1 m."""
    stone = E.tm('RockStone', 'concrete', 'ext_concrete_stained', (1.0, .95, .86))
    rng = random.Random(11)
    for k, (x, y, sx, sy, sz) in enumerate(((0, 0, .55, .45, .42), (.8, .3, .32, .28, .24), (-.6, .45, .28, .3, .2),
                                            (.2, -.7, .22, .2, .16), (-.4, -.5, .16, .14, .12))):
        _rock('Rock_%d' % k, (x, y, sz * .6), (sx, sy, sz), rng, stone, root)


def rubble_cluster(root):
    """Broken slab lumps with bent rebar stubs, brick halves and a block, around a low dirt pile."""
    conc = E.tm('RubbleConcrete', 'concrete', 'ext_concrete_cracked')
    brick = E.tm('RubbleBrick', 'brick', 'ext_brick')
    rust = E.plain('RebarRust', 'metal_heavy', (.11, .055, .03), .7, .3)
    rng = random.Random(13)
    for k, (x, y, sx, sy, sz) in enumerate(((0, 0, .7, .5, .22), (.9, .4, .45, .35, .18), (-.7, .5, .4, .5, .2), (.3, -.6, .35, .3, .16))):
        ob = _rock('Rubble_%d' % k, (x, y, sz * .5), (sx, sy, sz), rng, conc, root)
        for j in range(2):
            a = rng.uniform(0, 2 * math.pi)
            E.tube('Rubble_Rebar', (x + math.cos(a) * sx * .6, y + math.sin(a) * sy * .6, sz * .6),
                   (x + math.cos(a) * sx * 1.3, y + math.sin(a) * sy * 1.3, sz * .6 + rng.uniform(.1, .35)), .008, rust, root, sides=5)
    for k in range(6):
        x, y = rng.uniform(-1.1, 1.1), rng.uniform(-.9, .9)
        E.oriented_box('Rubble_Brick', (x, y, .05), (.21, .1, .065), rng.uniform(0, 180), brick, root,
                       pitch_deg=rng.uniform(-20, 20), roll_deg=rng.uniform(-20, 20))


def pit_ladder(root):
    """Aluminium extension ladder, 4.0 m, leaning 1.0 m toward its front (-Y) from its feet at the origin."""
    alu = C.material('LadderAlu', 'sheet_metal', None, (.62, .63, .64), rough=.35, metal=.85)
    top = (0, -1.0, 3.85)
    for x in (-.22, .22):
        E.tube('Ladder_Rail', (x, 0, 0), (x, top[1], top[2]), .025, alu, root, sides=6)
        E.box('Ladder_Foot', (x - .04, -.05, 0), (x + .04, .05, .04), P['black_plastic'], root)
    for k in range(13):
        t = (k + .5) / 13
        E.tube('Ladder_Rung', (-.22, top[1] * t, top[2] * t), (.22, top[1] * t, top[2] * t), .015, alu, root, sides=6)
    E.hull_collision('Ladder', [(x, y + dy, z) for x in (-.25, .25) for (y, z) in ((0, 0), top[1:]) for dy in (-.04, .04)],
                     'sheet_metal', root, walkable=False)


def dewatering_pump(root):
    """Skid-mounted diesel dewatering pump with a coiled suction hose and a lay-flat discharge hose."""
    green = E.plain('PumpGreen', 'sheet_metal', (.06, .2, .1), .5, .3)
    hose = E.plain('PumpHose', 'plastic', (.04, .04, .045), .7)
    flat = E.plain('LayFlatHose', 'fabric', (.35, .22, .05), .8)
    add('Pump_Skid', (-.7, -.45, 0), (.7, .45, .12), 'steel', root, col=False, bevel=.01)
    E.box('Pump_Engine', (-.6, -.35, .12), (.15, .35, .75), green, root, bevel=.03)
    E.box('Pump_Body', (.15, -.25, .12), (.65, .25, .55), P['dark'], root)
    lathe('Pump_Volute', [(0, 0), (.2, 0), (.22, .05), (.22, .2), (.2, .25), (0, .25)], 'dark', root, loc=(.55, 0, .4), rot=(0, math.pi / 2, 0))
    for k in range(3):
        r = .35 + k * .04
        for j in range(16):
            a0, a1 = 2 * math.pi * j / 16, 2 * math.pi * (j + 1) / 16
            E.tube('Pump_SuctionCoil', (1.3 + r * math.cos(a0), r * math.sin(a0), .05 + k * .07),
                   (1.3 + r * math.cos(a1), r * math.sin(a1), .05 + k * .07), .045, hose, root, sides=6)
    E.box('Pump_LayFlat', (-2.6, -.08, 0), (-.7, .08, .015), flat, root)
    C.col_box('Pump', (-.7, -.45, 0), (.7, .45, .8), 'metal_heavy', parent=root, walkable=False)


PROPS = {
    'rock_cluster': ('worksite', rock_cluster),
    'rubble_cluster': ('worksite', rubble_cluster),
    'pit_ladder': ('worksite', pit_ladder),
    'dewatering_pump': ('worksite', dewatering_pump),
    'site_container': ('worksite', lambda r: site_container(r, (.32, .62, .4))),
    'site_container_rust': ('worksite', lambda r: site_container(r, (.75, .32, .2))),
    'rebar_rack': ('worksite', rebar_rack),
    'rebar_cage': ('worksite', rebar_cage),
    'scaffold_bundle': ('worksite', scaffold_bundle),
    'ticket_machine': ('street', ticket_machine),
    'wire_trolley': ('clutter', lambda r: shopping_trolley(r, False)),
    'wire_trolley_tipped': ('clutter', lambda r: shopping_trolley(r, True)),
    'extinguisher_cabinet': ('utilities', extinguisher_cabinet),
    'burn_drum': ('clutter', fire_barrel),
    'loose_construction_pipes': ('worksite', loose_pipes),
    'loose_timber_boards': ('worksite', loose_boards),
    'printed_block_offcuts': ('worksite', block_offcuts),
    'site_fence_bay': ('worksite', lambda r: site_fence_bay(r, 'concrete', None)),
    'site_fence_bay_rubber': ('worksite', lambda r: site_fence_bay(r, 'rubber', None)),
    'site_fence_bay_tarp': ('worksite', lambda r: site_fence_bay(r, 'concrete', 'full')),
    'site_fence_bay_tarp_torn': ('worksite', lambda r: site_fence_bay(r, 'rubber', 'torn')),
    'site_fence_foot': ('worksite', site_fence_foot),
    'site_fence_panel_down': ('worksite', site_fence_panel_down),
    'brick_pallet': ('worksite', lambda r: brick_pallet(r, False)),
    'brick_pallet_used': ('worksite', lambda r: brick_pallet(r, True)),
    'mortar_tub': ('worksite', mortar_tub),
    'wheelbarrow': ('worksite', lambda r: wheelbarrow(r, False)),
    'wheelbarrow_tipped': ('worksite', lambda r: wheelbarrow(r, True)),
    'cement_mixer': ('worksite', cement_mixer),
    'formwork_stack': ('worksite', formwork_stack),
    'site_generator': ('worksite', site_generator),
    'light_tower': ('worksite', light_tower),
    'debris_pile': ('worksite', debris_pile),
    'bbq_kettle_grill': ('garden', bbq_kettle),
    'patio_set_parasol': ('garden', lambda r: patio_table(r, True)),
    'patio_chair_slatted': ('garden', lambda r: patio_chair(r, False)),
    'patio_chair_slatted_tipped': ('garden', lambda r: patio_chair(r, True)),
    'washing_line': ('garden', washing_line),
    'paddling_pool_ring': ('garden', paddling_pool),
    'trampoline_round': ('garden', trampoline),
    'wheelie_bin_lidded': ('garden', lambda r: wheelie_bin(r, False)),
    'wheelie_bin_lidded_tipped': ('garden', lambda r: wheelie_bin(r, True)),
    'suitcase_roller': ('clutter', lambda r: suitcase(r, False)),
    'suitcase_roller_open': ('clutter', lambda r: suitcase(r, True)),
    'compost_bin_cone': ('garden', compost_bin),
}
NOTES = ('Original reusable prop for the Showhome v3 extension (worksite and residential row). Rebuild with '
         'extension/build_ext_props.py. Metres, Z-up, ground-centre pivot, front -Y. Extension painted texture '
         'families (extension/textures) and the v2 library; convex collision, UVs, phys extras and LOD1.\n')


def build(only=None, skip_existing=False):
    built = []
    for pid, (category, fn) in PROPS.items():
        if only and pid not in only:
            continue
        if skip_existing and (C.ROOT / 'assets/props' / category / pid / (pid + '.glb')).exists():
            continue
        root = LIB.begin(pid, category)
        mats()
        fn(root)
        LIB.save_prop(root, pid, category, 'original procedural extension prop')
        (C.ROOT / 'assets/props' / category / pid / 'NOTES.md').write_text(NOTES, encoding='utf8')
        built.append(pid)
    return built


if __name__ == '__main__':
    only = set(sys.argv[sys.argv.index('--only') + 1].split(',')) if '--only' in sys.argv else None
    build(only)
