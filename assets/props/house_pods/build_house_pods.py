"""Blender -b --factory-startup -P build_house_pods.py -- uplink|descent [--views].
Work in the kit's design frame (+X forward). Deliver assets facing Blender -Y.
"""
from pathlib import Path
from math import pi, tau, sin, cos
import sys, random
import bpy, numpy as np
from mathutils import Vector as V, Matrix

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path.insert(0, str(ROOT / 'tools'))
import blender_common as bc

GAME = ROOT / 'game/assets/models/house'
GAME.mkdir(exist_ok=True, parents=True)
name = sys.argv[sys.argv.index('--')+1]
sc = bc.reset_scene()
sc.render.image_settings.file_format = 'PNG'
bpy.context.preferences.filepaths.save_version = 0

def mat(tag, rgb, rough=.44, steel=0, **kw):
    return bc.material("M_House_"+tag, rgb, rough, steel, **kw)

ivory = mat("Porcelain", (.84,.744,.62), .36)
ash = mat("Seal", (.019,.016,.018), .74)
steel = mat("Steel", (.19,.17,.16), .31,.78)
frame = mat("Frame", (.057,.061,.071), .38,.60)
bronze = mat("WornBrass", (.43,.235,.093), .36,.65)
clamp = mat("Safety", (.92,.225,.028), .37,.24)
seat = mat("Cushion", (.133,.113,.104), .76)
mint = mat("GlassLight", (.32,1,.77), .2, emission=(.22,1,.66), emission_strength=3)
glass = mat("Helix", (.068,.65,.49), .083, alpha=.41, emission=(.025,.59,.46), emission_strength=.8)
ceramic = mat("Reentry", (1,1,1), .49)

def weather():
    # A continuous UV sheet: carbon at the bottom, striations along the
    # direction of travel and isolated pits above the impact line.
    n=1024
    rng=np.random.default_rng(413)
    v,u=np.mgrid[:n,:n]/n
    def noise(h,w):
        data=rng.random((h+1,w+1))
        data[:,-1]=data[:,0]
        x=(u*w).astype(int); y=(v*h).astype(int)
        s=u*w-x; t=v*h-y
        return (1-t)*((1-s)*data[y,x]+s*data[y,x+1])+t*((1-s)*data[y+1,x]+s*data[y+1,x+1])
    grain=noise(420,820)
    streak=noise(18,230)
    blot=noise(24,60)*.52+noise(86,190)*.30+grain*.18
    edge=v-.19-.14*(noise(4,17)-.5)-.23*(streak-.5)-.31*(blot-.5)
    char=np.clip(.5-edge*11,0,1)
    pits=np.clip((blot-.77)*28,0,1)
    tint=(.95+grain*.046+blot*.075-np.exp(-np.abs(edge)*10)*.22)
    color=tint[:,:,None]*[.946,.912,.852]
    for mask,c in [(char,[.207,.168,.157]),(pits,[.43,.30,.21])]:
        color+=mask[:,:,None]*(c-color)
    nt=ceramic.node_tree
    def tex(slot,arr,linear=False):
        im=bpy.data.images.new("House_"+slot,n,n,alpha=False)
        if linear: im.colorspace_settings.name='Non-Color'
        im.pixels.foreach_set(np.dstack((arr,np.ones_like(u))).astype('f').ravel())
        im.pack()
        node=nt.nodes.new("ShaderNodeTexImage")
        node.image=im
        return node.outputs[0]
    bs=bc._principled(ceramic)
    nt.links.new(tex('ablation',color),bs.inputs['Base Color'])
    height=.012*grain-.27*pits-.028*char
    dy,dx=np.gradient(height)
    normals=np.dstack((-dx,-dy,np.ones_like(u)))
    normals/=np.linalg.norm(normals,axis=2,keepdims=True)
    bump=nt.nodes.new('ShaderNodeNormalMap')
    nt.links.new(tex('chips',normals*.5+.5,True),bump.inputs['Color'])
    nt.links.new(bump.outputs[0],bs.inputs['Normal'])
    sep=nt.nodes.new('ShaderNodeSeparateColor')
    nt.links.new(tex('orm',np.dstack((1-pits*.22,.31+.45*char+.14*grain,pits*.55)),True),sep.inputs[0])
    nt.links.new(sep.outputs[1],bs.inputs['Roughness'])
    nt.links.new(sep.outputs[2],bs.inputs['Metallic'])
if name=='descent' and '--pack' not in sys.argv: weather()

def box(p,d,m,r=.012):
    return bc.box(m.name[8:],d,p,mat=m,bevel=r,segments=2)
def align(obj,vec):
    obj.rotation_euler=V(vec).to_track_quat('Z','Y').to_euler()
    return obj
def rod(a,b,r,m,n=12,fillet=0):
    a=V(a); b=V(b)
    return align(bc.cylinder(m.name[8:],r,(b-a).length,(a+b)/2,verts=n,mat=m,bevel=fillet),b-a)
def bar(a,b,d,m,bevel=.012):
    a=V(a); b=V(b)
    return align(box((a+b)/2,(*d,(b-a).length),m,bevel),b-a)
def path(pts,r,m):
    cu=bpy.data.curves.new('Pipe','CURVE')
    cu.dimensions='3D'; cu.resolution_u=1 if len(pts)>12 else 3; cu.bevel_depth=r; cu.bevel_resolution=0 if r<.02 else 1
    spline=cu.splines.new('BEZIER')
    spline.bezier_points.add(len(pts)-1)
    for p,co in zip(spline.bezier_points,pts):
        p.co=co; p.handle_left_type=p.handle_right_type='AUTO'
    ob=bpy.data.objects.new('Pipe',cu)
    bpy.context.collection.objects.link(ob)
    cu.materials.append(m)
    return ob

