"""Blender 5.2 in background mode. Everything is local to the sampling room's
southwest corner. Convert to the Sanderling's design frame only at export."""
from pathlib import Path
import sys
import bpy
import numpy as np
from math import sin, cos, pi, tau, degrees
from mathutils import Vector
sys.path.insert(0,str(Path(__file__).resolve().parent))
import berth_one as b
from berth_one import box, rod, run, sheet, flat, noise, pbr, stamp, clamp, tint
from berth_one import steel, edge, iron, tar, blue, red, gold, dark, white, wood

b.FONT.update({'6':[14,16,16,30,17,17,14], 'X':[17,17,10,4,10,17,17],
               'Z':[31,1,2,4,8,16,31], 'J':[7,2,2,2,2,18,12],
               'Q':[14,17,17,17,21,18,13], '+':[0,4,4,31,4,4,0]})
navy=flat('Marine',(.026,.073,.118),.42,.24)
cyan=flat('Coolant',(.066,.418,.436),.28,.27)
cream=flat('Enamel',(.689,.735,.68),.4,.15)
chrome=flat('Inox',(.455,.512,.52),.26,.78)
ice=flat('Ice',(.28,.537,.622),.3,.14)
paper=flat('Forms',(.853,.798,.649),.86)
screen=flat('Screen',(.008,.028,.044),.24)
led=b.bc.material('B1_Status',(.147,.975,.883),.22,emission=(.1,.97,.85),emission_strength=5.)
alert=b.bc.material('B1_Hold',(.98,.288,.041),.29,emission=(1.,.28,.03),emission_strength=3.5)
S,E,N,W=(0,-1,0),(1,0,0),(0,1,0),(-1,0,0)
UP=(0,0,1)
rng=np.random.default_rng(312)
ink=(.054,.155,.211)
milk=(.934,.946,.859)
sea=(.216,.781,.794)
heat=(1.,.42,.168)
sun=(.978,.71,.227)

def graphics():
    # Vector-like enamel plates and printed labels. One shared colour atlas.
    w,h=480,192
    atlas=np.empty((5*h,4*w,3),'f')
    y,x=np.indices((h,w),dtype='f')
    x/=w
    y/=h
    def rect(u,v,a,d,c):
        tile[round(h*v):round(h*(v+d)),round(w*u):round(w*(u+a))]=c
    def label(u,v,a,d,s,c):
        tile[stamp(x,y,u,v,a,d,s)]=c
    for i,(major,minor,base,fg,line) in enumerate([
        ('COLD CHAIN','C-03   SANDERLING',ink,milk,sea),
        ('03','SAMPLE',sea,ink,ink),
        ('SCTU 1837','HOLD   BERTH 00',ink,milk,heat),
        ('02 C','TEMP   NOMINAL',ink,sea,milk),
        ('CREW EXIT','NORTH',ink,milk,sea),
        ('RINSE','FRESH WATER',ink,milk,sea),
        ('SAMPLES','02 - 04 C',milk,ink,ink),
        ('03','SEALED',ink,milk,sun),
        ('SANDERLING','COLD TRANSFER',ink,milk,sea),
        ('LOCKED','RELEASE REQD',(.734,.202,.085),milk,milk),
        ('00','REROUTE',heat,ink,ink),
        ('CHAIN LOG','SCTU 1837',milk,ink,ink),
        ('POWER','440 V',sun,ink,ink),
        ('HF  18','WORK CHANNEL',ink,sea,milk),
        ('THERMAL','LOGGER  03',milk,ink,ink),
        ('DISPATCH','BERTH  01',ink,milk,sea),
        ('SCTU 1837','COLD   HF',milk,ink,ink),
        ('C-03','PORT SIDE',ink,milk,sea),
        ('SEALED','CHECK TAG',ink,milk,sun),
        ('03','TRANSFER',ink,milk,sea)]):
        row,col=divmod(i,4)
        tile=atlas[row*h:(row+1)*h,col*w:(col+1)*w]
        tile[:]=base
        if i in (1,7,18):
            # Two manifest pages and the amended release, kept under one atlas.
            tile[:]=(.868,.853,.765)
            rect(.032,.796,.936,.166,ink)
            label(.059,.819,.49,.108,('SHIP LOG' if i==1 else 'COLD LOG' if i==7 else 'REROUTE'),milk)
            label(.636,.826,.289,.083,'SCTU 1837',sea)
            for k in range(6):
                v=.674-.095*k
                rect(.069,v,.147+.05*((k+i)%3),.032,ink)
                rect(.364,v,.121+.092*((k*2+i)%4),.026,ink)
                rect(.809,v,.114,.032,ink)
                rect(.056,v-.034,.889,.009,(.61,.62,.569))
            if i!=1:
                rect(.469,.057,.342,.185,(.679,.172,.07))
                label(.495,.082,.268,.124,'HOLD' if i==7 else '00',milk)
            continue
        rect(.034,.079,.014,.842,line)
        label(.083,.392,min(.851,len(major)*.179),.446,major,fg)
        label(.087,.132,min(.838,len(minor)*.054),.134,minor,line)
        if i in (10,19):
            for j in range(3):
                rect(.603+.104*j,.394,.071,.419,line)
        if i in (11,14,16):
            for j in range(14):
                rect(.68+.018*j,.098,.006+.003*(j%3),.181,fg)
    return pbr('SampleSigns',atlas,rough=.44,metallic=.13)

