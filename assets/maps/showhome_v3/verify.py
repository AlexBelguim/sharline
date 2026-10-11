"""Independent serialized-asset QA. Run with Python after CORE_READY; --library-only is safe during assembly."""
import argparse, collections, hashlib, json, math, struct, sys
from pathlib import Path
import numpy as np
from gltf_shared import read

HERE=Path(__file__).resolve().parent
ROOT=HERE.parents[2]
PHYS={'glass','wood_thin','wood_thick','sheet_metal','metal_heavy','drywall','concrete','brick','cladding','foliage_thin','foliage_dense','fabric','plastic','soil','grass','gravel','sand','asphalt','paving','water'}
G=np.array([[1,0,0],[0,0,-1],[0,1,0]])
FAIL=[];WARN=[];STATS={};FILES={};PROPS={}
_pg=HERE/'placements.generated.json'
PLACED_IDS={i['prop_id'] for i in json.loads(_pg.read_text())['instances']} if _pg.exists() else set()

def check(ok,message,detail=None):
    if not ok:FAIL.append(dict(check=message,detail=detail))
    return bool(ok)

def jsonfile(path):
    path=Path(path);FILES[str(path.relative_to(ROOT))]=hashlib.sha256(path.read_bytes()).hexdigest()
    return json.loads(path.read_text(encoding='utf8'))

def matrix(n):
    if 'matrix' in n:return np.array(n['matrix']).reshape(4,4).T
    x,y,z,w=n.get('rotation',[0,0,0,1])
    r=np.array([[1-2*(y*y+z*z),2*(x*y-z*w),2*(x*z+y*w)],[2*(x*y+z*w),1-2*(x*x+z*z),2*(y*z-x*w)],[2*(x*z-y*w),2*(y*z+x*w),1-2*(x*x+y*y)]])
    m=np.eye(4);m[:3,:3]=r@np.diag(n.get('scale',[1,1,1]));m[:3,3]=n.get('translation',[0,0,0]);return m

class GLB:
    def __init__(self,path,paint=False):
        self.path=Path(path);self.j,self.buf=read(path);self.parents={c:i for i,n in enumerate(self.j['nodes']) for c in n.get('children',[])};self.worlds={}
        raw=self.path.read_bytes();FILES[str(self.path.relative_to(ROOT))]=hashlib.sha256(raw).hexdigest()
        check(struct.unpack_from('<III',raw)==(0x46546c67,2,len(raw)),'GLB header',str(self.path))
        for view in self.j.get('bufferViews',[]):check(view.get('byteOffset',0)+view['byteLength']<=len(self.buf),'GLB buffer bounds',str(self.path))
        for im in self.j.get('images',[]):
            check('uri' in im and (self.path.parent/im['uri']).is_file(),'External image resolves',dict(file=str(self.path),image=im))
        for mat in self.j.get('materials',[]):
            check(mat.get('extras',{}).get('phys') in PHYS,'Material phys',dict(file=str(self.path),material=mat.get('name')))
        count=0
        for mesh in self.j.get('meshes',[]):
            for primitive in mesh['primitives']:
                count+=1;at=primitive['attributes'];n=self.j['accessors'][at['POSITION']]['count']
                needs_paint=paint(mesh['name']) if callable(paint) else paint
                for key in ('POSITION','NORMAL','TEXCOORD_0')+ (('COLOR_0',) if needs_paint else ()):
                    if not check(key in at,'Required vertex attribute',dict(file=str(self.path),mesh=mesh['name'],attribute=key)):continue
                    arr=self.access(at[key]);check(len(arr)==n and np.isfinite(arr).all(),'Finite consistent vertex data',dict(file=str(self.path),mesh=mesh['name'],attribute=key))
                for key in ('TANGENT','COLOR_0'):
                    if key in at:check(np.isfinite(self.access(at[key])).all(),'Finite optional vertex data',dict(file=str(self.path),mesh=mesh['name'],attribute=key))
                if 'indices' in primitive:check(self.access(primitive['indices']).max()<n,'Triangle index bounds',str(self.path))
        self.primitive_count=count

    def access(self,i):
        a=self.j['accessors'][i];v=self.j['bufferViews'][a['bufferView']];dt=np.dtype({5126:'<f4',5125:'<u4',5123:'<u2',5121:'u1',5122:'<i2',5120:'i1'}[a['componentType']]);num={'SCALAR':1,'VEC2':2,'VEC3':3,'VEC4':4,'MAT4':16}[a['type']]
        return np.ndarray((a['count'],num),dtype=dt,buffer=self.buf,offset=v.get('byteOffset',0)+a.get('byteOffset',0),strides=(v.get('byteStride',num*dt.itemsize),dt.itemsize))

    def world(self,i):
        if i not in self.worlds:self.worlds[i]=(self.world(self.parents[i]) if i in self.parents else np.eye(4))@matrix(self.j['nodes'][i])
        return self.worlds[i]

    def points(self,select=lambda name:True):
        out=[]
        for i,n in enumerate(self.j['nodes']):
            if 'mesh' not in n or not select(n.get('name','')):continue
            for p in self.j['meshes'][n['mesh']]['primitives']:
                vs=self.access(p['attributes']['POSITION']);out.append((np.c_[vs,np.ones(len(vs))]@self.world(i).T)[:,:3]@G.T)
        return np.vstack(out) if out else np.empty((0,3))

