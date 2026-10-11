"""Reusable Phase-1 props, original geometry and the existing painted kit.
Blender -b --factory-startup -P build_library.py [-- --only id,... --render]
No map placements, game code, source props or user-owned placement files are changed.
"""
import sys,math,json,random
from pathlib import Path
import bpy,bmesh
from mathutils import Vector,Matrix
sys.path.insert(0,str(Path(__file__).resolve().parent))
import common as C
from gltf_shared import read,save,externalize
ROOT=C.ROOT;HERE=C.HERE;PROPS=ROOT/'assets/props';TEXTURES=HERE/'textures';CACHE=HERE/'_cache';CACHE.mkdir(exist_ok=True)
CATALOG=[];M={};PARTS=[]
# Stand-in base colours for the 2026-10-11 wood families while their PNGs are still being generated. Once a family is
# on disk the texture carries the colour and the tint only shifts it (rebuild the props that use it).
WOOD_FALLBACK={'wood_rough_sleeper':(.15,.10,.065),'wood_fence_boards':(.14,.10,.07),'wood_painted_white_worn':(.62,.58,.50),
               'wood_decking_weathered':(.26,.22,.18),'floor_oak_worn':(.36,.22,.11),'wood_shed_shiplap':(.24,.15,.09)}
def family(name,phys,fam,tint=(1,1,1),rough=.8):
    """Material from a v2 texture family. Wood families get grain-following UVs in add()/grain()."""
    if (C.V2/(fam+'.png')).exists():m=C.material(name,phys,fam,tint,rough)
    else:
        m=C.material(name,phys,fam,tuple(a*b for a,b in zip(WOOD_FALLBACK.get(fam,(.2,.15,.1)),tint)),rough);m['texture_pending']=fam
    m['grain']=fam in WOOD_FALLBACK or fam in ('timber_pallets','wood_boards_stained','picket_wood_white');m['family']=fam
    return m
# Board-structured families (boards along V, `pitch` metres apart across U): a board, slat or rail is centred on one
# painted board so no texture seam runs down the middle of a modelled board.
BOARD_PITCH={'wood_fence_boards':.15,'wood_decking_weathered':.145,'floor_oak_worn':2.0/14}
BOARD_RNG=random.Random(7)
def mats():
    global M
    M={
      'cream':C.material('Cream','wood_thin','truck_paint_white',(.8,.78,.69)),
      'wood':C.material('Timber','wood_thin','timber_pallets'),
      'post':C.material('Posts','wood_thick','wood_boards_stained'),
      'dark':C.material('Dark','plastic',None,(.035,.045,.05)),
      'steel':C.material('Steel','sheet_metal','metal_scaffold_tube'),
      'tube':C.material('StructuralSteel','metal_heavy','metal_scaffold_tube'),
      'redsteel':C.material('RedSteel','sheet_metal','fibercement_panel',(.73,.28,.13)),
      'concrete':C.material('Concrete','concrete','concrete_smooth'),
      'soil':C.material('Soil','soil','garden_soil'),
      'sage':C.material('Sage','wood_thin','fibercement_panel',(.28,.35,.23)),
      'clay':C.material('Clay','wood_thin','fibercement_panel',(.73,.28,.13)),
      'olive':C.material('OliveSteel','sheet_metal','fibercement_panel',(.20,.24,.13)),
      'yellow':C.material('WorksiteSteel','sheet_metal','metal_painted_yellow'),
      'fabric':C.material('Canvas','fabric','fibercement_panel',(.055,.085,.12),rough=.82),
      'cloth_sand':C.material('SandCanvas','fabric','fibercement_panel',(.38,.28,.18)),
      'glass':C.material('Glass','glass',None,(.43,.57,.55),rough=.22,alpha=.26),
      'liner':C.material('Interior','wood_thin','timber_pallets',(.63,.61,.53)),
      'roof':C.material('Membrane','cladding','roof_shingle_dark'),
      'flat_roof':C.material('FlatMembrane','cladding','fibercement_panel',(.17,.18,.19),rough=.85),
      'darkwood':C.material('DarkPrivacyWood','wood_thin','wood_boards_stained',(.35,.30,.25)),
      'darkpost':C.material('DarkPrivacyPosts','wood_thick','wood_boards_stained',(.35,.30,.25)),
      'printed':C.material('PrintedGardenGarage','concrete','printed_concrete_layers'),
      # 2026-10-11 wood variety (user: "all wood textures are the same and have no depth").
      'sleeper':family('RoughSleeper','wood_thick','wood_rough_sleeper'),
      'sleeper_dark':family('RoughSleeperDark','wood_thick','wood_rough_sleeper',(.62,.58,.55)),
      'fence_dark':family('FenceBoardsDark','wood_thin','wood_fence_boards',(.18,.17,.2)),
      'fence_dark_post':family('FencePostsDark','wood_thick','wood_fence_boards',(.15,.14,.17)),
      'picket':family('PicketWhiteWorn','wood_thin','wood_painted_white_worn'),
      'picket_post':family('PicketPostWhiteWorn','wood_thick','wood_painted_white_worn',(.94,.93,.9)),
      'oak_table':family('OakTable','wood_thin','floor_oak_worn'),
      'oak_table_leg':family('OakTableLeg','wood_thick','floor_oak_worn',(.74,.68,.62)),
      'oak_bed':family('OakBed','wood_thin','floor_oak_worn',(.84,.76,.70)),
      'oak_bookcase':family('OakBookcase','wood_thin','floor_oak_worn',(1,.96,.9)),
      'oak_dresser':family('OakDresser','wood_thin','floor_oak_worn',(.64,.57,.52)),
      'oak_nightstand':family('OakNightstand','wood_thin','floor_oak_worn',(.64,.57,.52)),
      'oak_wardrobe':family('OakWardrobe','wood_thin','floor_oak_worn',(.92,.88,.82)),
      'terracotta':C.material('Terracotta','brick','fibercement_panel',(.70,.30,.15),rough=.85),
      'pot_soil':C.material('PotSoil','soil','garden_soil',(.9,.85,.8)),
      'deadplant':C.material('DeadPlant','foliage_thin',None,(.20,.13,.06),rough=.95),
      'crack':C.material('GlassCrack','glass',None,(.80,.86,.86),rough=.3),
    }
def grain(ob,axis,rep=None):
    """UVs in metres with V along `axis` (the timber length), so board textures run with the board."""
    me=ob.data;axis=Vector(axis).normalized();m0=me.materials[0] if me.materials else None
    rep=rep or (m0.get('repeat_m',1) if m0 else 1);pitch=BOARD_PITCH.get(m0.get('family') if m0 else None)
    e1=axis.orthogonal().normalized();e2=axis.cross(e1)
    if not me.uv_layers:me.uv_layers.new(name='UVMap')
    layer=me.uv_layers[0];centre=sum((v.co for v in me.vertices),Vector())/max(1,len(me.vertices))
    # Only parts about one board wide are fitted; wide panels keep the painted board seams.
    if pitch and max(_span(me,e1),_span(me,e2))>pitch*1.25:pitch=None
    u0=(BOARD_RNG.randrange(int(round(rep/pitch)))+.5)*pitch if pitch else 0
    for f in me.polygons:
        n=f.normal
        if abs(n.dot(axis))>.7:a,b=e1,e2
        else:a,b=n.cross(axis).normalized(),axis
        for li in f.loop_indices:
            co=me.vertices[me.loops[li].vertex_index].co
            u=((co-centre).dot(a)*min(1,(pitch-.012)/max(.001,_span(me,a)))+u0) if pitch else co.dot(a)
            layer.data[li].uv=(u/rep,co.dot(b)/rep)
def _span(me,a):
    d=[v.co.dot(a) for v in me.vertices];return max(d)-min(d)
def poly_prism(poly,O,U,V,N,n0,n1):
    """Closed prism: 2D polygon (u,v) in the plane O+uU+vV, extruded from n0 to n1 along N."""
    O,U,V,N=(Vector(a) for a in (O,U,V,N));k=len(poly)
    verts=[tuple(O+u*U+v*V+n*N) for n in (n0,n1) for u,v in poly]
    faces=[tuple(reversed(range(k))),tuple(range(k,2*k))]+[(i,(i+1)%k,k+(i+1)%k,k+i) for i in range(k)]
    return verts,faces
def solid(name,verts,faces,mat,parent,smooth=None,repeat=True):
    """Closed mesh with outward normals and metre UVs scaled by the material repeat."""
    ob=C.mesh(name,verts,faces,M[mat],parent)
    bm=bmesh.new();bm.from_mesh(ob.data);bmesh.ops.recalc_face_normals(bm,faces=bm.faces);bm.to_mesh(ob.data);bm.free()
    r=M[mat].get('repeat_m',1)
    if repeat and r!=1:
        for l in ob.data.uv_layers[0].data:l.uv/=r
    if smooth:C.bc.shade_smooth(ob,smooth)
    return ob
def set_uv(ob,fn):
    me=ob.data;layer=me.uv_layers[0]
    for f in me.polygons:
        for li in f.loop_indices:layer.data[li].uv=fn(me.vertices[me.loops[li].vertex_index].co,f.normal)
def plank(name,a,b,w,t,nrm,mat,parent,col=None,kind='solid',walkable=True):
    """Rectangular bar from a to b: w across, t along nrm (made perpendicular to the bar). Grain runs along it."""
    a,b=Vector(a),Vector(b);d=(b-a).normalized();n=Vector(nrm);n=n-d*n.dot(d)
    if n.length<1e-4:n=d.orthogonal()
    n.normalize();sd=d.cross(n)
    vs=[tuple(p+sd*(x*w/2)+n*(y*t/2)) for p in (a,b) for x,y in ((-1,-1),(1,-1),(1,1),(-1,1))]
    fs=[(0,1,2,3),(7,6,5,4),(0,4,5,1),(1,5,6,2),(2,6,7,3),(3,7,4,0)]
    ob=solid(name,vs,fs,mat,parent);grain(ob,d)
    if col:ob['collision']=C.col_mesh(name,vs,fs,col,kind=kind,walkable=walkable,parent=parent).name
    return ob
def hull2d(points):
    pts=sorted(set((round(u,6),round(v,6)) for u,v in points))
    if len(pts)<3:return pts
    def half(seq):
        h=[]
        for p in seq:
            while len(h)>=2 and (h[-1][0]-h[-2][0])*(p[1]-h[-2][1])-(h[-1][1]-h[-2][1])*(p[0]-h[-2][0])<=1e-9:h.pop()
            h.append(p)
        return h
    lo=half(pts);hi=half(reversed(pts));return lo[:-1]+hi[:-1]
def join(objs,name):
    objs=[o for o in objs if o.type=='MESH']
    for o in objs:
        for mod in list(o.modifiers):C.apply(o)
    bpy.ops.object.select_all(action='DESELECT')
    for o in objs:o.select_set(True)
    bpy.context.view_layer.objects.active=objs[0];bpy.ops.object.join();ob=bpy.context.view_layer.objects.active;ob.name=name;return ob
def add(name,size,loc,mat,parent,bevel=.008,collision=True):
    ob=C.box(name,size,loc,M[mat],bevel,parent,collision,local=True)
    # Wood families: the grain runs along the longest side of the board, not along world X.
    if M[mat].get('grain'):grain(ob,[(1,0,0),(0,1,0),(0,0,1)][max(range(3),key=lambda i:size[i])])
    return ob
def begin(pid,category,container=None,size='medium',mount=None):
    C.bc.reset_scene();mats();root=C.empty('PROP_'+pid);root['id']=pid;root['category']=category;root['front']='design -Y';root['source']='project original procedural kit';root['licence']='project original'
    if container:
        root['container']=container;root['size']=size;root['search_s']=4 if size=='small' else 6;root['lootable']=True
    if mount:root['mount']=mount
    return root
def slot(root,pos,index=0):return C.empty('LOOT_SLOT_'+str(index),pos,root)
def movable(ob,name,kind,pivot,root,axis='Z',max_deg=100,ajar=12,travel=.36,min_deg=0):
    co=[o for o in bpy.context.scene.objects if o.name==ob.get('collision')]
    ob.name=kind+'_'+name;C.parent_keep(ob,root)
    mw=ob.matrix_world.copy();shift=Vector(pivot);ob.data.transform(Matrix.Translation(-shift));ob.location=shift
    ob['axis']=axis;ob['ajar']=ajar;ob['pose']='ajar';ob['pose_unit']='metres' if kind=='OPEN_DRAWER' else 'degrees'
    if kind=='OPEN_DRAWER':ob['travel_m']=travel;ob['closed_location']=list(shift);ob.location.y-=ajar
    else:ob['min_deg']=min_deg;ob['max_deg']=max_deg;ob['closed_rotation_deg']=0;ob.rotation_euler['XYZ'.index(axis)]=math.radians(ajar)
    # Collision follows the moving part; rows also carry this parent link.
    for c in co:
        # The closed collision was made in the same root frame. Place in closed local pose.
        c.parent=ob;c.matrix_parent_inverse=Matrix.Identity(4);c.location=-shift
    return ob
def shell(root,w,d,h,mat='cream',thick=.025,bottom=.08,back=True,top=True,feet=True):
    # Sides and back stop under the top panel and the base sits between the sides, so no two outside faces
    # share a plane (the old full-height sides z-fought with the top).
    hs=h-bottom-(thick if top else 0)
    add('Carcass_L',(thick,d,hs),(-w/2+thick/2,0,bottom+hs/2),mat,root)
    add('Carcass_R',(thick,d,hs),(w/2-thick/2,0,bottom+hs/2),mat,root)
    add('Carcass_Base',(w-2*thick,d,thick),(0,0,bottom+thick/2),'liner',root)
    if top:add('Carcass_Top',(w,d,thick),(0,0,h-thick/2),mat,root)
    if back:
        hb=hs-thick;add('Carcass_Back',(w-2*thick,thick,hb),(0,d/2-thick/2,bottom+thick+hb/2),'liner',root)
    if feet and bottom>0:
        for x in (-w*.36,w*.36):
            for y in (-d*.3,d*.3):add('Foot',(.055,.055,bottom),(x,y,bottom/2),'post',root)
def pull(parent,face,length=.13,vertical=False,depth=.022):
    """Bar pull on two stand-offs. `face` is the point on the front face (the face looks toward -Y)."""
    x,y,z=face
    if vertical:
        add('Handle',(.018,.018,length),(x,y-depth,z),'steel',parent,.005,False)
        for dz in (-length*.36,length*.36):add('Handle_Post',(.012,depth+.002,.012),(x,y-depth/2,z+dz),'steel',parent,.002,False)
    else:
        add('Handle',(length,.018,.018),(x,y-depth,z),'steel',parent,.005,False)
        for dx in (-length*.36,length*.36):add('Handle_Post',(.012,depth+.002,.012),(x+dx,y-depth/2,z),'steel',parent,.002,False)
def handle(parent,pos,w=.13):
    pull(parent,(pos[0],pos[1]+.022,pos[2]),w)