signs=graphics()

def sign(i,c,n,w,h):
    up=Vector((0,1,0) if n==UP else UP)
    side=up.cross(Vector(n))
    row,col=divmod(i,4)
    pts,uv=[],[]
    for s in (0,1):
        for t in (0,1):
            pts.append(Vector(c)+side*((s-.5)*w)+up*((t-.5)*h))
            uv.append(((col+.004+.992*s)/4,(row+.011+.978*t)/5))
    return sheet(pts,signs,uv)

def panel(i,c,n,w,h):
    c=Vector(c)
    box(c,(.042,w,h) if n[0] else (w,.042,h),navy,.012)
    sign(i,c+Vector(n)*.023,n,w-.037,h-.027)

def coating(style):
    # Salted powder coat outside, soft washable panels inside and a rubber
    # floor with raised non-slip dots, traffic scuffs and a marked aisle.
    floor=style=='Floor'
    w,h=9.4,6.4 if floor else 2.99
    shape=(round(h*138),round(w*138))
    y,x=np.indices(shape,dtype='f')/138
    def field(a,d):
        return noise(shape,round(w/a),round(h/d))-.5
    grain=rng.random(shape,dtype='f')-.5
    fleck=field(.032,.026)*.51+.23*grain+.39*field(.071,.064)
    wash=field(.3,.55)*.48+field(.86,1.3)*.65
    streak=field(.062,.73)*.65+field(.21,.56)*.49
    rough=.59+.137*grain+.139*wash
    height=.076*grain+.088*fleck
    if floor:
        dot=clamp((.015-np.hypot((x+.028)%.056-.028,(y+.028)%.056-.028))*230)
        seam=clamp((.013-np.minimum(abs(x%1.3-.65),abs(y%1.25-.625)))*125)
        skids=clamp((.098-abs(abs(y-3.245+.04*np.sin(x))-.37))*14)
        f=.372+.057*wash+.068*fleck+.028*grain+.032*dot-.137*seam-.054*skids
        height+=.216*dot-.476*seam
        rgb=f[:,:,None]*np.array([.78,.947,1.01],'f')
        # Both routes meet at the north exit. Keep the centre of the aisle clean.
        aisle=(abs(y-3.2)<.878)|((abs(x-6.3)<.821)&(y>3.2))
        edge_y=(abs(abs(y-3.2)-.878)<.032)&((y<3.2)|(abs(x-6.3)>.821))
        edge_x=(abs(abs(x-6.3)-.821)<.032)&(y>4.078)
        wear=clamp(.97+2.42*fleck+.39*wash-seam*.91)
        tint(rgb,aisle*.27,(.222,.285,.328))
        tint(rgb,(edge_y|edge_x)*wear,sea)
        for cx in (1.25,8.15):
            direction=1 if cx>4 else -1
            for k in (-.166,.166):
                tint(rgb,(abs((x-cx+k)*direction-.106+.59*abs(y-3.2))<.039)*(abs(y-3.2)<.44)*wear,milk)
        for cx,cy,sx,sy in [(1.58,.63,1.2,.35),(3.39,.67,.45,.4),(6.3,.59,.8,.35),(8.25,1.,.8,.6),
                             (2.85,5.65,1.4,.45),(8.48,5.32,.3,.7)]:
            d=np.hypot(np.maximum(abs(x-cx)-sx,0),np.maximum(abs(y-cy)-sy,0))
            tint(rgb,.75*np.exp(-d*7),(.054,.075,.08))
        tint(rgb,clamp((.27-np.minimum(abs(x-4.7)*-1+4.7,3.2-abs(y-3.2)))*4)*.64,ink)
        damp=clamp((1.11-np.hypot(x-6.21,y-1.11)+.34*wash+.21*fleck)*4)
        rough-=.29*damp
        tint(rgb,.34*damp,ink)
    else:
        ext=style=='Outer'
        joint=abs((x+.47)%.94-.47)
        crease=clamp((.008-joint)*140)
        rib=clamp((.017-abs((x+.1175)%.235-.1175))*160) if ext else 0
        base=np.where((y<(.83 if ext else 1.02))[:,:,None],
                      np.array([.101,.287,.362] if ext else [.243,.44,.47],'f'),
                      np.array([.829,.847,.801] if ext else [.81,.876,.858],'f'))
        shade=.983+.067*wash+.058*fleck+.026*grain-.24*crease-.069*rib+.053*streak
        shade-=.19*np.exp(-y*6)+.11*np.exp(-(h-y)*6)
        rgb=base*shade[:,:,None]
        height-=crease*.38+rib*.23
        tint(rgb,((y>.83)&(y<.943) if ext else (y>1.02)&(y<1.097))*.94,sea)
        tint(rgb,((y>.989)&(y<1.022) if ext else (y>1.135)&(y<1.15))*.88,ink)
        # Wear follows the lower edge and seams rather than an even noise layer.
        salt=.275*streak+.45*field(.113,.079)+.29*field(.295,.382)
        rub=clamp(1.48-abs(y-(.78 if ext else .75))*.91)
        cut=clamp((fleck+.171*streak+.189*np.exp(-y*4)+.139*crease+.129*salt
                   +rub*.051-(.383 if ext else .444))*11)
        tint(rgb,cut*.83,(.385,.265,.161) if ext else (.28,.297,.305))
        tint(rgb,clamp((.36-y+.38*streak+.25*wash)*3)*.65,ink)
        fading=clamp((salt+.68*fleck-.183)*4)
        tint(rgb,.23*fading*clamp((1.04-y)*3),(.677,.66,.569))
        height-=cut*.16
        rough-=.11
    return pbr('C03'+style,rgb,height,clamp(rough),.13 if floor else .24)


