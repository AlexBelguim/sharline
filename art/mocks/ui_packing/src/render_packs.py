import sys,math
from pathlib import Path
ROOT=Path("F:/git/val etf/assets/characters"); OUT=Path(__file__).parent.parent/"parts"
sys.path[:0]=[str(ROOT/"packs"),str(ROOT/"robots")]
import bpy,bmesh
from mathutils import Vector
import robot_lib as R
def islands(bm):
    seen=set()
    for v in bm.verts:
        if v in seen: continue
        st=[v];seen.add(v);isl=[]
        while st:
            a=st.pop();isl.append(a)
            for e in a.link_edges:
                b=e.other_vert(a)
                if b not in seen: seen.add(b);st.append(b)
        yield isl
def job(out,src,mode,extra,size,d):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    with bpy.data.libraries.load(str(ROOT/f"packs/{src}.blend")) as (a,b): b.objects=[f"{src}_LOD0"]
    ob=b.objects[0]; bpy.context.scene.collection.objects.link(ob); ob.hide_render=False
    from mathutils import Matrix
    ob.matrix_world=Matrix.Identity(4)
    if mode:
        bm=bmesh.new();bm.from_mesh(ob.data)
        bmesh.ops.remove_doubles  # split seams are fine: judged by height
        kill=[]
        for i in islands(bm):
            up=min(v.co.z for v in i)>0.1335
            if up!=(mode=="roll"): kill+=i
        bmesh.ops.delete(bm,geom=kill,context="VERTS")
        if mode=="roll":
            for v in bm.verts:
                x=v.co.x; k=0.045
                v.co.x=x+(extra if x>k else -extra if x<-k else extra*x/k)
        bm.to_mesh(ob.data);bm.free()
    cs=[v.co for v in ob.data.vertices]
    lo=Vector([min(c[i] for c in cs) for i in range(3)]);hi=Vector([max(c[i] for c in cs) for i in range(3)])
    R.log(out,lo,hi)
    ob.location=-(lo+hi)/2+Vector((0,0,1.1))
    R.studio()
    for o in bpy.data.objects:
        if o.name=="_Floor": o.hide_render=True
    s=bpy.context.scene
    try: s.render.engine="CYCLES"
    except TypeError: pass
    s.cycles.device="CPU"; s.cycles.samples=48
    try: s.cycles.use_denoising=True
    except Exception: pass
    s.render.resolution_x,s.render.resolution_y=size;s.render.film_transparent=True
    s.render.image_settings.file_format="PNG";s.render.image_settings.color_mode="RGBA"
    cam=R.camera(lens=85);c=Vector((0,0,1.1));dd=Vector(d).normalized()
    cam.data.type="ORTHO";bpy.context.view_layer.update()
    cam.location=c+dd*3;cam.rotation_euler=(c-cam.location).to_track_quat("-Z","Y").to_euler();bpy.context.view_layer.update()
    # fit
    inv=cam.matrix_world.inverted();p=[inv@(ob.matrix_world@v.co) for v in ob.data.vertices]
    w=2*max(abs(q.x) for q in p);h=2*max(abs(q.y) for q in p);ar=size[0]/size[1]
    m=1.06
    cam.data.ortho_scale=max(w,h*ar)*m if ar>=1 else max(h,w/ar)*m
    s.camera=cam; s.render.filepath=str(OUT/f"{out}.png");bpy.ops.render.render(write_still=True)
B=(0.45,1,0.22)
job("roll1","field","roll",-0.035,(320,320),(0.75,1,0.3))
job("roll2","field","roll",0.0,(560,280),(0.35,1,0.2))
job("roll3","field","roll",0.07,(840,280),(0.35,1,0.2))
job("roll4","field","roll",0.16,(1120,280),(0.35,1,0.2))
job("pack","field",None,0,(560,560),B)
job("pack_bare","field","bag",0,(560,560),B)
job("module_m","module_m",None,0,(560,560),B)
job("module_l","module_l",None,0,(560,640),B)