def collision(path):
    rows=jsonfile(path)['volumes'];actual=[]
    for r in rows:
        vs=np.array(r['vertices']);ps=np.array(r['planes']);norms=np.linalg.norm(ps[:,:3],axis=1)
        check(r['phys'] in PHYS,'Collision phys',r['name']);check(np.isfinite(vs).all() and np.isfinite(ps).all(),'Collision finite',r['name'])
        check(np.allclose(norms,1,atol=.0002),'Unit collision planes',r['name'])
        check((vs@ps[:,:3].T-ps[:,3]).max()<(.002 if '__' in r['name'] else .00025),'Convex collision planes contain vertices',r['name'])
        spans=np.ptp(vs@(ps[:,:3]/norms[:,None]).T,axis=0);thin=float(spans.min());actual.append((thin,r['name'],r['phys']))
        check(thin>=.00485,'Collision minimum 5mm thickness',dict(name=r['name'],actual_m=thin))
        check(abs(thin-r['thickness_m'])<.00015,'Serialized thickness matches geometry',r['name'])
        check(np.allclose(vs.min(0),r['aabb']['min'],atol=.00002) and np.allclose(vs.max(0),r['aabb']['max'],atol=.00002),'Collision AABB matches vertices',r['name'])
    return rows,sorted(actual)

def library():
    cat=jsonfile(ROOT/'assets/props/catalog.json')['props'];entries=[e for e in cat if 'showhome_v3' in e.get('tags',[])];check(len(entries)>=35,'Required v3 library entries retained',len(entries));check(len({e['id'] for e in entries})==len(entries),'Unique library ids')
    low=[];opened=0;slots=0;vehicles={};skin=[];glass=[]
    for e in entries:
        props=[]
        for key in ('glb','lod1'):props.append(GLB(ROOT/'assets'/e[key]))
        rows,thin=collision(ROOT/'assets'/e['collision']);low.extend(thin);names={n.get('name') for n in props[0].j['nodes']}
        PROPS[e['id']]=(props[0],rows,e)
        check(len(rows)==e['collision_volumes'],'Catalog collision count',e['id'])
        for lod in props:
            ln={n.get('name') for n in lod.j['nodes']}
            for p in e['openable_parts']:check(p['name'] in ln,'LOD moving part retained',dict(prop=e['id'],part=p['name'],file=str(lod.path)))
            for slot in e['loot_slots']:check(slot in ln,'LOD loot slot retained',dict(prop=e['id'],slot=slot,file=str(lod.path)))
        opened+=len(e['openable_parts']);slots+=len(e['loot_slots'])
        for r in rows:check(r['parent'] in names,'Collision moving/root parent resolves',dict(prop=e['id'],volume=r['name'],parent=r['parent']))
        for p in e['openable_parts']:
            check(any(r['parent']==p['name'] for r in rows),'Moving part has moving collision',dict(prop=e['id'],part=p['name']))
        if e['id'] in ('city_car','moving_truck') and not e.get('source','').startswith('TRELLIS'):
            counts=collections.Counter(r['phys'] for r in rows);vehicles[e['id']]=dict(counts)
            check(all(counts[p]>0 for p in ('glass','sheet_metal','metal_heavy')),'Vehicle has split body/glass/heavy collision',dict(prop=e['id'],materials=dict(counts)))
        for r in rows:
            if r['phys']=='sheet_metal':
                skin.append(r['thickness_m']);(WARN.append(dict(check='Sheet-metal skin over 12 mm (prop audit rebuilds)',prop=e['id'],volume=r['name'],thickness_m=r['thickness_m'])) if r['thickness_m']>.0125 else None)
            if r['phys']=='glass':
                # props this map does not place, or that other agents build (e.g. the furniture sets' dresser mirror),
                # only warn
                glass.append(r['thickness_m'])
                if e['id'] in PLACED_IDS and e.get('source','').startswith('original procedural v3'):check(.00485<=r['thickness_m']<=.0202,'Glass pane uses thin convex collision',dict(prop=e['id'],volume=r['name'],thickness_m=r['thickness_m']))
                elif not .00485<=r['thickness_m']<=.0202:WARN.append(dict(check='Glass pane thicker than 20 mm (a prop this map does not place or another agent builds)',prop=e['id'],volume=r['name'],thickness_m=r['thickness_m']))
    if min(glass)<.0098:WARN.append(dict(check='Sloped/bevelled glass prism minimum span is slightly below nominal 10mm',actual_min_m=min(glass)))
    STATS['library']=dict(props=len(entries),moving_parts=opened,loot_slots=slots,thinnest=sorted(low)[:12],vehicle_materials=vehicles,sheet_metal_max_m=max(skin),glass_min_m=min(glass),glass_max_m=max(glass))