def door(root,w,d,h,x0,x1,z0,z1,mat='cream',index=0,hinge='left',t=.025):
    """Overlay door 1 mm in front of the carcass. The pivot is the hinge edge of its back face, so it swings
    outward (-Y) without passing through the carcass: a left hinge opens with negative angles, a right one positive."""
    yb=-d/2-.001;ob=add('Door',(x1-x0,t,z1-z0),((x0+x1)/2,yb-t/2,(z0+z1)/2),mat,root,.008)
    left=hinge=='left';pivot=(x0 if left else x1,yb,z0)
    if left:ob=movable(ob,str(index),'OPEN_DOOR',pivot,root,ajar=-12,max_deg=0,min_deg=-100)
    else:ob=movable(ob,str(index),'OPEN_DOOR',pivot,root,ajar=12,max_deg=100)
    # Local frame: the hinge edge is at x=0, the leaf runs toward sx*X and its front face is at y=-t.
    width=x1-x0;sx=1 if left else -1
    pull(ob,(sx*(width-.055),-t,(z1-z0)*.56),.15,vertical=True)
    for zz in (.11,z1-z0-.11):add('Hinge',(.016,.016,.06),(sx*.006,-.007,zz),'steel',ob,.003,False)
    return ob
def cabinet(root,w,d,h,mode='doors',mat='cream',wall=False):
    metal=M[mat]['phys']=='sheet_metal';thick=.012 if metal else .025;bottom=0 if wall else .08
    shell(root,w,d,h,mat,thick=thick,bottom=bottom,feet=not wall)
    if mode=='drawers':
        # Drawer box hangs on the carcass sides (1 mm runner clearance) and is glued to the back of its front.
        ft=.012 if metal else .027;yb=-d/2-.001;iw=w-2*thick-.002;depth=d-thick-.03;yc=yb+depth/2
        for n in range(3):
            z0=bottom+.02+n*(h-bottom-.04)/3;zh=(h-bottom-.04)/3-.012;hz=zh*.75
            dr=add('Drawer_Front',(w-.02,ft,zh),(0,yb-ft/2,z0+zh/2),mat,root)
            dr=movable(dr,str(n),'OPEN_DRAWER',(0,0,0),root,axis='-Y',ajar=.04,travel=depth*.8)
            # Geometry is expressed in closed root coordinates under the sliding part.
            add('Drawer_Bottom',(iw-.03,depth,.012),(0,yc,z0+.022),'liner',dr,.003)
            for sx in (-1,1):add('Drawer_Side',(.015,depth,hz),(sx*(iw/2-.0075),yc,z0+.016+hz/2),'liner',dr,.003)
            add('Drawer_Back',(iw-.03,.015,hz),(0,yb+depth-.0075,z0+.016+hz/2),'liner',dr,.003)
            pull(dr,(0,yb-ft,z0+zh*.62),min(.18,w*.3));slot(dr,(0,yc,z0+.05),n)
    else:
        z0=bottom+.02
        door(root,w,d,h,-w/2+.003,-.004,z0,h-.035,mat,0,'left');door(root,w,d,h,.004,w/2-.003,z0,h-.035,mat,1,'right')
        sd=d-thick-.015
        for n,z in enumerate((bottom+(h-bottom)*.34,bottom+(h-bottom)*.66)):
            add('Shelf',(w-2*thick,sd,.022),(0,(.015-thick)/2,z),'liner',root,.003);slot(root,(0,-.03,z+.03),n)
def chest(root,w,d,h,mat='olive',kind='OPEN_LID',wood=False):
    """Walls stand on two skids, the lid rests on the walls and hinges on its back bottom edge (cracked 7 deg)."""
    t=.024 if wood else .010;lid_t=.025 if wood else .012;foot=.03 if w>.6 else .02
    hw=h-foot-lid_t;zc=foot+hw/2
    for x in (-w/2+t/2,w/2-t/2):add('Wall_Side',(t,d,hw),(x,0,zc),mat,root,.004)
    for y in (-d/2+t/2,d/2-t/2):add('Wall_End',(w-2*t,t,hw),(0,y,zc),mat,root,.004)
    add('Floor',(w-2*t,d-2*t,t),(0,0,foot+t/2),'wood' if wood else mat,root,.003)
    # A darker inner floor liner makes the cracked gap read as an opening.
    add('Floor_Liner',(w-2*t-.004,d-2*t-.004,.004),(0,0,foot+t+.002),'dark',root,.001,False)
    lid=add('Lid',(w+.02,d+.02,lid_t),(0,0,foot+hw+lid_t/2),mat,root,.006)
    lid=movable(lid,'0',kind,(0,d/2+.01,foot+hw),root,axis='X',max_deg=0,ajar=-7,min_deg=-105)
    # Carry handle in the lid's local frame (origin = back bottom edge of the lid).
    hx=min(w*.2,.12);yc=-(d+.02)/2
    for sx in (-1,1):add('Handle_Post',(.016,.016,.032),(sx*hx,yc,lid_t+.015),'steel',lid,.003,False)
    add('Handle',(2*hx+.03,.024,.02),(0,yc,lid_t+.038),'dark',lid,.006,False)
    for x in (-w*.3,w*.3):add('Clasp',(.034,.012,.06),(x,-d/2-.0055,foot+hw-.036),'steel',root,.004,False)
    for y in (-d/2+.03,d/2-.03):add('Skid',(w-.004,.045,foot),(0,y,foot/2),'post' if wood else 'dark',root,.006,False)
    if wood:
        for z in (foot+.06,foot+hw-.06):
            for y in (-d/2-.015,d/2+.015):add('Batten',(w,.03,.07),(0,y,z),'post',root)
    slot(root,(0,0,foot+t+.03))
def ellipse_ring(w,d,s,z,segments):
    return [(w/2*math.cos(k*2*math.pi/segments)*s,d/2*math.sin(k*2*math.pi/segments)*s,z) for k in range(segments)]
def open_bag(root,backpack=False):
    # Convex bulging wall rings with a genuine opening and a darker inner lining. The base sits on Z=0.
    w,d,h=(.34,.22,.47) if backpack else (.66,.34,.30);segments=20;top_s=.80
    rings=[ellipse_ring(w,d,s,z,segments) for z,s in ((0,.80),(.06,.99),(h*.7,1),(h,top_s))]
    verts=[v for r in rings for v in r];faces=[]
    for r in range(3):
        for k in range(segments):q=(k+1)%segments;faces.append((r*segments+k,r*segments+q,(r+1)*segments+q,(r+1)*segments+k))
    faces.append(tuple(reversed(range(segments))))
    ob=C.mesh('Bag_Canvas',verts,faces,M['fabric'],root)
    bm=bmesh.new();bm.from_mesh(ob.data);bmesh.ops.recalc_face_normals(bm,faces=bm.faces);bm.to_mesh(ob.data);bm.free()
    sol=ob.modifiers.new('Sewn fabric thickness','SOLIDIFY');sol.thickness=.006;C.apply(ob);C.parent_keep(ob,root)
    C.box('Bag_Lining',(w*.62,d*.6,.012),(0,0,.012),M['cloth_sand'],.005,root,False)
    # Rolled rim binding around the opening.
    rim=C.mesh('Bag_Rim',[v for z in (h-.012,h+.006) for v in ellipse_ring(w,d,top_s+.006,z,segments)]+
               [v for z in (h+.006,h-.012) for v in ellipse_ring(w,d,top_s-.03,z,segments)],
               [(r*segments+k,r*segments+(k+1)%segments,((r+1)%4)*segments+(k+1)%segments,((r+1)%4)*segments+k)
                for r in range(4) for k in range(segments)],M['cloth_sand'],root)
    bm=bmesh.new();bm.from_mesh(rim.data);bmesh.ops.recalc_face_normals(bm,faces=bm.faces);bm.to_mesh(rim.data);bm.free()
    # Perimeter collision only; the loot cavity remains empty.
    for x in (-w*.43,w*.43):C.col_box('Bag_End',(x-.025,-d*.35,0),(x+.025,d*.35,h*.8),'fabric',parent=root)
    for y in (-d*.4,d*.4):C.col_box('Bag_Side',(-w*.38,y-.025,0),(w*.38,y+.025,h*.85),'fabric',parent=root)
    # Elliptic flap that covers the opening, hinged on the back of the rim and lifted ~28 deg (half open).
    fs=top_s+.01;fl=C.mesh('Flap',[v for z in (h+.006,h+.018) for v in ellipse_ring(w,d,fs,z,segments)],
                       [tuple(reversed(range(segments))),tuple(range(segments,2*segments))]+
                       [(k,(k+1)%segments,segments+(k+1)%segments,segments+k) for k in range(segments)],M['fabric'],root)
    bm=bmesh.new();bm.from_mesh(fl.data);bmesh.ops.recalc_face_normals(bm,faces=bm.faces);bm.to_mesh(fl.data);bm.free()
    co=C.col_box('Flap',(-w*fs/2,-d*fs/2,h+.006),(w*fs/2,d*fs/2,h+.018),'fabric',parent=root);fl['collision']=co.name
    flap=movable(fl,'Flap','OPEN_LID',(0,d*fs/2,h+.006),root,axis='X',max_deg=0,ajar=-28,min_deg=-120)
    pull(flap,(0,-d*fs+.004,.006),.08,depth=.016)
    if backpack:
        for sx in (-1,1):C.bar('HandleRoot',(sx*.045,d*.44,h*.80),(sx*.045,d*.60,h*.93),.022,M['cloth_sand'],root)
        C.bar('HandleGrip',(-.06,d*.60,h*.93),(.06,d*.60,h*.93),.024,M['cloth_sand'],root)
    else:
        for sx in (-1,1):
            x0,x1=sx*(w*.5+.005),sx*(w*.5+.05)
            for y in (-d*.16,d*.16):C.bar('HandleRoot',(x0-sx*.02,y,h*.55),(x1,y,h*.62),.024,M['fabric'],root)
            C.bar('HandleGrip',(x1,-d*.16-.012,h*.62),(x1,d*.16+.012,h*.62),.026,M['cloth_sand'],root)
    if backpack:
        # Shoulder straps down the back (+Y) and a front pocket (-Y) make it read as a backpack.
        for sx in (-1,1):
            x=sx*w*.22
            C.bar('Strap',(x,d*.36,h*.92),(x,d*.60,h*.55),.03,M['cloth_sand'],root)
            C.bar('Strap',(x,d*.60,h*.55),(x,d*.40,h*.10),.03,M['cloth_sand'],root)
        C.box('Front_Pocket',(w*.62,.05,h*.36),(0,-d*.47,h*.30),M['fabric'],.018,root,False)
        C.box('Pocket_Zip',(w*.56,.012,.016),(0,-d*.47-.026,h*.45),M['cloth_sand'],.004,root,False)
    else:
        # Duffel: a bone end panel on each end and a shoulder strap over the top.
        for sx in (-1,1):C.box('End_Panel',(.03,d*.66,h*.62),(sx*w*.5,0,h*.42),M['cloth_sand'],.012,root,False)
    slot(root,(0,0,.06))
def lathe(name,prof,bands,parent,steps=12,loc=(0,0,0),rot=None,smooth=45,rmod=None,ring=False):
    """Revolve (r,z) around Z; one material key per profile band. Start and end the profile on the axis to close it,
    or pass ring=True for a closed cross-section (a torus-like band; one more band joins the last point to the first).
    rmod(i) scales the radius of the i-th segment vertex (pleats, ribs)."""
    verts=[];rows=[]
    for r,z in prof:
        if r<1e-6:rows.append([len(verts)]*steps);verts.append((0,0,z))
        else:
            rows.append(list(range(len(verts),len(verts)+steps)))
            verts+=[(r*(rmod(i) if rmod else 1)*math.cos(2*math.pi*i/steps),r*(rmod(i) if rmod else 1)*math.sin(2*math.pi*i/steps),z) for i in range(steps)]
    if ring:rows.append(rows[0])
    faces=[];mi=[]
    for j in range(len(rows)-1):
        for i in range(steps):
            f=[]
            for v in (rows[j][i],rows[j][(i+1)%steps],rows[j+1][(i+1)%steps],rows[j+1][i]):
                if v not in f:f.append(v)
            if len(f)>=3:faces.append(tuple(f));mi.append(bands[j])
    m4=Matrix.Translation(Vector(loc))@(rot.to_4x4() if rot is not None else Matrix.Identity(4))
    verts=[tuple(m4@Vector(v)) for v in verts]
    me=bpy.data.meshes.new(name);me.from_pydata(verts,[],faces);me.update();keys=sorted(set(mi))
    for k in keys:me.materials.append(M[k])
    for p,m in zip(me.polygons,mi):p.material_index=keys.index(m)
    bm=bmesh.new();bm.from_mesh(me);bmesh.ops.recalc_face_normals(bm,faces=bm.faces);bm.to_mesh(me);bm.free()
    ob=bpy.data.objects.new(name,me);bpy.context.scene.collection.objects.link(ob);C.uv(ob)
    r=M[keys[0]].get('repeat_m',1)
    if r!=1:
        for l in ob.data.uv_layers[0].data:l.uv/=r
    C.parent_keep(ob,parent)
    if smooth:C.bc.shade_smooth(ob,smooth)
    return ob
def tube(name,pts,r,mat,parent,sides=6,closed=False,up=None,smooth=50):
    """Round tube along a polyline (radius per point allowed). Closed loops need no caps; open ends are capped."""
    pts=[Vector(p) for p in pts];n=len(pts);rs=list(r) if isinstance(r,(list,tuple)) else [r]*n;T=[]
    for i in range(n):
        if closed:d=(pts[(i+1)%n]-pts[i]).normalized()+(pts[i]-pts[i-1]).normalized()
        elif i==0:d=pts[1]-pts[0]
        elif i==n-1:d=pts[-1]-pts[-2]
        else:d=(pts[i+1]-pts[i]).normalized()+(pts[i]-pts[i-1]).normalized()
        T.append(d.normalized())
    ref=Vector(up) if up else T[0].orthogonal();verts=[]
    for i in range(n):
        ref=ref-T[i]*ref.dot(T[i])
        if ref.length<1e-6:ref=T[i].orthogonal()
        ref.normalize();b=T[i].cross(ref)
        c=max(.5,T[i].dot((pts[(i+1)%n]-pts[i]).normalized())) if (closed or 0<i<n-1) else 1
        for k in range(sides):
            a=2*math.pi*k/sides;verts.append(tuple(pts[i]+(ref*math.cos(a)+b*math.sin(a))*rs[i]/c))
    faces=[]
    for i in range(n if closed else n-1):
        j=(i+1)%n
        for k in range(sides):faces.append((i*sides+k,i*sides+(k+1)%sides,j*sides+(k+1)%sides,j*sides+k))
    if not closed:faces+=[tuple(reversed(range(sides))),tuple(range((n-1)*sides,n*sides))]
    return solid(name,verts,faces,mat,parent,smooth)
def torus(name,R,r,mat,parent,seg=24,sides=6,loc=(0,0,0),rot=None,squash=None,smooth=50):
    """Ring around local Z. `squash(angle)->(radial scale, z offset)` deforms it (sagging inflatables)."""
    verts=[];faces=[]
    for i in range(seg):
        a=2*math.pi*i/seg;rr,dz=(1,0) if squash is None else squash(a)
        for k in range(sides):
            b=2*math.pi*k/sides;rad=R+r*math.cos(b);verts.append((rad*math.cos(a),rad*math.sin(a),dz+r*rr*math.sin(b)))
    for i in range(seg):
        for k in range(sides):
            j=(i+1)%seg;faces.append((i*sides+k,j*sides+k,j*sides+(k+1)%sides,i*sides+(k+1)%sides))
    m4=Matrix.Translation(Vector(loc))@(rot.to_4x4() if rot is not None else Matrix.Identity(4))
    return solid(name,[tuple(m4@Vector(v)) for v in verts],faces,mat,parent,smooth)
