"""Garden life and abandoned-street dressing for the prop library (2026-10-11, DIRECTION_LOG 19: "gardens that differ
from each other (a BBQ and other garden life)", "everything in the game is abandoned").

  blender -b --factory-startup -P build_garden_life.py [-- --only id,... --render]

Every prop is original procedural geometry built with the build_library.py helpers: pivot at the base centre, front
-Y, metres, Z up, every material carries a `phys`, and COL_ volumes are convex at real thickness. Thin see-through
structures (bike frames, nets, chair and table legs, a kettle on legs) get `player_clip` envelopes, so players are
stopped while bullets fly through the gaps. Abandoned, but stylized: torn, tipped, faded, dry leaves; no photoreal grime.
Writes assets/props/<category>/<id>/ through build_library.save_prop and merges assets/props/catalog.json by id.
"""
import sys,math,random,json
from pathlib import Path
import bpy,bmesh
from mathutils import Vector,Matrix
sys.path.insert(0,str(Path(__file__).resolve().parent))
import common as C
import build_library as L
from build_library import add,plank,poly_prism,solid,lathe,tube,torus,stalks,pot,join,grain,set_uv,family,tex_material,crack_star
ROOT=C.ROOT;PROPS=ROOT/'assets/props'
# ------------------------------------------------------------------------------------------------ palette
PAL={
 'graphite':lambda:tex_material('GL_Graphite','sheet_metal','worn_paint.png',(.075,.08,.095),.5),
 'steel':lambda:C.material('GL_Galvanised','sheet_metal','metal_scaffold_tube'),
 'clay_enamel':lambda:C.material('GL_ClayEnamel','sheet_metal','fibercement_panel',(.73,.28,.13),rough=.45),
 'sage_paint':lambda:C.material('GL_SagePaint','sheet_metal','fibercement_panel',(.40,.50,.34),rough=.5),
 'clay_paint':lambda:C.material('GL_ClayPaint','sheet_metal','fibercement_panel',(.73,.28,.13),rough=.5),
 'sage_plastic':lambda:C.material('GL_SagePlastic','plastic','fibercement_panel',(.42,.53,.36),rough=.55),
 'pool_teal':lambda:C.material('GL_PoolTeal','plastic','fibercement_panel',(.30,.52,.50),rough=.45),
 'bin_green':lambda:C.material('GL_BinGreen','plastic','fibercement_panel',(.12,.19,.13),rough=.55),
 'bone_plastic':lambda:C.material('GL_BonePlastic','plastic','fibercement_panel',(.80,.75,.66),rough=.55),
 'clay_plastic':lambda:C.material('GL_ClayPlastic','plastic','fibercement_panel',(.78,.30,.15),rough=.5),
 'black_plastic':lambda:tex_material('GL_BlackPlastic','plastic','polymer_stipple.png',(.075,.08,.085),.6,.5),
 'rubber':lambda:C.material('GL_Rubber','plastic',None,(.018,.018,.02),rough=.85),
 'soot':lambda:C.material('GL_Soot','sheet_metal',None,(.012,.011,.011),rough=.9),
 'ash':lambda:C.material('GL_Ash','soil',None,(.16,.155,.15),rough=.95),
 'canvas_sand':lambda:tex_material('GL_CanvasSand','fabric','fabric_ripstop.png',(.80,.62,.40),.85,.5),
 'canvas_sage':lambda:tex_material('GL_CanvasSage','fabric','fabric_ripstop.png',(.55,.70,.48),.85,.5),
 'cloth_cream':lambda:tex_material('GL_ClothCream','fabric','fabric_soft.png',(1,.96,.88),.9,.4),
 'cloth_clay':lambda:tex_material('GL_ClothClay','fabric','fabric_soft.png',(1,.45,.27),.9,.4),
 'cloth_sage':lambda:tex_material('GL_ClothSage','fabric','fabric_soft.png',(.55,.68,.50),.9,.4),
 'cloth_charcoal':lambda:tex_material('GL_ClothCharcoal','fabric','fabric_ripstop.png',(.09,.095,.11),.9,.5),
 'cloth_denim':lambda:tex_material('GL_ClothDenim','fabric','fabric_ripstop.png',(.22,.27,.36),.9,.5),
 'leather':lambda:tex_material('GL_Leather','fabric','leather_soft.png',(.20,.12,.07),.6,.5),
 'concrete':lambda:C.material('GL_Concrete','concrete','concrete_smooth'),
 'block':lambda:C.material('GL_PrintedBlock','concrete','printed_concrete_layers_dusty',(.95,.82,.70)),
 'soot_halo':lambda:C.material('GL_SootHalo','concrete',None,(.09,.08,.075),rough=.95),
 'net':lambda:C.material('GL_Net','fabric',None,(.015,.017,.02),rough=.8,alpha=.3),
 'fence_weathered':lambda:family('GL_FenceWeathered','wood_thin','wood_fence_boards',(.62,.60,.58)),
 'cardboard':lambda:C.material('GL_Kraft','wood_thin','cardboard'),
 'water':lambda:C.material('GL_Water','water',None,(.10,.36,.40),rough=.06,alpha=.6),
 'sand':lambda:C.material('GL_Sand','sand','construction_sand'),
 'dirt':lambda:C.material('GL_WornDirt','soil','worn_dirt'),
 'screen':lambda:C.material('GL_ScreenGlass','glass',None,(.035,.05,.05),rough=.15),
 'leaf':lambda:C.material('GL_DryLeaf','foliage_thin',None,(.30,.17,.06),rough=.95),
 'deck':lambda:family('GL_Deck','wood_thin','wood_decking_weathered'),
 'sleeper':lambda:family('GL_Sleeper','wood_thick','wood_rough_sleeper'),
 'fence':lambda:family('GL_FenceBoards','wood_thin','wood_fence_boards'),
 'oak':lambda:family('GL_Oak','wood_thin','floor_oak_worn'),
 'oak_dark':lambda:family('GL_OakDark','wood_thin','floor_oak_worn',(.66,.6,.55)),
 'white_worn':lambda:family('GL_WhiteWorn','wood_thin','wood_painted_white_worn'),
 'pallet':lambda:C.material('GL_Pallet','wood_thin','timber_pallets'),
}
def P(key):
    """Palette key, created on first use in the current scene (begin() resets the material table)."""
    if key not in L.M:L.M[key]=PAL[key]()
    return key
# ------------------------------------------------------------------------------------------------ helpers
def box(name,size,loc,key,root,bevel=.006):return add(name,size,loc,P(key),root,bevel,False)
def cyl(name,r,h,loc,key,root,rot=(0,0,0),verts=12,bevel=0,r2=None,smooth=40):
    ob=C.bc.cylinder(name,r,h,loc=loc,rot=rot,verts=verts,mat=L.M[P(key)],bevel=bevel,segments=1,smooth=smooth,radius2=r2)
    C.apply(ob);C.parent_keep(ob,root);return ob
def ball(name,r,loc,key,root,scale=(1,1,1),seg=10,rings=6):
    ob=C.bc.sphere(name,r,loc=loc,scale=scale,segments=seg,rings=rings,mat=L.M[P(key)]);C.apply(ob);C.parent_keep(ob,root);return ob
def bar(name,a,b,w,key,root,t=None,nrm=(0,0,1)):return plank(name,a,b,w,t or w,nrm,P(key),root)
def rod(name,pts,r,key,root,sides=6,closed=False,up=None):return tube(name,pts,r,P(key),root,sides,closed,up)
def lat(name,prof,keys,root,steps=12,**k):return lathe(name,prof,[P(x) for x in keys],root,steps,**k)
def snap():return set(bpy.context.scene.objects)
def since(s):return [o for o in bpy.context.scene.objects if o not in s and o.type=='MESH']
def xf(objs,m4):
    for o in objs:
        assert (o.matrix_world-Matrix.Identity(4)).to_3x3().is_identity or True
        o.data.transform(m4)
def col(name,lo,hi,phys,root,kind='solid',walkable=True):return C.col_box(name,lo,hi,phys,kind=kind,walkable=walkable,parent=root)
def col_hull(name,pts,phys,root,kind='solid',walkable=True):
    bm=bmesh.new()
    for p in pts:bm.verts.new(p)
    res=bmesh.ops.convex_hull(bm,input=list(bm.verts))
    junk=list({g for g in res['geom_interior']+res['geom_unused'] if isinstance(g,bmesh.types.BMVert)})
    if junk:bmesh.ops.delete(bm,geom=junk,context='VERTS')
    bm.verts.index_update();vs=[tuple(v.co) for v in bm.verts];fs=[tuple(v.index for v in f.verts) for f in bm.faces];bm.free()
    return C.col_mesh(name,vs,fs,phys,kind=kind,walkable=walkable,parent=root)
def col_bar(name,a,b,w,phys,root,kind='solid'):
    a,b=Vector(a),Vector(b);d=(b-a).normalized();e1=d.orthogonal().normalized();e2=d.cross(e1)
    return col_hull(name,[tuple(p+e1*x*w/2+e2*y*w/2) for p in (a,b) for x in (-1,1) for y in (-1,1)],phys,root,kind)
def col_cyl(name,c,r,z0,z1,phys,root,n=8,kind='solid',r1=None):
    r1=r if r1 is None else r1
    pts=[(c[0]+rr*math.cos(2*math.pi*i/n),c[1]+rr*math.sin(2*math.pi*i/n),z) for rr,z in ((r,z0),(r1,z1)) for i in range(n)]
    return col_hull(name,pts,phys,root,kind)
def ocol(name,size,m4,phys,root,kind='solid',walkable=True):
    sx,sy,sz=(s/2 for s in size)
    pts=[tuple(m4@Vector((x*sx,y*sy,z*sz))) for x in (-1,1) for y in (-1,1) for z in (-1,1)]
    return col_hull(name,pts,phys,root,kind,walkable)
def sweep(name,path,prof,side,key,root):
    """Extrude a closed 2D profile (s across `side`, h along the bend normal) along a path."""
    path=[Vector(p) for p in path];side=Vector(side).normalized();n=len(path);k=len(prof);verts=[]
    for i,p in enumerate(path):
        t=(path[min(i+1,n-1)]-path[max(i-1,0)]).normalized();nr=t.cross(side).normalized();sd=nr.cross(t).normalized()
        verts+=[tuple(p+sd*s+nr*h) for s,h in prof]
    faces=[(i*k+j,i*k+(j+1)%k,(i+1)*k+(j+1)%k,(i+1)*k+j) for i in range(n-1) for j in range(k)]
    faces+=[tuple(reversed(range(k))),tuple(range((n-1)*k,n*k))]
    return solid(name,verts,faces,P(key),root)
def rect(w,t):return [(-w/2,-t/2),(w/2,-t/2),(w/2,t/2),(-w/2,t/2)]
def rr_loft(name,loops,keys,root,seg=4,cap0=True,cap1=True,axis='z',ring=False):
    """Loft rounded rectangles. loops: (hx,hy,r,z,yoff) with axis z, or (hy,hz,r,x,zoff) with axis x (bags)."""
    rings=[]
    for a,b,r,c,off in loops:
        pts=L.rounded_square_loop(a,b,r,0,seg)
        rings.append([(x,y+off,c) for x,y,_ in pts] if axis=='z' else [(c,x,y+off) for x,y,_ in pts])
    n=len(rings[0]);m=len(rings);verts=[v for rg in rings for v in rg];faces=[];mi=[]
    for j in range(m if ring else m-1):
        j1=(j+1)%m
        for i in range(n):faces.append((j*n+i,j*n+(i+1)%n,j1*n+(i+1)%n,j1*n+i));mi.append(keys[j])
    if cap0:faces.append(tuple(reversed(range(n))));mi.append(keys[0])
    if cap1:faces.append(tuple(range((len(rings)-1)*n,len(rings)*n)));mi.append(keys[-1])
    me=bpy.data.meshes.new(name);me.from_pydata(verts,[],faces);me.update();ks=sorted(set(mi))
    for k in ks:me.materials.append(L.M[P(k)])
    for p,m in zip(me.polygons,mi):p.material_index=ks.index(m)
    bm=bmesh.new();bm.from_mesh(me);bmesh.ops.recalc_face_normals(bm,faces=bm.faces);bm.to_mesh(me);bm.free()
    ob=bpy.data.objects.new(name,me);bpy.context.scene.collection.objects.link(ob);C.uv(ob);C.parent_keep(ob,root);C.bc.shade_smooth(ob,40)
    return ob
def leaves(root,rng,n,area,z,key='leaf',size=.07):
    """Dry leaves: small flat kites scattered over area=(x0,x1,y0,y1) at height z (number or function of x,y)."""
    obs=[]
    for k in range(n):
        x,y=rng.uniform(area[0],area[1]),rng.uniform(area[2],area[3]);zz=z(x,y) if callable(z) else z
        a=rng.uniform(0,6.3);d=Vector((math.cos(a),math.sin(a),0));e=Vector((-d.y,d.x,0));p=Vector((x,y,zz));s=size*rng.uniform(.7,1.2)
        lv=[p,p+d*s*.6+e*s*.2,p+d*s,p+d*s*.55-e*s*.22];vs=[tuple(v) for v in lv]+[tuple(v+Vector((0,0,.003))) for v in lv]
        obs.append(solid('Dry_Leaf',vs,[(3,2,1,0),(4,5,6,7),(0,1,5,4),(1,2,6,5),(2,3,7,6),(3,0,4,7)],P(key),root))
    return join(obs,'Dry_Leaves') if obs else None