def panel(tag,rows,m,closed=False,uv=None,thick=0):
    w=len(rows[0]); h=len(rows)
    fs=[]; uvs=[]
    for i in range(h-1):
        for j in range(w if closed else w-1):
            ids=[(i,j),(i,j+1),(i+1,j+1),(i+1,j)]
            fs.append([a*w+b%w for a,b in ids])
            uvs.extend([uv(a,b) if uv else (b/(w if closed else w-1),a/(h-1)) for a,b in ids])
    me=bpy.data.meshes.new(tag)
    me.from_pydata([pt for row in rows for pt in row],[],fs)
    me.update()
    ob=bpy.data.objects.new(tag,me)
    bpy.context.collection.objects.link(ob)
    me.materials.append(m)
    layer=me.uv_layers.new()
    for loop,t in zip(layer.data,uvs): loop.uv=t
    for p in me.polygons: p.use_smooth=True
    if thick:
        mod=ob.modifiers.new('Inner return','SOLIDIFY')
        mod.thickness=thick
        if thick>.01: bc.add_bevel(ob,min(.009,thick/3),1)
    return ob

def smooth(rows,steps=3):
    v=np.array(rows)
    out=[]
    for i in range(len(rows)-1):
        a,b,c,d=v[[max(0,i-1),i,i+1,min(i+2,len(rows)-1)]]
        for j in range(steps):
            t=j/steps
            out.append(b+.5*t*(c-a+t*(2*a-5*b+4*c-d+t*(3*(b-c)+d-a))))
    return out+[v[-1]]

def merge(tag,objects,tf=Matrix.Identity(4)):
    bpy.ops.object.select_all(action='DESELECT')
    for o in objects: o.select_set(True)
    bpy.context.view_layer.objects.active=objects[0]
    bpy.ops.object.convert(target='MESH')
    bpy.ops.object.join()
    ob=bpy.context.object
    ob.data.transform(tf @ ob.matrix_world)
    ob.matrix_world=Matrix.Identity(4)
    ob.name=ob.data.name=tag
    print(tag,len(ob.data.loop_triangles),'triangles')
    return ob

# Lisle plate coordinates are in pixels on the original 1672 by 941 drawing.
# Shell sections follow the tilted long axis of the drawing.
# The same stations unwrap the front, so the stencils wrap with the plating.
SCALE = 1/238
def P(x,y,d=0):
    axis=333+.635*y
    return V(((axis+.907*(x-axis)-818)*SCALE,-d*.84*SCALE,(801-y)*SCALE))

def lisle_finish():
    """Unlit base colour, brushed metal exposure, glaze, heat and tangent relief.
    Coordinates below are in the same design grid as the loft stations.
    """
    painted=mat('LisleCeramic',(1,1,1),.29,.05,coat=.26)
    rng=np.random.default_rng(647)
    w,h=1536,1728
    v,u=np.mgrid[:h,:w].astype('f')
    u/=w; v/=h
    x=u*768+224
    y=(1-v)*864
    def noise(a,b,coord=u):
        grid=rng.random((a+1,b+1),dtype=np.float32)
        yy=v*a; xx=coord*b
        i,j=yy.astype('i'),xx.astype('i')
        t=yy-i.astype('f'); s=xx-j.astype('f')
        return (1-t)*((1-s)*grid[i,j]+s*grid[i,j+1])+t*((1-s)*grid[i+1,j]+s*grid[i+1,j+1])
    grain=noise(986,912)
    salt=.49*noise(81,78)+.28*noise(318,284)+.23*grain
    wash=noise(17,21)
    # Scribe lines interrupted by chips in the edges of the glaze.
    # Plate breaks follow the shell, leaving a continuous field for the serial.
    edges=np.minimum.reduce([
        abs(x-(404-.238*y+.001067*y*y)) + (y<126)*80,
        abs(y-(.80*x+10)) + ((x>469)|(x<370))*80,
        abs(y-(.265*x+263)) + ((x>531)|(x<453))*80,
        abs(x-(615+.412*y-.00021*y*y)) + ((y<352)|(y>423))*80,
        abs(x-(446+.548*y)) + (y<513)*80,
        abs(y-(.288*x+161))+(x>512)*80,
        abs(y-(.52*x+31))+(x<689)*80,
        abs(y-(.308*x+326))+(x<746)*80,
        abs(y-(.93*x-251))+(x>456)*80,
    ]).astype('f')
    joint=np.clip((.56+grain*.58-edges)*1.47,0,1)
    wear=np.clip((salt+.21*wash-.668)*9-edges*.19,0,1)
    # A thin band of eroded glaze follows the high side of the impact.
    scour=np.exp(-((y-.80*x-10)/21)**2-((x-427)/55)**2)
    pits=np.clip((salt+.08*wash+.096*scour-.811)*18,0,1)
    wear=np.maximum(wear,np.clip((salt+.17*wash+.19*scour-.713)*10-edges*.098,0,1))
    chip=np.maximum(wear,pits)
    # Heat runs up the long axis, breaking up into increasingly fine spray.
    across=np.clip((x-.72*y+244)/768,.001,.999)
    streak=.60*noise(11,330,across)+.40*noise(37,750,across)
    line=y-745-(x-.72*y-282)*.65+145*(streak-.5)+128*(salt-.5)
    char=np.clip(.53+line/33,0,1)
    amber=np.clip(.39+(line+30)/62,0,1)
    tint=.88+.076*grain+.08*wash+.04*salt
    color=tint[:,:,None]*np.array([.957,.924,.879],dtype='f')
    def mix(mask,c): color[:]+=mask[:,:,None]*(np.array(c,dtype='f')-color)
    mix(.38*amber,[.59,.316,.16])
    mix(joint*.78,[.345,.256,.208])
    mix(chip,[.65,.397,.222])
    mix(np.minimum(joint,chip),[.337,.25,.19])
    mix(char,[.163,.144,.157])
    # Original cut stencil, aligned to the sloping inspection plate.
    letters={'L':[16,16,16,16,16,16,31],'I':[14,4,4,4,4,4,14],
             'S':[15,16,16,14,1,1,30],'E':[31,16,16,30,16,16,31],
             '0':[14,17,17,17,17,17,14],'4':[2,6,10,18,31,2,2]}
    px=x-711-.103*(y-464)
    py=y-466-.197*(x-711)
    ix=(px/2.21).astype('i')
    iy=(py/3.62).astype('i')
    text=np.zeros((7,49),dtype='?')
    for k,l in enumerate('LISLE 04'):
        for row,bits in enumerate(letters.get(l,[])):
            for col in range(5): text[row,6*k+col]=bool(bits & (16>>col))
    stamp=(px>=0)&(py>=0)&(ix<48)&(iy<7)&text[iy.clip(0,6),ix.clip(0,48)]
    stamp=stamp|np.roll(stamp,2,axis=1)
    stamp&=(salt>.165)&(abs(py-11.21)>.35)
    unstamped=color.copy()
    mix(stamp,[.071,.063,.078])
    stripes=px-.52*(py-30)
    mix((py>30)&(py<48)&(stripes>61)&(stripes<108)&((stripes-61)%17<11)&(salt>.22),[.92,.427,.126])
    height=-.191*joint-.24*chip-.071*char+.026*grain+.034*salt
    dy,dx=np.gradient(height)
    norms=np.dstack((-dx,-dy,np.ones_like(u)))
    norms/=np.linalg.norm(norms,axis=2,keepdims=True)
    metal=np.clip(.049+.64*chip+.08*joint,0,1)*(1-char)
    rough=np.clip(.184+.111*salt+.072*wash+.232*chip+.51*char+.31*joint+.43*stamp,.15,.96)
    # A spare rectangle above the nose holds a clean copy of the inspection
    # plate. Rear faces sample it without warping the seams around the serial.
    def patch(x,y):
        return np.s_[h-2*(y+208)+1:h-2*y+1, 2*(x-224):2*(x-224+260)]
    src,dst=patch(644,392),patch(722,8)
    color[dst]=unstamped[src]
    for layer in (metal,joint,norms): layer[dst]=layer[src]
    rough[dst]=rough[src]-.43*stamp[src]
    nt=painted.node_tree
    def tex(slot,arr,linear=True):
        im=bpy.data.images.new("Lisle_"+slot,w,h,alpha=False)
        if linear: im.colorspace_settings.name='Non-Color'
        im.pixels.foreach_set(np.dstack((arr,np.ones_like(u))).astype('f').ravel())
        im.pack()
        node=nt.nodes.new("ShaderNodeTexImage")
        node.image=im
        return node.outputs[0]
    bs=bc._principled(painted)
    nt.links.new(tex('porcelain',color,False),bs.inputs['Base Color'])
    normal=nt.nodes.new('ShaderNodeNormalMap')
    nt.links.new(tex('engraving',norms*.5+.5),normal.inputs['Color'])
    nt.links.new(normal.outputs[0],bs.inputs['Normal'])
    sep=nt.nodes.new('ShaderNodeSeparateColor')
    nt.links.new(tex('finish',np.dstack((1-joint*.26,rough,metal))),sep.inputs[0])
    nt.links.new(sep.outputs[1],bs.inputs['Roughness'])
    nt.links.new(sep.outputs[2],bs.inputs['Metallic'])
    return painted

