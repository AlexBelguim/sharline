"""Showhome v3 core houses, rebuilt 2026-10-11 for DIRECTION_LOG 19 (finished, abandoned, contested POI).

  blender -b --factory-startup -P build_houses.py [-- --render]

Four homes in two attached blocks (sage / clay colourways), mirrored across the drive. One clean home design is
authored in its own HOME FRAME and placed four times:
  u = depth from the garden facade (0) to the driveway facade (10.3), v = from the outer gable face (0) to the
  party-wall centre line (12.15), z up. The north home of a block is the south home mirrored about the party line,
  and the east block is the west block mirrored about x = 370.
Every home builds only ITS half of the 300 mm party wall, roof, chimney and seam pilaster, so no surface is emitted
twice at the seam (the old overlap/z-fight at y 645), and each home stays self-contained for cloning.

FLOOR PLAN (home frame, metres; outer walls 300 mm printed concrete, partitions 120 mm drywall)
  GF  kitchen-diner  u 0.30-4.82  v 0.30-12.0   garden patio doors + kitchen window, L-kitchen in the party corner
      living room    u 4.94-10.0  v 0.30-8.78   two front windows (+ gable window on south homes)
      hall + stair   u 4.94-10.0  v 8.90-12.0   front door, straight stair along the party wall rising to the back
  UF  master         u 4.67-10.0  v 0.30-8.78   two front windows over the living-room windows
      bedroom 2 / 3  u 0.30-3.23  v 0.30-6.08 / 6.20-12.0   one garden window each, over the ground-floor openings
      landing        u 3.35-8.20  v 8.90-12.0   gallery round the stair well, balustrade
      bathroom       u 8.32-10.0  v 8.90-12.0   over the front door
      corridor       u 3.35-4.55  v 0.30-8.90   north homes: to the garage-terrace door; south homes: an ensuite
FACADES sit on a 1.2 m panel module: every window and door spans whole panels, sills and heads share one line per
floor, so the upper-floor panels, the cream string course and the surrounds line up. The east block's driveway
front is the timber variant: cedar boards on the upper floor and on the entrance bay, and a shared timber porch over
the paired front doors. Writes kit/houses.glb, kit/houses.blend, kit/collision_houses.json, kit/houses_report.json.
"""
import sys,math,json,random,ast,importlib.util
from pathlib import Path
import bpy,bmesh
from mathutils import Vector as V,Matrix
sys.path.insert(0,str(Path(__file__).resolve().parent))
import common as C
from gltf_shared import externalize
OLD=C.ROOT/'assets/maps/showhome';OUT=C.HERE/'kit';OUT.mkdir(parents=True,exist_ok=True)
sys.path.insert(0,str(OLD));sys.path.insert(0,str(OLD/'layout'))

def load_old():
    """The established v2 kit helpers (printed beads, panel joints, trim sheet, materials) without running it."""
    spec=importlib.util.spec_from_file_location('showhome_v2_source',OLD/'build_houses.py');s=importlib.util.module_from_spec(spec)
    tree=ast.parse((OLD/'build_houses.py').read_text(encoding='utf8'))
    tree.body=[n for n in tree.body if not (isinstance(n,ast.Expr) and isinstance(n.value,ast.Call) and isinstance(n.value.func,ast.Name) and n.value.func.id=='main')]
    exec(compile(tree,str(OLD/'build_houses.py'),'exec'),s.__dict__)
    s.BEAD_TILT=math.atan(.009/.020)
    s.KIT=str(C.HERE/'_house_source_cache');s.KTEX=s.KIT+'/textures';Path(s.KIT).mkdir(exist_ok=True)
    s.derive_textures();s.glass_streaks()
    return s
S=load_old()
WHITE=(1,1,1,1)
# ------------------------------------------------------------------------------------------------ dimensions
D=10.3;BL=24.3;PC=12.15;TO=.30;TI=.12
ZF=.03;ZS=2.95;ZU=3.2;ZC=6.0;ZE=6.2;BAND=.12
TL=1.1;TG=.95;PIL=.25;MOD=1.2
GRID_L=[round(TL+MOD*k,4) for k in range(10)]      # long facades: 1.1 .. 11.9 (9 panels per home)
GRID_G=[round(TG+MOD*k,4) for k in range(8)]       # gable: .95 .. 9.35 (7 panels)
OVER=.35;VERGE=.25;RT=.255                          # eave overhang, verge overhang, roof slab vertical thickness
Z0R=ZE+RT                                          # roof top at the wall faces
RIDGE=Z0R+D/2
def roof_top(u):return Z0R+min(u,D-u)
def roof_bot(u):return roof_top(u)-RT
# windows: one size per floor, sills and heads on one line
GF_SILL=.80;GF_HEAD=2.40;UF_SILL=4.00;UF_HEAD=5.60;DOOR_HEAD=2.40;KIT_SILL=1.05;BATH_SILL=4.40
IDOOR_HEAD=2.20;UDOOR_HEAD=ZU+2.20
STAIR_U0,STAIR_U1,STAIR_V0=4.94,9.44,10.85      # top end, bottom end, open side (to PC-.15=12.0)
GARAGE_U0=.15                                    # the attached garage's garden wall, set back from the garden facade
VOID_U1=8.20
# ------------------------------------------------------------------------------------------------ materials
FAM={k:json.loads((C.V2/'manifest.json').read_text(encoding='utf8'))['materials'] for k in ('m',)}['m']
def fam(name,fallback):
    return name if (C.V2/(name+'.png')).exists() and name in FAM else fallback
def vmat(name,family,phys,rough=.75,nstr=.6,tint=None):
    """Painted v2-library material that multiplies the vertex colour (Bevy multiplies COLOR_0 too)."""
    t=lambda n:str(C.V2/n)
    norm,orm=t(family+'_normal.png'),t(family+'_orm.png')
    m=S.make_mat(name,t(family+'.png'),rough,0.0,normal=norm if Path(norm).exists() else None,nstr=nstr,orm=orm if Path(orm).exists() else None)
    m['phys']=phys;m['texture_family']=family;m['repeat_m']=FAM.get(family,{}).get('repeat_m',1.0)
    m['height_source']=str(C.V2/(family+'_height.png'));m['white_is_high']=True
    return m
def materials():
    m=S.materials()
    phys={'clad':'cladding','printed':'concrete','concrete':'concrete','trim':'concrete','roof':'cladding','roof_edge':'cladding','solar':'sheet_metal','plaster':'drywall','deck':'wood_thin','timber':'wood_thin','oak':'wood_thin','fabric':'fabric','metal':'sheet_metal','paint':'wood_thin','lamp':'plastic','glass':'glass','frost':'glass','paving':'paving'}
    for k,v in phys.items():m[k]['phys']=v
    # Abandoned colourways of the structured v2 sheets keep their exact geometry-matched height and normal.
    for key,family in (('printed','printed_concrete_weathered'),('roof','roof_shingle_abandoned')):
        p=C.V2/(family+'.png')
        if p.exists():
            node=next(n for n in m[key].node_tree.nodes if n.type=='TEX_IMAGE' and n.image and n.image.colorspace_settings.name=='sRGB')
            node.image=bpy.data.images.load(str(p),check_existing=True);m[key]['texture_source']=str(p.relative_to(C.ROOT)).replace('\\','/')
    m['metal_heavy']=m['metal'].copy();m['metal_heavy'].name='M_V3_HouseSteel';m['metal_heavy']['phys']='metal_heavy'
    m['wglass']=C.material('WindowGlass','glass',None,(.62,.72,.76),rough=.06,alpha=.28)
    m['shard']=C.material('BrokenGlass','glass',None,(.30,.37,.40),rough=.08,alpha=.40)
    m['cedar']=vmat('M_V3_CedarCladding',fam('wood_cladding_cedar','wood_boards_stained'),'cladding',.78)
    m['deckw']=vmat('M_V3_TerraceDecking',fam('wood_decking_weathered','wood_boards_stained'),'wood_thin',.82)
    m['floor']=vmat('M_V3_OakFloor',fam('floor_oak_worn','wood_boards_stained'),'wood_thin',.62,.45)
    m['tile']=vmat('M_V3_FloorTile',fam('tile_floor_grimy','paving_slabs'),'concrete',.55,.5)
    m['wall']=vmat('M_V3_InteriorPaint',fam('plaster_interior_stained','concrete_smooth'),'drywall',.9,.3)
    m['porch']=vmat('M_V3_PorchTimber',fam('wood_rough_sleeper','wood_boards_stained'),'wood_thick',.85)
    m['privacy']=vmat('M_V3_TerracePrivacyWood',fam('wood_fence_boards','wood_boards_stained'),'wood_thin',.82)
    m['worktop']=C.material('Worktop','wood_thin',None,(.50,.47,.42),rough=.45)
    m['ceramic']=C.material('Ceramic','concrete',None,(.80,.80,.77),rough=.25)
    m['steelbright']=C.material('BrushedSteel','sheet_metal',None,(.55,.56,.57),rough=.3,metal=.85)
    m['dark']=C.material('DarkPlastic','plastic',None,(.035,.038,.042),rough=.6)
    # kitchen fronts: the same sage material as the library kitchen units (kitchen_drawer, kitchen_island)
    m['kitfront']=C.material('Sage','wood_thin','fibercement_panel',(.28,.35,.23))
    return m
# ------------------------------------------------------------------------------------------------ palette
def srgb(r,g,b):return S.srgb(r,g,b)
ROOM_PAINT={
    'sage':dict(kitchen=srgb(232,228,214),living=srgb(222,198,168),hall=srgb(200,206,204),master=srgb(176,190,206),bed2=srgb(196,210,176),bed3=srgb(230,196,176),landing=srgb(208,210,204),corridor=srgb(208,210,204),ensuite=srgb(226,226,220),bath=srgb(226,226,220),garage=srgb(178,176,170)),
    'clay':dict(kitchen=srgb(236,230,216),living=srgb(196,206,182),hall=srgb(214,204,190),master=srgb(220,196,184),bed2=srgb(182,196,210),bed3=srgb(214,214,180),landing=srgb(214,208,198),corridor=srgb(214,208,198),ensuite=srgb(226,226,220),bath=srgb(226,226,220),garage=srgb(178,176,170)),
}
KITCHEN=json.loads((C.HERE/'kitchens.json').read_text())
# the furniture agent's kitchen sets A/B/C on this grid (assets/props/furniture_sets/kitchen_modules.json)
_KM=C.ROOT/'assets/props/furniture_sets/kitchen_modules.json'
KIT_MODULES=json.loads(_KM.read_text())['module_types'] if _KM.exists() else {}
KIT_CATALOG={r['id'] for r in json.loads((C.ROOT/'assets/props/catalog.json').read_text())['props']}
FLOOR_MAT={'kitchen':'tile','hall':'tile','bath':'tile','ensuite':'tile','garage':'concrete'}
def mul(c,k):return tuple(a*k for a in c[:3])
# ------------------------------------------------------------------------------------------------ rooms
GF_ROOMS={'kitchen':(.30,.30,4.82,12.0),'living':(4.94,.30,10.0,8.78),'hall':(4.94,8.90,10.0,12.0)}
def uf_rooms(north):
    r={'master':(4.67,.30,10.0,8.78),'bed2':(.30,.30,3.23,6.08),'bed3':(.30,6.20,3.23,12.0),'landing':(3.35,8.90,8.20,12.0),'bath':(8.32,8.90,10.0,12.0)}
    if north:r['corridor']=(3.35,.30,4.55,8.90)
    else:r['corridor']=(3.35,4.60,4.55,8.90);r['ensuite']=(3.35,.30,4.55,4.48)
    return r
PENDANTS={'living':[(7.2,4.6)],'kitchen':[(2.6,4.75),(2.6,5.85),(2.35,9.2)],'hall':[(8.6,9.9)],'landing':[(4.2,9.7)],
          'master':[(7.3,4.4)],'bed2':[(1.8,3.2)],'bed3':[(1.8,9.0)]}
def inside(r,u,v,e=1e-6):return r[0]-e<=u<=r[2]+e and r[1]-e<=v<=r[3]+e
# ------------------------------------------------------------------------------------------------ geometry helpers
def ppt(axis,c,a,z):
    """A point on a vertical plane: axis 0 -> plane u=c, along=v; axis 1 -> plane v=c, along=u."""
    return V((c,a,z)) if axis==0 else V((a,c,z))
def quad(acc,axis,sign,c,a0,a1,z0,z1,mat,uv,col=WHITE):
    want=[0,0,0];want[axis]=sign
    acc.poly([ppt(axis,c,a0,z0),ppt(axis,c,a1,z0),ppt(axis,c,a1,z1),ppt(axis,c,a0,z1)],mat,uv,col,want=want)
def hquad(acc,u0,v0,u1,v1,z,mat,uv,col=WHITE,up=True):
    acc.poly([V((u0,v0,z)),V((u1,v0,z)),V((u1,v1,z)),V((u0,v1,z))],mat,uv,col,want=(0,0,1 if up else -1))
def uvw(rep,blk=None):
    """World-ish box UV (metres / rep). Along-block coordinates go through blk() so the mirrored north home reads
    the same texture phase as the south home: printed beads, shingles and boards continue across the seam."""
    def f(pts,n):
        ax=max(range(3),key=lambda i:abs(n[i]));out=[]
        for p in pts:
            b=blk(p.y) if blk else p.y
            if ax==2:out.append((p.x/rep,b/rep))
            elif ax==0:out.append((b/rep,p.z/rep))
            else:out.append((p.x/rep,p.z/rep))
        return out
    return f
def rects_minus(R,holes):
    hs=[(max(R[0],h[0]),max(R[1],h[1]),min(R[2],h[2]),min(R[3],h[3])) for h in holes]
    hs=[h for h in hs if h[2]-h[0]>1e-5 and h[3]-h[1]>1e-5]
    return S.rect_subtract(R,hs) if hs else [R]
def spans_minus(a0,a1,cuts):
    """[a0, a1] minus the given (lo, hi) intervals."""
    out=[(a0,a1)]
    for lo,hi in sorted(cuts):
        nxt=[]
        for p,q in out:
            if hi<=p or lo>=q:nxt.append((p,q));continue
            if lo>p:nxt.append((p,lo))
            if hi<q:nxt.append((hi,q))
        out=nxt
    return [(p,q) for p,q in out if q-p>1e-4]
JD=.009                        # panel joint depth: the dark joint floor sits 9 mm behind the panel crests (v2 C_JOINT)
def sweep_closed(acc,path,profile,mat,col=WHITE,strip=None,rep=None,ulen=4.0):
    """S.sweep with every face oriented by the profile's winding instead of by its centroid. S.sweep turns a face
    'away from the centroid', which flips the faces of a concave profile (the inside of the half-round gutter faced
    down, so from above the game culled it and the gutter showed only as its rims; playtest 2026-10-13). Closed:
    end caps included."""
    path=[V(p) for p in path];Z=V((0,0,1));n=len(path);m=len(profile)
    area=sum(profile[j][0]*profile[(j+1)%m][1]-profile[(j+1)%m][0]*profile[j][1] for j in range(m))
    ccw=1.0 if area>0 else -1.0
    frames=[]
    for i in range(n):
        d_in=(path[i]-path[i-1]).normalized() if i>0 else None;d_out=(path[i+1]-path[i]).normalized() if i<n-1 else None
        l_in=Z.cross(d_in).normalized() if d_in else None;l_out=Z.cross(d_out).normalized() if d_out else None
        if l_in and l_out:lm=(l_in+l_out).normalized();frames.append(lm*(1.0/max(lm.dot(l_in),.2)))
        else:frames.append(l_in or l_out)
    rings=[[path[i]+frames[i]*a+Z*b for a,b in profile] for i in range(n)]
    plen=[0.0]
    for i in range(1,n):plen.append(plen[-1]+(path[i]-path[i-1]).length)
    per=[0.0]
    for j in range(1,m+1):a,b=profile[j-1],profile[j%m];per.append(per[-1]+math.hypot(a[0]-b[0],a[1]-b[1]))
    for i in range(n-1):
        seg_l=Z.cross((path[i+1]-path[i]).normalized()).normalized()
        for j in range(m):
            j2=(j+1)%m;da=profile[j2][0]-profile[j][0];db=profile[j2][1]-profile[j][1]
            want=seg_l*(ccw*db)+Z*(-ccw*da)               # the profile edge's outward normal
            q=[rings[i][j],rings[i+1][j],rings[i+1][j2],rings[i][j2]]
            if strip:
                v0,v1=S.STRIPS[strip];vv=[v0+(per[j]/per[-1])*(v1-v0),v0+(per[j+1]/per[-1])*(v1-v0)]
                uv=[(plen[i]/ulen,vv[0]),(plen[i+1]/ulen,vv[0]),(plen[i+1]/ulen,vv[1]),(plen[i]/ulen,vv[1])]
            else:uv=S.uv_box(rep or 1.0)
            acc.poly(q,mat,uv,col,want=want)
    f=S.uv_trim(strip,0,None) if strip else S.uv_box(rep or 1.0)
    acc.poly(rings[0],mat,f,col,want=-(path[1]-path[0]).normalized())
    acc.poly(rings[-1],mat,f,col,want=(path[-1]-path[-2]).normalized())