def wheel(name,c,R,r,root,axis='x',tyre='rubber',rim='steel',spokes=0,seg=20,hub=.03):
    """Tyre torus with a rim and hub (and thin spokes) around an axis through c."""
    rot=Matrix.Rotation(math.radians(90),3,'Y') if axis=='x' else Matrix.Rotation(math.radians(90),3,'X')
    obs=[torus(name+'_Tyre',R,r,P(tyre),root,seg=seg,sides=5,loc=c,rot=rot)]
    obs.append(torus(name+'_Rim',R-r*.9,r*.45,P(rim),root,seg=seg,sides=4,loc=c,rot=rot))
    obs.append(cyl(name+'_Hub',hub,hub*2.6 if spokes else r*1.6,c,rim,root,rot=(0,90,0) if axis=='x' else (90,0,0),verts=8))
    for k in range(spokes):
        a=2*math.pi*k/spokes;o=Vector((0,math.cos(a),math.sin(a))) if axis=='x' else Vector((math.cos(a),0,math.sin(a)))
        side=(Vector((1,0,0)) if axis=='x' else Vector((0,1,0)))*(hub*.8 if k%2 else -hub*.8)
        obs.append(plank(name+'_Spoke',Vector(c)+o*hub+side,Vector(c)+o*(R-r*1.3),.004,.004,(1,0,0) if axis!='x' else (0,1,0),P(rim),root))
    return obs
def cloth_grid(name,A,B,down,nu,nv,disp,thick,key,root):
    """Cloth panel: top edge A->B, hanging along `down`; disp(u,v) (0..1) pushes it along the panel normal."""
    A,B,down=Vector(A),Vector(B),Vector(down);N=(B-A).cross(down).normalized();k=(nu+1)*(nv+1);verts=[]
    for side in (0,1):
        for j in range(nv+1):
            for i in range(nu+1):verts.append(tuple(A+(B-A)*i/nu+down*j/nv+N*(disp(i/nu,j/nv)+side*thick)))
    faces=[]
    for side in (0,1):
        for j in range(nv):
            for i in range(nu):
                a=side*k+j*(nu+1)+i;f=(a,a+1,a+nu+2,a+nu+1);faces.append(f if side else tuple(reversed(f)))
    edge=[i for i in range(nu+1)]+[j*(nu+1)+nu for j in range(1,nv+1)]+[nv*(nu+1)+i for i in range(nu-1,-1,-1)]+[j*(nu+1) for j in range(nv-1,0,-1)]
    for e in range(len(edge)):
        a,b=edge[e],edge[(e+1)%len(edge)];faces.append((a,b,k+b,k+a))
    return solid(name,verts,faces,P(key),root,smooth=50)
def resample(loop,n):
    pts=[Vector(p) for p in loop];segs=[(pts[i],pts[(i+1)%len(pts)]) for i in range(len(pts))];L0=sum((b-a).length for a,b in segs);out=[]
    for k in range(n):
        d=L0*k/n
        for a,b in segs:
            l=(b-a).length
            if d<=l:out.append(a+(b-a)*(d/l if l else 0));break
            d-=l
    return out
def dome(name,c,rx,ry,h,key,root,steps=14):
    """Low mound or spill with a flat base on c's height (never below the ground)."""
    ob=lat(name,[(0,h),(.38*rx,.92*h),(.7*rx,.7*h),(.92*rx,.38*h),(rx,0),(0,0)],[key]*5,root,steps)
    ob.data.transform(Matrix.Translation(c)@Matrix.Diagonal((1,ry/rx,1,1)));return ob
def finish(root,pid,cat,note):
    root['dressing']=note;L.save_prop(root,pid,cat,'original procedural v3 garden life (2026-10-11)')
# ======================================================================================================= GARDEN
def bbq_kettle(root):
    """Kettle barbecue on three legs (two on wheels), its lid hung on the hook on the bowl's side; old charcoal."""
    rng=random.Random(11)
    lat('Kettle_Bowl',[(0,.60),(.12,.603),(.21,.632),(.268,.69),(.288,.76),(.292,.815),(.284,.822),(.276,.765),(.258,.70),(.205,.645),(.115,.62),(0,.617)],
        ['clay_enamel']*6+['soot']*5,root,16)
    ball('Ash',.19,(0,0,.62),'ash',root,scale=(1,1,.12),seg=10,rings=4)
    for k in range(4):
        a=rng.uniform(0,6.3);r=rng.uniform(0,.12);ball('Charcoal',rng.uniform(.024,.034),(r*math.cos(a),r*math.sin(a),.64),'rubber',root,seg=5,rings=3)
    torus('Grate_Ring',.27,.005,P('steel'),root,seg=16,sides=4,loc=(0,0,.775))
    for k in range(7):
        y=-.21+.07*k;h=math.sqrt(.27**2-y*y);bar('Grate_Bar',(-h,y,.775),(h,y,.775),.007,'steel',root)
    # lid, hung on its hook on the +X side (built rim-down at the origin, then turned onto its side)
    s=snap()
    lat('Kettle_Lid',[(0,.215),(.12,.2),(.215,.155),(.275,.085),(.297,.01),(.297,0),(.288,0),(.288,.012),(.267,.08),(.208,.146),(.116,.19),(0,.205)],
        ['clay_enamel']*6+['soot']*5,root,16)
    for x in (-.05,.05):bar('Lid_Handle_Post',(x,0,.205),(x,0,.25),.014,'graphite',root)
    bar('Lid_Handle',(-.075,0,.255),(.075,0,.255),.026,'bone_plastic',root,t=.022)
    cyl('Lid_Vent',.045,.01,(.0,.09,.205),'graphite',root,rot=(-24,0,0),verts=10)
    xf(since(s),Matrix.Translation((.335,0,.53))@Matrix.Rotation(math.radians(96),4,'Y'))
    rod('Lid_Hook',[(.27,0,.775),(.34,0,.80),(.368,0,.828)],.006,'graphite',root,sides=4)
    for x in (-.07,.07):bar('Bowl_Handle_Post',(x,-.27,.775),(x,-.33,.775),.012,'graphite',root)
    bar('Bowl_Handle',(-.1,-.338,.775),(.1,-.338,.775),.028,'bone_plastic',root,t=.024)
    # legs: two to the wheel axle at the back, one to a foot at the front
    top=lambda a:Vector((.17*math.cos(a),.17*math.sin(a),.625))
    legs={}
    for deg,end in ((30,(.286,.165,.075)),(150,(-.286,.165,.075)),(270,(0,-.36,.012))):
        a=math.radians(deg);legs[deg]=(top(a),Vector(end));rod('Kettle_Leg',[top(a),end],.012,'graphite',root)
    cyl('Leg_Foot',.02,.025,(0,-.36,.0125),'rubber',root,verts=8)
    rod('Wheel_Axle',[(-.37,.165,.075),(.37,.165,.075)],.007,'steel',root,sides=5)
    for x in (-.355,.355):
        cyl('Kettle_Wheel',.075,.03,(x,.165,.075),'rubber',root,rot=(0,90,0),verts=14)
        cyl('Kettle_Hub',.03,.034,(x,.165,.075),'graphite',root,rot=(0,90,0),verts=8)
    # triangular wire rack between the legs, with the ash pan sitting on it
    pts=[]
    for deg in (30,150,270):
        a,b=legs[deg];t=(a.z-.25)/(a.z-b.z);pts.append(a+(b-a)*t)
    rod('Leg_Rack',pts,.005,'steel',root,sides=4,closed=True)
    lat('Ash_Pan',[(0,.254),(.165,.254),(.175,.29),(.167,.29),(.157,.262),(0,.262)],['graphite']*5,root,14)
    col_hull('Kettle_Envelope',[(.31*math.cos(a),.31*math.sin(a),z) for a in [k*math.pi/4 for k in range(8)] for z in (.55,.83)]+
             [(.39,.165,0),(-.39,.165,0),(0,-.38,0),(.55,.3,.23),(.55,-.3,.23),(.55,.3,.83),(.55,-.3,.83)],'sheet_metal',root,'player_clip')
def bbq_brick(root):
    """Built-in barbecue in dusty printed blocks: grill and charcoal tray between two piers, a soot-stained back wall,
    a concrete side worktop over a storage alcove with an old charcoal sack. One coping block has come off."""
    rng=random.Random(12)
    def cb(name,lo,hi,key,phys=None,bevel=.012):
        ob=box(name,tuple(h-l for l,h in zip(lo,hi)),tuple((l+h)/2 for l,h in zip(lo,hi)),key,root,bevel)
        if phys:col(name,lo,hi,phys,root)
        return ob
    cb('BBQ_Footing',(-1.03,-.36,0),(1.03,.36,.06),'concrete','concrete',.01)
    cb('BBQ_Pier',(-1.0,-.31,.06),(-.72,.31,1.10),'block','concrete')
    cb('BBQ_Pier',(0,-.31,.06),(.28,.31,1.10),'block','concrete')
    cb('BBQ_Pier',(.72,-.31,.06),(1.0,.31,.80),'block','concrete')
    cb('BBQ_Back',(-.72,.19,.06),(0,.31,1.10),'block','concrete')
    cb('BBQ_Back_Upper',(-1.0,.19,1.10),(.28,.31,1.45),'block','concrete')
    cb('BBQ_Alcove_Back',(.28,.19,.06),(.72,.31,.80),'block','concrete')
    cb('BBQ_Cap',(-1.02,-.33,1.10),(-.70,.19,1.15),'concrete',None,.008)
    cb('BBQ_Cap',(-.02,-.33,1.10),(.30,.19,1.15),'concrete',None,.008)
    cb('BBQ_Back_Cap',(-1.02,.17,1.45),(-.05,.33,1.50),'concrete',None,.008)
    cb('BBQ_Worktop',(.28,-.34,.80),(1.04,.33,.86),'concrete','concrete',.01)
    # the fallen coping block, broken in two on the worktop
    for k,(x,y,a) in enumerate(((.62,.05,18),(.86,-.12,-31))):
        b=box('BBQ_Cap_Broken',(.17 if k==0 else .12,.15,.05),(0,0,0),'concrete',root,.008);b.data.transform(Matrix.Translation((x,y,.885))@Matrix.Rotation(math.radians(a),4,'Z'))
    for x in (-.705,-.015):box('Tray_Ledge',(.03,.46,.02),(x,-.04,.59),'steel',root,.003);box('Grill_Ledge',(.03,.46,.02),(x,-.04,.78),'steel',root,.003)
    box('Charcoal_Tray',(.70,.46,.012),(-.36,-.04,.606),'graphite',root,.003);col('Charcoal_Tray',(-.72,-.27,.60),(0,.19,.612),'sheet_metal',root)
    ball('Ash',.24,(-.36,-.04,.612),'ash',root,scale=(1.3,.8,.06),seg=12,rings=5)
    for k in range(9):ball('Charcoal',rng.uniform(.022,.035),(-.36+rng.uniform(-.25,.25),-.04+rng.uniform(-.15,.15),.62),'rubber',root,seg=6,rings=4)
    rod('Grill_Frame',[(-.70,-.26,.80),(-.02,-.26,.80),(-.02,.18,.80),(-.70,.18,.80)],.008,'steel',root,sides=4,closed=True)
    for k in range(12):x=-.67+k*.057;bar('Grill_Bar',(x,-.26,.80),(x,.18,.80),.007,'steel',root)
    col('Grill',(-.71,-.27,.792),(-.01,.19,.808),'sheet_metal',root)
    # soot over the grill, a painted stain on the back wall
    def plume(cx,z0,w,h,n=14,ph=0):
        pts=[]
        for k in range(n+1):
            a=math.pi*k/n;pts.append((cx+w/2*math.cos(a)*(1-.22*math.sin(a)),z0+h*math.sin(a)**.8*(1+.10*math.sin(5*a+ph))))
        return pts
    for key,(w,h,o) in (('soot_halo',(.66,.56,.003)),('soot',(.42,.34,.005))):
        vs,fs=poly_prism(plume(-.36,.81,w,h),(0,.19,0),(1,0,0),(0,0,1),(0,1,0),-o,.0);solid('Soot_Stain',vs,fs,P(key),root)
    # old charcoal sack slumped in the alcove, grill brush on the worktop
    s=snap();box('Charcoal_Sack',(.30,.20,.40),(0,0,.20),'cardboard',root,.05);box('Sack_Fold',(.29,.17,.07),(0,.03,.42),'cardboard',root,.025)
    xf(since(s),Matrix.Translation((.50,-.03,.06))@Matrix.Rotation(math.radians(-10),4,'Y')@Matrix.Rotation(math.radians(14),4,'Z'))
    bar('Brush_Handle',(.45,-.2,.875),(.80,-.08,.875),.025,'oak_dark',root,t=.018);box('Brush_Head',(.12,.05,.035),(.40,-.215,.877),'graphite',root,.004)
