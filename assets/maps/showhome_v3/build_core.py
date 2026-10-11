"""Phase 1 core: ground kit, edges, street markings, foliage, boundary and the starter instances.
Run after build_library.py and build_houses.py:  blender -b --factory-startup -P build_core.py [-- --render]
Never overwrites a handed-off placements.ron. Proposed placements and the reference JSON are regenerated.

2026-10-11 rebuild (DIRECTION_LOG 19 + the user's TDM boundary note):
- ground partition follows the rebuilt houses: front paths to the real front doors, gravel drip strips with steel
  edging round the houses, patios / pads / beds per garden, a dry lawn in the neglected garden;
- kerbs like the original Showhome: chamfered 1 m units with joints, radiused bellmouth at the drive mouth, dropped
  kerbs at the garage aprons and the zebra crossing; one edge treatment per boundary (see EDGE_RULES);
- road markings: double yellow lines, worn centre dashes, give-way lines and triangle, a zebra crossing with
  beacons, patched and cracked asphalt panels, gullies and manholes;
- continuous boundary hedges (volumes overlap at every joint, no gaps) and a low hedge behind the pickets;
- TDM boundary = four tall invisible player clips just inside the hedge line (60 m, no roof); the street closure is
  the same clip, marked with tape posts, cones and a painted line, none of which stop bullets or grenades;
- every garden different (gardens.json), furniture from the houses report, abandoned cars, luggage, barricades and
  decals for weeds, leaves, oil and soot.
"""
import sys,json,math,copy,os,random
from pathlib import Path
import bpy
from mathutils import Vector,Matrix
sys.path.insert(0,str(Path(__file__).resolve().parent))
import common as C
from gltf_shared import read,save,externalize
HERE=C.HERE;ROOT=C.ROOT;KIT=HERE/'kit';KIT.mkdir(exist_ok=True)
L=json.loads((HERE/'layout.json').read_text());CAT=json.loads((ROOT/'assets/props/catalog.json').read_text());CAT={r['id']:r for r in CAT['props']}
GARDENS=json.loads((HERE/'gardens.json').read_text())['gardens']
HR=json.loads((KIT/'houses_report.json').read_text())
INST=[];BOUNDARY=[];FOL=[];STEP=[];DECALS=[];MISSING=set()
INSTANCE_TEMPLATES={}
NORTH=L['origin'][1]+L['size'][1];ROAD0=L['front_street'][1];ROAD1=L['front_street'][3];GARDEN_END=L['side_garden_end_y']
# TDM boundary: the inner face of the hedge line all round (hedge cores: west x330.35-331.65, east 408.35-409.65,
# back y620.55-621.85, roadside returns y669.7-671). Clips are 0.2 m thick, overlap at the corners and stand 60 m.
CLIP_X0,CLIP_X1,CLIP_Y0,CLIP_Y1=331.65,408.35,621.85,669.7
CLIP_T=.2;CLIP_TOP=60.0
EDGE_RULES={'road-pavement':'chamfered kerb only','road-garage apron':'dropped kerb only','pavement-lawn':'flush edging strip only',
            'lawn-house':'gravel drip strip with steel edging only','patio-lawn':'flush edging strip only','bed-lawn':'steel edging only',
            'pad-lawn':'gravel spill in the blend masks only','hedge-lawn':'none (game tufts)'}
def inside(x,y,r):return r[0]-1e-6<=x<=r[2]+1e-6 and r[1]-1e-6<=y<=r[3]+1e-6
# ------------------------------------------------------------------------------------------------ house footprints
MAINS=[(350.35,632.85,360.65,657.15),(379.35,632.85,389.65,657.15)]
GARAGES=[tuple(g['footprint']) for g in HR['attached_garages']]
GARAGES=[(round(a,3),round(b,3),round(c,3),round(d,3)) for a,b,c,d in GARAGES]
def house_rects():return MAINS+GARAGES
DOOR_Y=[632.85+10.1,657.15-10.1]                     # front door centres, both blocks
GATES=[(364.15,y) for y in DOOR_Y]+[(375.85,y) for y in DOOR_Y]
PORCH=(377.8,641.8,379.35,648.2)
def front_paths():
    out=[]
    for y in DOOR_Y:out+= [(360.65,y-.7,364.15,y+.7),(375.85,y-.7,379.35,y+.7)]
    return out
APRONS=[(360.65,657.9,364.15,663.0),(375.85,657.9,379.35,663.0)]
def drip_edges():
    """0.4 m gravel strips where lawn meets a house wall (garden facades, exposed gables, garage garden and street
    walls): [(rect, lawn-side edge segment)]."""
    r=[]
    for x0,y0,x1,y1 in MAINS:
        west=x0<370;gx=x0 if west else x1
        if west:r.append(((gx-.4,y0,gx,y1),((gx-.4,y0),(gx-.4,y1))))
        else:r.append(((gx,y0,gx+.4,y1),((gx+.4,y0),(gx+.4,y1))))
        a,b=(x0-.4,x1) if west else (x0,x1+.4)
        r.append(((a,y0-.4,b,y0),((a,y0-.4),(b,y0-.4))))
    for x0,y0,x1,y1 in GARAGES:
        west=x0<370
        if west:r.append(((x0-.4,y0,x0,y1+.4),((x0-.4,y0),(x0-.4,y1+.4))));r.append(((x0,y1,x1,y1+.4),((x0,y1+.4),(x1,y1+.4))))
        else:r.append(((x1,y0,x1+.4,y1+.4),((x1+.4,y0),(x1+.4,y1+.4))));r.append(((x0,y1,x1,y1+.4),((x0,y1+.4),(x1,y1+.4))))
    return r
def drip_strips():return [r for r,_ in drip_edges()]
def garden_rects(key):
    out=[]
    for g in GARDENS.values():out+=g.get(key,[])
    return out
def rear_garden(x,y):
    for name,g in GARDENS.items():
        west=name.startswith(('sw','nw'));south=name.startswith(('sw','se'))
        xr=(331.65,350.35) if west else (389.65,408.35);yr=(621.85,645.0) if south else (645.0,669.7)
        if xr[0]<=x<=xr[1] and yr[0]<=y<=yr[1]:return name,g
    return None,None
BELL=[(364.5,671.0,-1),(375.5,671.0,1)]                # bellmouth kerb arc centres (radius 2 m)
def bellmouth_asphalt(x,y):
    for cx,cy,s in BELL:
        if 671<=y<=673 and ((s<0 and cx<=x<=cx+2) or (s>0 and cx-2<=x<=cx)) and math.hypot(x-cx,y-cy)>2.0:return True
    return False
PATCHES=[(367.2,636.0,369.6,639.2),(370.6,652.0,373.0,654.6),(368.0,664.2,370.2,666.0),(339.0,674.6,343.5,676.6),(397.2,677.4,401.8,679.6)]
CRACKED=[(366.5,644.0,370.0,650.0),(352.0,673.0,364.0,677.0),(418.0,677.0,430.0,681.0)]
# ------------------------------------------------------------------------------------------------ ground partition
def kind(x,y):
    if any(inside(x,y,r) for r in house_rects()):return None
    if bellmouth_asphalt(x,y):return 'asphalt'
    if inside(x,y,L['front_street']) or inside(x,y,L['central_street']):
        if any(inside(x,y,r) for r in PATCHES):return 'asphalt_patch'
        if any(inside(x,y,r) for r in CRACKED):return 'asphalt_old'
        return 'asphalt'
    if 620<=y<=629.7 and 364.15<=x<=375.85:return 'paving'
    if GARDEN_END<=y<=NORTH and 290<=x<=450:return 'paving_weedy'
    if 629.7<=y<GARDEN_END and (364.15<=x<=366.5 or 373.5<=x<=375.85):return 'paving'
    if any(inside(x,y,r) for r in APRONS):return 'paving'
    if inside(x,y,PORCH):return 'paving'
    if any(inside(x,y,r) for r in front_paths()):return 'paving'
    if 330<=x<=410 and 620<=y<GARDEN_END:
        if x<331.65 or x>408.35 or y<621.85:return 'soil'
        name,g=rear_garden(x,y)
        if g:
            if any(inside(x,y,r) for r in g.get('patios',[])):return 'paving_weedy'
            if any(inside(x,y,r[:4]) for r in g.get('decks',[])):return 'soil'
        if any(inside(x,y,r) for r in drip_strips()):return 'gravel'
        if g:
            if any(inside(x,y,r) for r in g.get('pads',[])):return 'gravel'
            if any(inside(x,y,r) for r in g.get('beds',[])):return 'mulch'
            return 'grass_dry' if g.get('lawn')=='dry' else 'grass'
        return 'grass'
    return 'soil'