# ------------------------------------------------------------------------------------------------ the home
class Op:
    def __init__(s,facade,a0,a1,z0,z1,kind,role,floor,state='glass'):
        s.facade,s.a0,s.a1,s.z0,s.z1,s.kind,s.role,s.floor,s.state=facade,a0,a1,z0,z1,kind,role,floor,state
    @property
    def rect(s):return (s.a0,s.z0,s.a1,s.z1)
class Home:
    def __init__(s,spec,M):
        s.id=spec['id'];s.colour=spec['colour'];s.north=spec['id'].endswith('_north');s.east=spec['centre'][0]>370
        s.timber=s.east                                         # the opposite pair gets the timber front
        s.team=S.TEAMS['E' if s.colour=='clay' else 'W'];s.paint=ROOM_PAINT[s.colour]
        s.helper=S.House(s.team);s.acc=s.helper.acc            # reuse the v2 corner/band/panel emitters
        for k in ('glass','kitchen','bath','stair'):s.acc.setdefault(k,S.Acc())
        s.lights=[]
        s.M=M;s.cols=[];s.ops=[];s.furniture=[];s.rng=random.Random({'sage_south':11,'sage_north':23,'clay_south':37,'clay_north':41}[s.id])
        s.rooms_uf=uf_rooms(s.north)
        s.missing_panel={'sage_south':('gable',3,1),'sage_north':('garden',5,1),'clay_south':('garden',4,1),'clay_north':('gable',6,1)}[s.id]
    # block coordinate along the block (south gable 0 .. north gable 24.3) for texture phase continuity
    def blk(s,v):return BL-v if s.north else v
    # ------------------------------------------------------------------ collision
    def solid(s,name,lo,hi,phys,kind='solid',walkable=True,**extra):
        if min(hi[k]-lo[k] for k in range(3))<.005:return
        a,b,c=lo;d,e,f=hi
        s.cols.append(dict(name=s.id+'_'+name,verts=[(a,b,c),(d,b,c),(d,e,c),(a,e,c),(a,b,f),(d,b,f),(d,e,f),(a,e,f)],faces=[(0,3,2,1),(4,5,6,7),(0,1,5,4),(1,2,6,5),(2,3,7,6),(3,0,4,7)],phys=phys,kind=kind,walkable=walkable,extra=extra))
    def prism(s,name,verts,faces,phys,kind='solid',walkable=True):
        s.cols.append(dict(name=s.id+'_'+name,verts=verts,faces=faces,phys=phys,kind=kind,walkable=walkable,extra={}))
    def wall(s,name,axis,c0,c1,a0,a1,z0,z1,holes,phys='concrete'):
        """Convex boxes for a wall slab between c0..c1 on its normal axis, minus rectangular openings (a,z)."""
        for k,(p0,q0,p1,q1) in enumerate(rects_minus((a0,z0,a1,z1),holes)):
            lo=[0,0,q0];hi=[0,0,q1];lo[axis],hi[axis]=c0,c1;lo[1-axis],hi[1-axis]=p0,p1
            s.solid(name+'_'+str(k),lo,hi,phys)
    # ------------------------------------------------------------------ openings
    def openings(s):
        o=s.ops;g='garden';d='drive';e='gable'
        R=s.rng
        def st(p):return 'broken' if R.random()<p else 'glass'
        # garden facade: patio doors and kitchen window, two bedroom windows above them
        o.append(Op(g,3.5,5.9,ZF,DOOR_HEAD,'patio','garden_door','GF','open'))
        o.append(Op(g,8.3,10.7,KIT_SILL,GF_HEAD,'window','kitchen_window','GF',st(.6)))
        o.append(Op(g,3.5,5.9,UF_SILL,UF_HEAD,'window','garden_window','UF',st(.35)))
        o.append(Op(g,8.3,10.7,UF_SILL,UF_HEAD,'window','garden_window','UF',st(.35)))
        # driveway facade: two living-room windows, the front door; master windows and the bathroom above
        o.append(Op(d,2.3,4.7,GF_SILL,GF_HEAD,'window','street_window','GF',st(.6)))
        o.append(Op(d,5.9,8.3,GF_SILL,GF_HEAD,'window','street_window','GF',st(.6)))
        o.append(Op(d,9.5,10.7,ZF,DOOR_HEAD,'door','front_door','GF','open'))
        o.append(Op(d,2.3,4.7,UF_SILL,UF_HEAD,'window','street_upper_window','UF',st(.3)))
        o.append(Op(d,5.9,8.3,UF_SILL,UF_HEAD,'window','street_upper_window','UF',st(.3)))
        o.append(Op(d,9.5,10.7,BATH_SILL,UF_HEAD,'window','bathroom_window','UF','frosted'))
        # gable: south homes look out to the side garden; north homes open onto the garage and its terrace
        if s.north:
            o.append(Op(e,5.75,6.95,ZF,DOOR_HEAD,'door','garage_connection','GF','open'))
            o.append(Op(e,3.35,4.55,ZU,UF_HEAD,'door','garage_deck_door','UF','open'))
        else:
            o.append(Op(e,2.15,3.35,GF_SILL,GF_HEAD,'window','gable_window','GF',st(.5)))
            o.append(Op(e,5.75,8.15,GF_SILL,GF_HEAD,'window','gable_window','GF',st(.5)))
        o.append(Op(e,.95,2.15,UF_SILL,UF_HEAD,'window','gable_window','UF',st(.3)))
        o.append(Op(e,5.75,8.15,UF_SILL,UF_HEAD,'window','gable_window','UF',st(.3)))
    def ops_on(s,f):return [o for o in s.ops if o.facade==f]
    FACADE={'garden':(0,-1,0.0,TO),'drive':(0,1,D,D-TO),'gable':(1,-1,0.0,TO)}
    # ------------------------------------------------------------------ structure
    def structure(s):
        # outer walls own their full height; the gable wall owns the two outer corners
        for f,(axis,sign,cout,cin) in s.FACADE.items():
            holes=[o.rect for o in s.ops_on(f)]
            c0,c1=sorted((cout,cin))
            a0,a1=(0.0,D) if f=='gable' else (TO,PC-.15)
            s.wall('Wall_'+f,axis,c0,c1,a0,a1,0.0,ZE,holes)
        # this home's half of the party wall, ground to ridge (the loft part is a gable-shaped prism)
        s.solid('PartyWall',(0.0,PC-.15,-.25),(D,PC,ZE),'concrete')
        for name,v0,v1 in (('PartyGable',PC-.15,PC),('Gable',0.0,TO)):
            tri=[(0.0,ZE),(D/2,ZE+D/2),(D,ZE)]
            vs=[(u,v,z) for v in (v0,v1) for u,z in tri]
            s.prism(name+'_Loft',vs,[(0,1,2),(3,5,4),(0,3,4,1),(1,4,5,2),(2,5,3,0)],'concrete' if name=='PartyGable' else 'cladding',walkable=False)
        s.solid('GroundSlab',(0.0,0.0,-.25),(D,PC-.15,ZF),'concrete')
        for k,(a,b,c,d) in enumerate(rects_minus((TO,TO,D-TO,PC-.15),[(STAIR_U0,STAIR_V0,VOID_U1,PC-.15)])):
            s.solid('UpperSlab_'+str(k),(a,b,ZS),(c,d,ZU),'concrete')
        s.solid('CeilingSlab',(TO,TO,ZC),(D-TO,PC-.15,ZE),'concrete')
        # roof: one slab per slope over this home's half (non-walkable), verge overhang at the gable only
        for sgn in (-1,1):
            ue,ur=(-OVER,D/2) if sgn<0 else (D+OVER,D/2)
            pts=[(ue,roof_top(ue)),(ur,RIDGE),(ur,RIDGE-RT),(ue,roof_bot(ue))]
            vs=[(u,v,z) for v in (-VERGE,PC) for u,z in pts]
            s.prism('Roof_'+('Garden' if sgn<0 else 'Drive'),vs,[(0,1,2,3),(4,7,6,5),(0,4,5,1),(1,5,6,2),(2,6,7,3),(3,7,4,0)],'cladding',walkable=False)
        # partitions (drywall, wallbangable): ground floor
        hz=lambda a,b,h=IDOOR_HEAD:(a,ZF,b,ZF+h)
        s.wall('GF_P1',0,4.82,4.94,TO,PC-.15,ZF,ZS,[hz(2.6,4.6),hz(9.25,10.35)],'drywall')
        s.wall('GF_P2',1,8.78,8.90,4.94,D-TO,ZF,ZS,[hz(8.0,9.1)],'drywall')
        uz=lambda a,b:(a,ZU,b,UDOOR_HEAD)
        s.wall('UF_Rear',0,3.23,3.35,TO,PC-.15,ZU,ZC,[uz(4.75,5.85),uz(9.6,10.7)],'drywall')
        s.wall('UF_Corridor',0,4.55,4.67,TO,8.90,ZU,ZC,[uz(6.6,7.7)]+([] if s.north else [uz(2.0,3.0)]),'drywall')
        s.wall('UF_P2',1,8.78,8.90,4.55,D-TO,ZU,ZC,[],'drywall')
        s.wall('UF_Bath',0,8.20,8.32,8.90,PC-.15,ZU,ZC,[uz(9.1,10.2)],'drywall')
        s.wall('UF_Beds',1,6.08,6.20,TO,3.23,ZU,ZC,[],'drywall')
        if not s.north:s.wall('UF_Ensuite',1,4.48,4.60,3.35,4.55,ZU,ZC,[],'drywall')
        # stair wedge (walkable ramp) and the balustrades
        v0,v1=STAIR_V0,PC-.15
        tri=[(STAIR_U1,0.0),(STAIR_U0,0.0),(STAIR_U0,ZU)]
        vs=[(u,v,z) for v in (v0,v1) for u,z in tri]
        s.prism('Stair',vs,[(0,1,2),(3,5,4),(0,3,4,1),(1,4,5,2),(2,5,3,0)],'wood_thick')
        s.solid('LandingRail',(STAIR_U0,v0-.06,ZU),(VOID_U1,v0,ZU+1.0),'wood_thin')
        top=lambda u:(ZU*(STAIR_U1-u)/(STAIR_U1-STAIR_U0))
        ua,ub=STAIR_U1-.25,STAIR_U0+.05
        rail=[(ua,top(ua)),(ub,top(ub)),(ub,top(ub)+.92),(ua,top(ua)+.92)]
        vs=[(u,v,z) for v in (v0-.05,v0) for u,z in rail]
        s.prism('StairRail',vs,[(0,1,2,3),(4,7,6,5),(0,4,5,1),(1,5,6,2),(2,6,7,3),(3,7,4,0)],'wood_thin')
    # ------------------------------------------------------------------ exterior skin
    def corners(s):
        """Rounded printed corners where the gable meets the long facades (the v2 corner: real 5 cm round + beads)."""
        z0=ZU if s.north else 0.0
        s.helper.corner((0.0,0.0),(-1,0),(0,-1),z0,ZE,w=.55)
        s.helper.corner((D,0.0),(1,0),(0,-1),z0,ZE,w=.55)
    def printed(s,axis,sign,c,a0,a1,z0,z1):
        acc=s.acc['shell']
        if a1-a0<.06 or z1-z0<.01:
            quad(acc,axis,sign,c,a0,a1,z0,z1,'printed',uvw(S.PRINT_REP,s.blk),(.9,.9,.9));return
        n=[0.0,0.0];n[axis]=float(sign)
        p0=ppt(axis,c,a0,0);p1=ppt(axis,c,a1,0)
        us=[s.blk(p0.y) if axis==0 else p0.x,s.blk(p1.y) if axis==0 else p1.x]
        S.bead_ribbon(acc,[((p0.x,p0.y),n,n),((p1.x,p1.y),n,n)],z0,z1,us=us)
    def facade(s,f):
        axis,sign,cout,cin=s.FACADE[f]
        holes=[o.rect for o in s.ops_on(f)]
        span=(0.0,D) if f=='gable' else (0.0,PC)
        cover=[r for pk,rs in s.helper.extra_cover.items() if S.same_plane(pk,(axis,sign,cout)) for r in rs]
        if f=='gable':clad=(TG,ZU+BAND,D-TG,ZE);grid=GRID_G
        else:clad=(TL,ZU+BAND,PC-PIL,ZE);grid=GRID_L
        timber=s.timber and f=='drive'
        if s.north and f=='gable':
            # inside the attached garage; its garden wall stands 15 cm back from the garden facade, so the gable's
            # ground-floor strip beside it stays printed (it was an open slit: check_shell_leaks.py)
            cover=cover+[(GARAGE_U0,0.0,span[1],ZU)]
        bay=(8.90,0.0,PC-PIL,ZU) if timber else None             # cedar entrance bay round the front door
        # printed concrete everywhere outside the cladding zone (and the timber bay)
        base=[(span[0],0.0,span[1],ZE)]
        skip=holes+cover+[clad]+([bay] if bay else [])
        for (a0,z0,a1,z1) in rects_minus(base[0],skip):
            # split at the floor line so the ground AO / bead colour stays continuous per storey
            for za,zb in ((z0,min(z1,ZU)),(max(z0,ZU),z1)):
                if zb-za>1e-4:s.printed(axis,sign,cout,a0,a1,za,zb)
        # string course over the cladding zone (and above the timber bay)
        s.band(axis,sign,cout,clad[0],clad[2],ZU,ZU+BAND)
        if timber:
            s.cedar(axis,sign,cout,clad,holes,grid)
            s.cedar(axis,sign,cout,bay,holes,[bay[0],bay[2]],trims=False)
            s.band(axis,sign,cout,bay[0],bay[2],ZU-.10,ZU)
        else:
            s.panels(axis,sign,cout,clad,holes,grid,f)
        for o in s.ops_on(f):s.opening_art(o,axis,sign,cout,cin,f)
    def reveal_ring(s,axis,sign,c,R,d0,d1,holes,col,edges='lrbt'):
        """Strips round the rectangle R (along, z) from d0 to d1 behind the wall plane, facing into R: they close the
        step down to a recessed joint floor. Stretches of an edge that run along an opening are left to its reveals."""
        acc=s.acc['clad'];ua=1-axis;a0,z0,a1,z1=R;e=1e-4
        def strip(pa,pb,want):
            q=[ppt(axis,c-sign*d0,*pa),ppt(axis,c-sign*d0,*pb),ppt(axis,c-sign*d1,*pb),ppt(axis,c-sign*d1,*pa)]
            acc.poly(q,'clad',S.uv_box(2.4),col,want=want)
        for edge in edges:
            if edge in 'bt':
                z=z0 if edge=='b' else z1
                cuts=[(h[0],h[2]) for h in holes if h[1]<=z+e and h[3]>=z-e]
                for p,q in spans_minus(a0,a1,cuts):strip((p,z),(q,z),(0,0,1 if edge=='b' else -1))
            else:
                a=a0 if edge=='l' else a1
                cuts=[(h[1],h[3]) for h in holes if h[0]<=a+e and h[2]>=a-e]
                w=[0,0,0];w[ua]=1 if edge=='l' else -1
                for p,q in spans_minus(z0,z1,cuts):strip((a,p),(a,q),w)
    def joint_floor(s,axis,sign,c,R,holes,skip=(),edges='lrbt'):
        """The dark joint floor 9 mm behind a panel field (v2's C_JOINT plane, lost in the v3 rebuild): the 14 mm
        panel joints read as shadow lines again instead of slits through the wall (playtest 2026-10-13)."""
        col=mul(s.team['clad'],S.C_JOINT[0])
        for (a0,z0,a1,z1) in rects_minus(R,list(holes)+list(skip)):
            quad(s.acc['clad'],axis,sign,c-sign*JD,a0,a1,z0,z1,'clad',S.uv_box(2.4),col)
        s.reveal_ring(axis,sign,c,R,0.0,JD,holes,col,edges)
    def band(s,axis,sign,c,a0,a1,z0,z1,strip='sill_cream',d=.016):
        lo=ppt(axis,c,a0,z0);hi=ppt(axis,c+sign*d,a1,z1)
        S.box(s.acc['trim'],[min(p,q) for p,q in zip(lo,hi)],[max(p,q) for p,q in zip(lo,hi)],'trim',S.C_TRIM,S.trim_box_uv(strip,1 if axis==0 else 0),skip=((axis,-sign),))
    def panels(s,axis,sign,c,R,holes,grid,f):
        """Fibre-cement panels on the exact module: windows remove whole panel widths, so every joint lines up."""
        cols=[x for x in grid if R[0]-1e-6<=x<=R[2]+1e-6]
        if cols[0]>R[0]+1e-6:cols=[R[0]]+cols
        if cols[-1]<R[2]-1e-6:cols=cols+[R[2]]
        rows=sorted({R[1],R[3]}|{o[1] for o in holes if R[1]<o[1]<R[3]}|{o[3] for o in holes if R[1]<o[3]<R[3]})
        sills=[(o[0],o[2],o[1]) for o in holes if o[1]>R[1]]
        gone=[]
        for i in range(len(cols)-1):
            for j in range(len(rows)-1):
                cell=(cols[i],rows[j],cols[i+1],rows[j+1])
                if any(h[0]<(cell[0]+cell[2])/2<h[2] and h[1]<(cell[1]+cell[3])/2<h[3] for h in holes):continue
                g=.007;poly=S.rect_poly(cell[0]+g,cell[1]+g,cell[2]-g,cell[3]-g)
                if (f,i,j)==s.missing_panel:
                    # abandoned: a panel has come off, showing the dark membrane and two battens behind it
                    quad(s.acc['clad'],axis,sign,c-sign*.032,cell[0],cell[2],cell[1],cell[3],'paint',S.uv_box(1.0),S.C_DARK)
                    s.reveal_ring(axis,sign,c,cell,JD,.032,holes,mul(S.C_DARK,1.1));gone.append(cell)
                    for zz in (cell[1]+.35,cell[3]-.35):
                        lo=ppt(axis,c-sign*.032,cell[0],zz-.03);hi=ppt(axis,c-sign*.012,cell[2],zz+.03)
                        S.box(s.acc['clad'],[min(x,y) for x,y in zip(lo,hi)],[max(x,y) for x,y in zip(lo,hi)],'timber',(.8,.75,.7),S.uv_box(1.0),skip=((axis,-sign),))
                    continue
                jit=1.0+s.rng.uniform(-.05,.05);hue=(1+s.rng.uniform(-.02,.02),1.0,1+s.rng.uniform(-.025,.025))
                # weathering: panels under a window sill carry a darker run-off wash
                streak=.90 if any(a<=cell[0]+.01 and cell[2]<=b+.01 and abs(z-cell[3])<.02 for a,b,z in sills) else 1.0
                col=tuple(min(1.0,t*jit*h*streak) for t,h in zip(s.team['clad'],hue))
                S.bevel_panel(s.acc['clad'],(axis,sign,c),poly,'clad',col,S.uv_box(2.4,s.rng.random(),s.rng.random()*.3))
        # The gable's joint floor runs on behind the eave band, where the triangle's (gable_end) takes over.
        top=R[3]+(BAND if f=='gable' else 0.0)
        s.joint_floor(axis,sign,c,(R[0],R[1],R[2],top),holes,skip=gone,edges='lrb' if f=='gable' else 'lrbt')
    def cedar(s,axis,sign,c,R,holes,grid,trims=True):
        """Vertical cedar boards (the timber front): textured face on the wall plane, dark aluminium cover trims
        on every module joint (so the timber front keeps the same window grid as the panels opposite)."""
        rep=s.M['cedar']['repeat_m']
        for (a0,z0,a1,z1) in rects_minus(R,holes):
            quad(s.acc['clad'],axis,sign,c,a0,a1,z0,z1,'cedar',lambda pts,n:[((s.blk(p.y) if axis==0 else p.x)/rep,p.z/rep) for p in pts],(1,1,1))
        if not trims:return
        for x in grid:
            if not (R[0]-1e-6<=x<=R[2]+1e-6):continue
            for (a0,z0,a1,z1) in rects_minus((x-.022,R[1],x+.022,R[3]),holes):
                s.band(axis,sign,c,a0,a1,z0,z1,'window_frame_dark',.012)
        s.band(axis,sign,c,R[0],R[2],R[3]-.06,R[3],'flashing_dark',.014)
    # ------------------------------------------------------------------ openings art
    def opening_art(s,o,axis,sign,cout,cin,f):
        acc=s.acc['trim'];ua=1-axis
        lo_c,hi_c=sorted((cout,cin));cm=(cout+cin)/2
        # reveals through the wall thickness
        def rv(mn,mx,strip,along):S.box(acc,mn,mx,'trim',S.C_TRIM,S.trim_box_uv(strip,along))
        strip='door_frame_cream' if o.kind in ('door','patio') else 'window_surround_cream'
        for a,sg in ((o.a0,1),(o.a1,-1)):
            mn=[0,0,o.z0];mx=[0,0,o.z1];mn[axis],mx[axis]=lo_c,hi_c;mn[ua],mx[ua]=sorted((a,a+sg*.004))
            rv(mn,mx,strip,2)
        mn=[0,0,o.z1-.004];mx=[0,0,o.z1];mn[axis],mx[axis]=lo_c,hi_c;mn[ua],mx[ua]=o.a0,o.a1;rv(mn,mx,strip,ua)
        if o.z0>ZF+.01:
            mn=[0,0,o.z0];mx=[0,0,o.z0+.004];mn[axis],mx[axis]=lo_c,hi_c;mn[ua],mx[ua]=o.a0,o.a1;rv(mn,mx,'sill_cream',ua)
        else:
            mn=[0,0,o.z0];mx=[0,0,o.z0+.012];mn[axis],mx[axis]=lo_c,hi_c;mn[ua],mx[ua]=o.a0,o.a1;rv(mn,mx,'sill_cream',ua)
        # exterior surround: box frame on the upper floor, slimmer on the printed ground floor
        clad=o.floor=='UF' or o.kind=='door'
        fw=.16 if clad else .12;d=.05 if clad else .035
        timber=s.timber and f=='drive'
        sstrip='window_surround_cream'
        if o.kind in ('window',):
            s.band(axis,sign,cout,o.a0-fw,o.a0,o.z0,o.z1+fw,sstrip,d);s.band(axis,sign,cout,o.a1,o.a1+fw,o.z0,o.z1+fw,sstrip,d)
            s.band(axis,sign,cout,o.a0,o.a1,o.z1,o.z1+fw,sstrip,d)
            # projecting sill with a drip
            lo=ppt(axis,cout,o.a0-fw-.05,o.z0-.07);hi=ppt(axis,cout+sign*.065,o.a1+fw+.05,o.z0)
            S.box(acc,[min(p,q) for p,q in zip(lo,hi)],[max(p,q) for p,q in zip(lo,hi)],'trim',S.C_TRIM,S.trim_box_uv('sill_cream',ua))
        else:
            dfw=.13
            s.band(axis,sign,cout,o.a0-dfw,o.a0,o.z0,o.z1+dfw,'door_frame_cream',.03);s.band(axis,sign,cout,o.a1,o.a1+dfw,o.z0,o.z1+dfw,'door_frame_cream',.03)
            s.band(axis,sign,cout,o.a0-dfw,o.a1+dfw,o.z1,o.z1+dfw,'door_frame_cream',.03)
        # inner architrave on the room side
        sin=-sign
        if o.kind=='window':
            s.band(axis,sin,cin,o.a0-.07,o.a1+.07,o.z0-.06,o.z0,'sill_cream',.03)
        # frames, glass, shards, leaves
        if o.kind=='window':
            s.window(o,axis,cm)
            if o.role not in ('kitchen_window','bathroom_window') and s.rng.random()<.65:s.curtains(o,axis,cin,sin)
        elif o.kind=='patio':s.patio(o,axis,cm,cin,sin)
        else:s.door(o,axis,cin,sin,f)
    def window(s,o,axis,cm):
        """Slim dark frame at the wall centre, a mullion on 2.4 m windows, glass panes (with a player-blocking
        clip, since glass alone is bullet-only in the game) or a broken pane with shards left in the frame: the
        smashed windows are the vault routes the TDM layout asks for."""
        ua=1-axis;acc=s.acc['trim'];e=.045;d0,d1=cm-.035,cm+.035
        def fr(a,b,z0,z1,along):
            mn=[0,0,z0];mx=[0,0,z1];mn[axis],mx[axis]=d0,d1;mn[ua],mx[ua]=a,b
            S.box(acc,mn,mx,'trim',WHITE,S.trim_box_uv('window_frame_dark',along))
        fr(o.a0,o.a0+e,o.z0,o.z1,2);fr(o.a1-e,o.a1,o.z0,o.z1,2);fr(o.a0,o.a1,o.z1-e,o.z1,ua);fr(o.a0,o.a1,o.z0,o.z0+e,ua)
        panes=[(o.a0+e,o.a1-e)]
        if o.a1-o.a0>2.0:
            m=(o.a0+o.a1)/2;fr(m-.03,m+.03,o.z0,o.z1,2);panes=[(o.a0+e,m-.03),(m+.03,o.a1-e)]
        for k,(a,b) in enumerate(panes):
            z0,z1=o.z0+e,o.z1-e
            state=o.state if k==0 or o.state!='broken' else ('glass' if s.rng.random()<.4 else 'broken')
            if state in ('glass','frosted'):
                mat='frost' if state=='frosted' else 'wglass'
                mn=[0,0,z0];mx=[0,0,z1];mn[axis],mx[axis]=cm-.0075,cm+.0075;mn[ua],mx[ua]=a,b
                S.box(s.acc['glass'],mn,mx,mat,WHITE if state=='glass' else (.85,.88,.9),S.uv_box(1.5))
                s.solid('Glass_'+o.facade+'_'+o.floor+'_'+str(round(a,2)),mn,mx,'glass')
                s.solid('GlassClip_'+o.facade+'_'+o.floor+'_'+str(round(a,2)),mn,mx,'glass',kind='player_clip')
            else:
                s.shards(axis,cm,a,b,z0,z1)
        o.panes=panes
    def curtains(s,o,axis,cin,sin):
        """Pleated curtains on a rail inside the window; in an abandoned house one is often torn down or hangs
        from a single hook (a skewed panel)."""
        acc=s.acc['interior'];R=s.rng;fl=ZF if o.floor=='GF' else ZU
        z1=o.z1+.22;z0=max(fl+.02,o.z0-.30)
        cols=[srgb(222,214,196),srgb(184,196,190),srgb(206,170,150),srgb(150,162,180)]
        col=cols[R.randrange(len(cols))]
        room=s.room_at(*ppt(axis,cin+sin*.3,(o.a0+o.a1)/2,(o.z0+o.z1)/2))
        def fits(a):p=ppt(axis,cin+sin*.3,a,(o.z0+o.z1)/2);return s.room_at(p.x,p.y,p.z)==room
        ext0=.36 if fits(o.a0-.40) else .10;ext1=.36 if fits(o.a1+.40) else .10
        lo=ppt(axis,cin+sin*.15,o.a0-ext0-.02,z1);hi=ppt(axis,cin+sin*.17,o.a1+ext1+.02,z1+.03)
        S.box(acc,[min(x,y) for x,y in zip(lo,hi)],[max(x,y) for x,y in zip(lo,hi)],'metal',S.C_STEEL,S.uv_box(1.0))
        for side,(a,b) in enumerate(((o.a0-ext0,o.a0+.05),(o.a1-.05,o.a1+ext1))):
            fate=R.random()
            if fate<.18:continue                                      # torn down
            drop=R.uniform(.25,.9) if fate<.38 else 0.0              # hanging from one hook
            n=6;us=[a+(b-a)*k/n for k in range(n+1)]
            for k in range(n):
                da,db=(.11,.15) if k%2==0 else (.15,.11)
                za=z1-(drop*(1-(us[k]-a)/(b-a)) if side==0 else drop*((us[k]-a)/(b-a)));zb=z1-(drop*(1-(us[k+1]-a)/(b-a)) if side==0 else drop*((us[k+1]-a)/(b-a)))
                q=[ppt(axis,cin+sin*da,us[k],z0),ppt(axis,cin+sin*db,us[k+1],z0),ppt(axis,cin+sin*db,us[k+1],zb),ppt(axis,cin+sin*da,us[k],za)]
                want=[0,0,0];want[axis]=sin
                acc.poly(q,'fabric',S.uv_box(1.0),mul(col,.92 if k%2 else 1.0),want=want)
                acc.poly(list(reversed(q)),'fabric',S.uv_box(1.0),mul(col,.8))
    def shards(s,axis,cm,a,b,z0,z1):
        """Jagged glass left in a smashed pane: thin triangles from the frame edges (visual, bullets pass)."""
        R=s.rng;ua=1-axis
        def P(t,z):p=[0,0,z];p[axis]=cm;p[ua]=t;return V(p)
        for edge in range(4):
            n=R.randint(0,2)
            for k in range(n):
                if edge<2:
                    t=a if edge==0 else b;za=z0+R.uniform(0,z1-z0-.3);zb=za+R.uniform(.08,.22);tip=t+(1 if edge==0 else -1)*R.uniform(.04,.14)
                    pts=[P(t,za),P(t,zb),P(tip,(za+zb)/2+R.uniform(-.05,.05))]
                else:
                    z=z0 if edge==2 else z1;ta=a+R.uniform(0,max(.01,b-a-.3));tb=ta+R.uniform(.08,.25);tip=z+(1 if edge==2 else -1)*R.uniform(.04,.16)
                    pts=[P(ta,z),P(tb,z),P((ta+tb)/2+R.uniform(-.05,.05),tip)]
                want=[0,0,0];want[axis]=1
                s.acc['glass'].poly(pts,'shard',S.uv_box(1.0),WHITE,want=want)
                s.acc['glass'].poly(list(reversed(pts)),'shard',S.uv_box(1.0),WHITE)
    def patio(s,o,axis,cm,cin,sin):
        """Sliding patio doors: one leaf slid open behind the fixed leaf (1.2 m clear), the fixed leaf's glass
        smashed in some homes so the full 2.4 m becomes a vault-free gap."""
        ua=1-axis;acc=s.acc['trim'];e=.05;m=(o.a0+o.a1)/2
        def fr(a,b,z0,z1,along,off=0.0):
            mn=[0,0,z0];mx=[0,0,z1];mn[axis],mx[axis]=cm-.035+off,cm+.035+off;mn[ua],mx[ua]=a,b
            S.box(acc,mn,mx,'trim',WHITE,S.trim_box_uv('window_frame_dark',along))
        fr(o.a0,o.a0+e,o.z0,o.z1,2);fr(o.a1-e,o.a1,o.z0,o.z1,2);fr(o.a0,o.a1,o.z1-e,o.z1,ua);fr(o.a0,o.a1,o.z0,o.z0+.03,ua)
        fixed_broken=s.rng.random()<.5
        fixed=(o.a0+e,m) ;fr(m,m+.05,o.z0,o.z1,2)
        if fixed_broken:s.shards(axis,cm,fixed[0],fixed[1],o.z0+.05,o.z1-e)
        else:
            mn=[0,0,o.z0+.03];mx=[0,0,o.z1-e];mn[axis],mx[axis]=cm-.0075,cm+.0075;mn[ua],mx[ua]=fixed
            S.box(s.acc['glass'],mn,mx,'wglass',WHITE,S.uv_box(1.5))
            s.solid('PatioGlass',mn,mx,'glass');s.solid('PatioGlassClip',mn,mx,'glass',kind='player_clip')
        # the sliding leaf parked over the fixed one, 9 cm toward the room
        off=sin*.09
        fr(o.a0+.02,o.a0+.08,o.z0+.02,o.z1-.02,2,off);fr(m-.02,m+.04,o.z0+.02,o.z1-.02,2,off)
        fr(o.a0+.02,m+.04,o.z1-.08,o.z1-.02,ua,off);fr(o.a0+.02,m+.04,o.z0+.02,o.z0+.08,ua,off)
        mn=[0,0,o.z0+.08];mx=[0,0,o.z1-.08];mn[axis],mx[axis]=cm+off-.006,cm+off+.006;mn[ua],mx[ua]=o.a0+.08,m-.02
        S.box(s.acc['glass'],mn,mx,'wglass',WHITE,S.uv_box(1.5))
        o.clear_width=o.a1-m-e;o.fixed_broken=fixed_broken
    def door(s,o,axis,cin,sin,f):
        """Door leaves left open against the inside wall face (2.5 cm, no collision); a few kicked in on the floor."""
        ua=1-axis;acc=s.acc['doors'];lw=o.a1-o.a0-.02;h=o.z1-o.z0-.02
        col=s.team['door'] if o.role=='front_door' else S.C_INT_WHITE
        kicked=o.role=='front_door' and s.rng.random()<.35
        if kicked:
            # leaf lies flat in the hall, a little skewed
            cx=(o.a0+o.a1)/2;pts=[]
            c=[0,0,0];c[axis]=cin+sin*1.4;c[ua]=cx
            ang=math.radians(s.rng.uniform(-14,14));du=[math.cos(ang),math.sin(ang)];dv=[-math.sin(ang),math.cos(ang)]
            def P(x,y,z):
                p=[0,0,z];p[axis]=c[axis]+du[0]*x+dv[0]*y;p[ua]=c[ua]+du[1]*x+dv[1]*y;return V(p)
            top=[P(-h/2,-lw/2,ZF+.045),P(h/2,-lw/2,ZF+.045),P(h/2,lw/2,ZF+.045),P(-h/2,lw/2,ZF+.045)]
            acc.poly(top,'paint',S.uv_box(1.0),col,want=(0,0,1))
            for i in range(4):
                a,b=top[i],top[(i+1)%4];acc.poly([V((a.x,a.y,ZF)),V((b.x,b.y,ZF)),b,a],'paint',S.uv_box(1.0),mul(col,.8),want=((a+b)/2-sum(top,V())/4))
            o.leaf='kicked_in';return
        # swing the leaf to the side that has free wall: hinge on a1 for driveway/garden doors, on a0 otherwise
        hinge_hi=o.role in ('front_door','garage_deck_door')
        a,b=(o.a1+.01,o.a1+.01+lw) if hinge_hi else (o.a0-.01-lw,o.a0-.01)
        lo=ppt(axis,cin,a,o.z0+.01);hi=ppt(axis,cin+sin*.04,b,o.z0+.01+h)
        S.box(acc,[min(p,q) for p,q in zip(lo,hi)],[max(p,q) for p,q in zip(lo,hi)],'paint',col,S.uv_box(1.0),skip=((axis,-sin),))
        fe=b-.1 if hinge_hi else a+.1
        lo=ppt(axis,cin+sin*.04,fe-.012,o.z0+1.0);hi=ppt(axis,cin+sin*.055,fe+.012,o.z0+1.12)
        S.box(acc,[min(p,q) for p,q in zip(lo,hi)],[max(p,q) for p,q in zip(lo,hi)],'metal',S.C_STEEL,S.uv_box(1.0))
        o.leaf='open_against_wall'
    # ------------------------------------------------------------------ interior
    def room_at(s,u,v,z):
        rooms=GF_ROOMS if z<ZU-.05 else s.rooms_uf
        for name,r in rooms.items():
            if inside(r,u,v,.02):return name
        return None
    def room_cuts(s,axis,sign,c,z):
        """Where the rooms in front of a wall start and end along it (its partitions), at height z."""
        rooms=GF_ROOMS if z<ZU-.05 else s.rooms_uf;k=1-axis;out=set()
        for r in rooms.values():
            lo,hi=(r[0],r[2]) if axis==0 else (r[1],r[3])          # the room's extent across the wall
            if lo-.06<=c+sign*.05<=hi+.06:out|={r[k],r[k+2]}
        return out
    def iface(s,axis,sign,c,a0,a1,z0,z1,holes):
        """Interior wall face, painted per room (sampled 5 cm in front of it), skirting along the floor. Each strip is
        cut where the rooms in front of it change: a strip under a row of windows that ran across two rooms had its
        sample point on the partition between them and was dropped, so the upper floor's outer walls were open
        under the sills and over the window heads (playtest 2026-10-13, check_shell_leaks.py)."""
        pieces=[]
        for (p0,q0,p1,q1) in rects_minus((a0,z0,a1,z1),holes):
            cuts=sorted(x for x in s.room_cuts(axis,sign,c,(q0+q1)/2) if p0+1e-4<x<p1-1e-4)
            edges=[p0]+cuts+[p1]
            pieces+=[(edges[i],q0,edges[i+1],q1) for i in range(len(edges)-1)]
        for (p0,q0,p1,q1) in pieces:
            mid=ppt(axis,c+sign*.05,(p0+p1)/2,(q0+q1)/2);room=s.room_at(mid.x,mid.y,mid.z)
            if room is None:continue
            col=s.paint.get(room,(1,1,1))
            mat='tile' if room in ('bath','ensuite') and q1<=(ZU+1.5 if q0>=ZU-.01 else 1.5)+.01 else 'wall'
            if room in ('bath','ensuite') and q0>=ZU-.01 and q1>ZU+1.5:
                quad(s.acc['interior'],axis,sign,c,p0,p1,q0,ZU+1.5,'tile',uvw(s.M['tile']['repeat_m'],s.blk),(.92,.94,.95))
                quad(s.acc['interior'],axis,sign,c,p0,p1,ZU+1.5,q1,'wall',uvw(s.M['wall']['repeat_m'],s.blk),col)
                continue
            quad(s.acc['interior'],axis,sign,c,p0,p1,q0,q1,mat,uvw(s.M[mat]['repeat_m'],s.blk),col if mat=='wall' else (.92,.94,.95))
            for zf in (ZF,ZU):
                if abs(q0-zf)<.02 and room not in ('bath','ensuite') and p1-p0>.05:
                    lo=ppt(axis,c,p0,zf);hi=ppt(axis,c+sign*.014,p1,zf+.09)
                    S.box(s.acc['interior'],[min(x,y) for x,y in zip(lo,hi)],[max(x,y) for x,y in zip(lo,hi)],'paint',S.C_INT_WHITE,S.uv_box(1.0),skip=((axis,-sign),(2,-1)))
    def interior(s):
        hz=lambda a,b,h=IDOOR_HEAD:(a,ZF,b,ZF+h)
        uz=lambda a,b:(a,ZU,b,UDOOR_HEAD)
        # inner faces of the outer walls and the party wall, both storeys (wall heights: floor to ceiling)
        for f,(axis,sign,cout,cin) in s.FACADE.items():
            holes=[o.rect for o in s.ops_on(f)]
            a0,a1=(TO,D-TO) if f=='gable' else (TO,PC-.15)
            for z0,z1 in ((ZF,ZS),(ZU,ZC)):
                s.iface(axis,-sign,cin,a0,a1,z0,z1,holes)
        for z0,z1 in ((ZF,ZS),(ZU,ZC)):s.iface(1,-1,PC-.15,TO,D-TO,z0,z1,[])
        # partitions, both faces
        parts=[(0,4.82,4.94,TO,PC-.15,ZF,ZS,[hz(2.6,4.6),hz(9.25,10.35)]),(1,8.78,8.90,4.94,D-TO,ZF,ZS,[hz(8.0,9.1)]),
               (0,3.23,3.35,TO,PC-.15,ZU,ZC,[uz(4.75,5.85),uz(9.6,10.7)]),(0,4.55,4.67,TO,8.90,ZU,ZC,[uz(6.6,7.7)]+([] if s.north else [uz(2.0,3.0)])),
               (1,8.78,8.90,4.55,D-TO,ZU,ZC,[]),(0,8.20,8.32,8.90,PC-.15,ZU,ZC,[uz(9.1,10.2)]),(1,6.08,6.20,TO,3.23,ZU,ZC,[])]
        if not s.north:parts.append((1,4.48,4.60,3.35,4.55,ZU,ZC,[]))
        for axis,c0,c1,a0,a1,z0,z1,holes in parts:
            s.iface(axis,-1,c0,a0,a1,z0,z1,holes);s.iface(axis,1,c1,a0,a1,z0,z1,holes)
            # reveals of partition doors and their thresholds
            for (h0,hz0,h1,hz1) in holes:
                for a,sg in ((h0,1),(h1,-1)):
                    mn=[0,0,hz0];mx=[0,0,hz1];mn[axis],mx[axis]=c0,c1;mn[1-axis],mx[1-axis]=sorted((a,a+sg*.003))
                    S.box(s.acc['interior'],mn,mx,'trim',S.C_TRIM,S.trim_box_uv('door_frame_cream',2))
                mn=[0,0,hz1-.003];mx=[0,0,hz1];mn[axis],mx[axis]=c0,c1;mn[1-axis],mx[1-axis]=h0,h1
                S.box(s.acc['interior'],mn,mx,'trim',S.C_TRIM,S.trim_box_uv('door_frame_cream',1-axis))
                mn=[0,0,hz0];mx=[0,0,hz0+.006];mn[axis],mx[axis]=c0,c1;mn[1-axis],mx[1-axis]=h0,h1
                S.box(s.acc['interior'],mn,mx,'floor',(1,1,1),uvw(2.0,s.blk),skip=((2,-1),))
                for es,cc in ((-1,c0),(1,c1)):
                    for a,b in ((h0-.07,h0),(h1,h1+.07)):s.band(axis,es,cc,a,b,hz0,hz1+.07,'door_frame_cream',.012)
                    s.band(axis,es,cc,h0,h1,hz1,hz1+.07,'door_frame_cream',.012)
                # interior door leaf left open flat on the wall (some taken off for firewood: none)
                if s.rng.random()<.7:
                    lw=h1-h0-.03;sd=1 if s.rng.random()<.5 else -1;cc=c1 if sd>0 else c0
                    a,b=(h1+.01,h1+.01+lw)
                    if b>a1-.05:a,b=(h0-.01-lw,h0-.01)
                    if a>a0+.05:
                        lo=ppt(axis,cc,a,hz0+.01);hi=ppt(axis,cc+sd*.035,b,hz1-.01)
                        S.box(s.acc['doors'],[min(x,y) for x,y in zip(lo,hi)],[max(x,y) for x,y in zip(lo,hi)],'paint',S.C_INT_WHITE,S.uv_box(1.0),skip=((axis,-sd),))
        # floors and ceilings per room
        for floor,rooms,zf,zc in (('GF',GF_ROOMS,ZF,ZS),('UF',s.rooms_uf,ZU,ZC)):
            for name,r in rooms.items():
                holes=[(STAIR_U0,STAIR_V0,VOID_U1,PC-.15)] if floor=='UF' else []
                for (u0,v0,u1,v1) in rects_minus(r,holes):
                    mat=FLOOR_MAT.get(name,'floor')
                    hquad(s.acc['interior'],u0,v0,u1,v1,zf,mat,uvw(s.M[mat]['repeat_m'],s.blk),(1,1,1))
                ceil=[(STAIR_U0,STAIR_V0,VOID_U1,PC-.15)] if floor=='GF' else []
                for (u0,v0,u1,v1) in rects_minus(r,ceil):
                    hquad(s.acc['interior'],u0,v0,u1,v1,zc,'wall',uvw(2.0,s.blk),mul(s.paint['hall'],1.1),up=False)
                # lighting: pendant fixtures (with a real light) in the lived rooms, flush discs in the rest
                cu,cv=(r[0]+r[2])/2,(r[1]+r[3])/2
                if name=='landing':cu,cv=4.2,9.7
                if name in PENDANTS:
                    for pu,pv in PENDANTS[name]:s.pendant(pu,pv,zc,name)
                    continue
                lit=s.rng.random()<.6
                pts=[V((cu+.2*math.cos(math.radians(a)),cv+.2*math.sin(math.radians(a)),zc-.012)) for a in range(0,360,30)]
                s.acc['interior'].poly(pts,'lamp' if lit else 'paint',S.uv_box(1.0),WHITE if lit else S.C_DARK,want=(0,0,-1))
        # rugs (worn, flush on the floor) and a floor lamp in the living room
        for (u0,v0,u1,v1,z,room) in ((6.0,3.2,8.15,6.0,ZF,'living'),(5.5,5.6,8.9,8.4,ZU,'master'),(.7,1.0,2.9,3.6,ZU,'bed2')):
            S.box(s.acc['interior'],(u0,v0,z),(u1,v1,z+.012),'fabric',mul(s.team['rug'],.9),S.uv_box(1.0),skip=((2,-1),))
            S.box(s.acc['interior'],(u0+.12,v0+.12,z+.012),(u1-.12,v1-.12,z+.0135),'fabric',mul(s.team['rug'],.7),S.uv_box(1.0),skip=((2,-1),))
        s.floor_lamp(9.62,8.38,ZF)
        # stair-well edge faces
        # slab edges round the stair well, facing into the well
        quad(s.acc['interior'],1,1,STAIR_V0,STAIR_U0,VOID_U1,ZS,ZU,'trim',S.uv_trim('sill_cream',0,2,ZS,ZU-ZS))
        quad(s.acc['interior'],0,-1,VOID_U1,STAIR_V0,PC-.15,ZS,ZU,'trim',S.uv_trim('sill_cream',1,2,ZS,ZU-ZS))
        # ... and the two sides the well lacked (playtest 2026-10-13: from the stair the landing floor looked paper-thin
        # with the kitchen showing under it): the stair's top end, the last riser up to the landing's slab edge, and
        # the party wall between the two floors, which the room faces above and below leave out.
        quad(s.acc['interior'],0,1,STAIR_U0,STAIR_V0,PC-.15,ZS,ZU,'paint',S.uv_box(1.0),S.C_INT_WHITE)
        quad(s.acc['interior'],1,-1,PC-.15,STAIR_U0,VOID_U1,ZS,ZU,'wall',uvw(s.M['wall']['repeat_m'],s.blk),s.paint['hall'])
        s.radiators()
    def light(s,u,v,z,watts,room):
        """A real point light (exported as KHR_lights_punctual, RAW units: W -> cd). Warm, short range, no shadows
        in the game; it makes the rooms read lived-in from outside and in the review renders."""
        s.lights.append(dict(u=u,v=v,z=z,watts=watts,room=room))
    def pendant(s,u,v,zc,room):
        acc=s.acc['interior'];shade=mul(s.team['cushion'],1.0) if room in ('living','master') else srgb(224,220,206)
        drop=.62 if zc>ZU else .70;zt=zc-drop;zb=zt-.26;n=12;r0,r1=.07,.21
        S.box(acc,(u-.006,v-.006,zt),(u+.006,v+.006,zc),'metal',S.C_DARK,S.uv_box(1.0))
        S.box(acc,(u-.05,v-.05,zc-.02),(u+.05,v+.05,zc),'paint',S.C_INT_WHITE,S.uv_box(1.0))
        ring=lambda r,z:[V((u+r*math.cos(2*math.pi*k/n),v+r*math.sin(2*math.pi*k/n),z)) for k in range(n)]
        top,bot=ring(r0,zt),ring(r1,zb)
        for k in range(n):
            a,b=k,(k+1)%n;q=[bot[a],bot[b],top[b],top[a]];mid=(bot[a]+bot[b])/2-V((u,v,(zt+zb)/2))
            acc.poly(q,'paint',S.uv_box(1.0),shade,want=mid)
            acc.poly(list(reversed(q)),'lamp',S.uv_box(1.0),WHITE)
        acc.poly(list(reversed(top)),'paint',S.uv_box(1.0),shade,want=(0,0,1))
        S.box(acc,(u-.035,v-.035,zb+.04),(u+.035,v+.035,zt-.02),'lamp',WHITE,S.uv_box(1.0))
        # one real light per lived room (the second dining pendant and the bedrooms are fixtures only): 24 in all
        if room in ('living','hall','landing','master') or (room=='kitchen' and not any(l['room']=='kitchen' for l in s.lights)):
            s.light(u,v,zb+.06,60 if room in ('living','kitchen','landing') else 40,room)
    def floor_lamp(s,u,v,z):
        acc=s.acc['interior']
        S.box(acc,(u-.16,v-.16,z),(u+.16,v+.16,z+.03),'metal',S.C_DARK,S.uv_box(1.0))
        S.box(acc,(u-.012,v-.012,z+.03),(u+.012,v+.012,z+1.42),'metal',S.C_STEEL,S.uv_box(1.0))
        n=12;ring=lambda r,zz:[V((u+r*math.cos(2*math.pi*k/n),v+r*math.sin(2*math.pi*k/n),zz)) for k in range(n)]
        lo,hi=ring(.23,z+1.30),ring(.17,z+1.62)
        for k in range(n):
            a,b=k,(k+1)%n;q=[lo[a],lo[b],hi[b],hi[a]];mid=(lo[a]+lo[b])/2-V((u,v,z+1.46))
            acc.poly(q,'fabric',S.uv_box(1.0),srgb(230,210,172),want=mid);acc.poly(list(reversed(q)),'lamp',S.uv_box(1.0),WHITE)
        s.solid('FloorLamp',(u-.16,v-.16,z),(u+.16,v+.16,z+1.62),'sheet_metal',walkable=False)
        s.light(u,v,z+1.45,35,'living')
    def radiators(s):
        """Panel radiators under the windows, on the room side of the wall."""
        for o in s.ops:
            if o.kind!='window' or o.role in ('kitchen_window','bathroom_window'):continue
            axis,sign,cout,cin=s.FACADE[o.facade];sin=-sign;fl=ZF if o.floor=='GF' else ZU
            a0,a1=o.a0+.15,o.a1-.15;z0,z1=fl+.15,fl+.70
            if z1>o.z0-.08:z1=o.z0-.08
            lo=ppt(axis,cin+sin*.03,a0,z0);hi=ppt(axis,cin+sin*.10,a1,z1)
            S.box(s.acc['interior'],[min(x,y) for x,y in zip(lo,hi)],[max(x,y) for x,y in zip(lo,hi)],'paint',S.C_INT_WHITE,S.uv_box(1.0))
            for k in range(int((a1-a0)/.06)):
                a=a0+.03+k*.06;lo=ppt(axis,cin+sin*.10,a,z0+.03);hi=ppt(axis,cin+sin*.104,a+.012,z1-.03)
                S.box(s.acc['interior'],[min(x,y) for x,y in zip(lo,hi)],[max(x,y) for x,y in zip(lo,hi)],'paint',mul(S.C_INT_WHITE,.85),S.uv_box(1.0),skip=((axis,-sin),))
            s.solid('Radiator_'+o.facade+'_'+o.floor+'_'+str(o.a0),[min(x,y) for x,y in zip(ppt(axis,cin+sin*.03,a0,z0),ppt(axis,cin+sin*.10,a1,z1))],[max(x,y) for x,y in zip(ppt(axis,cin+sin*.03,a0,z0),ppt(axis,cin+sin*.10,a1,z1))],'sheet_metal')
    # ------------------------------------------------------------------ stair
    def stair(s):
        acc=s.acc['stair'];v0,v1=STAIR_V0,PC-.15;n=18;run=STAIR_U1-STAIR_U0;g=run/n;h=(ZU-ZF)/n
        top=lambda u:ZF+(ZU-ZF)*(STAIR_U1-u)/run
        for k in range(1,n):
            ua=STAIR_U1-(k+1)*g;ub=STAIR_U1-k*g;zt=ZF+k*h
            S.box(acc,(ua,v0+.04,zt-.04),(ub+.02,v1,zt),'floor',(.95,.93,.9),uvw(2.0,s.blk),skip=((1,1),))
            S.box(acc,(ub+.004,v0+.04,zt-h),(ub+.005,v1,zt-.04),'paint',S.C_INT_WHITE,S.uv_box(1.0),skip=((1,1),(2,1),(2,-1),(0,-1)))
        # closed side: plaster panel under the stringer with a small cupboard door; white stringer on top
        pts=[V((STAIR_U1,v0,ZF)),V((STAIR_U0,v0,ZF)),V((STAIR_U0,v0,ZS))]
        acc.poly(pts,'wall',uvw(2.0,s.blk),s.paint['hall'],want=(0,-1,0))
        acc.poly([V((STAIR_U1,v0,ZF)),V((STAIR_U0,v0,ZS)),V((STAIR_U0,v0,ZU)),V((STAIR_U1,v0,ZF+.2))],'paint',S.uv_box(1.0),S.C_INT_WHITE,want=(0,-1,0))
        s.band(1,-1,v0,5.3,6.1,ZF+.05,ZF+1.3,'door_frame_cream',.012)
        # handrail on spindles along the open side, and round the landing well
        for k in range(0,n,2):
            u=STAIR_U1-(k+.5)*g;zb=top(u)
            S.box(acc,(u-.02,v0-.045,zb),(u+.02,v0-.005,zb+.9),'paint',S.C_INT_WHITE,S.uv_box(1.0))
        ra,rb=STAIR_U1-.25,STAIR_U0+.05
        q=[V((ra,v0-.055,top(ra)+.88)),V((rb,v0-.055,top(rb)+.88)),V((rb,v0+.005,top(rb)+.88)),V((ra,v0+.005,top(ra)+.88))]
        for dz,want in ((.05,(0,0,1)),(0,(0,0,-1))):
            acc.poly([p+V((0,0,dz)) for p in q],'floor',uvw(2.0,s.blk),(.85,.8,.75),want=want)
        for y,want in ((v0-.055,(0,-1,0)),(v0+.005,(0,1,0))):
            acc.poly([V((ra,y,top(ra)+.88)),V((rb,y,top(rb)+.88)),V((rb,y,top(rb)+.93)),V((ra,y,top(ra)+.93))],'floor',uvw(2.0,s.blk),(.85,.8,.75),want=want)
        # landing balustrade
        S.box(acc,(STAIR_U0,v0-.06,ZU+.95),(VOID_U1,v0,ZU+1.0),'floor',(.85,.8,.75),uvw(2.0,s.blk))
        u=STAIR_U0+.08
        while u<VOID_U1-.05:
            S.box(acc,(u-.02,v0-.05,ZU),(u+.02,v0-.01,ZU+.95),'paint',S.C_INT_WHITE,S.uv_box(1.0));u+=.14
    # ------------------------------------------------------------------ kitchen and bathroom (fixed fittings)
    def kitchen(s):
        """Fitted L-kitchen on the 60 cm grid from kitchens.json (user playtest note 2026-10-11): base units flush to
        the wall under one continuous worktop, recessed plinth, end panels, wall units 0.54 m above the worktop on the
        same rhythm, a tall fridge housing level with the wall units, a real sink basin and a hob with its hood.
        Module types mapped in kitchens.json 'props', or covered by this home's furniture set (kitchens.json 'sets' and
        the set's kitchen_modules.json), leave their slot to a library prop; only unmapped modules are baked."""
        acc=s.acc['kitchen'];K=KITCHEN;B=K['base'];W_=K['wall'];FR='kitfront';FC=WHITE
        setid=K.get('sets',{}).get('by_home',{}).get(s.id)
        def kmap(typ):
            m=K['props'].get(typ)
            if m:return m
            spec=KIT_MODULES.get(typ)
            if setid and spec and spec.get(setid) in KIT_CATALOG:
                return dict(prop_id=spec[setid],lootable=typ in K['sets'].get('lootable_types',[]),keeps_worktop=False,z_offset=spec.get('z_offset_m',0.0))
            return None
        def merged(iv):
            out=[]
            for a0,a1 in sorted(iv):
                if out and a0-out[-1][1]<1e-6:out[-1]=(out[-1][0],max(out[-1][1],a1))
                else:out.append((a0,a1))
            return out
        s.kitchen_set=setid
        dep,ft=B['depth_m'],B['front_m'];zf0,zf1=ZF+B['front_bottom_m'],ZF+B['front_top_m'];zp=ZF+B['plinth_m']
        wt=ZF+B['worktop_top_m'];wb=wt-B['worktop_thick_m'];wd=B['worktop_depth_m'];zt=ZF+K['tall']['height_m']
        zw0=wt+W_['gap_above_worktop_m'];zw1=zw0+W_['height_m'];wdep=W_['depth_m'];wft=W_['front_m']
        s.kitchen_slots=[];uvb=S.uv_box(1.0)
        def frame(run):
            """(along a, distance from the back wall d) -> home (u, v); front normal in the home frame."""
            if run['wall']=='party':return (lambda a,d:(a,PC-.15-d)),(0,-1)
            return (lambda a,d:(TO+d,a)),(1,0)
        for run in K['runs']:
            P,nrm=frame(run);sg=run['direction']
            def bx(a0,a1,d0,d1,z0,z1,mat,col,uv=uvb,P=P,skip=()):
                (u0,v0),(u1,v1)=P(a0,d0),P(a1,d1);S.box(acc,(min(u0,u1),min(v0,v1),z0),(max(u0,u1),max(v0,v1),z1),mat,col,uv,skip=skip)
            def col_box(name,a0,a1,d0,d1,z0,z1,phys,P=P):
                (u0,v0),(u1,v1)=P(a0,d0),P(a1,d1);s.solid(name,(min(u0,u1),min(v0,v1),z0),(max(u0,u1),max(v0,v1),z1),phys)
            def handle(a,z,vertical=False,P=P):
                if vertical:bx(a-.006,a+.006,dep+ft,dep+ft+.022,z-.08,z+.08,'metal',S.C_STEEL)
                else:bx(a-.08,a+.08,dep+ft,dep+ft+.022,z-.006,z+.006,'metal',S.C_STEEL)
            def fronts(a0,a1,z0,z1):bx(a0+.003,a1-.003,dep+.001,dep+ft,z0,z1,FR,FC)
            # -- slots along the run
            a=run['start_m'];slots=[]
            for typ,w in run['modules']:
                a0,a1=(a,a+w) if sg>0 else (a-w,a);slots.append((typ,a0,a1));a+=sg*w
            base_end=[x for x in slots if x[0] not in ('tall_fridge','end_panel')]
            A0,A1=min(x[1] for x in base_end),max(x[2] for x in base_end)
            # worktop (continuous, 2 cm front overhang; the sink module cuts a basin hole), plinth along all base units
            cuts=[(x[1]+.04,x[2]-.04) for x in slots if x[0]=='sink' and not kmap('sink')]
            spans=merged([(x[1],x[2]) for x in base_end if not kmap(x[0]) or kmap(x[0]).get('keeps_worktop')])
            for c0,c1 in cuts:
                new=[]
                for sp in spans:new+=[(sp[0],c0),(c1,sp[1])] if sp[0]<c0 and c1<sp[1] else [sp]
                spans=new
            ext=.0 if run['wall']=='party' else .02
            for sp in spans:
                lo=sp[0]-(ext if abs(sp[0]-A0)<1e-6 and sg<0 else 0);hi=sp[1]
                if run['wall']=='garden':hi=min(hi,PC-.15-wd)   # meets the party run's worktop front edge, no overlap
                bx(lo,hi,0,wd,wb,wt,'worktop',(1,1,1),uvw(1.0,s.blk))
            for c0,c1 in cuts:
                bx(c0,c1,0,.10,wb,wt,'worktop',(1,1,1),uvw(1.0,s.blk));bx(c0,c1,.52,wd,wb,wt,'worktop',(1,1,1),uvw(1.0,s.blk))
            for p0,p1 in merged([(x[1],x[2]) for x in base_end if not kmap(x[0])]):   # plinth under baked units only
                bx(p0,p1,0,dep-B['plinth_recess_m'],ZF,zp,'paint',S.C_DARK)
            for k,(typ,a0,a1) in enumerate(slots):
                mapped=kmap(typ);cu,cv=P((a0+a1)/2,dep/2)
                s.kitchen_slots.append(dict(run=run['id'],index=k,type=typ,width_m=round(a1-a0,4),u=cu,v=cv,face=nrm,z=ZF,
                                            baked=not mapped,prop_id=mapped['prop_id'] if mapped else None))
                if mapped:
                    s.furniture.append(dict(prop_id=mapped['prop_id'],u=cu,v=cv,z=ZF,face=nrm,lootable=mapped.get('lootable',False),kitchen_slot=run['id']+'_'+str(k)))
                    continue
                if typ=='end_panel':
                    bx(a0,a1,0,dep+ft,ZF,wb,FR,FC);continue
                if typ=='filler':
                    bx(a0,a1,0,dep+ft-.004,zp,wb,FR,FC);continue
                if typ=='tall_fridge':
                    bx(a0,a1,0,dep,zp,zt,FR,FC);bx(a0,a1,0,dep-B['plinth_recess_m'],ZF,zp,'paint',S.C_DARK)
                    fronts(a0,a1,zf0,ZF+.86);fronts(a0,a1,ZF+.875,zt-.006)
                    handle(a0+.05,ZF+.72,True);handle(a0+.05,ZF+1.05,True)
                    col_box('Kitchen_Tall_'+run['id'],a0,a1,0,dep+ft,0,zt,'sheet_metal');continue
                # carcass behind the fronts, from the plinth to the worktop (open-topped under the sink cut)
                bx(a0,a1,0,dep,zp,wb,FR,mul(FC,.92),skip=((2,1),) if typ=='sink' else ())
                if typ in ('base_door','base_narrow','corner_blind'):
                    fronts(a0,a1,zf0,zf1)
                    if typ!='corner_blind':handle(a1-.05 if (k%2==0)==(sg>0) else a0+.05,zf1-.10,True)
                elif typ=='base_drawers':
                    for z0,z1 in B['drawer_bands_m']:fronts(a0,a1,ZF+z0,ZF+z1);handle((a0+a1)/2,ZF+z1-.07)
                elif typ=='dishwasher':
                    fronts(a0,a1,zf0,zf1);handle((a0+a1)/2,zf1-.05)
                    bx(a0+.01,a1-.01,dep+ft,dep+ft+.002,zf1-.02,zf1-.005,'dark',(1,1,1))
                elif typ=='sink':
                    m=(a0+a1)/2;fronts(a0,m-.0015,zf0,zf1);fronts(m+.0015,a1,zf0,zf1);handle(m-.05,zf1-.10,True);handle(m+.05,zf1-.10,True)
                    # basin: inward-facing steel walls and floor under the worktop cut, a thin rim, a tap at the back
                    c0,c1=a0+.04,a1-.04;d0,d1=.10,.52;zb=wt-.20
                    (u0,v0),(u1,v1)=P(c0,d0),P(c1,d1);U0,U1,V0,V1=min(u0,u1),max(u0,u1),min(v0,v1),max(v0,v1);cx,cy=(U0+U1)/2,(V0+V1)/2
                    for q in ([V((U0,V0,zb)),V((U1,V0,zb)),V((U1,V0,wt)),V((U0,V0,wt))],[V((U1,V0,zb)),V((U1,V1,zb)),V((U1,V1,wt)),V((U1,V0,wt))],
                              [V((U1,V1,zb)),V((U0,V1,zb)),V((U0,V1,wt)),V((U1,V1,wt))],[V((U0,V1,zb)),V((U0,V0,zb)),V((U0,V0,wt)),V((U0,V1,wt))]):
                        mid=(q[0]+q[1])/2;acc.poly(q,'steelbright',uvb,(.85,.85,.85),want=V((cx,cy,mid.z))-mid)
                    hquad(acc,U0,V0,U1,V1,zb,'steelbright',uvb,(.6,.6,.6))
                    for e0,e1,f0,f1 in ((c0-.02,c1+.02,d0-.02,d0),(c0-.02,c1+.02,d1,d1+.02),(c0-.02,c0,d0,d1),(c1,c1+.02,d0,d1)):bx(e0,e1,f0,f1,wt,wt+.004,'steelbright',(1,1,1))
                    t=(c0+c1)/2;bx(t-.015,t+.015,.035,.065,wt,wt+.30,'steelbright',(1,1,1));bx(t-.012,t+.012,.035,.24,wt+.27,wt+.30,'steelbright',(1,1,1))
                elif typ=='hob':
                    fronts(a0,a1,zf0,ZF+.21)
                    bx(a0+.003,a1-.003,dep+.001,dep+ft,ZF+.22,ZF+.79,'steelbright',(.75,.75,.75))
                    bx(a0+.08,a1-.08,dep+ft,dep+ft+.003,ZF+.34,ZF+.66,'dark',(1,1,1))
                    handle((a0+a1)/2,ZF+.74);bx(a0+.003,a1-.003,dep+.001,dep+ft,ZF+.80,zf1,'dark',(1,1,1))
                    handle((a0+a1)/2,ZF+.15)
                    bx(a0+.03,a1-.03,.06,.56,wt,wt+.006,'dark',(1,1,1))
                    for da,dd,r in ((.15,.18,.09),(.45,.18,.07),(.15,.44,.07),(.45,.44,.09)):
                        (ru,rv)=P(a0+da,dd);ring=[V((ru+r*math.cos(2*math.pi*j/16),rv+r*math.sin(2*math.pi*j/16),wt+.0075)) for j in range(16)]
                        acc.poly(ring,'steelbright',uvb,(.35,.35,.35),want=(0,0,1))
            # collision: one convex box per contiguous stretch of baked base modules (fillers and end panels included)
            cur=None;n=0
            for typ,a0,a1 in sorted(slots,key=lambda x:x[1])+[('_end',9e9,9e9)]:
                baked=typ!='tall_fridge' and typ!='_end' and not kmap(typ)
                if baked and cur and abs(cur[1]-a0)<1e-6:cur=(cur[0],a1);continue
                if cur:col_box('Kitchen_'+run['id']+'_'+str(n),cur[0],cur[1],0,dep+ft,0,wt,'wood_thin');n+=1
                cur=(a0,a1) if baked else None
            for k,(typ,a0,a1) in enumerate(slots):
                mapped=kmap(typ)
                if mapped and mapped.get('keeps_worktop'):col_box('Kitchen_Worktop_'+run['id']+'_'+str(k),a0,a1,0,wd,wb,wt,'wood_thin')
            # splashback between worktop and wall units
            if run['wall_units']:
                (u0,v0),(u1,v1)=P(A0,0),P(A1,0);s.band(1,-1,PC-.15,min(u0,u1),max(u0,u1),wt,zw0,'window_surround_cream',.008)
            # wall units on the same rhythm, a chimney hood over the hob
            a=run['start_m'];wslots=[]
            for typ,w in run['wall_units']:
                a0,a1=(a,a+w) if sg>0 else (a-w,a);wslots.append((typ,a0,a1));a+=sg*w
            seg=None
            for k,(typ,a0,a1) in enumerate(wslots):
                mapped=kmap(typ)
                s.kitchen_slots.append(dict(run=run['id']+'_wall',index=k,type=typ,width_m=round(a1-a0,4),u=P((a0+a1)/2,wdep/2)[0],v=P((a0+a1)/2,wdep/2)[1],face=nrm,z=zw0,baked=not mapped,prop_id=(mapped or {}).get('prop_id')))
                if mapped:   # wall-mounted set units pivot on their back face: the slot point moved back to the wall
                    wu,wv=P((a0+a1)/2,0.0)
                    s.furniture.append(dict(prop_id=mapped['prop_id'],u=wu,v=wv,z=zw0+mapped.get('z_offset',0.0),face=nrm,lootable=False,kitchen_slot=run['id']+'_wall_'+str(k)))
                    if seg:col_box('KitchenWall_'+str(k),seg[0],seg[1],0,wdep+wft,zw0,zw1,'wood_thin');seg=None
                    continue
                if typ=='hood':
                    bx(a0,a1,0,.50,ZF+1.62,ZF+1.70,'steelbright',(1,1,1));bx(a0+.02,a1-.02,.02,.48,ZF+1.619,ZF+1.62,'dark',(1,1,1))
                    m=(a0+a1)/2;bx(m-.13,m+.13,0,.27,ZF+1.70,ZS,'steelbright',(1,1,1))
                    col_box('KitchenHood_'+str(k),a0,a1,0,.50,ZF+1.62,ZF+1.70,'sheet_metal')
                    if seg:col_box('KitchenWall_'+str(k),seg[0],seg[1],0,wdep+wft,zw0,zw1,'wood_thin');seg=None
                    continue
                bx(a0,a1,0,wdep+(wft-.004 if typ=='filler' else 0),zw0,zw1,FR,mul(FC,.92))
                if typ!='filler':
                    bx(a0+.003,a1-.003,wdep+.001,wdep+wft,zw0+.004,zw1-.004,FR,FC)
                    hz=zw0+.07;ha=a1-.05 if (k%2==0) else a0+.05
                    (hu,hv)=P(ha,wdep+wft);bx(ha-.006,ha+.006,wdep+wft,wdep+wft+.022,hz-.06,hz+.06,'metal',S.C_STEEL)
                seg=(a0,a1) if seg is None else (min(seg[0],a0),max(seg[1],a1))
            if seg:col_box('KitchenWall_end',seg[0],seg[1],0,wdep+wft,zw0,zw1,'wood_thin')
        # worktop clutter, left behind: kettle, chopping board, bowl, jars, mugs, a toaster, a dish rack
        def cyl(u,v,z0,z1,r,mat,col,n=10):
            ring=lambda z:[V((u+r*math.cos(2*math.pi*k/n),v+r*math.sin(2*math.pi*k/n),z)) for k in range(n)]
            lo,hi=ring(z0),ring(z1)
            for k in range(n):
                a,b=k,(k+1)%n;acc.poly([lo[a],lo[b],hi[b],hi[a]],mat,S.uv_box(1.0),col,want=(lo[a]+lo[b])/2-V((u,v,z0)))
            acc.poly(hi,mat,S.uv_box(1.0),col,want=(0,0,1))
        cyl(3.55,PC-.45,wt,wt+.22,.085,'steelbright',(1,1,1));S.box(acc,(3.53,PC-.37,wt+.06),(3.57,PC-.33,wt+.18),'dark',(1,1,1),S.uv_box(1.0))   # kettle
        S.box(acc,(1.25,PC-.55,wt),(1.65,PC-.27,wt+.022),'worktop',(1.25,1.1,.9),uvw(1.0,s.blk))                                              # chopping board
        cyl(.62,8.1,wt,wt+.07,.13,'ceramic',srgb(200,110,80),14)                                                                                    # bowl
        for k,(c,h) in enumerate(((srgb(150,170,160),.16),(srgb(220,200,160),.12),(srgb(120,90,70),.2))):cyl(.98+k*.11,PC-.25,wt,wt+h,.045,'ceramic',c,8)
        for u_,v_ in ((3.25,PC-.52),(.55,10.6)):cyl(u_,v_,wt,wt+.1,.04,'ceramic',srgb(90,130,140),8)                                                  # mugs
        S.box(acc,(.40,9.75,wt),(.75,10.10,wt+.06),'steelbright',(.9,.9,.9),S.uv_box(1.0))                                                          # dish rack
        for k in range(5):S.box(acc,(.42,9.79+k*.06,wt+.06),(.73,9.80+k*.06,wt+.2),'steelbright',(.85,.85,.85),S.uv_box(1.0))
        S.box(acc,(1.85,PC-.45,wt),(2.05,PC-.2,wt+.18),'paint',srgb(214,210,200),S.uv_box(1.0))                                                    # toaster
    def bathroom(s):
        acc=s.acc['bath'];u0,v0,u1,v1=s.rooms_uf['bath']
        # short bath along the party wall, toilet and basin
        S.box(acc,(u0+.02,v1-.72,ZU),(u1,v1,ZU+.55),'ceramic',(1,1,1),S.uv_box(1.0))
        S.box(acc,(u0+.10,v1-.64,ZU+.25),(u1-.08,v1-.08,ZU+.551),'dark',(.6,.7,.72),S.uv_box(1.0),skip=((2,-1),))
        s.solid('Bath',(u0+.02,v1-.72,ZU),(u1,v1,ZU+.55),'plastic')
        S.box(acc,(u1-.62,v0+.25,ZU),(u1-.22,v0+.62,ZU+.42),'ceramic',(1,1,1),S.uv_box(1.0))
        S.box(acc,(u1-.18,v0+.20,ZU),(u1,v0+.67,ZU+.80),'ceramic',(1,1,1),S.uv_box(1.0))
        s.solid('Toilet',(u1-.62,v0+.2,ZU),(u1,v0+.67,ZU+.80),'plastic')
        S.box(acc,(u0+.05,v0+1.25,ZU+.78),(u0+.50,v0+1.85,ZU+.90),'ceramic',(1,1,1),S.uv_box(1.0))
        S.box(acc,(u0+.02,v0+1.32,ZU+1.20),(u0+.03,v0+1.78,ZU+1.75),'steelbright',(.9,.95,1),S.uv_box(1.0))
        if not s.north:
            eu0,ev0,eu1,ev1=s.rooms_uf['ensuite']
            S.box(acc,(eu0+.05,ev0+.1,ZU),(eu1-.05,ev0+1.0,ZU+.06),'ceramic',(1,1,1),S.uv_box(1.0))
            S.box(acc,(eu0+.05,ev0+.1,ZU+.06),(eu0+.07,ev0+1.0,ZU+2.0),'frost',(.85,.88,.9),S.uv_box(1.5))
            S.box(acc,(eu1-.45,ev1-.62,ZU),(eu1-.05,ev1-.25,ZU+.42),'ceramic',(1,1,1),S.uv_box(1.0))
    # ------------------------------------------------------------------ roof
    def roof(s):
        acc=s.acc['roof'];s2=math.sqrt(2.0)
        for sgn in (-1,1):
            ue=-OVER if sgn<0 else D+OVER;ur=D/2
            nrm=V((-1 if sgn<0 else 1,0,1)).normalized()
            slope=abs(ur-ue)*s2
            def P(b,t,h,ue=ue,sgn=sgn,nrm=nrm):
                # b along the block (home v), t distance up the slope from the eave edge, h normal offset
                u=ue-sgn*t/s2;z=roof_top(ue)+t/s2;return V((u,b,z))+nrm*h
            def uvf(ps,n,ue=ue,sgn=sgn):return [(s.blk(p.y)/2.0,((p.z-roof_top(ue))*s2)/2.0) for p in ps]
            courses=math.ceil(slope/.25)
            for course in range(courses):
                ta,tb=course*.25,min(slope,(course+1)*.25)
                half=.25 if course%2 else 0.0
                bs=sorted({-VERGE,PC}|{x for x in (s.unblk(half+k*.5) for k in range(-2,60)) if -VERGE+1e-4<x<PC-1e-4})
                value=1.0+math.sin(course*1.73)*.028
                for i in range(len(bs)-1):
                    b0,b1=bs[i],bs[i+1]
                    missing=s.rng.random()<.006 and 1<course<courses-3
                    ha=.010+math.sin(s.blk(b0)*4.3+course*2.4)*.0008;hb=.010+math.sin(s.blk(b1)*4.3+course*2.4)*.0008
                    colour=mul((1,1,1),value*(1.0+math.sin(i*2.7+course*.67)*.02))
                    if missing:colour=(.18,.15,.13)
                    top=[P(b0,ta,ha),P(b1,ta,hb),P(b1,tb,.001),P(b0,tb,.001)]
                    acc.poly(top,'roof',uvf,colour,want=nrm)
                    base=[P(b0,ta,0),P(b1,ta,0),P(b1,tb,0),P(b0,tb,0)]
                    acc.poly([base[0],base[1],top[1],top[0]],'roof',uvf,mul(colour,.85),want=(top[0]+top[1])/2-sum(top,V())/4)
                    if i==0:acc.poly([base[3],base[0],top[0],top[3]],'roof',uvf,mul(colour,.85),want=(0,-1,0))
            # soffit (roof underside between the fascia and the wall) and the fascia board with a gutter
            uw=0.0 if sgn<0 else D
            q=[V((ue,-VERGE,roof_bot(ue))),V((uw,-VERGE,roof_bot(uw))),V((uw,PC,roof_bot(uw))),V((ue,PC,roof_bot(ue)))]
            acc.poly(q,'trim',S.uv_trim('sill_cream',1,None),S.C_TRIM,want=(0,0,-1))
            zf0,zf1=roof_bot(ue)-.06,roof_top(ue)+.012
            # (the fascia starts inside the closed barge board, so its end never stands proud of the board's face)
            S.box(s.acc['trim'],(min(ue,ue-sgn*.025),-VERGE+.02,zf0),(max(ue,ue-sgn*.025),PC,zf1),'trim',WHITE,S.trim_box_uv('fascia_dark',1))
            R1,R2=.075,.062;prof=[(R1*math.cos(math.radians(180+180*k/8)),R1*math.sin(math.radians(180+180*k/8))) for k in range(9)]+[(R2*math.cos(math.radians(360-180*k/8)),R2*math.sin(math.radians(360-180*k/8))) for k in range(9)]
            gx=ue+sgn*.08
            # path along v, profile (lateral,up): lateral is left of travel (+v travel -> left is -u)
            path=[V((gx,-VERGE,0)),V((gx,PC,0))]
            prof2=[(-a if sgn>0 else a,b+zf0+.04) for a,b in prof]
            sweep_closed(s.acc['trim'],path,prof2,'trim',WHITE,strip='gutter_dark')
        # ridge cap over this home's half (a chevron: concave, so its faces are oriented by the profile's winding)
        prof=[(-.17,-.155),(0.0,.018),(.17,-.155),(.17,-.167),(0.0,.006),(-.17,-.167)]
        prof=[(a,b+RIDGE) for a,b in prof]
        b=-VERGE
        while b<PC-1e-4:
            bb=min(PC,b+.5)
            sweep_closed(acc,[V((D/2,b+.0015,0)),V((D/2,bb-.0015,0))],[(-x,y) for x,y in prof],'roof_edge',WHITE,rep=2.0,ulen=2.0);b=bb
        s.gable_end();s.solar();s.chimney();s.downpipes()
    def unblk(s,b):return BL-b if s.north else b
    def gable_end(s):
        """Exposed gable: panels continue the upper-floor module up the triangle, cream eave band and barge boards."""
        pl=(1,-1,0.0);s2=math.sqrt(2.0)
        s.band(1,-1,0.0,0.0,D,ZE,ZE+BAND,'sill_cream',.03)
        z0=ZE+BAND
        clip=[(-1.0,1.0,Z0R-RT-.03),(1.0,1.0,Z0R-RT+D-.03)]      # z <= roof underside - 3 cm, both slopes (u,z)
        cols=GRID_G
        rows=[z0,z0+2.4,z0+4.8,RIDGE]
        for i in range(len(cols)-1):
            for j in range(len(rows)-1):
                cell=(cols[i],rows[j],cols[i+1],rows[j+1]);g=.007
                poly=S.rect_poly(cell[0]+g,cell[1]+g,cell[2]-g,cell[3]-g)
                for hp in clip:
                    poly=S.clip_poly(poly,*hp)
                    if len(poly)<3:break
                if len(poly)<3:continue
                area=.5*abs(sum(poly[q][0]*poly[(q+1)%len(poly)][1]-poly[(q+1)%len(poly)][0]*poly[q][1] for q in range(len(poly))))
                if area<.03:continue
                jit=1.0+s.rng.uniform(-.05,.05);col=tuple(min(1.0,t*jit) for t in s.team['clad'])
                S.bevel_panel(s.acc['clad'],pl,poly,'clad',col,S.uv_box(2.4,s.rng.random(),.2))
        # Behind the panels the joint floor fills the triangle right up to the roof's underside, and the printed fill
        # outside the panel columns meets it too: the 3 cm shadow gap under the verge used to look into the loft.
        exact=[(-1.0,1.0,Z0R-RT),(1.0,1.0,Z0R-RT+D)]              # z <= roof underside, both slopes
        jc=mul(s.team['clad'],S.C_JOINT[0])
        poly=S.rect_poly(TG,z0,D-TG,RIDGE)
        for hp in exact:poly=S.clip_poly(poly,*hp)
        s.acc['clad'].poly([V((p[0],JD,p[1])) for p in poly],'clad',S.uv_box(2.4),jc,want=(0,-1,0))
        for u,w in ((TG,1),(D-TG,-1)):
            zt=roof_bot(u)
            s.acc['clad'].poly([V((u,0.0,z0)),V((u,JD,z0)),V((u,JD,zt)),V((u,0.0,zt))],'clad',S.uv_box(2.4),jc,want=(w,0,0))
        for (a0,a1) in ((0.0,TG),(D-TG,D)):
            poly=S.rect_poly(a0,z0,a1,RIDGE)
            for hp in exact:poly=S.clip_poly(poly,*hp)
            if len(poly)>=3:s.acc['shell'].poly([V((p[0],0.0,p[1])) for p in poly],'printed',uvw(S.PRINT_REP,s.blk),(.92,.92,.92),want=(0,-1,0))
        # Barge boards along both verges, closed boxes from 2 cm over the shingles to 26 cm under the roof slab: they
        # close the slab's verge edge, which was open above the old boards (the roof edge read as a dashed line from
        # the side; playtest 2026-10-13). The board stands 6 mm proud of the shingle ends and runs 3 mm past the fascia.
        uvb=S.uv_trim('sill_cream',0,None)
        for sgn in (-1,1):
            ue=-OVER if sgn<0 else D+OVER;ua=ue+sgn*.003
            nrm=V((sgn,0,1)).normalized()
            def side(v,ua=ua):
                return [V((ua,v,roof_bot(ua)-.26)),V((D/2,v,RIDGE-RT-.26)),V((D/2,v,RIDGE+.02)),V((ua,v,roof_top(ua)+.02))]
            F,B=side(-VERGE-.006),side(-VERGE+.04)
            acc=s.acc['trim']
            acc.poly(F,'trim',uvb,S.C_TRIM,want=(0,-1,0))
            acc.poly(B,'trim',uvb,S.C_TRIM,want=(0,1,0))
            acc.poly([F[0],F[1],B[1],B[0]],'trim',uvb,S.C_TRIM,want=-nrm)
            acc.poly([F[3],F[2],B[2],B[3]],'trim',uvb,S.C_TRIM,want=nrm)
            acc.poly([F[0],B[0],B[3],F[3]],'trim',uvb,S.C_TRIM,want=(sgn,0,0))
        # verge soffit under the overhang at the gable, on into the wall past the joint floor's plane
        for sgn in (-1,1):
            ue=-OVER if sgn<0 else D+OVER
            q=[V((ue,-VERGE,roof_bot(ue))),V((D/2,-VERGE,RIDGE-RT)),V((D/2,.015,RIDGE-RT)),V((ue,.015,roof_bot(ue)))]
            s.acc['trim'].poly(q,'trim',S.uv_trim('sill_cream',0,None),S.C_TRIM,want=(0,0,-1))
    def solar(s):
        """A tidy 2 x 4 array per slope per home, centred in the home's span, on rails 2 cm over the shingles."""
        acc=s.acc['solar'];s2=math.sqrt(2.0)
        for sgn in (-1,1):
            ue=-OVER if sgn<0 else D+OVER;n=V((-1 if sgn<0 else 1,0,1)).normalized()
            def P(b,t,h):u=ue-sgn*t/s2;z=roof_top(ue)+t/s2;return V((u,b,z))+n*h
            mw,ml,g=1.05,1.70,.03;ncol=4 if not s.north else 4;rows=2
            span0,span1=1.4,PC-1.4
            x0=(span0+span1)/2-(ncol*mw+(ncol-1)*g)/2
            for r in range(rows):
                for c in range(ncol):
                    a=x0+c*(mw+g);b=a+mw;t0=1.6+r*(ml+g);t1=t0+ml
                    dirty=s.rng.random()<.35
                    top=[P(a,t0,.0195),P(b,t0,.0195),P(b,t1,.0195),P(a,t1,.0195)]
                    acc.poly(top,'solar',[(0,0),(1,0),(1,1),(0,1)],mul(S.C_SOLAR,.75 if dirty else 1.0),want=n)
                    ring=[(P(a,t0,.014),P(b,t0,.014)),(P(b,t0,.014),P(b,t1,.014)),(P(b,t1,.014),P(a,t1,.014)),(P(a,t1,.014),P(a,t0,.014))]
                    cen=P((a+b)/2,(t0+t1)/2,.014)
                    for p,q in ring:acc.poly([p,q,q+n*.0055,p+n*.0055],'trim',S.uv_trim('solar_frame',0,None),WHITE,want=(p+q)/2-cen)
    def chimney(s):
        """Half of the shared stack straddling the party wall on the ridge. Its party face is drawn too: inside the
        joined stack it meets the neighbour's back to back and is never seen, but a home standing alone (the extension's
        street homes, the estate's closed homes) would otherwise show an open half chimney (check_shell_leaks.py)."""
        a0,a1=D/2-.55,D/2+.55;b0=PC-.6;zb=RIDGE-.9;zt=RIDGE+1.2
        S.box(s.acc['roof'],(a0,b0,zb),(a1,PC,zt),'printed',(.92,.92,.92),uvw(S.PRINT_REP,s.blk),skip=((2,-1),))
        # Solid now that the TDM core has no ceiling (jetpack / low-gravity jumps reach the ridge).
        s.solid('Chimney',(a0,b0,zb),(a1,PC,zt+.1),'concrete')
        S.box(s.acc['trim'],(a0-.05,b0-.05,zt),(a1+.05,PC,zt+.1),'trim',S.C_TRIM,S.trim_box_uv('coping_cream',0))
        S.box(s.acc['trim'],(D/2-.09,PC-.38,zt+.1),(D/2+.09,PC-.2,zt+.42),'trim',WHITE,S.trim_box_uv('plain_dark',2))
        S.box(s.acc['trim'],(a0-.02,b0-.02,zb),(a1+.02,PC,RIDGE-.3),'trim',WHITE,S.trim_box_uv('flashing_dark',0),skip=((2,-1),(2,1),(1,1)))
    def tube(s,acc,pts,r,mat,col,uv,n=10,cap=False):
        """Round pipe along a polyline in a vertical u-z plane (constant v): rings at every point, the joints mitred
        on the bisector; `cap` closes the first end (the open mouth of a shoe reads dark)."""
        P=[V(p) for p in pts];Y=V((0,1,0));rings=[]
        for i,p in enumerate(P):
            d0=(P[i]-P[i-1]).normalized() if i>0 else None;d1=(P[i+1]-P[i]).normalized() if i+1<len(P) else None
            a_=d0 if d0 is not None else d1;b_=d1 if d1 is not None else d0;t=(a_+b_).normalized();e1=t.cross(Y).normalized()
            k=1.0/max(.5,(d0.dot(t) if d0 else 1.0))                     # keep the pipe round through the mitre
            rings.append([p+(e1*math.cos(2*math.pi*j/n)*k+Y*math.sin(2*math.pi*j/n))*r for j in range(n)])
        for i in range(len(P)-1):
            for j in range(n):
                q=[rings[i][j],rings[i][(j+1)%n],rings[i+1][(j+1)%n],rings[i+1][j]]
                acc.poly(q,mat,uv,col,want=(q[0]+q[1]+q[2]+q[3])/4-(P[i]+P[i+1])/2)
        if cap:acc.poly(list(rings[0]),'dark',S.uv_box(1.0),(1,1,1),want=P[0]-P[1])
    def downpipes(s):
        """Real downpipes (user playtest note): a round 68 mm pipe standing 35 mm off the wall on band brackets, a
        45-degree swan neck up to the gutter outlet, and at the foot either a kicked-out shoe over a gully grate (outer
        corners) or a ground collar (the party seam). The seam pipe belongs to the south home and hides the join."""
        acc=s.acc['trim'];r=.034;off=.035+r;uv=S.trim_box_uv('gutter_dark',2);tuv=S.uv_trim('gutter_dark',2,None,vsub=(.5,.5))
        for u,sgn in ((0.0,-1),(D,1)):
            ue=-OVER if sgn<0 else D+OVER;gx=ue+sgn*.08;zg=roof_bot(ue)-.095   # gutter centre line and bottom (roof())
            for v in (.45,PC):
                if v==PC and s.north:continue
                up=u+sgn*off;zb=0.0;seam=v==PC
                zn=zg-.10;zt=zn-abs(gx-up)
                if seam:pts=[(up,v,zb-.02),(up,v,zt),(gx,v,zn),(gx,v,zg+.03)]
                else:pts=[(up+sgn*.14,v,zb+.06),(up,v,zb+.20),(up,v,zt),(gx,v,zn),(gx,v,zg+.03)]
                s.tube(acc,pts,r,'trim',WHITE,tuv,cap=not seam)
                # outlet socket into the gutter and a short collar where the neck meets the pipe
                s.tube(acc,[(gx,v,zg-.03),(gx,v,zg+.03)],r+.008,'trim',WHITE,tuv)
                s.tube(acc,[(up,v,zt-.06),(up,v,zt+.005)],r+.006,'trim',WHITE,tuv)
                # band brackets: a ring round the pipe and a flat strap back to the wall
                z=zb+1.1
                while z<zt-.35:
                    s.tube(acc,[(up,v,z-.018),(up,v,z+.018)],r+.006,'trim',WHITE,tuv)
                    S.box(acc,(min(u,up-sgn*r),v-.012,z-.018),(max(u,up-sgn*r),v+.012,z+.018),'trim',WHITE,uv)
                    z+=1.6
                if zb>0:continue
                if seam:   # square ground collar
                    S.box(acc,(up-.06,v-.06,0.0),(up+.06,v+.06,.06),'concrete',(.75,.74,.72),uvw(1.0,s.blk))
                else:      # gully: concrete kerb and a dark grate under the shoe
                    gc=up+sgn*.22
                    S.box(acc,(gc-.17,v-.17,0.0),(gc+.17,v+.17,.035),'concrete',(.72,.71,.69),uvw(1.0,s.blk),skip=((2,1),))
                    for a0,a1,b0,b1 in ((gc-.17,gc+.17,v-.17,v-.13),(gc-.17,gc+.17,v+.13,v+.17),(gc-.17,gc-.13,v-.13,v+.13),(gc+.13,gc+.17,v-.13,v+.13)):
                        hquad(acc,a0,b0,a1,b1,.035,'concrete',uvw(1.0,s.blk),(.72,.71,.69))
                    S.box(acc,(gc-.13,v-.13,.0),(gc+.13,v+.13,.03),'metal',(.16,.16,.17),S.uv_box(1.0))
                    for k in range(5):S.box(acc,(gc-.12+k*.06,v-.12,.03),(gc-.10+k*.06,v+.12,.032),'metal',(.3,.3,.31),S.uv_box(1.0))
    # ------------------------------------------------------------------ fronts: canopies, porch, details
    def entrance(s):
        o=next(o for o in s.ops if o.role=='front_door')
        if s.timber:
            # shared timber porch over the paired doors (this home's half): posts, beams, slatted roof, fascia
            u0,u1=D,D+1.55;v0,v1=8.95,PC;zt=2.85;zb=2.62
            S.box(s.acc['porch'] if 'porch' in s.acc else s.acc.setdefault('porch',S.Acc()),(u1-.2,v0,zb-.25),(u1,v1,zb),'porch',(1,1,1),uvw(1.0,s.blk))
            acc=s.acc['porch']
            S.box(acc,(u0,v0,zb-.20),(u1-.2,v0+.16,zb),'porch',(1,1,1),uvw(1.0,s.blk))
            S.box(acc,(u1-.18,v0+.02,ZF),(u1-.02,v0+.18,zb-.25),'porch',(1,1,1),uvw(1.0,s.blk))
            S.box(acc,(u1-.24,v0-.04,ZF-.02),(u1+.04,v0+.24,ZF+.06),'concrete',(.9,.9,.9),uvw(2.0,s.blk))
            s.solid('PorchPost',(u1-.18,v0+.02,0),(u1-.02,v0+.18,zb-.25),'wood_thick')
            k=v0+.05
            while k<v1-.05:
                S.box(acc,(u0,k,zb),(u1+.05,k+.11,zb+.05),'porch',(.95,.92,.9),uvw(1.0,s.blk));k+=.16
            S.box(acc,(u0,v0,zt-.02),(u1+.08,v1,zt),'clad',(.12,.12,.13),S.uv_box(2.4))
            S.box(acc,(u1+.05,v0,zb-.05),(u1+.09,v1,zt),'porch',(.9,.88,.85),uvw(1.0,s.blk))
            s.solid('PorchRoof',(u0,v0,zb-.25),(u1+.09,v1,zt),'wood_thick',walkable=False)
            # timber planter by the post
            S.box(acc,(u1-.95,v0+.25,ZF),(u1-.25,v0+.95,ZF+.55),'porch',(.9,.85,.8),uvw(1.0,s.blk))
            S.box(acc,(u1-.9,v0+.30,ZF+.55),(u1-.30,v0+.90,ZF+.56),'concrete',(.25,.2,.15),uvw(1.0,s.blk))
            s.solid('PorchPlanter',(u1-.95,v0+.25,0),(u1-.25,v0+.95,ZF+.55),'wood_thick')
        else:
            # cream flat canopy over the door, with collision (players can land on it with the jetpack)
            acc=s.acc['trim'];a0,a1=o.a0-.35,o.a1+.35;zc=o.z1+.18
            S.box(acc,(D,a0,zc),(D+.95,a1,zc+.14),'trim',S.C_TRIM,S.trim_box_uv('coping_cream',1))
            S.box(acc,(D+.93,a0,zc-.02),(D+.96,a1,zc),'trim',WHITE,S.trim_box_uv('plain_dark',1))
            s.solid('Canopy',(D,a0,zc),(D+.95,a1,zc+.14),'concrete',walkable=False)
        # wall light, meter box and a blank house-number plate beside the door
        acc=s.acc['trim']
        S.box(acc,(D,o.a0-.42,1.85),(D+.06,o.a0-.30,2.12),'trim',WHITE,S.trim_box_uv('plain_dark',2))
        S.box(acc,(D,o.a0-.95,.35),(D+.16,o.a0-.45,.95),'paint',srgb(214,210,198),S.uv_box(1.0))
        S.box(acc,(D,o.a0-.94,.36),(D+.161,o.a0-.46,.37),'paint',S.C_DARK,S.uv_box(1.0))
        S.box(acc,(D,o.a1+.20,1.55),(D+.02,o.a1+.42,1.70),'paint',srgb(60,62,64),S.uv_box(1.0))
        # outside tap and an air brick on the garden facade
        S.box(acc,(-.05,1.6,.45),(0.0,1.72,.6),'metal',S.C_STEEL,S.uv_box(1.0))
        for v in (7.0,11.2):S.box(acc,(-.01,v,.15),(0.0,v+.22,.22),'trim',WHITE,S.trim_box_uv('vent_louvre',1))
    # ------------------------------------------------------------------ attached garage (north homes)
    def garage(s):
        """Attached single garage on the north gable (home frame v -5.85..0): half-open roller shutter to the
        drive (slide-only 1.1 m gap), a side door to the garden, a door into the living room, and a standable
        terrace on its roof with glass balustrades and a dark timber privacy screen on the garden side."""
        g0=-5.85;u0=GARAGE_U0;acc=s.acc['shell']
        sh0,sh1=-5.15,-1.15;SH=1.1
        side=(-4.3,-3.2)
        walls=[('GardenWall',0,u0,u0+TO,g0,0.0,[(side[0],ZF,side[1],ZF+2.2)],-1),('StreetWall',1,g0,g0+TO,u0,D,[],-1),('DriveWall',0,D-TO,D,g0,0.0,[(sh0,0.0,sh1,2.6)],1)]
        for name,axis,c0,c1,a0,a1,holes,sign in walls:
            s.wall('Garage'+name,axis,c0,c1,a0,a1,0.0,ZU,holes)
            cout=c0 if sign<0 else c1;cin=c1 if sign<0 else c0
            for (p0,q0,p1,q1) in rects_minus((a0,0.0,a1,ZU),holes+s.garage_cover(axis,sign,cout)):s.printed(axis,sign,cout,p0,p1,q0,q1)
            for (p0,q0,p1,q1) in rects_minus((a0,ZF,a1,ZS),holes):quad(s.acc['interior'],axis,-sign,cin,p0,p1,q0,q1,'wall',uvw(2.0,s.blk),s.paint['garage'])
            for (h0,hz0,h1,hz1) in holes:
                for a,sg in ((h0,1),(h1,-1)):
                    mn=[0,0,hz0];mx=[0,0,hz1];mn[axis],mx[axis]=c0,c1;mn[1-axis],mx[1-axis]=sorted((a,a+sg*.004))
                    S.box(s.acc['trim'],mn,mx,'trim',S.C_TRIM,S.trim_box_uv('door_frame_cream',2))
                mn=[0,0,hz1-.004];mx=[0,0,hz1];mn[axis],mx[axis]=c0,c1;mn[1-axis],mx[1-axis]=h0,h1
                S.box(s.acc['trim'],mn,mx,'trim',S.C_TRIM,S.trim_box_uv('door_frame_cream',1-axis))
        for (p0,q0,p1,q1) in rects_minus((u0+TO,ZF,D-TO,ZS),[o.rect for o in s.ops if o.role=='garage_connection']):
            quad(s.acc['interior'],1,-1,0.0,p0,p1,q0,q1,'wall',uvw(2.0,s.blk),s.paint['garage'])
        s.helper.corner((u0,g0),(-1,0),(0,-1),0.0,ZU,w=.45)
        s.helper.corner((D,g0),(1,0),(0,-1),0.0,ZU,w=.45)
        s.solid('GarageFloor',(u0,g0,-.25),(D,0.0,ZF),'concrete')
        hquad(s.acc['interior'],u0+TO,g0+TO,D-TO,0.0,ZF,'concrete',uvw(2.0,s.blk),(.85,.84,.82))
        # thresholds across the wall in the side door and under the shutter, and the 3 cm step out to the drive (the
        # floor slab's top showed through the openings as a hole: check_shell_leaks.py)
        hquad(s.acc['interior'],u0,side[0],u0+TO,side[1],ZF,'concrete',uvw(2.0,s.blk),(.85,.84,.82))
        hquad(s.acc['interior'],D-TO,sh0,D,sh1,ZF,'concrete',uvw(2.0,s.blk),(.85,.84,.82))
        quad(s.acc['interior'],0,1,D,sh0,sh1,0.0,ZF,'concrete',uvw(2.0,s.blk),(.8,.79,.77))
        s.solid('GarageRoof',(u0,g0,ZS),(D,0.0,ZU),'concrete')
        hquad(s.acc['interior'],u0+TO,g0+TO,D-TO,0.0,ZS,'wall',uvw(2.0,s.blk),s.paint['garage'],up=False)
        # roof deck boards, coping edges
        hquad(s.acc['shell'],u0+.06,g0+.06,D-.06,-.01,ZU+.03,'deckw',lambda pts,n:[(p.x/s.M['deckw']['repeat_m'],s.blk(p.y)/s.M['deckw']['repeat_m']) for p in pts],(1,1,1))
        for side_,(a,b,c,d) in (('n',(u0,g0,D,g0+.06)),('d',(D-.06,g0,D,0.0)),('g',(u0,g0,u0+.06,0.0))):
            S.box(s.acc['trim'],(a,b,ZU-.02),(c,d,ZU+.05),'trim',S.C_TRIM,S.trim_box_uv('coping_cream',0 if side_=='n' else 1))
        s.solid('GarageDeck',(u0+.06,g0+.06,ZU),(D-.06,-.01,ZU+.03),'wood_thin')
        # glass balustrades: the glass is bullet-only, the steel handrail on top is what stops players
        for name,lo,hi in (('StreetGlass',(u0+.08,g0+.03,ZU+.06),(D-.08,g0+.045,ZU+1.0)),('DriveGlass',(D-.045,g0+.08,ZU+.06),(D-.03,-.05,ZU+1.0))):
            S.box(s.acc['glass'],lo,hi,'wglass',WHITE,S.uv_box(1.5))
            s.solid('Garage'+name,lo,hi,'glass')
        for k in range(6):
            u=u0+.06+(D-u0-.12)*k/5;S.box(s.acc['trim'],(u-.02,g0+.02,ZU),(u+.02,g0+.06,ZU+1.05),'metal',S.C_STEEL,S.uv_box(1.0))
        for k in range(1,4):
            v=g0+(-g0)*k/4;S.box(s.acc['trim'],(D-.06,v-.02,ZU),(D-.02,v+.02,ZU+1.05),'metal',S.C_STEEL,S.uv_box(1.0))
        S.box(s.acc['trim'],(u0,g0+.02,ZU+1.02),(D,g0+.06,ZU+1.06),'metal',S.C_STEEL,S.uv_box(1.0))
        S.box(s.acc['trim'],(D-.06,g0,ZU+1.02),(D-.02,0.0,ZU+1.06),'metal',S.C_STEEL,S.uv_box(1.0))
        s.solid('GarageRail',(u0,g0+.02,ZU+1.02),(D,g0+.06,ZU+1.06),'metal_heavy',walkable=False)
        s.solid('GarageRailDrive',(D-.06,g0,ZU+1.02),(D-.02,0.0,ZU+1.06),'metal_heavy',walkable=False)
        # dark fence-board privacy screen on the garden edge (2.2 m)
        n=40
        for k in range(n):
            a=g0+k*(-g0)/n;b=a+(-g0)/n-.012
            S.box(s.acc['shell'],(u0+.02,a,ZU+.05),(u0+.04,b,ZU+2.25),'privacy',(.55,.47,.40),uvw(s.M['privacy']['repeat_m'],s.blk))
        for v in (g0+.05,-.08):S.box(s.acc['shell'],(u0+.04,v-.04,ZU),(u0+.12,v+.04,ZU+2.25),'porch',(.6,.55,.5),uvw(1.0,s.blk))
        s.solid('GaragePrivacy',(u0+.02,g0,ZU+.05),(u0+.04,0.0,ZU+2.25),'wood_thin',exception='privacy_screen')
        # half-open roller shutter, guides, side-door leaf
        for k in range(8):
            za=SH+k*(2.6-SH)/8;zb=SH+(k+1)*(2.6-SH)/8
            S.box(s.acc['doors'],(D-.18,sh0,za),(D-.17,sh1,zb),'metal',s.team['door'],S.trim_box_uv('garage_door_slats',1))
        S.box(s.acc['doors'],(D-.18,sh0,SH-.06),(D-.165,sh1,SH),'metal',S.C_DARK,S.uv_box(1.0))
        s.solid('GarageShutter',(D-.18,sh0,SH),(D-.165,sh1,2.6),'sheet_metal')
        for v in (sh0-.05,sh1):S.box(s.acc['trim'],(D-.2,v,0.0),(D-.15,v+.05,2.6),'metal_heavy',S.C_STEEL,S.uv_box(1.0))
        S.box(s.acc['doors'],(u0+TO,side[1]+.01,ZF+.01),(u0+TO+.035,side[1]+1.06,ZF+2.18),'paint',srgb(120,124,118),S.uv_box(1.0))
        s.garage_rect=(u0,g0,D,0.0)
        s.ops.append(Op('garage',sh0,sh1,0.0,SH,'roller','driveway_garage','GF','open'))
        s.ops.append(Op('garage',side[0],side[1],ZF,ZF+2.2,'door','garage_side_door','GF','open'))
    def garage_cover(s,axis,sign,c):return [r for pk,rs in s.helper.extra_cover.items() if S.same_plane(pk,(axis,sign,c)) for r in rs]
    # ------------------------------------------------------------------ furniture proposals (library props)
    def furnish(s):
        """Movable library props in sensible spots: never in front of a window; lootable units slightly open."""
        F=s.furniture
        def put(pid,u,v,face,z=ZF,lootable=False,**kw):F.append(dict(prop_id=pid,u=u,v=v,z=z,face=face,lootable=lootable,**kw))
        Z=ZU
        # living room: sofa facing a TV wall (the kitchen partition), bookcase on the solid hall wall
        put('sofa',8.55,4.6,(-1,0));put('tv_unit',5.25,4.6,(1,0));put('coffee_table',6.9,4.6,(-1,0))
        put('bookcase',6.4,8.55,(0,-1));put('armchair',8.6,1.4,(-1,1));put('armchair',7.9,7.65,(-1,-1))
        put('chest_of_drawers',9.45,.62,(0,1),lootable=True)
        # kitchen-diner: table with chairs; the loot drawers sit in the fitted run (kitchen()), the island is a
        # deliberate one, parallel to the garden run with ~0.9 m aisles to both runs
        put('dining_table',2.6,5.3,(1,0),rotate=90);
        for du,dv,face in ((-.75,0,(1,0)),(.75,0,(-1,0)),(0,-1.15,(0,1)),(0,1.15,(0,-1))):put('dining_chair',2.6+du,5.3+dv,face)
        put('kitchen_island',2.35,9.2,(-1,0))
        # master: bed headboard on the bathroom/landing wall, nightstands, wardrobe on the corridor wall, dresser
        put('bed',7.0,7.65,(0,-1),z=Z);put('nightstand',5.85,8.5,(0,-1),z=Z,lootable=True);put('nightstand',8.15,8.5,(0,-1),z=Z)
        put('wardrobe',4.98,4.6,(1,0),z=Z,lootable=True);put('dresser',9.6,1.15,(-1,0),z=Z,lootable=s.north)
        # bedroom 2 (garden-left) and bedroom 3 (garden-right)
        put('bed',2.15,1.6,(-1,0),z=Z);put('wardrobe',1.6,5.75,(0,-1),z=Z,lootable=not s.north)
        put('bed',1.6,10.9,(0,-1),z=Z);put('dresser',1.6,6.5,(0,1),z=Z,lootable=True)
        # left in a hurry: packed boxes and bags, a mattress against the wall; every home keeps a different subset
        clutter=[('box_medium_open',9.55,7.2,(-1,0),ZF,False),('box_small',9.6,6.5,(-1,1),ZF,False),('box_large',5.6,1.2,(1,0),ZF,False),
                 ('box_small',1.3,1.9,(1,0),ZF,False),('holdall',6.3,9.15,(1,0),ZF,False),('suitcase_open',6.1,2.1,(0,1),Z,False),
                 ('laundry_basket',9.5,4.4,(-1,0),Z,False),('box_medium',1.0,4.4,(1,0),Z,False),('tv_old',2.75,5.45,(-1,0),Z,False),
                 ('mattress',7.2,4.6,(1,0),Z,False),('box_small',3.6,9.2,(1,0),Z,False),('backpack',2.6,8.1,(1,1),Z,True),
                 ('duffel_bag',8.7,1.0,(-1,0),Z,True),('box_large',2.85,7.0,(0,-1),Z,False)]
        R=random.Random(s.id+'_clutter')
        for pid,u,v,face,z,loot in clutter:
            if R.random()<.72:put(pid,u+R.uniform(-.15,.15),v+R.uniform(-.15,.15),(face[0]+R.uniform(-.3,.3),face[1]+R.uniform(-.3,.3)),z=z,lootable=loot)