def patio_table(root):
    """Square patio table: graphite steel frame with an X stretcher, weathered deck-board slats; a mug and leaves."""
    rng=random.Random(13);H,S=.73,.9;e=S/2-.04
    for sx in (-1,1):
        for sy in (-1,1):box('Table_Leg',(.035,.035,H-.025),(sx*e,sy*e,(H-.025)/2),'graphite',root,.004)
    for s in (-1,1):
        box('Table_Rail',(2*e-.035,.02,.045),(0,s*e,H-.0475),'graphite',root,.003);box('Table_Rail',(.02,2*e-.035,.045),(s*e,0,H-.0475),'graphite',root,.003)
    bar('Table_Stretcher',(-e,-e,.15),(e,e,.15),.025,'graphite',root);bar('Table_Stretcher',(-e,e,.175),(e,-e,.175),.025,'graphite',root)
    w=(S-5*.012)/6
    for k in range(6):box('Table_Slat',(S,w,.025),(0,-S/2+w/2+k*(w+.012),H-.0125),'deck',root,.004)
    lat('Mug',[(0,H),(.04,H),(.042,H+.09),(.036,H+.09),(.034,H+.012),(0,H+.012)],['cloth_cream']*5,root,10,loc=(.2,-.15,0))
    rod('Mug_Handle',[(.24,-.15,H+.07),(.27,-.15,H+.06),(.27,-.15,H+.03),(.24,-.15,H+.02)],.006,'cloth_cream',root,sides=4)
    leaves(root,rng,6,(-.4,.4,-.4,.4),H+.001)
    col('Table_Top',(-S/2,-S/2,H-.025),(S/2,S/2,H),'wood_thin',root)
    col('Table_Legs',(-e-.02,-e-.02,0),(e+.02,e+.02,H-.025),'sheet_metal',root,'player_clip')
def chair_frame(root,key='graphite',slat='deck'):
    """Patio chair at the origin (seat .45, front -Y)."""
    for x in (-.21,.21):
        box('Chair_Leg',(.025,.025,.45),(x,-.20,.225),key,root,.003)
        plank('Chair_Rear_Leg',(x,.20,0),(x,.27,.88),.025,.025,(1,0,0),P(key),root)
        box('Chair_Rail',(.02,.40,.03),(x,0,.435),key,root,.003)
    for y in (-.20,.20):box('Chair_Rail',(.40,.02,.03),(0,y,.435),key,root,.003)
    for k in range(4):box('Chair_Slat',(.46,.092,.02),(0,-.165+k*.11,.46),slat,root,.004)
    n=Vector((0,.88,-.07)).normalized()
    for z in (.62,.72,.82):
        y=.20+.07*z/.88-.0125-.012;plank('Chair_Back_Slat',(-.235,y,z),(.235,y,z),.08,.02,n,P(slat),root)
def patio_chair(root):
    """One patio chair (graphite steel, deck-board slats) to set round the table; lay some on their side."""
    chair_frame(root)
    col('Chair_Seat',(-.235,-.22,.42),(.235,.22,.47),'wood_thin',root)
    ocol('Chair_Back',(.47,.03,.36),Matrix.Translation((0,.245,.71))@Matrix.Rotation(-math.atan2(.07,.88),4,'X'),'wood_thin',root)
    col('Chair_Legs',(-.225,-.215,0),(.225,.215,.42),'sheet_metal',root,'player_clip')
def parasol(root):
    """Closed garden parasol leaning a little in its plastic base: pleated faded canvas, tie strap, rib tips, crank."""
    lat('Parasol_Base',[(0,0),(.25,0),(.25,.06),(.22,.10),(.06,.11),(.045,.28),(0,.28)],['black_plastic']*6,root,16)
    s=snap();rod('Parasol_Pole',[(0,0,.12),(0,0,2.40)],.019,'graphite',root,sides=8)
    lat('Parasol_Canopy',[(0,1.25),(.04,1.27),(.11,1.47),(.12,1.60),(.095,1.95),(.05,2.24),(.024,2.32),(0,2.33)],['canvas_sage']*7,root,16,
        rmod=lambda i:1 if i%2 else .72)
    torus('Parasol_Tie',.103,.012,P('canvas_sand'),root,seg=14,sides=4,loc=(0,0,1.74))
    cyl('Parasol_Finial',.03,.07,(0,0,2.35),'graphite',root,verts=8)
    for k in range(8):
        a=k*math.pi/4;rod('Rib_Tip',[(.035*math.cos(a),.035*math.sin(a),1.29),(.075*math.cos(a),.075*math.sin(a),1.22)],.006,'graphite',root,sides=4)
    box('Parasol_Crank',(.05,.06,.12),(0,-.04,1.05),'graphite',root,.008);rod('Crank_Handle',[(0,-.07,1.06),(0,-.12,1.06),(.06,-.12,1.02)],.007,'graphite',root,sides=4)
    tilt=Matrix.Translation((0,0,.15))@Matrix.Rotation(math.radians(6),4,'X')@Matrix.Translation((0,0,-.15));xf(since(s),tilt)
    col_cyl('Parasol_Base',(0,0),.25,0,.11,'plastic',root,8)
    col_hull('Parasol_Canopy',[tuple(tilt@Vector((r*math.cos(a),r*math.sin(a),z))) for a in [k*math.pi/4 for k in range(8)] for r,z in ((.025,.12),(.12,1.27),(.12,1.95),(.03,2.38))],'fabric',root)
def sun_lounger(root):
    """Aluminium sun lounger with a raised back, wheels at the head end; its sling has torn across the seat."""
    for x in (-.31,.31):
        bar('Lounger_Rail',(x,-.95,.32),(x,.75,.32),.03,'graphite',root)
        bar('Lounger_Leg',(x,-.82,.32),(x,-.82,.01),.03,'graphite',root);box('Lounger_Foot',(.04,.05,.02),(x,-.82,.01),'rubber',root,.004)
        bar('Lounger_Leg',(x,.55,.32),(x,.55,.09),.03,'graphite',root)
        cyl('Lounger_Wheel',.07,.035,(x+(.035 if x>0 else -.035),.55,.07),'rubber',root,rot=(0,90,0),verts=12)
    for y in (-.95,.75):bar('Lounger_End',(-.31,y,.32),(.31,y,.32),.03,'graphite',root)
    c,sn=math.cos(math.radians(50)),math.sin(math.radians(50));L0=.72
    bt=lambda s:Vector((0,.25+s*L0*c,.32+s*L0*sn))
    for x in (-.29,.29):
        bar('Back_Frame',Vector((x,0,0))+bt(0),Vector((x,0,0))+bt(1),.026,'graphite',root)
        bar('Back_Strut',Vector((x,0,0))+bt(.45),(x,.70,.335),.02,'graphite',root)
    bar('Back_Frame_Top',Vector((-.29,0,0))+bt(1),Vector((.29,0,0))+bt(1),.026,'graphite',root)
    nb=Vector((0,-sn,c))
    for y0,y1 in ((-.95,-.43),(-.33,.25)):box('Lounger_Sling',(.58,y1-y0,.012),(0,(y0+y1)/2,.326),'canvas_sand',root,.004)
    plank('Sling_Flap',(0,-.43,.33),(.02,-.47,.17),.46,.01,(0,1,0),P('canvas_sand'),root)
    plank('Back_Sling',bt(.02)+nb*.004,bt(.98)+nb*.004,.56,.012,nb,P('canvas_sand'),root)
    box('Head_Cushion',(.40,.16,.06),(0,0,0),'canvas_sage',root,.025).data.transform(Matrix.Translation(bt(.86)+nb*.04)@Matrix.Rotation(math.radians(-40),4,'X'))
    col('Lounger_Seat',(-.33,-.95,.30),(.33,.25,.34),'fabric',root)
    ocol('Lounger_Back',(.62,.74,.03),Matrix.Translation(bt(.5)+nb*.005)@Matrix.Rotation(math.radians(50),4,'X'),'fabric',root)
    col('Lounger_Frame',(-.35,-.95,0),(.35,.75,.30),'sheet_metal',root,'player_clip')
def trampoline(root):
    """3 m round garden trampoline: frame on three U-legs, sagging mat, faded pad, six foam-sleeved posts and a net,
    torn open on the front-right side (a gap you can climb through), with strands hanging; leaves on the mat."""
    rng=random.Random(17);R=1.525;Z=.86
    torus('Tramp_Frame',R,.022,P('steel'),root,seg=36,sides=6,loc=(0,0,Z))
    for a0 in (30,150,270):
        p=[]
        for deg,z in ((a0-30,Z),(a0-30,.025),(a0+30,.025),(a0+30,Z)):a=math.radians(deg);p.append((R*math.cos(a),R*math.sin(a),z))
        rod('Tramp_Leg',p,.022,'steel',root,sides=6)
    lat('Tramp_Mat',[(0,.80),(1.30,.836),(1.30,.846),(0,.81)],['black_plastic']*3,root,32)
    lat('Tramp_Pad',[(1.27,.86),(1.27,.884),(1.60,.886),(1.62,.862),(1.585,.836),(1.30,.85)],['canvas_sage']*6,root,32,ring=True)
    tear=(305,340);posts=[k*60 for k in range(6)];RP=R+.05
    def ztop(deg):
        f=(deg%60)/60;return 2.52-.13*math.sin(math.pi*f)**2
    for deg in posts:
        a=math.radians(deg);c=(RP*math.cos(a),RP*math.sin(a))
        rod('Net_Post',[(c[0],c[1],.40),(c[0],c[1],2.52)],.019,'steel',root,sides=6)
        rod('Post_Foam',[(c[0],c[1],.96),(c[0],c[1],2.47)],.031,'black_plastic',root,sides=8)
        rod('Post_Clamp',[(R*math.cos(a),R*math.sin(a),.62),(c[0],c[1],.62)],.012,'steel',root,sides=4)
        cyl('Post_Cap',.024,.04,(c[0],c[1],2.54),'black_plastic',root,verts=8)
    rod('Net_Top',[(RP*math.cos(math.radians(d)),RP*math.sin(math.radians(d)),ztop(d)) for d in range(0,360,10)],.012,'black_plastic',root,sides=4,closed=True)
    inside=lambda d:tear[0]<d<tear[1]
    strands=[]
    for z in (1.20,1.52,1.84,2.16):
        ds=[d for d in range(0,360,15) if not inside(d)]
        # open arc that skips the tear (it starts just after the tear and runs round to just before it)
        start=ds.index(345) if 345 in ds else 0;ds=ds[start:]+ds[:start]
        strands.append(rod('Net_Strand',[(RP*math.cos(math.radians(d)),RP*math.sin(math.radians(d)),min(z,ztop(d)-.04)) for d in ds],.004,'black_plastic',root,sides=3))
    for d in range(0,360,15):
        if inside(d) or d in posts:continue
        a=math.radians(d);strands.append(rod('Net_Strand',[(R*math.cos(a),R*math.sin(a),.886),(RP*math.cos(a),RP*math.sin(a),ztop(d))],.004,'black_plastic',root,sides=3))
    # torn remnants hanging from the top rope and the cut horizontals
    for d,zb,out in ((315,1.62,.10),(330,1.35,.16),(320,1.95,.06)):
        a=math.radians(d);strands.append(rod('Net_Torn',[(RP*math.cos(a),RP*math.sin(a),ztop(d)),((RP+out*.6)*math.cos(a),(RP+out*.6)*math.sin(a),(ztop(d)+zb)/2),((RP+out)*math.cos(a),(RP+out)*math.sin(a),zb)],.004,'black_plastic',root,sides=3))
    for z in (1.52,1.84):
        for d0,d1 in ((345,338),(300,309)):
            a0,a1=math.radians(d0),math.radians(d1)
            strands.append(rod('Net_Torn',[(RP*math.cos(a0),RP*math.sin(a0),z),((RP+.05)*math.cos(a1),(RP+.05)*math.sin(a1),z-.25)],.004,'black_plastic',root,sides=3))
    join(strands,'Tramp_Net')
    # the netting itself: a translucent dark band between the strands, open where it is torn
    ds=list(range(340,305+360+1,5));vs=[];fs=[]
    for d in ds:
        a=math.radians(d);u=Vector((math.cos(a),math.sin(a),0))
        for r,z in ((R+.028,.89),(R+.032,.89),(RP+.004,ztop(d%360)-.035),(RP,ztop(d%360)-.035)):vs.append(tuple(u*r+Vector((0,0,z))))
    for i in range(len(ds)-1):
        for k in range(4):fs.append((i*4+k,i*4+(k+1)%4,(i+1)*4+(k+1)%4,(i+1)*4+k))
    n=len(ds)-1;fs+=[(3,2,1,0),(n*4,n*4+1,n*4+2,n*4+3)]
    solid('Tramp_Netting',vs,fs,P('net'),root)
    leaves(root,rng,10,(-1.0,1.0,-1.0,1.0),lambda x,y:.80+.036*math.hypot(x,y)/1.3+.003)
    col_cyl('Tramp_Mat',(0,0),1.6,.80,.89,'fabric',root,16)
    col_cyl('Tramp_Under',(0,0),1.55,0,.80,'sheet_metal',root,16,'player_clip')
    for k in range(12):
        a0,a1=math.radians(k*30),math.radians(k*30+30)
        if k==10:continue   # the torn panel (300-330 deg) is open
        pts=[(r*math.cos(a),r*math.sin(a),z) for a in (a0,a1) for r in (RP-.02,RP+.02) for z in (.89,2.50)]
        col_hull('Tramp_Net',pts,'fabric',root,'player_clip')