def edge_distance(x,y):
    """Distance to the nearest surface boundary the masks soften (kerbs, paths, patios, fences, walls)."""
    d=9.0
    for v in (331.65,350.35,360.65,364.15,366.5,373.5,375.85,379.35,389.65,408.35):d=min(d,abs(x-v))
    for v in (621.85,632.85,645.0,657.15,663.0,669.7,671.0,673.0,681.0):d=min(d,abs(y-v))
    for r in garden_rects('patios')+garden_rects('pads')+front_paths():
        if r[0]-1<=x<=r[2]+1 and r[1]-1<=y<=r[3]+1:d=min(d,abs(x-r[0]),abs(x-r[2]),abs(y-r[1]),abs(y-r[3]))
    return d
def masks(x,y,surface):
    """Linear RGBA blend masks (never albedo): R worn dirt, G gravel spill, B moss/weeds, A sand on hard / mud on lawn."""
    rnd=.5+.5*math.sin(x*1.7+math.sin(y*1.3)*2.1)*math.cos(y*.9-x*.4)
    e=edge_distance(x,y);r=g=b=a=0.0
    if surface in ('grass','grass_dry'):
        r=max(0,1-e/.7)*.55*(.7+.6*rnd)                                       # trodden lawn edges
        for gx,gy in GATES:r=max(r,max(0,1-math.hypot(x-gx+.8*(1 if gx<370 else -1),y-gy)/1.4)*.7)
        for (x0,y0,x1,y1) in garden_rects('pads')+drip_strips():                # gravel kicked onto the lawn
            dx=max(x0-x,0,x-x1);dy=max(y0-y,0,y-y1);g=max(g,max(0,1-math.hypot(dx,dy)/.6)*.6)
        b=max(0,1-e/.4)*.35
        if surface=='grass_dry':r=max(r,.25+.25*rnd);b=max(b,.2*rnd)
        a=max(0,1-math.hypot(x-351.0,y-660.9)/2.5)*.5+max(0,1-math.hypot(x-389.0,y-660.9)/2.5)*.5   # mud at garage side doors
    elif surface in ('paving','paving_weedy'):
        b=(max(0,1-e/.5)*.55+(.25 if surface=='paving_weedy' else .08)*rnd)                       # weeds in joints near edges
        r=max(0,1-e/1.2)*.3*rnd
        a=max(0,1-abs(y-NORTH)/2.5)*.25
    elif surface.startswith('asphalt'):
        kerbs=min(abs(x-366.5),abs(x-373.5)) if y<671 else min(abs(y-673),abs(y-681))
        b=max(0,1-kerbs/.32)*.38*(.6+.6*rnd)                                                        # weeds along the kerb line
        r=max(0,1-kerbs/1.0)*.35+.12*rnd                                                            # grime in the gutter
        a=max(0,1-math.hypot(x-370,y-628)/5)*.35
    elif surface in ('soil','mulch'):
        r=.2*rnd;b=.15*rnd
    elif surface=='gravel':
        b=.25*rnd;r=.2
    return (min(1,r),min(1,g),min(1,b),min(1,a))
GROUND_TEX={'asphalt':('asphalt','M_GND_Asphalt',4,'hard'),'asphalt_patch':('asphalt_patched','M_GND_AsphaltPatch',4,'hard'),'asphalt_old':('asphalt_cracked','M_GND_AsphaltOld',4,'hard'),
            'paving':('paving_slabs','M_GND_Paving',2.4,'hard'),'paving_weedy':('paving_slabs_moss','M_GND_PavingWeedy',2.4,'hard'),
            'grass':('grass_lawn','M_GND_Grass',2,'lawn'),'grass_dry':('grass_lawn_dry','M_GND_GrassDry',2,'lawn'),'soil':('worksite_packed_dirt','M_GND_SoilFar',6,'earth'),
            'gravel':('gravel_compacted','M_GND_Gravel',1,'earth'),'mulch':('bark_mulch','M_GND_Mulch',1,'earth')}
PHYS={'asphalt':'asphalt','asphalt_patch':'asphalt','asphalt_old':'asphalt','paving':'paving','paving_weedy':'paving','grass':'grass','grass_dry':'grass','soil':'soil','gravel':'gravel','mulch':'soil'}
ARRAYS=json.loads((ROOT/'game/assets/maps/showhome/ground_arrays/arrays.json').read_text())['materials']
def upgrade_ground_textures():
    """Use the abandoned v3 families on the ground once the game's packed arrays carry them."""
    for k,new,rep in (('asphalt','asphalt_aged',6),('paving_weedy','paving_slabs_weedy',2.4)):
        if new in ARRAYS:t=GROUND_TEX[k];GROUND_TEX[k]=(new,t[1],rep,t[3])
upgrade_ground_textures()
def ground(root):
    acc={k:([],[],[]) for k in list(GROUND_TEX)+['soil_far']}
    xs=set(330+i*.5 for i in range(161));ys=set(620+i*.5 for i in range(int(L['size'][1]*2)+1))
    xs.update((290,295,300,305,310,315,320,325,420,425,430,435,440,445,450));ys.update((600,605,610,615,NORTH))
    for a in (331.65,350.35,360.65,364.15,366.5,373.5,375.85,379.35,389.65,408.35):xs.update(a+k*.25 for k in range(-4,5))
    for a in (621.85,629.7,632.85,645,657.15,657.9,663,664,669.7,GARDEN_END,ROAD0,ROAD1,NORTH):ys.update(a+k*.25 for k in range(-4,5))
    for r in house_rects()+drip_strips()+front_paths()+APRONS+[PORCH]+PATCHES+CRACKED+garden_rects('patios')+garden_rects('pads')+garden_rects('beds')+[d[:4] for d in garden_rects('decks')]:
        xs.update((r[0],r[2]));ys.update((r[1],r[3]))
    for cx,cy,s in BELL:                                    # fine cells to trace the bellmouth arcs
        xs.update(round(cx+s*k*.05,4) for k in range(0,41));ys.update(round(cy+k*.05,4) for k in range(0,41))
    xs=sorted({round(x,6) for x in xs});ys=sorted({round(y,6) for y in ys if y<=NORTH})
    for x0,x1 in zip(xs,xs[1:]):
        for y0,y1 in zip(ys,ys[1:]):
            k=kind((x0+x1)/2,(y0+y1)/2)
            if k is None:continue
            # The far-field pad outside the core is its own mesh: the extraction map hides it (split_far_field.py).
            far=k=='soil' and not inside((x0+x1)/2,(y0+y1)/2,(330,620,410,671))
            v,f,cs=acc['soil_far' if far else k];base=len(v);z=.008 if not k.startswith('asphalt') else 0
            q=[(x0,y0,z),(x1,y0,z),(x1,y1,z),(x0,y1,z)];v.extend(q);f.append(tuple(base+i for i in range(4)));cs.extend(masks(x,y,k) for x,y,z in q)
    for key,(v,f,cs) in acc.items():
        if not f:continue
        k='soil' if key=='soil_far' else key
        t,name,rep,cls=GROUND_TEX[k];m=bpy.data.materials.get(name)
        if m is None:m=C.material(k,PHYS[k],t);m.name=name;m['repeat']=[rep,rep]
        ob=C.mesh('SH3_FarField_soil' if key=='soil_far' else 'SH3_Ground_'+k,v,f,m);uv=ob.data.uv_layers[0]
        ca=ob.data.color_attributes.new(name='Col',type='FLOAT_COLOR',domain='CORNER')
        for p in ob.data.polygons:
            for li in p.loop_indices:
                i=ob.data.loops[li].vertex_index;uv.data[li].uv=(v[i][0]/rep,v[i][1]/rep);ca.data[li].color=cs[i]
        ob.data.color_attributes.active_color=ca;ob.data.color_attributes.render_color_index=ob.data.color_attributes.find('Col');C.parent_keep(ob,root)
        ob['ground_blend']='showhome_height_blend_v2';ob['collision_exception']='ground base volumes plus exact material surface patches'
    C.col_box('Ground_Base',(290,600,-.24),(450,NORTH,-.005),'soil')
    active={};rectangles=[]
    for iy,(y0,y1) in enumerate(zip(ys,ys[1:])):
        runs=[];start=None;last=None
        for x0,x1 in zip(xs,xs[1:]):
            k=kind((x0+x1)/2,(y0+y1)/2);k=PHYS.get(k,k) if k else None
            if k is not None and start is not None and k==last:runs[-1][2]=x1
            elif k is not None:runs.append([x0,y0,x1,y1,k]);start=x0;last=k
            else:start=None;last=None
        current={}
        for x0,y0,x1,y1,k in runs:
            key=(x0,x1,k)
            if key in active and abs(active[key][3]-y0)<1e-6:r=active.pop(key);r[3]=y1
            else:r=[x0,y0,x1,y1,k]
            current[key]=r
        rectangles.extend(active.values());active=current
    rectangles.extend(active.values())
    for n,(x0,y0,x1,y1,k) in enumerate(rectangles):C.col_box('Surface_'+str(n),(x0,y0,-.05),(x1,y1,0 if k=='asphalt' else .008),k)