def stalks(name,base,h,parent,rng,n=5,spread=.5,r=.006,mat='deadplant'):
    """A dead plant: n dry stalks that lean out and droop, joined into one object."""
    obs=[];base=Vector(base)
    for i in range(n):
        a=rng.uniform(0,2*math.pi)+i*2*math.pi/n;lean=rng.uniform(.25,1)*spread;L=h*rng.uniform(.55,1)
        d=Vector((math.cos(a),math.sin(a),0))
        mid=base+d*lean*L*.35+Vector((0,0,L*.62));tip=mid+d*lean*L*.75+Vector((0,0,L*rng.uniform(-.12,.3)))
        obs.append(tube(name,[base,mid,tip],[r,r*.8,r*.35],mat,parent,sides=3,smooth=None))
        if rng.random()<.6:
            # a curled dry leaf hanging off the stalk
            p=mid+(tip-mid)*rng.uniform(.2,.6);lv=[tuple(p),tuple(p+d*.05+Vector((0,0,-.035))),tuple(p+d.cross(Vector((0,0,1)))*.03+Vector((0,0,-.05)))]
            vs=lv+[tuple(Vector(v)+Vector((0,0,.004))) for v in lv];obs.append(solid(name,vs,[(0,1,2),(5,4,3),(0,3,4,1),(1,4,5,2),(2,5,3,0)],mat,parent))
    return join(obs,name)
def pot(name,loc,h,rt,parent,soil=True,mat='terracotta',steps=10,rot=None):
    """Tapered garden pot with a rolled rim, real inside wall and a soil top (or an empty inside)."""
    rb=rt*.74
    inner=[(rt-.02,h-.045),(0,h-.045)] if soil else [(rb-.012,.028),(0,.028)]
    prof=[(0,0),(rb,0),(rt,h-.034),(rt+.012,h-.034),(rt+.012,h),(rt-.008,h)]+inner
    bands=[mat]*6+['pot_soil' if soil else mat]
    return lathe(name,prof,bands,parent,steps,loc,rot)
def crack_star(name,O,U,V,N,cu,cv,box,parent,rng,rays=5):
    """Painted crack lines on a pane: thin opaque bars that straddle the glass, so they read from both sides."""
    O,U,V,N=(Vector(a) for a in (O,U,V,N));obs=[];u0,u1,v0,v1=box
    for i in range(rays):
        a=2*math.pi*i/rays+rng.uniform(-.4,.4);L=rng.uniform(.18,.42)
        eu=min(max(cu+math.cos(a)*L,u0+.03),u1-.03);ev=min(max(cv+math.sin(a)*L,v0+.03),v1-.03)
        mu=cu+(eu-cu)*.5+rng.uniform(-.03,.03);mv=cv+(ev-cv)*.5+rng.uniform(-.03,.03)
        for (pu,pv),(qu,qv) in (((cu,cv),(mu,mv)),((mu,mv),(eu,ev))):
            obs.append(plank(name,O+pu*U+pv*V,O+qu*U+qv*V,.007,.011,N,'crack',parent))
    return join(obs,name)
def greenhouse(root):
    """Rebuilt 2026-10-11 (user: "the greenhouse looks really bad", "you can walk through the greenhouses").
    An aluminium apex greenhouse on a concrete kerb: dark sage powder-coated frame (studs, mid rails, gutters, roof
    bars, ridge), glass panes set in the frame, a sliding door slid open on its track, slab path, soil beds, two
    aluminium staging benches with dead plants in pots, a grow bag with canes. Abandoned: three panes gone (a shard
    left in the frame), five cracked, a pot knocked onto the path, dry leaves.
    Collision: every glazed run gets a 15 mm `glass` volume (bullets pass) plus a coincident `player_clip` volume
    (players stop); runs break at missing panes. Same 4.0 x 5.6 m footprint, door at -Y (1.055 m x 1.915 m clear: the 1.0 m minimum for doors)."""
    root['pivot']='ground centre';root['rebuilt']='2026-10-11: aluminium apex greenhouse, player-proof glazing, staging, abandoned'
    M['gh_frame']=C.material('GreenhouseFrame','sheet_metal','fibercement_panel',(.17,.25,.19),rough=.5)
    M['crack']=C.material('GlassCrack','glass',None,(.80,.86,.86),rough=.3)
    M['gh_soil']=C.material('GreenhouseSoil','soil','garden_soil')
    M['slab']=C.material('GreenhouseSlab','paving','concrete_smooth',(.95,.92,.88))
    M['growbag']=C.material('GrowBag','plastic','fibercement_panel',(.30,.37,.20),rough=.6)
    M['tray']=C.material('SeedTray','plastic',None,(.03,.035,.035),rough=.6)
    M['cane']=C.material('BambooCane','wood_thin',None,(.45,.35,.17),rough=.7)
    M['can']=C.material('WateringCan','plastic','fibercement_panel',(.30,.45,.42),rough=.55)
    W2,D2,He=2.0,2.8,1.75;th=math.radians(23);s=math.tan(th);ct,st=math.cos(th),math.sin(th);Hr=He+W2*s;Lr=W2/ct
    zr=lambda x:He+(W2-abs(x))*s
    rng=random.Random(311)
    planes={'L':((-W2,0,0),(0,1,0),(0,0,1),(-1,0,0)),'R':((W2,0,0),(0,1,0),(0,0,1),(1,0,0)),
            'RL':((-W2,0,He),(0,1,0),(ct,0,st),(-st,0,ct)),'RR':((W2,0,He),(0,1,0),(-ct,0,st),(st,0,ct)),
            'F':((0,-D2,0),(1,0,0),(0,0,1),(0,-1,0)),'B':((0,D2,0),(1,0,0),(0,0,1),(0,1,0))}
    ys=[-D2+.8*k for k in range(8)];zb,zm=.16,.85;dx=.55;Dt=1.97
    panes=[]
    for pl in ('L','R'):
        for b in range(7):
            panes.append((pl,'low',b,[(ys[b],zb),(ys[b+1],zb),(ys[b+1],zm),(ys[b],zm)]))
            panes.append((pl,'up',b,[(ys[b],zm),(ys[b+1],zm),(ys[b+1],He),(ys[b],He)]))
    for pl in ('RL','RR'):
        for b in range(7):panes.append((pl,'roof',b,[(ys[b],0),(ys[b+1],0),(ys[b+1],Lr),(ys[b],Lr)]))
    def gable(pl,xs,tag):
        for b in range(len(xs)-1):
            x0,x1=xs[b],xs[b+1]
            panes.append((pl,'low'+tag,b,[(x0,zb),(x1,zb),(x1,zm),(x0,zm)]))
            panes.append((pl,'up'+tag,b,[(x0,zm),(x1,zm),(x1,zr(x1))]+([(0,Hr)] if x0<0<x1 else [])+[(x0,zr(x0))]))
    gable('B',[-2,-1.2,-.4,.4,1.2,2],'');gable('F',[-2,-1.2,-dx],'_l');gable('F',[dx,1.2,2],'_r')
    panes.append(('F','transom',0,[(-dx,Dt),(dx,Dt),(dx,zr(dx)),(0,Hr),(-dx,zr(dx))]))
    missing={('RR','roof',4),('R','up',5),('F','low_r',1)}
    cracked={('F','up_l',0),('R','low',1),('RL','roof',2),('B','up',3),('R','up',2),('F','transom',0)}
    for pl,g,i,poly in panes:
        O,U,V,N=planes[pl]
        if (pl,g,i) in missing:
            (u0,v0),(u1,_)=poly[0],poly[1];su=1 if u1>u0 else -1
            sh=[(u0,v0),(u0+su*.27,v0),(u0+su*.10,v0+.13),(u0+su*.05,v0+.30),(u0,v0+.36)]
            vs,fs=poly_prism(sh,O,U,V,N,-.003,.003);solid('Glass_Shard',vs,fs,'glass',root);continue
        vs,fs=poly_prism(poly,O,U,V,N,-.003,.003);solid('Glazing_'+pl,vs,fs,'glass',root)
        if (pl,g,i) in cracked:
            us=[p[0] for p in poly];vv=[p[1] for p in poly];box=(min(us),max(us),min(vv),max(vv))
            crack_star('Glass_Crack',O,U,V,N,box[0]+(box[1]-box[0])*rng.uniform(.3,.7),box[2]+(box[3]-box[2])*rng.uniform(.3,.65),box,root,rng)
    # Collision: one glass + one coincident player-clip prism per contiguous run of panes; missing panes split runs.
    groups={}
    for pl,g,i,poly in panes:groups.setdefault((pl,g),[]).append((i,poly))
    for (pl,g),items in groups.items():
        run=[]
        for i,poly in sorted(items,key=lambda t:t[0])+[(None,None)]:
            if poly is not None and (pl,g,i) not in missing:run.append(poly);continue
            if run:
                O,U,V,N=planes[pl];vs,fs=poly_prism(hull2d([p for q in run for p in q]),O,U,V,N,-.0075,.0075)
                C.col_mesh('Glass_'+pl+'_'+g,vs,fs,'glass',parent=root)
                C.col_mesh('Glass_'+pl+'_'+g+'_PlayerClip',vs,fs,'glass',kind='player_clip',parent=root)
            run=[]
    def bar(name,a,b,w,d,nrm,col=False):return plank(name,a,b,w,d,nrm,'gh_frame',root,col='sheet_metal' if col else None)
    # Kerb and base rails (split at the door).
    for sx in (-1,1):
        add('GH_Kerb',(.14,2*D2+.14,.10),(sx*W2,0,.05),'concrete',root,.012)
        add('GH_BaseRail',(.05,2*D2,.06),(sx*W2,0,.13),'gh_frame',root,0,False)
    add('GH_Kerb',(2*W2-.14,.14,.10),(0,D2,.05),'concrete',root,.012);add('GH_BaseRail',(2*W2-.05,.05,.06),(0,D2,.13),'gh_frame',root,0,False)
    fl=W2-.07-dx-.0225
    for sx in (-1,1):
        add('GH_Kerb',(fl,.14,.10),(sx*(dx+.0225+fl/2),-D2,.05),'concrete',root,.012)
        add('GH_BaseRail',(W2-.025-dx-.0225,.05,.06),(sx*(dx+.0225+(W2-.025-dx-.0225)/2),-D2,.13),'gh_frame',root,0,False)
    add('GH_Threshold',(2*dx-.045,.06,.015),(0,-D2,.0075),'gh_frame',root,.003,False)
    for sx in (-1,1):
        for sy in (-1,1):add('GH_CornerPost',(.055,.055,He-.08),(sx*W2,sy*D2,.10+(He-.08)/2),'gh_frame',root,.004)
        for b in range(1,7):bar('GH_Stud',(sx*W2,ys[b],zb),(sx*W2,ys[b],He),.035,.044,(1,0,0))
        bar('GH_MidRail',(sx*W2,-D2,zm),(sx*W2,D2,zm),.03,.036,(1,0,0))
        add('GH_Gutter',(.10,2*D2+.12,.075),(sx*(W2+.02),0,He),'gh_frame',root,.006)
        for b in range(8):bar('GH_RoofBar',(sx*W2,ys[b],He),(0,ys[b],Hr),.05 if b in (0,7) else .035,.044,(sx*st,0,ct))
    add('GH_Ridge',(.07,2*D2+.06,.09),(0,0,Hr),'gh_frame',root,.006)
    for x in (-1.2,-.4,.4,1.2):bar('GH_GablePost',(x,D2,zb),(x,D2,zr(x)),.035,.044,(0,1,0))
    for x in (-1.2,1.2):bar('GH_GablePost',(x,-D2,zb),(x,-D2,zr(x)),.035,.044,(0,1,0))
    for x in (-dx,dx):bar('GH_DoorPost',(x,-D2,0),(x,-D2,zr(x)),.045,.05,(0,1,0),col=True)
    for z in (zm,He):
        bar('GH_GableRail',(-W2,D2,z),(W2,D2,z),.03,.036,(0,1,0))
        for a,b in ((-W2,-dx),(dx,W2)):bar('GH_GableRail',(a,-D2,z),(b,-D2,z),.03,.036,(0,1,0))
    bar('GH_DoorHeader',(-dx,-D2,Dt-.02),(dx,-D2,Dt-.02),.04,.044,(0,1,0))
    # Sliding door, slid open in front of the left bays on its top track (static: garden props never animate).
    yd=-D2-.05;lx0,lx1=-1.58,-.58;lz0,lz1=.02,Dt-.045
    add('GH_DoorTrack',(2.2,.03,.025),(-.5,yd,Dt-.0075),'gh_frame',root,.003,False)
    for x in (-1.2,-dx,dx):add('GH_TrackBracket',(.03,.045,.022),(x,-D2-.0335,Dt-.0075),'gh_frame',root,.002,False)
    for x in (lx0+.12,lx1-.12):add('GH_DoorHanger',(.03,.012,Dt-.02-lz1),(x,yd,(lz1+Dt-.02)/2),'gh_frame',root,.002,False)
    for x in (lx0+.02,lx1-.02):bar('GH_DoorStile',(x,yd,lz0),(x,yd,lz1),.04,.03,(0,1,0))
    for z in (lz0+.02,zm,lz1-.02):bar('GH_DoorRail',(lx0+.04,yd,z),(lx1-.04,yd,z),.04,.026,(0,1,0))
    dpl=((0,yd,0),(1,0,0),(0,0,1),(0,-1,0))
    for z0,z1 in ((lz0+.02,zm),(zm,lz1-.02)):
        vs,fs=poly_prism([(lx0+.02,z0),(lx1-.02,z0),(lx1-.02,z1),(lx0+.02,z1)],*dpl,-.003,.003);solid('Glazing_Door',vs,fs,'glass',root)
    vs,fs=poly_prism([(lx0+.02,lz0+.02),(lx1-.02,lz0+.02),(lx1-.02,lz1-.02),(lx0+.02,lz1-.02)],*dpl,-.0075,.0075)
    C.col_mesh('Glass_Door',vs,fs,'glass',parent=root);C.col_mesh('Glass_Door_PlayerClip',vs,fs,'glass',kind='player_clip',parent=root)
    # Floor: slab path (a little uneven) between soil beds.
    for sx in (-1,1):add('GH_Bed',(W2-.07-.30,2*D2-.14,.025),(sx*(.30+(W2-.07-.30)/2),0,.0125),'gh_soil',root,.004,False)
    for k in range(9):
        sl=add('GH_Slab',(.58,.58,.035),(0,0,0),'slab',root,.008,False)
        sl.data.transform(Matrix.Translation((rng.uniform(-.02,.02),-2.4+.6*k,.0175+rng.uniform(-.006,.004)))@Matrix.Rotation(math.radians(rng.uniform(-2.5,2.5)),4,'Z'))
    # Staging: aluminium legs and rails, slatted top and a lower shelf.
    def staging(xa,xb,ya,yb,zt=.78):
        ny=3 if yb-ya>3 else 2
        for x in (xa+.02,xb-.02):
            for k in range(ny):
                y=ya+.02+(yb-ya-.04)*k/(ny-1);add('Staging_Leg',(.03,.03,zt-.03),(x,y,(zt-.03)/2),'gh_frame',root,0,False)
            add('Staging_Rail',(.035,yb-ya,.03),(x,(ya+yb)/2,zt-.015),'gh_frame',root,0,False)
            add('Staging_ShelfRail',(.025,yb-ya-.03,.025),(x,(ya+yb)/2,.30),'gh_frame',root,0,False)
        for y in (ya+.02,yb-.02):add('Staging_End',(xb-xa-.075,.03,.025),((xa+xb)/2,y,zt-.0125),'gh_frame',root,0,False)
        n=7;pitch=(xb-xa)/n
        for k in range(n):add('Staging_Slat',(pitch-.016,yb-ya,.012),(xa+pitch*(k+.5),(ya+yb)/2,zt+.006),'gh_frame',root,0,False)
        ns=max(4,int((yb-ya)/.45))
        for k in range(ns):add('Staging_ShelfSlat',(xb-xa-.012,.07,.01),((xa+xb)/2,ya+.08+(yb-ya-.16)*k/(ns-1),.3175),'gh_frame',root,0,False)
        C.col_box('Staging_Top',(xa,ya,zt-.03),(xb,yb,zt+.012),'sheet_metal',parent=root)
        C.col_box('Staging_Frame',(xa,ya,0),(xb,yb,zt-.03),'sheet_metal',kind='player_clip',parent=root)
        return zt+.012
    zt=staging(-1.92,-1.37,-2.2,2.45)
    for k,y in enumerate((-1.9,-1.45,-.9,-.35,.4,1.05,1.7)):
        if k in (2,5):
            tr=add('Seed_Tray',(.34,.22,.05),(-1.645,y,zt+.025),'tray',root,.006,False);add('Tray_Soil',(.32,.20,.012),(-1.645,y,zt+.044),'pot_soil',root,.003,False)
            for j in range(3):stalks('Seedling',(-1.645+rng.uniform(-.12,.12),y+rng.uniform(-.07,.07),zt+.05),.09,root,rng,n=2,spread=.8,r=.003)
            continue
        h=rng.uniform(.14,.22);rt=h*.55;x=-1.645+rng.uniform(-.06,.06)
        pot('Pot',(x,y,zt),h,rt,root,steps=10)
        stalks('Dead_Plant',(x,y,zt+h-.045),rng.uniform(.25,.5),root,rng,n=rng.choice((3,4,5)))
    # watering can left on the bench
    can=C.bc.cylinder('Watering_Can',.08,.2,loc=(-1.66,2.15,zt+.10),verts=10,mat=M['can'],bevel=.01,segments=1,smooth=40);C.apply(can);C.parent_keep(can,root)
    plank('Watering_Spout',(-1.66,2.07,zt+.07),(-1.66,1.86,zt+.24),.02,.02,(1,0,0),'can',root)
    tube('Watering_Handle',[(-1.66,2.22,zt+.18),(-1.66,2.2,zt+.27),(-1.66,2.08,zt+.27),(-1.66,2.08,zt+.2)],.011,'can',root,sides=5)
    zt=staging(1.37,1.92,.2,2.45)
    for y in (.5,1.15):
        h=.18;pot('Pot',(1.645,y,zt),h,h*.55,root);stalks('Dead_Plant',(1.645,y,zt+h-.045),.42,root,rng,n=4)
    for j in range(3):pot('Pot_Stack',(1.645,1.85,zt+j*.035),.14,.08,root,soil=False,steps=10)
    # Grow bag on the right bed with three dead tomato plants on canes.
    gb=C.bc.box('Grow_Bag',(.40,1.05,.11),loc=(1.0,-1.55,.025+.055),mat=M['growbag'],bevel=.045,segments=2,smooth=40);C.apply(gb);C.parent_keep(gb,root)
    for k,y in enumerate((-1.9,-1.55,-1.2)):
        lean=(-.05+.05*k,.04*(k-1))
        plank('Cane',(1.0,y,.08),(1.0+lean[0],y+lean[1],1.45),.012,.012,(1,0,0),'cane',root)
        stalks('Dead_Tomato',(1.0,y,.135),.95,root,rng,n=4,spread=.3,r=.008)
    # A pot knocked onto the path, soil spilled.
    fallen=pot('Pot_Fallen',(0,0,0),.2,.11,root,rot=Matrix.Rotation(math.radians(90),3,'Y'));fallen.data.transform(Matrix.Translation((.12,.85,.035+.12))@Matrix.Rotation(math.radians(35),4,'Z'))
    sp=C.bc.sphere('Spilled_Soil',.16,loc=(-.08,.75,.035),scale=(1,.75,.12),segments=10,rings=5,mat=M['pot_soil']);C.apply(sp);C.parent_keep(sp,root)
    for k in range(12):
        x,y=rng.uniform(-1.8,1.8),rng.uniform(-2.6,2.6);z=.04 if abs(x)<.3 else .03
        a=rng.uniform(0,6.3);d=Vector((math.cos(a),math.sin(a),0));e=Vector((-d.y,d.x,0));p=Vector((x,y,z))
        lv=[p,p+d*.07+e*.02,p+d*.11,p+d*.06-e*.025];vs=[tuple(v) for v in lv]+[tuple(v+Vector((0,0,.003))) for v in lv]
        solid('Dry_Leaf',vs,[(3,2,1,0),(4,5,6,7),(0,1,5,4),(1,2,6,5),(2,3,7,6),(3,0,4,7)],'deadplant',root)