def worktops():
    # Project at constant world scale. The cooler and the drawers share the
    # same powder coat, with long polishing marks on the stainless worktops.
    shape=(512,512)
    def finish(brushed):
        grain=rng.random(shape,dtype='f')-.5
        stain=noise(shape,16,16)-.5
        smears=noise(shape,42,7)-.5
        streaks=noise(shape,7,490)-.5
        grit=noise(shape,197,196)-.5
        wear=clamp((grit*.61+grain*.42+smears*.19-.385)*9)
        y,x=np.indices(shape,dtype='f')/512.
        for j in range(32):
            a,c=rng.random(2)*.82+.09
            d=x-a
            t=rng.random()*.071+.012
            scratch=clamp((.0018-abs(y-c+d*rng.uniform(-.45,.45)))*700)*clamp((t-abs(d))/t)
            wear=np.maximum(wear,scratch*clamp(grit*1.3+.64))
        if brushed:
            base=(.706,.744,.749)
            shade=1.+.138*streaks+.09*grain+.093*stain+.097*smears
            rough=.312+.17*streaks+.146*stain+.192*smears+.211*wear
            bump=.088*streaks+.036*grain-.194*wear
        else:
            base=(.859,.881,.837)
            shade=.97+.056*grain+.081*stain+.057*smears
            rough=.393+.16*grain+.136*stain+.159*smears+.129*wear
            bump=.047*grain+.033*grit-.286*wear
        paint=shade[:,:,None]*np.array(base,'f')
        tint(paint,wear*(.33 if brushed else .68),(.249,.264,.258))
        return pbr('C03Stainless' if brushed else 'C03Enamel',paint,bump,clamp(rough),.76 if brushed else .15)
    finishes={cream:finish(False),chrome:finish(True)}
    for ob in b.scene.objects:
        if ob.type!='MESH' or ob.active_material not in finishes:
            continue
        me=ob.data
        uv=me.uv_layers.active or me.uv_layers.new(name='UVMap')
        for face in me.polygons:
            i=max(range(3),key=lambda j: abs(face.normal[j]))
            a,c=[(1,2),(0,2),(0,1)][i]
            for k in face.loop_indices:
                p=ob.location+me.vertices[me.loops[k].vertex_index].co
                uv.data[k].uv=(p[a]/1.84,p[c]/1.84)
        ob.active_material=finishes[ob.active_material]