# ------------------------------------------------------------------------------------------------ edges
KERB_H=.125;KERB_W=.16;DROP_H=.025
def kerb_unit(root,m,p,d,length,height,name):
    """One chamfered kerb unit centred on p along unit direction d: road face toward -n (n = left of d)."""
    n=Vector((-d.y,d.x,0));hw=KERB_W/2;ch=min(.04,height*.6)
    prof=[(-hw,0),(hw,0),(hw,height),(-hw+ch,height),(-hw,height-ch)]   # (lateral toward n, up); chamfer road side
    verts=[];half=length/2
    for s in (-half,half):
        for a,b in prof:verts.append(tuple(p+d*s+n*a+Vector((0,0,b))))
    k=len(prof);faces=[tuple(range(k-1,-1,-1)),tuple(range(k,2*k))]+[(i,(i+1)%k,k+(i+1)%k,k+i) for i in range(k)]
    ob=C.mesh('SH3_'+name,verts,faces,m,root)
    for poly in ob.data.polygons:
        for li in poly.loop_indices:
            co=ob.data.vertices[ob.data.loops[li].vertex_index].co;ob.data.uv_layers[0].data[li].uv=((co-p).dot(d)/2+.5,(co.z+(co-p).dot(n))/2)
    co=C.col_mesh(name+'_'+str(len(STEP)),verts,faces,'concrete');C.parent_keep(co,root)
    mn=[min(v[i] for v in verts) for i in range(3)];mx=[max(v[i] for v in verts) for i in range(3)]
    if height>.02:STEP.append(dict(name=co.name,height_m=height,min=mn,max=mx))
def kerb_line(root,pts,drops=()):
    """Kerb along a polyline of points (road on the right of travel). drops: [(s0,s1)] chainage ranges lowered."""
    m=C.material('Kerb','concrete','kerb_concrete');m.name='M_GND_Kerb'
    pts=[Vector(p) for p in pts];s0=0.0
    for a,b in zip(pts,pts[1:]):
        seg=(b-a).length;d=(b-a).normalized();n=max(1,round(seg/1.0));ul=seg/n
        for k in range(n):
            sa=s0+k*ul;sb=sa+ul;mid=(sa+sb)/2
            h=KERB_H
            for d0,d1 in drops:
                if d0-.5<=mid<=d1+.5:h=DROP_H if d0<=mid<=d1 else (KERB_H+DROP_H)/2
            # short arc units overlap a little so the bellmouth curve has no wedge gaps at its joints
            kerb_unit(root,m,a+d*(k*ul+ul/2),d,ul-.006 if seg>.6 else ul+.018,h,'Kerb')
        s0+=seg
def edging(root,a,b,mat='edging'):
    a,b=Vector(a),Vector(b);n=max(1,math.ceil((b-a).length));d=(b-a).normalized()
    if mat=='edging':m=C.material('Edging','concrete','edging_strip');m.name='M_GND_Edging';w,h=.05,.012
    else:m=C.material('SteelEdging','metal_heavy','metal_scaffold_tube',(.42,.4,.38),rough=.55);m.name='M_GND_SteelEdging';w,h=.008,.03
    for k in range(n):
        p=a+(b-a)*(k+.5)/n;length=(b-a).length/n-.004
        ob=C.bc.box('SH3_'+mat,(length,w,h+.02),loc=(p.x,p.y,(h-.02)/2),mat=m,bevel=.003,segments=1,smooth=35);ob.rotation_euler.z=math.atan2(d.y,d.x);C.apply(ob);C.parent_keep(ob,root)
def arc(cx,cy,r,a0,a1,n=8):return [(cx+r*math.cos(math.radians(a0+(a1-a0)*k/n)),cy+r*math.sin(math.radians(a0+(a1-a0)*k/n))) for k in range(n+1)]
def edges(root):
    # drive kerbs (road east of the west kerb): south forecourt to the bellmouth, garage aprons dropped
    wx,ex=366.5,373.5
    kerb_line(root,[(wx-.08,629.7,0),(wx-.08,671.0,0)],drops=[(657.9-629.7,663.0-629.7)])
    kerb_line(root,[(ex+.08,671.0,0),(ex+.08,629.7,0)],drops=[(671.0-663.0,671.0-657.9)])
    # bellmouth arcs into the cross street, then the cross-street kerbs with the zebra drop
    for cx,cy,s in BELL:
        pts=arc(cx,cy,1.92,0,90,8) if s<0 else arc(cx,cy,1.92,90,180,8)
        kerb_line(root,[(x,y,0) for x,y in pts])
    kerb_line(root,[(364.5,ROAD0-.08,0),(290,ROAD0-.08,0)])
    kerb_line(root,[(450,ROAD0-.08,0),(375.5,ROAD0-.08,0)],drops=[(450-384.2,450-379.8)])
    kerb_line(root,[(290,ROAD1+.08,0),(450,ROAD1+.08,0)],drops=[(379.8-290,384.2-290)])
    # pavement/lawn: one flush strip; lawn/house: steel edging on the drip strip's lawn side; beds: steel edging
    for x in (364.15,375.85):
        for y0,y1 in ((632.85,DOOR_Y[0]-.7),(DOOR_Y[0]+.7,DOOR_Y[1]-.7),(DOOR_Y[1]+.7,657.15)):edging(root,(x,y0,0),(x,y1,0))
    # steel edging on the lawn side of every drip strip, interrupted where a patio or deck meets the house
    hard=garden_rects('patios')+[d[:4] for d in garden_rects('decks')]
    for _,(a,b) in drip_edges():
        a,b=Vector((*a,0)),Vector((*b,0));n=max(1,int((b-a).length/.25));run=None
        for k in range(n+1):
            p=a.lerp(b,k/n);free=not any(inside(p.x,p.y,r) for r in hard)
            if free and run is None:run=p
            if (not free or k==n) and run is not None:
                end=p if free else a.lerp(b,(k-1)/n)
                if (end-run).length>.3:edging(root,tuple(run),tuple(end),'steel')
                run=None
    for r in garden_rects('beds'):
        if r[3]-r[1]<r[2]-r[0]:edging(root,(r[0],r[3],0),(r[2],r[3],0),'steel')
        else:edging(root,(r[2],r[1],0),(r[2],r[3],0),'steel')
    for r in garden_rects('patios'):
        x0,y0,x1,y1=r;house=350.35 if x1<=351 else 389.65
        for a,b in (((x0,y0),(x1,y0)),((x0,y1),(x1,y1)),((x0 if x0!=house else x1,y0),(x0 if x0!=house else x1,y1))):edging(root,(*a,0),(*b,0))