def carport(root,pergola=False):
    w,d,h=(5.0,4.0,2.6) if pergola else (7.6,5.6,3.0765)
    for x in (-w/2+.10,w/2-.10):
        for y in (-d/2+.10,d/2-.10):add('Post',(.18,.18,h),(x,y,h/2),'sleeper',root,.012)
    for y in (-d/2+.08,d/2-.08):add('Beam',(w,.20,.23),(0,y,h-.05),'sleeper',root)
    if pergola:
        for k in range(11):add('Rafter',(.12,d+.3,.16),(-w/2+k*w/10,0,h+.08),'sleeper',root,.008)
    else:
        add('Coping',(w+.18,d+.18,.18),(0,0,h),'cream',root)
        add('Roof',(w-.10,d-.10,.035),(0,0,h+.106),'flat_roof',root,.005)
        add('Rear_Wall',(w,.14,h-.16),(0,d/2,h/2),'wood',root)
        # Short side wings, rather than a wall across the open front.
        for x in (-w/2,w/2):add('Screen',(.10,d*.35,h-.3),(x,d*.325,h/2),'wood',root)
def fence(root,mesh_site=False,gate=False,width_override=None):
    width=width_override if width_override is not None else (2 if gate else (2.5 if mesh_site else 2))
    for x in (-width/2,width/2):add('Post',(.07,.07,2 if mesh_site else 1.2),(x,0,(2 if mesh_site else 1.2)/2),'tube' if mesh_site else 'picket_post',root)
    leaf=C.empty('GateLeaf') if gate else root
    # A gate leaf stops 25 mm short of the hinge post and 10 mm short of the latch post, so it swings clear.
    lx0,lx1=(-width/2+.06,width/2-.045) if gate else (-width/2,width/2)
    for z in ((.10,1.90) if mesh_site else (.25,.80)):
        add('Rail',(lx1-lx0,.022 if mesh_site else .030,.035 if mesh_site else .065),((lx0+lx1)/2,0,z),'tube' if mesh_site else 'picket',leaf)
    if mesh_site:
        # Real open lattice: 5mm wires, no opaque backing sheet.
        for k in range(13):add('Mesh_Wire',(.005,.005,1.8),(-width/2+k*width/12,0,1),'steel',leaf,.001,False)
        for k in range(10):add('Mesh_Wire',(width,.005,.005),(0,0,.10+k*.20),'steel',leaf,.001,False)
    else:
        for k in range(15):
            x=lx0+.07+k*(lx1-lx0-.14)/14
            add('Picket',(.065,.020,1.03),(x,-.016,.62),'picket',leaf,.005)
    if gate:
        # All leaves remain independent; attach the hinge to an actual mesh.
        kids=[o for o in C.visuals() if o.parent==leaf]
        bpy.ops.object.select_all(action='DESELECT')
        for o in kids:o.select_set(True)
        bpy.context.view_layer.objects.active=kids[0];bpy.ops.object.join();ob=bpy.context.object;C.apply(ob);C.parent_keep(ob,root)
        for c in list(bpy.context.scene.objects):
            if c.parent==leaf:C.parent_keep(c,root)
        bpy.data.objects.remove(leaf,do_unlink=True)
        ob=movable(ob,'Garden','OPEN_DOOR',(lx0,0,0),root,ajar=95,max_deg=110)
        ob['ajar']=12;ob['pose']='open'
        for c in list(bpy.context.scene.objects):
            if c.name.startswith('COL_') and 'Post' not in c.name:
                c.parent=ob;c.matrix_parent_inverse=Matrix.Identity(4);c.location=(-lx0,0,0)
        # Hinge pins on the post reach the pivot, so the leaf is carried by its post.
        for z in (.25,.80):add('Hinge_Pin',(lx0+.002-(-width/2+.032),.02,.045),((lx0+.002-width/2+.032)/2,0,z),'steel',root,.003,False)
def planter(root):
    w,d,h=2.4,1.2,.48
    for x in (-w/2+.05,w/2-.05):add('Planter_End',(.10,d,h),(x,0,h/2),'sleeper',root)
    for y in (-d/2+.05,d/2-.05):add('Planter_Wall',(w-.20,.10,h),(0,y,h/2),'sleeper',root)
    add('Soil',(w-.20,d-.20,.08),(0,0,h-.12),'soil',root)
def bookcase(root):
    shell(root,1.3,.36,1.9,'oak_bookcase',bottom=.06)
    rng=random.Random(63)
    for n,z in enumerate((.10,.46,.82,1.18,1.54)):
        add('Shelf',(1.25,.335,.022),(0,-.0125,z),'oak_bookcase',root,.004)
        x=-.57
        while x<.55:
            w=rng.uniform(.045,.10);h=rng.uniform(.20,.30)
            add('Book',(w,.20,h),(x+w/2,-.04,z+.0105+h/2),rng.choice(('sage','clay','cream','fabric')),root,.004,False);x+=w+.015
def furniture(root,pid):
    if pid=='dining_table':
        add('Table_Top',(1.8,.9,.055),(0,0,.765),'oak_table',root)
        for x in (-.73,.73):
            for y in (-.32,.32):add('Table_Leg',(.085,.085,.7375),(x,y,.36875),'oak_table_leg',root)
        # Aprons under the top tie the legs together (the legs used to stop 17 mm short of the top).
        for y in (-.345,.345):add('Table_Apron',(1.46,.025,.08),(0,y,.6975),'oak_table_leg',root,.004)
        for x in (-.755,.755):add('Table_Apron',(.025,.64,.08),(x,0,.6975),'oak_table_leg',root,.004)
    elif pid=='bed':
        add('Bed_Frame',(1.7,2.1,.24),(0,0,.21),'oak_bed',root)
        # Legs carry the frame; it used to float 9 cm above the floor.
        for x in (-.78,.78):
            for y in (-.98,.98):add('Bed_Leg',(.08,.08,.09),(x,y,.045),'oak_bed',root,.006)
        add('Mattress',(1.6,2.0,.22),(0,0,.44),'cloth_sand',root,.05)
        add('Headboard',(1.74,.065,.82),(0,1.0275,.50),'oak_bed',root)
        for x in (-.40,.40):add('Pillow',(.62,.43,.12),(x,.68,.59),'cream',root,.05,False)
        add('Blanket',(1.62,1.1,.035),(0,-.30,.5665),'fabric',root,.012,False)
    else:bookcase(root)
def pole(root):
    add('Pole',(.24,.24,6.4),(0,0,3.2),'concrete',root,.028)
    add('Crossbar',(1.4,.14,.14),(0,0,6.15),'wood',root)
    add('Junction_Box',(.33,.28,.55),(0,-.18,4.65),'cream',root)
    for x in (-.55,0,.55):add('Insulator',(.09,.09,.16),(x,0,6.298),'cream',root,.015,False)
def concrete_barrier(root):
    """Original cast Jersey profile; its knee needs two convex collision prisms."""
    root['pivot']='ground centre';root['nominal_size_m']=[2,.65,1.05]
    root['profile']='Jersey base ramp and narrow upper taper'
    M['barrier_cream']=C.material('BarrierCream','concrete','fibercement_panel',(.94,.91,.82))
    M['barrier_orange']=C.material('BarrierOrange','concrete','fibercement_panel',(.88,.32,.09))
    profile=[(-.325,0),(.325,0),(.325,.12),(.155,.43),(.09,1.05),(-.09,1.05),(-.155,.43),(-.325,.12)]
    def prism(points):
        n=len(points);vs=[(x,y,z) for x in (-1,1) for y,z in points]
        fs=[tuple(reversed(range(n))),tuple(range(n,2*n))]
        fs += [(k,(k+1)%n,(k+1)%n+n,k+n) for k in range(n)]
        return vs,fs
    vs,fs=prism(profile);body=C.mesh('Barrier_CastConcrete',vs,fs,M['concrete'],root)
    body['lod1_mesh']=json.dumps(dict(vertices=vs,faces=fs),separators=(',',':'))
    C.bc.add_bevel(body,.022,segments=1,limit='NONE');C.apply(body)
    body.modifiers.new('Export triangles','TRIANGULATE');C.apply(body);C.bc.shade_smooth(body,30)
    for loop in body.data.uv_layers[0].data:loop.uv/=M['concrete']['repeat_m']
    for name,points in (
        ('BaseRamp',[(-.325,0),(.325,0),(.325,.12),(.155,.43),(-.155,.43),(-.325,.12)]),
        ('UpperTaper',[(-.155,.43),(.155,.43),(.09,1.05),(-.09,1.05)]),
    ):
        vs,fs=prism(points);co=C.col_mesh('Barrier_'+name,vs,fs,'concrete',parent=root)
        body['collision_'+name]=co.name
    # Painted bands are thin face geometry, following the tapered cast face.
    # They use existing shared paint textures and add no collision thickness.
    z0,z1=.57,.89;left,right=-.78,.78
    def paint(name,points,mat,side,offset):
        vs=[(x,side*(.155-(z-.43)*(.065/.62)+offset),z) for x,z in points]
        face=tuple(range(len(vs))) if side<0 else tuple(reversed(range(len(vs))))
        ob=C.mesh(name,vs,[face],M[mat],root)
        for loop in ob.data.uv_layers[0].data:loop.uv/=M[mat]['repeat_m']
        ob['surface_detail']='painted marking; visual only'
    stripes=(-.64,-.18,.28)
    starts=[(left,left)]+[(x+.15,x+.34) for x in stripes]
    stops=[(x,x+.19) for x in stripes]+[(right,right)]
    for side,label in ((-1,'Front'),(1,'Back')):
        for index,((a0,a1),(b0,b1)) in enumerate(zip(starts,stops)):
            paint('Barrier_'+label+'_CreamBand_'+str(index),[(a0,z0),(b0,z0),(b1,z1),(a1,z1)],'barrier_cream',side,.002)
        for index,x in enumerate(stripes):
            paint('Barrier_'+label+'_OrangeStripe_'+str(index),[(x,z0),(x+.15,z0),(x+.34,z1),(x+.19,z1)],'barrier_orange',side,.002)

def hedge_frame(root):
    # Posts stop under the header (their sides were coplanar with it) and the base sits on the ground.
    for x in (-2,0,2):add('Frame_Post',(.16,.16,2.71),(x,0,1.355),'sleeper_dark',root)
    add('Frame_Header',(4.16,.16,.20),(0,0,2.81),'sleeper_dark',root)
    add('Frame_Base',(4.0,.10,.12),(0,0,.06),'sleeper_dark',root)
