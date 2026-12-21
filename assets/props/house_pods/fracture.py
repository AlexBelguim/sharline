"""Broken paving under the Lisle heel, in design metres before the asset turn."""
from math import cos, sin, tau, hypot
import random

import bpy
import numpy as np
from mathutils import Vector
import blender_common as bc


def aggregate():
    # A half-metre sample of fractured cement. Pale fines and dark exposed
    # aggregate pick up the same light as the apron, even on vertical cuts.
    mat = bc.material('M_House_Fracture', (1, 1, 1), .88)
    tree = mat.node_tree
    bs = bc._principled(mat)
    n = 384
    rng = np.random.default_rng(815)

    def noise(p):
        cell = rng.random((p, p), dtype='f')-.5
        u = np.arange(n, dtype='f')*(p/n)
        i = u.astype('i')
        j = (i+1) % p
        f = u-i
        row = cell[:, i]*(1-f)+cell[:, j]*f
        return row[i]*(1-f[:, None])+row[j]*f[:, None]

    fine, grit, chips = noise(n), noise(112), noise(43)
    grain = .38*fine+.49*grit+.29*chips
    stones = np.clip((abs(.74*chips+.26*grit+.08*fine)-.24)*17, 0, 1)
    shade = .642 + .23*grain + .105*noise(17) + .062*noise(5)
    shade += stones*np.where(chips > 0, .146, -.20)
    color = shade[:, :, None]*np.array([1., .944, .854])
    dy, dx = np.gradient(.43*grain+.31*stones+.26*chips+.12*fine)
    normal = np.dstack((-dx, -dy, np.ones_like(dx)))
    normal /= np.linalg.norm(normal, axis=-1, keepdims=True)

    def tex(slot, data, linear):
        img = bpy.data.images.new('Lisle_'+slot, n, n, alpha=False)
        if linear:
            img.colorspace_settings.name = 'Non-Color'
        img.pixels.foreach_set(np.dstack((data, np.ones_like(dx))).astype('f').ravel())
        img.pack()
        node = tree.nodes.new('ShaderNodeTexImage')
        node.image = img
        node.location = (-750, -250 if linear else 90)
        return node.outputs[0]
    tree.links.new(tex('aggregate', color, False), bs.inputs['Base Color'])
    nm = tree.nodes.new('ShaderNodeNormalMap')
    nm.location = (-380, -250)
    tree.links.new(tex('broken_edge', .5+.5*normal, True), nm.inputs['Color'])
    tree.links.new(nm.outputs[0], bs.inputs['Normal'])
    return mat


def cell(p, seeds):
    """Clip each plate against its neighbours so the broken edges fit."""
    poly = [Vector(v) for v in [(-1., -.85), (1.25, -.85), (1.25, .85), (-1., .85)]]
    for q in seeds:
        if p == q:
            continue
        mid = (p+q)*.5
        normal = q-p
        out = []
        for a,b in zip(poly, poly[1:]+poly[:1]):
            u,v = (a-mid).dot(normal), (b-mid).dot(normal)
            if u <= 0:
                out.append(a)
            if (u < 0 < v) or (v < 0 < u):
                out.append(a.lerp(b, u/(u-v)))
        poly = out
    return [p for i,p in enumerate(poly) if (p-poly[i-1]).length > .016]