# ------------------------------------------------------------------------------------------------ foliage
def foliage(root,name,lo,hi,typ='hedge',tint='sage_hedge',density=1):
    mat=C.material('FoliageProxy','foliage_dense' if typ=='hedge' else 'foliage_thin',None,(.13,.19,.085),rough=.95)
    bevel=0 if name.startswith(('west','east','south_back','roadside')) else .30 if typ=='bush' else .12
    ob=C.box('FOL_'+typ+'_'+name,[hi[k]-lo[k] for k in range(3)],[(hi[k]+lo[k])/2 for k in range(3)],mat,bevel)
    ob['foliage']=typ;ob['density']=density;ob['tint']=tint;ob['render_proxy']='plain silhouette; game generates leaves';C.parent_keep(ob,root)
    co=C.col_box('Foliage_'+name,lo,hi,mat['phys']);C.parent_keep(co,root)
    FOL.append(dict(name=ob.name,foliage=typ,density=density,tint=tint,aabb={'min':list(lo),'max':list(hi)}))
def boundaries(root):
    global ROOT_OBJ;ROOT_OBJ=root
    height=L.get('outer_hedge_height_m',6)
    # plants in the vegetable garden's greenhouse (foliage system, thin: players brush through): overgrown left bed,
    # a clump between the grow bag and the right staging
    for k,(lo,hi) in enumerate((((334.35,650.25,.03),(338.55,651.1,1.0)),((336.05,651.9,.03),(337.15,652.8,.8)))):
        foliage(root,'greenhouse_bed_%d'%k,lo,hi,'bush',tint='sage_hedge',density=1.3)
    # Every boundary hedge overlaps its neighbours by a full hedge width, so the game's rounded hedge shells
    # never leave a notch or see-through gap at a joint.
    foliage(root,'west',(330.35,620.55,0),(331.65,671.0,height))
    foliage(root,'east',(408.35,620.55,0),(409.65,671.0,height))
    foliage(root,'south_back',(330.35,620.55,0),(409.65,621.85,height))
    foliage(root,'roadside_west',(330.35,669.7,0),(364.15,671.0,height))
    foliage(root,'roadside_east',(375.85,669.7,0),(409.65,671.0,height))
    # rose bushes, the rose hedge frames, the rose arch and the arbour are the props agent's rose props (main
    # cdbc088), placed in starter(); they carry their own leaves and collision, so no FOL boxes go with them
    # rose arbours: the prop is the timber frame, lattice and blooms; the climbing leaves are a FOL hedge on each
    # lattice side (prop-local x = +-1.1, 0.4 x 1.3 x 2.3 m), rotated with the arbour's yaw (multiples of 90 only)
    for gname,g in GARDENS.items():
        for k,p in enumerate(q for q in g['props'] if q['id']=='rose_arbour'):
            (x,y,z),yaw=p['position'],p.get('yaw',0)%180
            assert yaw in (0,90),'rose_arbour yaw must be a multiple of 90'
            for sx in (-1,1):
                if yaw==0:lo,hi=(x+sx*1.1-.2,y-.65,z),(x+sx*1.1+.2,y+.65,z+2.3)
                else:lo,hi=(x-.65,y+sx*1.1-.2,z),(x+.65,y+sx*1.1+.2,z+2.3)
                foliage(root,'arbour_%s_%d_%s'%(gname,k,'ab'[sx>0]),lo,hi,'hedge',density=1.1)
    # low hedges behind the pickets, broken only where the front paths come through
    for fx in (363.4,376.6):
        for y0,y1 in ((633.0,DOOR_Y[0]-1.25),(DOOR_Y[0]+1.25,DOOR_Y[1]-1.25),(DOOR_Y[1]+1.25,657.0)):
            foliage(root,'front_low_%d_%d'%(fx*10,y0*10),(fx-.45,y0,0),(fx+.45,y1,.85),'hedge',density=1.1)
    # player clips: tall, thin, just inside the hedge line, overlapping at the corners, no ceiling (TDM only)
    t=CLIP_T;z0=-2.0
    BOUNDARY.extend([
        dict(id='clip_west',kind='player_clip',phys='foliage_dense',min=[CLIP_X0,CLIP_Y0,z0],max=[CLIP_X0+t,CLIP_Y1,CLIP_TOP],mode='tdm',locked=False),
        dict(id='clip_east',kind='player_clip',phys='foliage_dense',min=[CLIP_X1-t,CLIP_Y0,z0],max=[CLIP_X1,CLIP_Y1,CLIP_TOP],mode='tdm',locked=False),
        dict(id='clip_south',kind='player_clip',phys='foliage_dense',min=[CLIP_X0,CLIP_Y0,z0],max=[CLIP_X1,CLIP_Y0+t,CLIP_TOP],mode='tdm',locked=False),
        dict(id='clip_north',kind='player_clip',phys='concrete',min=[CLIP_X0,CLIP_Y1-t,z0],max=[CLIP_X1,CLIP_Y1,CLIP_TOP],mode='tdm',locked=False),
    ])
# ------------------------------------------------------------------------------------------------ street
def paint_mat(name,colour,rough=.86):return C.material('RoadPaint'+name,'asphalt',None,colour,rough=rough)
def stripe(root,m,cx,cy,w,l,yaw=0.0,z=.0015,name='Line'):
    ob=C.box('SH3_'+name,(w,l,.001),(cx,cy,z),m,0.0);ob.rotation_euler.z=yaw;C.apply(ob);C.parent_keep(ob,root);return ob