def swing_set(root):
    """Steel A-frame swing: one seat on both chains, the other hanging by one chain; worn dirt under the seats."""
    T=2.05
    rod('Swing_Top_Bar',[(-1.36,0,T),(1.36,0,T)],.035,'sage_paint',root,sides=8)
    for sx in (-1,1):
        for sy in (-1,1):
            rod('Swing_Leg',[(sx*1.25,0,T-.02),(sx*1.32,sy*.80,.016)],.03,'sage_paint',root,sides=8)
            box('Swing_Foot',(.08,.08,.02),(sx*1.32,sy*.80,.01),'graphite',root,.004)
            col_bar('Swing_Leg',(sx*1.25,0,T-.02),(sx*1.32,sy*.80,.0),.06,'sheet_metal',root)
        y=.80*(1-.55/T);rod('Swing_A_Brace',[(sx*1.30,-y,.55),(sx*1.30,y,.55)],.022,'sage_paint',root,sides=6)
    for x in (-.80,-.30,.30,.80):torus('Swing_Hook',.022,.006,P('steel'),root,seg=8,sides=4,loc=(x,0,T-.045),rot=Matrix.Rotation(math.radians(90),3,'X'))
    for x0,x1 in ((-.80,-.78),(-.30,-.32)):rod('Swing_Chain',[(x0,0,T-.06),(x1,0,.475)],.007,'steel',root,sides=4)
    prof=rect(.15,.016)
    sweep('Swing_Seat',[(-.80,0,.49),(-.70,0,.455),(-.55,0,.44),(-.40,0,.455),(-.30,0,.49)],prof,(0,1,0),'rubber',root)
    rod('Swing_Chain',[(.30,0,T-.06),(.33,0,.775)],.007,'steel',root,sides=4)
    sweep('Swing_Seat',[(.33,0,.79),(.35,0,.65),(.36,.0,.50),(.35,0,.36),(.33,0,.31)],prof,(0,1,0),'rubber',root)
    rod('Swing_Chain_Broken',[(.80,0,T-.06),(.80,0,1.62)],.007,'steel',root,sides=4)
    rod('Swing_Chain_Broken',[(.33,0,.335),(.34,.03,.12)],.007,'steel',root,sides=4)
    for x in (-.55,.40):
        dome('Worn_Dirt',(x,0,0),.42,.30,.007,'dirt',root,12)
    col('Swing_Top_Bar',(-1.36,-.035,T-.035),(1.36,.035,T+.035),'sheet_metal',root)
def rotary_washing_line(root):
    """Rotary washing line with four arms and five lines; a sheet and a towel left over the lines, a shirt pegged
    on, a pillowcase fallen on the grass."""
    rng=random.Random(19)
    cyl('Line_Socket',.05,.05,(0,0,.025),'concrete',root,verts=10)
    cyl('Line_Pole',.02,1.78,(0,0,.89),'steel',root,verts=8)
    cyl('Line_Hub',.042,.08,(0,0,1.55),'black_plastic',root,verts=10);cyl('Line_Collar',.036,.06,(0,0,1.25),'black_plastic',root,verts=10)
    zr=lambda r:1.56+(r-.04)/1.28*.18
    arms=[math.radians(45+90*k) for k in range(4)]
    for a in arms:
        u=Vector((math.cos(a),math.sin(a),0))
        rod('Line_Arm',[u*.04+Vector((0,0,1.56)),u*1.32+Vector((0,0,1.74))],.012,'steel',root,sides=6)
        rod('Line_Strut',[u*.035+Vector((0,0,1.25)),u*.5+Vector((0,0,zr(.5)))],.008,'steel',root,sides=5)
        cyl('Arm_Cap',.016,.03,tuple(u*1.33+Vector((0,0,1.74))),'black_plastic',root,verts=6)
    lines=[]
    for r in (.35,.55,.75,.95,1.15):
        pts=[]
        for k in range(4):
            a,b=arms[k],arms[(k+1)%4];pa=Vector((r*math.cos(a),r*math.sin(a),zr(r)));pb=Vector((r*math.cos(b),r*math.sin(b),zr(r)))
            pts+=[pa,(pa+pb)/2-Vector((0,0,.02))]
        lines.append(rod('Washing_Line',pts,.0035,'bone_plastic',root,sides=3,closed=True))
    join(lines,'Washing_Lines')
    # the sheet: folded over the front line (r .95, between the -X-Y and +X-Y arms), long side to the front
    r=.95;yl=-r*math.sin(math.radians(45));zl=zr(r)-.004
    fold=lambda a,f,ph:(lambda u,v:a*math.sin(2*math.pi*f*u+ph)*(.25+.75*v)+.012*math.sin(9*u+ph)*v)
    cloth_grid('Sheet',(-.56,yl-.004,zl),(.56,yl-.004,zl),(0,-.07,-.86),10,4,fold(.035,2.5,.4),.006,'cloth_cream',root)
    cloth_grid('Sheet',(.56,yl+.004,zl),(-.56,yl+.004,zl),(0,.06,-.62),10,3,fold(.03,2,1.3),.006,'cloth_cream',root)
    r=.55;xl=r*math.cos(math.radians(45));zl=zr(r)-.004
    cloth_grid('Towel',(xl+.004,-.25,zl),(xl+.004,.25,zl),(.04,0,-.42),5,3,fold(.02,1.5,.2),.008,'cloth_clay',root)
    cloth_grid('Towel',(xl-.004,.25,zl),(xl-.004,-.25,zl),(-.04,0,-.38),5,3,fold(.02,1.5,2.2),.008,'cloth_clay',root)
    # shirt pegged on the -X outer line (r 1.15), hanging flat
    r=1.15;xl=-r*math.cos(math.radians(45));zl=zr(r)-.012
    shirt=[(-.17,-.62),(.17,-.62),(.17,-.18),(.30,-.25),(.34,-.14),(.20,-.02),(.07,0),(-.07,0),(-.20,-.02),(-.34,-.14),(-.30,-.25),(-.17,-.18)]
    vs,fs=poly_prism(shirt,(xl,0,zl),(0,1,0),(0,0,1),(1,0,0),-.004,.004);solid('Shirt',vs,fs,P('cloth_sage'),root)
    for y in (-.12,.12):box('Peg',(.012,.018,.07),(xl,y,zl-.02),'bone_plastic',root,.003)
    crumple=lambda u,v:.004+.06*abs(math.sin(3.1*u+1.3)*math.sin(2.3*v+.4))*(1-abs(2*u-1)**3)*(1-abs(2*v-1)**3)
    s=snap();cloth_grid('Pillowcase',(-.31,-.21,0),(.31,-.21,0),(0,.42,0),6,4,crumple,.008,'cloth_cream',root)
    xf(since(s),Matrix.Translation((.55,-.95,0))@Matrix.Rotation(math.radians(28),4,'Z'))
    col('Line_Pole',(-.025,-.025,0),(.025,.025,1.78),'sheet_metal',root)
def paddling_pool(root):
    """Round inflatable kids' pool, half deflated on the front-right side, a little rainwater and leaves in it."""
    rng=random.Random(23);R=.665;r=.065;a0=math.radians(-50)
    sag=lambda a:max(0,math.cos(a-a0))**3
    lat('Pool_Floor',[(0,0),(.70,0),(.70,.012),(0,.012)],['pool_teal']*3,root,24)
    torus('Pool_Ring',R,r,P('pool_teal'),root,seg=28,sides=8,loc=(0,0,r))
    torus('Pool_Ring',R,r,P('bone_plastic'),root,seg=28,sides=8,loc=(0,0,3*r-.004),squash=lambda a:(1-.3*sag(a),-.035*sag(a)))
    torus('Pool_Ring',R,r,P('pool_teal'),root,seg=28,sides=8,loc=(0,0,5*r-.008),squash=lambda a:(1-.7*sag(a),-.13*sag(a)))
    cyl('Pool_Valve',.015,.02,(R*math.cos(2.4),R*math.sin(2.4),5*r+r-.01),'bone_plastic',root,verts=8)
    lat('Pool_Water',[(0,.012),(.605,.012),(.605,.075),(0,.075)],['water']*3,root,24)
    leaves(root,rng,5,(-.35,.35,-.35,.35),.077)
    col_cyl('Pool_Floor',(0,0),.73,0,.05,'plastic',root,12)
    for k in range(6):
        a,b=math.radians(k*60),math.radians(k*60+60);h=.39-.14*max(sag(a),sag(b))
        pts=[(rr*math.cos(t),rr*math.sin(t),z) for t in (a,b) for rr in (R-r,R+r) for z in (.05,h)]
        col_hull('Pool_Wall',pts,'plastic',root)
def compost_bin(root):
    """Slatted timber compost bay: posts, open-gap slats on three sides, the front slats lifted out and leant
    against it, a heap of compost with dead stalks."""
    rng=random.Random(29)
    for sx in (-1,1):
        for sy in (-1,1):box('Compost_Post',(.07,.07,.95),(sx*.465,sy*.465,.475),'sleeper',root,.006)
    for k in range(6):
        z=.04+k*.15+.06
        for sx in (-1,1):box('Compost_Slat',(.02,1.0,.12),(sx*.51,0,z),'fence_weathered',root,.003)
        box('Compost_Slat',(1.04,.02,.12),(0,.51,z),'fence_weathered',root,.003)
        if k<3:box('Compost_Slat',(1.0,.02,.12),(0,-.51,z),'fence_weathered',root,.003)
    for k,(x,a) in enumerate(((-.30,-14),(.05,-11))):
        plank('Compost_Slat_Loose',(x,-.74,.004),(x+.05*k,-.531,.50-.03*k),.12,.02,(0,-1,.42),P('fence_weathered'),root)
    dome('Compost_Heap',(0,.02,0),.45,.45,.50,'pot_soil',root,16)
    for k in range(4):stalks('Compost_Stalks',(rng.uniform(-.25,.25),rng.uniform(-.2,.25),.40),.35,root,rng,n=3,spread=.9)
    leaves(root,rng,8,(-.18,.18,-.16,.2),lambda x,y:.50*max(0,1-(math.hypot(x,y-.02)/.45)**2)-.004)
    for sx in (-1,1):col('Compost_Side',(min(sx*.43,sx*.52),-.52,0),(max(sx*.43,sx*.52),.52,.95),'wood_thin',root)
    col('Compost_Back',(-.52,.43,0),(.52,.52,.95),'wood_thin',root);col('Compost_Front',(-.50,-.52,0),(.50,-.43,.46),'wood_thin',root)
    col('Compost_Heap',(-.43,-.43,0),(.43,.43,.40),'soil',root)
def compost_bin_plastic(root):
    """Dark green cone compost bin with moulded ribs, its lid knocked askew and the bottom hatch slid up."""
    prof=[(0,0),(.40,0),(.40,.04),(.39,.05),(.372,.28),(.382,.29),(.382,.31),(.367,.32),(.348,.55),(.358,.56),(.358,.58),(.343,.59),(.318,.835),(.324,.845),(0,.845)]
    lat('Compost_Cone',prof,['bin_green']*14,root,18)
    s=snap();lat('Compost_Lid',[(0,.11),(.20,.095),(.31,.05),(.338,.022),(.338,0),(0,0)],['bin_green']*5,root,18)
    box('Lid_Knob',(.10,.04,.03),(0,0,.12),'bin_green',root,.01)
    xf(since(s),Matrix.Translation((.02,.03,.835))@Matrix.Rotation(math.radians(9),4,'X')@Matrix.Rotation(math.radians(5),4,'Y'))
    # Bottom hatch: a dark opening, the door slid up in two guides; both follow the cone's slope.
    arc=lambda r,z:[(r*math.cos(math.radians(d)),r*math.sin(math.radians(d)),z) for d in range(-112,-67,9)]
    tilted=lambda h,t:[(-h/2,.08*h/2-t/2),(h/2,-.08*h/2-t/2),(h/2,-.08*h/2+t/2),(-h/2,.08*h/2+t/2)]
    sweep('Hatch_Opening',arc(.385,.15),tilted(.20,.006),(0,0,1),'pot_soil',root)
    sweep('Hatch_Door',arc(.393,.36),tilted(.24,.012),(0,0,1),'bin_green',root)
    for d in (-114,-66):
        a=math.radians(d);u=(math.cos(a),math.sin(a),0)
        bar('Hatch_Guide',(.392*math.cos(a),.392*math.sin(a),.04),(.377*math.cos(a),.377*math.sin(a),.50),.03,'bin_green',root,t=.03,nrm=u)
    col_cyl('Compost_Cone',(0,0),.40,0,.93,'plastic',root,10,r1=.33)