def check_spindle_fit(shell,optics,hardware):
    """Check the evaluated geometry, including the cable curves and bevels."""
    from mathutils.bvhtree import BVHTree
    deps=bpy.context.evaluated_depsgraph_get()
    def tree(obj,materials=None):
        src=obj.evaluated_get(deps)
        mesh=src.to_mesh()
        try:
            return BVHTree.FromPolygons(
                [src.matrix_world @ v.co for v in mesh.vertices],
                [p.vertices[:] for p in mesh.polygons
                 if materials is None or p.material_index in materials])
        finally:
            src.to_mesh_clear()
    # The recessed seats bed into the liner, but must never break the glaze.
    glaze=tree(shell,{0,2,3})
    lining=tree(shell,{1})
    for part in optics:
        geo=tree(part)
        assert not geo.overlap(glaze), f'{part.name} crosses the porcelain'
        if not part.name.startswith('Return seat'):
            assert not geo.overlap(lining), f'{part.name} crosses the liner'
    for part in hardware:
        geo=tree(part)
        assert not geo.overlap(lining), f'{part.name} protrudes through the liner'
        if part.name.startswith('Shock mount'):
            assert geo.overlap(glaze), f'{part.name} is floating'
    print('Spindle fit checked',len(optics),'optical parts and',len(hardware),'external parts')