# ------------------------------------------------------------------------------------------------ placement
def block_matrix(h):
    """home frame -> world. South home: v = block b; north home mirrored about the party line; east block mirrored."""
    hm=Matrix.Identity(4) if not h.north else Matrix(((1,0,0,0),(0,-1,0,BL),(0,0,1,0),(0,0,0,1)))
    if h.east:wm=Matrix(((-1,0,0,389.65),(0,1,0,632.85),(0,0,1,0),(0,0,0,1)))
    else:wm=Matrix(((1,0,0,350.35),(0,1,0,632.85),(0,0,1,0),(0,0,0,1)))
    return wm@hm
def xform_acc(acc,M):
    out=S.Acc();flip=M.determinant()<0;N=M.to_3x3().inverted().transposed()
    for pts,mat,uvs,cols,nrm in acc.P:
        p=[M@V(q) for q in pts];n=None if nrm is None else [(N@V(q)).normalized() for q in nrm]
        if flip:p=p[::-1];uvs=list(reversed(uvs));cols=list(reversed(cols));n=None if n is None else n[::-1]
        out.P.append((p,mat,uvs,cols,n))
    return out
PARTS=dict(S.PARTS,glass='Glass',kitchen='Kitchen',bath='Bathroom',stair='Stair',porch='Porch')
def main():
    C.bc.reset_scene();mats=materials()
    from io_scene_gltf2.blender.com.material_helpers import create_settings_group
    group=bpy.data.node_groups.get('glTF Material Output')
    if group:
        for name in ('Iridescence Factor','Iridescence Thickness','Thickness'):
            if name not in [i.name for i in group.interface.items_tree]:group.interface.new_socket(name=name,in_out='INPUT',socket_type='NodeSocketFloat')
    layout=json.loads((C.HERE/'layout.json').read_text());root=C.empty('SH3_MapOrigin',layout['origin'])
    objs=[];counts={};openings=[];furniture=[];garages=[];homes=[];kitchens=[]
    for spec in layout['houses']:
        h=Home(spec,mats);homes.append(h)
        h.openings()
        h.corners()
        if h.north:h.garage()
        h.structure()
        for f in ('garden','drive','gable'):h.facade(f)
        h.entrance();h.interior();h.stair();h.kitchen();h.bathroom();h.roof();h.furnish()
        M=block_matrix(h);coll=C.bc.collection('SH3_'+h.id);part=[]
        for key,acc in h.acc.items():
            if not acc.P:continue
            acc=xform_acc(acc,M)
            for mk in sorted({p[1] for p in acc.P}):
                aa=S.Acc();aa.P=[p for p in acc.P if p[1]==mk]
                ob=S.make_object('SH3_'+h.id+'_'+PARTS.get(key,key.title())+'_'+mk,aa,mats,coll);ob['home']=h.id;ob['material_family']=mk;ob['part']=key
                if mk=='privacy':ob['exception']='privacy_screen'
                C.parent_keep(ob,root);objs.append(ob);part.append(ob)
        counts[h.id]=C.triangles(part)
        for k,L_ in enumerate(h.lights):
            data=bpy.data.lights.new('SH3_'+h.id+'_Light_'+L_['room']+'_'+str(k),'POINT');data.energy=L_['watts'];data.color=(1.0,.80,.58)
            data.shadow_soft_size=.08;data.use_custom_distance=True;data.cutoff_distance=7.0
            lo=bpy.data.objects.new(data.name,data);coll.objects.link(lo);lo.location=M@V((L_['u'],L_['v'],L_['z']))
            lo['home']=h.id;lo['room']=L_['room'];C.parent_keep(lo,root);objs.append(lo)
        for c in h.cols:
            vs=[tuple(M@V(p)) for p in c['verts']];co=C.col_mesh(c['name'],vs,c['faces'],c['phys'],c['kind'],c['walkable']);C.parent_keep(co,root)
            for k,v in c['extra'].items():co[k]=v
        R=M.to_3x3()
        for o in h.ops:
            openings.append(dict(home=h.id,role=o.role,kind=o.kind,floor=o.floor,facade=o.facade,state=o.state,width_m=round(o.a1-o.a0-.09 if o.kind in ('window',) else (getattr(o,'clear_width',o.a1-o.a0-.02)),3),height_m=round(o.z1-o.z0-(.09 if o.kind=='window' else .0),3),sill_m=o.z0,head_m=o.z1,span_home=[o.a0,o.a1],leaf=getattr(o,'leaf',None),slide_only=o.kind=='roller'))
        for f in h.furniture:
            p=M@V((f['u'],f['v'],f['z']));d=R@V((f['face'][0],f['face'][1],0));yaw=math.degrees(math.atan2(d.x,-d.y))
            furniture.append(dict(home=h.id,prop_id=f['prop_id'],position=[round(p.x,4),round(p.y,4),round(p.z,4)],yaw_deg=round(yaw+f.get('rotate',0),3),lootable=f['lootable'],**({'kitchen_slot':f['kitchen_slot']} if 'kitchen_slot' in f else {})))
        for sl in h.kitchen_slots:
            p=M@V((sl['u'],sl['v'],sl['z']));d=R@V((sl['face'][0],sl['face'][1],0))
            kitchens.append(dict(home=h.id,run=sl['run'],index=sl['index'],type=sl['type'],width_m=sl['width_m'],baked=sl['baked'],prop_id=sl['prop_id'],
                                 position=[round(p.x,4),round(p.y,4),round(p.z,4)],yaw_deg=round(math.degrees(math.atan2(d.x,-d.y)),3)))
        if h.north:
            r=h.garage_rect;cs=[M@V((r[0],r[1],0)),M@V((r[2],r[3],0))]
            garages.append(dict(home=h.id,footprint=[min(c.x for c in cs),min(c.y for c in cs),max(c.x for c in cs),max(c.y for c in cs)],shutter_clear_height_m=1.1,slide_only=True))
    bpy.context.view_layer.update();cols=[o for o in bpy.context.scene.objects if o.name.startswith('COL_')]
    rows=C.export_collision(OUT/'collision_houses.json',cols)
    for row in rows:
        if 'Privacy' in row['name']:row['exception']='privacy_screen'
    payload=json.loads((OUT/'collision_houses.json').read_text());payload['volumes']=rows;C.write(OUT/'collision_houses.json',payload)
    checks=qa(rows,homes)
    C.export_glb(OUT/'houses.glb',[root]+objs,lighting='RAW');externalize(OUT/'houses.glb',C.HERE/'textures')
    bpy.ops.wm.save_as_mainfile(filepath=str(OUT/'houses.blend'))
    C.write(OUT/'houses_report.json',dict(design='2026-10-11 rebuild: one home design on a 1.2 m facade module, party wall halves per home, real GF living room + kitchen-diner, hall stair to a gallery landing',triangles=counts,total_triangles=sum(counts.values()),collision_volumes=len(rows),openings=openings,furniture=furniture,attached_garages=garages,qa=checks,
        kitchens=dict(layout='kitchens.json',grid_m=KITCHEN['grid_m'],base=KITCHEN['base'],wall=KITCHEN['wall'],tall=KITCHEN['tall'],props=KITCHEN['props'],
                      slots_note='position = bottom centre of the module at half its depth from the wall; yaw = its front direction (front = -Y at yaw 0)',slots=kitchens),
        module=dict(panel_m=MOD,long_facade_joints_home_v=GRID_L,gable_joints_home_u=GRID_G,gf=dict(sill_m=GF_SILL,head_m=GF_HEAD),uf=dict(sill_m=UF_SILL,head_m=UF_HEAD),door_head_m=DOOR_HEAD),
        heights=dict(gf_floor=ZF,uf_slab_bottom=ZS,uf_floor=ZU,uf_ceiling=ZC,eaves=ZE,ridge=RIDGE,hard_ceiling=10.0),party_wall_m=.30,interior_partition_m=TI,outer_wall_m=TO,
        stair=dict(home_u=[STAIR_U0,STAIR_U1],home_v=[STAIR_V0,PC-.15],width_m=PC-.15-STAIR_V0,rise_m=ZU,run_m=STAIR_U1-STAIR_U0,slope_deg=round(math.degrees(math.atan(ZU/(STAIR_U1-STAIR_U0))),2)),
        timber_front=[h.id for h in homes if h.timber],origin=layout['origin'],closed_party_wall_y=layout['party_wall_y'],
        collision_by_material={p:sum(r['phys']==p for r in rows) for p in sorted({r['phys'] for r in rows})},thinnest_volumes=sorted([dict(name=r['name'],phys=r['phys'],thickness_m=r['thickness_m']) for r in rows],key=lambda r:r['thickness_m'])[:10]))
    print('HOUSES_READY',counts,len(rows),checks,flush=True)
    if '--render' in sys.argv:
        cam=C.stage();bpy.context.scene.cycles.samples=12
        for o in bpy.context.scene.objects:
            if o.name.startswith('COL_'):o.hide_render=True
        for name,eye,target,lens in (('houses_front_west',(369.0,654.0,1.7),(356.0,645.0,4.0),24),('houses_front_east',(371.0,636.0,1.7),(384.0,645.0,4.0),24),('houses_garden_west',(338.0,640.0,1.7),(350.35,645.0,4.0),24),('houses_aerial',(418.0,600.0,40.0),(370.0,645.0,3.0),30)):
            cam.location=eye;cam.rotation_euler=(V(target)-V(eye)).to_track_quat('-Z','Y').to_euler();cam.data.lens=lens
            bpy.context.scene.render.filepath=str(C.HERE/('renders/'+name+'.png'));bpy.ops.render.render(write_still=True)