def privacy(root,gate=False):
    root['privacy_screen']=True;root['exception']='User requested tall dark timber garden dividers, 2026-10-09'
    w,h=2,2.2
    for x in (-1,1):add('Privacy_Post',(.09,.09,h),(x,0,h/2),'fence_dark_post',root)
    group=C.empty('PrivacyLeaf') if gate else root
    # Boards are fixed to the face of the rails (they used to hang 1 cm in front of them). A gate leaf stops short of
    # both posts so it swings clear of them.
    lx0,lx1=(-.895,.943) if gate else (-1,1)
    for z in (.22,1.80):add('Privacy_Rail',(lx1-lx0,.055,.09),((lx0+lx1)/2,.0275,z),'fence_dark_post',group)
    n=19 if gate else 20;pitch=(lx1-lx0-.006)/n if gate else .10
    for k in range(n):
        x=(lx0+.003+pitch/2+k*pitch) if gate else (-1+.05+k*.10)
        add('Privacy_Board',(pitch-.003,.020,h-.12),(x,-.0095,h/2),'fence_dark',group,.002)
    if gate:
        kids=[o for o in C.visuals() if o.parent==group]
        bpy.ops.object.select_all(action='DESELECT')
        for o in kids:o.select_set(True)
        bpy.context.view_layer.objects.active=kids[0];bpy.ops.object.join();ob=bpy.context.object;C.apply(ob);C.parent_keep(ob,root)
        cols=[o for o in bpy.context.scene.objects if o.parent==group and o.name.startswith('COL_')]
        for co in cols:C.parent_keep(co,root)
        bpy.data.objects.remove(group,do_unlink=True);ob=movable(ob,'Privacy','OPEN_DOOR',(lx0,.0175,0),root,ajar=95,max_deg=110);ob['ajar']=12;ob['pose']='open'
        for co in cols:co.parent=ob;co.matrix_parent_inverse=Matrix.Identity(4);co.location=(-lx0,-.0175,0)
        pull(ob,(lx1-lx0-.09,-.037,1.0),.16,vertical=True)
        for z in (.22,1.80):add('Hinge_Pin',(lx0+.002+.958,.02,.05),((lx0+.002-.958)/2,.0275,z),'steel',root,.003,False)
def rear_garage(root):
    w,d,h=4.6,5.6,3.2
    for x in (-w/2+.10,w/2-.10):add('RearGarage_Side',(.20,d,h-.12),(x,0,(h-.12)/2),'printed',root)
    add('RearGarage_Back',(w-.40,.20,h-.12),(0,d/2-.1,(h-.12)/2),'printed',root)
    add('RearGarage_Lintel',(w,.30,.24),(0,-d/2+.10,h-.24),'concrete',root)
    add('RearGarage_Coping',(w+.14,d+.14,.14),(0,0,h-.07),'concrete',root)
    add('RearGarage_Membrane',(w-.18,d-.18,.025),(0,0,h+.0105),'flat_roof',root,.004)
    add('RearGarage_Floor',(w-.2,d-.1,.05),(0,0,.025),'concrete',root)
def lockup_garage(root,door='closed',tint=(.30,.38,.46)):
    """Lock-up garage for the end of the drive (user playtest note 2026-10-11: garages against the boundary, with
    doors, some closed, one half-open, one open). Printed-concrete walls and piers, a concrete lintel, a flat roof with
    coping and membrane, a concrete floor slab, steel door tracks and an up-and-over steel door with vertical ribs:
    closed in the opening, half-open (tilted out on its arms, 1.0 m clear under its lower edge: slide or crouch in) or
    open (lifted flat under the roof, a third of it out as a canopy). Shelving with tins on the back wall.
    3.3 x 5.6 m, door at -Y, ground centre origin; floor top 0.05 m."""
    root['pivot']='ground centre';root['door_state']=door
    M['door']=C.material('LockupDoor_'+door,'sheet_metal','truck_paint_white',tint,rough=.55)
    M['rib']=C.material('LockupDoorRib_'+door,'sheet_metal','truck_paint_white',tuple(c*.82 for c in tint),rough=.6)
    W,D,H=3.3,5.6,2.6;t=.2;yf=-D/2;ow=2.5;oh=2.15
    for sx in (-1,1):
        add('Lockup_Side',(t,D,H),(sx*(W/2-t/2),0,H/2),'printed',root)
        add('Lockup_Pier',((W-2*t-ow)/2,t,oh),(sx*(ow/2+(W-2*t-ow)/4),yf+t/2,oh/2),'printed',root)
    add('Lockup_Back',(W-2*t,t,H),(0,D/2-t/2,H/2),'printed',root)
    add('Lockup_Lintel',(W-2*t,t,H-oh),(0,yf+t/2,oh+(H-oh)/2),'concrete',root)
    add('Lockup_Roof',(W,D+.14,.12),(0,0,H+.06),'concrete',root)   # no side overhang: a row of lock-ups abuts cleanly
    add('Lockup_Membrane',(W,D,.02),(0,0,H+.13),'flat_roof',root,.004,False)
    add('Lockup_Floor',(W-2*t,D-t-.02,.05),(0,.01,.025),'concrete',root)
    for sx in (-1,1):   # door tracks under the ceiling and the pivot arms' brackets
        add('Lockup_Track',(.04,2.3,.05),(sx*(ow/2-.03),yf+t+1.15,oh-.04),'steel',root,.003,False)
        add('Lockup_ArmBracket',(.05,.08,.30),(sx*(ow/2+.03),yf+t+.06,1.35),'steel',root,.003,False)
    # the door: bottom edge B and top edge T in (y, z); outer face normal (-dz, dy) of the unit vector B->T
    yd=yf+.12
    B,T={'closed':((yd,.06),(yd,oh-.02)),'half':((yd-.95,1.05),(yd+.90,oh-.13)),'open':((yd-.70,oh-.05),(yd+1.38,oh-.05))}[door]
    d=Vector((0,T[0]-B[0],T[1]-B[1])).normalized();n=Vector((0,-d.z,d.y))
    w=ow-.04;a=Vector((0,B[0],B[1]));b=Vector((0,T[0],T[1]))
    plank('Lockup_Door',a,b,w,.035,n,'door',root,col='sheet_metal',walkable=door=='open')
    for k in range(15):   # pressed vertical ribs on the outer face
        x=-w/2+.09+k*(w-.18)/14;o=n*(.0175+.006)+Vector((x,0,0))
        plank('Lockup_DoorRib',a+o+d*.04,b+o-d*.04,.03,.012,n,'rib',root)
    plank('Lockup_DoorHandle',a+n*.03+d*.25+Vector((-.12,0,0)),a+n*.03+d*.25+Vector((.12,0,0)),.025,.02,n,'steel',root)
    # shelving with a few tins on the back wall
    for z in (.45,1.05,1.65):
        add('Lockup_Shelf',(1.8,.36,.025),(.3,D/2-t-.2,z),'steel',root,.003,False)
        for k in range(3):
            x=-.35+k*.32+.05*((k*7+int(z*10))%3);add('Lockup_Tin',(.16,.16,.20),(x,D/2-t-.22,z+.1125),'yellow' if k%2 else 'olive',root,.01,False)
    for sx in (-.6,1.2):add('Lockup_ShelfPost',(.04,.04,1.85),(sx,D/2-t-.2,.925),'steel',root,.003,False)
    C.col_box('Lockup_Shelving',(-.6,D/2-t-.38,0),(1.2,D/2-t-.02,1.85),'sheet_metal',parent=root)
def prism_mesh(name,verts,mat,parent):
    # Closed six-sided slab from 8 corner points (top quad first), with outward normals.
    fs=[(0,1,2,3),(4,7,6,5),(0,4,5,1),(1,5,6,2),(2,6,7,3),(3,7,4,0)]
    ob=C.mesh(name,verts,fs,M[mat],parent)
    bm=bmesh.new();bm.from_mesh(ob.data);bmesh.ops.recalc_face_normals(bm,faces=bm.faces);bm.to_mesh(ob.data);bm.free()
    return ob,fs
