"""Blender 5.2 -b --factory-startup -P assets/maps/harbour_front/surfaces.py

The textures of everything the map's kit draws in code: its roads, quays, floors, walls, roofs, steel and leaves. Each is
one tile that repeats without a seam, drawn near white (the art crate tints it with the kit's paint), as three pictures
in game/assets/textures/harbour: <name>_albedo, <name>_relief (normal map) and <name>_surface (roughness in green,
metal in blue). How big a tile is and which paint wears it: art/src/surfaces.rs."""
from pathlib import Path
import sys
import bpy
import numpy as np
HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE)]
import fitkit as fk
from fitkit import clamp, noise, rng

OUT = HERE.parents[2]/'game/assets/textures/harbour'
one = np.ones(3, 'f')


def save(name, data, srgb):
    h, w = data.shape[:2]
    im = bpy.data.images.new(name, w, h, alpha=False)
    im.colorspace_settings.name = 'sRGB' if srgb else 'Non-Color'
    px = np.ones((h, w, 4), 'f')
    px[:, :, :3] = clamp(data)
    im.pixels.foreach_set(px.ravel())
    im.filepath_raw, im.file_format = str(OUT/f'{name}.png'), 'PNG'
    im.save()


def write(name, rgb, relief, rough, metal=0.):
    dx = (np.roll(relief, -1, 1)-np.roll(relief, 1, 1))/2
    dy = (np.roll(relief, -1, 0)-np.roll(relief, 1, 0))/2
    n = np.dstack((-dx, -dy, np.ones_like(dx)))
    n /= np.linalg.norm(n, axis=-1, keepdims=True)
    if rgb.ndim == 2:
        rgb = rgb[:, :, None]*one
    print(name, 'mean', rgb.mean((0, 1)).round(3))
    save(name+'_albedo', rgb, True)
    save(name+'_relief', .5+.5*n, False)
    save(name+'_surface', np.dstack((np.ones_like(dx), clamp(rough), np.broadcast_to(np.float32(metal), dx.shape))), False)


def cells(s, k):
    """Distance to the nearest and the second nearest of k*k scattered points, in cells, and the nearest one's number."""
    p = rng.random((k, k, 2), dtype='f')
    y, x = np.indices(s, dtype='f')
    y, x = y*k/s[0], x*k/s[1]
    iy, ix = y.astype(int), x.astype(int)
    d1, d2, who = np.full(s, 9., 'f'), np.full(s, 9., 'f'), np.zeros(s, int)
    for a in (-1, 0, 1):
        for b in (-1, 0, 1):
            cy, cx = (iy+a) % k, (ix+b) % k
            d = np.hypot(iy+a+p[cy, cx, 0]-y, ix+b+p[cy, cx, 1]-x)
            near = d < d1
            d2 = np.where(near, d1, np.minimum(d2, d))
            who = np.where(near, cy*k+cx, who)
            d1 = np.where(near, d, d1)
    return d1, d2, who


def cracks(s, k, wide, share):
    """Lines between scattered cells, bent, and broken off where a slow noise says so."""
    d1, d2, _ = cells(s, k)
    line = clamp((wide-(d2-d1))/wide)
    return line*clamp((noise(s, k+1, k+1)-(1-share))*7)