def qa(rows,homes):
    """Sample the exported collision: openings clear at standing height, walls closed where they should be."""
    def inside_vol(r,p):return all(V(q[:3]).dot(p)<=q[3]+.0002 for q in r['planes'])
    solid=[r for r in rows if r['kind']!='player_clip' and r['phys']!='glass']
    blocked=lambda p:any(inside_vol(r,p) for r in solid)
    out=dict(samples=0,failures=[])
    def need(cond,msg):
        out['samples']+=1
        if not cond:out['failures'].append(msg)
    for h in homes:
        M=block_matrix(h)
        for o in h.ops:
            if o.facade not in h.FACADE:continue
            axis,sign,cout,cin=h.FACADE[o.facade];cm=(cout+cin)/2
            zs=[o.z0+.25,(o.z0+o.z1)/2,o.z1-.15] if o.kind!='window' else [(o.z0+o.z1)/2]
            for a in (o.a0+.12,(o.a0+o.a1)/2,o.a1-.12):
                for z in zs:
                    p=[0,0,z];p[axis]=cm+sign*.1;p[1-axis]=a
                    if o.kind=='patio':
                        if a<(o.a0+o.a1)/2 and not getattr(o,'fixed_broken',False):continue
                    need(not blocked(M@V(p)),(h.id,o.role,o.facade,a,z))
        # rooms connect: interior door centres clear at 1.0 m and 1.8 m
        for u,v,z in ((4.88,3.6,1.0),(4.88,9.8,1.0),(8.55,8.84,1.0),(3.29,5.3,ZU+1.0),(3.29,10.15,ZU+1.0),(4.61,7.15,ZU+1.0),(8.26,9.65,ZU+1.0),(4.88,3.6,1.85),(9.7,10.1,1.85)):
            need(not blocked(M@V((u,v,z))),(h.id,'door',u,v,z))
        # stair: a standing player fits above the ramp all the way up (headroom under the slab and in the well)
        for k in range(1,18):
            u=STAIR_U1-(k/18)*(STAIR_U1-STAIR_U0);z=ZU*(STAIR_U1-u)/(STAIR_U1-STAIR_U0)
            for dz in (.3,1.0,1.75):need(not blocked(M@V((u,11.4,z+dz))),(h.id,'stair headroom',round(u,2),round(z+dz,2)))
        # walls are closed between openings
        for u,v,z in ((.15,1.6,1.5),(.15,7.0,1.5),(D-.15,1.6,1.5),(D-.15,9.0,4.6),(5.0,.15,4.6),(5.0,PC-.07,1.5),(5.0,PC-.07,8.0)):
            need(blocked(M@V((u,v,z))),(h.id,'wall missing',u,v,z))
    return out
if __name__=='__main__':main()