SHIPLAP_TEX_PITCH=.15   # course pitch painted into wood_shed_shiplap (8 courses per 1.2 m tile)
def shed(root):
    """Rebuilt 2026-10-11 (user: "the shed looks really bad"). A timber apex shed on bearers: horizontal shiplap
    boards (each a tilted board with a real shadow line), sage-painted corner trims, architraves, bargeboards, fascia
    and finials, a felt-shingle roof with real overhang and a ridge cap, a ledged-and-braced door (OPEN_DOOR, hung
    open outward), a cracked four-light window, a T-hinged door with an open padlock on its staple, and inside
    studs, rafters, a ridge board and a shelf. Abandoned: a slipped board and moss on the roof.
    Same 2.8 x 3.4 m footprint and door at -Y. Doorway: 1.014 m clear between the linings, 1.875 m above the floor."""
    root['pivot']='ground centre';root['rebuilt']='2026-10-11: timber apex shed, shiplap, felt roof, ledged door, window'
    M['shiplap']=family('ShedShiplap','wood_thin','wood_shed_shiplap')
    M['shed_liner']=family('ShedLiner','wood_thin','wood_fence_boards',(.58,.56,.6))
    M['shed_paint']=family('ShedPaintCream','wood_thin','wood_painted_white_worn',(.97,.94,.86))
    M['bearer']=family('ShedBearer','wood_thick','wood_rough_sleeper',(.75,.72,.7))
    M['felt']=C.material('ShedFelt','cladding','roof_shingle_dark_lichen')
    M['ridge']=C.material('ShedRidge','cladding','roof_ridge_verge')
    M['iron']=C.material('BlackIron','sheet_metal',None,(.035,.035,.038),rough=.5,metal=.6)
    M['moss']=C.material('RoofMoss','foliage_thin',None,(.085,.12,.035),rough=.95)
    M['crack']=C.material('GlassCrack','glass',None,(.80,.86,.86),rough=.3)
    M['tin']=C.material('PaintTin','sheet_metal','metal_scaffold_tube')
    W2,D2,ct,Zf,Ze=1.40,1.70,.045,.095,2.0;xi=W2-ct;yi=D2-ct;deg=math.radians(25)
    s=math.tan(deg);XU=1.425;zu=lambda x:Ze+(XU-abs(x))*s;apex=zu(0)
    p,z0=.15,.02;D=z0+13*p;dw=.525;wy0,wy1,wz0,wz1=-.75,.15,z0+7*p,z0+11*p
    rep=M['shiplap'].get('repeat_m',1);tp=SHIPLAP_TEX_PITCH or p;rng=random.Random(57)
    XZ=((0,0,0),(1,0,0),(0,0,1),(0,1,0));YZ=((0,0,0),(0,1,0),(0,0,1),(1,0,0))
    # Bearers, floor deck; one walkable floor collision box.
    for x in (-1.25,0,1.25):add('Shed_Bearer',(.075,3.36,.07),(x,0,.035),'bearer',root,.006,False)
    add('Shed_Floor',(2.8,3.4,.025),(0,0,Zf-.0125),'shed_liner',root,.003,False)
    C.col_box('Shed_Floor',(-W2-.022,-D2-.022,0),(W2+.022,D2+.022,Zf),'wood_thick',parent=root)
    # Wall cores (framing + sheathing seen from inside); tops follow the roof underside.
    def core(name,poly,frame,n0,n1,col=None):
        vs,fs=poly_prism(poly,*frame,n0,n1);solid(name,vs,fs,'shed_liner',root)
        if col:C.col_mesh(name,vs,fs,col,parent=root)
    side=lambda a,b,lo,top:[(a,lo),(b,lo),(b,top(b)),(a,top(a))]
    for sx in (-1,1):
        a,b=sorted((sx*xi,sx*W2));wall=lambda lo,hi:side(a,b,lo,hi)
        if sx<0:core('Shed_Wall_Side',wall(Zf,zu),XZ,-D2,D2,'wood_thin')
        else:
            core('Shed_Wall_Side',wall(Zf,lambda x:wz0),XZ,-D2,D2,'wood_thin');core('Shed_Wall_Side',wall(wz1,zu),XZ,-D2,D2,'wood_thin')
            core('Shed_Wall_Side',wall(wz0,lambda x:wz1),XZ,-D2,wy0,'wood_thin');core('Shed_Wall_Side',wall(wz0,lambda x:wz1),XZ,wy1,D2,'wood_thin')
    core('Shed_Wall_Back',[(-xi,Zf),(xi,Zf),(xi,Ze),(-xi,Ze)],XZ,yi,D2,'wood_thin')
    core('Shed_Gable_Back',[(-xi,Ze),(xi,Ze),(xi,zu(xi)),(0,apex),(-xi,zu(xi))],XZ,yi,D2,'wood_thin')
    for sx in (-1,1):core('Shed_Wall_Front',side(*sorted((sx*xi,sx*dw)),Zf,lambda x:Ze),XZ,-D2,-yi,'wood_thin')
    core('Shed_Header',[(-dw,D),(dw,D),(dw,Ze),(-dw,Ze)],XZ,-D2,-yi,'wood_thin')
    core('Shed_Gable_Front',[(-xi,Ze),(xi,Ze),(xi,zu(xi)),(0,apex),(-xi,zu(xi))],XZ,-D2,-yi,'wood_thin')
    # Shiplap: every board is tilted (22 mm proud at its foot, 11 mm at its head) so each course casts a shadow line.
    def board(wall,sign,us,zb,zt,k,lift=None):
        base=W2 if wall=='x' else D2;ua,ub,uc,ud=us
        P=lambda u,z,o:(sign*(base+o),u,z) if wall=='x' else (u,sign*(base+o),z)
        if abs(ud-uc)<1e-4:
            m=(uc+ud)/2;vs=[P(ua,zb,0),P(ub,zb,0),P(m,zt,0),P(ua,zb,.022),P(ub,zb,.022),P(m,zt,.011)]
            fs=[(0,2,1),(3,4,5),(0,1,4,3),(1,2,5,4),(2,0,3,5)]
        else:
            vs=[P(ua,zb,0),P(ub,zb,0),P(ud,zt,0),P(uc,zt,0),P(ua,zb,.022),P(ub,zb,.022),P(ud,zt,.011),P(uc,zt,.011)]
            fs=[(0,3,2,1),(4,5,6,7),(0,1,5,4),(1,2,6,5),(2,3,7,6),(3,0,4,7)]
        ob=solid('Shiplap_Board',vs,fs,'shiplap',root,repeat=False)
        along=Vector((0,1,0)) if wall=='x' else Vector((1,0,0))
        set_uv(ob,lambda co,n:((co.x if wall=='x' else co.y)/rep if abs(n.dot(along))>.7 else (co.y if wall=='x' else co.x)/rep,
                               (k*tp+(co.z-zb)*tp/p)/rep if abs(n.z)<.7 else (co.x if wall=='x' else co.y)/rep))
        if lift:ob.data.transform(lift)
        return ob
    for sx in (-1,1):
        for k in range(14):
            zb=z0+k*p;zt=min(zb+p,Ze)
            if sx>0 and wz0<=zb<wz1:spans=[(-D2,wy0),(wy1,D2)]
            elif sx>0 and k==4:spans=[(-D2,.45),(.45,D2)]
            else:spans=[(-D2,D2)]
            for ua,ub in spans:
                lift=None
                if sx>0 and k==4 and ua==.45:
                    # Abandoned: one board has lost its front nails and hangs from the last one at the back.
                    pv=Vector((W2,D2-.06,zb+p/2));lift=Matrix.Translation((.02,0,0))@Matrix.Translation(pv)@Matrix.Rotation(math.radians(8),4,'X')@Matrix.Translation(-pv)
                board('x',sx,(ua,ub,ua,ub),zb,zt,k,lift)
    hl=lambda z:min(W2+.022,XU-(z-Ze)/s) if z>Ze else W2+.022
    for sy in (-1,1):
        k=0
        while z0+k*p<apex-.01:
            zb=z0+k*p;zt=min(zb+p,apex);hb,ht=hl(zb),hl(zt) if zt<apex-1e-6 else 0
            if sy<0 and zb<D:
                for a,b in ((-hb,-dw),(dw,hb)):board('y',sy,(a,b,a,b),zb,zt,k)
            else:board('y',sy,(-hb,hb,-ht,ht),zb,zt,k)
            k+=1
    # Sage-painted corner trims, door architraves and jamb linings.
    for sx in (-1,1):
        for sy in (-1,1):
            add('Corner_Trim',(.09,.022,Ze-z0),(sx*(W2+.022-.045+.022),sy*(D2+.033),(z0+Ze)/2),'shed_paint',root,.004,False)
            add('Corner_Trim',(.022,.09,Ze-z0),(sx*(W2+.033),sy*(D2+.022-.045),(z0+Ze)/2),'shed_paint',root,.004,False)
        add('Door_Architrave',(.07,.022,D+.07-z0),(sx*(dw+.035),-(D2+.033),(z0+D+.07)/2),'shed_paint',root,.004,False)
        add('Door_Jamb',(.018,.067,D-Zf),(sx*(dw-.009),-(D2+.022)+.0335,(Zf+D)/2),'shed_paint',root,.002,False)
    add('Door_Head_Trim',(2*dw,.022,.07),(0,-(D2+.033),D+.035),'shed_paint',root,.004,False)
    # Window on the +X wall: glass in the middle of the wall, mullion and transom, painted frame and sill outside.
    xg=W2-ct/2;wy,wz=(wy0+wy1)/2,(wz0+wz1)/2
    add('Window_Glass',(.006,wy1-wy0+.03,wz1-wz0+.03),(xg,wy,wz),'glass',root,.001,False)
    C.col_box('Shed_Window',(xg-.0075,wy0,wz0),(xg+.0075,wy1,wz1),'glass',parent=root)
    add('Window_Mullion',(.034,.03,wz1-wz0),(xg,wy,wz),'shed_paint',root,.003,False)
    add('Window_Transom',(.03,wy1-wy0,.03),(xg,wy,wz),'shed_paint',root,.003,False)
    xo=W2+.022
    for y in (wy0-.03,wy1+.03):add('Window_Stile',(.022,.06,wz1-wz0),(xo+.011,y,wz),'shed_paint',root,.004,False)
    add('Window_Head',(.022,wy1-wy0+.12,.06),(xo+.011,wy,wz1+.03),'shed_paint',root,.004,False)
    add('Window_Sill',(.075,wy1-wy0+.18,.045),(W2+.0375,wy,wz0-.0225),'shed_paint',root,.006,False)
    crack_star('Window_Crack',(xg,0,0),(0,1,0),(0,0,1),(1,0,0),wy0+.2,wz0+.42,(wy0,wy1,wz0,wz1),root,rng,rays=6)
    # Roof: sarking slab with felt-shingle top, real eave and verge overhang.
    T=.03/math.cos(deg);xe=XU+.16;Yr=D2+.022+.12;rf=M['felt'].get('repeat_m',1)
    for sx in (-1,1):
        vs,fs=poly_prism([(0,apex),(sx*xe,zu(xe)),(sx*xe,zu(xe)+T),(0,apex+T)],*XZ,-Yr,Yr)
        ob=solid('Shed_Roof',vs,fs,'shed_liner',root);ob.data.materials.append(M['felt']);ob.data.polygons[4].material_index=1
        def ruv(co,n):
            if n.z>.5:return (co.y/rf,(xe-abs(co.x))/math.cos(deg)/rf)
            if abs(n.y)>.7:return (co.x/2,co.z/2)
            return (co.y/2,(co.x if abs(n.z)>.5 else co.z)/2)
        set_uv(ob,ruv)
        C.col_mesh('Shed_Roof',vs,fs,'cladding',parent=root)
        vs,fs=poly_prism([(0,apex+T),(sx*.13,apex+T-.13*s),(sx*.13,apex+T-.13*s+.014),(0,apex+T+.014)],*XZ,-Yr-.012,Yr+.012)
        ob=solid('Ridge_Cap',vs,fs,'ridge',root);set_uv(ob,lambda co,n:(co.y/2,abs(co.x)/2))
        add('Fascia',(.022,2*Yr,zu(xe)+T+.005-(zu(xe)-.10)),(sx*(xe+.011),0,(zu(xe)+T+.005+zu(xe)-.10)/2),'shed_paint',root,.004,False)
        for sy in (-1,1):
            x2=xe+.022;vs,fs=poly_prism([(0,apex+T+.025),(sx*x2,zu(x2)+T+.025),(sx*x2,zu(x2)+T-.12),(0,apex+T-.12)],*XZ,*sorted((sy*Yr,sy*(Yr+.024))))
            ob=solid('Bargeboard',vs,fs,'shed_paint',root);grain(ob,(sx*math.cos(deg),0,-math.sin(deg)))
        # Moss cushions on the felt: irregular clusters of low pads, densest near the eaves.
        for a,b,r in ((1.25,-1.3,.17),(1.1,.55,.14),(.45,1.35,.10),(1.3,1.5,.12))[:4 if sx>0 else 2]:
            for j in range(4):
                ra=r*rng.uniform(.45,1);aa=min(xe-.05,max(.12,a+rng.uniform(-.12,.12)));bb=b*sx+rng.uniform(-.18,.18)
                mo=C.bc.sphere('Roof_Moss',ra,scale=(1,rng.uniform(.6,.9),.15),segments=8,rings=4,mat=M['moss']);C.apply(mo)
                mo.data.transform(Matrix.Translation((sx*aa,bb,zu(aa)+T+.002))@Matrix.Rotation(sx*deg,4,'Y')@Matrix.Rotation(rng.uniform(0,3),4,'Z'));C.parent_keep(mo,root)
    for sy in (-1,1):add('Finial',(.05,.03,.36),(0,sy*(Yr+.039),apex+T+.03),'shed_paint',root,.006,False)
    # Inside: studs, rafters on a ridge board, a shelf with pots and a tin.
    for sx in (-1,1):
        for y in ((-1.2,-.8,.2,.75,1.25) if sx>0 else (-1.2,-.6,0,.6,1.2)):
            add('Stud',(.045,.045,zu(xi-.045)-.004-Zf),(sx*(xi-.0225),y,(Zf+zu(xi-.045)-.004)/2),'shed_liner',root,.004,False)
    for x in (-.95,.95):
        for sy in (-1,1):add('Stud',(.045,.045,zu(abs(x)+.0225)-.004-Zf),(x,sy*(yi-.0225),(Zf+zu(abs(x)+.0225)-.004)/2),'shed_liner',root,.004,False)
    add('Ridge_Board',(.03,2*yi,.12),(0,0,apex-.008-.06),'shed_liner',root,.004,False)
    for y in (-1.25,-.62,0,.62,1.25):
        for sx in (-1,1):plank('Rafter',(sx*(xi-.05),y,zu(xi-.05)-.026),(sx*.015,y,apex-.026),.045,.045,(0,1,0),'shed_liner',root)
    add('Shelf',(1.7,.24,.022),(0,yi-.12,1.15),'shed_liner',root,.004,False)
    for x in (-.6,.6):plank('Shelf_Bracket',(x,yi-.01,1.109),(x,yi-.2,1.109),.022,.06,(0,0,1),'shed_liner',root)
    pot('Shelf_Pot',(-.55,yi-.12,1.161),.16,.085,root,soil=False);pot('Shelf_Pot',(-.38,yi-.13,1.161),.13,.07,root,soil=False)
    tin=C.bc.cylinder('Paint_Tin',.085,.16,loc=(.35,yi-.12,1.161+.08),verts=12,mat=M['tin'],bevel=.006,segments=1,smooth=40);C.apply(tin);C.parent_keep(tin,root)
    # Ledged-and-braced door: seven boards, three ledges, two braces (rising from the hinge side), T-hinge straps,
    # a D-handle and a hasp. Hung on the -X jamb, it opens outward with negative angles; exported hanging open.
    lx0=-dw+.018+.003;lw=2*abs(lx0);yo=-(D2+.022);bz0,bz1=Zf+.008,D-.006;bw=lw/7;parts=[]
    for i in range(7):parts.append(add('Door_Board',(bw-.002,.022,bz1-bz0),(lx0+bw*(i+.5),yo+.011,(bz0+bz1)/2),'shed_paint',root,.004,False))
    ly=yo+.033;zl=(bz0+.2,(bz0+bz1)/2,bz1-.2)
    for z in zl:parts.append(add('Door_Ledge',(lw-.08,.022,.11),(0,ly,z),'shed_paint',root,.004,False))
    for za,zb in ((zl[0],zl[1]),(zl[1],zl[2])):parts.append(plank('Door_Brace',(lx0+.11,ly-.002,za+.05),(-lx0-.11,ly-.002,zb-.05),.09,.018,(0,1,0),'shed_paint',root))
    for z in (zl[0],zl[2]):
        parts.append(add('Hinge_Strap',(.44,.005,.034),(lx0+.22,yo-.0025,z),'iron',root,.0015,False))
        parts.append(add('Hinge_Strap_Tip',(.05,.007,.05),(lx0+.44,yo-.0035,z),'iron',root,.0015,False))
    parts.append(add('Door_Handle',(.018,.018,.16),(-lx0-.09,yo-.03,Zf+1.0),'iron',root,.004,False))
    for dz in (-.065,.065):parts.append(add('Door_Handle_Post',(.012,.03,.012),(-lx0-.09,yo-.015,Zf+1.0+dz),'iron',root,.002,False))
    parts.append(add('Hasp',(.13,.005,.034),(-lx0-.07,yo-.0025,Zf+1.22),'iron',root,.0015,False))
    leaf=join(parts,'Shed_Door');leaf['collision']=C.col_box('Shed_Door',(lx0,yo,bz0),(-lx0,yo+.044,bz1),'wood_thin',parent=root).name
    leaf=movable(leaf,'Shed','OPEN_DOOR',(-dw+.018,yo,bz0),root,ajar=-12,max_deg=0,min_deg=-105)
    leaf.rotation_euler.z=math.radians(-72);leaf['pose']='open'
    # Static ironmongery on the architraves: hinge plates and knuckles, the staple with an open padlock.
    for z in (zl[0],zl[2]):
        add('Hinge_Plate',(.055,.005,.11),(-dw-.035,yo-.0245,z),'iron',root,.0015,False)
        add('Hinge_Knuckle',(.018,.02,.07),(-dw+.008,yo-.012,z),'iron',root,.004,False)
    add('Staple',(.02,.026,.03),(dw+.035,yo-.035,Zf+1.22),'iron',root,.003,False)
    add('Padlock',(.045,.02,.05),(dw+.035,yo-.045,Zf+1.22-.075),'iron',root,.008,False)
    tube('Padlock_Shackle',[(dw+.02,yo-.045,Zf+1.22-.05),(dw+.02,yo-.045,Zf+1.22-.005),(dw+.05,yo-.045,Zf+1.22+.01)],.004,'iron',root,sides=4)
def rounded_square_loop(half_x,half_y,r,z,seg=5):
    """Counter-clockwise rounded rectangle at height z, the same vertex count for any size (loops can be lofted)."""
    r=max(.03,min(r,half_x-.01,half_y-.01));pts=[]
    for cx,cy,a0 in ((half_x-r,half_y-r,0),(-half_x+r,half_y-r,90),(-half_x+r,-half_y+r,180),(half_x-r,-half_y+r,270)):
        for k in range(seg+1):
            a=math.radians(a0+90*k/seg);pts.append((cx+r*math.cos(a),cy+r*math.sin(a),z))
    return pts
def loft_profile(name,half,radius,profile,mats_for_band,root,cap_bottom=True,cap_top=True,seg=5):
    """Sweep a (inset, z) profile around a rounded square: one closed solid with a material per profile band."""
    loops=[rounded_square_loop(half-i,half-i,radius-i,z,seg) for i,z in profile];n=len(loops[0])
    verts=[v for l in loops for v in l];faces=[];mi=[]
    for b in range(len(loops)-1):
        for k in range(n):
            q=(k+1)%n;faces.append((b*n+k,b*n+q,(b+1)*n+q,(b+1)*n+k));mi.append(mats_for_band[b])
    if cap_bottom:faces.append(tuple(reversed(range(n))));mi.append(mats_for_band[0])
    if cap_top:faces.append(tuple(range((len(loops)-1)*n,len(loops)*n)));mi.append(mats_for_band[-1])
    me=bpy.data.meshes.new(name);me.from_pydata(verts,[],faces);me.update()
    keys=sorted(set(mi));
    for key in keys:me.materials.append(M[key])
    for p,m in zip(me.polygons,mi):p.material_index=keys.index(m)
    bm=bmesh.new();bm.from_mesh(me);bmesh.ops.recalc_face_normals(bm,faces=bm.faces);bm.to_mesh(me);bm.free()
    ob=bpy.data.objects.new(name,me);bpy.context.scene.collection.objects.link(ob);C.uv(ob);C.parent_keep(ob,root)
    for loop in ob.data.uv_layers[0].data:loop.uv/=2.0
    C.bc.shade_smooth(ob,32)
    return ob