def contains(r,p):return all(np.dot(n[:3],p)<=n[3]+.00015 for n in r['planes'])

def house_layout():return jsonfile(HERE/'layout.json')

def has_attached_garage(h):return h.get('attached_garage',h['id'].endswith('_south'))

def building_footprints():
    """Main blocks and attached garages of the rebuilt houses (world design metres)."""
    report=jsonfile(HERE/'kit/houses_report.json')
    return [[350.35,632.85,360.65,657.15],[379.35,632.85,389.65,657.15]]+[list(g['footprint']) for g in report['attached_garages']]

def home_point(h,u,v,z):
    """Home frame (u garden->drive, v gable->party line) to world, as build_houses.block_matrix."""
    b=24.3-v if h['id'].endswith('_north') else v
    x=389.65-u if h['centre'][0]>370 else 350.35+u
    return np.array([x,632.85+b,z])

def houses():
    glb=GLB(HERE/'kit/houses.glb',paint=True);rows,thin=collision(HERE/'kit/collision_houses.json');report=jsonfile(HERE/'kit/houses_report.json')
    check(not report['qa']['failures'] and report['qa']['samples']>300,'Builder opening/stair/wall samples pass',report['qa']['failures'][:10])
    glass=next((m for m in glb.j['materials'] if m.get('name')=='M_V3_WindowGlass'),{})
    check(glass.get('alphaMode')=='BLEND' and .05<=glass.get('pbrMetallicRoughness',{}).get('baseColorFactor',[0,0,0,1])[3]<=.4,'Window glass ordinary transparent BLEND material',glass.get('name'))
    check(any(m.get('name')=='M_SH_PrintedConcrete' and abs(m.get('normalTexture',{}).get('scale',0)-.25)<1e-6 for m in glb.j['materials']),'Printed concrete keeps its game normal strength')
    ops=report['openings'];layout=house_layout()
    for floor,sill,head in (('GF',.8,2.4),('UF',4.0,5.6)):
        ws=[o for o in ops if o['kind']=='window' and o['floor']==floor and o['role'] in ('street_window','street_upper_window','garden_window','gable_window')]
        check(ws and all(o['sill_m']==sill and o['head_m']==head for o in ws),'One window sill/head line per floor',dict(floor=floor,odd=[o for o in ws if (o['sill_m'],o['head_m'])!=(sill,head)]))
    for h in layout['houses']:
        mine=[o for o in ops if o['home']==h['id']]
        check(sum(o['role']=='front_door' for o in mine)==1 and sum(o['role']=='garden_door' and o['width_m']>1 for o in mine)==1,'One front door and one patio door per home',h['id'])
        check(all((o['span_home'][1]-o['span_home'][0])%1.2<1e-6 or abs((o['span_home'][1]-o['span_home'][0])%1.2-1.2)<1e-6 for o in mine if o['facade'] in ('garden','drive','gable')),'Openings span whole 1.2 m panels',h['id'])
        p=home_point(h,5.0,12.07,1.5);check(any(r['phys']=='concrete' and contains(r,p) for r in rows),'Solid party wall half',h['id'])
        p=home_point(h,5.15,.15,8.0);check(any(r['phys'] in ('cladding','concrete') and contains(r,p) for r in rows),'Gable / loft end closed',h['id'])
        if has_attached_garage(h):
            for label,(u,v,z),phys in (('shutter',(10.3-.172,-3.15,2.0),'sheet_metal'),('street glass',(5.0,-5.85+.037,3.7),'glass'),('drive glass',(10.3-.04,-3.0,3.7),'glass'),('privacy screen',(.18,-3.0,4.7),'wood_thin')):
                pt=home_point(h,u,v,z);check(any(contains(r,pt) and r['phys']==phys for r in rows),'Positive garage collision',dict(home=h['id'],part=label))
            pt=home_point(h,10.3-.172,-3.15,.5);check(not any(contains(r,pt) for r in rows if r['kind']!='player_clip'),'Garage shutter slide gap open',h['id'])
            check(any(r['name'].startswith('COL_'+h['id']+'_GaragePrivacy') and r.get('exception')=='privacy_screen' for r in rows),'Privacy screen exception serialized',h['id'])
    check({g['home'] for g in report['attached_garages']}=={h['id'] for h in layout['houses'] if has_attached_garage(h)},'Attached garages belong to selected homes')
    STATS['houses']=dict(collision_volumes=len(rows),triangles=report['total_triangles'],builder_samples=report['qa']['samples'],thinnest=thin[:8])