def road_details(root):
    R=random.Random(5)
    white=paint_mat('White',(.74,.72,.64));worn=paint_mat('WhiteWorn',(.42,.42,.40),.9);yellow=paint_mat('Yellow',(.80,.55,.10));yworn=paint_mat('YellowWorn',(.45,.36,.16),.9)
    # double yellow lines along both drive kerbs, scuffed in places
    for x in (366.5+.22,366.5+.37,373.5-.22,373.5-.37):
        y=630.2
        while y<670.6:
            l=min(2.0,670.6-y);mm=yworn if R.random()<.25 else yellow
            if R.random()>.08:stripe(root,mm,x,y+l/2,.10,l-.02,name='DoubleYellow')
            y+=l
    # worn centre dashes and the give-way lines at the junction (double dashed + triangle)
    y=632.0
    while y<667.0:
        stripe(root,worn if R.random()<.35 else white,370.0,y+1.0,.12,2.0-R.uniform(0,.5),name='CentreDash');y+=4.5
    for yy in (672.25,672.6):
        x=366.7
        while x<373.4:stripe(root,white,x+.3,yy,.6,.2,name='GiveWay');x+=1.0
    tri=[(370.0,664.6),(369.25,666.5),(370.75,666.5)];tri2=[(370.0,665.05),(369.48,666.35),(370.52,666.35)]
    for i,(pts,z) in enumerate(((tri,.0016),)):
        ob=C.mesh('SH3_GiveWayTriangle',[(x,y,z) for x,y in pts],[(0,2,1)],white);C.parent_keep(ob,root)
        ob=C.mesh('SH3_GiveWayTriangleHole',[(x,y,z+.0004) for x,y in tri2],[(0,2,1)],C.material('RoadTriangleInner','asphalt',None,(.07,.07,.075),rough=.9));C.parent_keep(ob,root)
    # closure line: the TDM clip runs here; a painted line, tape on posts and cones mark it without blocking shots
    stripe(root,white,370.0,CLIP_Y1-.1,7.0,.22,name='ClosureLine')
    tape=C.material('ClosureTape','fabric',None,(.86,.66,.05),rough=.6);tape2=C.material('ClosureTapeDark','fabric',None,(.03,.03,.035),rough=.6)
    post=C.material('ClosurePost','sheet_metal',None,(.25,.26,.27),rough=.45,metal=.6)
    xs=[364.4,367.1,370.0,372.9,375.6]
    for x in xs:
        ob=C.box('SH3_TapePost',(.05,.05,1.05),(x,CLIP_Y1+.12,.525),post,.01);C.parent_keep(ob,root)
        ob=C.box('SH3_TapePostFoot',(.32,.32,.04),(x,CLIP_Y1+.12,.02),post,.01);C.parent_keep(ob,root)
    for a,b in zip(xs,xs[1:]):
        n=10
        for k in range(n):
            t0,t1=k/n,(k+1)/n;sag=lambda t:.95-.10*4*t*(1-t)
            p=Vector((a+(b-a)*t0,CLIP_Y1+.12,sag(t0)));q=Vector((a+(b-a)*t1,CLIP_Y1+.12,sag(t1)))
            ob=C.mesh('SH3_Tape',[(p.x,p.y-.002,p.z-.03),(q.x,q.y-.002,q.z-.03),(q.x,q.y-.002,q.z+.03),(p.x,p.y-.002,p.z+.03),(p.x,p.y+.002,p.z-.03),(q.x,q.y+.002,q.z-.03),(q.x,q.y+.002,q.z+.03),(p.x,p.y+.002,p.z+.03)],[(0,1,2,3),(5,4,7,6)],tape if k%2==0 else tape2);C.parent_keep(ob,root)
    # one loose length of tape fallen on the road
    ob=C.mesh('SH3_TapeLoose',[(375.6,CLIP_Y1+.2,.004),(376.8,CLIP_Y1+1.4,.004),(376.85,CLIP_Y1+1.35,.004),(375.65,CLIP_Y1+.15,.004)],[(0,1,2,3)],tape);C.parent_keep(ob,root)
    # cross street: worn centre dashes, edge lines, a zebra crossing with dropped kerbs and two beacons
    x=292.0
    while x<450:
        if not 379.4<=x<=384.6:stripe(root,worn if R.random()<.3 else white,x+1.3,677.0,2.6-R.uniform(0,.6),.12,name='CrossDash')
        x+=6.0
    for yy in (673.35,680.65):
        x=290.5
        while x<449.5:
            if not 364.5<=x<=375.5 or yy>677:stripe(root,yworn if R.random()<.2 else yellow,x+1.0,yy,2.0,.10,name='EdgeYellow')
            x+=2.0
    k=0;y=673.6
    while y<680.5:
        stripe(root,white if k%3 else worn,382.0,y+.25,4.0,.5,name='Zebra');y+=1.0;k+=1
    pole=C.material('BeaconPole','sheet_metal',None,(.06,.06,.065),rough=.5,metal=.4);band=C.material('BeaconBand','sheet_metal',None,(.78,.76,.70),rough=.5)
    globe=C.material('BeaconGlobe','plastic',None,(.85,.55,.10),rough=.3)
    for bx,by in ((379.55,672.4),(384.45,681.6)):
        for k in range(6):
            ob=C.box('SH3_BeaconPole',(.09,.09,.4),(bx,by,.2+k*.4),pole if k%2 else band,.008);C.parent_keep(ob,root)
            ob['collision_note']='none: thin street furniture'
        ob=C.bc.sphere('SH3_BeaconGlobe',.17,loc=(bx,by,2.6),segments=16,rings=8,mat=globe);C.apply(ob);C.parent_keep(ob,root)
        co=C.col_box('Beacon_'+str(bx),(bx-.05,by-.05,0),(bx+.05,by+.05,2.4),'sheet_metal');C.parent_keep(co,root)
    # gullies at the kerbs, manholes and inspection covers
    tex=ROOT/'assets/maps/showhome/kit/tex/ground'
    for name,size,points in [('gully',(.40,.72),[(366.75,634.0),(373.25,648.0),(366.75,662.0),(355.0,ROAD0+.3),(388.0,ROAD1-.3)]),('manhole',(.85,.85),[(368.4,644.0),(410.0,677.2)]),('inspection',(.60,.60),[(365.3,640.0),(374.7,655.0),(361.8,DOOR_Y[0]+1.2)])]:
        m=C.bc.material('M_V3_Road_'+name,(1,1,1),rough=.74,metal=.30,tex=str(tex/(name+'.png')));m['phys']='metal_heavy'
        for x,y in points:
            ob=C.box('SH3_'+name,(size[0],size[1],.010),(x,y,.003),m,.002,collision=True);C.parent_keep(ob,root)
            for p in ob.data.polygons:
                if abs(p.normal.z)<.9:continue
                for li in p.loop_indices:
                    v=ob.data.vertices[ob.data.loops[li].vertex_index].co;ob.data.uv_layers[0].data[li].uv=((v.x-x)/size[0]+.5,(v.y-y)/size[1]+.5)
    # utility wires between the poles, one span snapped and hanging
    wire=C.material('UtilityWire','sheet_metal',None,(.025,.03,.035),rough=.7,metal=.5)
    y0,y1=POLE_Y
    for i,(a,b) in enumerate([((365.25,y0,6.4),(374.75,y0,6.4)),((365.25,y1,6.4),(374.75,y1,6.4)),((365.25,y0,6.4),(365.25,y1,6.4)),((374.75,y0,6.4),(374.75,y1,6.4))]):
        a,b=Vector(a),Vector(b);pts=[]
        if i==1:
            for j in range(13):t=j/12;pts.append(a+Vector((t*3.2,0,-t*t*5.6)))
        else:
            for j in range(17):
                t=j/16;p=a.lerp(b,t);p.z-=4*t*(1-t)*(.3 if (b-a).length<15 else .8);pts.append(p)
        for p,q in zip(pts,pts[1:]):C.bar('SH3_SaggingWire',p,q,.012,wire,root)
def decks(root):
    """Raised timber decks (real boards with gaps on joists), one step up from the lawn."""
    m=C.material('Decking','wood_thin','wood_decking_weathered' if (C.V2/'wood_decking_weathered.png').exists() else 'wood_boards_stained')
    m.name='M_V3_GardenDecking';rep=m.get('repeat_m',1.45)
    frame=C.material('DeckFrame','wood_thick','wood_rough_sleeper' if (C.V2/'wood_rough_sleeper.png').exists() else 'wood_boards_stained',(.75,.7,.65))
    for d in garden_rects('decks'):
        x0,y0,x1,y1,h=d
        ob=C.box('SH3_DeckFrame',(x1-x0,y1-y0,h-.03),((x0+x1)/2,(y0+y1)/2,(h-.03)/2),frame,.01);C.parent_keep(ob,root)
        n=int((x1-x0)/.15);w=(x1-x0)/n
        for k in range(n):
            bx=x0+k*w+w/2;ob=C.box('SH3_DeckBoard',(w-.008,y1-y0,.03),(bx,(y0+y1)/2,h-.015),m,.004)
            for loop in ob.data.uv_layers[0].data:loop.uv/=rep
            C.parent_keep(ob,root)
        co=C.col_box('Deck',(x0,y0,0),(x1,y1,h),'wood_thick');C.parent_keep(co,root);STEP.append(dict(name=co.name,height_m=h,min=[x0,y0,0],max=[x1,y1,h]))
# ------------------------------------------------------------------------------------------------ instances
def place(pid,pos,yaw=0,lootable=False,locked=False,scale=1,color_variant=None,mode=None,face=None):
    if pid not in CAT:
        MISSING.add(pid);return None
    if face is not None:yaw=math.degrees(math.atan2(face[0],-face[1]))
    rid=pid+'_'+str(sum(i['prop_id']==pid for i in INST));row=dict(id=rid,prop_id=pid,position=[round(v,4) for v in pos],yaw_deg=round(yaw,3),scale=scale,color_variant=color_variant,lootable=lootable,locked=locked)
    if mode:row['mode']=mode
    INST.append(row);return rid
