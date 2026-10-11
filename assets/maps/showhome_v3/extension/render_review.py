"""Eye-level review renders of the extension, for before/after sheets (Cycles on the CPU, no GPU flag needed).

  blender -b --factory-startup -P extension/render_review.py -- --blend <extension.blend> --out <dir>
          [--views name,name] [--samples 16] [--res 1280x720] [--no-context]

Opens a saved extension scene (the builder's extension.blend, props included), adds the TDM core as read-only
context, the project sun/sky, and renders the named views. Views are design-frame (x east, y north, z up) eye and
target points; eye height 1.7 m unless the view says otherwise. Writes <out>/<view>.png. Never saves the blend.
"""
import sys
from pathlib import Path

import bpy
from mathutils import Vector

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent)]
import common as C  # noqa: E402

E = 1.7
VIEWS = {
    # The three houses on the other side of the street.
    'h_street_row': ((356, 676.5, E), (372, 702, 3.2)),
    'h_street_west': ((352, 682.6, E), (342, 698, 2.8)),
    'h_street_east': ((388, 682.6, E), (398, 698, 2.8)),
    'h_boundary': ((357, 683.6, E), (357.4, 726, 1.4)),
    'h_garden_west': ((335.5, 709, E), (349, 724, 2.6)),
    'h_garden_middle': ((379.5, 709, E), (366, 724, 2.6)),
    'h_garden_east': ((387, 709, E), (401, 724, 2.6)),
    'h_side_wall': ((354.6, 690.0, E), (349.0, 698.0, 3.4)),
    'h_side_middle': ((360.6, 690.0, E), (365.0, 698.0, 3.4)),
    'h_window_inside': ((341.0, 694.0, 1.6), (349.5, 699.0, 1.0)),
    'h_upstairs': ((342.6, 693.6, 3.2 + E), (339.0, 698.6, 3.8)),
    'h_back_lane': ((370, 733, E), (370, 712, 2.5)),
    'h_rear_aerial': ((372, 748, 16), (370, 708, 0)),
    # The worksite ring.
    'w_fence_south': ((327, 731.5, E), (360, 735.5, .8)),
    'w_fence_corner': ((305.5, 742, E), (312, 768, .8)),
    'w_fence_east': ((484.5, 760, E), (480, 792, .8)),
    'w_entrance': ((447, 722, E), (447, 760, 1.5)),
    'w_yard': ((337, 764, E), (318, 778, 0)),
    'w_ground_frames': ((392, 742, E), (372, 768, .5)),
    'w_foundation': ((428, 832, 2.2), (410, 856, -2.5)),
    'w_north_yard': ((440, 893, E), (455, 875, 1)),
    'w_courtyard': ((388, 812, E), (372, 835, 1.5)),
    'w_fence_close': ((321.5, 733.2, E), (329.5, 735.6, .7)),
    'w_park': ((414.2, 687.6, E), (428, 710, 1.6)),
    'w_park_wall': ((421.0, 717.5, E), (419.5, 729.6, 1.1)),
    'w_finished_building': ((382, 741, E), (366, 770, 6.5)),
    'w_partial_building': ((440, 792, E), (423, 782, 5.0)),
    'w_cabin_stairs': ((451.5, 861.0, 2.4), (455.4, 868.6, 2.9)),
    'w_excavation': ((466.4, 775.6, 3.0), (459.0, 757.0, 0.0)),
    'w_footing': ((340.5, 857.0, 3.2), (331.0, 855.0, -1.2)),
    'w_deck_paving': ((377.5, 801.0, E), (387.0, 812.0, 0.0)),
    'w_b0_entrance': ((385.0, 763.0, E), (372.5, 754.4, .8)),
    'w_courtyard_worn': ((386.0, 833.0, E), (384.0, 858.0, 0.0)),
    'w_plaza_worn': ((395.2, 807.4, E), (412.0, 830.0, 0.0)),
    'w_park_entrance': ((417.6, 680.4, E), (417.4, 694.0, .3)),
    # The basement parking.
    'b_lane_north': ((384, 770, -1.6), (384, 812, -1.7)),
    'b_west_bays': ((341.5, 758, -1.6), (360, 773, -2.6)),
    'b_lift_lamp': ((409, 766, -1.6), (415, 761, -.7)),
    'b_east_wing': ((432, 790, -1.6), (446, 832, -2.2)),
    'b_ramp_foot': ((447, 884, -1.6), (447, 862, -1.2)),
    'b_south_strip': ((345, 747.5, -1.6), (380, 748, -2.2)),
}
GROUPS = {
    'houses': [k for k in VIEWS if k.startswith('h_')],
    'worksite': [k for k in VIEWS if k.startswith('w_')],
    'basement': [k for k in VIEWS if k.startswith('b_')],
}