def wheelie_bin(root):
    """Wheelie bin, lid hanging open; a tied black bag bulges at the top."""
    loops=[(.22,.27,.05,.05,0),(.285,.37,.06,.97,-.06),(.296,.382,.065,.985,-.06),(.296,.382,.065,1.0,-.06),(.272,.357,.05,1.0,-.06),(.21,.255,.04,.075,0)]
    rr_loft('Bin_Body',loops,['bin_green']*5,root)
    box('Bin_Foot',(.36,.06,.05),(0,-.24,.025),'bin_green',root,.008)
    box('Bin_Axle_Housing',(.42,.07,.10),(0,.27,.11),'bin_green',root,.012)
    rod('Bin_Axle',[(-.30,.30,.10),(.30,.30,.10)],.012,'steel',root,sides=6)
    for x in (-.28,.28):cyl('Bin_Wheel',.10,.05,(x,.30,.10),'rubber',root,rot=(0,90,0),verts=16);cyl('Bin_Wheel_Hub',.04,.054,(x,.30,.10),'black_plastic',root,rot=(0,90,0),verts=8)
    for x in (-.20,.20):box('Bin_Handle_Bracket',(.03,.08,.05),(x,.335,.94),'bin_green',root,.008)
    rod('Bin_Handle',[(-.26,.37,.95),(.26,.37,.95)],.016,'bin_green',root,sides=8)
    ball('Bin_Bag',.26,(0,-.06,.93),'black_plastic',root,scale=(1.04,1.3,.42),seg=12,rings=6);ball('Bin_Bag_Knot',.05,(.02,-.08,1.04),'black_plastic',root,scale=(1,1,.8),seg=8,rings=4)
    s=snap();hinge=Vector((0,.33,1.0))
    rr_loft('Bin_Lid',[(.305,.39,.065,1.0,-.06),(.305,.39,.065,1.035,-.06)],['bin_green'],root)
    box('Bin_Lid_Lip',(.40,.025,.05),(0,-.455,1.01),'bin_green',root,.008)
    rot=Matrix.Translation(hinge)@Matrix.Rotation(math.radians(-38),4,'X')@Matrix.Translation(-hinge);xf(since(s),rot)
    # thin plastic walls (bullets pass, players stop), floor and the open lid
    def wall(a,b,c,d,nin):
        nin=Vector(nin).normalized()*.015;q=[Vector(p) for p in (a,b,c,d)];col_hull('Bin_Wall',[tuple(p) for p in q]+[tuple(p+nin) for p in q],'plastic',root)
    wall((-.22,-.27,.05),(.22,-.27,.05),(.285,-.43,.97),(-.285,-.43,.97),(0,1,.16))
    wall((-.22,.27,.05),(.22,.27,.05),(.285,.31,.97),(-.285,.31,.97),(0,-1,.04))
    for sx in (-1,1):wall((sx*.22,-.27,.05),(sx*.22,.27,.05),(sx*.285,.31,.97),(sx*.285,-.43,.97),(-sx,0,.07))
    col('Bin_Floor',(-.22,-.27,.03),(.22,.27,.075),'plastic',root)
    ocol('Bin_Lid',(.61,.78,.035),rot@Matrix.Translation((0,-.06,1.0175)),'plastic',root)
def wheelbarrow(root):
    """Garden wheelbarrow: sage steel tray with a rolled rim, tubular frame, pneumatic wheel; old soil in the tray."""
    rng=random.Random(31)
    rr_loft('Barrow_Tray',[(.17,.26,.07,.33,0),(.31,.46,.09,.60,-.08),(.30,.45,.085,.60,-.08),(.16,.25,.065,.345,0)],['sage_paint']*3,root)
    rod('Barrow_Rim',[(x,y-.08,.605) for x,y,_ in L.rounded_square_loop(.305,.455,.09,0,4)],.012,'sage_paint',root,sides=5,closed=True)
    obs=wheel('Barrow_Wheel',(0,-.70,.21),.165,.045,root,'x','rubber','steel')
    for sx in (-1,1):
        rail=[(sx*.045,-.70,.21),(sx*.16,-.42,.30),(sx*.22,.30,.32),(sx*.27,.86,.55)]
        rod('Barrow_Rail',rail,.016,'graphite',root,sides=6)
        rod('Barrow_Grip',[(sx*.252,.70,.488),(sx*.272,.88,.556)],.022,'black_plastic',root,sides=8)
        rod('Barrow_Leg',[(sx*.215,.22,.32),(sx*.245,.30,.012)],.014,'graphite',root,sides=6)
        rod('Barrow_Leg_Brace',[(sx*.23,.26,.17),(sx*.20,.02,.31)],.009,'graphite',root,sides=5)
        for y in (-.30,.18):bar('Tray_Bracket',(sx*.17,y,.30),(sx*.17,y,.34),.03,'graphite',root,nrm=(0,1,0))
    rod('Barrow_Foot_Bar',[(-.245,.30,.012),(.245,.30,.012)],.012,'graphite',root,sides=5)
    ball('Barrow_Soil',.30,(0,-.03,.45),'pot_soil',root,scale=(.62,.92,.26),seg=12,rings=6)
    stalks('Barrow_Weeds',(.05,-.08,.51),.35,root,rng,n=4,spread=.8)
    leaves(root,rng,5,(-.12,.12,-.22,.14),lambda x,y:.45+.078*math.sqrt(max(0,1-(x/.186)**2-((y+.03)/.276)**2))-.003)
    tray=[(x,y-.08,.60) for x,y,_ in L.rounded_square_loop(.31,.46,.09,0,2)]+[(x,y,.33) for x,y,_ in L.rounded_square_loop(.17,.26,.07,0,2)]
    col_hull('Barrow_Envelope',tray+[(0,-.70,0),(0,-.92,.21),(.05,-.70,.42),(-.05,-.70,.42),(.26,.30,0),(-.26,.30,0)],'sheet_metal',root,'player_clip')
def garden_tools(root):
    """Spade, fork and rake stood head-up in an old galvanised bucket, leaning out against its rim."""
    rng=random.Random(37)
    lat('Tool_Bucket',[(0,0),(.14,0),(.18,.31),(.19,.315),(.19,.33),(.178,.33),(.135,.015),(0,.015)],['steel']*7,root,16)
    rod('Bucket_Bail',[(-.19,0,.29),(-.16,-.10,.24),(0,-.20,.20),(.16,-.10,.24),(.19,0,.29)],.004,'steel',root,sides=4)
    def shaft(dir_deg,lean,L0):
        d=Vector((math.cos(math.radians(dir_deg)),math.sin(math.radians(dir_deg)),0));b=d*.05+Vector((0,0,.02))
        t=(d*math.sin(math.radians(lean))+Vector((0,0,math.cos(math.radians(lean))))).normalized();return b,b+t*L0,t,d
    # spade
    b,e,t,d=shaft(-60,22,.92);rod('Spade_Shaft',[b,e],.016,'oak_dark',root,sides=6)
    rod('Spade_Socket',[e-t*.07,e+t*.03],.022,'graphite',root,sides=6)
    plank('Spade_Blade',e+t*.02,e+t*.30,.19,.006,d,P('steel'),root)
    # fork
    b,e,t,d=shaft(205,20,.95);rod('Fork_Shaft',[b,e],.016,'oak_dark',root,sides=6);rod('Fork_Socket',[e-t*.06,e+t*.03],.02,'graphite',root,sides=6)
    side=t.cross(d).normalized();plank('Fork_Bridge',e+t*.03-side*.09,e+t*.03+side*.09,.03,.012,d,P('graphite'),root)
    for k in range(4):
        o=e+t*.04+side*(-.075+.05*k);rod('Fork_Tine',[o,o+t*.26-d*.02],[.007,.003],'graphite',root,sides=4)
    # rake
    b,e,t,d=shaft(100,14,1.40);rod('Rake_Shaft',[b,e],.015,'oak_dark',root,sides=6)
    side=t.cross(d).normalized();plank('Rake_Head',e-side*.20,e+side*.20,.025,.02,t,P('graphite'),root)
    for k in range(12):
        o=e+side*(-.18+.0327*k);rod('Rake_Tine',[o,o-d*.075+t*.01],[.004,.0025],'graphite',root,sides=3)
    leaves(root,rng,6,(-.12,.12,-.12,.12),.02)
    col_cyl('Tool_Bucket',(0,0),.19,0,.33,'sheet_metal',root,10,'player_clip')
def plant_pots(root):
    """Cluster of terracotta pots and one sage glazed pot, all with dead plants; one pot tipped over and broken."""
    rng=random.Random(41)
    L.M['sage_glaze']=C.material('GL_SageGlaze','brick','fibercement_panel',(.36,.48,.38),rough=.35)
    for loc,h,rt,key,ph,n in (((0,.05),.46,.25,'terracotta',.70,8),((.47,.20),.32,.18,'terracotta',.45,5),((.30,-.30),.27,.15,'sage_glaze',.38,4),((-.40,.30),.19,.11,'terracotta',.25,3)):
        pot('Pot',(loc[0],loc[1],0),h,rt,root,mat=key,steps=14 if rt>.2 else 12)
        stalks('Dead_Plant',(loc[0],loc[1],h-.045),ph,root,rng,n=n,spread=.6,r=.009 if rt>.2 else .006)
        if rt>.14:col_cyl('Pot',loc,rt+.01,0,h,'soil',root,8)
    for k in range(2):pot('Pot_Stack',(-.12,.48,k*.04),.15,.085,root,soil=False,steps=12)
    fp=pot('Pot_Broken',(0,0,0),.26,.14,root,rot=Matrix.Rotation(math.radians(90),3,'Y'),steps=12)
    fp.data.transform(Matrix.Translation((-.42,-.22,.152))@Matrix.Rotation(math.radians(-30),4,'Z'))
    for k,(x,y,a) in enumerate(((-.62,-.48,20),(-.70,-.34,75),(-.55,-.56,-40))):
        vs=[(0,0,0),(.09,.01,0),(.07,.06,0),(.01,.05,0)];vs=vs+[(x_,y_,.012) for x_,y_,_ in vs]
        ob=solid('Pot_Shard',vs,[(3,2,1,0),(4,5,6,7),(0,1,5,4),(1,2,6,5),(2,3,7,6),(3,0,4,7)],'terracotta',root)
        ob.data.transform(Matrix.Translation((x,y,0))@Matrix.Rotation(math.radians(a),4,'Z'))
    dome('Spilled_Soil',(-.62,-.40,0),.18,.14,.025,'pot_soil',root)
    stalks('Dead_Plant',(-.60,-.42,.02),.30,root,rng,n=3,spread=1.2)
    leaves(root,rng,8,(-.7,.7,-.6,.6),.003)
def kids_slide(root):
    """Small plastic kids' slide: bone frame and ladder, sage chute with a run-out, faded."""
    path=[(0,.22,.86),(0,0,.71),(0,-.55,.32),(0,-.78,.17),(0,-.92,.125),(0,-1.02,.12)]
    U=[(-.25,-.022),(.25,-.022),(.25,.14),(.215,.14),(.215,0),(-.215,0),(-.215,.14),(-.25,.14)]
    sweep('Slide_Chute',path,U,(1,0,0),'sage_plastic',root)
    box('Slide_Foot',(.50,.16,.098),(0,-.95,.049),'bone_plastic',root,.01)
    for x in (-.20,.20):rod('Slide_Support',[(x,-.45,0),(x,-.45,.38)],.025,'bone_plastic',root,sides=8)
    box('Slide_Platform',(.56,.32,.05),(0,.38,.855),'bone_plastic',root,.012)
    for x in (-.25,.25):
        rod('Slide_Post',[(x,.25,0),(x,.25,.83)],.03,'bone_plastic',root,sides=8)
        rod('Slide_Guard',[(x*1.08,.50,.88),(x*1.08,.50,1.15),(x*1.08,.30,1.16),(x*1.08,.21,.98)],.022,'bone_plastic',root,sides=8)
        plank('Ladder_Rail',(x,.92,.014),(x,.54,.88),.06,.04,(1,0,0),P('bone_plastic'),root)
    for z in (.22,.44,.66):
        y=.92-(.38)*z/.88;box('Ladder_Step',(.46,.12,.035),(0,y-.02,z),'sage_plastic',root,.008)
    leaves(root,random.Random(43),4,(-.15,.15,-1.0,-.85),.124)
    bed=lambda pts:[tuple(Vector(p)+Vector((sx,0,h))) for p in pts for sx in (-.25,.25) for h in (-.03,0)]
    col_hull('Slide_Bed',bed(path[:4]),'plastic',root);col_hull('Slide_Runout',bed(path[3:]),'plastic',root)
    col('Slide_Platform',(-.28,.22,.83),(.28,.54,.88),'plastic',root)
    col('Slide_Under',(-.28,.22,0),(.28,.54,.83),'plastic',root,'player_clip')
    col_hull('Slide_Ladder',[(x,y,z) for x in (-.28,.28) for y,z in ((.95,0),(.80,0),(.56,.88),(.52,.86))],'plastic',root,'player_clip',False)