def fence_run(a,b,y,yaw=0,pid='picket_panel'):
    n=max(1,round((b-a)/2))
    while (b-a)/n>2.5:n+=1
    while n>1 and (b-a)/n<1.6:n-=1
    length=(b-a)/n
    for k in range(n):place(pid,(a+(k+.5)*length,y,0),yaw,scale=length/2)
def front_garden_fences():
    """Pickets along both front gardens, a gate on each front path, short returns at the garden ends."""
    for x,inner,yaw in ((364.15,360.65,90),(375.85,379.35,-90)):
        runs=[(633.0,DOOR_Y[0]-1.0),(DOOR_Y[0]+1.0,DOOR_Y[1]-1.0),(DOOR_Y[1]+1.0,657.0)]
        for a,b in runs:
            n=max(1,round((b-a)/2));ln=(b-a)/n
            for k in range(n):place('picket_panel',(x,a+(k+.5)*ln,0),90,scale=ln/2)
        for y in DOOR_Y:place('garden_gate',(x,y,0),yaw)
        lo,hi=sorted((inner,x))
        for y in (633,657):place('picket_panel_short',(lo+.875+1.75*0,y,0));place('picket_panel_short',(lo+.875+1.75*1,y,0))
        if x<370:place('picket_panel',(360.9+1.0,645.0,0),0,scale=1.0)       # clear of the seam downpipe
def decal(did,pos,size,yaw=0,opacity=1.0,normal=(0,0,1)):
    DECALS.append(dict(id='decal_%s_%d'%(did,sum(d['decal_id']==did for d in DECALS)),decal_id=did,position=[round(v,3) for v in pos],yaw_deg=round(yaw,1),size_m=[size,size],opacity=opacity,normal=list(normal),mode='all',locked=False))
def dressing_decals():
    R=random.Random(19)
    # leaves along the drive kerbs and fences, piled in corners
    for y in range(631,670,3):
        for x in (366.75,373.25):decal('leaves',(x+R.uniform(-.1,.1),y+R.uniform(-.8,.8),.01),R.uniform(1.0,1.8),R.uniform(0,360),.85)
        for x in (364.6,375.4):
            if R.random()<.6:decal('leaves',(x,y+R.uniform(-1,1),.012),R.uniform(.8,1.4),R.uniform(0,360),.8)
    for gname,g in GARDENS.items():
        west=gname.startswith(('sw','nw'));south=gname.startswith(('sw','se'))
        xr=(332.2,349.8) if west else (390.2,407.8);yr=(622.4,644.4) if south else (645.6,669.0)
        for k in range(7):decal('g_leaves',(R.uniform(*xr),R.uniform(*yr),.01),R.uniform(2.0,3.4),R.uniform(0,360),.75)
        for r in g.get('patios',[]):
            for k in range(3):decal('leaves',(R.uniform(r[0]+.3,r[2]-.3),R.uniform(r[1]+.3,r[3]-.3),.012),R.uniform(.8,1.5),R.uniform(0,360),.85)
            decal('moss',(r[0]+.5,r[1]+.5,.012),1.2,R.uniform(0,360),.8)
    # weeds pushing up along the kerb lines and the pavement edges
    for y in range(632,670,4):
        for x in (366.62,373.38):decal('g_weeds',(x,y+R.uniform(-1,1),.006),R.uniform(.7,1.1),R.uniform(0,360),.8)
    for x in range(296,446,5):decal('g_weeds',(x+R.uniform(-1,1),ROAD0+.12,.006),R.uniform(.7,1.2),R.uniform(0,360),.75)
    # oil under the cars, tyre marks on the drive, cracks, puddles, mud at the aprons, soot round the burnt car
    for x,y,z in ((368.6,633.4,.004),(370.3,638.8,.004),(387.5,676.4,.004),(370.0,LOCKUP_Y+.4,.054)):decal('oil_stain',(x,y,z),R.uniform(1.2,1.8),R.uniform(0,360),.9)
    for x,y,yaw in ((369.0,650.0,4),(371.5,660.0,-3),(370.2,640.0,8),(358.0,677.5,85)):decal('tyre_marks',(x,y,.004),3.0,yaw,.7)
    for x,y in ((368.0,647.0),(372.0,664.5),(345.0,676.0),(402.0,678.5),(365.4,650.0)):decal('crack',(x,y,.005),R.uniform(1.4,2.2),R.uniform(0,360),.85)
    for x,y in ((372.4,631.5),(367.6,668.6),(399.0,679.6)):decal('puddle',(x,y,.004),R.uniform(1.6,2.4),R.uniform(0,360),.9)
    for x,y in ((362.4,660.4),(377.6,660.4)):decal('mud_splash',(x,y,.01),1.6,R.uniform(0,360),.8)
    decal('soot',(351.5,677.6,.006),4.2,0,.95);decal('soot',(352.6,678.6,.006),2.4,40,.8)
    # moss at the base of the garden walls and run-off streaks under the upper sills (on the wall faces)
    for x,n in ((350.34,(-1,0,0)),(389.66,(1,0,0))):
        for y in (633.6,644.0,646.0,656.4):decal('moss',(x,y,.35),R.uniform(.8,1.2),R.uniform(0,360),.75,n)
    for x,n in ((360.66,(1,0,0)),(379.34,(-1,0,0))):
        for y in (636.35,640.95,649.05,653.65):
            if R.random()<.6:decal('rust_streak',(x,y,3.55),.9,0,.45,n)
    # rust streaks under the garage shutter guides (on the wall faces)
    for x,y in ((360.66,658.2),(360.66,662.3)):decal('rust_streak',(x,y,1.4),1.0,0,.6,(1,0,0))
    for x,y in ((379.34,658.2),(379.34,662.3)):decal('rust_streak',(x,y,1.4),1.0,0,.6,(-1,0,0))
# lock-up garages at the end of the drive (3.3 m wide, 5.6 m deep, door to the north) and the utility pole rows
LOCKUP_Y=622.12+2.8
LOCKUPS=((366.7,'lockup_garage_closed'),(370.0,'lockup_garage_open'),(373.3,'lockup_garage_half'))
POLE_Y=(634.6,662.0)
ZF_HOUSE=.03     # house and attached-garage floor top
def fence_run_y(a,b,x,pid='privacy_panel'):
    n=max(1,round((b-a)/2))
    while (b-a)/n>2.5:n+=1
    while n>1 and (b-a)/n<1.6:n-=1
    length=(b-a)/n
    for k in range(n):place(pid,(x,a+(k+.5)*length,0),90,scale=length/2)
def side_closures():
    """The side of each house, between its gable (or its garage) and the boundary hedge, is closed off a little and
    differently per house (user playtest note 2026-10-11). Each line stands 0.25 m behind the drive facade plane."""
    # SW: dark close-boarded fence with a side gate swung open into the garden, the bins outside it
    fence_run_y(622.12,630.85,360.4);place('privacy_gate',(360.4,631.85,0),-90)
    place('wheelie_bin',(361.1,628.9,0),face=(1,0));place('wheelie_bin',(361.1,629.75,0),face=(1,0))
    # NW: a timber bin store against the garage, a picket gate standing open, a hedge to the boundary
    place('bin_store',(361.28,664.3,0),face=(1,0));place('garden_gate',(360.4,666.6,0),-90)
    foliage(ROOT_OBJ,'side_nw',(360.0,667.6,0),(360.8,669.75,1.6),'hedge',density=1.1)
    # SE: a bin store against the gable corner, a low hedge with a gap
    place('bin_store',(378.72,631.6,0),face=(-1,0))
    foliage(ROOT_OBJ,'side_se',(379.2,622.0,0),(380.0,628.9,1.4),'hedge',density=1.1)
    # NE: picket fence and a gate by the garage
    place('garden_gate',(379.6,664.05,0),90);fence_run_y(665.05,669.6,379.6,'picket_panel')