def overlap(a,b):return min(a[2],b[2])-max(a[0],b[0])>.001 and min(a[3],b[3])-max(a[1],b[1])>.001

def ground():
    glb=GLB(HERE/'kit/ground.glb',paint=lambda name:name.startswith('SH3_Ground_'));rows,thin=collision(HERE/'kit/collision_ground.json');surfs=[r for r in rows if r['name'].startswith('COL_Surface_')];footprints=building_footprints()
    pts=glb.points(lambda name:name.startswith('SH3_Ground_'));check(np.allclose(pts.min(0),[290,600,0],atol=.001) and np.allclose(pts.max(0),[450,house_layout()['origin'][1]+house_layout()['size'][1],.008],atol=.001),'Ground GLB affine world bounds',[pts.min(0).tolist(),pts.max(0).tolist()])
    for i,node in enumerate(glb.j['nodes']):
        if 'mesh' not in node or not node.get('name','').startswith('SH3_Ground_'):continue
        for prim in glb.j['meshes'][node['mesh']]['primitives']:
            at=prim['attributes'];colors=glb.access(at['COLOR_0']);ca=glb.j['accessors'][at['COLOR_0']]
            if ca.get('normalized'):colors=colors/np.iinfo(colors.dtype).max
            check(colors.shape[1]==4 and colors.min()>=-.0001 and colors.max()<=1.0001,'Ground RGBA masks in independent 0..1 range',node['name'])
            vs=glb.access(at['POSITION']);vs=(np.c_[vs,np.ones(len(vs))]@glb.world(i).T)[:,:3]@G.T;ix=glb.access(prim['indices']).reshape(-1,3);centres=vs[ix].mean(axis=1)
            for f in footprints:
                count=int(((centres[:,0]>f[0]+.001)&(centres[:,0]<f[2]-.001)&(centres[:,1]>f[1]+.001)&(centres[:,1]<f[3]-.001)).sum());check(count==0,'Ground art triangle centres stay out of building holes',dict(mesh=node['name'],footprint=f,intruding_triangles=count))
    check(bool(surfs),'Ground uses exact compact surface collision')
    rects=[(r['aabb']['min'][0],r['aabb']['min'][1],r['aabb']['max'][0],r['aabb']['max'][1]) for r in surfs]
    for i,r in enumerate(surfs):
        check(not any(overlap(rects[i],f) for f in footprints),'Ground surface stays out of building holes',dict(volume=r['name'],phys=r['phys'],rect=rects[i]))
        for k in range(i):check(not overlap(rects[i],rects[k]),'Ground surface collision does not overlap',dict(first=r['name'],second=surfs[k]['name']))
    for mat in glb.j['materials']:
        if not mat.get('name','').startswith('M_GND_'):continue
        ex=mat.get('extras',{});payload=json.loads(ex.get('showhome_ground_blend','{}'))
        check(ex.get('showhome_ground_colour0')=='blend_masks' and ex.get('showhome_ground_opacity')==1,'Ground mask material extras',mat['name'])
        check(payload.get('vertex_colour_is_albedo') is False and payload.get('colour_attribute_glTF')=='COLOR_0' and payload.get('order')==['R','G','B','A'],'Ground RGBA mask convention',mat['name'])
        check(mat.get('alphaMode','OPAQUE')=='OPAQUE','Ground remains opaque',mat['name'])
        contract=payload.get('contract','');target=(HERE/'ground_blend_contract.json').resolve()
        check(any(candidate.resolve()==target and candidate.is_file() for candidate in (ROOT/contract,ROOT/'assets'/contract)),'Ground references delivered v3 contract',dict(material=mat['name'],contract=contract))
    STATS['ground']=dict(collision_volumes=len(rows),surface_rectangles=len(surfs),surface_materials=dict(collections.Counter(r['phys'] for r in surfs)),thinnest=thin[:8])