def build():
    # In the shell frame the glaze enters the ground between x=-.09 and
    # x=.58. The socket leans backwards under the heel. Its wider lip and
    # the loose chips run forward in the direction of travel.
    rng = random.Random(351)
    rand = rng.uniform
    verts, tones, faces = [], [], []

    def vertex(x, y, z, tone):
        verts.append((x, y, z))
        tones.append(tone)
        return len(verts)-1

    def join(a, b):
        for i in range(len(a)):
            faces.extend([(a[i-1], a[i], b[i]), (b[i], b[i-1], a[i-1])])

    # A shallow blackened recess. The edge falls below both the original
    # ground plane and the 14 mm Berth 01 topping.
    count = 57
    prev = []
    outline = [rand(.931, 1.074) for _ in range(count)]
    for radius, rise, albedo in [(.05,.027,.02),(.82,.027,.026),(1.04,.037,.052),
                                  (1.28,.061,.18),(1.57,.026,.26),(1.96,-.055,.18)]:
        row = []
        for i in range(count):
            angle = tau*i/count
            r = radius*outline[i]*rand(.98,1.02)
            x, y = .186 + .479*r*cos(angle), .289*r*sin(angle)
            z = rise+rand(-.005,.005)
            row.append(vertex(x,y,z,albedo*rand(.75,1.23)))
        if prev:
            join(row, prev)
        else:
            faces.append(tuple(row))
        prev = row

    def distance(x,y):
        return hypot((x-.186)/.479, y/.289)

    # Every break has a thinner fresh edge, a dark rough face and an
    # irregular rolled corner. Keep each fragment partly embedded.
    def fragment(p, poly, heights, tint, bevel):
        rings = [[],[],[],[]]
        for v,z in zip(poly, heights):
            width = max(.001, (p-v).length)
            lip = min(bevel*rand(.47,1.47), width*.35)
            b = v.lerp(p,lip/width)
            foot = v.lerp(p,rand(.01,.17))
            c = tint*rand(.92,1.04)
            rings[0].append(vertex(*foot,min(-.025,z-4*lip),c*.19))
            rings[1].append(vertex(*v,z-lip*rand(1.6,3.8),c*rand(.29,.55)))
            rings[2].append(vertex(*v,z-lip*.81,c*.77))
            rings[3].append(vertex(*b,z,c*min(1.,max(.13,(distance(*b)-.77)*1.79))))
        for lo,hi in zip(rings,rings[1:]):
            join(lo,hi)
        faces.append(tuple(rings[3]))
        faces.append(tuple(reversed(rings[0])))

    seeds = []
    for _ in range(270):
        p = Vector((rand(-.82,1.18),rand(-.72,.72)))
        spacing = rand(.115,.242) if distance(*p)<1.76 else .2
        if all((q-p).length>spacing for q in seeds):
            seeds.append(p)

    for p in seeds:
        r = distance(*p)
        if r < .89 or r > rand(1.65,2.02):
            continue
        poly = cell(p, seeds)
        if len(poly)<3:
            continue
        p = sum(poly,Vector((0.,0.)))/len(poly)
        poly = [v.lerp(p, rand(.044,.145)) for v in poly]
        # Tilt intact pieces up towards the puncture. Most of the outer
        # edge stays buried, leaving several larger fault lines through it.
        lift = rand(.089,.159)+.012*p.x
        slope = rand(.128,.219)
        tilt = Vector((rand(-.129,.129),rand(-.115,.115)))
        # Collapse the inner corners into the socket. Break the line of
        # the rim so that the nose is visible between the raised plates.
        h = [min(lift - slope*(distance(*q)-1.04), .037+.41*max(0,distance(*q)-.84))
             + tilt.dot(q-p)+rand(-.009,.009) for q in poly]
        if max(h)>.025:
            fragment(p, poly, h, rand(.60,1.02) if r>1.17 else rand(.32,.68), .012)

    # A few broken shoulders and clusters of pea gravel travel farther
    # than the big slabs. Use a separate scatter field for the fine chips.
    for i in range(165):
        a = rand(0,tau) if i<49 else rng.choice([.2,1.08,2.38,4.,5.46])+rand(-.29,.29)
        r = rand(1.03,1.65) if i<49 else rand(1.45,2.32)
        p = Vector((.186+.463*r*cos(a), .335*r*sin(a)))
        size = rand(.021,.071) if i<49 else .009+.043*rng.random()**2
        k = rng.randint(4,6)
        t = rand(0,tau)
        points = []
        for j in range(k):
            phi = t+(j+rand(-.21,.21))*tau/k
            points.append(p+Vector((cos(phi),sin(phi)))*size*rand(.63,1.32))
        base = .004+size*rand(.3,.79)+max(0.,1.78-r)*.091
        slope = Vector((rand(-.5,.5),rand(-.41,.41)))
        heights = [base+(v-p).dot(slope) for v in points]
        fragment(p,points,heights,rand(.26,.96),size*.24)

    mesh = bpy.data.meshes.new('Quay fracture')
    mesh.from_pydata(verts, [], faces)
    mesh.update()
    assert not mesh.validate(), 'Invalid fracture faces'
    mesh.materials.append(aggregate())
    attr = mesh.attributes.new('Cement', 'FLOAT', 'POINT')
    attr.data.foreach_set('value', np.asarray(tones, dtype='f'))
    uv = mesh.uv_layers.new(name='UVMap')
    for f in mesh.polygons:
        # Project onto the dominant plane. Crushed edges show a coarser
        # cross section than intact slab tops.
        i = max(range(3),key=lambda j: abs(f.normal[j]))
        for li in f.loop_indices:
            v = mesh.vertices[mesh.loops[li].vertex_index].co
            uv.data[li].uv = Vector((v[(i+1)%3], v[(i+2)%3]))*(1.93 if i==2 else 1.24)
    bpy.context.collection.objects.link(bpy.data.objects.new('Quay fracture',mesh))