def starter():
    # The removal truck and its spilled load stay the centrepiece of the drive (truck position unchanged).
    truck_yaw=188;angle=math.radians(truck_yaw);cx=370+1.2*math.sin(angle);cy=648.85-1.2*math.cos(angle)
    place('moving_truck',(cx,cy,0),truck_yaw);place('armchair',(372.25,650.4,0),15)
    # the 10.5 m truck's cargo doors open at y 643.6: the spilled load lies behind and beside it, lanes kept clear
    for pid,x,y,yaw in (('box_medium_open',370.9,642.6,-20),('suitcase_open',369.4,642.3,-8),('laundry_basket',368.6,641.1,0),
                        ('holdall',372.6,643.0,60),('box_large',368.3,645.4,12),('box_small',368.0,646.6,35),('box_small',367.6,643.9,70)):
        place(pid,(x,y,0),yaw)
    place('backpack',(371.9,641.5,0),130,lootable=True)
    # abandoned cars: an estate with its tailgate up and luggage behind, the marked blue car, two on the street
    place('estate_car_open',(368.6,633.5,0),6);place('suitcase',(368.9,636.5,0),80);place('duffel_bag',(367.9,636.9,0),20,lootable=True)
    # the user-marked car spot (layout marked_blue_car) keeps its car: the slate SUV, the closest of the SUV colours
    car=L['marked_blue_car'];place('suv_car_slate',car['position'],car['yaw_deg'])
    place('burnt_car',(351.5,677.6,0),97);place('city_car_open_b',(418.5,676.6,0),-95);place('city_car_open',(387.6,676.4,0),-84);place('suitcase_open',(384.9,675.2,0),30);place('box_medium',(386.0,674.3,0),12)
    # household barricades: partial cover on the drive's west lane, a planked side door, a furniture pile on the street
    place('barricade_furniture',(367.9,657.6,0),4);place('barricade_planks',(389.6,660.9,0),90);place('barricade_furniture',(398.0,676.8,0),-8)
    # closure cones (low, outside the clip line)
    for x in (365.2,367.6,372.4,374.8):place('traffic_cone',(x,CLIP_Y1+.45,0),0)
    # gardens
    for g in GARDENS.values():
        for p in g['props']:place(p['id'],p['position'],p.get('yaw',0),face=p.get('face'))
    place('wheelie_bin',(391.1,664.3,0),face=(1,0));place('wheelie_bin',(391.1,665.3,0),face=(1,0))
    # roses: the rose bushes in three sizes, rose hedge frames, a trellis of roses on two garden fences, and blooms
    # along the front low hedges near the doors
    R=random.Random(23)
    for g in GARDENS.values():
        for x,y in g.get('rose_bushes',[]):place(R.choice(('rose_bush','rose_bush','rose_bush_large','rose_bush_small')),(x,y,0),R.uniform(0,360))
        for x,y,yaw in g.get('rose_frames',[]):place('hedge_frame_roses',(x,y,0),yaw)
    place('trellis_panel_roses',(344.0,644.45,0),180);place('trellis_panel_roses',(393.6,632.4,0),0)
    for fx,ys in ((363.4,(636.0,651.8)),(376.6,(638.6,653.6))):
        for y in ys:place('rose_blooms_low',(fx,y,0),90)
    # front gardens: pots by the doors, a kid's bike dropped on the lawn, a bag left on a path
    place('plant_pots',(361.4,DOOR_Y[0]-1.3,0),20);place('plant_pots',(378.3,DOOR_Y[1]+2.6,0),200)
    place('kids_bike',(362.3,638.4,0),35);place('holdall',(362.9,DOOR_Y[1]+.25,0),70)
    # dark timber dividers between the south and north gardens, each with one open gate (no path to it)
    for a,gx,b in ((331.65,337.6,350.2),(389.8,402.4,408.35)):   # ends 15 cm short of the seam downpipes
        fence_run(a,gx-1,645,pid='privacy_panel');fence_run(gx+1,b,645,pid='privacy_panel');place('privacy_gate',(gx,645,0),0)
    # lock-up garages backed onto the south boundary (backs at y 622.12, just inside the clip): one closed, one open
    # with a car parked nose-in, one half-open with boxes inside (user playtest note 2026-10-11)
    for x,pid in LOCKUPS:place(pid,(x,LOCKUP_Y,0),180)
    # the SUV (2.31 m over the mirrors, 4.40 m long, tyre contact at z 0) fits the 2.9 m lock-up and its 2.5 m door;
    # parked nose-in clear of the back shelving, standing on the 0.05 m floor slab, under the lifted door (2.05 m)
    place('suv_car_cream',(370.0,LOCKUP_Y+.48,.05),0)
    for pid,x,y,yaw in (('box_large',373.9,623.6,8),('box_medium',372.7,623.9,-15),('box_small',373.6,624.5,40)):place(pid,(x,y,.05),yaw)
    for pid,x,yaw in (('suv_car',355.5,-90),('suv_car_clay',384.5,90)):place(pid,(x,659.9,ZF_HOUSE),yaw)
    side_closures()
    front_garden_fences()
    for x in (365.25,374.75):
        for y in POLE_Y:place('utility_pole',(x,y,0))
    # house furniture comes from the rebuilt houses (placed to suit the new rooms, never against a window)
    for f in HR['furniture']:place(f['prop_id'],f['position'],f['yaw_deg'],lootable=f['lootable'],locked=f['prop_id'].startswith('kitchen_') or 'kitchen_slot' in f)
    for x,y in ((351.0,659.9),(389.0,659.9)):place('garage_cabinet',(x,y,0),90 if x<370 else -90,lootable=True)
    place('heat_pump',(349.35,647.4,0),face=(-1,0));place('heat_pump',(390.65,643.7,0),face=(1,0))
    fence_run(389.65,397.65,632.85,pid='privacy_panel')
    dressing_decals()

def ron(data):
    def val(v):
        if v is None:return 'None'
        if isinstance(v,bool):return str(v).lower()
        if isinstance(v,str):return json.dumps(v)
        if isinstance(v,(int,float)):return str(v)
        if isinstance(v,tuple):return '('+', '.join(val(x) for x in v)+')'
        if isinstance(v,list):return '['+', '.join(val(x) for x in v)+']'
        if isinstance(v,dict):return '('+', '.join(k+': '+val(x) for k,x in v.items())+')'
        raise TypeError(type(v))
    return '// Design frame XYZ; build-mode contract schema 1. Runtime integration follows.\n'+val(data)+'\n'
def hull(vs):
    """Exact convex hull of a prop volume's world vertices. Points closer than 1.8 mm merge first and coplanar
    triangles are dissolved, so bevel slivers cannot produce float32-noisy planes at world coordinates."""
    import bmesh
    bm=bmesh.new()
    for p in vs:bm.verts.new(p)
    bmesh.ops.remove_doubles(bm,verts=list(bm.verts),dist=.0018)
    res=bmesh.ops.convex_hull(bm,input=list(bm.verts),use_existing_faces=False)
    for g in res['geom_interior']+res['geom_unused']:
        if isinstance(g,bmesh.types.BMVert) and g.is_valid:bm.verts.remove(g)
    bmesh.ops.dissolve_limit(bm,angle_limit=.002,edges=list(bm.edges))
    loose=[x for x in bm.verts if not x.link_faces]
    for x in loose:bm.verts.remove(x)
    bm.verts.index_update();v=[tuple(x.co) for x in bm.verts];f=[tuple(x.index for x in p.verts) for p in bm.faces];bm.free()
    return v,f
