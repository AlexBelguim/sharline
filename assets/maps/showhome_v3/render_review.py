"""Eye-level review set for the Showhome v3 core (before/after sheets). Reads the saved assembled scene only.

  blender -b --factory-startup -P render_review.py -- <out_dir> [--views a,b] [--samples 24] [--res 1280x800]

The same named cameras are used for every pass, so a before and an after set line up shot for shot.
"""
import sys,math
from pathlib import Path
import bpy
from mathutils import Vector
sys.path.insert(0,str(Path(__file__).resolve().parent));import common as C

# name: eye (design metres, 1.7 m eye height unless noted), target, lens mm
VIEWS={
    'street_drive':((370.0,677.5,1.7),(369.0,640.0,2.6),24),
    'drive_west_front':((365.3,656.5,1.7),(356.0,644.5,3.4),24),
    'drive_east_front':((371.4,636.0,1.7),(384.0,646.0,3.4),24),
    'party_seam':((365.4,645.0,1.7),(360.65,645.0,4.2),24),
    'west_garden':((335.0,624.5,1.7),(350.0,642.0,3.0),24),
    'east_garden':((405.0,668.0,1.7),(392.0,650.0,2.6),24),
    'cross_street':((392.0,676.5,1.7),(350.0,677.0,1.6),28),
    'living_room':((357.6,635.2,1.7),(355.0,641.0,1.4),20),
    'kitchen':((351.6,636.0,1.7),(353.5,643.5,1.2),20),
    'upstairs':((354.2,643.6,4.9),(356.0,635.0,4.4),20),
    'hall_stair':((360.0,642.2,1.7),(353.0,644.2,2.6),20),
    'landing':((354.6,643.0,4.9),(359.0,643.6,4.0),20),
    'south_drive':((370.0,630.5,1.7),(370.0,660.0,3.0),24),
    'aerial':((428.0,598.0,62.0),(370.0,646.0,2.0),35),
    'kerb_corner':((362.4,676.2,1.7),(365.8,671.0,.1),28),
    'se_deck':((399.5,630.5,1.7),(392.0,637.5,1.2),24),
    'qa_eave':((346.0,628.5,7.0),(351.0,633.5,6.0),30),
    'qa_garage':((366.0,666.0,5.0),(358.0,660.0,3.5),28),
    'nw_gardener':((344.5,660.5,1.7),(337.0,652.5,1.0),24),
    'street_cars':((360.0,674.6,1.7),(352.0,677.6,.8),28),
    'estate_car':((371.6,638.6,1.7),(368.6,633.5,.9),28),
    'porch':((374.6,646.0,1.7),(379.4,644.8,2.0),24),
    'sw_play':((348.6,623.6,1.7),(339.2,631.0,1.2),22),
    'ne_overgrown':((395.6,666.4,1.7),(403.4,654.6,1.0),22),
    'se_arbour':((396.4,625.6,1.7),(403.2,627.8,1.3),24),
    'nw_vegetable':((345.0,665.0,1.7),(336.5,655.0,1.0),22),
    'plan_all':((370.0,645.0,110.0),(370.0,645.02,0.0),35),
    'seam_drive_close':((363.4,641.2,2.0),(360.65,645.0,3.2),28),
    'seam_garden_close':((346.4,641.6,2.0),(350.35,645.0,3.2),28),
    'seam_east_drive':((376.6,648.6,2.0),(379.35,645.0,3.2),28),
    'gable_corner_close':((363.6,629.4,1.8),(360.65,632.85,3.2),28),
    'side_sw':((366.0,636.0,1.7),(356.0,626.0,1.4),24),
    'side_nw':((366.0,654.0,1.7),(356.0,666.0,1.4),24),
    'side_se':((374.0,636.0,1.7),(384.0,626.0,1.4),24),
    'side_ne':((374.0,654.0,1.7),(384.0,666.0,1.4),24),
    'lockups':((370.0,638.5,1.7),(370.0,625.0,1.3),24),
    'greenhouse_in':((338.4,651.5,1.6),(334.0,651.3,.9),20),
    'downpipe_foot':((362.2,634.6,1.2),(360.72,633.3,.6),30),
    'kitchen_run':((353.3,637.4,1.6),(350.9,644.4,1.2),20),
    'kitchen_sink':((353.6,640.0,1.65),(350.9,642.3,1.0),22),
}
INTERIOR={'living_room','kitchen','upstairs','hall_stair','landing','kitchen_run','kitchen_sink'}
def main():
    args=sys.argv[sys.argv.index('--')+1:] if '--' in sys.argv else []
    out=Path(args[0]) if args else C.HERE/'renders/review'
    names=list(VIEWS)
    if '--views' in args:names=args[args.index('--views')+1].split(',')
    samples=int(args[args.index('--samples')+1]) if '--samples' in args else 24
    res=args[args.index('--res')+1] if '--res' in args else '1280x800'
    blend=args[args.index('--blend')+1] if '--blend' in args else str(C.HERE/'showhome_v3.blend')
    bpy.ops.wm.open_mainfile(filepath=blend,load_ui=False,use_scripts=False)
    for o in bpy.context.scene.objects:
        if o.name.startswith('COL_'):o.hide_render=True
    if '--ground' in args:
        g=C.bc.box('_ReviewGround',(200,200,.02),loc=(370,645,-.011),mat=C.bc.material('_ReviewGround',(.18,.22,.12),.9))
    cam=C.stage();sc=bpy.context.scene;sc.cycles.samples=samples
    sc.render.resolution_x,sc.render.resolution_y=(int(v) for v in res.split('x'))
    for n in names:
        eye,target,lens=VIEWS[n]
        cam.location=eye;cam.rotation_euler=(Vector(target)-Vector(eye)).to_track_quat('-Z','Y').to_euler()
        cam.data.type='PERSP';cam.data.lens=lens
        # The game lights interiors with the unoccluded sky ambient; Cycles bounces far less light indoors, so
        # interior review shots get +1.8 stops to show roughly what a player sees.
        sc.view_settings.exposure=1.8 if n in INTERIOR else 0.0
        sc.render.filepath=str(out/(n+'.png'));out.mkdir(parents=True,exist_ok=True);bpy.ops.render.render(write_still=True)
        print('REVIEW',n,flush=True)
if __name__=='__main__':main()