def ground_marks():
    """Local shadow, impact dust and short fissures for unpainted ground.

    The west quay has its own marked top layer. The other locations need a
    soft edge over the existing kit and the local paint must show through.
    """
    n = 640
    y,x = (np.indices((n,n),dtype='f')+.5)/n*3.6-1.8
    rng = np.random.default_rng(515)
    def noise(k):
        tile = rng.random((k+1,k+1),dtype='f')-.5
        u = np.arange(n,dtype='f')*k/n
        i = u.astype('i')
        f = u-i
        v = tile[:,i]*(1-f)+tile[:,i+1]*f
        return v[i]*(1-f[:,None])+v[i+1]*f[:,None]

    grain, grit, wash = noise(n), noise(114), noise(26)
    d = np.hypot(x*.82,y*1.25)
    radius = d+.175*wash+.096*grit+.041*grain
    alpha = np.clip((1.02-radius)*2.09,0,1)*(.68+.21*grit+.15*grain)
    for a in (.06,.55,.88,1.52,2.4,2.89,3.54,4.27,5.,5.43,5.97):
        t = x*cos(a)+y*sin(a)
        side = y*cos(a)-x*sin(a)+wash*.102+grit*.035
        end = rng.uniform(.87,1.64)
        side += rng.uniform(-.54,.34)*np.maximum(0,t-.61)
        fade = np.clip(1.-t/end,0,1)
        crack = np.clip((.006+.012*fade-abs(side))*154,0,1)
        alpha = np.maximum(alpha, crack*np.minimum(.83,fade*3.9)*(t>0))
    rgba = np.empty((n,n,4),dtype='f')
    rgba[:,:,:3] = [.086,.067,.059]
    rgba[:,:,3] = alpha*np.clip((1.75-np.maximum(abs(x),abs(y)))*15,0,1)
    img = bpy.data.images.new('Lisle_scorch',n,n,alpha=True)
    img.pixels.foreach_set(rgba.ravel())
    img.pack()
    mat = bc.material('M_House_Scorch',(1,1,1),.98,alpha=.9)
    bs = bc._principled(mat)
    nt = mat.node_tree
    tex = nt.nodes.new('ShaderNodeTexImage')
    tex.image = img
    nt.links.new(tex.outputs['Color'],bs.inputs['Base Color'])
    nt.links.new(tex.outputs['Alpha'],bs.inputs['Alpha'])
    me = bpy.data.meshes.new('Impact dust')
    # Already in the exported Blender frame, rotated -90 around Z.
    uv = [(0,0),(1,0),(1,1),(0,1)]
    me.from_pydata([((v-.5)*3.6,-.186-(u-.5)*3.6,.006) for u,v in uv],[],[(0,1,2,3)])
    me.materials.append(mat)
    layer = me.uv_layers.new(name='UVMap')
    for item, coord in zip(layer.data,uv):
        item.uv = coord
    ob = bpy.data.objects.new('Impact dust',me)
    bpy.context.collection.objects.link(ob)
    ob.select_set(True)