def hot_tub(root):
    """Rebuilt 2026-10-10 (audit: the old one was a closed cover block with no depth). An open acrylic spa:
    stained-wood cabinet skirt on a dark plinth, a thick cream rim, an inner wall down to a seat ledge on all four
    sides, a footwell, and a water surface 12 cm under the rim. Same 2.5 m footprint as before, 0.98 m tall."""
    root['pivot']='ground centre';root['rebuilt']='2026-10-10 prop audit: open basin with depth, seat ledge, rim and skirt'
    M['skirt']=family('HotTubSkirt','wood_thin','wood_decking_weathered',(.85,.8,.75))
    M['plinth']=C.material('HotTubPlinth','plastic',None,(.035,.04,.045),rough=.7)
    M['rim']=C.material('HotTubRim','plastic','fibercement_panel',(.86,.84,.78),rough=.5)
    M['shell']=C.material('HotTubShell','plastic','fibercement_panel',(.62,.80,.82),rough=.35)
    M['water']=C.material('HotTubWater','water',None,(.10,.42,.48),rough=.06,alpha=.62)
    M['pillow']=C.material('HotTubPillow','plastic',None,(.045,.05,.055),rough=.55)
    half,R=1.2,.30;zr=.98;zs=.55;zf=.25;zw=.86
    # inset from the outer skirt (negative = overhang), height
    profile=[(.05,0),(.05,.07),(0,.07),(0,.86),(-.03,.86),(-.03,zr-.015),(-.015,zr),(.20,zr),(.235,zr-.03),
             (.25,zs+.04),(.265,zs),(.62,zs),(.645,zs-.03),(.66,zf)]
    bands=['plinth','plinth','skirt','rim','rim','rim','rim','shell','shell','shell','shell','shell','shell']
    loft_profile('HotTub_Body',half,R,profile,bands,root,cap_bottom=True,cap_top=True)
    # Water: a flat translucent sheet that meets the inner wall 12 cm under the rim (the depth layer).
    wi=.235+(.25-.235)*(zr-.03-zw)/((zr-.03)-(zs+.04))
    wl=rounded_square_loop(half-wi+.002,half-wi+.002,R-wi,zw);n=len(wl)
    water=C.mesh('HotTub_Water',wl+[(x,y,z-.004) for x,y,z in wl],
                 [tuple(range(n)),tuple(reversed(range(n,2*n)))]+[(k,(k+1)%n,n+(k+1)%n,n+k) for k in range(n)],M['water'],root)
    bm=bmesh.new();bm.from_mesh(water.data);bmesh.ops.recalc_face_normals(bm,faces=bm.faces);bm.to_mesh(water.data);bm.free()
    # Head pillows on the two back corners, jets on the inner walls, a control pad on the rim.
    for sx in (-1,1):
        p=add('Pillow',(.30,.16,.18),(0,0,0),'pillow',root,.05,False)
        p.data.transform(Matrix.Translation((sx*(half-.36),half-.30,zr-.04))@Matrix.Rotation(sx*math.radians(45),4,'Z'))
    for x,y in ((-.45,-(half-.255)),(.45,-(half-.255)),(-(half-.255),.0),((half-.255),.0),(-.45,(half-.255)),(.45,(half-.255))):
        sx,sy=(1 if x>.5 else -1 if x<-.5 else 0),(1 if y>.5 else -1 if y<-.5 else 0)
        ob=C.bc.cylinder('Jet',.045,.03,loc=(x+sx*.012,y+sy*.012,.72),rot=(90 if sy else 0,0 if sy else 90,0),verts=12,mat=M['plinth'],bevel=.004,segments=1,smooth=None)
        C.apply(ob);C.parent_keep(ob,root)
    add('Control_Pad',(.20,.12,.03),(half-.40,-(half-.09),zr+.01),'plinth',root,.008,False)
    # Collision: solid rim walls, seat ledge, footwell floor, and water that only slows bullets.
    o=half+.03;i=half-.20;rc=R+.03;cc=o-rc
    for s in (-1,1):
        C.col_box('Tub_Wall_X',(min(s*i,s*o),-cc,0),(max(s*i,s*o),cc,zr),'wood_thick',parent=root)
        C.col_box('Tub_Wall_Y',(-cc,min(s*i,s*o),0),(cc,max(s*i,s*o),zr),'wood_thick',parent=root)
    # Rounded corners: a convex wedge per corner that follows the outer radius (square boxes stuck out 18 cm).
    for sx in (-1,1):
        for sy in (-1,1):
            ring=[(sx*(cc+rc*math.cos(math.radians(a))),sy*(cc+rc*math.sin(math.radians(a)))) for a in range(0,91,15)]
            pts=[(sx*(i-.025),sy*(i-.025))]+(ring if sx*sy>0 else ring[::-1])
            n=len(pts);vs=[(x,y,0) for x,y in pts]+[(x,y,zr) for x,y in pts]
            fs=[tuple(reversed(range(n))),tuple(range(n,2*n))]+[(k,(k+1)%n,n+(k+1)%n,n+k) for k in range(n)]
            C.col_mesh('Tub_Corner',vs,fs,'wood_thick',parent=root)
    f=half-.64
    for s in (-1,1):
        C.col_box('Tub_Seat_X',(min(s*f,s*i),-i,0),(max(s*f,s*i),i,zs),'plastic',parent=root)
        C.col_box('Tub_Seat_Y',(-f,min(s*f,s*i),0),(f,max(s*f,s*i),zs),'plastic',parent=root)
    C.col_box('Tub_Floor',(-f,-f,0),(f,f,zf),'plastic',parent=root)
    C.col_box('Tub_Water',(-i,-i,zf),(i,i,zw),'water',kind='bullet_only',walkable=False,parent=root)
def tex_material(name,phys,image,tint,rough=.8,repeat=1.0):
    """Shared art/textures detail image multiplied by a palette tint (exports as baseColorTexture x factor)."""
    m=C.material(name,phys,None,tint,rough=rough);m['repeat_m']=repeat
    nt=m.node_tree;p=next(n for n in nt.nodes if n.type=='BSDF_PRINCIPLED')
    ti=nt.nodes.new('ShaderNodeTexImage');ti.image=bpy.data.images.load(str(ROOT/'art/textures'/image),check_existing=True)
    mix=nt.nodes.new('ShaderNodeMix');mix.data_type='RGBA';mix.blend_type='MULTIPLY';mix.inputs[0].default_value=1
    mix.inputs[7].default_value=(*tint,1);nt.links.new(ti.outputs['Color'],mix.inputs[6]);nt.links.new(mix.outputs[2],p.inputs['Base Color'])
    return m
def sofa(root):
    """Rebuilt 2026-10-10 (audit: the old sofa was a box with moving cartons on the seat). A chunky three-seat sofa:
    rolled arms, a low back frame, three seat and three back cushions, short dark legs and one clay accent pillow.
    Same 2.5 x 0.9 m footprint and 0.8 m height as before, so the placed sofas keep fitting their rooms."""
    root['pivot']='ground centre';root['rebuilt']='2026-10-10 prop audit: real sofa instead of a box with cartons'
    M['sofa_fabric']=tex_material('SofaFabric','fabric','fabric_soft.png',(.20,.27,.36),.85,.8)
    M['sofa_dark']=tex_material('SofaFabricDark','fabric','fabric_soft.png',(.13,.18,.25),.88,.8)
    M['sofa_accent']=tex_material('SofaPillow','fabric','fabric_soft.png',(.62,.24,.12),.85,.6)
    W,D=2.5,.9;arm=.22;leg=.09;zb=leg+.28;back_d=.22
    for x in (-W/2+.10,W/2-.10):
        for y in (-D/2+.10,D/2-.10):add('Sofa_Leg',(.07,.07,leg+.01),(x,y,leg/2),'post',root,.012,False)
    add('Sofa_Base',(W-.02,D-.02,zb-leg),(0,0,(zb+leg)/2),'sofa_dark',root,.03)
    for sx in (-1,1):
        x=sx*(W/2-arm/2)
        add('Sofa_Arm',(arm,D,.62-leg-.11-.005),(x,0,leg+.005+(.62-leg-.11-.005)/2),'sofa_fabric',root,.04)
        ob=C.bc.cylinder('Sofa_ArmRoll',.115,D,loc=(x,0,.62-.11),rot=(90,0,0),verts=16,mat=M['sofa_fabric'],bevel=.02,
                         segments=2,smooth=60)
        C.apply(ob);C.parent_keep(ob,root)
    add('Sofa_Back',(W-2*arm+.02,back_d,.80-leg),(0,D/2-back_d/2,leg+(.80-leg)/2),'sofa_fabric',root,.05)
    cw=(W-2*arm)/3
    for k in range(3):
        x=-W/2+arm+cw*(k+.5)
        add('Seat_Cushion',(cw-.012,D-back_d-.02,.15),(x,-back_d/2-.005,zb+.075),'sofa_fabric',root,.045)
        c=add('Back_Cushion',(cw-.016,.17,.31),(0,0,0),'sofa_fabric',root,.05,False)
        c.data.transform(Matrix.Translation((x,D/2-back_d-.07,zb+.15+.155))@Matrix.Rotation(math.radians(-9),4,'X'))
    p=add('Accent_Pillow',(.38,.13,.34),(0,0,0),'sofa_accent',root,.06,False)
    p.data.transform(Matrix.Translation((-W/2+arm+.24,D/2-back_d-.21,zb+.15+.16))@Matrix.Rotation(math.radians(-14),4,'X')@Matrix.Rotation(math.radians(18),4,'Z'))
    # Collision: base, back and arms (upholstery stops nothing much: fabric).
    C.col_box('Sofa_Seat',(-W/2,-D/2,0),(W/2,D/2,zb+.15),'fabric',parent=root)
    C.col_box('Sofa_Back',(-W/2+arm,D/2-back_d,0),(W/2-arm,D/2,.80),'fabric',parent=root)
    for sx in (-1,1):C.col_box('Sofa_Arm',(min(sx*W/2,sx*(W/2-arm)),-D/2,0),(max(sx*W/2,sx*(W/2-arm)),D/2,.62),'fabric',parent=root)
def reuse(root,path,name=None):
    path=Path(path)
    if name:
        j,buf=read(path);idx=next(i for i,n in enumerate(j['nodes']) if n.get('name')==name)
        j['scenes']=[{'nodes':[idx]}];j['scene']=0;temp=CACHE/(name+'.glb');save(temp,j,buf);path=temp
    before=set(bpy.data.objects);bpy.ops.import_scene.gltf(filepath=str(path))
    obs=[o for o in bpy.data.objects if o not in before]
    if name:
        chosen=next(o for o in obs if o.name==name);keep={chosen,*chosen.children_recursive}
        for o in list(obs):
            if o not in keep:bpy.data.objects.remove(o,do_unlink=True)
        obs=list(keep)
    for o in obs:
        if o.name not in bpy.context.scene.collection.objects:bpy.context.scene.collection.objects.link(o)
        if o.parent is None:C.parent_keep(o,root)
        if o.type!='MESH':continue
        for m in o.data.materials:
            nm=m.name.lower();phys='plastic'
            if any(x in nm for x in ('wood','timber','oak','batten','plywood','shed')):phys='wood_thin'
            elif any(x in nm for x in ('fabric','cloth','cushion')):phys='fabric'
            elif 'glass' in nm:phys='glass'
            elif any(x in nm for x in ('steel','alu','rim','chassis','metal','truck','car','white','trim')):phys='sheet_metal'
            m['phys']=phys
    bpy.context.view_layer.update()
    return obs
def reused_collision(root,pid):
    if pid=='moving_truck':
        for x in (-1.245,1.245):C.col_box('Truck_Side',(x-.005,-4,1.05),(x+.005,4,3.2),'sheet_metal',parent=root)
        for z in (1.05,3.195):C.col_box('Truck_Plate',(-1.25,-4,z),(1.25,4,z+.01),'sheet_metal',parent=root)
        for y in (-3.995,3.995):C.col_box('Truck_End',(-1.25,y-.005,1.05),(1.25,y+.005,3.2),'sheet_metal',parent=root)
        # Engine/chassis are heavy; body and windows have their real thin material.
        C.col_box('Truck_Engine',(-.80,5.30,.2),(.80,6.25,.92),'metal_heavy',parent=root)
        for x in (-1.075,1.075):C.col_box('Truck_Cab_Plate',(x-.005,4,.1),(x+.005,6.4,1.05),'sheet_metal',parent=root)
        for z in (.10,2.395):C.col_box('Truck_Cab_Plate',(-1.08,4,z),(1.08,6.4,z+.01),'sheet_metal',parent=root)
        C.col_box('Truck_Chassis',(-.94,-3.7,.05),(.94,4.2,1.05),'metal_heavy',parent=root)
    else:
        obs=[o for o in C.visuals()];mn,mx=C.bc.world_bounds(obs)
        if pid=='hot_tub':
            w,d,h=mx.x-mn.x,mx.y-mn.y,mx.z
            for x in (mn.x+.08,mx.x-.08):C.col_box('Tub_End',(x-.08,mn.y,0),(x+.08,mx.y,h),'plastic',parent=root)
            for y in (mn.y+.08,mx.y-.08):C.col_box('Tub_Side',(mn.x+.16,y-.08,0),(mx.x-.16,y+.08,h),'plastic',parent=root)
            C.col_box('Tub_Base',(mn.x,mn.y,0),(mx.x,mx.y,.12),'plastic',parent=root)
        elif pid=='city_car':
            C.col_box('Car_Engine',(mn.x+.15,mx.y-.70,.14),(mx.x-.15,mx.y-.08,.76),'metal_heavy',parent=root)
            C.col_box('Car_Chassis',(mn.x+.1,mn.y+.1,.06),(mx.x-.1,mx.y-.1,.16),'metal_heavy',parent=root)
            for x in (mn.x+.005,mx.x-.005):C.col_box('Car_Body',(x-.005,mn.y,.16),(x+.005,mx.y,.82),'sheet_metal',parent=root)
            for y in (mn.y+.005,mx.y-.005):C.col_box('Car_End',(mn.x,y-.005,.16),(mx.x,y+.005,.82),'sheet_metal',parent=root)
            C.col_box('Car_Roof',(mn.x,mn.y,mx.z-.01),(mx.x,mx.y,mx.z),'sheet_metal',parent=root)
        else:C.col_box(pid,list(mn),list(mx),'wood_thin' if pid=='shed' else ('fabric' if pid in ('sofa','armchair') else 'metal_heavy'),parent=root)
    if pid in ('city_car','moving_truck'):
        # Exact visual glass triangles become 15mm prisms; no filled cab collider.
        number=0
        for ob in C.visuals():
            for face in ob.data.polygons:
                m=ob.data.materials[face.material_index]
                if m.get('phys')!='glass':continue
                ps=[ob.matrix_world@ob.data.vertices[k].co for k in face.vertices]
                if len(ps)<3:continue
                for i in range(1,len(ps)-1):
                    pts=[ps[0],ps[i],ps[i+1]];n=(pts[1]-pts[0]).cross(pts[2]-pts[0])
                    longest=max((pts[(k+1)%3]-pts[k]).length for k in range(3))
                    if n.length<.005 or n.length/longest<.006:continue
                    n.normalize();v=[tuple(p-n*.0075) for p in pts]+[tuple(p+n*.0075) for p in pts]
                    C.col_mesh('Vehicle_Glass_'+str(number),v,[(0,2,1),(3,4,5),(0,1,4,3),(1,2,5,4),(2,0,3,5)],'glass',parent=root);number+=1