def bend(a, by):
    y, x = np.indices(a.shape)
    n = a.shape[0]
    return a[(y+(by*(noise(a.shape, 9, 9)-.5)).astype(int)) % n, (x+(by*(noise(a.shape, 9, 9)-.5)).astype(int)) % n]


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    n = 1024
    s = (n, n)
    y, x = np.indices(s, dtype='f')/n
    g = lambda: rng.random(s, dtype='f')-.5
    f = lambda a, b=None: noise(s, a, b or a)-.5
    # asphalt, 4 m: chippings in a dark binder, worn paler, a few cracks sealed long ago
    d1, d2, who = cells(s, 210)
    tone = rng.uniform(-1, 1, 210*210).astype('f')[who]
    stone = clamp((.62-d1)*3)
    crack = bend(cracks(s, 5, .035, .42), 60)
    seal = bend(cracks(s, 3, .05, .30), 90)
    oil = clamp((f(7)+.5*f(17)-.30)*6)
    t = .86+.10*tone*stone+.12*f(4)+.07*f(19)+.03*g()-.34*crack-.20*seal-.13*oil
    write('asphalt', t, .9*stone+.35*tone-2.2*crack+.3*seal, .88+.08*f(9)-.22*seal-.28*oil)
    # quay and paving slabs, 4 m: brushed concrete, rain runs, rust spots and tyre rubber
    broom = noise(s, 5, 512)-.5
    pit = clamp((f(150)*.7+f(70)*.5-.42)*14)
    rust = clamp((f(24)+.4*f(60)-.40)*7)
    tyre = clamp((noise(s, 40, 3)-.80)*3)*clamp(noise(s, 7, 7)*2-.6)
    t = .91+.09*f(5)+.06*f(21)+.035*broom+.025*g()-.22*pit-.12*tyre
    rgb = t[:, :, None]*np.array((1., .987, .955), 'f')
    rgb = rgb*(1-.30*rust[:, :, None])+.30*rust[:, :, None]*np.array((.74, .47, .28), 'f')
    hair = bend(cracks(s, 4, .012, .35), 70)
    write('slab', rgb-.25*hair[:, :, None], .5*broom-1.3*pit-1.5*hair+.15*g(), .82+.08*f(6)-.12*tyre)
    # a shed's floor, 4 m: power floated and sealed, scuffed, worn in lanes
    swirl = np.sin((np.hypot((x*3+.35*f(3)) % 1-.5, (y*3+.35*f(3)) % 1-.5)*46+6*f(5))*2*np.pi)
    scuff = clamp((noise(s, 130, 9)-.86)*5)+clamp((noise(s, 9, 130)-.88)*5)
    stain = clamp((f(6)+.6*f(13)-.24)*5)
    t = .90+.08*f(4)+.05*f(12)+.005*swirl+.015*g()-.10*scuff-.09*stain-.30*hair
    write('floor', t[:, :, None]*np.array((1., .99, .965), 'f'), .02*swirl-1.2*hair+.05*g(), .50+.16*f(5)+.12*scuff-.10*stain+.02*swirl)
    # a painted wall, 3 m: rolled on, rubbed, a few knocks through to the plaster
    chip = clamp((f(75)*.6+f(28)*.6+.12*g()-.445)*13)
    roll = f(230)
    run = noise(s, 90, 4)-.5
    t = .925+.05*f(4)+.045*f(13)+.03*run+.02*roll-.19*chip
    write('wall', t[:, :, None]*np.array((1., .993, .975), 'f'), .55*roll-1.1*chip, .70+.10*f(6)+.12*chip)
    # cast concrete, 3 m: shutter boards, blow holes, water stains
    row = (y*8).astype(int)
    board = rng.uniform(-.045, .045, 8).astype('f')[row]
    lip = clamp((.010-np.minimum(y*8 % 1, 1-y*8 % 1))*100)
    hole = clamp((f(120)-.40)*12)
    grain = noise(s, 6, 400)-.5
    t = .89+board+.08*f(5)+.05*f(16)+.07*run+.03*grain+.02*g()-.16*lip-.36*hole
    write('cast', t[:, :, None]*np.array((1., .985, .955), 'f'), .30*grain-.9*lip-1.6*hole+.1*g(), .86+.06*f(7))
    # painted sheet steel, 3 m: fixings' drips, faded high up, scratches down to primer
    drip = clamp((noise(s, 64, 5)-.80)*4)*clamp(noise(s, 10, 6)*1.8-.5)
    scratch = clamp((noise(s, 300, 14)-.93)*9)+clamp((noise(s, 14, 300)-.955)*9)
    t = .92+.06*f(4)+.05*run+.03*f(20)+.015*g()-.14*scratch
    rgb = t[:, :, None]*one*(1-.32*drip[:, :, None])+.32*drip[:, :, None]*np.array((.60, .40, .28), 'f')
    write('sheet', rgb, .22*f(7)+.05*g()-.5*scratch, .52+.10*f(6)+.16*drip, .05)
    # roof sheet and decking, 3 m
    seam = clamp((.012-np.minimum(x*5 % 1, 1-x*5 % 1))*90)
    t = .90+.08*f(5)+.06*f(18)+.03*g()-.20*seam
    write('roof', t, 1.6*seam+.18*g()+.2*f(40), .78+.08*f(6), .05)
    # leaves, 1.5 m: overlapping blades lit from above
    d1, d2, who = cells(s, 26)
    tone = rng.uniform(-1, 1, 26*26).astype('f')[who]
    e1, e2, who2 = cells(s, 41)
    tone2 = rng.uniform(-1, 1, 41*41).astype('f')[who2]
    edge = clamp((.16-(d2-d1))*6)
    t = .84+.13*tone+.09*tone2-.24*edge+.10*f(7)
    write('leaves', t[:, :, None]*np.array((1., 1., .96), 'f'), 5*(1-d1)+2.4*(1-e1), .74+.06*tone)
    # bark, 1.5 m
    ridge = bend(np.abs(noise(s, 34, 5)-.5)*2, 40)
    t = .74+.32*ridge+.08*f(9)+.05*g()
    write('bark', t[:, :, None]*np.array((1., .96, .90), 'f'), 5*ridge+.3*g(), .92+0*t)
    # the furniture's paint, metal, wood and cloth, 2 m
    for m in [v for k, v in fk.materials(n).items() if k != 'stone']:
        for im in [nd.image for nd in m.node_tree.nodes if nd.type == 'TEX_IMAGE']:
            im.filepath_raw, im.file_format = str(OUT/(im.name.replace('Room_', '')+'.png')), 'PNG'
            im.save()


main()