def import_instance(row,maproot):
    key=(row['prop_id'],row.get('color_variant'))
    if key in INSTANCE_TEMPLATES:
        template=INSTANCE_TEMPLATES[key];copies={o:o.copy() for o in template};obs=list(copies.values())
        for original,ob in copies.items():
            ob.name=row['id']+'__'+original['source_node_name']
            bpy.context.scene.collection.objects.link(ob);ob.parent=copies.get(original.parent)
            ob.matrix_basis=original.matrix_basis.copy()
        bpy.context.view_layer.update()
    else:
        src=ROOT/'assets'/CAT[row['prop_id']]['glb'];j,buf=read(src)
        if row.get('color_variant')=='blue' and row['prop_id']=='city_car':
            for m in j['materials']:
                if m['name']=='M_CarSilver':m['name']='M_CarBlue';m['pbrMetallicRoughness']['baseColorFactor']=[.045,.19,.34,1]
        for n in j['nodes']:n['name']=row['id']+'__'+n.get('name','Node')
        for im in j.get('images',[]):
            if 'uri' in im:im['uri']=str((src.parent/im['uri']).resolve()).replace('\\','/')
        temp=HERE/'_cache'/('instance_'+row['id']+'.glb');temp.parent.mkdir(exist_ok=True);save(temp,j,buf)
        before=set(bpy.data.objects);bpy.ops.import_scene.gltf(filepath=str(temp));obs=[o for o in bpy.data.objects if o not in before]
        originals={o:o.copy() for o in obs}
        for original,ob in originals.items():
            ob['source_node_name']=original.name.split('__',1)[-1]
            ob.parent=originals.get(original.parent);ob.matrix_basis=original.matrix_basis.copy()
        INSTANCE_TEMPLATES[key]=list(originals.values())
    root=next(o for o in obs if o.parent is None);deltas={}
    for o in obs:
        if o.name.startswith(row['id']+'__OPEN_') and o.get('pose'):
            old=o.matrix_world.copy()
            rotation=o.rotation_quaternion.to_euler('XYZ') if o.rotation_mode=='QUATERNION' else o.rotation_euler.copy();o.rotation_mode='XYZ';o.rotation_euler=rotation
            if CAT[row['prop_id']]['category']=='containers':
                if o.name.split('__')[-1].startswith('OPEN_DRAWER_') and not row['lootable']:o.location=Vector(o['closed_location'])
                elif not row['lootable'] and 'axis' in o:o.rotation_euler['XYZ'.index(str(o['axis'])[-1])]=0
            bpy.context.view_layer.update();deltas[o.name[len(row['id'])+2:]]=o.matrix_world@old.inverted()
    root.rotation_mode='XYZ';root.location=row['position'];root.rotation_euler=(0,0,math.radians(row['yaw_deg']));root.scale=(row['scale'],)*3;bpy.context.view_layer.update();T=root.matrix_world.copy();C.parent_keep(root,maproot)
    if row.get('mode'):root['mode']=row['mode']
    import bmesh
    for r in json.loads((ROOT/'assets'/CAT[row['prop_id']]['collision']).read_text())['volumes']:
        delta=deltas.get(r['parent'],Matrix.Identity(4));vs=[tuple(T@delta@Vector(v)) for v in r['vertices']]
        v,f=hull(vs)
        co=C.col_mesh(row['id']+'__'+r['name'],v,f,r['phys'],r['kind'],r['walkable']);co['instance_id']=row['id'];co['mode']=row.get('mode','all');co['dynamic_parent']=r['parent'] or '';C.parent_keep(co,maproot)
        ev,ep=C.instance_exact(r,row['position'],row['yaw_deg'],row['scale'],[list(x) for x in delta] if r['parent'] in deltas else None);co['exact']=json.dumps(dict(v=ev,p=ep))
    return obs
def main():
    C.bc.reset_scene();root=C.empty('SH3_MapOrigin',L['origin']);ground(root);edges(root);decks(root);boundaries(root);road_details(root);starter();static=C.visuals()
    sys.path.insert(0,str(ROOT/'assets/maps/showhome'));import ground_blend as GB
    original_write=GB.write_contract;GB.write_contract=lambda path=None:original_write(HERE/'ground_blend_contract.json')
    for k,(t,name,rep,cls) in GROUND_TEX.items():GB.BASES[name]=(t,rep,cls)
    GB.setup_preview();GB.prepare_export()
    for mat in GB.STANDARD.values():
        raw=mat.get('showhome_ground_blend')
        if raw is not None:
            contract=json.loads(raw) if isinstance(raw,str) else C.plain(raw);contract['contract']='maps/showhome_v3/ground_blend_contract.json';mat['showhome_ground_blend']=json.dumps(contract)
    C.export_glb(KIT/'ground.glb',[root]+static);externalize(KIT/'ground.glb',HERE/'textures');GB.restore_preview()
    cols=[o for o in bpy.context.scene.objects if o.name.startswith('COL_')];C.export_collision(KIT/'collision_ground.json',cols);C.write(KIT/'ground_steps.json',STEP);C.write(KIT/'foliage.json',FOL)
    bpy.ops.wm.save_as_mainfile(filepath=str(KIT/'ground.blend'))
    with bpy.data.libraries.load(str(KIT/'houses.blend'),link=False) as (src,dst):dst.objects=[n for n in src.objects if n.startswith(('SH3_','COL_'))]
    for o in dst.objects:
        if o is not None:
            bpy.context.scene.collection.objects.link(o)
            if o.name.startswith('COL_'):o.hide_render=True
    for row in INST:import_instance(row,root)
    data=dict(schema=1,map_id='showhome_v3',frame='design world XYZ metres',origin=L['origin'],instances=INST,player_clips=BOUNDARY,spawns=[],extracts=[],loot_spots=[],decals=DECALS,suggested_spawn_regions=[{'team':'A','suggested':True,'aabb':[332.5,623,345,641]},{'team':'B','suggested':True,'aabb':[395,623,407.5,641]}])
    C.write(HERE/'placements.generated.json',data);proposal=HERE/'placements.proposed.ron'
    # RON writes fixed-size decal arrays as tuples (serde [f64; N]); placement positions keep their list form.
    rondata=dict(data,decals=[dict(d,position=tuple(d['position']),size_m=tuple(d['size_m']),normal=tuple(d['normal'])) for d in DECALS])
    proposal.write_text(ron(rondata),encoding='utf8');starterfile=HERE/'placements.ron'
    if not (HERE/'HANDOFF.json').exists():starterfile.write_text(ron(rondata),encoding='utf8')
    allcols=[o for o in bpy.context.scene.objects if o.name.startswith('COL_')];rows=C.export_collision(HERE/'collision_assembled_qa.json',allcols)
    fixed=json.loads((KIT/'collision_houses.json').read_text())['volumes']+json.loads((KIT/'collision_ground.json').read_text())['volumes'];C.write(HERE/'collision.json',dict(schema=1,frame='design world XYZ metres',plane_convention='dot(n,p)<=d',volumes=fixed,instances_are_separate=True))
    C.write(HERE/'phase1_report.json',dict(houses=json.loads((KIT/'houses_report.json').read_text()),fixed_collision_volumes=len(fixed),assembled_collision_volumes=len(rows),prop_instances=len(INST),decals=len(DECALS),missing_props=sorted(MISSING),ground_triangles=C.triangles(static),foliage_volumes=len(FOL),kerb_steps=len(STEP),edge_rules=EDGE_RULES,
        tdm_boundary=dict(kind='player_clip',height_m=CLIP_TOP,inner_rect=[CLIP_X0+CLIP_T,CLIP_Y0+CLIP_T,CLIP_X1-CLIP_T,CLIP_Y1-CLIP_T],ceiling=None,street_closure='same clip; painted line, tape posts and cones mark it'),
        runtime_integration='game loads placements.reference.json (this generated set) unless a placements.editor.ron exists'))
    bpy.ops.wm.save_as_mainfile(filepath=str(HERE/'showhome_v3.blend'))
    if '--render' in sys.argv:
        cam=C.stage();bpy.context.scene.cycles.samples=16
        for name,eye,target,ortho in [('aerial',(430,594,72),(370,645,3),115),('street',(370,ROAD0+4,1.6),(370,635,3),None),('layout_top',(370,649,105),(370,649,0),104)]:C.render(cam,HERE/('renders/'+name+'.png'),eye,target,ortho)
    print('CORE_READY',len(INST),'instances',len(fixed),'fixed collision volumes',len(DECALS),'decals','MISSING',sorted(MISSING),flush=True)
if __name__=='__main__':main()