def arg(name, default=None):
    return sys.argv[sys.argv.index(name) + 1] if name in sys.argv else default


def context_scene():
    path = HERE.parent / 'showhome_v3.blend'
    with bpy.data.libraries.load(str(path), link=False) as (src, dst):
        dst.objects = [n for n in src.objects if not n.startswith(('COL_', 'V3_', 'site_mesh_panel_', 'concrete_barrier_'))]
    for ob in dst.objects:
        if ob and ob.type in ('MESH', 'EMPTY') and not ob.users_collection:
            bpy.context.scene.collection.objects.link(ob)


def relink_missing_images():
    # The house kit's interior maps live in an untracked source cache; the same files are in the original kit.
    import os
    for im in bpy.data.images:
        if im.source == 'FILE' and not os.path.exists(bpy.path.abspath(im.filepath)):
            alt = C.ROOT / 'assets/maps/showhome/kit/textures' / Path(im.filepath.replace('\\', '/')).name
            if alt.exists():
                im.filepath = str(alt)
                im.reload()


def main():
    bpy.ops.wm.open_mainfile(filepath=str(Path(arg('--blend')).resolve()))
    relink_missing_images()
    for ob in bpy.data.objects:
        if ob.name.startswith('COL_'):
            ob.hide_render = True
        if ob.type == 'LIGHT' and ob.name.startswith('V3_'):
            bpy.data.objects.remove(ob, do_unlink=True)
    if '--no-context' not in sys.argv:
        context_scene()
    cam = C.stage()
    sc = bpy.context.scene
    sc.cycles.samples = int(arg('--samples', 16))
    sc.cycles.device = 'CPU'
    w, h = (int(v) for v in arg('--res', '1280x720').split('x'))
    sc.render.resolution_x, sc.render.resolution_y = w, h
    out = Path(arg('--out')).resolve()
    names = arg('--views', 'houses,worksite,basement').split(',')
    chosen = []
    for n in names:
        chosen.extend(GROUPS.get(n, [n]))
    bg = next(n for n in sc.world.node_tree.nodes if n.type == 'BACKGROUND')
    outdoor = bg.inputs['Strength'].default_value
    for name in chosen:
        eye, target = VIEWS[name]
        # Indoors the game swaps the sky ambient for 0.12 of it (interiors.ron). Approximate that in Cycles with
        # fast GI: indirect rays that travel past 3 m see the (dimmed) sky, so covered space gets a flat fill.
        indoor = name.startswith('b_')
        sc.cycles.use_fast_gi = indoor
        if indoor:
            sc.world.light_settings.distance = 3.0
        bg.inputs['Strength'].default_value = outdoor * (.12 * 6 if indoor else 1)
        cam.location = eye
        cam.rotation_euler = (Vector(target) - cam.location).to_track_quat('-Z', 'Y').to_euler()
        cam.data.type = 'PERSP'
        cam.data.lens = 22 if name.startswith('b_') else 26
        sc.render.filepath = str(out / f'{name}.png')
        out.mkdir(parents=True, exist_ok=True)
        bpy.ops.render.render(write_still=True)
        print('REVIEW', name, flush=True)


if __name__ == '__main__':
    main()