def spindle():
    painted=lisle_finish()
    inner=mat('ReturnLining',(.243,.309,.268),.42,.34,
              emission=(.021,.067,.048),emission_strength=.29)
    # Loft a single bent shell around the flight axis. Rows specify length,
    # centre, half width, depth and two signed opening angles on each face.
    # A shared edge closes the hood, heel and the back below the small vent.
    # The long front slit winds over the shoulder and runs into the vent.
    stations=[
        (-425,-84, .5, .5,  0, 0,  0, 0),
        (-391,-68,  8,  8,  4, 4,  0, 0),
        (-342,-45, 22, 24, 14,14,  0, 0),
        (-301,-34, 40, 44, 28,28,  0, 0),
        (-254,-30, 58, 65, 41,41,  0, 0),
        (-223,-29, 71, 74, 20,53,  0, 0),
        (-177,-28, 87, 87,  1,62,  6, 6),
        (-140,-27, 98, 97,-11,69, 24,24),
        (-104,-29,108,103,-19,76, 25,46),
        ( -71,-30,113,108,-24,84, 29,72),
        ( -46,-34,114,111,-26,90, 34,90),
        (  -1,-30,124,116,-26,90, 37,90),
        (  29,-24,131,119,-26,78, 35,68),
        (  71,-13,141,121,-24,58, 25,43),
        ( 114, -4,147,120,-21,41, 16,27),
        ( 153,  3,149,119,-15,25,  8, 8),
        ( 188,  6,149,115, -9,10,  0, 0),
        ( 213,  7,148,113, -3,-3,  0, 0),
        ( 255,  8,144,111,  0, 0,  0, 0),
        ( 318, 12,133,104,  0, 0,  0, 0),
        ( 397, 16,118, 94,  0, 0,  0, 0),
        ( 488, 22, 94, 76,  0, 0,  0, 0),
        ( 571, 26, 69, 58,  0, 0,  0, 0),
        ( 626, 33, 47, 39,  0, 0,  0, 0),
        ( 665, 37,  2,  2,  0, 0,  0, 0)]
    rows=smooth(stations,3)
    # A crescent of daylight between the curved spine and the inner leaf.
    vent=smooth([(-140,16,16),(-104,31,11),(-65,36,8),(-1,38,7),
                 (55,35,12),(114,28,13),(153,19,15),(188,12,12)],4)
    vt,outer,leaf=zip(*vent)
    import bmesh
    bm=bmesh.new()
    uv=bm.loops.layers.uv.new('UVMap')
    # Wrap the lettering onto just the outward face. Leave the soot and
    # engraved joint lines aligned all the way around the casting.
    prev={}
    verts={}
    coords={}
    def point(i,a,inside):
        key=(i,round(a%360,5),inside)
        if key in verts: return verts[key]
        t,c,w,d=rows[i][:4]
        # Both peeled edges thin to a knife edge, the spine stays full depth.
        tip=min(1.,min(abs(t+46),abs(t+1))/67)
        tip=1-(1.-tip)**2*max(0,sin(a*pi/180))**5
        r=1-min(.15,(.64+10.3*tip)/d) if inside else 1
        q=c+w*r*sin(a*pi/180)
        z=d*r*cos(a*pi/180)
        x,y=566+.538*t+.843*q,330+.843*t-.538*q
        v=bm.verts.new(P(x,y,z))
        verts[key]=v
        # Blend arc length into the projection to keep texels at the narrow
        # edges. Split every ring exactly on the two tangent lines below.
        arc=1-abs((a+90)%360-180)/90
        arc_weight=.42 if z>=0 else .58
        q=c+w*((1-arc_weight)*sin(a*pi/180)+arc_weight*arc)
        coords[v]=566+.538*t+.843*q,330+.843*t-.538*q,z
        return v
    def face(vs,m):
        f=bm.faces.new(list(dict.fromkeys(vs)))
        f.material_index=m
        f.smooth=True
        clean=False
        if m==0 and sum(coords[v][2] for v in vs)<0:
            xs,ys,_=zip(*(coords[v] for v in vs))
            clean=min(xs)<861 and max(xs)>708 and min(ys)<543 and max(ys)>452
            if clean:
                assert min(xs)>644 and max(xs)<904 and min(ys)>392 and max(ys)<600
        for loop in f.loops:
            x,y,z=coords[loop.vert]
            if clean: x,y=x+78,y-384
            loop[uv].uv=((x-224)/768,1-min(863,y)/864)
    for i,(t,c,w,d,fl,fr,bl,br) in enumerate(rows):
        if t<=-254 or t>=213: fl=fr
        if t<=-140 or t>=153: bl=br
        if -46<=t<=-1: fr=br=90.
        edge=180+np.interp(t,vt,outer)
        fold=180+np.interp(t,vt,leaf)
        arcs=((edge,270,7),(270,360+fl,9),(fr,90,9),(90,180-br,9),(180-bl,fold,6))
        for side,(a,b,n) in enumerate(arcs):
            for inside in (0,1):
                line=[point(i,a+(b-a)*j/n,inside) for j in range(n+1)]
                key=(side,inside)
                if i and not (side in (2,3) and -46<t<=-1):
                    for j in range(n):
                        quad=(prev[key][j],prev[key][j+1],line[j+1],line[j])
                        face(quad if inside else quad[::-1],inside)
                prev[key]=line
    # Bridge each open edge with a ceramic reveal, tapering to both tips.
    off={v:verts[i,a,1] for (i,a,k),v in verts.items() if not k}
    rim={}
    def lip(v):
        # A fine unglazed band along the inside of the milled rim.
        if v not in rim:
            u=off[v]
            p=bm.verts.new(v.co.lerp(u.co,.83))
            coords[p]=coords[u]
            rim[v]=p
        return rim[v]
    for e in [e for e in bm.edges if e.is_boundary and e.verts[0] in off]:
        a,b=e.link_loops[0].vert,e.link_loops[0].link_loop_next.vert
        face([b,a,lip(a),lip(b)],2)
        face([lip(b),lip(a),off[a],off[b]],3)
        e.smooth=False
        bm.edges.get((off[a],off[b])).smooth=False
    assert all(e.is_contiguous for e in bm.edges), 'Unsealed spindle shell'
    me=bpy.data.meshes.new('Porcelain cocoon')
    for m in (painted,inner,ivory,bronze): me.materials.append(m)
    bm.to_mesh(me)
    bm.free()
    ob=bpy.data.objects.new('Cocoon',me)
    bpy.context.collection.objects.link(ob)
    print('Sealed cocoon',len(me.loop_triangles),'triangles')
    # Unequal ribbon widths, an optical edge and individual facet splits.
    # The two ribbons meet at the sockets inside the cocoon.
    halo=mat('RimeFeather',(.18,.882,.671),.095,.20,alpha=.27,
             emission=(.02,.52,.36),emission_strength=.48)
    glint=mat('RimeGlint',(.65,1,.928),.14,.12,emission=(.19,1,.74),emission_strength=2.27)
    for sign in (-1,1):
        def coil(t,k):
            x=481+177*t+9*sin(pi*t)
            y=168+348*t
            env=sin(.5*pi*min(1.,t*5.15,(1-t)*5.82))
            # Modulate the pitch and narrow the glass at the attachment points.
            width=(.52+.49*sin(t*3.1))*(.96 if sign>0 else .87)*env
            phase=2.36*pi*(t-.260)-k*.196*width+.097*sin(t*4*pi)
            rad=(42+21*sin(t*pi)+3*sin(10*t))*env
            sweep=sign*rad*sin(phase)
            return P(x+sweep*.98,y-sweep*.415+k*12*width,6+sign*rad*cos(phase))
        grid=[[coil(i/96,k) for k in (-1,-.38,.26,1)] for i in range(97)]
        ribbon=panel('Rime',grid,glass,thick=.0012)
        ribbon.data.materials.append(halo)
        for f in ribbon.data.polygons:
            f.material_index=int(f.index%3==1 or (f.index//3+sign)%17==0)
            f.use_smooth=False
        for k in [-1,1]:
            path([coil(i/72,k) for i in range(73)],.0026,glint)
        rng=random.Random(44+sign)
        for i in range(1,19):
            t=(i+rng.uniform(-.29,.29))/19
            left=coil(t-.019,-1)
            right=coil(t+.018,1)
            mid=coil(t+rng.uniform(-.022,.023),rng.uniform(-.64,.64))
            rod(left,mid,.00135,glint,4)
            rod(mid,right,.00125,glint,4)
            if i%3: rod(mid,coil(t+.046,(-1)**i),.0011,mint,4)
            if i>1 and i%4!=0: rod(last,mid,.0011,glint,4)
            last=mid
    # Suspended cut crystal. The front facet is transparent to the inner core.
    facet=mat('LightWell',(.97,1,.87),.10,.09,emission=(.58,1,.87),emission_strength=1.68)
    gold=mat('Seed',(.98,.658,.218),.22,.42,emission=(.84,.566,.22),emission_strength=1.3)
    for i in range(6):
        def point(k): return P(575+18*cos(k*tau/6),329,16+18*sin(k*tau/6))
        for y in [286,376]:
            panel('Quartz',[[point(i),point(i+1)],[P(575,y,16),P(575.01,y,16)]],
                  [facet,glass,mint,glass,facet,halo][i if y==286 else 5-i],thick=.001)
            rod(point(i),P(575,y,16),.0025,glint,5)
        rod(point(i),point(i+1),.0018,glint,4)
    for y in [313,346]:
        for dx in [-9,9]: rod(P(575,y,26),P(575+dx,329,26),.004,gold,6)
    # Recessed pole pieces with an elliptical return fitted to the inside
    # of each end of the bore. The top axis bends away from the peeled tip.
    for sign,x,y,width in [(-1,481,168,.8),(1,658,516,1.42)]:
        def pole(t): return P(x+sign*.538*t,y+sign*.843*t,6)
        for t0,t1,r,m in [(-6,4,.059,steel),(-2,2,.061,mint),(4,9,.069,bronze),
                          (9,18,.079,frame)]:
            rod(pole(t0),pole(t1),r*width,m,20,.002)
        def ellipse(t,q,w,d,depth=0):
            return [P(566+.538*t+.843*a,330+.843*t-.538*a,depth+d*cos(k*tau/36))
                    for k in range(36) for a in [q+w*sin(k*tau/36)]]
        if sign<0:
            bowl=[(-197,16,14,14,6),(-207,7,23,26,5),(-223,-20,31,34,3),
                  (-248,-28,43,47),(-262,-30,50,56)]
        else:
            bowl=[(217,-19,26,26,6),(225,-16,42,37,5),(232,-7,77,65,3),
                  (235,8,139,107)]
            bowl.reverse()
        panel('Return seat',[ellipse(*r) for r in bowl],inner,True)
    optics=[obj for obj in sc.objects if obj!=ob]
    # Independent shock linkage, keeper plate, bolts and umbilicals on both flanks.
    for sign in [1,-1]:
        def q(x,y,d): return P(x,y,sign*d)
        def strap(a,b,w,h,m):
            return bar(q(*a),q(*b),(w*SCALE,h*SCALE),m,.006)
        strap((430,409,38),(443,409,43),18,18,frame).name='Shock mount'
        strap((661,706,73),(691,679,60),22,18,frame).name='Shock mount'
        strap((431,409,39),(463,511,47),19,15,steel)
        strap((459,507,49),(569,575,93),23,18,frame)
        strap((429,406,40),(441,450,42),18,20,clamp)
        strap((507,494,71),(487,526,51),27,21,frame)
        strap((570,577,101),(623,669,90),22,20,steel)
        strap((622,662,88),(676,724,76),22,19,frame)
        strap((576,645,81),(611,694,64),12,16,steel)
        strap((604,692,63),(664,710,64),12,16,frame)
        strap((619,550,112),(605,501,110),16,10,frame)
        for x,y,d,r in [(431,415,48,7),(465,510,60,19),(661,707,88,21)]:
            for depth,rr,m in [(d,r,frame),(d+3,r*.72,steel),(d+4,r*.47,bronze),(d+5,r*.31,clamp)]:
                rod(q(x,y,depth-14),q(x,y,depth),rr*SCALE,m,12,.003)
        # Recessed plate follows the skewed outline in the concept.
        def cover(corners,d0,d1,m):
            verts=[q(x,y,d) for d in (d0,d1) for x,y in corners]
            n=len(corners)
            faces=[(j,(j+1)%n,(j+1)%n+n,j+n) for j in range(n)]
            faces+=[tuple(reversed(range(n))),tuple(range(n,n*2))]
            me=bpy.data.meshes.new('Casting')
            me.from_pydata(verts,[],faces)
            me.materials.append(m)
            import bmesh
            bm=bmesh.new()
            bm.from_mesh(me)
            bmesh.ops.recalc_face_normals(bm,faces=list(bm.faces))
            bm.to_mesh(me)
            bm.free()
            ob=bpy.data.objects.new('Keeper',me)
            bpy.context.collection.objects.link(ob)
            bc.add_bevel(ob,.006,1)
        cover([(550,555),(689,522),(731,580),(588,621)],104,113,frame)
        cover([(568,550),(686,526),(718,577),(590,606)],110,124,clamp)
        cover([(522,583),(569,518),(590,521),(561,562),(600,621),(575,665),(556,647),(569,621)],95,116,clamp)
        for x in [603,634,665]:
            y=590-(x-600)*.219
            cover([(x,y),(x+14,y-3),(x+31,y-32),(x+17,y-29)],124,125,ivory)
        cover([(547,567),(573,563),(602,603),(580,614)],114,129,steel)
        cover([(765,544),(802,551),(796,583),(759,573)],98,115,frame)
        for x,y,d in [(597,556,124),(673,541,124),(689,573,124),(612,591,124),
                      (559,577,129),(583,603,129),(773,554,115),(791,562,115)]:
            rod(q(x,y,d-1),q(x,y,d+2),.013,steel,8)
        for k,m in [(0,ash),(1,bronze),(2,frame)]:
            path([q(679+k*9,587,109),q(710+k*7,610-9*k,115),q(754,618-k*9,114),
                  q(774+k*3,596-k*6,117),q(783+k*4,562,111)],.018 if k!=1 else .009,m)
        path([q(650,539,110),q(630,506,117),q(591,475,115),q(563,456,104)],.018,ash)
        rod(q(563,456,100),q(563,456,111),.031,steel,12,.003)
    check_spindle_fit(ob,optics,[o for o in sc.objects if o not in optics and o!=ob])
    sys.path.insert(0, str(HERE))
    import fracture
    fracture.build()
    return [merge('Spindle',list(sc.objects))]

def occlusion(ob):
    # Local, short range contact occlusion. Bake separately to keep the hinge
    # free of shadows from its closed pose. Cycles uses its own ray tracing.
    from mathutils.bvhtree import BVHTree
    from math import sqrt
    me=ob.data
    tree=BVHTree.FromPolygons([v.co for v in me.vertices],[p.vertices[:] for p in me.polygons])
    attr=me.color_attributes.new(name='AO',type='BYTE_COLOR',domain='POINT')
    me.color_attributes.active_color=attr
    cement=me.attributes.get('Cement')
    if name=='uplink':
        assert cement and any(c.value>0 for c in cement.data)
    rays=[]
    for i in range(24):
        r=sqrt((i+.5)/24)
        rays.append(V((r*cos(2.4*i),r*sin(2.4*i),sqrt(1-r*r))))
    for v in me.vertices:
        n=v.normal
        origin=v.co+n*.005
        basis=n.to_track_quat('Z','Y')
        total=0.
        for ray in rays:
            d=tree.ray_cast(origin,basis @ ray,.29)[3]
            if d is not None: total+=1-d/.29
        light=1-.70*total/len(rays)
        if cement and cement.data[v.index].value>0:
            light*=cement.data[v.index].value
        attr.data[v.index].color=(light,light,light,1)

def game_export():
    # Calibrate the illuminated inlays to the game's outdoor exposure. Keep
    # the Blender/FBX studio values independent of the game's luminance units.
    import json,struct
    blob=(HERE/(name+'.glb')).read_bytes()
    stop=20+struct.unpack_from('<I',blob,12)[0]
    doc=json.loads(blob[20:stop])
    if name=='uplink':
        # Check the shipped data. Losing COLOR_0 leaves bright rubble even
        # though the vertex colours in the Blender source still look right.
        chip, = [p for mesh in doc['meshes'] for p in mesh['primitives']
                 if doc['materials'][p['material']]['name']=='M_House_Fracture']
        acc=doc['accessors'][chip['attributes']['COLOR_0']]
        view=doc['bufferViews'][acc['bufferView']]
        offset=stop+8+view.get('byteOffset',0)+acc.get('byteOffset',0)
        red=np.frombuffer(blob,'<u2',4*acc['count'],offset)[::4]
        assert acc['componentType']==5123 and red.min()<3000 and red.max()>35000
        # The receiver changes pitch with the seed. Keep the second scene
        # level with the ground, including the contact marks on other quays.
        idx={node['name']:i for i,node in enumerate(doc['nodes'])}
        doc['scenes']=[dict(name='Lisle',nodes=[idx['Spindle']]),
                       dict(name='Impact',nodes=[idx['Fractured paving'],idx['Impact dust']])]
        scorch, = [m for m in doc['materials'] if m['name']=='M_House_Scorch']
        scorch['alphaMode']='BLEND'
    if name=='descent':
        indices={node['name']:i for i,node in enumerate(doc['nodes'])}
        doc['scenes']=[]
        for tag in ['capsule','hatch']:
            idx=indices[tag]
            doc['nodes'][idx].pop('translation',None)
            doc['scenes'].append(dict(name=tag,nodes=[idx]))
    else:
        strengths={'ReturnLining':9.,'Helix':20.,'RimeFeather':23.,'RimeGlint':34.,
                   'LightWell':63.,'GlassLight':19.,'Seed':26.}
        for material in doc['materials']:
            label=material['name'].removeprefix('M_House_')
            if label in strengths:
                material.setdefault('extensions',{})['KHR_materials_emissive_strength']={
                    'emissiveStrength':strengths[label]}
    meta=json.dumps(doc,separators=(',',':')).encode()
    meta+=b' '*(-len(meta)%4)
    head=struct.pack('<4sIII4s',b'glTF',2,20+len(meta)+len(blob)-stop,len(meta),b'JSON')
    (GAME/(name+'.glb')).write_bytes(head+meta+blob[stop:])

def deliver(parts):
    turn=Matrix.Rotation(-pi/2,4,'Z')
    for o in parts:
        o.data.transform(turn)
        o.location=turn @ o.location
    if '--check' in sys.argv: return
    for ob in parts: occlusion(ob)
    bc.export_all(str(HERE/name),parts,glb=False)
    if name=='uplink':
        # Bake together for contact at the heel, then isolate the rubble.
        # Blender 5.2 writes white for later primitives that share the same
        # active colour layer. Keep the editable spindle and FBX intact.
        mesh=parts[0].data
        bpy.ops.object.mode_set(mode='EDIT')
        bpy.ops.mesh.select_all(action='DESELECT')
        bpy.ops.object.mode_set(mode='OBJECT')
        for face in mesh.polygons:
            if mesh.materials[face.material_index].name=='M_House_Fracture':
                face.select=True
        bpy.ops.object.mode_set(mode='EDIT')
        bpy.ops.mesh.separate(type='SELECTED')
        bpy.ops.object.mode_set(mode='OBJECT')
        debris, = [o for o in bpy.context.selected_objects if o!=parts[0]]
        debris.name=debris.data.name='Fractured paving'
        parts.append(debris)
        import fracture
        fracture.ground_marks()
    bpy.ops.export_scene.gltf(filepath=str(HERE/(name+'.glb')),export_format='GLB',
                              use_selection=True,export_apply=True,export_yup=True,export_vertex_color='ACTIVE')
    game_export()
    if name=='descent':
        parts[1].rotation_euler.z=-1.98
    bc.setup_studio(bg=(.28,.35,.46),strength=.79,floor=True)
    if name=='uplink':
        bc.VIEW_DIRS['three_quarter']=(-.96,-.41,.22)
        bc.VIEW_DIRS['right']=(-1,0,.08)
        bc.VIEW_DIRS['front']=(0,-1,.12)
        bpy.data.objects['L_RimL'].data.energy=135
        bpy.data.objects['L_Key'].data.energy=452
    if name=='descent':
        bc.VIEW_DIRS['three_quarter']=(.55,-1,.16)
    if '--views' in sys.argv:
        paths=bc.render_views(str(HERE/'renders'),name,parts,engine='CYCLES',samples=8,res=(700,700))
        bc.contact_sheet(paths,str(HERE/'renders'/(name+'_sheet.png')))
    sc.render.engine='CYCLES'
    sc.cycles.samples=10
    sc.cycles.use_denoising=True
    sc.render.resolution_x=960; sc.render.resolution_y=900; sc.render.resolution_percentage=100
    cam=bpy.data.objects.new('Review',bpy.data.cameras.new('Review'))
    sc.collection.objects.link(cam); sc.camera=cam
    cam.location=(-7.6,.874,2.13) if name=='uplink' else (3.05,-7.34,1.85)
    target=V((0,.874,1.57) if name=='uplink' else (-.36,-.18,1.42))
    cam.rotation_euler=(target-cam.location).to_track_quat('-Z','Y').to_euler()
    if name=='uplink':
        cam.data.type='ORTHO'
        cam.data.ortho_scale=3.96
    cam.data.lens=64 if name=='uplink' else 59
    if name=='descent':
        for suffix,angle in [('closed',0),('moving',-.99)]:
            parts[1].rotation_euler.z=angle
            sc.render.filepath=str(HERE/'renders'/(name+'_'+suffix+'.png'))
            bpy.ops.render.render(write_still=True)
        parts[1].rotation_euler.z=-1.98
    sc.render.filepath=str(HERE/'renders'/(name+'.png'))
    bpy.ops.render.render(write_still=True)
    if name=='descent':
        bc.contact_sheet([str(HERE/'renders'/f'descent{suffix}.png') for suffix in ('_closed','_moving','')],
                         str(HERE/'renders'/'hatch_travel.png'),cols=3)

if '--pack' in sys.argv:
    game_export()
elif name=='uplink':
    deliver(spindle())

# The two cut lines meet a continuous shoulder ring at z=2.40.
# The leaf pivots around an outboard knuckle on the starboard side.
def descent():
    radius=[(.16,.29),(.245,.535),(.42,.748),(.52,.814),(.8,.96),(1.2,1.055),
            (1.57,1.074),(1.93,1.035),(2.19,.95),(2.40,.835),(2.57,.707),
            (2.73,.516),(2.84,.305),(2.89,.116),(2.897,.002)]
    rows=smooth(radius,3)
    def pt(z,a,delta=0):
        r=np.interp(z,*zip(*rows))+delta
        return (r*cos(a),r*sin(a),z)
    def aperture(z):
        return np.interp(z,[.42,.52,.8,1.2,1.57,1.93,2.19,2.32,2.4],[.64,.772,.794,.743,.73,.752,.718,.622,.428])
    def section(tag,rr,n,start,end,paint,depth=.038,off=0):
        def theta(z,t): return start(z)*(1-t)+end(z)*t
        grid=[[pt(z,theta(z,k/n),off) for k in range(n+1)] for z,r in rr]
        return panel(tag,grid,paint,False,lambda i,j:(theta(rr[i][0],j/n)/tau+.5,rr[i][0]/3.43),depth)
    section('Heat shield',rows[:10],48,lambda z:0,lambda z:tau,ceramic)
    section('Wrap',rows[9:28],36,aperture,lambda z:tau-aperture(z),ceramic)
    section('Crown',rows[27:],48,lambda z:0,lambda z:tau,ceramic)
    for z in [.517,2.405,2.72]:
        path([pt(z,i*tau/44,.002) for i in range(45)],.007,bronze)
    for a in [1.32,-1.32,pi,2.32,-2.32]:
        path([pt(z,a+.13*sin((z-.4)*pi),.002) for z,r in rows[5:34]],.006,bronze)
    rod((0,0,.135),(0,0,.28),.506,frame,36,.024)
    rod((0,0,.123),(0,0,.19),.401,ash,32)
    rod((0,0,2.859),(0,0,2.891),.222,frame,32,.009)
    rod((0,0,2.89),(0,0,2.899),.145,mint,32)
    # Continuous dark pressure liner and its inner returns
    section('Insulation',rows[9:28],20,lambda z:aperture(z)-.049,lambda z:tau-aperture(z)+.049,frame,.025,-.054)
    box((-.39,0,1.428),(.27,1.21,1.93),frame,.117)
    box((.074,0,2.347),(.98,.85,.153),ash,.063)
    box((.247,0,.458),(1.09,.94,.128),frame,.054)
    for sign in (-1,1):
        for x,r,m in [(.555,.084,ash),(.606,.036,steel),(.53,.023,bronze)]:
            path([(x,sign*y,z) for y,z in [(0,.503),(.406,.504),(.535,.633),(.582,1.36),(.557,2.037),(.461,2.228),(.325,2.297),(0,2.297)]],r,m)
        path([pt(z,sign*aperture(z),-.032) for z,r in rows[9:28]],.019,bronze)
        box((.018,sign*.55,1.38),(.998,.124,1.72),ash,.057)
        for z in [.83,1.95]:
            if sign<0:
                for dz in [-.123,.123]:
                    rod((.90,-.87,z+dz*.69),(.90,-.87,z+dz*1.25),.037,steel,12)
                    rod((.90,-.87,z+dz-.027),(.90,-.87,z+dz+.027),.081,frame,12,.006)
                    bar((.90,-.87,z+dz),(.611,-.755,z+dz),(.051,.05),bronze)
            box((.633,sign*.525,z),(.055,.041,.161),mint,.009)
        # Foam cheeks, retracted articulated shoulder bars and release buckles
        y=.278*sign
        bar((-.152,y,1.018),(-.288,y,1.864),(.147,.14),ash,.045)
        bar((-.26,y,1.727),(-.082,y,1.779),(.155,.146),steel,.026)
        path([(-.162,y,1.745),(.033,y*1.14,1.741),(.202,y*1.22,1.55),(.244,y*1.24,1.319)],.054,frame)
        bar((.055,y*1.14,1.721),(.20,y*1.22,1.538),(.102,.131),seat,.036)
        box((.261,y*1.24,1.356),(.136,.117,.127),clamp,.018)
        box((.33,y*1.24,1.372),(.015,.083,.045),steel,.006)
        box((.34,y*1.24,1.372),(.013,.052,.026),mint,.005)
        bar((-.15,y,.87),(.321,y,.924),(.101,.158),steel,.035)
        bar((.31,y,.86),(.428,y,.545),(.072,.093),frame)
        box((.41,y,.573),(.242,.14,.069),ash,.018)
        # The mint lozenge is inlaid in the upper shell
        path([pt(z,sign*a,.011) for z,a in [(2.438,0),(2.543,.103),(2.644,0)]],.013,mint)
    path([pt(z,0,.009) for z,r in rows[31:39]],.008,mint)
    box((.628,0,2.275),(.049,.321,.035),mint,.014)
    box((-.211,0,2.018),(.262,.336,.31),seat,.087)
    box((-.081,0,2.04),(.041,.26,.189),seat,.018)
    box((.053,0,.866),(.538,.55,.189),ash,.071)
    box((.07,0,.953),(.489,.46,.115),seat,.048)
    for i in range(7):
        z=1.061+.116*i
        box((-.031-.13*i/7,0,z),(.183,.432,.128),seat,.044).rotation_euler.y=-.13
    step=box((.793,0,.403),(.711,.899,.138),ivory,.046)
    step.rotation_euler.y=.252
    for i in range(10):
        box((.551+i*.056,0,.545-i*.0145),(.05,.788,.038),frame,.009).rotation_euler.y=.252
    box((1.15,0,.313),(.023,.274,.032),mint,.007)
    for i in range(3):
        a=tau*(i+.5)/3
        def q(r,z,d=0): return (r*cos(a)-d*sin(a),r*sin(a)+d*cos(a),z)
        bar(q(.701,.79),q(1.126,.138),(.182,.211),frame,.027)
        bar(q(.877,.569),q(1.039,.306),(.199,.219),ivory,.02)
        rod(q(.607,.424),q(1.062,.137),.063,steel)
        rod(q(1.125,0),q(1.125,.085),.183,ash,12,.016)
        rod(q(1.125,.078),q(1.125,.135),.151,steel,12,.009)
        rod(q(1.094,.181,-.12),q(1.094,.181,.12),.099,clamp)
        rod(q(1.094,.181,-.13),q(1.094,.181,.13),.062,frame,8)
        rod(q(.551,.102),q(.551,.36),.138,steel)
        rod(q(.551,.08),q(.551,.134),.119,ash)
    hinge=V((.90,-.87,.52))
    parts=[merge('capsule',list(sc.objects))]
    lo=lambda z:-aperture(z)+.014
    hi=lambda z:aperture(z)-.014
    # One uninterrupted curved pressure plug, with an inner liner and bead.
    leaf=[(.541,0)]+rows[10:27]+[(2.379,0)]
    section('Hatch',leaf,20,lo,hi,ceramic,.037,.057)
    section('Liner',leaf,20,lo,hi,frame,.016,.018)
    for sign in (-1,1):
        path([pt(z,sign*(aperture(z)-.077),-.003) for z,r in leaf[1:-1]],.009,steel)
        path([pt(z,sign*.314,.060) for z in [1.32,1.56,1.81,2.025,2.18]],.005,bronze)
        for z in [.84,1.083,1.743,2.04]:
            rod(pt(z,sign*.33,.006),pt(z,sign*.33,-.011),.015,steel,8)
    for z in [.83,1.95]:
        rod((.90,-.87,z-.083),(.90,-.87,z+.083),.077,clamp,16,.005)
        bar((.90,-.87,z),pt(z,-.572,.070),(.086,.113),frame)
        rod(pt(z,-.559,.059),pt(z,-.559,.119),.035,steel,8)
        # Flush magnetic latch on the free end.
        rod(pt(z,.593,.044),pt(z,.593,.068),.059,frame,10)
        rod(pt(z,.593,.067),pt(z,.593,.073),.033,clamp,10)
    # Inside face. A rigid spine around a recessed emergency release.
    for sign in (-1,1):
        path([pt(z,sign*a,-.019) for z,a in [(.759,.032),(.935,.219),(1.21,.239),(1.78,.239),(2.015,.198),(2.165,.032)]],.018,steel)
    for z in [1.046,1.885]:
        box((pt(z,0,-.045)),(.052,.396,.063),ash)
    for i in range(6):
        z=1.617+i*.032
        box(pt(z,0,-.027),(.026,.271,.019),ash,.005)
    box(pt(1.34,0,-.042),(.065,.244,.315),ash,.024)
    for z in [1.235,1.442]:
        box(pt(z,0,-.091),(.122,.142,.045),steel,.008)
    rod((.897,0,1.221),(.897,0,1.455),.027,clamp,12,.006)
    box((1.024,0,1.544),(.078,.168,.044),frame,.008)
    box((.985,0,1.544),(.028,.114,.019),mint,.006)
    path([pt(z,.531,-.004) for z in (1.24,1.39,1.55)],.012,mint)
    for a in [-.034,.034]:
        path([pt(z,a,.059) for z in [1.887,1.972,2.06,2.135]],.009,mint)
    path([pt(1.196+i*.007,.61,.112) for i in range(37)],.021,steel)
    for z in [1.196,1.448]:
        rod(pt(z,.61,.05),pt(z,.61,.112),.031,frame)
    ob=merge('hatch',[o for o in sc.objects if o not in parts],Matrix.Translation(-hinge))
    ob.location=hinge
    parts.append(ob)
    # Test the actual evaluated geometry at the closed stop, in travel, and at exit.
    from mathutils.bvhtree import BVHTree
    def tree(o,m):
        return BVHTree.FromPolygons([m @ v.co for v in o.data.vertices],[p.vertices[:] for p in o.data.polygons])
    hull=tree(parts[0],Matrix.Identity(4))
    hits=0
    for i in range(33):
        tf=Matrix.Translation(hinge) @ Matrix.Rotation(-1.98*i/32,4,'Z')
        pairs=hull.overlap(tree(ob,tf))
        if pairs:
            hits+=len(pairs)
            if i in (0,1,4,8,12,16,24,32):
                print("contact",i,len(pairs),[tuple(round(x,3) for x in (tf @ ob.data.polygons[b].center)) for a,b in pairs[::max(1,len(pairs)//4)]])
    print("Hatch sweep",hits,"triangle contacts")
    gap=min(-(tf @ v.co).y for v in ob.data.vertices)
    print("Hatch side clearance",round(gap,3))
    assert hits==0 and gap>.45
    return parts

if name=='descent' and '--pack' not in sys.argv: deliver(descent())