def placements():
    path=HERE/'placements.reference.json'
    if not path.exists():path=HERE/'placements.generated.json'
    data=jsonfile(path);items=data['instances'];check(len({r['id'] for r in items})==len(items),'Unique prop-instance ids')
    for key in ('player_clips','spawns','extracts','loot_spots','decals'):
        marker=data.get(key,[]);check(len({r['id'] for r in marker})==len(marker),'Unique editable marker ids',key)
    for r in items:check(.8<=r['scale']<=1.25,'Instance scale inside the build-mode range',r['id'])
    layout=house_layout();party=layout['party_wall_y']
    gates=[r for r in items if r['prop_id']=='privacy_gate' and abs(r['position'][1]-party)<.001]
    check(len(gates)==2,'One divider gate per garden pair',[g['position'] for g in gates])
    fol=jsonfile(HERE/'kit/foliage.json');byname={f['name']:f for f in fol}
    def box(n):f=byname.get('FOL_hedge_'+n);return None if f is None else (f['aabb']['min'],f['aabb']['max'])
    w,e,s_,rw,re_=box('west'),box('east'),box('south_back'),box('roadside_west'),box('roadside_east')
    if check(None not in (w,e,s_,rw,re_),'Boundary hedges present'):
        check(w[0][1]<=s_[0][1]+.001 and e[0][1]<=s_[0][1]+.001 and rw[0][0]<=w[0][0]+.001 and re_[1][0]>=e[1][0]-.001,'Boundary hedges overlap at every joint (no gaps)')
    clips={c['id']:c for c in data['player_clips']}
    check(set(clips)>={'clip_west','clip_east','clip_south','clip_north'} and 'ceiling' not in clips,'Four boundary clips and no ceiling',sorted(clips))
    check(all(c['kind']=='player_clip' and c['mode']=='tdm' and c['max'][2]-c['min'][2]>=40 for c in clips.values()),'Boundary clips are tall TDM player clips')
    if w and set(clips)>={'clip_west','clip_east','clip_south','clip_north'}:
        check(clips['clip_west']['min'][0]>=w[1][0]-.001 and clips['clip_east']['max'][0]<=e[0][0]+.001 and clips['clip_south']['min'][1]>=s_[1][1]-.001 and clips['clip_north']['max'][1]<=rw[0][1]+.001,'Clips run just inside the hedge line')
    check(not any(r['prop_id']=='concrete_barrier' for r in items),'Street closure is the clip, not concrete barriers')
    mark=json.loads((HERE/'layout.json').read_text())['marked_blue_car']['position']
    marked=[r for r in items if r['prop_id'].startswith('suv_car') and math.dist(r['position'][:2],mark[:2])<.05];check(len(marked)==1,'Marked road position has its car (the slate SUV)')
    report=jsonfile(HERE/'kit/houses_report.json')
    # the front-garden gates sit on the picket lines (x 364.15 / 375.85); side gates (NW, NE) stand elsewhere
    front_gates=[r for r in items if r['prop_id']=='garden_gate' and min(abs(r['position'][0]-364.15),abs(r['position'][0]-375.85))<.05]
    check(len(front_gates)==4,'Every front garden has its gate',[g['position'] for g in front_gates])
    STATS['placements']=dict(instances=len(items),decals=len(data.get('decals',[])),source_file=path.name,front_gates=len(front_gates),clips=sorted(clips),handed_off=(HERE/'HANDOFF.json').exists())