def room():
    # Coordinates are true to the existing shell, including both clear windows.
    inner,outer=coating('Inner'),coating('Outer')
    sheet([(x,y,.028) for x in (.141,9.259) for y in (.142,6.258)],coating('Floor'),
          [(x/9.4,y/6.4) for x in (.141,9.259) for y in (.142,6.258)])
    def wall(origin,dx,dy,length,holes):
        origin=Vector(origin)
        across=Vector((dx,dy,0))
        out=Vector((dy,-dx,0))
        def p(u,v,z):
            return origin+across*u+out*v+Vector((0,0,z))
        def beam(x,y,z,w,d,h,mat,bevel=.004):
            box(p(x,y,z),(w,d,h) if dx else (d,w,h),mat,bevel)
        spans=[]
        last=0.
        for a,b,lo,hi in holes:
            spans.append((last,a,0,2.99))
            if lo>.02:
                spans.append((a,b,0,lo))
            spans.append((a,b,hi,2.99))
            last=b
        spans.append((last,length,0,2.99))
        for a,b,lo,hi in spans:
            for v,mat in [(.161,outer),(-.162,inner)]:
                us=(a,b) if v>0 else (b,a)
                sheet([p(u,v,z) for u in us for z in (lo,hi)],mat,
                      [(u/9.4,z/2.99) for u in us for z in (lo,hi)])
            if lo==0:
                for v in (.18,-.18):
                    beam((a+b)*.5,v,.11,b-a,.044,.19,navy)
                    beam((a+b)*.5,v,.209,b-a,.045,.027,steel)
                if hi>1.3 and b-a>.72:
                    beam((a+b)*.5,.185,.58,b-a-.058,.053,.081,navy,.009)
            if hi==2.99:
                # The fascia runs uninterrupted above every aperture.
                for v in (.177,-.177):
                    beam((a+b)*.5,v,2.882,b-a,.06,.126,navy)
        for a,b,lo,hi in holes:
            door=lo==0
            for v in (-.202,.202):
                for u in (a-.073,b+.073):
                    beam(u,v,(lo+hi)*.5,.14,.088,hi-lo+.013,navy,.01)
                    beam(u,v*1.23,(lo+hi)*.5,.037,.021,hi-lo-.024,steel)
                    if door:
                        for k in range(3):
                            beam(u,v*1.257,1.12+k*.125,.1,.015,.065,gold)
                        for z in (.37,1.82,2.17):
                            rod(p(u,v,z),p(u,v*1.34,z),.023,chrome,8)
                beam((a+b)*.5,v,hi+.067,b-a+.31,.097,.14,navy,.008)
                if door:
                    beam((a+b)*.5,v*1.252,hi+.067,b-a-.03,.016,.051,cyan)
                else:
                    beam((a+b)*.5,v,lo-.047,b-a+.29,.146,.094,steel,.007)
                    beam(a+(b-a)*.7,v*.87,(lo+hi)*.5,.043,.049,hi-lo,iron)
            if door:
                beam((a+b)*.5,0,.026,b-a,.57,.021,steel)
                for k in range(9):
                    beam(a+.126+(b-a-.25)*k/8,-.028,.04,.074,.311,.007,tar,.001)
                beam((a+b)*.5,.56,2.908,b-a+.54,1.,.092,navy,.013)
                beam((a+b)*.5,1.056,2.904,b-a+.56,.049,.12,cyan,.01)
                beam((a+b)*.5,.712,2.848,.87,.17,.046,led)
                for u in (a-.12,b+.12):
                    rod(p(u,.236,2.492),p(u,.919,2.874),.027,steel)
                panel(0 if dx==0 else 4,p((a+b)*.5,.237,2.655),tuple(out),b-a+.09,.327)
                panel(4 if dx else (15 if dy<0 else 8),p((a+b)*.5,-.232,2.665),tuple(-out),1.39,.346)
                beam(a-.309,.227,1.414,.22,.141,.434,iron,.019)
                for k in range(4):
                    beam(a-.309,.304,1.418+k*.046,.153,.011,.019,steel)
                beam(a-.309,.309,1.296,.115,.016,.061,led)
        for x in (.014,length-.014):
            beam(x,.181,1.529,.177,.127,3.019,navy,.013)
            beam(x,.253,1.524,.083,.022,2.82,steel)
        if length>8:
            for x in (2.92,5.56,7.92):
                beam(x,.181,2.72,.36,.069,.056,steel)
    wall((0,0,0),1,0,9.4,[(4.6,8.4,1.22,2.14)])
    wall((9.4,0,0),0,1,6.4,[(2.25,4.15,0,2.36)])
    wall((9.4,6.4,0),-1,0,9.4,[(2.25,3.95,0,2.36),(5.05,7.95,1.05,2.13)])
    wall((0,6.4,0),0,-1,6.4,[(2.25,4.15,0,2.36)])
    for x,n,s in [(-.219,W,-1),(9.619,E,1)]:
        def face(y,z,w,h,d,m):
            box((x+s*d*.5,y,z),(d,w,h),m,.008)
        face(1.01,1.571,1.371,1.19,.092,navy)
        sign(19,(x+s*.096,1.01,1.521),n,1.24,.586)
        for j in range(3):
            face(1.01,2.031-.046*j,1.074,.019,.106,cyan)
        face(5.36,1.647,1.14,1.092,.094,navy)
        for j in range(10):
            face(5.36,1.177+.103*j,1.01,.047,.149,steel)
        face(5.36,.588,.62,.249,.109,iron)
        sign(12,(x+s*.112,5.36,.588),n,.584,.211)
        # Strapped service pipes terminate at the underside of the roof.
        for k,m in enumerate((chrome,cyan)):
            y=4.519+.134*k
            run([(x,y,.28),(x+.093*s,y,.35),(x+.093*s,y,2.67),(x,y,2.755)],.043,m)
            for h in (.48,1.089,1.686,2.505):
                rod((x+.093*s,y,h),(x+.093*s,y,h+.058),.054,iron)
    panel(8,(2.21,-.269,1.774),S,2.616,1.006)
    panel(17,(8.283,6.616,1.475),N,1.119,.576)
    # Tray, service returns and a pair of existing ceiling lamps at z 2.6.
    for j in range(11):
        box((.61+.818*j,3.2,2.974),(.807,6.042,.024),cream,.004)
    for y in (.46,1.713,4.676,5.96):
        box((4.7,y,2.85),(9.07,.116,.186),iron,.009)
    for y,material in [(.774,cyan),(.919,chrome),(5.74,steel),(5.618,gold)]:
        rod((.187,y,2.718),(9.216,y,2.718),.049,material)
        for x in (.5,2.24,4.16,6.25,8.68):
            rod((x,y,2.718),(x+.072,y,2.718),.059,navy)
            box((x+.036,y,2.835),(.049,.041,.19),steel)
    for x in (2.6,7.5):
        box((x,3.,2.793),(1.682,.489,.071),navy,.019)
        for y in (2.82,3.18):
            box((x,y,2.708),(1.49,.051,.106),chrome,.009)
            box((x,y,2.652),(1.176,.059,.03),led,.004)
        # The emitter sits at 2.60 m. Keep the cage above its shadow origin.
        for j in range(8):
            box((x-.5985+.171*j,3.,2.631),(.012,.417,.016),steel)
    for x in (1.14,8.26):
        box((x,3.2,.033),(.57,1.62,.009),navy)
        for i in range(24):
            box((x,2.477+.062*i,.04),(.53,.027,.008),steel)