def rose_blooms(root,w,d,h,n,seed,faces=('+x','-x','+y','-y','+z')):
    """Rose blooms for a FOL hedge volume of w x d x h (centred on X/Y, base on Z 0). The game grows the leaves
    (DIRECTION_LOG 18 / brief: never model leaves); these are only the flowers the user liked on the original
    Showhome's framed hedges, in clusters of 2-4, set 3-8 cm proud of the volume so they sit in the leaf cards.
    Each bush has a main colour, an accent and a little white. Visual only: no collision, bullets and players pass."""
    rng=random.Random(seed)
    cols={'pink':(.80,.30,.40),'red':(.50,.045,.07),'white':(.86,.82,.74),'apricot':(.90,.52,.30)}
    keys=list(cols);main_c=keys[seed%3];accent=keys[(seed+1)%3]
    mats={}
    for k,c in cols.items():
        m=C.material('Rose_'+k.title(),'foliage_thin',None,c,rough=.72);m.use_backface_culling=False;mats[k]=m
    buckets={k:([],[]) for k in cols}
    face_dirs={'+x':(Vector((1,0,0)),w/2,(1,2),(d,h)),'-x':(Vector((-1,0,0)),w/2,(1,2),(d,h)),'+y':(Vector((0,1,0)),d/2,(0,2),(w,h)),
               '-y':(Vector((0,-1,0)),d/2,(0,2),(w,h)),'+z':(Vector((0,0,1)),h,(0,1),(w,d))}
    areas=[(f,face_dirs[f][3][0]*face_dirs[f][3][1]) for f in faces]
    def bloom(p,nrm,r,key):
        vs,fs=buckets[key];base=len(vs);t=nrm.orthogonal().normalized();b=nrm.cross(t)
        vs.append(tuple(p+nrm*(r*.30)))
        for ring,(rr,lift) in enumerate(((r,0.0),(r*.55,r*.42))):
            for k in range(6):
                a=math.radians(k*60+ring*30+rng.uniform(-10,10))
                q=p+(t*math.cos(a)+b*math.sin(a))*rr*rng.uniform(.85,1.12)+nrm*(lift+(r*.22 if k%2 else 0.0))
                vs.append(tuple(q))
        for k in range(6):
            o0,o1=base+1+k,base+1+(k+1)%6;i0,i1=base+7+k,base+7+(k+1)%6
            fs.append((o0,o1,i1,i0));fs.append((i0,i1,base))
    clusters=max(1,n//3)
    for _ in range(clusters):
        f=rng.choices([a for a,_ in areas],weights=[w_ for _,w_ in areas])[0]
        nrm,off,(ia,ib),(sa,sb)=face_dirs[f]
        u=rng.uniform(-sa/2+.12,sa/2-.12) if ia!=2 else rng.uniform(.15,sa-.12)
        v=rng.uniform(-sb/2+.12,sb/2-.12) if ib!=2 else rng.uniform(.25,sb-.08)
        for _k in range(rng.randint(2,4)):
            p=Vector((0.0,0.0,0.0));p[ia]=u+rng.uniform(-.14,.14);p[ib]=v+rng.uniform(-.14,.14)
            axis=next(i for i in range(3) if i not in (ia,ib));p[axis]=off*(1 if nrm[axis]>0 else -1) if axis!=2 else off
            p+=nrm*rng.uniform(.03,.08)
            tilt=Vector((rng.uniform(-.35,.35),rng.uniform(-.35,.35),rng.uniform(-.35,.35)));tilt[axis]=0
            key=rng.choices([main_c,accent,'white'],weights=[.62,.26,.12])[0]
            bloom(p,(nrm+tilt).normalized(),rng.uniform(.045,.08),key)
    for k,(vs,fs) in buckets.items():
        if fs:ob=C.mesh('Rose_Blooms_'+k,vs,fs,mats[k],root);C.bc.shade_smooth(ob,60)
    root['foliage_partner']='FOL hedge volume %.2f x %.2f x %.2f m centred on the prop origin'%(w,d,h)
def rose_arbour(root):
    """Timber rose arbour (the user's favourite from the original Showhome): rough-sawn posts, beams and rafters,
    diagonal lattice sides, and rose blooms on the lattice and the top. The map adds a FOL hedge volume on each
    lattice side (ROSE_ARBOUR_FOLIAGE below) so the game grows the climbing leaves; this prop never models leaves.
    Walk-through along Y: 1.9 m clear between the lattices, 2.25 m under the beams."""
    W,Dp,H=1.1,.55,2.4
    for sx in (-1,1):
        for sy in (-1,1):add('Arbour_Post',(.12,.12,H),(sx*W,sy*Dp,H/2),'post',root,.012)
        add('Arbour_Beam',(.14,1.5,.16),(sx*W,0,H-.02),'post',root,.01)
    for k in range(7):add('Arbour_Rafter',(2.6,.08,.12),(0,-.72+k*.24,H+.12),'post',root,.008)
    for sx in (-1,1):
        # diagonal lattice: thin slats crossing at 45 degrees between the posts, plus top and bottom rails
        for z in (.30,H-.22):add('Lattice_Rail',(.04,2*Dp-.12,.05),(sx*W,0,z),'cream',root,.004,False)
        y0,y1,z0,z1=-Dp+.06,Dp-.06,.34,H-.25
        for sgn in (-1,1):
            for k in range(-4,14):
                c=k*.24   # slat line: z = z0 + c + sgn*(y - y0)  (sgn -1 runs the other way)
                pts=[]
                for y in (y0,y1):
                    z=z0+c+(y-y0 if sgn>0 else y1-y)
                    if z0<=z<=z1:pts.append(Vector((sx*W,y,z)))
                for z in (z0,z1):
                    y=(y0+z-z0-c) if sgn>0 else (y1-(z-z0-c))
                    if y0<=y<=y1:pts.append(Vector((sx*W,y,z)))
                if len(pts)>=2:
                    p,q=pts[0],max(pts[1:],key=lambda v:(v-pts[0]).length)
                    if (q-p).length>.12:C.bar('Lattice_Slat',p,q,.022,M['cream'],root)
        C.col_box('Arbour_Lattice',(sx*W-.03,-Dp,.3),(sx*W+.03,Dp,H-.2),'wood_thin',parent=root)
    rose_blooms(root,2*W+.3,2*Dp+.3,H+.18,54,11,('+x','-x','+z'))
    root['foliage_partner']='two FOL hedges 0.4 x 1.3 x 2.3 m centred on x = +-1.1 (see build_core ROSE_ARBOUR_FOLIAGE)'
def save_prop(root,pid,category,source='original procedural v3',container=None):
    dest=PROPS/category/pid;dest.mkdir(parents=True,exist_ok=True);bpy.context.view_layer.update()
    obs=C.visuals();C.audit_visuals(obs);C.bc.uv_all(obs)
    for ob in obs:
        for mod in list(ob.modifiers):C.apply(ob)
    cols=[o for o in bpy.context.scene.objects if o.name.startswith('COL_')]
    rows=C.export_collision(dest/'collision.json',cols,'prop-local design metres X/Y/Z; default exported pose; parent tracks moving part')
    parts=[o for o in obs if o.name.startswith(('OPEN_DOOR_','OPEN_DRAWER_','OPEN_LID_'))]
    entry=dict(id=pid,category=category,tags=[category,'showhome_v3']+([container] if container else []),glb=str((dest/(pid+'.glb')).relative_to(ROOT/'assets')).replace('\\','/'),lod1=str((dest/(pid+'_lod1.glb')).relative_to(ROOT/'assets')).replace('\\','/'),collision=str((dest/'collision.json').relative_to(ROOT/'assets')).replace('\\','/'),source=source,licence='project original',openable_parts=[dict(name=o.name,properties={k:o[k] for k in o.keys() if k not in ('collision',)}) for o in parts])
    mn,mx=C.bc.world_bounds(obs);entry.update(size_m=list(mx-mn),triangles=C.triangles(obs),collision_volumes=len(rows),loot_slots=[o.name for o in bpy.context.scene.objects if o.name.startswith('LOOT_SLOT_')]);entry=C.plain(entry)
    export=[o for o in bpy.context.scene.objects if not o.name.startswith('COL_') and o.type in ('MESH','EMPTY')]
    C.export_glb(dest/(pid+'.glb'),export);externalize(dest/(pid+'.glb'),TEXTURES)
    # LOD retains names/pivots, slots and collision; only large curved meshes are reduced.
    mods=[];swaps=[]
    for o in obs:
        if o.get('lod1_mesh'):
            # Optional exact planar LOD: collapse must not move a painted face.
            spec=json.loads(o['lod1_mesh']);original=o.data;low=bpy.data.meshes.new(o.name+'_LOD1')
            low.from_pydata(spec['vertices'],[],spec['faces']);low.update()
            bm=bmesh.new();bm.from_mesh(low);bmesh.ops.triangulate(bm,faces=list(bm.faces));bm.to_mesh(low);bm.free()
            for mat in original.materials:low.materials.append(mat)
            o.data=low;C.uv(o,low.materials[0].get('repeat_m',1));C.bc.shade_smooth(o,30);swaps.append((o,original,low))
        elif len(o.data.polygons)>16:
            m=o.modifiers.new('LOD1','DECIMATE');m.ratio=.45;mods.append((o,m))
    C.export_glb(dest/(pid+'_lod1.glb'),export);externalize(dest/(pid+'_lod1.glb'),TEXTURES)
    base,_=read(dest/(pid+'.glb'));lod,lbuf=read(dest/(pid+'_lod1.glb'));extras={m['name']:m.get('extras',{}) for m in base['materials']}
    for m in lod['materials']:m['extras']=extras[m['name']]
    save(dest/(pid+'_lod1.glb'),lod,lbuf)
    for o,m in mods:o.modifiers.remove(m)
    for o,original,low in swaps:o.data=original;bpy.data.meshes.remove(low)
    C.write(dest/'metadata.json',entry);bpy.ops.wm.save_as_mainfile(filepath=str(dest/(pid+'.blend')))
    C.write(dest/'QA.json',dict(phys_ok=True,uv_ok=True,convex_collision_ok=True,min_thickness_m=min((r['thickness_m'] for r in rows),default=0),lod0_triangles=entry['triangles'],openables=len(parts)))
    CATALOG.append(entry);print('PROP_READY',pid,entry['triangles'],len(rows),flush=True)
    if '--render' in sys.argv:
        cam=C.stage();bpy.context.scene.render.resolution_x=560;bpy.context.scene.render.resolution_y=560;bpy.context.scene.cycles.samples=12
        centre=(mn+mx)/2;s=max(mx-mn);C.render(cam,dest/'renders/three_quarter.png',centre+Vector((s*1.5,-s*2,s*1.1)),centre,s*1.65)
        if parts:
            # Three poses are rendered from the same camera, with the actual moving collision.
            for pose in ('closed','ajar','open'):
                for o in parts:
                    if o.name.startswith('OPEN_DRAWER_'):
                        o.location=Vector(o['closed_location']);o.location.y-=0 if pose=='closed' else (o['ajar'] if pose=='ajar' else o['travel_m'])
                    else:o.rotation_euler['XYZ'.index(o['axis'])]=math.radians(0 if pose=='closed' else o['ajar'] if pose=='ajar' else o['min_deg'] if o['min_deg']<0 else o['max_deg'])
                C.render(cam,dest/('renders/'+pose+'.png'),centre+Vector((s*1.5,-s*2,s*1.1)),centre,s*1.65)

# Rebuilt and owned by the props agent since 2026-10-11 (main cdbc088): this library never writes them again, even on
# a full run, so a rebuild cannot overwrite the new versions. The soft TRELLIS bags are built in assets/props/containers.
OWNED_ELSEWHERE={'heat_pump','pergola','hedge_frame','raised_planter','raised_green_bed','utility_pole','utility_pole_transformer',
                 'utility_pylon','arbour','garage_cabinet','ammo_crate','weapon_case','weapon_crate','metal_crate','toolbox',
                 'backpack','duffel_bag','office_chair',
                 # the furniture agent's set A won these at the 29ea64b merge
                 'bed','bookcase','dining_table','dresser','nightstand','wardrobe'}
def main():
    only=None
    if '--only' in sys.argv:only=set(sys.argv[sys.argv.index('--only')+1].split(','))
    specs=[
     ('kitchen_base','containers','kitchen_cabinet',(.9,.60,.90,'doors','sage')),
     ('kitchen_wall','containers','kitchen_cabinet',(.9,.34,.75,'doors','cream')),
     ('kitchen_drawer','containers','kitchen_cabinet',(.60,.60,.90,'drawers','sage')),
     ('dresser','containers','dresser',(1.25,.50,1.0,'drawers','oak_dresser')),
     ('nightstand','containers','dresser',(.5,.40,.55,'drawers','oak_nightstand')),
     ('wardrobe','containers','dresser',(1.4,.6,2.05,'doors','oak_wardrobe')),
     ('garage_cabinet','containers','toolbox',(1.4,.60,.92,'drawers','olive')),
    ]
    for pid,cat,cnt,dims in specs:
        if (only and pid not in only) or pid in OWNED_ELSEWHERE:continue
        root=begin(pid,cat,cnt,mount='wall' if pid=='kitchen_wall' else None);cabinet(root,*dims,wall=pid=='kitchen_wall')
        if pid=='kitchen_wall':
            for ob in root.children:ob.location.y-=dims[1]/2
        save_prop(root,pid,cat,container=cnt)
    specs=[('ammo_box','ammo_box',.52,.25,.38,'olive',False),('ammo_crate','ammo_box',.65,.42,.38,'wood',True),('weapon_case','weapon_case',1.12,.34,.16,'olive',False),('weapon_crate','weapon_case',1.25,.44,.32,'wood',True),('metal_crate','metal_crate',.85,.55,.55,'olive',False),('toolbox','toolbox',.48,.24,.26,'redsteel',False),('gang_box','toolbox',1.2,.65,.72,'yellow',False)]
    for pid,cnt,w,d,h,mat,wood in specs:
        if (only and pid not in only) or pid in OWNED_ELSEWHERE:continue
        root=begin(pid,'containers',cnt,'small' if w<.6 else 'large');chest(root,w,d,h,mat,wood=wood);save_prop(root,pid,'containers',container=cnt)
    # backpack and duffel_bag are soft TRELLIS bags built by assets/props/containers/{backpack,duffel_bag}/build_*.py
    # (2026-10-11); the old open_bag() tubs are never rebuilt here.
    models={'privacy_panel':('fences',privacy),'privacy_gate':('fences',lambda r:privacy(r,True)),'rear_garage':('garden',rear_garage),'greenhouse':('garden',greenhouse),'shed':('garden',shed),'carport':('garden',carport),'pergola':('garden',lambda r:carport(r,True)),'picket_panel':('fences',fence),'picket_panel_short':('fences',lambda r:fence(r,width_override=1.75)),'garden_gate':('fences',lambda r:fence(r,gate=True)),'site_mesh_panel':('fences',lambda r:fence(r,mesh_site=True)),'concrete_barrier':('worksite',concrete_barrier),'hedge_frame':('garden',hedge_frame),'raised_planter':('garden',planter),'bookcase':('furniture',bookcase),'dining_table':('furniture',lambda r:furniture(r,'dining_table')),'bed':('furniture',lambda r:furniture(r,'bed')),'utility_pole':('utilities',pole),
            'rose_blooms_frame':('garden',lambda r:rose_blooms(r,4.0,1.2,2.75,72,3,('+y','-y','+z'))),
            'rose_blooms_low':('garden',lambda r:rose_blooms(r,2.0,.9,.85,30,5,('+y','-y','+z'))),
            'rose_blooms_bush':('garden',lambda r:rose_blooms(r,1.2,1.2,1.1,27,7)),
            'rose_arbour':('garden',rose_arbour),
            'lockup_garage_closed':('buildings',lambda r:lockup_garage(r,'closed',(.30,.38,.46))),
            'lockup_garage_half':('buildings',lambda r:lockup_garage(r,'half',(.66,.62,.52))),
            'lockup_garage_open':('buildings',lambda r:lockup_garage(r,'open',(.46,.21,.13)))}
    for pid,(cat,fn) in models.items():
        if (only and pid not in only) or pid in OWNED_ELSEWHERE:continue
        root=begin(pid,cat);fn(root);save_prop(root,pid,cat)
    # hot_tub was a reused legacy cover block until the 2026-10-10 audit; it is now built by hot_tub() above.
    if not only or 'hot_tub' in only:
        root=begin('hot_tub','garden');hot_tub(root);save_prop(root,'hot_tub','garden','original procedural v3 (rebuilt 2026-10-10 prop audit)')
    # sofa was a reused legacy box-with-cartons until the 2026-10-10 audit; it is now built by sofa() above.
    if not only or 'sofa' in only:
        root=begin('sofa','furniture');sofa(root);save_prop(root,'sofa','furniture','original procedural v3 (rebuilt 2026-10-10 prop audit)')
    # moving_truck and city_car are TRELLIS vehicles (assets/props/vehicles/_trellis); the heat pump is the props agent's.
    if not only or 'armchair' in only:
        root=begin('armchair','furniture');reuse(root,PROPS/'armchair_procedural/armchair.glb');reused_collision(root,'armchair');save_prop(root,'armchair','furniture','original assets/props/armchair_procedural')
    # Merge by id; do not discard other sessions' catalog entries.
    p=PROPS/'catalog.json';existing=json.loads(p.read_text()) if p.exists() else {'schema':1,'props':[]}
    existing['props']=[r for r in existing.get('props',[]) if r['id'] not in {r['id'] for r in CATALOG}]+CATALOG
    existing.update(frame='prop-local metres; Blender X/Y/Z, glTF X/Z/-Y',schema=1);C.write(p,existing)
    C.write(HERE/'library_manifest.json',dict(props=existing['props'],texture_storage='shared external images in maps/showhome_v3/textures; no repeated embedded images'))
if __name__=='__main__':main()