def assembled():
    rows,thin=collision(HERE/'collision_assembled_qa.json');by_name={r['name']:r for r in rows};data=jsonfile(HERE/'placements.generated.json');checked=0;H=np.eye(4);H[:3,:3]=G
    fixed=jsonfile(HERE/'kit/collision_houses.json')['volumes']+jsonfile(HERE/'kit/collision_ground.json')['volumes'];payload=jsonfile(HERE/'collision.json')['volumes']
    check(len(payload)==len(fixed),'Fixed runtime collision count matches latest source kit',dict(runtime=len(payload),source=len(fixed)))
    for volume in fixed:
        target=by_name.get(volume['name'])
        if not check(target is not None,'Latest fixed source collision exists in assembly',volume['name']):continue
        expected=np.array(volume['vertices']);actual=np.array(target['vertices']);distances=np.linalg.norm(expected[:,None,:]-actual[None,:,:],axis=2)
        check(float(distances.min(axis=1).max())<.0004 and float(distances.min(axis=0).max())<.0004,'Assembled fixed collision matches latest source world geometry',volume['name'])
    catalog={e['id']:e for e in jsonfile(ROOT/'assets/props/catalog.json')['props']}
    for inst in data['instances']:
        if inst['prop_id'] not in PROPS:
            e=catalog[inst['prop_id']];PROPS[e['id']]=(GLB(ROOT/'assets'/e['glb']),collision(ROOT/'assets'/e['collision'])[0],e)
        source,local,entry=PROPS[inst['prop_id']];angle=math.radians(inst['yaw_deg']);c,s=math.cos(angle),math.sin(angle);T=np.eye(4);T[:3,:3]=np.array([[c,-s,0],[s,c,0],[0,0,1]])*inst['scale'];T[:3,3]=inst['position'];deltas={}
        if entry['category']=='containers' and not inst['lootable']:
            for i,node in enumerate(source.j['nodes']):
                if not node.get('name','').startswith('OPEN_'):continue
                props=node.get('extras',{});old=H@source.world(i)@np.linalg.inv(H);closed=np.eye(4);closed[:3,3]=props.get('closed_location',old[:3,3]) if node['name'].startswith('OPEN_DRAWER_') else old[:3,3];deltas[node['name']]=closed@np.linalg.inv(old)
        for volume in local:
            name='COL_'+inst['id']+'__'+volume['name'];target=by_name.get(name)
            if not check(target is not None,'Assembled instance collision exists',name):continue
            vs=np.array(volume['vertices']);expected=(np.c_[vs,np.ones(len(vs))]@(T@deltas.get(volume['parent'],np.eye(4))).T)[:,:3];actual=np.array(target['vertices'])
            distances=np.linalg.norm(expected[:,None,:]-actual[None,:,:],axis=2)
            check(float(distances.min(axis=1).max())<.002 and float(distances.min(axis=0).max())<.002,'Assembled prop affine pose/scale matches source collision',name);checked+=1
    STATS['assembled']=dict(collision_volumes=len(rows),fixed_source_volumes_compared=len(fixed),prop_volumes_compared_to_source=checked,thinnest=thin[:8])

def main():
    parser=argparse.ArgumentParser();parser.add_argument('--library-only',action='store_true');args=parser.parse_args()
    stages=[library] if args.library_only else [library,houses,ground,placements,assembled]
    for stage in stages:
        try:stage()
        except Exception as exc:FAIL.append(dict(check=stage.__name__+' raised',detail=str(exc)))
    report=dict(schema=1,scope='library only' if args.library_only else 'final serialized core and v3 library props',passed=not FAIL,failures=FAIL,warnings=WARN,stats=STATS,input_sha256=FILES)
    (HERE/'QA.json').write_text(json.dumps(report,indent=2)+'\n',encoding='utf8')
    print(json.dumps(dict(passed=not FAIL,failure_count=len(FAIL),failure_groups=dict(collections.Counter(r['check'] for r in FAIL)),failures=FAIL[:30],stats={k:{x:y for x,y in v.items() if x!='thinnest'} for k,v in STATS.items()}),indent=2))
    return 0 if not FAIL else 1

if __name__=='__main__':sys.exit(main())