def handle(x,y,z,length,mat=chrome):
    for dx in (-length/2,length/2):
        rod((x+dx,y-.044,z),(x+dx,y,z),.014,iron,8)
    rod((x-length/2-.012,y,z),(x+length/2+.012,y,z),.015,mat,10)

def flask(x,y,z,r,h,lid):
    rod((x,y,z),(x,y,z+h*.84),r,ice,12,.006)
    rod((x,y,z+h*.36),(x,y,z+h*.69),r+.002,cream,12)
    rod((x,y,z+h*.84),(x,y,z+h*.94),r*.69,steel,12)
    rod((x,y,z+h*.925),(x,y,z+h),r*.821,lid,12,.002)

def cases(x,y,z,lid,tag):
    box((x,y,z+.207),(.724,.518,.39),cream,.032)
    box((x,y,z+.382),(.73,.521,.048),iron,.009)
    box((x,y,z+.452),(.734,.529,.091),lid,.022)
    box((x,y,z+.503),(.564,.391,.019),navy,.006)
    for dx in (-.259,.259):
        box((x+dx,y+.261,z+.29),(.076,.03,.203),steel,.008)
        box((x+dx,y+.282,z+.346),(.057,.014,.078),iron)
    sign(tag,(x,y+.264,z+.193),N,.346,.17)
    sign(16,(x,y,z+.515),UP,.393,.183)
    for dx in (-.318,.318):
        for dy in (-.194,.194):
            box((x+dx,y+dy,z+.037),(.095,.112,.073),iron,.009)