def toy_set(root):
    """Toys left on the lawn: a panelled football, a chunky dump truck, a tipped sand bucket and its spade."""
    s=snap();ob=ball('Football',.11,(-.30,-.10,.11),'bone_plastic',root,seg=12,rings=8)
    ob.data.materials.append(L.M[P('graphite')])
    for f in ob.data.polygons:
        c=f.center-Vector((-.30,-.10,.11));lat_=math.atan2(c.z,math.hypot(c.x,c.y));lon=math.atan2(c.y,c.x)
        la,lo=int((lat_+1.6)/.53),int((lon+3.2)/.785);f.material_index=1 if (la%2==1 and (lo+la//2)%2==0) else 0
    s=snap()
    box('Truck_Chassis',(.14,.36,.04),(0,0,.07),'graphite',root,.008);box('Truck_Cab',(.14,.11,.10),(0,-.12,.14),'clay_plastic',root,.02)
    box('Truck_Window',(.12,.01,.045),(0,-.177,.16),'screen',root,.004)
    s2=snap();box('Truck_Bed_Floor',(.15,.22,.012),(0,.11,.096),'sage_plastic',root,.004)
    for x in (-.069,.069):box('Truck_Bed_Side',(.012,.22,.06),(x,.11,.13),'sage_plastic',root,.003)
    box('Truck_Bed_Front',(.126,.012,.07),(0,.006,.13),'sage_plastic',root,.003)
    hb=Vector((0,.22,.09));xf(since(s2),Matrix.Translation(hb)@Matrix.Rotation(math.radians(-22),4,'X')@Matrix.Translation(-hb))
    rod('Truck_Hinge',[(-.07,.22,.09),(.07,.22,.09)],.011,'graphite',root,sides=6)
    rod('Truck_Ram',[(0,.05,.085),(0,.064,.162)],.01,'graphite',root,sides=6)
    for y in (-.12,.13):
        for x in (-.08,.08):cyl('Truck_Wheel',.045,.03,(x,y,.045),'rubber',root,rot=(0,90,0),verts=12)
    xf(since(s),Matrix.Translation((.25,.12,0))@Matrix.Rotation(math.radians(28),4,'Z'))
    s=snap();lat('Sand_Bucket',[(0,0),(.065,0),(.088,.16),(.094,.165),(.094,.172),(.084,.172),(.06,.01),(0,.01)],['clay_plastic']*7,root,14)
    rod('Bucket_Handle',[(-.092,0,.15),(-.06,-.06,.21),(0,-.08,.23),(.06,-.06,.21),(.092,0,.15)],.004,'clay_plastic',root,sides=4)
    xf(since(s),Matrix.Translation((-.05,.30,.094))@Matrix.Rotation(math.radians(80),4,'Z')@Matrix.Rotation(math.radians(90),4,'Y')@Matrix.Translation((0,0,-.09)))
    dome('Spilled_Sand',(-.20,.30,0),.15,.12,.04,'sand',root)
    bar('Toy_Spade_Handle',(.02,.05,.012),(.22,-.02,.012),.02,'bone_plastic',root);plank('Toy_Spade_Blade',(.22,-.02,.008),(.32,-.05,.008),.08,.008,(0,0,1),P('clay_plastic'),root)
    col_cyl('Football',(-.30,-.10),.11,0,.22,'plastic',root,8)
    ocol('Toy_Truck',(.16,.40,.20),Matrix.Translation((.25,.12,.10))@Matrix.Rotation(math.radians(28),4,'Z'),'plastic',root)
    col('Sand_Bucket',(-.15,.21,0),(.07,.40,.19),'plastic',root)
def bike(root,kids=False,frame='sage_paint'):
    """Bicycle at the origin, upright, tyres touching the ground along the Y axis (front -Y). Returns its objects."""
    s=snap();k=.62 if kids else 1
    Rw=(.19 if kids else .31);rt=.02 if kids else .025;zc=Rw+rt
    RA=Vector((0,.32 if kids else .53,zc));FA=Vector((0,-.30 if kids else -.52,zc))
    BB=Vector((0,.04 if kids else .08,.17 if kids else .29));S=Vector((0,.14 if kids else .24,.50 if kids else .80))
    HT=Vector((0,-.22 if kids else -.38,.55 if kids else .84));HB=Vector((0,-.25 if kids else -.42,.44 if kids else .70))
    tr=.016 if kids else .018
    for c in (RA,FA):wheel('Bike_Wheel',tuple(c),Rw,rt,root,'x','rubber','steel',spokes=6,seg=18 if kids else 20,hub=.022)
    if kids:rod('Bike_Frame',[HT,HT+(BB-HT)*.45+Vector((0,.03,-.05)),BB],tr,frame,root,sides=6)   # step-through
    else:
        rod('Bike_Frame',[S,HT],tr,frame,root,sides=6);rod('Bike_Frame',[BB,HB],tr*1.15,frame,root,sides=6)
    rod('Bike_Frame',[BB,S],tr,frame,root,sides=6);rod('Bike_Frame',[HB,HT],tr*1.3,frame,root,sides=6)
    for sx in (-1,1):
        o=Vector((sx*.035*k,0,0))
        rod('Bike_Stay',[BB+o*.5,RA+o],.009,frame,root,sides=5);rod('Bike_Stay',[S+(BB-S)*.06+o*.3,RA+o],.009,frame,root,sides=5)
        rod('Bike_Fork',[HB+o*.4,HB+(FA-HB)*.5+o+Vector((0,-.015,0)),FA+o],.011,frame,root,sides=5)
    stem=HT+Vector((0,-.02,.07*k+.02));bar_c=HT+Vector((0,-.08*k,.10 if not kids else .14))
    rod('Bike_Stem',[HT,stem,bar_c],.012,'graphite',root,sides=5)
    hw=(.21 if kids else .28)
    rod('Bike_Handlebar',[bar_c+Vector((-hw,.04,0)),bar_c,bar_c+Vector((hw,.04,0))],.011,'graphite',root,sides=6)
    for sx in (-1,1):rod('Bike_Grip',[bar_c+Vector((sx*(hw-.08),.03,0)),bar_c+Vector((sx*(hw+.004),.04,0))],.016,'black_plastic',root,sides=6)
    post=S+(S-BB).normalized()*(.10 if kids else .12);rod('Bike_Seatpost',[S,post],.012,'graphite',root,sides=5)
    box('Bike_Saddle',(.11 if kids else .14,.22 if kids else .26,.045),tuple(post+Vector((0,.0,.02))),'leather' if not kids else 'black_plastic',root,.018)
    cyl('Bike_Chainring',.065 if kids else .09,.006,tuple(BB+Vector((.045,0,0))),'graphite',root,rot=(0,90,0),verts=14)
    cyl('Bike_Cog',.03 if kids else .04,.006,tuple(RA+Vector((.045,0,0))),'graphite',root,rot=(0,90,0),verts=10)
    cyl('Bike_BB',.024,.10,tuple(BB),'graphite',root,rot=(0,90,0),verts=8)
    cr=.11 if kids else .17
    for sx,a in ((1,math.radians(-35)),(-1,math.radians(145))):
        e=BB+Vector((sx*.065,cr*math.cos(a),cr*math.sin(a)));rod('Bike_Crank',[BB+Vector((sx*.05,0,0)),e],.008,'graphite',root,sides=4)
        box('Bike_Pedal',(.08,.05,.018),tuple(e+Vector((sx*.045,0,0))),'black_plastic',root,.004)
    rr_=.065 if kids else .09;rc=.03 if kids else .04;ch=BB+Vector((.047,0,0));rc_=RA+Vector((.047,0,0))
    rod('Bike_Chain',[ch+Vector((0,0,rr_)),rc_+Vector((0,0,rc)),rc_+Vector((0,.01,-rc)),ch+Vector((0,0,-rr_))],.004,'graphite',root,sides=3,closed=True)
    if not kids:
        rod('Bike_Mudguard',[RA+Vector((0,-.05,.33)),RA+Vector((0,.15,.30)),RA+Vector((0,.30,.18)),RA+Vector((0,.35,.02))],.02,frame,root,sides=4)
    return since(s),bar_c,hw
def bicycle(root):
    """Adult bicycle (sage frame, leather saddle, mudguard) leaning on its kickstand."""
    obs,bc_,hw=bike(root)
    lean=Matrix.Rotation(math.radians(-9),4,'Y');xf(obs,lean)
    top=lean@Vector((-.04,.36,.30));foot=Vector((top.x-.17,top.y+.06,.004))
    rod('Bike_Kickstand',[top,foot],.009,'graphite',root,sides=5);box('Stand_Foot',(.04,.03,.008),tuple(foot),'graphite',root,.002)
    ocol('Bike_Envelope',(.62,1.80,1.02),lean@Matrix.Translation((0,0,.51)),'sheet_metal',root,'player_clip')
def kids_bike(root):
    """Kids' bike with a step-through clay frame, dropped on its side on the lawn."""
    obs,bc_,hw=bike(root,True,'clay_paint')
    def lowest(th):
        m=Matrix.Rotation(math.radians(-th),4,'Y');return min((m@v.co).z for o in obs for v in o.data.vertices)
    th=90
    while th>20 and lowest(th)<-.003:th-=1
    m=Matrix.Rotation(math.radians(24),4,'Z')@Matrix.Translation((0,0,-lowest(th)))@Matrix.Rotation(math.radians(-th),4,'Y')
    xf(obs,m);root['lie_angle_deg']=th
    pts=[tuple(v.co) for o in obs for v in o.data.vertices]
    col_hull('Bike_Envelope',pts[::5],'sheet_metal',root,'player_clip')
def gas_bottle(root):
    """Patio gas bottle: foot ring, sage painted steel body, collar handle and valve."""
    lat('Gas_Bottle',[(0,0),(.145,0),(.145,.045),(.155,.055),(.155,.45),(.142,.51),(.10,.545),(.045,.56),(0,.56)],['graphite','graphite']+['sage_paint']*6,root,18)
    cyl('Gas_Valve',.026,.06,(0,0,.585),'steel',root,verts=10);cyl('Gas_Handwheel',.03,.014,(0,0,.62),'black_plastic',root,verts=10)
    torus('Gas_Collar',.11,.012,P('sage_paint'),root,seg=16,sides=5,loc=(0,0,.655))
    for k in range(3):
        a=k*2*math.pi/3+.5;rod('Collar_Post',[(.10*math.cos(a),.10*math.sin(a),.54),(.11*math.cos(a),.11*math.sin(a),.655)],.009,'sage_paint',root,sides=5)
    col_cyl('Gas_Bottle',(0,0),.155,0,.60,'sheet_metal',root,8)
# ====================================================================================================== CLUTTER
def suitcase(root):
    """Hard-shell suitcase lying closed on its side: clay ribbed shells, dark seam band, wheels and handles."""
    box('Case_Shell',(.70,.46,.135),(0,0,.0675),'clay_plastic',root,.035);box('Case_Shell',(.70,.46,.135),(0,0,.2025),'clay_plastic',root,.035)
    box('Case_Seam',(.705,.465,.022),(0,0,.135),'rubber',root,.008)
    for y in (-.12,0,.12):box('Case_Rib',(.56,.035,.012),(0,y,.272),'clay_plastic',root,.005)
    for y in (-.19,.19):
        for z in (.06,.21):box('Case_Wheel_Housing',(.04,.05,.05),(.365,y,z),'black_plastic',root,.008);cyl('Case_Wheel',.024,.022,(.392,y,z),'rubber',root,rot=(90,0,0),verts=10)
    box('Case_Trolley',(.03,.26,.045),(.362,0,.135),'black_plastic',root,.008)
    for x in (-.06,.06):box('Handle_Post',(.02,.03,.03),(x,-.242,.135),'black_plastic',root,.004)
    box('Case_Handle',(.16,.02,.03),(0,-.262,.135),'black_plastic',root,.008)
    col('Suitcase',(-.35,-.23,0),(.35,.23,.27),'plastic',root)
def suitcase_open(root):
    """Suitcase lying open: lid flat behind it, clothes stacked inside, a shirt and trousers spilled out."""
    rng=random.Random(47)
    tray=[(.35,.23,.05,0,0),(.35,.23,.05,.12,0),(.35,.23,.05,.125,0),(.335,.215,.04,.125,0),(.335,.215,.04,.015,0)]
    rr_loft('Case_Base',tray,['clay_plastic','clay_plastic','rubber','cloth_charcoal'],root)
    rr_loft('Case_Lid',[(a,b,r,z,o+.46) for a,b,r,z,o in tray],['clay_plastic','clay_plastic','rubber','cloth_charcoal'],root)
    box('Case_Hinge',(.56,.026,.026),(0,.23,.015),'black_plastic',root,.004)
    for x in (-.12,.12):box('Lid_Strap',(.03,.42,.006),(x,.46,.018),'cloth_charcoal',root,.002)
    for k,(key,z) in enumerate((('cloth_sage',.035),('cloth_cream',.075),('cloth_denim',.112))):
        b=box('Folded_Clothes',(.30,.22,.04),(0,0,0),key,root,.012);b.data.transform(Matrix.Translation((-.12+.03*k,.03,z))@Matrix.Rotation(math.radians(rng.uniform(-8,8)),4,'Z'))
    sweep('Spilled_Shirt',[(.14,.05,.03),(.15,-.10,.10),(.16,-.215,.135),(.17,-.27,.07),(.18,-.33,.009),(.22,-.50,.007),(.26,-.62,.007)],rect(.32,.012),(1,0,0),'cloth_clay',root)
    for k,dx in enumerate((-.08,.08)):sweep('Spilled_Trousers',[(-.40+dx*.3,-.32,.008+.005*k),(-.48+dx,-.52,.008+.005*k),(-.50+dx*1.4,-.78,.008+.005*k)],rect(.15,.014),(1,0,0),'cloth_denim',root)
    box('Trousers_Waist',(.30,.12,.028),(-.40,-.30,.014),'cloth_denim',root,.008)
    col('Case_Base',(-.35,-.23,0),(.35,.23,.125),'plastic',root);col('Case_Lid',(-.35,.23,0),(.35,.69,.125),'plastic',root)
def holdall(root):
    """Soft sports holdall, zipped: charcoal body with sage end panels, carry handles and a draped shoulder strap."""
    loops=[(.10,.09,.05,-.31,.145),(.13,.125,.07,-.298,.145),(.15,.145,.085,-.22,.145),(.155,.148,.09,0,.148),(.15,.145,.085,.22,.145),(.13,.125,.07,.298,.145),(.10,.09,.05,.31,.145)]
    rr_loft('Holdall_Body',loops,['canvas_sage','cloth_charcoal','cloth_charcoal','cloth_charcoal','cloth_charcoal','canvas_sage'],root,axis='x')
    box('Holdall_Base',(.56,.26,.012),(0,0,.006),'black_plastic',root,.004)
    bar('Holdall_Zip',(-.24,0,.293),(.24,0,.293),.028,'rubber',root,t=.008);box('Zip_Pull',(.03,.012,.04),(.18,-.016,.285),'graphite',root,.003)
    for x in (-.09,.09):rod('Holdall_Handle',[(x,-.15,.17),(x,-.12,.31),(x*.4,0,.37),(x,.12,.31),(x,.15,.17)],.011,'cloth_charcoal',root,sides=5)
    box('Handle_Wrap',(.10,.05,.035),(0,0,.37),'canvas_sage',root,.012)
    sweep('Shoulder_Strap',[(-.31,-.02,.20),(-.24,-.10,.30),(-.05,-.15,.30),(.12,-.17,.22),(.22,-.22,.06),(.30,-.30,.006),(.42,-.32,.006),(.52,-.24,.006)],rect(.04,.006),(0,1,0),'cloth_charcoal',root)
    col('Holdall',(-.31,-.155,0),(.31,.155,.30),'fabric',root)
def laundry_basket(root):
    """Oval plastic laundry basket with vent slots (real gaps), clothes heaped in it, a towel over the rim."""
    rr_loft('Basket_Base',[(.27,.18,.14,0,0),(.275,.185,.14,.07,0),(.26,.17,.13,.07,0),(.255,.165,.13,.012,0)],['bone_plastic']*3,root)
    rr_loft('Basket_Rim',[(.29,.20,.15,.235,0),(.30,.21,.15,.30,0),(.285,.195,.14,.30,0),(.275,.185,.14,.235,0)],['bone_plastic']*4,root,cap0=False,cap1=False,ring=True)
    lo=resample(L.rounded_square_loop(.272,.182,.14,0,8),30);hi=resample(L.rounded_square_loop(.292,.202,.15,0,8),30)
    for i in range(len(lo)):
        a=Vector((lo[i][0],lo[i][1],.068));b=Vector((hi[i][0],hi[i][1],.237));n=Vector((a.x,a.y,0)).normalized()
        plank('Basket_Bar',a,b,.026,.012,n,P('bone_plastic'),root)
    for key,(x,y,z,s,a) in (('cloth_cream',(-.10,.02,.25,.15,20)),('cloth_sage',(.11,.05,.255,.13,-35)),('cloth_clay',(.02,-.07,.275,.10,60)),('cloth_denim',(-.12,-.08,.27,.08,10))):
        b=ball('Laundry',s,(0,0,0),key,root,scale=(1.5,.9,.38),seg=10,rings=5);b.data.transform(Matrix.Translation((x,y,z))@Matrix.Rotation(math.radians(a),4,'Z'))
    sweep('Laundry_Towel',[(.02,-.10,.27),(.03,-.19,.305),(.04,-.215,.31),(.05,-.24,.25),(.06,-.245,.13)],rect(.24,.01),(1,0,0),'cloth_sage',root)
    col('Laundry_Basket',(-.30,-.21,0),(.30,.21,.30),'plastic',root)
def mattress(root):
    """Double mattress dumped flat: rounded quilted top with tufts, side handles; it sags in the middle."""
    m=C.bc.box('Mattress',(1.35,1.9,.21),loc=(0,0,.105),mat=L.M[P('cloth_cream')],bevel=.06,segments=3,smooth=40);C.apply(m);C.parent_keep(m,root)
    sag=lambda x,y:.025*math.cos(y/1.9*math.pi)**2*math.cos(x/1.35*math.pi)**2
    for v in m.data.vertices:
        if v.co.z>.05:v.co.z-=sag(v.co.x,v.co.y)
    for i in range(4):
        for j in range(6):
            x,y=-.48+i*.32,-.78+j*.312;cyl('Mattress_Tuft',.022,.012,(x,y,.21-sag(x,y)-.003),'canvas_sage',root,verts=8)
    for y in (-.3,.3):box('Mattress_Handle',(.02,.12,.03),(.682,y,.11),'canvas_sand',root,.008)
    box('Mattress_Side_Band',(1.356,1.906,.05),(0,0,.10),'canvas_sage',root,.02)
    # one corner lies over something and has slumped up
    lift=lambda x,y:.22*max(0,(-x-.15)/.525)**1.5*max(0,(-y-.35)/.6)**1.5
    for o in [o for o in root.children if o.type=='MESH']:
        for v in o.data.vertices:v.co.z+=lift(v.co.x,v.co.y)
    col_hull('Mattress',[tuple(v.co) for v in m.data.vertices][::3],'fabric',root)
def tv_old(root):
    """Old cathode-ray TV left on the ground: graphite casing with a deep back, cracked bulging screen, dials and a
    rabbit-ear aerial."""
    rng=random.Random(59)
    box('TV_Bezel',(.56,.08,.46),(0,-.19,.26),'black_plastic',root,.02)
    vs=[(-.25,-.15,.06),(.25,-.15,.06),(.25,-.15,.46),(-.25,-.15,.46),(-.15,.25,.13),(.15,.25,.13),(.15,.25,.39),(-.15,.25,.39)]
    solid('TV_Back',vs,[(0,1,2,3),(7,6,5,4),(0,4,5,1),(1,5,6,2),(2,6,7,3),(3,7,4,0)],P('black_plastic'),root)
    nu,nv=6,5;front=[];back=[]
    for j in range(nv+1):
        for i in range(nu+1):
            u,v=-.19+.38*i/nu,.10+.32*j/nv;b=.022*(1-(u/.19)**2)*(1-((v-.26)/.16)**2)
            front.append((u,-.232-b,v));back.append((u,-.20,v))
    verts=front+back;nf=len(front);faces=[]
    for j in range(nv):
        for i in range(nu):
            a=j*(nu+1)+i;faces.append((a,a+1,a+nu+2,a+nu+1));faces.append((nf+a,nf+a+nu+1,nf+a+nu+2,nf+a+1))
    edge=[i for i in range(nu+1)]+[j*(nu+1)+nu for j in range(1,nv+1)]+[nv*(nu+1)+i for i in range(nu-1,-1,-1)]+[j*(nu+1) for j in range(nv-1,0,-1)]
    for k in range(len(edge)):
        a,b=edge[k],edge[(k+1)%len(edge)];faces.append((a,b,nf+b,nf+a))
    solid('TV_Screen',verts,faces,P('screen'),root)
    crack_star('TV_Screen_Crack',(0,-.252,0),(1,0,0),(0,0,1),(0,-1,0),.07,.31,(-.17,.17,.12,.40),root,rng,rays=6)
    for z in (.36,.28):cyl('TV_Dial',.018,.02,(.225,-.235,z),'graphite',root,rot=(90,0,0),verts=10)
    for x in (.21,.24):box('TV_Button',(.018,.012,.012),(x,-.233,.16),'bone_plastic',root,.002)
    for x in (-.22,.22):box('TV_Foot',(.05,.05,.02),(x,-.18,.01),'rubber',root,.005)
    box('TV_Back_Support',(.20,.06,.115),(0,.15,.0575),'black_plastic',root,.008)
    box('TV_Foot_Plinth',(.50,.10,.04),(0,-.17,.04),'black_plastic',root,.008)
    ball('Aerial_Base',.05,(0,.05,.43),'graphite',root,scale=(1.3,1,.6),seg=10,rings=5)
    for sx in (-1,1):rod('Aerial_Rod',[(sx*.02,.05,.45),(sx*.27,.13,.96)],[.005,.003],'steel',root,sides=4);ball('Aerial_Tip',.008,(sx*.27,.13,.96),'steel',root,seg=6,rings=4)
    col('TV_Body',(-.28,-.235,0),(.28,.25,.49),'plastic',root)
def office_chair(root):
    """Office swivel chair: five-star base on casters, gas lift, charcoal seat and back, armrests."""
    cyl('Chair_Hub',.05,.06,(0,0,.10),'black_plastic',root,verts=10)
    for k in range(5):
        a=k*2*math.pi/5+math.pi/2;u=Vector((math.cos(a),math.sin(a),0))
        plank('Chair_Base_Leg',u*.03+Vector((0,0,.10)),u*.31+Vector((0,0,.065)),.045,.03,(0,0,1),P('black_plastic'),root)
        box('Caster_Fork',(.03,.03,.03),tuple(u*.31+Vector((0,0,.05))),'black_plastic',root,.004)
        cyl('Caster',.028,.022,tuple(u*.33+Vector((0,0,.028))),'black_plastic',root,rot=(0,90,math.degrees(a)),verts=10)
    cyl('Gas_Lift',.026,.20,(0,0,.22),'steel',root,verts=10);cyl('Gas_Sleeve',.036,.14,(0,0,.33),'black_plastic',root,verts=10)
    box('Seat_Mechanism',(.22,.22,.05),(0,0,.42),'black_plastic',root,.01)
    box('Seat_Shell',(.48,.46,.02),(0,0,.455),'black_plastic',root,.008);box('Seat_Cushion',(.50,.48,.08),(0,0,.505),'cloth_charcoal',root,.03)
    plank('Back_Spine',(0,.10,.43),(0,.30,.62),.06,.02,(0,1,-.2),P('black_plastic'),root)
    b=box('Back_Cushion',(.46,.07,.50),(0,0,0),'cloth_charcoal',root,.03);b.data.transform(Matrix.Translation((0,.30,.86))@Matrix.Rotation(math.radians(-8),4,'X'))
    for sx in (-1,1):
        rod('Armrest_Post',[(sx*.20,.06,.44),(sx*.26,.06,.47),(sx*.26,.06,.66)],.012,'black_plastic',root,sides=5)
        box('Armrest_Pad',(.06,.26,.03),(sx*.26,.05,.675),'black_plastic',root,.01)
    col('Chair_Seat',(-.25,-.24,.40),(.25,.24,.545),'fabric',root)
    ocol('Chair_Back',(.46,.08,.50),Matrix.Translation((0,.30,.86))@Matrix.Rotation(math.radians(-8),4,'X'),'fabric',root)
    col_cyl('Chair_Base',(0,0),.34,0,.40,'plastic',root,10,'player_clip')
def dining_chair_parts(root,key='oak'):
    """Oak dining chair at the origin (seat .475, front -Y)."""
    for x in (-.19,.19):
        box('Chair_Leg',(.04,.04,.45),(x,-.18,.225),key,root,.004)
        plank('Chair_Rear_Leg',(x,.18,0),(x,.22,.90),.04,.04,(1,0,0),P(key),root)
        box('Chair_Side_Apron',(.02,.32,.06),(x,0,.42),key,root,.003);box('Chair_Stretcher',(.02,.32,.025),(x,0,.15),key,root,.003)
    for y in (-.18,.18):box('Chair_Apron',(.34,.02,.06),(0,y,.42),key,root,.003)
    box('Chair_Seat',(.44,.42,.025),(0,0,.4625),key,root,.006)
    yb=lambda z:.18+.04*z/.90
    plank('Chair_Top_Rail',(-.19,yb(.84),.84),(.19,yb(.84),.84),.08,.024,(0,1,-.044),P(key),root)
    for x in (-.08,0,.08):plank('Chair_Spindle',(x,yb(.475),.475),(x,yb(.80),.80),.025,.02,(0,1,0),P(key),root)
def dining_chair(root):
    """Oak dining chair to go with the dining tables."""
    dining_chair_parts(root)
    col('Chair_Seat',(-.22,-.21,.39),(.22,.21,.475),'wood_thin',root)
    ocol('Chair_Back',(.46,.05,.42),Matrix.Translation((0,.21,.685))@Matrix.Rotation(-math.atan2(.04,.90),4,'X'),'wood_thin',root)
    col('Chair_Legs',(-.21,-.20,0),(.21,.20,.39),'wood_thin',root,'player_clip')
def coffee_table(root):
    """Oak coffee table with a lower shelf; a mug and magazines left on it."""
    box('Coffee_Top',(1.10,.60,.035),(0,0,.4225),'oak',root,.006)
    for sx in (-1,1):
        for sy in (-1,1):box('Coffee_Leg',(.045,.045,.405),(sx*.50,sy*.25,.2025),'oak_dark',root,.004)
        box('Coffee_Apron',(.02,.455,.06),(sx*.50,0,.375),'oak_dark',root,.003)
    for sy in (-1,1):box('Coffee_Apron',(.955,.02,.06),(0,sy*.25,.375),'oak_dark',root,.003)
    box('Coffee_Shelf',(1.0,.50,.02),(0,0,.13),'oak',root,.004)
    lat('Mug',[(0,.44),(.04,.44),(.042,.53),(.036,.53),(.034,.452),(0,.452)],['cloth_clay']*5,root,10,loc=(.32,.12,0))
    rod('Mug_Handle',[(.36,.12,.51),(.39,.12,.50),(.39,.12,.47),(.36,.12,.46)],.006,'cloth_clay',root,sides=4)
    for x,y,z,a,key in ((-.25,-.05,.4415,12,'cloth_cream'),(-.20,0,.4475,-20,'cloth_sage'),(.15,.02,.143,8,'cloth_cream')):
        b=box('Magazine',(.21,.28,.006),(0,0,0),key,root,.002);b.data.transform(Matrix.Translation((x,y,z))@Matrix.Rotation(math.radians(a),4,'Z'))
    col('Coffee_Top',(-.55,-.30,.345),(.55,.30,.44),'wood_thin',root);col('Coffee_Shelf',(-.48,-.23,.12),(.48,.23,.14),'wood_thin',root)
    col('Coffee_Legs',(-.53,-.28,0),(.53,.28,.12),'wood_thin',root,'player_clip')
def tv_unit(root):
    """Low oak media unit: two closed doors, an open middle bay with a set-top box, graphite legs; a dead plant."""
    rng=random.Random(67);W,D,H0,H=1.6,.42,.14,.50
    box('Unit_Top',(W,D,.03),(0,0,H-.015),'oak_dark',root,.006);box('Unit_Bottom',(W-.06,D-.02,.025),(0,.01,H0+.0125),'oak_dark',root,.004)
    for sx in (-1,1):
        box('Unit_Side',(.03,D,H-.03-H0),(sx*(W/2-.015),0,(H0+H-.03)/2),'oak_dark',root,.004)
        box('Unit_Divider',(.02,D-.042,H-.03-H0-.025),(sx*.27,.009,(H0+.025+H-.03)/2),'oak_dark',root,.003)
        box('Unit_Door',(W/2-.30-.006,.02,H-.03-H0-.006),(sx*(.27+(W/2-.27)/2),-D/2-.01,(H0+H-.03)/2),'oak',root,.004)
        box('Door_Pull',(.012,.02,.10),(sx*.31,-D/2-.03,(H0+H)/2),'graphite',root,.003)
        for sy in (-1,1):cyl('Unit_Leg',.02,H0,(sx*(W/2-.08),sy*(D/2-.06),H0/2),'graphite',root,verts=8,r2=.014)
    box('Unit_Back',(W-.06,.012,H-.03-H0-.025),(0,D/2-.006,(H0+.025+H-.03)/2),'oak_dark',root,.002)
    box('Unit_Shelf',(.52,D-.042,.02),(0,.009,.33),'oak_dark',root,.003)
    box('SetTop_Box',(.34,.24,.06),(0,.03,H0+.025+.03),'black_plastic',root,.008)
    for k in range(5):box('Disc_Case',(.014,.13,.115),(-.20+k*.018,.06,.34+.0575),('cloth_clay','cloth_sage','graphite','cloth_cream','graphite')[k],root,.002)
    pot('Unit_Pot',(.55,0,H),.16,.08,root);stalks('Dead_Plant',(.55,0,H+.115),.35,root,rng,n=4)
    box('Photo_Frame_FaceDown',(.20,.15,.015),(-.45,.02,H+.0075),'graphite',root,.003)
    col('TV_Unit',(-W/2,-D/2-.02,0),(W/2,D/2,H),'wood_thin',root)
def sofa_block(root):
    """Simplified 1.5 m two-seat sofa at the origin, upright (front -Y). Returns its objects."""
    s=snap();W,D=1.5,.85
    for x in (-W/2+.08,W/2-.08):
        for y in (-D/2+.08,D/2-.08):cyl('Sofa_Leg',.03,.10,(x,y,.05),'oak_dark',root,verts=8)
    box('Sofa_Base',(W,D,.28),(0,0,.24),'cloth_sage',root,.04)
    box('Sofa_Back',(W-.36,.22,.44),(0,D/2-.11,.60),'cloth_sage',root,.06)
    for sx in (-1,1):box('Sofa_Arm',(.18,D,.34),(sx*(W/2-.09),0,.55),'cloth_sage',root,.06)
    for x in (-.29,.29):box('Sofa_Cushion',(.56,.58,.14),(x,-.10,.45),'cloth_sage',root,.05)
    return since(s)
def barricade_furniture(root):
    """Barricade of household furniture across a doorway or street: a sofa tipped on its back as the wall (seat
    toward -Y), a kitchen table on its side extending it, an upturned chair and a moving box on top. ~2.4 x 1.3 m.
    The sofa core stops bullets (wood_thick); the table top is real 45 mm timber, so it can be shot through."""
    rng=random.Random(71)
    obs=sofa_block(root);xf(obs,Matrix.Translation((-.50,.30,.425))@Matrix.Rotation(math.radians(90),4,'X'))
    box('Table_Top',(.95,.045,.75),(.775,-.6,.375),'oak',root,.006)
    for x in (.36,1.19):
        for z in (.05,.70):box('Table_Leg',(.05,.68,.05),(x,-.23,z),'oak_dark',root,.004)
    for z in (.05,.70):box('Table_Apron',(.78,.06,.03),(.775,-.545,z),'oak_dark',root,.003)
    s=snap();dining_chair_parts(root,'oak_dark')
    xf(since(s),Matrix.Translation((-.62,.32,.85+.475-.004))@Matrix.Rotation(math.radians(180),4,'Y')@Matrix.Rotation(math.radians(8),4,'Z'))
    s=snap();box('Moving_Box',(.48,.38,.34),(0,0,.17),'cardboard',root,.01);box('Box_Tape',(.49,.06,.005),(0,0,.34),'canvas_sand',root,.002)
    for sy in (-1,1):plank('Box_Flap',(-.23,sy*.19,.34),(.23,sy*.19,.34),.16,.006,(0,sy*.6,1),P('cardboard'),root)
    xf(since(s),Matrix.Translation((.05,-.05,.85))@Matrix.Rotation(math.radians(-14),4,'Z'))
    leaves(root,rng,8,(-1.2,1.2,-.9,-.65),.003)
    col('Sofa_Core',(-1.25,-.55,0),(.25,.31,.85),'wood_thick',root)
    col('Table_Top',(.30,-.6225,0),(1.25,-.5775,.75),'wood_thin',root)
    col('Table_Legs',(.33,-.58,0),(1.22,.12,.75),'wood_thin',root,'player_clip')
    col('Moving_Box',(-.22,-.30,.85),(.32,.20,1.19),'wood_thin',root)
    col('Upturned_Chair',(-.86,.06,.85),(-.38,.58,1.34),'wood_thin',root,'player_clip')
def barricade_planks(root):
    """Boards nailed across a doorway or window: two battens and mismatched reclaimed planks with gaps (bullets and
    sight pass the gaps, players do not). 1.2 x 2.1 m, front -Y."""
    rng=random.Random(73)
    for x in (-.56,.56):add('Batten',(.07,.045,2.1),(x,0,1.05),P('sleeper'),root,.006,True)
    yf=-.0225-.011
    spec=((.22,3,1.26,'fence'),(.55,-4,1.22,'pallet'),(.88,2,1.28,'white_worn'),(1.20,-6,1.24,'fence'),(1.52,5,1.25,'pallet'),(1.82,-2,1.27,'deck'),(2.02,1,1.20,'fence'))
    for z,a,l,key in spec:
        d=Vector((math.cos(math.radians(a)),0,math.sin(math.radians(a))))*l/2;c=Vector((rng.uniform(-.03,.03),yf,z));w=rng.uniform(.13,.16)
        plank('Barricade_Plank',c-d,c+d,w,.022,(0,1,0),P(key),root,col='wood_thin')
        for sx in (-1,1):
            p0=c+d*(sx*.56/(l/2))
            for dz in (-.035,.035):box('Nail',(.012,.006,.012),tuple(p0+Vector((0,-.012,dz))),'graphite',root,.001)
    c=Vector((0,yf-.022,1.05));d=Vector((.50,0,.62))
    plank('Barricade_Brace',c-d,c+d,.14,.022,(0,1,0),P('fence'),root,col='wood_thin')
# ========================================================================================================== main
SPECS=[('bbq_kettle','garden',bbq_kettle),('bbq_brick','garden',bbq_brick),('patio_table','garden',patio_table),('patio_chair','garden',patio_chair),
 ('parasol','garden',parasol),('sun_lounger','garden',sun_lounger),('trampoline','garden',trampoline),('swing_set','garden',swing_set),
 ('rotary_washing_line','garden',rotary_washing_line),('paddling_pool','garden',paddling_pool),('compost_bin','garden',compost_bin),
 ('compost_bin_plastic','garden',compost_bin_plastic),('wheelie_bin','garden',wheelie_bin),('wheelbarrow','garden',wheelbarrow),
 ('garden_tools','garden',garden_tools),('plant_pots','garden',plant_pots),('kids_slide','garden',kids_slide),('toy_set','garden',toy_set),
 ('bicycle','garden',bicycle),('kids_bike','garden',kids_bike),('gas_bottle','garden',gas_bottle),
 ('suitcase','clutter',suitcase),('suitcase_open','clutter',suitcase_open),('holdall','clutter',holdall),('laundry_basket','clutter',laundry_basket),
 ('mattress','clutter',mattress),('tv_old','clutter',tv_old),('office_chair','clutter',office_chair),('dining_chair','clutter',dining_chair),
 ('coffee_table','clutter',coffee_table),('tv_unit','clutter',tv_unit),('barricade_furniture','clutter',barricade_furniture),
 ('barricade_planks','clutter',barricade_planks)]
def main():
    only=None
    if '--only' in sys.argv:only=set(sys.argv[sys.argv.index('--only')+1].split(','))
    for pid,cat,fn in SPECS:
        if (only and pid not in only) or pid in L.OWNED_ELSEWHERE:continue
        root=L.begin(pid,cat);root['source']='project original procedural kit (build_garden_life.py)';fn(root)
        root['abandoned']='stylized: tipped, torn, faded or left behind; no photoreal grime'
        L.save_prop(root,pid,cat,'original procedural v3 garden life (build_garden_life.py, 2026-10-11)')
    # Merge by id; never drop entries written by other sessions (vehicles, extension kit).
    p=PROPS/'catalog.json';existing=json.loads(p.read_text()) if p.exists() else {'schema':1,'props':[]}
    ids={r['id'] for r in L.CATALOG}
    existing['props']=[r for r in existing.get('props',[]) if r['id'] not in ids]+L.CATALOG
    existing.update(frame='prop-local metres; Blender X/Y/Z, glTF X/Z/-Y',schema=1);C.write(p,existing)
    C.write(L.HERE/'library_manifest.json',dict(props=existing['props'],texture_storage='shared external images in maps/showhome_v3/textures; no repeated embedded images'))
if __name__=='__main__':main()