def cold_store():
    # Shelf A, numbered bins and an open return tray, kept inside the 2.4 m rack.
    for x in (.42,1.581,2.733):
        for y in (.319,.935):
            box((x,y,1.062),(.073,.073,2.074),navy,.008)
        for z in (.231,1.05,1.88):
            rod((x,.965,z),(x,.984,z),.016,chrome,8)
    for j in range(5):
        h=.164+.446*j
        box((1.58,.63,h),(2.393,.68,.054),chrome,.011)
        box((1.58,.969,h),(2.34,.031,.067),navy)
        if j==4:
            continue
        for i in range(4):
            x=.744+i*.557
            if (i,j) in ((1,1),(3,3),(0,2)):
                for k in range(4 if i!=1 else 2):
                    flask(x-.162+.111*k,.751,h+.031,.047,.259+(k%2)*.068,cyan if k%3 else gold)
                continue
            tone=cyan if (i+j)%3 else navy
            box((x,.64,h+.173),(.448,.501,.276),cream,.018)
            box((x,.64,h+.338),(.461,.511,.061),tone,.013)
            box((x,.899,h+.243),(.203,.023,.058),iron,.007)
            sign(16 if j%2 else 6,(x,.896,h+.132),N,.25,.096)
            for s in (-.176,.176):
                box((x+s,.906,h+.302),(.044,.018,.104),steel)
    panel(6,(1.6,.989,2.127),N,1.057,.278)
    # Reefer with inspection port, seal, two locking dogs and a live readout.
    x=3.39
    box((x,.643,1.003),(.889,.721,1.868),navy,.037)
    box((x,1.003,1.13),(.834,.059,1.529),tar,.022)
    box((x,1.04,1.13),(.79,.058,1.497),cream,.03)
    box((x,1.073,1.282),(.628,.029,.691),iron,.021)
    box((x,1.091,1.284),(.544,.022,.595),blue,.019)
    for k in range(3):
        box((x,1.108,1.073+k*.171),(.511,.014,.014),ice)
        for j in range(5):
            box((x-.185+j*.092,1.11,1.138+k*.171),(.062,.014,.103),cyan,.009)
    sign(3,(x,1.078,1.747),N,.421,.151)
    sign(2,(x,1.073,.681),N,.553,.226)
    box((x+.317,1.109,.819),(.043,.079,.53),steel,.012)
    for h in (.586,1.622):
        box((x-.394,1.047,h),(.078,.071,.202),chrome,.007)
    for k in range(5):
        box((x,1.014,.134+.047*k),(.698,.044,.02),steel)
    # Wash station with recessed bowl and two separate valves.
    box((6.3,.584,.473),(1.552,.621,.84),blue,.024)
    for x in (5.938,6.675):
        box((x,.899,.496),(.699,.026,.754),cream,.01)
        handle(x,.962,.758,.267)
    for x in (5.69,6.858):
        box((x,.588,.915),(.358 if x<6 else .486,.684,.07),chrome,.008)
    for y in (.317,.867):
        box((6.24,y,.915),(.77,.15,.07),chrome,.007)
    box((6.24,.586,.867),(.81,.496,.024),navy)
    rod((6.24,.591,.872),(6.24,.591,.883),.072,steel,14)
    run([(6.24,.309,.935),(6.24,.309,1.27),(6.24,.355,1.325),(6.24,.574,1.325),
         (6.24,.627,1.262),(6.24,.627,1.195)],.025,chrome)
    for dx,m in ((-.187,red),(.187,cyan)):
        rod((6.24+dx,.339,.93),(6.24+dx,.339,1.025),.043,steel)
        rod((6.24+dx,.339,1.025),(6.24+dx,.339,1.046),.054,m)
    flask(6.962,.481,.952,.069,.214,cyan)
    panel(5,(5.399,.249,1.045),N,.669,.191)
    # Insulated cases bound to the pallet, one marked for diversion.
    for x in (7.549,8.25,8.949):
        box((x,1.,.092),(.156,1.162,.109),wood,.008)
    for j in range(7):
        box((8.25,.506+.161*j,.157),(1.58,.148,.037),wood,.004)
    for i,x in enumerate((7.86,8.641)):
        for y in (.701,1.276):
            cases(x,y,.176,cyan if i else blue,6)
    cases(8.102,1.012,.691,red,2)


def control_desk():
    # Keep the sample pickup at (.90,5.20) free. The console is at the
    # north observation window, with the logbook left open beside the reader.
    box((2.85,5.689,.445),(2.723,.78,.768),navy,.027)
    box((2.85,5.648,.817),(2.793,.896,.062),chrome,.012)
    for x in (1.84,3.876):
        for j in range(3):
            z=.211+.222*j
            box((x,5.282,z),(.64,.048,.193),cream,.009)
            box((x,5.249,z+.043),(.225,.029,.045),iron,.006)
    box((2.842,5.265,.439),(1.24,.058,.64),blue,.01)
    panel(8,(2.842,5.216,.468),S,.99,.361)
    for k in range(7):
        box((2.556+k*.105,5.266,.755),(.077,.032,.029),cyan if k!=4 else alert)
    for x,i in ((2.032,2),(2.816,13)):
        box((x,5.859,.979),(.733,.179,.35),iron,.023)
        box((x,5.758,.982),(.683,.033,.305),screen,.012)
        sign(i,(x,5.737,1.001),S,.618,.205)
        for k in range(7):
            box((x-.222+k*.071,5.733,.868),(.046,.018,.02),led if k<5 else gold)
        box((x,5.507,.859),(.676,.282,.028),iron,.007)
        for j in range(3):
            for k in range(10):
                box((x-.266+k*.059,5.434+.072*j,.883),(.045,.054,.018),
                    chrome if j!=2 else (navy if k<8 else gold))
    # Hard case with the lid up behind a single remaining orange sample.
    x=3.759
    box((x,5.565,.91),(.618,.419,.148),red,.02)
    box((x,5.565,.983),(.591,.391,.022),tar,.006)
    box((x,5.799,1.005),(.621,.065,.288),red,.013)
    box((x,5.763,1.039),(.566,.022,.184),tar,.006)
    sign(19,(x-.118,5.748,1.059),S,.27,.112)
    for k in range(5):
        box((x+.056+.044*k,5.747,1.067),(.004 if k%2 else .013,.009,.087),steel)
    for j in range(5):
        cx=x-.21+j*.105
        rod((cx,5.56,.993),(cx,5.56,1.001),.039,navy)
        if j==3:
            flask(cx,5.56,1.001,.031,.145,gold)
    for dx in (-.175,.175):
        box((x+dx,5.349,.938),(.051,.031,.077),steel)
    # The receiver on the east wall still carries dispatch traffic.
    for i,y in enumerate((5.018,5.717)):
        box((8.492,y,.968),(.548,.683,1.846),iron,.019)
        for j in range(6):
            z=.247+.286*j
            box((8.209,y,z),(.051,.62,.257),chrome if (i+j)%3 else navy,.008)
            if j==5:
                continue
            for k in range(6):
                box((8.176,y+.137,z-.075+k*.031),(.016,.271,.014),tar)
            rod((8.15,y-.163,z),(8.192,y-.163,z),.066,tar,14)
            box((8.159,y-.163,z+.039),(.047,.01,.038),cream)
            box((8.16,y-.255,z+.064),(.025,.025,.023),alert if i==0 and j==4 else led if j==2 else blue)
        sign(12 if i==0 else 13,(8.18,y,1.676),W,.577,.2)
    # Jumper plugs and the protected wall feed to the antenna.
    for j,m in enumerate((tar,cyan,gold)):
        for y,z in ((4.923,1.288+j*.071),(5.685,1.05+j*.081)):
            rod((8.144,y,z),(8.192,y,z),.029,steel,10)
            rod((8.13,y,z),(8.154,y,z),.019,m,8)
        run([(8.131,4.923,1.288+j*.071),(8.08,4.977,.999+j*.071),
             (8.058,5.328,.933+j*.078),(8.131,5.685,1.05+j*.081)],.012,m)
    for k,m in enumerate((steel,navy)):
        y=5.033+k*.132
        run([(8.59,y,1.873),(8.59,y,2.095),(8.641,y,2.167),(9.099,y,2.167),
             (9.184,y,2.244),(9.184,y,2.808)],.036,m)
        for z in (2.31,2.636):
            rod((9.184,y,z),(9.184,y,z+.046),.045,chrome,10)
    for i,(x,y,a) in enumerate(((3.956,4.917,.42),(4.084,4.598,-.11),(4.328,4.893,-.26),(4.693,4.697,.72))):
        z=.036+.002*i
        box((x,y,z),(.311,.227,.006),paper,.002,(0,0,degrees(a)))
        # Rotate the printed area about the same centre as the sheet.
        ob=sign((1,7,18,1)[i],(x,y,z+.004),UP,.285,.202)
        for v in ob.data.vertices:
            u,t=v.co.x-x,v.co.y-y
            v.co.x,v.co.y=x+cos(a)*u-sin(a)*t,y+sin(a)*u+cos(a)*t
    # Route notice backs up the serial on the cooler and the quay container.
    panel(2,(4.901,6.204,1.812),S,.769,.469)
    panel(10,(4.901,6.203,1.359),S,.611,.291)
    panel(11,(4.901,6.203,.995),S,.611,.302)
    panel(15,(7.764,6.203,1.721),S,.894,.354)
    for i,(x,n) in enumerate(((.199,E),(9.201,W))):
        panel(17 if i else 14,(x,1.57,1.639),n,.874,.436)
    # A small fail lamp on the wall over the broken cold chain.
    box((4.171,.229,1.838),(.286,.162,.56),iron,.017)
    for j,m in enumerate((alert,gold,blue)):
        rod((4.171,.321,1.995-.146*j),(4.171,.373,1.995-.146*j),.051,m,14)
    run([(4.171,.213,2.095),(4.171,.213,2.631),(3.778,.213,2.739),(.34,.213,2.739)],.021,steel)
    panel(9,(4.222,.191,1.376),N,.398,.158)

def refrigeration():
    # Twin fan packs on the original condenser footprint.
    box((2.30,4.097,3.377),(2.164,.952,.162),navy,.031)
    box((2.30,4.093,4.016),(2.174,.929,1.121),cream,.038)
    box((2.30,4.086,4.572),(2.195,.961,.076),blue,.011)
    for x in (1.78,2.819):
        box((x,3.618,4.014),(.946,.046,.948),iron,.021)
        for j in range(14):
            box((x,3.583,3.601+j*.064),(.897,.051,.034),steel,.005)
        rod((x,4.097,4.605),(x,4.097,4.628),.427,iron,32)
        rod((x,4.097,4.628),(x,4.097,4.659),.119,chrome,16)
        for j in range(9):
            a=j*tau/9
            box((x+.249*cos(a),4.097+.249*sin(a),4.642),(.316,.083,.012),steel,.004,(0,0,degrees(a+.27)))
        for r in (.216,.348,.417):
            run([(x+r*cos(a*tau/30),4.097+r*sin(a*tau/30),4.667) for a in range(30)],.009,edge,True)
        for a in (0,pi/2):
            box((x,4.097,4.686),(.869,.019,.016),iron,.002,(0,0,degrees(a)))
    panel(12,(3.4,4.09,4.067),E,.369,.202)

room()
cold_store()
control_desk()
refrigeration()
# Shielded strips throw light away from the glass and onto the counters.
for x,y in ((2.97,5.994),(6.17,.404)):
    box((x,y,2.567),(1.552,.264,.098),navy,.018)
    box((x,y,2.511),(1.387,.153,.022),led,.004)
    for dx in (-.58,.58):
        box((x+dx,y,2.754),(.039,.039,.316),steel,.004)
worktops()
for obj in list(b.scene.objects):
    obj.location += Vector((170.,70.,12.7))
b.export('Sanderling | refrigerated transfer','cold_chain',68000)
