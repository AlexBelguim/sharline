"""Blender 5.2 -b --factory-startup --python-exit-code 1 -P assets/maps/harbour_front/fittings.py

The port's fittings (`layout::Fit`), each modelled once in its own box and set down by the game wherever the map has one
(art/src/furniture.rs). A fitting's front is its -y side; its origin is the middle of its footprint on the floor.
Drawers and doors are nodes of their own, `<Fit>_Drawer1`, `<Fit>_Door2`, so that they can be opened one day; `<Fit>.2`
and `.3` are other versions of the same thing. A fitting that is not in the file yet keeps the kit's look."""
from pathlib import Path
from math import cos, pi, sin
import sys
import bpy
import numpy as np
from mathutils import Vector

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import fitkit
import vertex_tint
from fitkit import C, Pen, Prints, materials

ROOT = HERE.parents[2]
X, Y, Z = (1, 0, 0), (0, 1, 0), (0, 0, 1)
ink, chalk = 'iron', 'white'


def prints():
    p = Prints()
    # papers off the port's desks: 0.21 x 0.297 m
    def sheet(name, title, sub, salt, stamp=None, base='paper', bar='deep'):
        p.new(name, 150, 212, base).rect(0, .86, 1, .14, bar).text(title, .07, .893, .062, 'paper', .86)
        p.text(sub, .07, .775, .046, ink, .8)
        r = np.random.default_rng(salt)
        for i in range(9):
            v = .69-.066*i
            p.rect(.07, v, .16+.1*r.random(), .017, ink).rect(.40, v, .12+.2*r.random(), .017, 'grey').rect(.82, v, .11, .017, ink)
            p.rect(.06, v-.024, .88, .005, 'sand')
        if stamp:
            p.rect(.46, .06, .46, .15, 'red').rect(.475, .073, .43, .124, base).text(stamp, .50, .098, .068, 'red', .38)
    sheet('manifest', 'MANIFEST', 'SANDERLING  03', 1)
    sheet('reroute', 'REROUTE', 'SCTU 1837', 2, 'BERTH 00', bar='coral')
    sheet('release', 'RELEASE', 'CUSTOMS HOLD', 3, 'VOID')
    sheet('passes', 'GATE PASS', 'WEEK 31', 4, bar='olive')
    sheet('rota', 'SHIFT ROTA', 'NIGHT  128', 5, bar='navy')
    sheet('seized', 'SEIZED', 'LOT 4471', 6, 'HELD', bar='red')
    sheet('letter', 'LISLE PORT', 'HARBOUR MASTER', 7)
    sheet('coldlog', 'COLD LOG', 'C-03  02 C', 8, 'BROKEN', bar='blue')
    p.new('memo', 130, 130, 'yellow').rows(.12, .74, .74, 5, .13, 'brown', 3)
    p.new('memo2', 130, 130, 'coral').text('CALL', .14, .55, .2, 'paper', .7).rows(.14, .36, .7, 2, .15, 'paper', 5)
    p.new('photo', 180, 130, 'white').rect(.05, .08, .9, .84, 'sky').rect(.05, .08, .9, .3, 'deep').rect(.2, .3, .5, .12, 'navy').rect(.52, .42, .12, .2, 'white')
    # labels
    for n, s, b in (('l_manifest', 'MANIFEST', 'paper'), ('l_passes', 'PASSES', 'paper'), ('l_crew', 'CREW A-K', 'paper'), ('l_crew2', 'CREW L-Z', 'paper'),
                    ('l_berths', 'BERTHS', 'paper'), ('l_tolls', 'TOLLS', 'paper'), ('l_seals', 'SEALS', 'paper'), ('l_blank', '', 'paper'),
                    ('l_year', '127-128', 'paper'), ('l_held', 'HELD', 'yellow')):
        q = p.new(n, 104, 46, b)
        if s:
            q.text(s, .08, .3, .42, ink, .84)
    p.new('sctu', 220, 84, 'white').text('SCTU 1837', .06, .52, .30, ink, .88).text('BERTH 00', .06, .14, .2, 'red', .5).rect(.68, .12, .02, .26, ink).rect(.72, .12, .01, .26, ink).rect(.75, .12, .03, .26, ink).rect(.80, .12, .01, .26, ink).rect(.84, .12, .025, .26, ink).rect(.89, .12, .012, .26, ink)
    p.new('fragile', 130, 130, 'coral').text('KEEP', .13, .56, .2, 'paper', .74).text('DRY', .2, .2, .24, 'paper', .6)
    p.new('sander', 240, 120, 'deep').text('SANDER', .06, .45, .34, 'paper', .88).text('COASTAL', .06, .16, .17, 'orange', .6)
    p.new('lislecargo', 240, 120, 'cream').text('LISLE', .06, .47, .34, 'deep', .7).text('PARCELS 04', .06, .16, .17, 'coral', .7)
    p.new('halden', 240, 120, 'olive').text('HALDEN', .06, .45, .34, 'paper', .85).text('TOOL WORKS', .06, .16, .17, 'yellow', .7)
    p.new('hazard', 512, 64, 'yellow')
    x, y, w, h = p.box
    yy, xx = np.mgrid[y:y+h, x:x+w]
    p.a[y:y+h, x:x+w][((xx+yy) % 64) < 32] = C['dark']
    p.new('volt', 120, 120, 'yellow').line(.6, .9, .38, .5, .05, ink).line(.38, .5, .64, .52, .05, ink).line(.64, .52, .42, .1, .05, ink)
    p.new('cross', 120, 120, 'white').rect(.38, .14, .24, .72, 'red').rect(.14, .38, .72, .24, 'red')
    p.new('snow', 120, 120, 'blue').line(.5, .12, .5, .88, .035, 'white').line(.17, .31, .83, .69, .035, 'white').line(.17, .69, .83, .31, .035, 'white')
    p.new('tape', 512, 48, 'yellow').text('CUSTOMS  HOLD   LISLE PORT   CUSTOMS  HOLD   LISLE PORT', .01, .28, .46, ink, .98)
    p.new('tag', 90, 150, 'yellow').disc(.5, .88, .04, 'dark').text('LOT', .16, .6, .11, ink, .66).text('4471', .12, .4, .12, 'red', .76).rows(.14, .28, .7, 3, .08, ink, 9)
    # screens: dark glass with what it last showed
    def screen(name, w, h, title):
        return p.new(name, w, h, (.03, .075, .10)).rect(.03, .87, .94, .09, 'deep').text(title, .05, .89, .055, 'ice', .6)
    q = screen('s_gate', 300, 190, 'GATE 01')
    for i in range(6):
        q.rect(.06, .74-.11*i, .22, .045, 'teal').rect(.33, .74-.11*i, .30, .045, 'grey').rect(.72, .74-.11*i, .2, .045, 'coral' if i == 3 else 'green')
    q = screen('s_berth', 300, 190, 'BERTHS')
    q.rect(.05, .1, .9, .32, 'deep').rect(.05, .42, .9, .03, 'sand')
    for i in range(4):
        q.rect(.08+.23*i, .5, .17, .12, 'teal' if i else 'orange')
    q.rect(.34, .2, .42, .12, 'sky').text('SANDERLING', .36, .235, .05, 'dark', .38).line(.55, .32, .9, .75, .01, 'coral')
    q = screen('s_xray', 300, 190, 'SCAN  4471')
    q.rect(.18, .16, .64, .6, (.05, .22, .30)).rect(.26, .24, .2, .36, (.10, .48, .55)).rect(.52, .3, .24, .16, (.75, .42, .12)).rect(.56, .5, .06, .16, (.85, .25, .12)).disc(.36, .42, .1, (.75, .86, .82), .06)
    q = screen('s_wave', 300, 150, 'CH 18')
    last = .45
    for i in range(46):
        v = .45+.26*sin(i*.9)*cos(i*.31)
        q.line(.05+.0195*i, last, .05+.0195*(i+1), v, .012, 'glowy' if 'glowy' in C else 'ice')
        last = v
    q = screen('s_power', 300, 150, 'LOAD')
    for i in range(10):
        q.rect(.07+.088*i, .1, .06, .1+.5*abs(sin(i*1.7)), 'orange' if i == 6 else 'teal')
    q = screen('s_nav', 300, 190, 'APPROACH')
    q.rect(.05, .08, .9, .3, 'olive').rect(.05, .38, .9, .46, 'deep').line(.1, .8, .48, .5, .008, 'orange').line(.48, .5, .7, .44, .008, 'orange')
    for v in (.52, .66):
        q.rect(.05, v, .9, .006, 'teal')
    q = p.new('radar', 256, 256, (.02, .10, .10))
    for r in (.46, .33, .2, .07):
        q.disc(.5, .5, r, 'teal', r-.008)
    q.line(.5, .04, .5, .96, .004, 'teal').line(.04, .5, .96, .5, .004, 'teal').line(.5, .5, .76, .86, .012, 'ice')
    for u, v in ((.66, .7), (.3, .62), (.42, .28), (.72, .4)):
        q.disc(u, v, .018, 'yellow')
    # dials
    for n, c in (('d_a', 'coral'), ('d_b', 'orange')):
        q = p.new(n, 96, 96, 'iron').disc(.5, .5, .47, 'white')
        for i in range(9):
            a = pi*1.25-i*pi*1.5/8
            q.line(.5+.34*cos(a), .5+.34*sin(a), .5+.42*cos(a), .5+.42*sin(a), .014, ink)
        a = 2.1 if n == 'd_a' else .7
        q.line(.5, .5, .5+.34*cos(a), .5+.34*sin(a), .02, c).disc(.5, .5, .06, ink)
    # the clock's face, stopped when the Hush came
    q = p.new('clock', 160, 160, 'iron').disc(.5, .5, .47, 'white')
    for i in range(12):
        a = i*pi/6
        q.line(.5+.36*cos(a), .5+.36*sin(a), .5+.43*cos(a), .5+.43*sin(a), .012, ink)
    q.line(.5, .5, .5+.22*cos(2.5), .5+.22*sin(2.5), .02, ink).line(.5, .5, .5+.34*cos(.3), .5+.34*sin(.3), .013, ink).line(.5, .5, .5+.36*cos(4.4), .5+.36*sin(4.4), .006, 'red')
    # the berths from above, for the wall and the chart table: 2.3 x 1.2 m
    q = p.new('port', 900, 470, (.53, .71, .74)).rect(0, 0, 1, .46, 'sand').rect(0, .43, 1, .035, 'stone')
    for i in range(1, 9):
        q.rect(0, .43+.066*i, 1, .003, 'sky')
    q.rect(0, .17, 1, .05, 'grey').rect(0, .192, 1, .005, 'yellow')
    for i, (u, w, c) in enumerate(((.03, .14, 'teal'), (.2, .1, 'cream'), (.33, .16, 'coral'), (.54, .13, 'olive'), (.70, .12, 'teal'), (.86, .1, 'iron'))):
        q.rect(u, .25, w, .13, c).text(f'{i+1:02d}' if i < 5 else '00', u+.012, .275, .05, 'paper')
    for u, w, c in ((.05, .13, 'cream'), (.24, .16, 'brown'), (.5, .12, 'cream'), (.7, .2, 'olive')):
        q.rect(u, .03, w, .10, c)
    q.rect(.42, .49, .34, .085, 'navy').rect(.45, .505, .2, .055, 'orange').rect(.69, .505, .05, .055, 'white')
    for a, b in (((.06, .95), (.3, .78)), ((.3, .78), (.42, .6)), ((.42, .6), (.44, .54))):
        q.line(*a, *b, .008, 'red')
    q.disc(.93, .55, .05, 'red', .036).text('LISLE PORT', .56, .84, .08, 'deep', .40).text('ROADS AND BERTHS', .56, .765, .034, 'deep', .40)
    q.line(.2, .62, .2, .74, .006, 'deep').line(.2, .74, .19, .70, .006, 'deep').line(.2, .74, .21, .70, .006, 'deep').text('N', .194, .755, .04, 'deep')
    return p


# ------------------------------------------------------------------------------------------------ small things
def mug(m, x, y, z, tint='coral', turn=.6):
    m.tube((x, y, z), (x, y, z+.095), .038, tint, 'paint', 12, lip=.004)
    m.tube((x, y, z+.088), (x, y, z+.0955), .032, 'brown', 'soft', 12)
    h = [Vector((x, y, z+.05))+Vector((cos(turn), sin(turn), 0))*(.036+.026*sin(a))+Vector((0, 0, .028*cos(a))) for a in (0, pi/3, 2*pi/3, pi)]
    for a, b in zip(h, h[1:]):
        m.bar(a, b, .008, .008, tint, r=.002)


def crate(m, lo, hi, tint, lid=None, label=None, side='s'):
    """A folded plastic stacking box: ribs, a rim, hand holes."""
    (x0, y0, z0), (x1, y1, z1) = lo, hi
    m.box((x0+.012, y0+.012, z0), (x1-.012, y1-.012, z1-.035), tint, 'soft', .01)
    m.box((x0, y0, z1-.04), (x1, y1, z1), tint, 'soft', .008)
    n = max(2, round((x1-x0)/.14))
    for i in range(n+1):
        x = x0+.02+(x1-x0-.04)*i/n
        for y, k in ((y0+.012, -1), (y1-.012, 1)):
            m.box((x-.008, min(y, y+k*.009), z0+.01), (x+.008, max(y, y+k*.009), z1-.04), tint, 'soft', .002)
    if lid:
        m.box((x0-.004, y0-.004, z1-.004), (x1+.004, y1+.004, z1+.022), lid, 'soft', .008)
    if label:
        m.print(label, ((x0+x1)/2, y0+.002, z0+(z1-z0)*.45), X, Z, min(.22, (x1-x0)*.55))


def carton(m, lo, hi, label=None, tint='card', taped=True, open_=False):
    (x0, y0, z0), (x1, y1, z1) = lo, hi
    m.box(lo, hi, tint, 'soft', .005)
    if taped and not open_:
        c = (x0+x1)/2
        m.box((c-.024, y0-.0012, z1-.09), (c+.024, y1+.0012, z1+.0012), 'pale', 'soft', 0)
    if open_:
        m.box((x0+.012, y0+.012, z1-.004), (x1-.012, y1-.012, z1+.001), 'brown', 'soft', 0)
        for y, s in ((y0, -1), (y1, 1)):
            m.cut([(0, 0), (x1-x0, 0), (x1-x0-.02, .13), (.02, .13)], (x0, y, z1), X, (0, s*.75, .55), .005, tint, 'soft')
    if label:
        m.print(label, (x0+(x1-x0)*.42, y0-.0015, z0+(z1-z0)*.52), X, Z, min(.2, (x1-x0)*.6))


def monitor(m, x, y, z, w, name, tilt=.12, deep='dark'):
    """A flat screen on its foot, its glass looking to the front."""
    h = w*.62
    m.tube((x, y+.06, z), (x, y+.06, z+.012), .10, deep, 'paint', 14, lip=.004)
    m.bar((x, y+.075, z+.01), (x, y+.06, z+.18), .06, .022, deep, up=Y)
    up = Vector((0, sin(tilt), cos(tilt)))
    o = Vector((x, y, z+.09))
    out = Vector((0, -cos(tilt), sin(tilt)))
    m.bar(o, o+up*(h+.03), w+.03, .034, deep, up=out, r=.008)
    m.bar(o+up*.05-out*.03, o+up*(h-.02)-out*.03, w*.6, .04, deep, up=out, r=.01)
    m.print(name, o+up*(h/2+.017)+out*.017, X, up, w-.012, h-.01)
    m.box((x+w*.42, y-.022, z+.094), (x+w*.44, y-.0165, z+.101), 'white', 'glow', 0)


def keyboard(m, x, y, z, w=.42):
    m.box((x, y, z), (x+w, y+.14, z+.018), 'dark', 'soft', .005)
    for r in range(4):
        for k in range(int(w/.034)-1):
            a = x+.012+k*.034+(r % 2)*.004
            m.box((a, y+.012+r*.031, z+.017), (a+.029, y+.037+r*.031, z+.026), 'steel' if k % 7 else 'grey', 'soft', 0, 'b')


def paper(m, name, x, y, z, w=.21, turn=0.):
    m.sheet(name, (x, y, z), X, Y, w, turn)


def stack(m, x, y, z, n, name, w=.21, turn=.0):
    """A pile of sheets, its edges not quite true."""
    r = np.random.default_rng(int(x*977+y*313)+n)
    for i in range(3):
        o = r.uniform(-.006, .006, 2)
        t = Vector((cos(turn), sin(turn), 0))
        a = Vector((x+o[0], y+o[1], z+n*.0011*i/3+.0005))
        m.bar(a-t*w/2+Vector((0, 0, n*.0002)), a+t*w/2+Vector((0, 0, n*.0002)), w*1.41, n*.0011/3, 'paper', 'soft', r=0)
    m.sheet(name, (x, y, z+n*.0011), X, Y, w*.99, turn)


def binder(m, x, y, z, tint, h=.31, d=.27, t=.055, lean=0.):
    a = Vector((x+t/2, y+d/2, z))
    up = Vector((sin(lean), 0, cos(lean)))
    m.bar(a, a+up*h, t, d, tint, 'soft', up=Y, r=.004)
    f = a+Vector((0, -d/2, 0))
    m.print('l_blank', f+up*h*.68, (up.z, 0, -up.x), up, t*.72, h*.32)
    m.tube(f+up*h*.2, f+up*h*.2+Vector((0, -.003, 0)), .011, 'steel', 'metal', 8)


def books(m, x0, x1, y, z, salt):
    r = np.random.default_rng(salt)
    x = x0
    while x < x1-.06:
        t = r.uniform(.042, .068)
        if r.random() < .1:
            x += t
            continue
        binder(m, x, y, z, ['teal', 'navy', 'coral', 'olive', 'grey', 'cream', 'deep'][r.integers(7)], h=r.uniform(.29, .315), t=t)
        x += t+.002


# ------------------------------------------------------------------------------------------------ offices
def Desk(m, l, w, h, v):
    top = 'wood' if v != 2 else 'pale'
    m.box((0, 0, h-.034), (l, w, h), top, 'wood', .006)
    m.box((.004, .004, h-.040), (l-.004, w-.004, h-.034), 'iron', 'soft', 0)
    m.box((.03, w-.05, .28), (l-.5, w-.03, h-.04), 'grey', 'paint', .003)
    for x in (.03, .075):
        pass
    m.box((.03, .06, .02), (.075, w-.06, h-.04), 'iron', 'paint', .005)
    m.box((.015, .03, 0), (.09, w-.03, .03), 'iron', 'paint', .008)
    # the pedestal: a steel carcass, three drawers
    a, b = l-.48, l-.04
    for lo, hi in (((a, .05, .06), (a+.016, w-.05, h-.04)), ((b-.016, .05, .06), (b, w-.05, h-.04)), ((a, w-.066, .06), (b, w-.05, h-.04)), ((a, .05, .06), (b, w-.05, .075))):
        m.box(lo, hi, 'grey', 'paint', .003)
    m.box((a+.03, .1, 0), (b-.03, w-.1, .06), 'dark', 'paint', .004)
    for i, (z0, z1) in enumerate(((.085, .37), (.38, .55), (.56, h-.045))):
        m.drawer(f'Drawer{i+1}', a+.02, b-.02, z0, z1, .5, 'teal' if v != 2 else 'cream', .04, out=.06 if i == 1 and v != 2 else 0, label=('l_crew', 'l_tolls', 'l_passes')[i] if i < 2 else None)
    m.tube((b-.05, .04, h-.10), (b-.05, .036, h-.10), .008, 'brass', 'metal', 8)
    monitor(m, .52, .5, h, .5, 's_gate' if v != 2 else 's_berth')
    keyboard(m, .3, .2, h)
    m.pipe([(.42, .56, h+.02), (.42, w-.02, h+.012), (.42, w+.0, h-.02), (.42, w-.005, .35)], .005, 'dark', 'soft', 6)
    stack(m, 1.02, .58, h, 26, 'manifest', turn=.04)
    paper(m, 'reroute' if v != 2 else 'letter', .98, .24, h+.001, turn=-.22)
    paper(m, 'passes', 1.20, .30, h+.002, turn=.32)
    m.tube((1.12, .2, h+.007), (1.24, .27, h+.007), .004, 'navy', 'soft', 6)
    mug(m, 1.36, .22, h, 'coral' if v != 2 else 'cream')
    # a desk lamp over the papers, a two tier tray
    m.tube((1.40, .64, h), (1.40, .64, h+.018), .075, 'deep', 'paint', 14, lip=.004)
    m.pipe([(1.40, .64, h+.015), (1.44, .68, h+.24), (1.26, .54, h+.42)], .008, 'steel', 'metal', 6)
    m.tube((1.29, .56, h+.44), (1.21, .49, h+.355), .03, 'deep', 'paint', 12, r1=.075)
    m.tube((1.222, .502, h+.366), (1.216, .497, h+.36), .06, 'white', 'lamp', 12)
    for z in (.0, .075):
        m.box((.05, .16, h+z+.004), (.28, .46, h+z+.01), 'iron', 'metal', 0)
        for y in (.16, .455):
            m.box((.05, y, h+z), (.28, y+.005, h+z+.035), 'iron', 'metal', 0)
    for x, y in ((.055, .165), (.275, .165), (.055, .45), (.275, .45)):
        m.tube((x, y, h), (x, y, h+.1), .004, 'iron', 'metal', 6)
    stack(m, .165, .31, h+.01, 14, 'release')
    paper(m, 'letter', .165, .31, h+.0868, turn=.05)


def Chair(m, l, w, h, v):
    c = l/2
    tint = 'teal' if v != 2 else 'iron'
    for i in range(5):
        a = i*2*pi/5+.3
        e = Vector((c+cos(a)*.26, c+sin(a)*.26, .065))
        m.bar((c, c, .10), e+Vector((0, 0, .015)), .045, .028, 'iron', 'paint')
        t = Vector((-sin(a), cos(a), 0))
        for s in (-1, 1):
            m.tube(e-Vector((0, 0, .036))+t*s*.008, e-Vector((0, 0, .036))+t*s*.024, .028, 'rubber', 'soft', 10)
        m.tube(e-Vector((0, 0, .02)), e+Vector((0, 0, .02)), .011, 'steel', 'metal', 6)
    m.tube((c, c, .08), (c, c, .26), .034, 'dark', 'paint', 12)
    m.tube((c, c, .26), (c, c, .42), .02, 'chrome', 'metal', 12)
    m.box((c-.12, c-.12, .415), (c+.12, c+.12, .44), 'iron', 'paint', .005)
    m.box((.06, .05, .44), (.54, .52, .515), tint, 'soft', .03)
    m.box((.085, .075, .505), (.515, .495, .53), tint, 'soft', .018)
    m.bar((c, .50, .44), (c, .575, .66), .06, .014, 'iron', 'metal', up=Y)
    m.bar((c, .535, .58), (c, .575, h), .42, .055, tint, 'soft', up=Y, r=.024)
    m.bar((c, .507, .62), (c, .54, h-.045), .34, .02, tint, 'soft', up=Y, r=.009)
    for s in (-1, 1):
        x = c+s*.255
        m.pipe([(x-s*.02, .30, .46), (x+s*.02, .30, .50), (x+s*.02, .30, .655)], .011, 'iron', 'metal', 6)
        m.box((x+s*.02-.025, .14, .655), (x+s*.02+.025, .40, .68), 'dark', 'soft', .01)


def Cabinets(m, l, w, h, v):
    """Three steel filing cabinets, four drawers each."""
    labels = ['l_crew', 'l_crew2', 'l_tolls', 'l_berths', 'l_manifest', 'l_seals', 'l_year', 'l_passes', 'l_year', 'l_berths', 'l_held', 'l_crew']
    tints = ('teal', 'grey', 'teal') if v != 2 else ('cream', 'olive', 'cream')
    n = 0
    for i in range(3):
        x0, x1 = .008+i*.464, .008+i*.464+.456
        t = tints[i]
        m.box((x0+.02, .06, 0), (x1-.02, w-.03, .05), 'dark', 'paint', .003)
        for lo, hi in (((x0, .024, .045), (x0+.016, w, h)), ((x1-.016, .024, .045), (x1, w, h)), ((x0, w-.014, .045), (x1, w, h)), ((x0, .024, h-.02), (x1, w, h)), ((x0, .024, .045), (x1, w, .06))):
            m.box(lo, hi, t, 'paint', .004)
        for d in range(4):
            z = .068+d*.318
            out = .24 if (i, d) == (1, 2) else 0
            m.drawer(f'Drawer{n+1}', x0+.02, x1-.02, z, z+.306, .42, t, .004, out=out, pull=.15, label=labels[n])
            if out:         # the one somebody went through
                with_y = .06-out
                for k in range(7):
                    m.box((x0+.05, with_y+.03+k*.035, z+.03), (x1-.05, with_y+.034+k*.035, z+.25+.02*(k % 3)), ('card', 'paper', 'sand')[k % 3], 'soft', 0)
            n += 1
        m.tube((x1-.05, .004, h-.05), (x1-.05, .001, h-.05), .008, 'chrome', 'metal', 8)
    carton(m, (.06, .1, h), (.46, .40, h+.25), 'l_year', open_=True)
    stack(m, .74, .26, h, 40, 'rota', turn=.1)
    # a plant pot nobody watered
    m.tube((1.18, .26, h), (1.18, .26, h+.13), .055, 'orange', 'soft', 12, r1=.075, lip=.004)
    m.tube((1.18, .26, h+.115), (1.18, .26, h+.12), .066, 'brown', 'soft', 12)
    for k in range(6):
        a = k*1.05
        m.bar((1.18, .26, h+.12), (1.18+cos(a)*.1, .26+sin(a)*.08, h+.20+.03*(k % 2)), .012, .004, 'sand', 'soft', r=0)


def Shelves(m, l, w, h, v):
    """Slotted steel shelving: files on one, boxes on the other."""
    for x in (0, l/2-.019, l-.038):
        for y in (0, w-.038):
            m.box((x, y, .01), (x+.038, y+.004, h), 'iron', 'paint', .001)
            m.box((x if x < l/2 else x+.034, y, .01), (x+.004 if x < l/2 else x+.038, y+.038, h), 'iron', 'paint', .001)
            m.box((x-.004, y-.004+.004, 0), (x+.042, y+.038, .012), 'rubber', 'soft', .002)
        m.bar((x+.02, .02, .3), (x+.02, w-.02, .9), .004, .022, 'iron', 'metal', r=0)
        m.bar((x+.02, w-.02, .3), (x+.02, .02, .9), .004, .022, 'iron', 'metal', r=0)
    for i in range(5):
        z = .09+i*.46
        m.box((.003, .003, z), (l-.003, w-.003, z+.03), 'grey', 'paint', .004)
        for x in (.1, l/2, l-.1):
            m.screws([(x, .003, z+.015)])
        if i == 4:
            continue
        z += .03
        r = np.random.default_rng(i*31+v)
        for half in (0, 1):
            x0, x1 = .05+half*(l/2-.01), l/2-.035+half*(l/2-.015)
            if (i+half+v) % 3 == 0:
                books(m, x0, x1-.12*(half), .1, z, i*7+half+v)
            else:
                x = x0
                while x < x1-.2:
                    s = r.uniform(.26, .42)
                    s = min(s, x1-x)
                    hh = r.uniform(.2, .36)
                    if r.random() > .14:
                        y = r.uniform(.03, .08)
                        if r.random() < .45:
                            crate(m, (x+.01, y, z), (x+s-.02, w-.06, z+min(hh, .28)), ['teal', 'blue', 'grey', 'coral'][r.integers(4)], label='l_seals' if r.random() < .6 else None)
                        else:
                            carton(m, (x+.01, y, z), (x+s-.02, w-.06, z+hh), ['l_year', 'l_manifest', 'lislecargo', None][r.integers(4)], open_=r.random() < .2)
                    x += s


def Lockers(m, l, w, h, v):
    """Six tall lockers, each with a name card, a vent and a hasp; the third was left open."""
    t = {1: 'teal', 2: 'blue', 3: 'olive'}[v]
    m.box((.01, .06, 0), (l-.01, w, .09), 'dark', 'paint', .003)
    for i in range(7):
        x = min(i*.3, l-.012)
        m.box((x, .03, .09), (x+.012, w, h), t, 'paint', .002)
    for lo, hi in (((0, .03, h-.016), (l, w, h)), ((0, .03, .09), (l, w, .106)), ((0, w-.012, .09), (l, w, h))):
        m.box(lo, hi, t, 'paint', .003)
    for i in range(6):
        x0, x1 = i*.3+.012, i*.3+.298
        z0, z1 = .11, h-.02
        m.box((x0, .06, 1.55), (x1-.002, w-.012, 1.562), t, 'paint', 0)
        opened = i == 2
        with m.part(f'Door{i+1}', (x0+.004, .03, (z0+z1)/2)):
            if not opened:
                d, n = Vector(X), Vector((0, -1, 0))
            else:
                a = 1.75
                d, n = Vector((cos(a), -sin(a), 0)), Vector((-sin(a), -cos(a), 0))
            o = Vector((x0+.003, .028, 0))
            at = lambda u, k, z: o+d*u+n*k+Vector((0, 0, z))
            wd = x1-x0-.006
            m.bar(at(wd/2, .008, z0), at(wd/2, .008, z1), wd, .018, t, 'paint', up=n, r=.004)
            m.bar(at(wd/2, .0185, z0+.05), at(wd/2, .0185, z1-.05), wd-.06, .005, t, 'paint', up=n, r=.002)
            for z in (1.58, 1.62, 1.66, 1.70, .24, .28, .32):
                m.bar(at(.07, .0225, z), at(wd-.07, .0225, z), .018, .006, 'dark', 'soft', up=n, r=.002)
            m.bar(at(wd/2-.045, .022, 1.46), at(wd/2+.045, .022, 1.46), .042, .005, 'steel', 'metal', up=n, r=.001)
            m.print('l_blank' if i % 2 else 'l_crew', at(wd/2, .0245, 1.46), d, Z, .076, .03)
            m.bar(at(wd-.035, .024, .98), at(wd-.035, .024, 1.10), .026, .012, 'chrome', 'metal', up=n, r=.003)
            if not opened:
                m.pipe([at(wd-.035, .034, .985), at(wd-.035, .045, .97), at(wd-.035, .034, .955)], .004, 'chrome', 'metal', 5)
                m.bar(at(wd-.035, .038, .915), at(wd-.035, .038, .955), .034, .016, ('brass', 'iron')[i % 2], 'metal', up=n, r=.003)
            else:
                m.sheet('photo', at(wd*.5, -.0035, 1.40), -d, Z, .12, .07)
                m.sheet('rota', at(wd*.52, -.0035, 1.16), -d, Z, .13, -.05)
    # what is in the open one: overalls on a hook, a helmet on the shelf, boots, a bag
    x = .61
    m.box((x+.005, w-.02, .11), (x+.275, w-.013, h-.02), 'deep', 'paint', 0)
    m.pipe([(x+.14, w-.05, 1.50), (x+.14, w-.12, 1.50)], .006, 'chrome', 'metal', 6)
    m.cut([(-.10, 0), (.10, 0), (.115, .55), (.085, .74), (.03, .78), (-.03, .78), (-.085, .74), (-.115, .55)], (x+.14, .30, .70), X, Z, .07, 'orange', 'soft')
    m.box((x+.035, .262, .98), (x+.245, .338, 1.03), 'yellow', 'soft', .003)
    m.ball((x+.14, .27, 1.60), .105, 'yellow', 'paint', 12, .72)
    m.tube((x+.14, .27, 1.575), (x+.14, .27, 1.59), .125, 'yellow', 'paint', 14, lip=.004)
    for k in (.05, .15):
        m.box((x+k, .10, .108), (x+k+.085, .34, .165), 'brown', 'soft', .02)
        m.box((x+k, .24, .15), (x+k+.085, .35, .33), 'brown', 'soft', .02)
    m.box((.2, .08, h), (.7, .42, h+.12), 'canvas', 'soft', .04)
    carton(m, (1.2, .06, h), (1.62, .40, h+.24), 'l_held')


def Board(m, l, w, h, v):
    """A cork board of a week's notices."""
    y = .035
    m.box((.02, y, .02), (l-.02, w, h-.02), 'card', 'soft', 0)
    for lo, hi in (((0, .018, 0), (l, w, .035)), ((0, .018, h-.035), (l, w, h)), ((0, .018, .035), (.035, w, h-.035)), ((l-.035, .018, .035), (l, w, h-.035))):
        m.box(lo, hi, 'wood', 'wood', .006)
    put = [('rota', .24, .72, .22, .02), ('manifest', .56, .73, .2, -.05), ('reroute', .86, .68, .24, .03), ('photo', 1.22, .82, .24, -.04), ('memo', 1.44, .56, .1, .08),
           ('passes', .22, .33, .19, -.04), ('letter', .5, .32, .2, .05), ('memo2', .74, .36, .1, -.1), ('release', .98, .30, .2, .02), ('seized' if v == 2 else 'coldlog', 1.28, .34, .21, -.03)]
    for i, (n, x, z, s, t) in enumerate(put):
        m.sheet(n, (x, y-.0015*(1+i % 3), z), X, Z, s, t)
        x_, y_, pw, ph = m.prints.at[n]
        top = Vector((x, 0, z))+(Vector(Z)*cos(t)-Vector(X)*sin(t))*(s*ph/pw/2-.016)
        m.tube((top.x, y-.004, top.z), (top.x, y-.016, top.z), .008, ('red', 'yellow', 'blue')[i % 3], 'soft', 8)
    if v != 2:           # somebody followed a box with string
        for a, b in (((.86, .66), (1.28, .42)), ((1.28, .42), (.56, .72))):
            m.bar((a[0], y-.014, a[1]), (b[0], y-.014, b[1]), .003, .003, 'red', 'soft', r=0)


def MapBoard(m, l, w, h, v):
    y = .035
    for lo, hi in (((0, .015, 0), (l, w, .04)), ((0, .015, h-.04), (l, w, h)), ((0, .015, .04), (.04, w, h-.04)), ((l-.04, .015, .04), (l, w, h-.04))):
        m.box(lo, hi, 'iron', 'paint', .008)
    m.box((.03, y, .03), (l-.03, w, h-.03), 'white', 'paint', 0)
    m.print('port', (l/2, y, h/2), X, Z, l-.08, h-.08)
    for x, z, c in ((.44, .92, 'red'), (1.1, .72, 'red'), (1.52, .70, 'orange'), (2.2, .70, 'red'), (.3, .36, 'teal'), (.84, .36, 'teal')):
        m.tube((x, y-.001, z), (x, y-.018, z), .013, c, 'paint', 10, lip=.004)
    m.bar((1.52, y-.012, .70), (2.2, y-.012, .70), .004, .004, 'red', 'soft', r=0)
    m.box((.3, -.0+.005, -.0+.012), (1.0, .02, .03), 'steel', 'metal', .003)
    for x, c in ((.4, 'red'), (.6, 'navy')):
        m.tube((x, .012, .038), (x+.13, .012, .038), .008, c, 'soft', 8)


def Safe(m, l, w, h, v):
    """The harbour master's safe: its thick door stands open and nothing is left in it."""
    t = .07
    for lo, hi in (((0, .10, .05), (t, w, h)), ((l-t, .10, .05), (l, w, h)), ((0, w-t, .05), (l, w, h)), ((0, .10, h-t), (l, w, h)), ((0, .10, .05), (l, w, .05+t))):
        m.box(lo, hi, 'deep', 'paint', .012)
    for lo, hi in (((t, .09, .05+t), (t+.012, .13, h-t)), ((l-t-.012, .09, .05+t), (l-t, .13, h-t)), ((t, .09, h-t-.012), (l-t, .13, h-t)), ((t, .09, .05+t), (l-t, .13, .062+t))):
        m.box(lo, hi, 'chrome', 'metal', .002)
    for x in (.05, l-.13):
        for y in (.14, w-.1):
            m.box((x, y, 0), (x+.08, y+.08, .055), 'iron', 'paint', .006)
    m.box((t, w-t-.008, .05+t), (l-t, w-t, h-t), 'dark', 'soft', 0)
    m.box((t, .16, .5), (l-t, w-t, .515), 'steel', 'metal', .002)
    paper(m, 'release', .34, .36, .517, turn=.4)
    m.box((.5, .3, .05+t), (.66, .5, .2), 'iron', 'paint', .008)
    with m.part('Door1', (.012, .09, h/2)):
        a = 1.32
        d, n = Vector((cos(a), -sin(a), 0)), Vector((-sin(a), -cos(a), 0))
        o = Vector((.012, .092, 0))
        at = lambda u, k, z: o+d*u+n*k+Vector((0, 0, z))
        wd = .30
        m.bar(at(wd/2, .035, .07), at(wd/2, .035, h-.02), wd, .07, 'deep', 'paint', up=n, r=.012)
        m.bar(at(wd/2, -.006, .16), at(wd/2, -.006, h-.11), wd-.1, .02, 'steel', 'metal', up=n, r=.004)
        for z in (.26, .5, .74):
            m.tube(at(wd-.06, -.008, z), at(wd+.012, -.008, z), .016, 'chrome', 'metal', 10)
        m.tube(at(.17, .07, .62), at(.17, .10, .62), .045, 'chrome', 'metal', 16, lip=.006)
        for k in range(4):
            q = k*pi/2+.4
            m.tube(at(.17, .10, .42), at(.17+cos(q)*.075, .10, .42+sin(q)*.075), .008, 'chrome', 'metal', 6)
        m.tube(at(.17, .07, .42), at(.17, .11, .42), .018, 'chrome', 'metal', 10)
    stack(m, .5, .42, h, 30, 'seized', turn=.2)


def Sofa(m, l, w, h, v):
    t = {1: 'teal', 2: 'coral'}[v]
    for x in (.08, l-.14):
        for y in (.08, w-.14):
            m.tube((x+.03, y+.03, 0), (x+.03, y+.03, .13), .018, 'wood', 'wood', 8, r1=.028)
    m.box((.02, .04, .12), (l-.02, w-.02, .27), t, 'soft', .025)
    m.box((.02, w-.24, .25), (l-.02, w-.02, h-.02), t, 'soft', .05)
    for x in (0, l-.17):
        m.box((x, .02, .12), (x+.17, w-.04, .60), t, 'soft', .05)
    for i in range(2):
        x = .175+i*(l-.35)/2
        m.box((x, .0+.01, .26), (x+(l-.35)/2-.008, w-.22, .43), t, 'soft', .035)
        a, b = (x+(l-.35)/4, w-.31, .44), (x+(l-.35)/4, w-.235, .80)
        m.bar(a, b, (l-.35)/2-.012, .13, t, 'soft', up=Y, r=.045)
    m.bar((.30, .42, .45), (.36, .50, .70), .36, .11, 'orange' if v == 1 else 'cream', 'soft', up=(0, 1, -.3), r=.04)
    # a blanket: somebody slept here
    m.box((1.12, .005, .425), (1.68, w-.26, .445), 'cream', 'soft', .008)
    m.box((1.12, -.0+.001, .17), (1.68, .016, .44), 'cream', 'soft', .005)
    for x in (1.2, 1.32, 1.52):
        m.box((x, .0, .17), (x+.035, .0175, .447), 'coral', 'soft', 0)


def Plant(m, l, w, h, v):
    c = .3
    m.tube((c, c, 0), (c, c, .34), .15, 'cream', 'stone', 16, r1=.21, lip=.012)
    m.tube((c, c, .30), (c, c, .345), .222, 'cream', 'stone', 16, lip=.012)
    m.tube((c, c, .33), (c, c, .348), .19, 'brown', 'soft', 14)
    r = np.random.default_rng(5)
    for i in range(16):
        a = i*2.4
        lean = .08+.2*(i/16)
        z = .55+.70*r.random()*(1-.35*i/16)
        tip = Vector((c+cos(a)*lean*1.05, c+sin(a)*lean*1.05, z))
        m.tube((c+cos(a)*.04, c+sin(a)*.04, .34), tip, .006, 'leaf', 'soft', 5, r1=.004)
        d = Vector((cos(a), sin(a), .35 if i % 3 else -.45)).normalized()
        s = Vector((-sin(a), cos(a), 0))
        n = .20+.07*r.random()
        m.cut([(0, 0), (n*.35, .045), (n*.75, .04), (n, 0), (n*.75, -.04), (n*.35, -.045)], tip-d*.03, d, s, .004, 'leaf' if i % 2 else 'leaflight', 'soft')


def Papers(m, l, w, h, v):
    """A dropped folder's worth of paper across the floor."""
    r = np.random.default_rng(40+v)
    names = ['manifest', 'passes', 'reroute', 'release', 'letter', 'rota', 'coldlog', 'seized']
    for i in range(11):
        paper(m, names[(i*3+v) % 8], .16+(l-.32)*r.random(), .18+(w-.36)*r.random(), .002+.0012*i, turn=r.uniform(-pi, pi))
    m.cut([(0, 0), (.24, 0), (.24, .32), (0, .32)], (.5, .4, .017), (cos(.5), sin(.5), 0), (-sin(.5), cos(.5), 0), .002, 'card', 'soft')


def Kitbag(m, l, w, h, v):
    t = 'olive' if v != 2 else 'navy'
    n = 9
    for i in range(n):
        x0, x1 = .03+(l-.06)*i/n, .03+(l-.06)*(i+1)/n
        f = lambda x: .72+.28*sin(pi*min(max((x-.03)/(l-.06), 0), 1))**.5
        a, b = f(x0), f(x1)
        ring = lambda x, k: [(x, w/2+cos(q)*w*.47*k, .165+sin(q)*(.165 if sin(q) < 0 else .16)*k*(1. if sin(q) > 0 else 1.)) for q in [2*pi*j/12+.26 for j in range(12)]]
        p, q = ring(x0, a), ring(x1, b)
        for j in range(12):
            k = (j+1) % 12
            pts = [Vector(p[j]), Vector(p[k]), Vector(q[k]), Vector(q[j])]
            m.face(pts, sum(pts, Vector())/4-Vector(((x0+x1)/2, w/2, .165)), 'soft', t, X)
        if i in (0, n-1):
            e = p if i == 0 else q
            m.face(e, (-1 if i == 0 else 1, 0, 0), 'soft', t, Y)
    m.bar((.12, w/2, .327), (l-.12, w/2, .327), .02, .008, 'dark', 'soft')
    m.box((l-.14, w/2-.012, .325), (l-.10, w/2+.012, .337), 'brass', 'metal', .002)
    for x in (.24, .54):
        m.box((x, .008, .06), (x+.035, w-.008, .333), 'dark', 'soft', .003)
    for y in (.15, w-.15):
        m.pipe([(.257, y, .32), (.30, y, .385), (.50, y, .385), (.557, y, .32)], .010, 'dark', 'soft', 6)
    m.box((.32, .0, .08), (.52, .03, .22), t, 'soft', .012)
    m.print('l_crew', (.42, -.0, .16), X, Z, .09)


# ------------------------------------------------------------------------------------------------ freight and customs
def parcel(m, x, y, z, s, k):
    """One of the parcels the shed was sorting."""
    r = np.random.default_rng(k)
    a, b, c = s*(1+.4*r.random()), s, s*(.5+.4*r.random())
    if k % 4 == 1:
        crate(m, (x, y, z), (x+a, y+b, z+c), ['teal', 'blue', 'coral'][k % 3], label='sctu' if k % 5 == 1 else 'lislecargo')
    elif k % 7 == 3:
        m.box((x, y, z), (x+a, y+b, z+c*.7), 'canvas', 'soft', .05)
        m.bar((x+a/2, y-.001, z+c*.36), (x+a/2, y+b+.001, z+c*.36), .02, c*.7+.004, 'brown', 'soft', r=.001)
    else:
        carton(m, (x, y, z), (x+a, y+b, z+c), [None, 'sander', 'lislecargo', 'fragile', 'halden'][k % 5])


def Conveyor(m, l, w, h, v):
    for x in (.22, l/2, l-.22):
        for y in (.05, w-.11):
            m.box((x-.03, y, .02), (x+.03, y+.06, .62), 'iron', 'paint', .004)
            m.box((x-.07, y-.015, 0), (x+.07, y+.075, .02), 'steel', 'metal', .003)
        m.box((x-.025, .11, .2), (x+.025, w-.11, .25), 'iron', 'paint', .003)
    for y, s in ((0, -1), (w-.06, 1)):
        m.box((0, y, .58), (l, y+.06, h-.05), 'yellow', 'paint', .008)
        f = y if s < 0 else y+.06
        for i in range(int(l/.5)):
            x = .25+i*.5
            m.tube((x, f, .70), (x, f+s*.006, .70), .016, 'iron', 'metal', 8)
        m.box((.02, min(f, f+s*.004)-.0+.0, .605), (l-.02, max(f, f+s*.004), .635), 'dark', 'paint', 0)
        m.box((0, y+.018, h-.05), (l, y+.042, h), 'steel', 'metal', .004)
    n = int(l/.125)
    for i in range(n):
        x = (i+.5)*l/n
        m.tube((x, .06, .735), (x, w-.06, .735), .032 if i % 2 else .032, 'steel', 'metal', 8, ends=False)
    m.box((0, .07, .66), (l, w-.07, .69), 'dark', 'soft', 0)
    # its motor under the bed, the stop button on the rail, a pull cord
    m.tube((1.1, .34, .46), (1.1, .74, .46), .11, 'blue', 'paint', 14, lip=.01)
    for k in range(5):
        m.tube((1.1, .40+k*.055, .46), (1.1, .42+k*.055, .46), .122, 'blue', 'paint', 14)
    m.box((1.0, .42, .54), (1.2, .66, .60), 'iron', 'paint', .008)
    m.box((l-.62, -.0+.0, .62), (l-.50, .012, .76), 'yellow', 'paint', .003)
    m.tube((l-.56, .0, .70), (l-.56, -.022, .70), .028, 'red', 'soft', 12, lip=.006)
    m.pipe([(.1, .03, h+.002), (l-.1, .03, h+.002)], .003, 'red', 'soft', 5)
    x = .18
    for i in range(4):
        k = v*11+i*3
        s = .26+.05*((k*7) % 4)
        parcel(m, x, .16+.05*(k % 3), .768, s, k)
        x += .86+.1*(k % 2)


def SortHead(m, l, w, h, v):
    """The scanner arch the line runs through: it read the label and chose the spur."""
    for x in (0, l-.22):
        for y in (0, w-.30):
            m.box((x, y, .03), (x+.22, y+.30, h-.32), 'cream', 'paint', .012)
            m.box((x-.0, y-.0, 0), (x+.22, y+.30, .05), 'iron', 'paint', .006)
            f = y if y == 0 else y+.30
            s = -1 if y == 0 else 1
            m.print('hazard', (x+.11, f, .34), (1 if s < 0 else -1, 0, 0), Z, .21, .10)
            m.box((x+.04, f, .9), (x+.18, f+s*.006, 1.5), 'teal', 'paint', .003)
            m.screws([(x+.05, f+s*.006, .92), (x+.17, f+s*.006, 1.48)], (0, s, 0))
    m.box((0, 0, h-.32), (l, w, h-.03), 'cream', 'paint', .018)
    m.box((.03, .03, h-.03), (l-.03, w-.03, h), 'iron', 'paint', .006)
    m.box((.06, -.0-.0, h-.27), (l-.06, .004, h-.10), 'deep', 'paint', .002)
    m.print('sander', (.38, 0, h-.185), X, Z, .30)
    m.box((.8, -.004, h-.24), (1.48, .0, h-.13), 'dark', 'soft', .001)
    for i in range(6):
        m.box((.84+i*.105, -.008, h-.215), (.92+i*.105, -.004, h-.155), 'white', 'glow' if i in (0, 1) else 'alert' if i == 4 else 'soft', 0)
    # the bed through it: belt over rollers
    m.box((0, .33, .60), (l, .37, .78), 'yellow', 'paint', .006)
    m.box((0, w-.37, .60), (l, w-.33, .78), 'yellow', 'paint', .006)
    m.box((0, .37, .70), (l, w-.37, .75), 'rubber', 'soft', .012)
    for i in range(3):
        m.box((.22+i*.5, .37, .7502), (.26+i*.5, w-.37, .7512), 'grey', 'soft', 0)
    for x in (.12, l-.2):
        m.box((x, .40, .0), (x+.08, w-.40, .70), 'iron', 'paint', .004)
    # the reading heads hung over the belt, their light still on
    m.box((.35, .55, h-.52), (l-.35, 1.05, h-.32), 'iron', 'paint', .02)
    m.box((.42, .60, h-.535), (l-.42, .70, h-.52), 'white', 'glow', 0)
    for x in (.55, l/2, l-.55):
        m.tube((x, .86, h-.52), (x, .86, h-.58), .05, 'dark', 'paint', 12, r1=.06)
        m.tube((x, .86, h-.578), (x, .86, h-.582), .045, 'red', 'alert', 10)
    m.pipe([(.24, .2, h-.36), (.30, .5, h-.42), (.36, .7, h-.42)], .014, 'dark', 'soft', 6)
    m.tube((.11, .15, h), (.11, .15, h+.03), .035, 'iron', 'paint', 10)
    for i, c in enumerate(('red', 'yellow', 'green')):
        m.tube((.11, .15, h+.03+i*.075), (.11, .15, h+.10+i*.075), .04, c, 'alert' if i == 0 else 'soft', 12, lip=.006)


def PackTable(m, l, w, h, v):
    m.box((0, 0, h-.05), (l, w, h), 'pale', 'wood', .006)
    m.box((.0, -.0, h-.055), (l, .012, h+.002), 'steel', 'metal', .002)
    m.legs(l, w, h-.05, .06, 'blue')
    m.box((.06, .06, .16), (l-.06, w-.06, .19), 'grey', 'paint', .004)
    for y in (.03, w-.07):
        m.box((.09, y, h-.13), (l-.09, y+.04, h-.05), 'blue', 'paint', .004)
    # flat cartons on the lower shelf, a crate of void fill
    for i in range(7):
        m.box((.14+.004*(i % 3), .12, .192+i*.018), (1.02+.006*(i % 2), .84, .206+i*.018), 'card' if i % 3 else 'pale', 'soft', .001)
    crate(m, (1.15, .14, .19), (1.72, .80, .50), 'grey')
    for i in range(9):
        r = np.random.default_rng(i)
        m.ball((1.25+.38*r.random(), .25+.42*r.random(), .49), .075, 'paper', 'soft', 6, .6)
    m.box((1.80, .2, .19), (2.2, .7, .42), 'coral', 'soft', .012)
    # the roll of wrapping paper on its cutter, half a parcel, the scales, tape gun, knife
    for x in (1.02, 1.84):
        m.cut([(0, 0), (.16, 0), (.16, .14), (.08, .24), (0, .14)], (x, .74, h), Y, Z, .012, 'iron', 'paint')
    m.tube((1.0, .82, h+.16), (1.86, .82, h+.16), .012, 'chrome', 'metal', 8)
    m.tube((1.04, .82, h+.16), (1.82, .82, h+.16), .095, 'card', 'soft', 18)
    m.box((1.04, .60, h+.004), (1.82, .73, h+.006), 'card', 'soft', 0)
    m.bar((1.04, .725, h+.03), (1.82, .725, h+.03), .02, .012, 'chrome', 'metal')
    carton(m, (.16, .28, h), (.72, .72, h+.30), 'sctu' if v == 1 else 'halden', open_=True)
    m.box((1.92, .52, h), (2.30, .90, h+.05), 'iron', 'paint', .008)
    m.box((1.94, .54, h+.05), (2.28, .88, h+.07), 'chrome', 'metal', .006)
    m.bar((2.11, .92, h+.02), (2.11, .92, h+.34), .03, .03, 'iron', 'paint')
    m.box((2.0, .885, h+.30), (2.22, .925, h+.42), 'iron', 'paint', .008)
    m.box((2.02, .8835, h+.32), (2.20, .885, h+.40), 'green', 'glow', 0)
    m.tube((1.40, .24, h+.05), (1.40, .29, h+.05), .05, 'pale', 'soft', 16)
    m.bar((1.40, .265, h+.05), (1.56, .265, h+.075), .035, .03, 'red', 'soft')
    m.box((1.03, .16, h), (1.18, .19, h+.014), 'yellow', 'soft', .004)
    m.box((1.18, .168, h+.004), (1.23, .182, h+.007), 'chrome', 'metal', 0)
    paper(m, 'manifest', .92, .30, h+.001, turn=.14)
    paper(m, 'reroute' if v == 1 else 'passes', 1.68, .34, h+.001, turn=-.3)


def Wrapper(m, l, w, h, v):
    """The pallet wrapper: a turntable with a load on it, the mast and its film carriage."""
    c = (.8, .8)
    m.tube((*c, 0), (*c, .05), .79, 'iron', 'paint', 28, lip=.008)
    m.tube((*c, .05), (*c, .10), .74, 'steel', 'metal', 28, lip=.008)
    for i in range(12):
        a = i*pi/6
        m.box((c[0]+cos(a)*.66-.02, c[1]+sin(a)*.66-.02, .1), (c[0]+cos(a)*.66+.02, c[1]+sin(a)*.66+.02, .103), 'yellow', 'paint', 0)
    pallet(m, .28, .28, .10, 1.04, 1.04)
    z = .235
    for i in range(4):
        for j, (x, y) in enumerate(((.30, .30), (.81, .30), (.30, .81), (.81, .81))):
            k = (i*3+j) % 5
            carton(m, (x, y, z+i*.27), (x+.49, y+.49, z+.265+i*.27), [None, 'sander', None, 'lislecargo', None][k], ['card', 'pale', 'card'][(i+j) % 3])
    for i in range(5):
        a = .26+i*.13
        m.box((.292-.003*(i % 2), .292-.003*(i % 2), a), (1.308+.003*(i % 2), 1.308+.003*(i % 2), a+.15), 'ice', 'glass', 0, 'tb')
    m.box((1.72, .36, 0), (l, 1.24, .12), 'iron', 'paint', .012)
    m.box((1.84, .62, .12), (2.12, .98, h), 'yellow', 'paint', .02)
    m.box((1.82, .70, .2), (1.845, .90, h-.1), 'dark', 'paint', .003)
    m.tube((1.80, .77, .2), (1.80, .77, h-.1), .012, 'chrome', 'metal', 8)
    m.tube((1.80, .83, .2), (1.80, .83, h-.1), .012, 'chrome', 'metal', 8)
    m.box((1.60, .60, .86), (1.82, 1.0, 1.32), 'iron', 'paint', .016)
    m.tube((1.64, .52, .84), (1.64, .52, 1.36), .075, 'ice', 'soft', 16)
    m.tube((1.64, .52, .80), (1.64, .52, 1.40), .02, 'chrome', 'metal', 8)
    m.box((1.86, .30, 1.05), (2.10, .62, 1.50), 'cream', 'paint', .014)
    m.box((1.89, .297, 1.27), (2.07, .3, 1.45), 'green', 'glow', 0)
    for i, t in enumerate(('green', 'yellow', 'red')):
        m.tube((1.91+i*.07, .30, 1.15), (1.91+i*.07, .284, 1.15), .02, t, 'soft', 10, lip=.004)
    m.print('hazard', (1.98, .36, .06), X, Z, .40, .08)
    m.print('volt', (1.98, .62, 1.72), X, Z, .13)


def pallet(m, x, y, z, a, b):
    for i in range(3):
        m.box((x, y+i*(b-.10)/2, z), (x+a, y+i*(b-.10)/2+.10, z+.022), 'wood', 'wood', .003)
        for j in range(3):
            m.box((x+j*(a-.12)/2, y+i*(b-.10)/2, z+.022), (x+j*(a-.12)/2+.12, y+i*(b-.10)/2+.10, z+.10), 'brown', 'wood', .003)
    n = max(5, round(a/.16))
    for i in range(n):
        g = .02
        p = (a+g)/n
        m.box((x+i*p, y, z+.10), (x+i*p+p-g, y+b, z+.13), ('pale', 'wood', 'pale', 'sand')[i % 4], 'wood', .003)


def RollCage(m, l, w, h, v):
    m.box((.02, .02, .14), (l-.02, w-.02, .17), 'steel', 'metal', .004)
    m.box((.05, .05, .17), (l-.05, w-.05, .182), 'pale', 'wood', .002)
    for lo, hi in (((0, 0, .13), (l, .03, .18)), ((0, w-.03, .13), (l, w, .18)), ((0, 0, .13), (.03, w, .18)), ((l-.03, 0, .13), (l, w, .18))):
        m.box(lo, hi, 'blue', 'paint', .004)
    for x in (.12, l-.12):
        for y in (.12, w-.12):
            m.box((x-.05, y-.04, .115), (x+.05, y+.04, .135), 'steel', 'metal', .003)
            for s in (-1, 1):
                m.box((x-.03+.01, y+s*.032-.003, .05), (x+.05, y+s*.032+.003, .118), 'steel', 'metal', .001)
            m.tube((x+.015, y-.022, .062), (x+.015, y+.022, .062), .062, 'rubber', 'soft', 14, lip=.008)
    def side(a, b, n):
        a, b = Vector(a), Vector(b)
        for p in (a, b):
            m.tube(p, p+Vector((0, 0, h-.18-.015)), .015, 'steel', 'metal', 8)
        m.tube(a+Vector((0, 0, h-.195)), b+Vector((0, 0, h-.195)), .015, 'steel', 'metal', 8)
        for i in range(1, n):
            p = a.lerp(b, i/n)
            m.tube(p, p+Vector((0, 0, h-.2)), .0035, 'steel', 'metal', 4, ends=False)
        for i in range(1, 6):
            z = Vector((0, 0, (h-.2)*i/6))
            m.tube(a+z, b+z, .0035, 'steel', 'metal', 4, ends=False)
    side((.018, .02, .18), (.018, w-.02, .18), 9)
    side((l-.018, .02, .18), (l-.018, w-.02, .18), 9)
    side((.03, w-.018, .18), (l-.03, w-.018, .18), 12)
    m.box((.10, .0+.004, 1.10), (.34, .012, 1.26), 'cream', 'paint', .002)
    m.bar((.02, .012, 1.18), (l-.02, .012, 1.18), .012, .012, 'blue', 'paint')
    m.print('sander', (.22, .004, 1.18), X, Z, .22)
    if v != 3:
        carton(m, (.07, .10, .185), (.60, .78, .62), 'lislecargo')
        parcel(m, .64, .14, .185, .40, 5+v)
        carton(m, (.09, .14, .62), (.54, .74, .94), 'fragile', 'pale')
        m.box((.58, .16, .58), (1.10, .74, .80), 'canvas', 'soft', .07)
        carton(m, (.20, .18, .94), (.70, .66, 1.20 if v == 1 else 1.12), None)
    else:
        for i in range(4):
            m.box((.12, .16, .185+i*.09), (1.06, .74, .27+i*.09), ('sky', 'canvas', 'cream', 'sky')[i], 'soft', .03)


def XRay(m, l, w, h, v):
    """The baggage scanner: a lead box over a belt, its curtains, the operator's screen on top."""
    m.box((.98, .06, 0), (2.42, w-.06, .14), 'iron', 'paint', .01)
    m.box((.90, 0, .14), (2.50, w, h-.02), 'cream', 'paint', .03)
    m.box((.94, .04, h-.03), (2.46, w-.04, h), 'steel', 'metal', .008)
    m.box((.92, -.004, 1.16), (2.48, .0, 1.34), 'deep', 'paint', .002)
    m.print('lislecargo', (1.16, -.004, 1.25), X, Z, .30)
    m.print('volt', (2.36, -.004, 1.25), X, Z, .13)
    for x in (1.02, 1.74):
        m.box((x, -.006, .22), (x+.66, .0, .56), 'grey', 'paint', .003)
        for k in range(6):
            m.box((x+.08, -.009, .27+k*.04), (x+.58, -.006, .285+k*.04), 'dark', 'soft', 0)
        m.screws([(x+.03, -.006, .25), (x+.63, -.006, .25), (x+.03, -.006, .53), (x+.63, -.006, .53)])
    for a, b in ((0, .92), (2.48, l)):
        for y in (.22, w-.27):
            m.box((a, y, .54), (b, y+.05, .76), 'steel', 'metal', .005)
        m.box((a+.03, .27, .66), (b-.03, w-.27, .72), 'rubber', 'soft', .014)
        for e in (a+.05, b-.05):
            m.tube((e, .27, .69), (e, w-.27, .69), .038, 'steel', 'metal', 10)
        x = a+.12 if a == 0 else b-.18
        for y in (.24, w-.30):
            m.box((x, y, .02), (x+.06, y+.06, .54), 'iron', 'paint', .004)
            m.box((x-.03, y-.02, 0), (x+.09, y+.08, .02), 'steel', 'metal', .003)
    for x, s in ((.90, -1), (2.50, 1)):
        m.box((min(x, x+s*.02), .26, .64), (max(x, x+s*.02), w-.26, 1.14), 'iron', 'paint', .004)
        for k in range(8):
            y = .295+k*.09
            m.bar((x+s*.024, y+.04, 1.10), (x+s*(.026+.05*((k*3+v) % 4 == 1)), y+.04, .735), .008, .084, 'dark', 'soft', up=Y, r=.001)
    # what was going through: a case, a tray of pockets
    m.box((.14, .42, .725), (.62, .84, .87), 'brown', 'soft', .02)
    for y in (.50, .72):
        m.box((.136, y, .722), (.624, y+.04, .873), 'dark', 'soft', .002)
    m.pipe([(.33, .42, .80), (.33, .39, .80), (.43, .39, .80), (.43, .42, .80)], .008, 'dark', 'soft', 6)
    m.box((2.72, .38, .722), (3.14, .84, .74), 'grey', 'soft', .004)
    for lo, hi in (((2.72, .38, .74), (2.735, .84, .81)), ((3.125, .38, .74), (3.14, .84, .81)), ((2.735, .38, .74), (3.125, .395, .81)), ((2.735, .825, .74), (3.125, .84, .81))):
        m.box(lo, hi, 'grey', 'soft', .003)
    m.box((2.80, .50, .74), (2.90, .66, .752), 'dark', 'soft', .003)
    m.tube((3.0, .56, .741), (3.0, .56, .75), .035, 'brass', 'metal', 14)
    monitor(m, 1.42, .34, h, .52, 's_xray')
    monitor(m, 2.02, .38, h, .44, 's_gate')
    m.box((1.16, .10, h), (1.62, .26, h+.02), 'dark', 'soft', .006)
    for k in range(8):
        m.tube((1.20+k*.053, .18, h+.02), (1.20+k*.053, .18, h+.032), .016, ('red', 'grey', 'grey', 'yellow', 'grey', 'green', 'grey', 'grey')[k], 'soft', 8)
    m.tube((2.40, .1, h), (2.40, .1, h+.16), .03, 'red', 'alert', 12, lip=.008)


def Seized(m, l, w, h, v):
    """A lot customs kept: on its pallet, taped round, tagged."""
    pallet(m, 0, 0, 0, l, w)
    z = .132
    if v == 1:            # a chest with its lid off, rolls of cloth
        for lo, hi in (((.10, .10, z), (l-.10, .13, .72)), ((.10, w-.13, z), (l-.10, w-.10, .72)), ((.10, .13, z), (.13, w-.13, .72)), ((l-.13, .13, z), (l-.10, w-.13, .72))):
            m.box(lo, hi, 'wood', 'wood', .004)
        for zz in (.20, .62):
            m.box((.085, .085, zz), (l-.085, w-.085, zz+.07), 'brown', 'wood', .004)
        m.box((.13, .13, .5), (l-.13, w-.13, .56), 'sand', 'soft', .02)
        for i, c in enumerate(('coral', 'teal', 'cream', 'plum', 'navy')):
            m.tube((.22+i*.21, .18, .62+.03*(i % 2)), (.22+i*.21, w-.18, .62+.03*(i % 2)), .098, c, 'soft', 14, lip=.012)
            m.tube((.22+i*.21, .178, .62+.03*(i % 2)), (.22+i*.21, .182, .62+.03*(i % 2)), .03, 'card', 'soft', 10)
        m.bar((l/2, w-.075, .135), (l/2, w-.02, h-.02), .95, .024, 'wood', 'wood', up=Y)
    elif v == 2:          # drums, one leaking, a crate across them
        for i, (x, y) in enumerate(((.33, .33), (.95, .33), (.64, .79))):
            m.tube((x, y, z), (x, y, z+.80), .27, ('blue', 'coral', 'blue')[i], 'paint', 20, lip=.012)
            for q in (.26, .53):
                m.tube((x, y, z+q), (x, y, z+q+.03), .279, ('blue', 'coral', 'blue')[i], 'paint', 20, lip=.008)
            m.tube((x+.12, y, z+.80), (x+.12, y, z+.822), .032, 'steel', 'metal', 10)
            m.print('hazard' if i == 1 else 'l_held', (x, y-.271, z+.40), X, Z, .20 if i == 1 else .14)
        for k in range(5):
            m.box((.26+k*.16, .24, .955), (.40+k*.16, .86, .975), 'pale', 'wood', .003)
        for y in (.28, .78):
            m.box((.26, y, .935), (1.04, y+.05, .955), 'brown', 'wood', .003)
        carton(m, (.40, .34, .975), (.88, .74, 1.19), 'fragile')
    else:                 # an old cabinet, a clock, cases: somebody's house
        m.box((.62, .14, z), (l-.05, w-.10, z+.86), 'brown', 'wood', .012)
        m.box((.60, .12, z+.86), (l-.03, w-.08, z+.90), 'brown', 'wood', .008)
        for i in range(2):
            m.box((.65+i*.29, .125, z+.06), (.92+i*.29, .14, z+.56), 'wood', 'wood', .004)
        m.box((.65, .125, z+.62), (l-.08, .14, z+.80), 'wood', 'wood', .004)
        m.tube((.89, .125, z+.30), (.89, .105, z+.30), .012, 'brass', 'metal', 8)
        m.tube((.97, .125, z+.30), (.97, .105, z+.30), .012, 'brass', 'metal', 8)
        m.box((.80, .30, z+.90), (1.06, .52, z+1.06), 'wood', 'wood', .02)
        m.print('clock', (.93, .30, z+.98), X, Z, .125)
        for i, c in enumerate(('brown', 'canvas', 'coral')):
            m.box((.06, .12+.01*i, z+i*.20), (.56, .84-.02*i, z+.19+i*.20), c, 'soft', .025)
            m.box((.27, .10+.01*i, z+.07+i*.20), (.35, .12+.01*i, z+.11+i*.20), 'brass', 'metal', .003)
    e = .036
    for a, b, t in (((e, e), (l-e, e), X), ((l-e, w-e), (e, w-e), (-1, 0, 0)), ((e, w-e), (e, e), (0, -1, 0)), ((l-e, e), (l-e, w-e), Y)):
        c = Vector(((a[0]+b[0])/2, (a[1]+b[1])/2, .58))
        n = Vector(t).cross(Vector(Z))
        d = abs(a[0]-b[0])+abs(a[1]-b[1])
        m.bar(c-Vector(t)*d/2, c+Vector(t)*d/2, .001, .062, 'yellow', 'soft', r=0)
        m.print('tape', c+n*.0006, t, Z, d, .06)
    m.print('tag', (.36, e-.002, .42), X, Z, .11)
    m.sheet('seized', (l-.32, e-.003, .40), X, Z, .15, .06)


def Turnstile(m, l, w, h, v):
    for y0, y1, s in ((0, .24, -1), (w-.24, w, 1)):
        m.box((.08, y0+.02, .05), (l-.08, y1-.02, .94), 'cream', 'paint', .02)
        m.box((.10, y0+.03, 0), (l-.10, y1-.03, .06), 'dark', 'paint', .004)
        m.box((.04, y0, .94), (l-.04, y1, .99), 'steel', 'metal', .014)
        f = y0+.02 if s < 0 else y1-.02
        m.box((.16, min(f, f+s*.006), .16), (l-.16, max(f, f+s*.006), .60), 'teal', 'paint', .003)
        m.box((.10, min(f, f+s*.003), .66), (l-.10, max(f, f+s*.003), .70), 'orange', 'paint', 0)
    m.tube((.70, .22, .80), (.70, .30, .80), .085, 'chrome', 'metal', 16, lip=.01)
    for k in range(3):
        a = k*2*pi/3+.5
        d = Vector((sin(a)*.80, .60, -cos(a)*.80)).normalized()
        if d.z > .4:
            d.z = .12
        m.tube((.70, .29, .80), Vector((.70, .29, .80))+d*.40, .019, 'chrome', 'metal', 10, lip=.004)
    # the reader: a dead card on it, a lamp that says no
    m.box((.26, .035, .99), (.56, .205, 1.04), 'dark', 'paint', .008)
    m.bar((.30, .12, 1.055), (.52, .12, 1.085), .13, .02, 'iron', 'paint')
    m.box((.60, .06, .991), (.68, .18, 1.08), 'dark', 'paint', .01)
    m.box((.618, .055, 1.01), (.662, .06, 1.065), 'red', 'alert', 0)
    m.box((.33, .08, 1.0885), (.415, .135, 1.0905), 'cream', 'soft', 0)
    m.print('l_crew', (.86, .02, .80), X, Z, .13)


# ------------------------------------------------------------------------------------------------ cold stores, power, radio
def ColdShelf(m, l, w, h, v):
    for x in (.02, l/2, l-.02):
        for y in (.02, w-.02):
            m.tube((x, y, .03), (x, y, h), .016, 'chrome', 'metal', 8, lip=.003)
            m.tube((x, y, 0), (x, y, .035), .024, 'rubber', 'soft', 8)
    for i, z in enumerate((.15, .65, 1.15, 1.65)):
        for y in (.02, w-.02):
            m.bar((.02, y, z), (l-.02, y, z), .014, .03, 'chrome', 'metal')
        for x in (.02, l-.02):
            m.bar((x, .02, z), (x, w-.02, z), .014, .03, 'chrome', 'metal')
        for k in range(1, 12):
            m.bar((.02, .02+(w-.04)*k/12, z+.008), (l-.02, .02+(w-.04)*k/12, z+.008), .005, .006, 'chrome', 'metal', r=0, ends=False)
        m.box((.03, -.0+.0, z-.018), (l-.03, .005, z+.02), 'blue', 'soft', 0)
        for k in range(4):
            m.print(('l_seals', 'l_held', 'l_blank')[(k+i) % 3], (.3+k*.6, .0, z+.001), X, Z, .09, .032)
        r = np.random.default_rng(i+v*9)
        x = .06
        z += .016
        while x < l-.32:
            s = r.uniform(.30, .44)
            q = r.random()
            x1 = min(x+s, l-.05)
            if q < .28 or (v == 2 and i == 1):
                pass                                  # taken
            elif q < .66:
                crate(m, (x, .08, z), (x1, w-.08, z+.24), 'ice', 'teal' if r.random() < .6 else 'coral', 'cross' if r.random() < .5 else 'l_seals')
            else:
                for a in range(3):
                    for b in range(4):
                        if r.random() < .8:
                            c = (x+.05+a*.095, .14+b*.12, z)
                            m.tube(c, (c[0], c[1], z+.13), .032, 'ice', 'soft', 10, lip=.005)
                            m.tube((c[0], c[1], z+.13), (c[0], c[1], z+.16), .02, ('teal', 'coral', 'orange')[(a+i) % 3], 'soft', 10)
                            m.tube((c[0], c[1], z+.035), (c[0], c[1], z+.095), .0328, 'white', 'soft', 10, ends=False)
            x = x1+.03


def MedCrates(m, l, w, h, v):
    pallet(m, 0, 0, 0, l, w)
    def case(x, y, z, open_=False):
        a, b, c = .74, .53, .40
        m.box((x+.01, y+.01, z), (x+a-.01, y+b-.01, z+c), 'white', 'soft', .03)
        for k in (.10, .32, .54):
            m.box((x+k, y+.002, z+.02), (x+k+.05, y+b-.002, z+c-.03), 'white', 'soft', .008)
        if not open_:
            m.box((x, y, z+c), (x+a, y+b, z+c+.085), 'teal', 'soft', .022)
            m.box((x+.08, y+.08, z+c+.08), (x+a-.08, y+b-.08, z+c+.094), 'teal', 'soft', .006)
        else:
            m.box((x+.05, y+.05, z+c-.05), (x+a-.05, y+b-.05, z+c+.001), 'ice', 'soft', 0)
            for i in range(5):
                for j in range(3):
                    m.tube((x+.13+i*.12, y+.14+j*.125, z+c-.05), (x+.13+i*.12, y+.14+j*.125, z+c+.035), .026, 'ice' if (i+j) % 4 else 'coral', 'soft', 8, lip=.005)
            m.bar((x+a/2, y+b+.0, z+.06), (x+a/2, y+b+.03, z+.57), a-.02, .06, 'teal', 'soft', up=Y, r=.016)
        for k in (.17, a-.23):
            m.box((x+k, y-.012, z+c-.07), (x+k+.06, y+.004, z+c+.05 if not open_ else z+c), 'steel', 'metal', .004)
        m.print('cross', (x+a/2, y+.0015, z+.20), X, Z, .19)
        m.print('snow', (x+.10, y+.0015, z+.13), X, Z, .10)
        m.print('sctu', (x+a-.13, y+.0015, z+.10), X, Z, .17)
    z = .132
    for x, y in ((.04, .04), (.82, .04), (.04, .62), (.82, .62)):
        case(x, y, z)
    case(.24, .16, z+.49, v == 2)
    # one strap still round the lower row, the other cut
    m.box((.44, .028, z), (.48, w-.03, z+.505), 'orange', 'soft', .001)
    m.box((1.20, .028, z+.2), (1.24, .0385, z+.492), 'orange', 'soft', 0)
    m.pipe([(1.22, .03, z+.2), (1.25, -.0+.01, z+.05), (1.33, .01, .01)], .008, 'orange', 'soft', 5)


def Fridge(m, l, w, h, v):
    m.box((.05, .10, 0), (l-.05, w-.04, .08), 'dark', 'paint', .004)
    m.box((0, .055, .07), (l, w, h), 'white', 'paint', .025)
    for k in range(6):
        m.box((.10, .096, .012+k*.011), (l-.10, .1, .017+k*.011), 'grey', 'soft', 0)
    for i, (z0, z1) in enumerate(((.09, 1.22), (1.235, h-.015))):
        with m.part(f'Door{i+1}', (l-.01, .05, (z0+z1)/2)):
            m.box((.008, .0, z0), (l-.008, .050, z1), 'white', 'paint', .018)
            m.box((.014, .050, z0+.01), (l-.014, .056, z1-.01), 'dark', 'soft', 0)
            m.tube((.07, -.0-.026, z0+.22 if i == 0 else z0+.08), (.07, -.026, z1-.08 if i == 0 else z1-.24), .011, 'chrome', 'metal', 8, lip=.002)
            for z in ((z0+.24, z1-.10) if i == 0 else (z0+.10, z1-.26)):
                m.tube((.07, .002, z), (.07, -.026, z), .008, 'chrome', 'metal', 6)
            if i:
                m.sheet('photo', (.46, -.0005, 1.66), X, Z, .15, -.06)
                m.sheet('memo', (.66, -.0005, 1.52), X, Z, .1, .08)
                for x, z, c in ((.46, 1.71, 'red'), (.66, 1.56, 'teal')):
                    m.tube((x, 0, z), (x, -.008, z), .014, c, 'soft', 10)
            else:
                m.box((.40, -.004, 1.10), (.56, .0, 1.15), 'dark', 'soft', 0)
                m.box((.43, -.006, 1.112), (.49, -.004, 1.138), 'white', 'glow', 0)
    m.print('snow', (.72, -.0, 1.05), X, Z, .11)
    carton(m, (.12, .22, h), (.46, .62, h+.17), None)
    m.tube((.66, .42, h), (.66, .42, h+.10), .10, 'steel', 'metal', 14, lip=.006)


def Batteries(m, l, w, h, v):
    for x in (0, l-.05):
        for y in (.02, w-.07):
            m.box((x, y, .01), (x+.05, y+.05, h-.02), 'iron', 'paint', .005)
            m.box((x-.0, y-.01+.0, 0), (x+.05, y+.06, .014), 'steel', 'metal', .002)
        m.bar((x+.025, .06, .3), (x+.025, w-.06, 1.0), .012, .03, 'iron', 'paint')
    n = 0
    for z in (.12, .64, 1.16):
        for y in (.02, w-.07):
            m.box((.05, y, z), (l-.05, y+.05, z+.05), 'iron', 'paint', .004)
        m.box((.05, .07, z+.03), (l-.05, w-.07, z+.05), 'grey', 'paint', .002)
        for i in range(6):
            x = .10+i*.305
            t = z+.05
            m.box((x, .08, t), (x+.27, w-.08, t+.27), 'iron', 'soft', .012)
            m.box((x-.003, .077, t+.27), (x+.273, w-.077, t+.305), 'blue', 'soft', .008)
            m.box((x+.03, .076, t+.08), (x+.24, .08, t+.19), 'cream', 'soft', 0)
            m.print('volt', (x+.065, .076, t+.135), X, Z, .06)
            m.box((x+.11, .0745, t+.12), (x+.22, .076, t+.15), 'dark', 'soft', 0)
            m.box((x+.118, .0735, t+.128), (x+.118+.012*(3+n % 5), .0745, t+.142), 'white', 'glow' if n % 5 else 'alert', 0)
            for y, c in ((.20, 'red'), (w-.20, 'dark')):
                m.tube((x+.135, y, t+.305), (x+.135, y, t+.335), .022, c, 'soft', 10)
                m.tube((x+.135, y, t+.33), (x+.135, y, t+.345), .010, 'copper', 'metal', 6)
                if i < 5:
                    m.pipe([(x+.135, y, t+.338), (x+.21, y, t+.375), (x+.37, y, t+.375), (x+.44, y, t+.338)], .009, c, 'soft', 6)
            n += 1
        m.pipe([(.02, .2, z+.40), (.10, .2, z+.40), (.235, .2, z+.39)], .012, 'red', 'soft', 6)
    m.box((l/2-.16, .0+.0, h-.10), (l/2+.16, .02, h), 'yellow', 'paint', .004)
    m.print('volt', (l/2, 0, h-.05), X, Z, .085)


def RadioRack(m, l, w, h, v):
    """Two bays of sets: receivers, a tuner, a tape logger. Two of them are still listening."""
    for j, x in enumerate((0, .71)):
        a, b = x, x+.69
        for lo, hi in (((a, .03, .08), (a+.02, w, h)), ((b-.02, .03, .08), (b, w, h)), ((a, .03, h-.03), (b, w, h)), ((a, w-.02, .08), (b, w, h)), ((a, .03, .06), (b, w, .09))):
            m.box(lo, hi, 'deep', 'paint', .005)
        m.box((a+.03, .08, 0), (b-.03, w-.03, .06), 'dark', 'paint', .003)
        m.box((a+.02, .10, .09), (b-.02, .12, h-.03), 'dark', 'soft', 0)
        z = .10
        kinds = ('blank', 'power', 'tape', 'radio', 'scope', 'radio') if j == 0 else ('power', 'radio', 'radio', 'patch', 'scope', 'blank')
        for i, k in enumerate(kinds):
            hh = {'blank': .20, 'power': .26, 'tape': .40, 'radio': .27, 'scope': .30, 'patch': .24}[k]
            z1 = min(z+hh, h-.035)
            c = {'blank': 'grey', 'power': 'iron', 'tape': 'cream', 'radio': 'cream', 'scope': 'teal', 'patch': 'iron'}[k]
            m.box((a+.022, .022, z+.004), (b-.022, .10, z1-.004), c, 'paint', .005)
            for s in (a+.045, b-.045):
                m.pipe([(s, .022, z+.04), (s, -.0+.002, z+.05), (s, .002, z1-.05), (s, .022, z1-.04)], .006, 'chrome', 'metal', 5)
            mid, mz = (a+b)/2, (z+z1)/2
            if k == 'radio':
                m.box((mid-.20, .017, mz-.005), (mid+.06, .022, mz+.075), 'dark', 'soft', .001)
                m.box((mid-.19, .015, mz+.005), (mid+.05, .017, mz+.065), 'white', 'glow' if (i, j) in ((3, 0), (1, 1)) else 'soft', 0) if (i, j) in ((3, 0), (1, 1)) else m.box((mid-.19, .015, mz+.005), (mid+.05, .017, mz+.065), 'iron', 'soft', 0)
                m.tube((mid+.15, .022, mz+.03), (mid+.15, -.008, mz+.03), .042, 'dark', 'soft', 16, lip=.006)
                m.box((mid+.147, -.0095, mz+.035), (mid+.153, -.008, mz+.068), 'white', 'soft', 0)
                for q in range(6):
                    m.tube((mid-.18+q*.05, .022, mz-.05), (mid-.18+q*.05, .006, mz-.05), .013, ('dark', 'dark', 'red')[q % 3], 'soft', 8)
                m.tube((mid+.10, .022, mz-.06), (mid+.10, .010, mz-.06), .012, 'steel', 'metal', 8)
            elif k == 'tape':
                for s in (-1, 1):
                    p = Vector((mid+s*.12, .018, mz+.05))
                    m.tube(p+Vector((0, .004, 0)), p-Vector((0, .004, 0)), .098, 'steel', 'metal', 20)
                    m.tube(p-Vector((0, .004, 0)), p-Vector((0, .010, 0)), .06 if s < 0 else .085, 'brown', 'soft', 18)
                    m.tube(p-Vector((0, .010, 0)), p-Vector((0, .02, 0)), .02, 'iron', 'paint', 10)
                for q in range(5):
                    m.box((mid-.15+q*.065, .008, mz-.13), (mid-.105+q*.065, .022, mz-.10), 'red' if q == 0 else 'dark', 'soft', .003)
            elif k == 'scope':
                m.print('s_wave', (mid-.05, .022, mz), X, Z, .34, hh-.07)
                for q in range(3):
                    m.tube((mid+.20, .022, mz-.07+q*.07), (mid+.20, .004, mz-.07+q*.07), .018, 'dark', 'soft', 10, lip=.004)
            elif k == 'power':
                for q in range(2):
                    m.tube((mid-.14+q*.15, .022, mz+.02), (mid-.14+q*.15, .012, mz+.02), .055, 'dark', 'soft', 16)
                    m.print(('d_a', 'd_b')[q], (mid-.14+q*.15, .012, mz+.02), X, Z, .095)
                m.box((mid+.12, .008, mz-.03), (mid+.17, .022, mz+.05), 'red', 'soft', .005)
                for q in range(9):
                    m.box((a+.10+q*.055, .020, mz-.10), (a+.135+q*.055, .022, mz-.075), 'dark', 'soft', 0)
            elif k == 'patch':
                for q in range(10):
                    for r in range(2):
                        m.tube((mid-.20+q*.044, .022, mz-.03+r*.06), (mid-.20+q*.044, .016, mz-.03+r*.06), .010, 'brass', 'metal', 6)
                m.pipe([(mid-.156, .018, mz-.03), (mid-.13, -.012, mz-.13), (mid-.02, -.012, mz-.12), (mid+.02, .018, mz+.03)], .006, 'red', 'soft', 5)
                m.pipe([(mid+.064, .018, mz-.03), (mid+.09, -.010, mz-.16), (mid+.17, -.010, mz-.12), (mid+.196, .018, mz-.03)], .006, 'yellow', 'soft', 5)
            z = z1
            if z > h-.09:
                break
    m.box((.24, .12, h), (.60, .46, h+.0+.12), 'iron', 'paint', .012)
    for q in range(7):
        m.box((.27+q*.045, .118, h+.03), (.295+q*.045, .12, h+.09), 'dark', 'soft', 0)
    m.tube((1.05, .3, h), (1.05, .3, h+.10), .07, 'iron', 'paint', 12, lip=.004)


def Unmarked(m, l, w, h, v):
    """What Berth 0 ships: no marks, no doors, a seam of light nobody put there."""
    m.box((.04, .04, 0), (l-.04, w-.04, .10), 'black', 'metal', .02)
    m.box((.05, .05, .10), (l-.05, w-.05, .50), 'iron', 'metal', .03)
    m.box((.05, .05, .555), (l-.05, w-.05, h-.05), 'iron', 'metal', .04)
    m.box((.075, .075, .49), (l-.075, w-.075, .565), 'white', 'glow', 0)
    for x in (0, .74, 1.50, l-.16):
        for y0, y1 in ((0, .07), (w-.07, w)):
            m.box((x, y0, .06), (x+.16, y1, h-.10), 'dark', 'metal', .02)
        m.box((x, 0, h-.12), (x+.16, w, h), 'dark', 'metal', .03)
    for x in (.45, 1.19, 1.96):
        for y, s in ((.05, -1), (w-.05, 1)):
            m.box((x-.17, min(y, y+s*.012), .68), (x+.17, max(y, y+s*.012), 1.06), 'dark', 'metal', .008)
            m.box((x-.12, min(y+s*.012, y+s*.018), .74), (x+.12, max(y+s*.012, y+s*.018), 1.00), 'iron', 'metal', .004)
    for x in (.02, l-.02):
        s = -1 if x < 1 else 1
        m.box((min(x, x+s*.02), .35, .60), (max(x, x+s*.02), w-.35, .76), 'dark', 'metal', .006)
        m.tube((x+s*.01, .42, .68), (x+s*.01, w-.42, .68), .018, 'chrome', 'metal', 8)


def ChartTable(m, l, w, h, v):
    t = .035
    a, b, y1 = .06, l-.06, w-.05
    for lo, hi in (((a, .07, .07), (a+.03, y1, h-.06)), ((b-.03, .07, .07), (b, y1, h-.06)), ((a, y1-.02, .07), (b, y1, h-.06)), ((a, .07, .07), (b, y1, .09)), ((a, .07, h-.09), (b, y1, h-.06))):
        m.box(lo, hi, 'brown', 'wood', .005)
    m.box((a+.03, .12, 0), (b-.03, y1-.04, .07), 'dark', 'wood', .003)
    for i in range(6):
        z = .098+i*.126
        m.drawer(f'Drawer{i+1}', a+.034, b-.034, z, z+.118, .80, 'wood', .045, out=.11 if i == 4 else 0, pull=0, mat='wood', inside='pale')
    for i in range(6):
        z = .098+i*.126+.06
        y = .045-(.11 if i == 4 else 0)
        for x in (.5, l-.5):
            m.pull((x, y, z), .09, 'brass', deep=.018)
    m.box((0, 0, h-t), (l, w, h), 'wood', 'wood', .008)
    m.box((0, w-.03, h), (l, w, h+.025), 'brown', 'wood', .004)
    # the approach chart, held down; dividers, a rule, a lamp on its arm
    m.print('port', (.80, .50, h+.0015), X, Y, 1.36, .78)
    for x, y in ((.16, .16), (1.42, .18), (.18, .84)):
        m.tube((x, y, h), (x, y, h+.03), .032, 'brass', 'metal', 14, lip=.004)
    m.bar((.52, .28, h+.007), (.98, .46, h+.007), .04, .006, 'chrome', 'metal')
    m.bar((1.08, .30, h+.008), (1.16, .46, h+.008), .008, .006, 'brass', 'metal')
    m.bar((1.12, .29, h+.008), (1.16, .46, h+.008), .008, .006, 'brass', 'metal')
    for k in range(4):
        m.tube((1.56+.045*(k % 2), .10, h+.03+.05*(k//2)), (1.56+.045*(k % 2), .80, h+.03+.05*(k//2)), .026, ('paper', 'cream')[k % 2], 'soft', 10)
    m.tube((1.62, .97, h), (1.62, .97, h+.03), .05, 'iron', 'paint', 12, lip=.004)
    m.pipe([(1.62, .97, h+.02), (1.58, .98, h+.34), (1.30, .74, h+.46)], .009, 'brass', 'metal', 6)
    m.tube((1.33, .765, h+.48), (1.25, .70, h+.40), .03, 'green', 'paint', 12, r1=.085)
    m.tube((1.263, .71, h+.413), (1.256, .705, h+.406), .07, 'white', 'lamp', 12)


def Counter(m, l, w, h, v):
    m.box((.04, .10, 0), (l-.04, w-.08, .10), 'dark', 'paint', .004)
    m.box((.02, .055, .10), (l-.02, w-.06, h-.05), 'deep', 'paint', .006)
    n = 5
    for i in range(n):
        x = .04+i*(l-.08)/n
        m.box((x+.02, .035, .16), (x+(l-.08)/n-.02, .056, h-.14), 'teal' if v == 1 else 'coral', 'paint', .008)
    m.box((.03, .04, h-.115), (l-.03, .056, h-.075), 'orange', 'paint', .003)
    m.tube((.10, -.0+.012, .22), (l-.10, .012, .22), .018, 'chrome', 'metal', 10)
    for x in (.3, l/2, l-.3):
        m.tube((x, .012, .22), (x, .06, .22), .012, 'chrome', 'metal', 8)
    m.box((0, 0, h-.05), (l, w, h), 'wood' if v == 1 else 'steel', 'wood' if v == 1 else 'metal', .010)
    # behind it: shelves
    m.box((.05, w-.062, .14), (l-.05, w-.058, h-.10), 'dark', 'soft', 0)
    if v == 1:              # the gate's counter: passes, a sliding tray, the key box, a bell
        monitor(m, 2.45, .46, h, .44, 's_gate')
        keyboard(m, 2.26, .24, h, .36)
        stack(m, .34, .36, h, 60, 'passes', turn=.05)
        paper(m, 'passes', .66, .26, h+.001, turn=.5)
        paper(m, 'passes', .86, .44, h+.002, turn=-.3)
        paper(m, 'release', 1.22, .32, h+.001, turn=.1)
        m.box((1.46, .10, h), (1.86, .46, h+.012), 'steel', 'metal', .004)
        m.box((1.50, .14, h+.010), (1.82, .42, h+.014), 'dark', 'soft', 0)
        m.tube((1.98, .24, h), (1.98, .24, h+.012), .045, 'iron', 'paint', 14)
        m.ball((1.98, .24, h+.018), .038, 'brass', 'metal', 12, .8)
        m.box((.04, .56, h), (.30, .74, h+.22), 'coral', 'paint', .01)
        m.print('l_berths', (.17, .56, h+.14), X, Z, .16)
        m.tube((1.30, .14, h+.004), (1.42, .20, h+.004), .004, 'navy', 'soft', 6)
        m.pipe([(1.42, .20, h+.006), (1.50, .30, h+.004), (1.62, .54, h+.004)], .0025, 'steel', 'metal', 4)
    else:                   # the canteen's: till, urn, cups, a glass case with nothing in it
        m.box((2.28, .22, h), (2.66, .60, h+.12), 'iron', 'paint', .012)
        m.bar((2.47, .30, h+.13), (2.47, .46, h+.26), .34, .03, 'cream', 'paint', up=(0, -.6, .8))
        for i in range(4):
            for j in range(3):
                m.box((2.34+i*.065, .235+j*.0, h+.02+j*.032), (2.385+i*.065, .222, h+.044+j*.032), 'white', 'soft', 0)
        m.tube((.34, .46, h), (.34, .46, h+.06), .14, 'dark', 'paint', 18)
        m.tube((.34, .46, h+.06), (.34, .46, h+.46), .135, 'chrome', 'metal', 18, lip=.02)
        m.ball((.34, .46, h+.46), .12, 'chrome', 'metal', 14, .4)
        m.tube((.34, .33, h+.12), (.34, .27, h+.12), .012, 'chrome', 'metal', 8)
        m.tube((.34, .28, h+.10), (.34, .28, h+.17), .010, 'dark', 'soft', 8)
        for i in range(5):
            for j in range(2):
                if (i, j) != (3, 0):
                    m.tube((.62+i*.095, .34+j*.10, h), (.62+i*.095, .34+j*.10, h+.09), .036, ('cream', 'teal', 'cream', 'coral')[(i+j) % 4], 'paint', 12, lip=.004)
        for lo, hi in (((1.22, .18, h), (2.10, .66, h+.02)), ((1.22, .18, h+.30), (2.10, .66, h+.32))):
            m.box(lo, hi, 'chrome', 'metal', .005)
        for x in (1.23, 2.08):
            for y in (.19, .64):
                m.box((x, y, h+.02), (x+.012, y+.012, h+.30), 'chrome', 'metal', .002)
        for lo, hi in (((1.24, .184, h+.02), (2.09, .188, h+.30)), ((1.224, .2, h+.02), (1.228, .64, h+.30)), ((2.092, .2, h+.02), (2.096, .64, h+.30))):
            m.box(lo, hi, 'white', 'glass', 0)
        for i in range(3):
            m.tube((1.40+i*.26, .42, h+.021), (1.40+i*.26, .42, h+.032), .10, 'cream', 'paint', 16)
        m.box((1.50, .36, h+.032), (1.80, .48, h+.09), 'pale', 'soft', .03)



# ------------------------------------------------------------------------------------------------ the workshops
def wheel(m, c, r, w, along=X, tint='rubber', hub='steel', n=16):
    c, a = Vector(c), Vector(along).normalized()
    m.tube(c-a*w/2, c+a*w/2, r, tint, 'soft', n, lip=min(.02, r*.16))
    for s in (-1, 1):
        m.tube(c+a*s*(w/2-.004), c+a*s*(w/2+.006), r*.56, hub, 'metal', 12)
        m.tube(c+a*s*(w/2), c+a*s*(w/2+.018), r*.18, 'iron', 'metal', 8)


def bolts(m, c, r, n, out, size=.014):
    c, o = Vector(c), Vector(out).normalized()
    q = o.to_track_quat('Z', 'Y')
    for i in range(n):
        p = c+q @ Vector((cos(2*pi*i/n)*r, sin(2*pi*i/n)*r, 0))
        m.tube(p, p+o*size, size*.9, 'steel', 'metal', 6)


def spanner(m, x, y, z, h, t='chrome'):
    m.box((x-.010, y-.006, z), (x+.010, y, z+h), t, 'metal', .002)
    m.tube((x, y-.007, z+h), (x, y, z+h), .024, t, 'metal', 8)
    m.tube((x, y-.007, z), (x, y, z), .019, t, 'metal', 8)


def Workbench(m, l, w, h, v):
    top = .97
    for i in range(3):
        m.box((0, i*w/3+.002, .90), (l, (i+1)*w/3-.002, top), ('pale', 'wood', 'pale')[i], 'wood', .006)
    m.box((0, -.0+.0, .895), (l, .02, top-.012), 'iron', 'paint', .003)
    m.legs(l, w, .90, .08, 'blue')
    m.box((.10, w-.10, .72), (l-.10, w-.05, .84), 'blue', 'paint', .005)
    m.box((.08, .08, .20), (l-.62, w-.08, .23), 'grey', 'paint', .004)
    a, b = l-.60, l-.12
    for lo, hi in (((a, .06, .34), (a+.016, w-.1, .90)), ((b-.016, .06, .34), (b, w-.1, .90)), ((a, w-.116, .34), (b, w-.1, .90)), ((a, .06, .34), (b, w-.1, .355))):
        m.box(lo, hi, 'blue', 'paint', .003)
    for i, (z0, z1) in enumerate(((.36, .56), (.57, .72), (.73, .88))):
        m.drawer(f'Drawer{i+1}', a+.018, b-.018, z0, z1, .55, 'blue', .045, out=.12 if i == 2 else 0, label='l_blank')
    if True:
        for k in range(5):
            m.box((a+.06+k*.07, .0-.04, .80), (a+.085+k*.07, .16, .815), 'chrome', 'metal', .003)
    crate(m, (.16, .16, .23), (.62, .62, .47), 'grey')
    m.tube((.95, .38, .23), (.95, .38, .52), .13, 'red', 'paint', 14, lip=.01)
    m.tube((1.30, .40, .23), (1.30, .40, .44), .09, 'canvas', 'paint', 12, lip=.008)
    # the board behind it, each tool on its outline
    m.box((0, w-.045, top), (l, w-.012, 1.93), 'teal', 'paint', .006)
    for x in (.02, l-.06):
        m.box((x, w-.02, .4), (x+.04, w, 1.93), 'iron', 'paint', .003)
    y = w-.047
    for i in range(7):
        spanner(m, .14+i*.075, y, 1.60-.012*i, .22-.018*i)
    m.box((.80, y-.028, 1.42), (.835, y, 1.70), 'wood', 'wood', .008)
    m.box((.755, y-.036, 1.70), (.88, y, 1.755), 'iron', 'metal', .006)
    m.cut([(0, 0), (.42, .03), (.42, .06), (0, .13)], (1.02, y-.006, 1.60), X, Z, .004, 'chrome', 'metal')
    m.box((.94, y-.024, 1.58), (1.04, y, 1.73), 'wood', 'wood', .012)
    for i, c in enumerate(('red', 'yellow', 'teal', 'red')):
        m.tube((1.60+i*.07, y-.016, 1.68), (1.60+i*.07, y-.016, 1.78), .014, c, 'soft', 8)
        m.tube((1.60+i*.07, y-.016, 1.52), (1.60+i*.07, y-.016, 1.68), .004, 'chrome', 'metal', 6)
    m.pipe([(2.02, y-.02, 1.78), (2.0, y-.02, 1.52), (2.14, y-.02, 1.44), (2.26, y-.02, 1.54), (2.22, y-.02, 1.78)], .016, 'orange', 'soft', 6)
    for i in range(6):
        m.box((.14+i*.17, y-.10, 1.12), (.29+i*.17, y, 1.20), ('yellow', 'red', 'blue')[i % 3], 'soft', .008)
    m.sheet('memo', (1.42, y, 1.28), X, Z, .11, .05)
    m.sheet('rota', (2.10, y, 1.20), X, Z, .17, -.03)
    # the vice with a shaft in it, a tool box, a can, a lamp
    m.tube((.44, .20, top), (.44, .20, top+.05), .09, 'blue', 'paint', 14, lip=.006)
    m.box((.37, .10, top+.05), (.51, .34, top+.13), 'blue', 'paint', .012)
    for a_, b_ in ((.045, .10), (.16, .23)):
        m.box((.34, a_, top+.10), (.54, b_, top+.23), 'blue', 'paint', .01)
    m.box((.35, .10, top+.17), (.53, .108, top+.225), 'chrome', 'metal', 0)
    m.tube((.44, -.0-.02, top+.13), (.44, .06, top+.13), .013, 'chrome', 'metal', 8)
    m.tube((.36, -.012, top+.13), (.52, -.012, top+.13), .007, 'chrome', 'metal', 6)
    m.tube((.24, .13, top+.19), (.72, .13, top+.19), .03, 'brass', 'metal', 12, lip=.003)
    m.box((1.14, .22, top), (1.60, .46, top+.17), 'red', 'paint', .012)
    m.box((1.14, .22, top+.10), (1.60, .218, top+.106), 'dark', 'soft', 0)
    m.pipe([(1.22, .34, top+.17), (1.22, .34, top+.23), (1.52, .34, top+.23), (1.52, .34, top+.17)], .010, 'iron', 'metal', 6)
    m.tube((1.80, .30, top), (1.80, .30, top+.17), .05, 'yellow', 'soft', 12, lip=.004)
    m.tube((1.80, .30, top+.17), (1.80, .30, top+.26), .02, 'red', 'soft', 8, r1=.005)
    m.box((1.94, .12, top), (2.20, .30, top+.006), 'canvas', 'soft', 0)
    mug(m, 2.26, .46, top, 'teal')


def Lathe(m, l, w, h, v):
    g = 'olive'
    m.box((.02, .14, 0), (.76, w-.06, .80), g, 'paint', .02)
    m.box((l-.66, .14, 0), (l-.02, w-.06, .80), g, 'paint', .02)
    for x in (.10, l-.58):
        m.box((x, .134, .16), (x+.50, .142, .66), g, 'paint', .003)
        for k in range(5):
            m.box((x+.08, .130, .24+k*.05), (x+.42, .136, .262+k*.05), 'dark', 'soft', 0)
    m.box((.76, .20, .34), (l-.66, w-.10, .40), 'grey', 'metal', .004)
    for i in range(26):          # swarf in the tray
        r = np.random.default_rng(i)
        x, y = .82+1.2*r.random(), .28+.45*r.random()
        m.tube((x, y, .405+.01*(i % 3)), (x+.05*cos(i), y+.05*sin(i), .425), .006, 'chrome', 'metal', 4)
    for y in (.30, w-.34):
        m.box((.72, y, .80), (l, y+.10, .92), 'steel', 'metal', .006)
    m.box((.72, .40, .78), (l, w-.34, .86), 'iron', 'metal', .004)
    # headstock, gears' cover, chuck, the work turning between centres
    m.box((.0, .18, .80), (.74, w-.12, h), g, 'paint', .035)
    m.box((-.0, .22, .86), (.05, w-.18, h-.06), 'deep', 'paint', .01)
    m.box((.16, .172, 1.26), (.62, .182, 1.40), 'cream', 'paint', .003)
    for i, c in enumerate(('red', 'dark', 'dark', 'dark')):
        m.tube((.22+i*.115, .176, 1.33), (.22+i*.115, .135, 1.33), .032 if i else .026, c, 'soft', 12, lip=.005)
    for i in range(3):
        m.tube((.24+i*.16, .18, 1.06), (.24+i*.16, .12, 1.06), .016, 'iron', 'metal', 8)
        m.bar((.24+i*.16, .115, 1.06), (.24+i*.16+.06, .115, 1.14), .016, .012, 'chrome', 'metal')
        m.ball((.24+i*.16+.063, .115, 1.145), .017, 'dark', 'soft', 8)
    z, y = 1.17, .50
    m.tube((.74, y, z), (.80, y, z), .10, 'steel', 'metal', 16)
    m.tube((.80, y, z), (.94, y, z), .19, 'chrome', 'metal', 20, lip=.014)
    for k in range(3):
        a = k*2*pi/3+.3
        m.bar((.95, y+cos(a)*.11, z+sin(a)*.11), (1.0, y+cos(a)*.11, z+sin(a)*.11), .05, .09, 'iron', 'metal', up=(0, cos(a), sin(a)))
    m.tube((.95, y, z), (1.50, y, z), .062, 'chrome', 'metal', 14, lip=.004)
    m.tube((1.50, y, z), (2.02, y, z), .045, 'steel', 'metal', 14, lip=.004)
    # the carriage with its wheels, the tool post
    m.box((1.30, .18, .92), (1.72, w-.24, 1.0), 'steel', 'metal', .008)
    m.box((1.30, .16, .62), (1.72, .24, .94), g, 'paint', .012)
    m.tube((1.40, .16, .82), (1.40, .10, .82), .075, 'chrome', 'metal', 16, lip=.008)
    m.tube((1.44, .10, .86), (1.44, .05, .86), .012, 'dark', 'soft', 8)
    m.tube((1.62, .16, .74), (1.62, .12, .74), .04, 'chrome', 'metal', 12, lip=.006)
    m.box((1.44, .30, 1.0), (1.60, .42, 1.10), 'iron', 'metal', .008)
    m.box((1.47, .30, 1.10), (1.57, .40, 1.19), 'chrome', 'metal', .006)
    m.bar((1.52, .33, 1.165), (1.52, .455, 1.165), .02, .02, 'dark', 'metal')
    # tailstock, lead screw, lamp, splash back
    m.box((2.12, .32, .92), (2.52, w-.30, 1.02), g, 'paint', .012)
    m.box((2.16, .38, 1.02), (2.50, .62, 1.27), g, 'paint', .03)
    m.tube((2.02, y, z), (2.18, y, z), .035, 'chrome', 'metal', 10, r1=.035)
    m.tube((2.50, y, z), (2.56, y, z), .09, 'chrome', 'metal', 16, lip=.008)
    m.tube((.74, .24, .70), (l-.04, .24, .70), .016, 'chrome', 'metal', 8)
    m.tube((.74, .24, .62), (l-.04, .24, .62), .012, 'steel', 'metal', 8)
    m.box((.80, w-.06, .74), (l-.10, w-.03, 1.42), g, 'paint', .006)
    m.pipe([(.60, .60, h), (.70, .56, h+.02), (1.05, .42, h-.02)], .010, 'steel', 'metal', 6)
    m.tube((1.03, .42, h), (1.10, .40, h-.08), .03, 'deep', 'paint', 10, r1=.055)
    m.print('halden', (.37, .172, 1.19), X, Z, .24)


def Drill(m, l, w, h, v):
    m.box((.06, .04, 0), (l-.06, w-.02, .10), 'iron', 'metal', .012)
    for x in (.12, l-.12):
        for y in (.10, w-.10):
            m.tube((x, y, .10), (x, y, .13), .018, 'steel', 'metal', 6)
    c = .4
    m.tube((c, .60, .10), (c, .60, h-.14), .062, 'chrome', 'metal', 16)
    m.tube((c, .60, .10), (c, .60, .22), .10, 'blue', 'paint', 16, lip=.01)
    m.box((.24, .52, .78), (.56, .70, .92), 'blue', 'paint', .02)
    m.box((.12, .06, .84), (l-.12, .56, .90), 'steel', 'metal', .008)
    for x in (.24, .4, .56):
        m.box((x-.012, .08, .899), (x+.012, .54, .901), 'dark', 'soft', 0)
    m.box((.27, .20, .90), (.53, .38, .98), 'iron', 'metal', .008)
    m.box((.30, .23, .98), (.50, .35, 1.02), 'chrome', 'metal', .004)
    # the head: motor behind, belt cover on top, quill, three armed wheel
    m.box((.22, .16, 1.36), (.58, .68, 1.78), 'blue', 'paint', .045)
    m.box((.20, .10, 1.78), (.60, w-.04, h), 'cream', 'paint', .04)
    m.tube((c, .70, 1.32), (c, .70, 1.76), .095, 'iron', 'paint', 14, lip=.01)
    m.tube((c, .28, 1.24), (c, .28, 1.38), .045, 'chrome', 'metal', 12)
    m.tube((c, .28, 1.14), (c, .28, 1.24), .034, 'iron', 'metal', 12, r1=.045)
    m.tube((c, .28, 1.03), (c, .28, 1.14), .009, 'chrome', 'metal', 6)
    m.tube((.58, .32, 1.52), (.66, .32, 1.52), .035, 'chrome', 'metal', 10)
    for k in range(3):
        a = k*2*pi/3+.5
        e = Vector((.655, .32+.19*cos(a), 1.52+.19*sin(a)))
        m.tube((.65, .32, 1.52), e, .008, 'chrome', 'metal', 6)
        m.ball(e, .021, 'dark', 'soft', 8)
    m.box((.27, .152, 1.60), (.53, .162, 1.74), 'cream', 'paint', .003)
    m.tube((.34, .156, 1.68), (.34, .135, 1.68), .022, 'green', 'soft', 10, lip=.004)
    m.tube((.44, .156, 1.68), (.44, .128, 1.68), .03, 'red', 'soft', 12, lip=.005)
    m.print('volt', (.40, .16, 1.46), X, Z, .09)
    for a, b in (((.28, .12, 1.0), (.28, .12, 1.30)), ((.52, .12, 1.0), (.52, .12, 1.30))):
        m.tube(a, b, .005, 'steel', 'metal', 6)
    m.box((.27, .116, 1.02), (.53, .12, 1.30), 'white', 'glass', 0)


def ToolTrolley(m, l, w, h, v):
    t = 'red' if v != 2 else 'blue'
    top = .88
    for lo, hi in (((.03, .03, .15), (.05, w-.01, top)), ((l-.05, .03, .15), (l-.03, w-.01, top)), ((.03, w-.03, .15), (l-.03, w-.01, top)), ((.03, .03, .14), (l-.03, w-.01, .16))):
        m.box(lo, hi, t, 'paint', .003)
    m.box((.02, .01, top-.02), (l-.02, w, top+.01), 'dark', 'soft', .006)
    for a, b in (((.02, .01), (l-.02, .03)), ((.02, w-.02), (l-.02, w)), ((.02, .03), (.04, w-.02)), ((l-.04, .03), (l-.02, w-.02))):
        m.box((*a, top+.01), (*b, top+.04), t, 'paint', .003)
    zs = [.17, .33, .47, .58, .68, .77, .86]
    for i in range(6):
        m.drawer(f'Drawer{i+1}', .055, l-.055, zs[i], zs[i+1]-.008, .40, t, .012, pull=0, out=.10 if i == 3 and v != 2 else 0)
    for i in range(6):
        y = .012-(.10 if i == 3 and v != 2 else 0)
        m.box((.10, y-.012, zs[i+1]-.026), (l-.10, y, zs[i+1]-.014), 'chrome', 'metal', .003)
    for x in (.12, l-.12):
        for y in (.10, w-.10):
            m.box((x-.035, y-.03, .115), (x+.035, y+.03, .14), 'steel', 'metal', .003)
            m.box((x-.02, y-.028, .05), (x+.02, y-.022, .12), 'steel', 'metal', 0)
            m.box((x-.02, y+.022, .05), (x+.02, y+.028, .12), 'steel', 'metal', 0)
            m.tube((x, y-.02, .058), (x, y+.02, .058), .058, 'rubber', 'soft', 12, lip=.008)
    m.pipe([(l-.03, .08, .72), (l+.02, .08, .74), (l+.02, w-.08, .74), (l-.03, w-.08, .72)], .011, 'chrome', 'metal', 6)
    for i in range(5):
        m.bar((.10+i*.05, .10, top+.022), (.12+i*.05, .30-.02*i, top+.022), .016, .008, 'chrome', 'metal')
    m.box((.46, .10, top+.01), (.76, .34, h), 'yellow', 'paint', .012)
    m.box((.50, .096, top+.05), (.72, .10, h-.02), 'dark', 'soft', 0)
    m.tube((.40, .36, top+.01), (.40, .36, top+.08), .035, 'canvas', 'soft', 10)


def Welder(m, l, w, h, v):
    m.box((.02, .10, .12), (l-.02, w-.02, .16), 'iron', 'paint', .006)
    for x in (.14, .76):
        for y in (.04, w-.06):
            wheel(m, (x, y+.01, .11), .11, .05, Y)
    m.box((.05, .10, .20), (.60, w-.05, .80), 'orange', 'paint', .025)
    m.box((.08, .094, .46), (.57, .104, .77), 'dark', 'paint', .004)
    for x, n in ((.20, 'd_a'), (.43, 'd_b')):
        m.tube((x, .096, .655), (x, .082, .655), .068, 'iron', 'paint', 16)
        m.print(n, (x, .082, .655), X, Z, .12)
    for i, c in enumerate(('dark', 'red', 'dark')):
        m.tube((.18+i*.14, .096, .52), (.18+i*.14, .06, .52), .024, c, 'soft', 10, lip=.004)
    for k in range(5):
        m.box((.12, .096, .25+k*.035), (.53, .101, .268+k*.035), 'dark', 'soft', 0)
    m.print('volt', (.325, .102, .425), X, Z, .07)
    m.pipe([(.12, .32, .80), (.12, .32, .90), (.53, .32, .90), (.53, .32, .80)], .012, 'iron', 'metal', 6)
    m.tube((.75, .36, .16), (.75, .36, .88), .115, 'teal', 'paint', 16, lip=.02)
    m.tube((.75, .36, .88), (.75, .36, .97), .11, 'teal', 'paint', 16, r1=.04)
    m.tube((.75, .36, .96), (.75, .36, 1.06), .022, 'brass', 'metal', 8)
    m.tube((.75, .36, 1.06), (.75, .36, h), .045, 'red', 'soft', 10, lip=.004)
    m.tube((.75, .30, 1.0), (.75, .26, 1.0), .035, 'brass', 'metal', 12)
    m.box((.62, .235, .55), (.88, .25, .59), 'iron', 'metal', .002)
    m.pipe([(.75, .26, 1.0), (.66, .20, .92), (.62, .08, .74)], .009, 'red', 'soft', 6)
    # the cable coiled on its hook, the torch hung over the handle
    for r in (.10, .12, .14):
        pts = [(.33+cos(a)*r, .07-.02*(r-.1)*10, .34+sin(a)*r) for a in [2*pi*k/12 for k in range(13)]]
        for a, b in zip(pts, pts[1:]):
            m.bar(a, b, .014, .014, 'dark', 'soft', r=.004, ends=False)
    m.pipe([(.20, .30, .905), (.18, .14, .90), (.18, .05, .80)], .012, 'dark', 'soft', 6)
    m.box((.36, .24, .915), (.56, .46, 1.06), 'dark', 'soft', .04)
    m.box((.41, .234, .97), (.51, .242, 1.03), 'green', 'glass', 0)


def SparesRack(m, l, w, h, v):
    for x in (0, l-.08):
        for y in (0, w-.08):
            m.box((x, y, .01), (x+.08, y+.08, h), 'blue', 'paint', .006)
            m.box((x-.0, y-.0, 0), (x+.08, y+.08, .015), 'steel', 'metal', .002)
        for z in (.35, .95, 1.55):
            m.bar((x+.04, .06, z), (x+.04, w-.06, z+.45), .03, .03, 'blue', 'paint')
    for z in (.14, .82, 1.46, 2.04):
        for y in (.0, w-.055):
            m.box((.08, y, z), (l-.08, y+.055, z+.10), 'orange', 'paint', .006)
            for x in (.075, l-.095):
                m.box((x, y-.004, z-.03), (x+.02, y+.06, z+.13), 'orange', 'paint', .003)
        for k in range(7):
            a = .10+k*(l-.2)/7
            m.box((a, .055, z+.075), (a+(l-.2)/7-.015, w-.055, z+.098), 'pale' if k % 3 else 'wood', 'wood', .003)
    # tyres and drums below, boxes of bolts, trunking, a motor
    for x, r in ((.42, .25), (.98, .27), (1.56, .23)):
        wheel(m, (x, .40, .24+r), r, .50, Y, n=20)
    m.tube((2.06, .40, .238), (2.06, .40, .70), .19, 'red', 'paint', 16, lip=.012)
    r = np.random.default_rng(v)
    x = .11
    i = 0
    while x < l-.45:
        s = .30+.10*r.random()
        if i % 3 == 1:
            crate(m, (x, .10, .918), (x+s, w-.10, 1.20), ['blue', 'yellow', 'grey'][i % 3 if v == 1 else 2], label='l_seals')
        else:
            carton(m, (x, .10, .918), (x+s, w-.12, 1.14+.18*r.random()), [None, 'halden', 'l_held'][i % 3])
        x += s+.03
        i += 1
    for k in range(5):
        a = .12+k*.44
        c = 'yellow' if k != 3 else 'red'
        m.cut([(0, 0), (.56, 0), (.56, .27), (.13, .27), (0, .13)], (a+.19, .10, 1.558), Y, Z, .38, c, 'soft')
        m.box((a+.02, .094, 1.60), (a+.36, .10, 1.66), 'cream', 'soft', 0)
        for q in range(5):
            m.tube((a+.06+q*.065, .20+.03*(q % 2), 1.72), (a+.06+q*.065, .27, 1.78), .022, 'steel', 'metal', 6)


def Engine(m, l, w, h, v):
    """A crane's diesel on its stand, half taken down."""
    for x in (.18, l-.30):
        m.box((x, .04, 0), (x+.12, w-.04, .08), 'yellow', 'paint', .008)
        for y in (.16, w-.28):
            m.bar((x+.06, y+.06, .08), (x+.06, w/2+(y-w/2)*.55+.03, .46), .09, .07, 'yellow', 'paint')
    m.box((.16, .36, .42), (l-.22, w-.36, .62), 'iron', 'metal', .04)
    m.box((.12, .28, .60), (l-.18, w-.28, 1.04), 'teal', 'paint', .03)
    for y, s in ((.28, -1), (w-.28, 1)):
        for i in range(4):
            x = .30+i*.42
            m.box((x, min(y, y+s*.02), .70), (x+.32, max(y, y+s*.02), .94), 'teal', 'paint', .012)
            m.screws([(x+.03, y+s*.02, .73), (x+.29, y+s*.02, .73), (x+.03, y+s*.02, .91), (x+.29, y+s*.02, .91)], (0, s, 0), .011)
    m.box((.18, .34, 1.04), (l-.24, w-.34, 1.24), 'steel', 'metal', .015)
    for i in range(4):
        x = .24+i*.44
        if i != 2:
            m.box((x, .40, 1.24), (x+.38, w-.40, 1.40), 'teal', 'paint', .03)
            m.tube((x+.19, w/2, 1.40), (x+.19, w/2, 1.43), .035, 'dark', 'soft', 10)
        else:                      # this one is open: the valves, the rockers
            for k in range(4):
                m.tube((x+.06+k*.085, w/2-.10, 1.24), (x+.06+k*.085, w/2-.10, 1.36), .022, 'chrome', 'metal', 10)
                m.bar((x+.06+k*.085, w/2-.13, 1.37), (x+.06+k*.085, w/2+.10, 1.33), .03, .025, 'iron', 'metal')
        # exhaust ports into the manifold, fuel lines
        m.pipe([(x+.19, .34, 1.14), (x+.19, .22, 1.14), (x+.19, .20, 1.06)], .05, 'copper', 'metal', 10)
        m.pipe([(x+.10, w-.36, 1.20), (x+.10, w-.22, 1.20), (x+.10, w-.20, 1.0)], .012, 'brass', 'metal', 6)
    m.tube((.24, .20, 1.04), (l-.34, .20, 1.04), .075, 'copper', 'metal', 14, lip=.01)
    m.tube((.24, w-.20, .98), (l-.40, w-.20, .98), .035, 'brass', 'metal', 10)
    # flywheel, fan end, belts, turbo, filters
    m.tube((.12, w/2, .78), (.04, w/2, .78), .36, 'iron', 'metal', 24, lip=.012)
    m.tube((.05, w/2, .78), (.0, w/2, .78), .20, 'chrome', 'metal', 20)
    bolts(m, (.04, w/2, .78), .28, 10, (-1, 0, 0), .016)
    for y, z, r in ((w/2, .62, .13), (w/2-.24, .92, .09), (w/2+.22, .98, .08)):
        m.tube((l-.18, y, z), (l-.08, y, z), r, 'iron', 'metal', 16, lip=.012)
    for a, b in (((w/2-.0, .49), (w/2-.29, .84)), ((w/2-.24, 1.01), (w/2+.22, 1.06)), ((w/2+.29, .94), (w/2+.12, .56))):
        m.bar((l-.13, *a), (l-.13, *b), .05, .012, 'rubber', 'soft', ends=False)
    m.tube((l-.42, .20, 1.10), (l-.42, .20, 1.36), .055, 'copper', 'metal', 10)
    m.tube((l-.52, .22, 1.44), (l-.30, .22, 1.44), .13, 'chrome', 'metal', 18, lip=.03)
    m.tube((l-.30, .22, 1.44), (l-.22, .22, 1.44), .075, 'iron', 'metal', 14)
    for x in (.42, .64):
        m.tube((x, w-.18, .52), (x, w-.18, .78), .065, 'yellow', 'paint', 14, lip=.012)
    for x in (.4, l-.6):
        m.pipe([(x-.04, w/2, 1.40), (x-.04, w/2, 1.52), (x+.04, w/2, 1.52), (x+.04, w/2, 1.40)], .012, 'steel', 'metal', 6)
    m.tube((1.14, .12, .02), (1.14, .12, .16), .13, 'iron', 'paint', 14, r1=.15)
    m.print('seized', (.70, .2585, .82), X, Z, .13)
    m.tube((l-1.1, w/2, 1.40), (l-1.1, w/2, h), .02, 'steel', 'metal', 8)


def Press(m, l, w, h, v):
    for x in (0, l-.22):
        m.box((x, .22, .06), (x+.22, .30, h), 'blue', 'paint', .008)
        m.box((x, w-.30, .06), (x+.22, w-.22, h), 'blue', 'paint', .008)
        m.box((x+.08, .30, .06), (x+.14, w-.30, h), 'blue', 'paint', .004)
        m.box((x-.0, .02, 0), (x+.22, w-.02, .07), 'blue', 'paint', .01)
        for k in range(7):
            m.tube((x+.11, .222, .50+k*.15), (x+.11, .216, .50+k*.15), .026, 'dark', 'soft', 10)
    m.box((.10, .16, h-.40), (l-.10, w-.16, h), 'blue', 'paint', .02)
    m.box((.14, .154, h-.32), (.66, .164, h-.10), 'yellow', 'paint', .003)
    m.print('halden', (.40, .154, h-.21), X, Z, .40)
    m.box((.14, .20, .72), (l-.14, .32, .90), 'iron', 'metal', .01)
    m.box((.14, w-.32, .72), (l-.14, w-.20, .90), 'iron', 'metal', .01)
    for x in (.11, l-.11):
        m.tube((x, .12, .80), (x, w-.12, .80), .03, 'chrome', 'metal', 10, lip=.004)
    for x in (.46, .90):
        m.box((x, .16, .90), (x+.24, w-.16, 1.0), 'steel', 'metal', .008)
    m.tube((.80, .5, 1.52), (.80, .5, h-.40), .14, 'iron', 'paint', 18, lip=.01)
    m.tube((.80, .5, 1.24), (.80, .5, 1.52), .085, 'chrome', 'metal', 18)
    m.tube((.80, .5, 1.20), (.80, .5, 1.26), .11, 'iron', 'metal', 16, lip=.008)
    m.tube((.80, .5, 1.0), (.80, .5, 1.17), .13, 'steel', 'metal', 18, lip=.008)
    m.tube((.80, .5, 1.17), (.80, .5, 1.19), .075, 'brass', 'metal', 16)
    m.box((l-.20, .05, 1.02), (l-.03, .22, 1.46), 'cream', 'paint', .014)
    m.tube((l-.115, .052, 1.36), (l-.115, .034, 1.36), .058, 'iron', 'paint', 16)
    m.print('d_a', (l-.115, .034, 1.36), X, Z, .10)
    for z, c in ((1.23, 'green'), (1.12, 'red')):
        m.tube((l-.115, .052, z), (l-.115, .03, z), .027, c, 'soft', 12, lip=.005)
    m.pipe([(l-.12, .16, 1.46), (l-.12, .20, 1.72), (.98, .42, 1.88)], .014, 'dark', 'soft', 8)
    for x in (.24, l-.40):
        m.print('hazard', (x+.08, .16, .11), X, Z, .26, .05)
    m.tube((.40, .5, 0), (.40, .5, .34), .14, 'red', 'paint', 14, lip=.012)


def HookBlock(m, l, w, h, v):
    for x in (0, l-.16):
        m.box((x, 0, 0), (x+.16, w, .13), 'wood', 'wood', .008)
    for x in (.05, l-.13):
        for y in (.20, w-.28):
            m.bar((x+.04, y+.04, .13), (x+.04+(.05 if x < .5 else -.05), w/2+(y+.04-w/2)*.6, .92), .07, .07, 'steel', 'metal')
    for y0, y1 in ((.08, .20), (w-.20, w-.08)):
        m.cut([(.10, .90), (l-.10, .90), (l-.10, 1.30), (l-.34, h-.02), (.34, h-.02), (.10, 1.30)], (0, (y0+y1)/2, 0), X, Z, .10, 'yellow', 'paint')
        f = y0+.01 if y0 < .5 else y1-.01
        s = -1 if y0 < .5 else 1
        m.print('hazard', (l/2, f, 1.0), (1 if s < 0 else -1, 0, 0), Z, l-.24, .13, off=.002)
        m.tube((l/2, f, 1.40), (l/2, f+s*.05, 1.40), .13, 'iron', 'metal', 18, lip=.01)
        bolts(m, (l/2, f+s*.05, 1.40), .09, 6, (0, s, 0))
    m.box((.10, .20, .88), (l-.10, w-.20, .98), 'yellow', 'paint', .02)
    for y in (.30, .43, .57, .70):
        m.tube((l/2, y-.05, 1.40), (l/2, y+.05, 1.40), .37, 'iron', 'metal', 24, lip=.02)
        m.tube((l/2, y-.02, 1.40), (l/2, y+.02, 1.40), .378, 'dark', 'soft', 24)
    m.tube((l/2, w/2, .70), (l/2, w/2, .90), .13, 'steel', 'metal', 16, lip=.012)
    pts = [(.70, .66), (.70, .56), (.52, .46), (.46, .32), (.52, .18), (.68, .12), (.84, .17), (.92, .30), (.93, .40)]
    rs = [.085, .088, .088, .092, .10, .10, .086, .06, .035]
    for (a, b), (r0, r1) in zip(zip(pts, pts[1:]), zip(rs, rs[1:])):
        m.tube((a[0], w/2, a[1]), (b[0], w/2, b[1]), r0, 'iron', 'metal', 12, r1=r1)
        m.ball((b[0], w/2, b[1]), r1, 'iron', 'metal', 12)
    m.bar((.70, w/2-.10, .60), (.90, w/2-.10, .38), .03, .012, 'red', 'paint')
    m.print('halden', (l/2, .088, 1.20), X, Z, .34)


def CraneBogie(m, l, w, h, v):
    """A crane's travelling bogie off its rail: four flanged wheels, the drive, the pin it carries the leg on."""
    m.cut([(.10, .46), (l-.10, .46), (l-.10, .74), (2.15, .98), (1.05, .98), (.10, .74)], (0, .20, 0), X, Z, .06, 'yellow', 'paint')
    m.cut([(.10, .46), (l-.10, .46), (l-.10, .74), (2.15, .98), (1.05, .98), (.10, .74)], (0, w-.20, 0), X, Z, .06, 'yellow', 'paint')
    m.box((.14, .23, .74), (l-.14, w-.23, .80), 'yellow', 'paint', .006)
    m.box((1.06, .23, .90), (2.14, w-.23, .97), 'yellow', 'paint', .006)
    for y0, y1 in ((.10, .22), (w-.22, w-.10)):
        m.cut([(1.22, .95), (1.98, .95), (1.84, h), (1.36, h)], (0, (y0+y1)/2, 0), X, Z, .08, 'yellow', 'paint')
    m.tube((1.6, .04, h-.17), (1.6, w-.04, h-.17), .095, 'chrome', 'metal', 18, lip=.012)
    for x in (.45, 1.15, 2.05, 2.75):
        m.tube((x, .40, .34), (x, w-.40, .34), .30, 'steel', 'metal', 24)
        for y in (.36, w-.36):
            m.tube((x, y-.025, .34), (x, y+.025, .34), .34, 'iron', 'metal', 24, lip=.01)
        for y, s in ((.17, -1), (w-.17, 1)):
            m.box((x-.13, min(y, y+s*.05), .22), (x+.13, max(y, y+s*.05), .50), 'yellow', 'paint', .012)
            m.tube((x, y+s*.05, .34), (x, y+s*.08, .34), .075, 'iron', 'metal', 14, lip=.008)
            bolts(m, (x, y+s*.05, .34), .10, 4, (0, s, 0), .014)
    m.tube((.36, .11, .72), (.86, .11, .72), .10, 'blue', 'paint', 16, lip=.012)
    for k in range(6):
        m.tube((.42+k*.06, .11, .72), (.445+k*.06, .11, .72), .112, 'blue', 'paint', 16)
    m.box((.86, .0+.02, .58), (1.04, .22, .86), 'iron', 'paint', .02)
    for x in (.06, l-.06):
        s = -1 if x < 1 else 1
        m.box((x-.05, .24, .50), (x+.05, w-.24, .92), 'iron', 'paint', .01)
        m.tube((x, w/2, .70), (x+s*.06, w/2, .70), .11, 'rubber', 'soft', 16, lip=.015)
        m.print('hazard', (x+s*.05, w/2, .86), (0, s, 0), Z, .60, .09)
    for x in (.4, l-1.0):        # timbers under it
        m.box((x, .05, 0), (x+.6, w-.05, .035), 'wood', 'wood', .006)


def SpareSpreader(m, l, w, h, v):
    """A container spreader laid up on timbers: the frame, its telescoping ends, the twistlocks."""
    for x in (1.0, l-1.3):
        m.box((x, .1, 0), (x+.30, w-.1, .16), 'wood', 'wood', .01)
    c = w/2
    for y in (c-.55, c+.30):
        m.box((.9, y, .42), (l-.9, y+.25, .84), 'yellow', 'paint', .02)
        for x in (1.5, 2.6, 3.4, 4.5):
            m.box((x, y-.006, .50), (x+.35, y+.256, .76), 'yellow', 'paint', .01)
    for x in (1.2, 2.5, l-2.7, l-1.4):
        m.box((x, c-.32, .46), (x+.2, c+.32, .80), 'yellow', 'paint', .012)
    for y in (c-.36, c+.18):
        m.box((.2, y, .50), (l-.2, y+.18, .76), 'steel', 'metal', .012)
    for x in (.0, l-.34):
        m.box((x, 0, .34), (x+.34, w, .78), 'yellow', 'paint', .025)
        for y in (.0, w-.34):
            m.box((x+.02, y+.02, .18), (x+.32, y+.32, .36), 'iron', 'metal', .02)
            m.tube((x+.17, y+.17, .06), (x+.17, y+.17, .20), .045, 'chrome', 'metal', 10)
            m.box((x+.09, y+.13, .01), (x+.25, y+.21, .07), 'chrome', 'metal', .02)
            s = -1 if y < 1 else 1
            f = y if y < 1 else y+.34
            m.bar((x+.17, f+s*.0, .60), (x+.17, f-s*.04, .16), .22, .03, 'orange', 'paint', up=Y)
        f = x if x < 1 else x+.34
        m.print('hazard', (f, c, .58), (0, -1 if x < 1 else 1, 0), Z, 1.6, .20)
    # the headblock, sheaves, the power box and hoses
    m.box((l/2-1.1, c-.62, .84), (l/2+1.1, c+.62, .98), 'iron', 'paint', .02)
    for x in (l/2-.8, l/2+.8):
        for y in (c-.4, c+.4):
            m.tube((x, y-.06, h-.18), (x, y+.06, h-.18), .17, 'iron', 'metal', 18, lip=.014)
            m.box((x-.10, y-.09, .96), (x+.10, y-.065, h-.10), 'yellow', 'paint', .006)
            m.box((x-.10, y+.065, .96), (x+.10, y+.09, h-.10), 'yellow', 'paint', .006)
    m.box((l/2-.42, c-.30, .98), (l/2+.42, c+.30, h), 'blue', 'paint', .02)
    m.print('halden', (l/2, c-.62, .91), X, Z, .24)
    for k in range(3):
        m.pipe([(l/2+.42, c-.1+k*.08, 1.02), (l/2+.9, c-.1+k*.08, .90), (l-1.0, c-.1+k*.08, .86), (l-.3, c-.1+k*.08, .82)], .018, 'dark', 'soft', 6)


# ------------------------------------------------------------------------------------------------ the canteen and the changing rooms
def MessTable(m, l, w, h, v):
    t = 'coral' if v != 2 else 'teal'
    c = w/2
    m.box((0, .46, h-.036), (l, w-.46, h), 'cream', 'paint', .012)
    m.box((.004, .455, h-.03), (l-.004, w-.455, h-.008), 'steel', 'metal', .004)
    for x in (.36, l-.36):
        m.box((x-.05, .10, 0), (x+.05, w-.10, .045), 'iron', 'paint', .010)
        m.box((x-.04, c-.05, .04), (x+.04, c+.05, h-.04), 'iron', 'paint', .008)
        m.box((x-.05, .52, h-.075), (x+.05, w-.52, h-.036), 'iron', 'paint', .006)
        for s in (-1, 1):
            m.bar((x, c+s*.05, .12), (x, c+s*(c-.17), .40), .05, .04, 'iron', 'paint')
    for y in (0, w-.32):
        m.box((.05, y, .425), (l-.05, y+.32, .465), t, 'soft', .015)
        for x in (.36, l-.36):
            m.box((x-.05, y+.04, .39), (x+.05, y+.28, .427), 'iron', 'paint', .004)
    # a meal that was left: trays, plates, cups, a paper
    for x, y, q, k in ((.40, .64, 1, 0), (1.06, 1.05, -1, 1), (1.62, .66, 1, 2)):
        m.box((x-.20, y-.14, h), (x+.20, y+.14, h+.012), ('teal', 'brown', 'orange')[k], 'soft', .006)
        m.tube((x-.05, y, h+.012), (x-.05, y, h+.026), .09, 'white', 'paint', 18, r1=.115, lip=.002)
        if k != 1:
            m.ball((x-.05, y, h+.028), .05, ('brown', 'red', 'canvas')[k], 'soft', 8, .35)
        m.tube((x+.12, y+.06*q, h+.012), (x+.12, y+.06*q, h+.09), .032, 'cream', 'paint', 12, lip=.003)
        m.box((x+.075, y-.10, h+.012), (x+.09, y+.02, h+.016), 'chrome', 'metal', 0)
    for i, t2 in enumerate(('red', 'brown', 'white')):
        m.tube((1.02+i*.06, c-.12, h), (1.02+i*.06, c-.12, h+.10-.02*(i == 2)), .021, t2, 'soft', 10, lip=.004)
    paper(m, 'rota', .74, c+.06, h+.001, turn=.3)


def Range(m, l, w, h, v):
    m.box((.03, .10, 0), (l-.03, w-.02, .11), 'dark', 'paint', .004)
    m.box((0, .05, .10), (l, w, h-.03), 'steel', 'metal', .01)
    m.box((-.0, .02, h-.04), (l, w, h), 'chrome', 'metal', .008)
    for i, x in enumerate((.05, l/2+.02)):
        b = x+l/2-.07
        with m.part(f'Door{i+1}', ((x+b)/2, .05, .16)):
            m.box((x, .022, .16), (b, .052, .70), 'chrome', 'metal', .01)
            m.box((x+.11, .016, .27), (b-.11, .024, .54), 'dark', 'paint', .004)
            m.tube((x+.08, -.018, .63), (b-.08, -.018, .63), .012, 'chrome', 'metal', 8)
            for q in (x+.11, b-.11):
                m.tube((q, .022, .63), (q, -.018, .63), .008, 'chrome', 'metal', 6)
    for i in range(8):
        x = .14+i*(l-.28)/7
        m.tube((x, .03, .82), (x, -.0, .82), .026, 'dark', 'soft', 12, lip=.005)
        m.box((x-.003, -.002, .826), (x+.003, .0, .845), 'white', 'soft', 0)
    for i in range(6):
        x, y = .32+(i % 3)*.58, .24+(i//3)*.32
        m.tube((x, y, h), (x, y, h+.012), .11, 'iron', 'metal', 16)
        m.tube((x, y, h+.01), (x, y, h+.022), .05, 'dark', 'metal', 12)
        for a in range(4):
            d = Vector((cos(a*pi/2+pi/4), sin(a*pi/2+pi/4), 0))
            m.bar(Vector((x, y, h+.033))+d*.04, Vector((x, y, h+.033))+d*.15, .012, .012, 'dark', 'metal')
    m.tube((.32, .56, h+.04), (.32, .56, h+.27), .15, 'chrome', 'metal', 20, lip=.008)
    m.tube((.32, .56, h+.27), (.32, .56, h+.285), .155, 'steel', 'metal', 20, lip=.005)
    m.tube((.32, .56, h+.285), (.32, .56, h+.315), .02, 'dark', 'soft', 8)
    for s in (-1, 1):
        m.pipe([(.32+s*.145, .52, h+.20), (.32+s*.18, .52, h+.20), (.32+s*.18, .60, h+.20), (.32+s*.145, .60, h+.20)], .008, 'chrome', 'metal', 6)
    m.tube((1.48, .24, h+.04), (1.48, .24, h+.085), .13, 'dark', 'metal', 18, r1=.16, lip=.004)
    m.bar((1.48, .10, h+.075), (1.40, -.10, h+.095), .03, .016, 'dark', 'soft')
    # the splash back with a shelf, ladles, and the hood over it
    m.box((0, w-.03, h), (l, w-.005, 1.97), 'chrome', 'metal', .003)
    m.box((.1, w-.22, 1.50), (l-.1, w-.03, 1.52), 'chrome', 'metal', .004)
    for x, c, r in ((.3, 'red', .05), (.44, 'cream', .045), (.6, 'canvas', .05), (1.3, 'brown', .055)):
        m.tube((x, w-.12, 1.52), (x, w-.12, 1.52+r*2.6), r, c, 'soft', 12, lip=.005)
    m.tube((.75, w-.06, 1.40), (1.55, w-.06, 1.40), .008, 'chrome', 'metal', 6)
    for i in range(5):
        x = .82+i*.15
        m.box((x-.006, w-.075, 1.16), (x+.006, w-.068, 1.40), 'chrome', 'metal', 0)
        m.ball((x, w-.085, 1.14), .035, 'chrome', 'metal', 8, .8)
    y0 = .10
    for a, b, zz in ((0, l, 1.97),):
        m.box((a, y0, zz), (b, w, zz+.16), 'chrome', 'metal', .008)
    m.cut([(y0+.01, 2.13), (w, 2.13), (w, 2.55), (.42, 2.55)], (l/2, 0, 0), Y, Z, l-.02, 'steel', 'metal')
    for i in range(4):
        m.box((.08+i*.42, y0+.06, 1.955), (.44+i*.42, w-.06, 1.972), 'iron', 'metal', .004)
    m.box((l/2-.2, .15, 1.962), (l/2+.2, .19, 1.968), 'white', 'lamp', 0)


def Sink(m, l, w, h, v):
    m.box((.05, .09, 0), (l-.05, w-.02, .10), 'dark', 'paint', .004)
    m.box((.02, .05, .10), (l-.02, w, h-.05), 'cream', 'paint', .006)
    n = 3
    for i in range(n):
        x0, x1 = .03+i*(l-.06)/n+.006, .03+(i+1)*(l-.06)/n-.006
        with m.part(f'Door{i+1}', (x0, .05, h/2)):
            m.box((x0, .03, .12), (x1, .05, h-.10), 'teal', 'paint', .006)
            m.pull((x1-.05, .03, .60), .11, along=Z)
    def bowl(a, b):
        z, d = h, .17
        m.box((a, .13, z-d-.01), (b, .53, z-d), 'chrome', 'metal', .002)
        for lo, hi in (((a, .13, z-d), (a+.012, .53, z)), ((b-.012, .13, z-d), (b, .53, z)), ((a, .13, z-d), (b, .142, z)), ((a, .518, z-d), (b, .53, z))):
            m.box(lo, hi, 'chrome', 'metal', .003)
        m.tube(((a+b)/2, .33, z-d), ((a+b)/2, .33, z-d+.004), .035, 'dark', 'metal', 12)
        c = (a+b)/2
        m.tube((c, .61, z), (c, .61, z+.05), .026, 'chrome', 'metal', 10)
        m.pipe([(c, .61, z+.04), (c, .61, z+.27), (c, .56, z+.32), (c, .42, z+.32), (c, .39, z+.25)], .013, 'chrome', 'metal', 8)
        for s, t in ((-1, 'red'), (1, 'blue')):
            m.tube((c+s*.09, .61, z), (c+s*.09, .61, z+.05), .018, 'chrome', 'metal', 8)
            m.tube((c+s*.09, .61, z+.05), (c+s*.09, .61, z+.065), .026, t, 'soft', 10)
    bowls = ((.14, .66), (.78, 1.30))
    xs = [0]+[q for b in bowls for q in b]+[l]
    for a, b in zip(xs[::2], xs[1::2]):
        m.box((a, 0, h-.05), (b, w, h), 'steel', 'metal', .004)
    for a, b in bowls:
        m.box((a, 0, h-.05), (b, .13, h), 'steel', 'metal', .004)
        m.box((a, .53, h-.05), (b, w, h), 'steel', 'metal', .004)
        bowl(a, b)
    m.box((0, w-.02, h), (l, w, h+.12), 'steel', 'metal', .004)
    for i in range(5):
        m.box((1.36+i*.04, .16, h), (1.375+i*.04, .50, h+.012), 'chrome', 'metal', 0)
    for i in range(3):
        m.tube((1.40+i*.05, .33, h+.10), (1.415+i*.05, .33, h+.10), .09, 'white', 'paint', 16)
    m.tube((.72, .62, h), (.72, .62, h+.17), .032, 'green', 'soft', 10, lip=.006)
    m.box((.06, .05, h), (.13, .16, h+.03), 'yellow', 'soft', .006)


def Showers(m, l, w, h, v):
    m.box((0, w-.05, 0), (l, w, h), 'cream', 'stone', .004)
    n = 12
    for i in range(1, 24):         # tiles
        m.box((i*l/24-.002, w-.0512, .1), (i*l/24+.002, w-.05, h), 'stone', 'soft', 0)
    for k in range(1, 17):
        m.box((0, w-.0512, k*h/17-.002), (l, w-.05, k*h/17+.002), 'stone', 'soft', 0)
    m.box((0, w-.054, 1.18), (l, w-.05, 1.30), 'teal', 'stone', 0)
    m.box((0, 0, 0), (l, w-.05, .06), 'stone', 'stone', .01)
    m.box((0, -.0+.0, .06), (l, .05, .11), 'stone', 'stone', .008)
    for i in range(4):
        x = i*(l-.04)/3
        m.box((x, .02, .22), (x+.032, w-.05, h-.10), 'teal', 'paint', .006)
        m.tube((x+.016, .04, .06), (x+.016, .04, h-.10), .018, 'chrome', 'metal', 8)
    m.tube((0, .04, h-.05), (l, .04, h-.05), .018, 'chrome', 'metal', 8)
    for i in range(3):
        x = .5+i*(l-.04)/3
        m.tube((x, w-.08, 1.02), (x, w-.08, 1.98), .012, 'chrome', 'metal', 8)
        m.pipe([(x, w-.08, 1.98), (x, w-.16, 2.02), (x, w-.34, 1.99)], .012, 'chrome', 'metal', 8)
        m.tube((x, w-.34, 2.0), (x, w-.36, 1.945), .025, 'chrome', 'metal', 14, r1=.075)
        m.tube((x, w-.05, 1.05), (x, w-.10, 1.05), .055, 'chrome', 'metal', 14, lip=.008)
        m.bar((x, w-.115, 1.05), (x+.07, w-.115, 1.02), .018, .014, 'chrome', 'metal')
        m.box((x+.20, w-.14, 1.12), (x+.36, w-.05, 1.13), 'chrome', 'metal', .002)
        m.tube((x+.25, w-.095, 1.13), (x+.25, w-.095, 1.29), .025, ('orange', 'green', 'blue')[i], 'soft', 10, lip=.005)
        m.tube((x, .5, .06), (x, .5, .064), .05, 'iron', 'metal', 14)
    for k in range(9):             # one curtain still drawn half across
        x = 1.05+k*.055
        m.tube((x, .04+.015*(k % 2), .22), (x, .04+.015*(k % 2), h-.07), .03, 'cream' if k % 3 else 'white', 'soft', 6)
    m.box((2.30, .005, 1.35), (2.62, .022, h-.09), 'orange', 'soft', .006)


def Washer(m, l, w, h, v):
    for i, x in enumerate((.005, .705)):
        b = x+.69
        m.box((x+.03, .08, 0), (b-.03, w-.03, .05), 'dark', 'paint', .003)
        m.box((x, .05, .04), (b, w, h-.015), 'white', 'paint', .022)
        m.box((x-.0, .04, h-.03), (b, w, h), 'grey', 'soft', .008)
        c = (x+b)/2
        m.box((x+.02, .036, h-.17), (b-.02, .052, h-.04), 'iron', 'paint', .006)
        m.box((x+.05, .030, h-.15), (x+.24, .037, h-.06), 'white', 'paint', .005)
        m.tube((b-.14, .037, h-.105), (b-.14, .010, h-.105), .036, 'chrome', 'metal', 16, lip=.006)
        for k in range(3):
            m.box((c-.02+k*.045, .031, h-.12), (c+.005+k*.045, .037, h-.095), 'white', 'glow' if (i, k) == (1, 1) else 'soft', 0)
        m.tube((c, .052, .46), (c, .022, .46), .235, 'chrome', 'metal', 26, lip=.012)
        with m.part(f'Door{i+1}', (c-.23, .03, .46)):
            m.tube((c, .024, .46), (c, .004, .46), .205, 'iron', 'paint', 24, r1=.165)
            m.ball((c, .012, .46), .16, 'sky' if i else 'deep', 'paint', 14, 1.) if False else m.tube((c, .006, .46), (c, .0, .46), .150, 'deep' if i else 'sky', 'paint', 22)
            m.box((c+.19, -.006, .42), (c+.225, .024, .50), 'chrome', 'metal', .005)
    # what never got folded
    m.box((.10, .14, h), (.58, .56, h+.22), 'grey', 'soft', .012)
    for k in range(5):
        m.box((.13+.01*k, .17, h+.10+.03*k), (.55-.02*k, .53-.01*k, h+.15+.03*k), ('orange', 'cream', 'teal', 'orange', 'sky')[k], 'soft', .02)
    m.box((.90, .24, h), (1.12, .36, h+.26), 'coral', 'soft', .008)
    m.print('l_held', (1.01, .24, h+.14), X, Z, .14)
    m.tube((1.24, .3, h), (1.24, .3, h+.18), .045, 'blue', 'soft', 12, lip=.008)


def CoatRack(m, l, w, h, v):
    m.box((0, w-.04, 1.52), (l, w, 1.66), 'wood', 'wood', .008)
    m.box((0, .10, h-.05), (l, w, h-.02), 'wood', 'wood', .006)
    for x in (.12, l-.16):
        m.cut([(0, 0), (-.26, .0), (0, -.20)], (x+.02, w-.0, h-.05), Y, Z, .02, 'iron', 'paint')
    for i in range(6):
        x = .16+i*(l-.32)/5
        m.pipe([(x, w-.04, 1.56), (x, w-.12, 1.55), (x, w-.13, 1.60)], .008, 'chrome', 'metal', 6)
    def coat(x, t, band, long):
        z = 1.56
        m.cut([(-.10, 0), (.10, 0), (.21, -.10), (.19, -long), (-.19, -long), (-.21, -.10)], (x, w-.14, z), X, Z, .10, t, 'soft')
        for s in (-1, 1):
            m.bar((x+s*.20, w-.14, z-.10), (x+s*.23, w-.15, z-.58), .10, .10, t, 'soft', up=Y, r=.02)
            m.bar((x+s*.224, w-.15, z-.48), (x+s*.228, w-.15, z-.53), .106, .106, band, 'soft', up=Y, r=.02)
        for q in (.34, .48):
            m.box((x-.198, w-.194, z-q-.045), (x+.198, w-.086, z-q), band, 'soft', .003)
        m.box((x-.006, w-.1945, z-long+.02), (x+.006, w-.19, z-.02), 'dark', 'soft', 0)
        m.box((x-.08, w-.20, z-.05), (x+.08, w-.09, z+.02), t, 'soft', .02)
    coat(.28, 'orange', 'yellow', .82)
    coat(.80, 'yellow', 'white', .78)
    coat(1.50, 'navy', 'grey', .90)
    for x, t in ((.35, 'yellow'), (.72, 'white'), (1.42, 'orange')):
        m.ball((x, .25, h-.02), .115, t, 'paint', 14, .85)
        m.tube((x, .25, h-.022), (x, .25, h-.010), .14, t, 'paint', 16, lip=.004)
    for x, t in ((.22, 'rubber'), (.74, 'olive'), (1.40, 'rubber')):
        for k in (0, .13):
            m.box((x+k, .06, 0), (x+k+.095, .30, .07), t, 'soft', .02)
            m.tube((x+k+.047, .245, .05), (x+k+.047, .245, .30), .052, t, 'soft', 12, r1=.058, lip=.004)


# ------------------------------------------------------------------------------------------------ power
def Switchgear(m, l, w, h, v):
    m.box((.02, .10, 0), (l-.02, w-.02, .11), 'dark', 'paint', .006)
    for i in range(4):
        x0, x1 = i*.8+.006, i*.8+.794
        c = (x0+x1)/2
        m.box((x0, .055, .10), (x1, w, h), 'grey', 'paint', .008)
        with m.part(f'Door{i+1}', (x0+.02, .05, h/2)):
            m.box((x0+.02, .025, .15), (x1-.02, .056, 1.46), 'cream', 'paint', .008)
            for k in range(5):
                m.box((x0+.16, .019, .24+k*.045), (x1-.16, .027, .262+k*.045), 'dark', 'soft', 0)
            m.box((x1-.13, .010, .82), (x1-.09, .026, 1.02), 'iron', 'metal', .005)
            m.bar((x1-.11, .002, .90), (x1-.11, .002, 1.04), .022, .014, 'dark', 'soft', up=Y)
            m.print('volt', (c, .025, 1.22), X, Z, .15)
            m.box((x0+.08, .020, .94), (x0+.34, .026, 1.04), 'dark', 'paint', .002)
            m.print('l_blank', (x0+.21, .020, .99), X, Z, .22, .07)
        m.box((x0+.02, .028, 1.49), (x1-.02, .056, h-.03), 'teal', 'paint', .006)
        for k, n in ((0, 'd_a'), (1, 'd_b')):
            q = x0+.16+k*.20
            m.tube((q, .030, 1.80), (q, .012, 1.80), .078, 'iron', 'paint', 18)
            m.print(n, (q, .012, 1.80), X, Z, .135)
        for k, t in enumerate(('red', 'yellow', 'green')):
            q = (x0+.14+k*.10, 1.60)
            lit = (i == 2 and k == 0) or (i == 0 and k == 2)
            m.tube((q[0], .03, q[1]), (q[0], .012, q[1]), .025, 'iron', 'metal', 12)
            m.tube((q[0], .014, q[1]), (q[0], .002, q[1]), .019, t, 'alert' if lit and k == 0 else 'glow' if lit else 'soft', 12, lip=.003)
        m.tube((x1-.20, .03, 1.72), (x1-.20, .010, 1.72), .055, 'dark', 'paint', 16)
        a = .7 if i != 2 else -.7
        m.bar((x1-.20-.045*cos(a), .004, 1.72-.045*sin(a)), (x1-.20+.045*cos(a), .004, 1.72+.045*sin(a)), .022, .02, 'red' if i == 2 else 'chrome', 'metal', up=Y)
        for q in (x0+.10, x1-.10):
            m.pipe([(q-.03, .4, h), (q-.03, .4, h+.03), (q+.03, .4, h+.03), (q+.03, .4, h)], .008, 'steel', 'metal', 6)


def Transformer(m, l, w, h, v):
    m.box((0, 0, 0), (l, w, .18), 'stone', 'stone', .02)
    for x in (.62, l-.94):
        m.box((x, .5, .18), (x+.16, w-.5, .30), 'iron', 'paint', .01)
    c = w/2
    m.box((.72, .66, .28), (l-.66, w-.66, 1.84), 'olive', 'paint', .03)
    m.box((.66, .60, 1.84), (l-.60, w-.60, 1.92), 'olive', 'paint', .012)
    for i in range(12):
        x = .76+i*(l-1.5)/12
        for y in (.62, w-.62):
            m.screws([(x, y+(.02 if y < c else -.02), 1.92)], Z, .018)
    # radiators: headers top and bottom, the fins between
    for y0, y1 in ((.16, .56), (w-.56, w-.16)):
        for i in range(11):
            x = .84+i*.165
            m.box((x, y0, .50), (x+.035, y1, 1.66), 'olive', 'paint', .012)
        for z in (.52, 1.62):
            m.tube((.80, (y0+y1)/2, z), (.80+11*.165, (y0+y1)/2, z), .045, 'olive', 'paint', 10, lip=.008)
            e = y1 if y0 < c else y0
            for x in (1.0, 2.3):
                m.tube((x, (y0+y1)/2, z), (x, e+(.12 if y0 < c else -.12), z), .04, 'olive', 'paint', 10)
    for i in range(3):
        x = 1.05+i*.62
        m.tube((x, c, 1.92), (x, c, 2.02), .13, 'iron', 'metal', 16, lip=.012)
        for k in range(6):
            m.tube((x, c, 2.02+k*.085), (x, c, 2.07+k*.085), .145-.008*k, 'brown', 'paint', 16, r1=.095-.006*k)
        m.tube((x, c, 2.0), (x, c, 2.56), .06, 'brown', 'paint', 12)
        m.tube((x, c, 2.54), (x, c, 2.72), .028, 'copper', 'metal', 10)
        m.box((x-.05, c-.05, 2.66), (x+.05, c+.05, 2.71), 'copper', 'metal', .006)
        m.pipe([(x, c, 2.70), (x, c+.3, h-.04), (x, w-.08, h-.02)], .022, 'dark', 'soft', 8)
        m.tube((x, c-.42, 1.92), (x, c-.42, 2.18), .05, 'brown', 'paint', 12, r1=.035)
    # the oil tank over one end with its glass, the breather, the control kiosk
    m.tube((.12, c, 2.24), (.86, c, 2.24), .25, 'olive', 'paint', 22, lip=.03)
    m.pipe([(.70, c, 2.0), (.80, c, 1.96), (.90, c, 1.90)], .04, 'olive', 'paint', 10)
    for x in (.24, .72):
        m.box((x, c-.20, 1.5 if x < .5 else 1.86), (x+.05, c+.20, 2.06), 'olive', 'paint', .008)
    m.tube((.12, c, 2.24), (.105, c, 2.24), .08, 'white', 'paint', 16)
    m.print('d_b', (.105, c, 2.24), (0, -1, 0), Z, .13)
    m.box((.08, c-.42, .18), (.56, c+.42, 1.56), 'cream', 'paint', .02)
    with m.part('Door1', (.08, c-.36, .85)):
        m.box((.055, c-.36, .28), (.08, c+.36, 1.46), 'cream', 'paint', .008)
        m.print('volt', (.055, c, 1.16), (0, -1, 0), Z, .24)
        m.box((.04, c+.26, .82), (.056, c+.30, .96), 'iron', 'metal', .004)
    m.print('hazard', (l-.655, c, .42), Y, Z, 1.0, .14)
    m.print('seized', (l-.655, c+.2, 1.24), Y, Z, .20)
    m.tube((l-.5, c, .30), (l-.5, c, 1.5), .05, 'iron', 'metal', 10)
    m.pipe([(l-.5, c, 1.5), (l-.40, c, 1.62), (l-.30, c, .2)], .03, 'dark', 'soft', 8)


# ------------------------------------------------------------------------------------------------ the ship
def MainEngine(m, l, w, h, v):
    """The Sanderling's seven cylinder diesel, ten metres of it, with the gallery along its front."""
    c = w/2
    m.box((.0, .66, 0), (l-.1, w-.16, .22), 'iron', 'paint', .03)
    m.box((.2, .74, .22), (l-1.1, w-.60, .62), 'deep', 'paint', .04)
    m.box((.34, .84, .60), (l-1.24, w-.80, 1.92), 'teal', 'paint', .04)
    m.box((.42, .96, 1.92), (l-1.32, w-.92, 2.42), 'cream', 'paint', .05)
    m.box((.30, .80, 1.86), (l-1.20, w-.76, 1.96), 'iron', 'metal', .015)
    for i in range(7):
        x = .98+i*1.12
        for y, s in ((.84, -1), (w-.80, 1)):
            if s < 0:
                m.box((x-.38, y-.045, .82), (x+.38, y+.01, 1.56), 'cream', 'paint', .06)
                m.box((x-.26, y-.058, .94), (x+.26, y-.04, 1.44), 'teal', 'paint', .02)
                for u in (-.33, .33):
                    for z in (.90, 1.19, 1.48):
                        m.tube((x+u, y-.045, z), (x+u, y-.075, z), .026, 'chrome', 'metal', 8)
                m.pipe([(x-.08, y-.058, 1.34), (x-.08, y-.10, 1.34), (x+.08, y-.10, 1.34), (x+.08, y-.058, 1.34)], .011, 'chrome', 'metal', 6)
            m.box((x+.50, y-.02 if s < 0 else y-.01, .64), (x+.62, y+.01 if s < 0 else y+.02, 1.86), 'teal', 'paint', .012)
        # head, exhaust valve, its ring of nuts, the fuel pump and pipes to it
        m.tube((x, c, 2.42), (x, c, 2.86), .44, 'cream', 'paint', 22, lip=.03)
        m.tube((x, c, 2.86), (x, c, 2.94), .36, 'steel', 'metal', 22, lip=.02)
        bolts(m, (x, c, 2.94), .29, 8, Z, .05)
        m.tube((x, c, 2.94), (x, c, h-.14), .17, 'copper', 'metal', 16, lip=.02)
        m.tube((x, c, h-.14), (x, c, h), .10, 'chrome', 'metal', 12, lip=.015)
        m.box((x-.17, .93, 2.02), (x+.17, 1.16, 2.36), 'iron', 'paint', .03)
        m.tube((x, 1.04, 2.36), (x, 1.04, 2.56), .06, 'chrome', 'metal', 10)
        m.pipe([(x, 1.04, 2.54), (x, 1.10, 2.88), (x+.05, c-.22, 3.02)], .020, 'copper', 'metal', 8)
        m.pipe([(x+.26, c-.40, 2.60), (x+.26, 1.00, 2.50), (x+.26, .94, 2.10)], .026, 'brass', 'metal', 8)
        m.pipe([(x, c+.16, 3.10), (x, c+.60, 3.06), (x, w-.62, 2.92)], .11, 'copper', 'metal', 12)
        m.tube((x-.24, .93, 2.20), (x-.24, .90, 2.20), .055, 'iron', 'paint', 14)
        m.print(('d_a', 'd_b')[i % 2], (x-.24, .90, 2.20), X, Z, .095)
        m.print(('l_seals', 'l_blank')[i % 2], (x, .782, 1.72), X, Z, .20)
    # the fuel and water rails along its front; the exhaust trunk lagged behind, two blowers on it
    for z, r, t in ((2.66, .045, 'yellow'), (2.78, .03, 'red')):
        m.tube((.5, .96, z), (l-1.5, .96, z), r, t, 'paint', 10)
    m.tube((.4, w-.56, 2.86), (l-1.0, w-.56, 2.86), .36, 'steel', 'soft', 22, lip=.05)
    for k in range(9):
        x = .7+k*.96
        m.tube((x, w-.56, 2.86), (x+.05, w-.56, 2.86), .37, 'chrome', 'metal', 22)
    for x in (2.7, 6.3):
        m.tube((x-.42, w-.52, 2.14), (x+.42, w-.52, 2.14), .40, 'iron', 'paint', 22, lip=.09)
        m.tube((x+.42, w-.52, 2.14), (x+.64, w-.52, 2.14), .26, 'chrome', 'metal', 20, r1=.32)
        m.tube((x, w-.54, 2.44), (x, w-.55, 2.60), .17, 'copper', 'metal', 14)
        m.box((x-.3, w-.86, 1.54), (x+.3, w-.22, 1.80), 'iron', 'paint', .02)
    # flywheel with its teeth, coupling, shaft and bearing
    m.tube((l-1.22, c, 1.12), (l-.98, c, 1.12), .86, 'iron', 'metal', 34, lip=.03)
    for k in range(34):
        a = 2*pi*(k+.5)/34
        m.bar((l-1.17, c+cos(a)*.87, 1.12+sin(a)*.87), (l-1.03, c+cos(a)*.87, 1.12+sin(a)*.87), .07, .05, 'steel', 'metal', up=(0, cos(a), sin(a)), r=.008)
    m.tube((l-.98, c, 1.12), (l-.80, c, 1.12), .42, 'chrome', 'metal', 24, lip=.02)
    bolts(m, (l-.80, c, 1.12), .34, 10, X, .05)
    m.tube((l-.80, c, 1.12), (l, c, 1.12), .24, 'chrome', 'metal', 20)
    m.box((l-.52, c-.44, .2), (l-.24, c+.44, 1.22), 'teal', 'paint', .05)
    m.print('hazard', (l-.8, .655, .11), X, Z, 1.2, .16)
    m.print('sander', (5.0, .84, 1.76), X, Z, .28)
    # the gallery: grating, rail, its legs and a ladder
    z = .90
    m.box((.30, .0, z-.05), (l-1.1, .66, z), 'iron', 'metal', .004)
    for k in range(int((l-1.4)/.12)):
        m.box((.34+k*.12, .02, z), (.36+k*.12, .64, z+.006), 'steel', 'metal', 0)
    for k in range(6):
        x = .38+k*1.68
        m.box((x-.03, .03, 0), (x+.03, .09, z), 'iron', 'paint', .006)
        m.tube((x, .04, z), (x, .04, z+1.0), .021, 'yellow', 'paint', 8)
    for q in (z+.52, z+1.0):
        m.tube((.38, .04, q), (.38+5*1.68, .04, q), .021, 'yellow', 'paint', 8)
    m.box((.30, .015, z), (l-1.1, .025, z+.10), 'yellow', 'paint', 0)


def Boiler(m, l, w, h, v):
    c = 1.1
    for k in range(4):
        a = pi/4+k*pi/2
        m.box((c+cos(a)*.78-.08, c+sin(a)*.78-.08, 0), (c+cos(a)*.78+.08, c+sin(a)*.78+.08, .30), 'iron', 'paint', .01)
    m.tube((c, c, .22), (c, c, .34), .96, 'iron', 'metal', 30, lip=.02)
    m.tube((c, c, .34), (c, c, 2.52), .98, 'cream', 'soft', 32, lip=.03)
    for z in (.42, 1.02, 1.72, 2.40):
        m.tube((c, c, z), (c, c, z+.06), 1.0, 'brass', 'metal', 32)
    for q in range(3):
        m.tube((c, c, 2.52+q*.13), (c, c, 2.65+q*.13), (.96, .84, .62)[q], 'cream', 'soft', 32, r1=(.84, .62, .34)[q])
    m.tube((c, c, 2.90), (c, c, h), .28, 'iron', 'metal', 20, lip=.02)
    m.tube((c, c, 3.0), (c, c, 3.06), .33, 'iron', 'metal', 20)
    # the fire door and its burner, the gauges, the glass, the wheel valves
    m.tube((c, .20, .92), (c, .10, .92), .37, 'iron', 'metal', 24, lip=.02)
    bolts(m, (c, .10, .92), .32, 12, (0, -1, 0), .02)
    with m.part('Door1', (c-.27, .10, .92)):
        m.tube((c, .10, .92), (c, .055, .92), .26, 'coral', 'paint', 22, lip=.018)
        m.tube((c, .06, .92), (c, .015, .92), .10, 'iron', 'paint', 16, lip=.01)
        m.tube((c, .02, .92), (c, .008, .92), .045, 'red', 'alert', 12)
        m.box((c+.20, .035, .86), (c+.30, .06, .98), 'chrome', 'metal', .008)
    for x, n in ((.74, 'd_a'), (1.46, 'd_b')):
        m.tube((x, .24, 1.94), (x, .07, 1.94), .10, 'brass', 'metal', 18)
        m.tube((x, .08, 1.94), (x, .06, 1.94), .15, 'iron', 'paint', 22, lip=.005)
        m.print(n, (x, .06, 1.94), X, Z, .26)
    m.box((c-.09, .05, 1.36), (c+.09, .16, 1.42), 'brass', 'metal', .008)
    m.box((c-.09, .05, 1.74), (c+.09, .16, 1.80), 'brass', 'metal', .008)
    m.tube((c, .09, 1.42), (c, .09, 1.74), .024, 'sky', 'glass', 10)
    m.tube((c, .09, 1.42), (c, .09, 1.55), .014, 'blue', 'soft', 8)
    for x, z in ((.30, 1.30), (1.92, 1.30)):
        y = .34
        m.tube((x, y+.12, z), (x, y-.06, z), .045, 'brass', 'metal', 10)
        m.tube((x, y-.06, z), (x, y-.085, z), .11, 'red', 'paint', 18, lip=.008)
    m.pipe([(1.98, 1.1, 2.0), (2.14, 1.1, 2.0), (2.14, 1.1, 2.86), (1.38, 1.1, 2.98)], .05, 'copper', 'metal', 10)
    m.pipe([(.14, 1.4, .5), (.05, 1.4, .5), (.05, 1.4, 2.3), (.24, 1.4, 2.4)], .04, 'copper', 'metal', 10)
    m.tube((.05, 1.4, 1.3), (.05, 1.4, 1.42), .06, 'brass', 'metal', 12)
    m.sheet('rota', (c-.55, .278, 1.45), (.86, -.51, 0), Z, .16)
    m.tube((1.78, .62, 2.55), (1.78, .62, 2.78), .06, 'brass', 'metal', 12)


def Pump(m, l, w, h, v):
    m.box((0, .06, 0), (l, w-.06, .10), 'iron', 'paint', .012)
    m.box((.10, .16, .10), (l-.10, w-.16, .16), 'iron', 'metal', .008)
    c, z = w/2, .50
    m.box((.80, c-.18, .14), (1.42, c+.18, .30), 'iron', 'paint', .015)
    m.tube((.76, c, z), (1.46, c, z), .24, 'coral', 'paint', 22, lip=.03)
    for k in range(9):
        m.tube((.82+k*.066, c, z), (.848+k*.066, c, z), .265, 'coral', 'paint', 22)
    m.tube((1.46, c, z), (l, c, z), .20, 'iron', 'paint', 20, lip=.02)
    m.box((1.0, c-.34, z-.06), (1.24, c-.22, z+.12), 'cream', 'paint', .012)
    m.print('volt', (1.12, c-.34, z+.03), X, Z, .10)
    m.tube((.60, c, z), (.76, c, z), .06, 'chrome', 'metal', 12)
    m.tube((.65, c, z), (.71, c, z), .13, 'yellow', 'paint', 18, lip=.008)
    # the volute, its flanges, the pipe up to a valve
    m.tube((.34, c-.13, z), (.34, c+.13, z), .30, 'teal', 'paint', 26, lip=.05)
    m.tube((.34, c-.20, z), (.34, c-.13, z), .15, 'teal', 'paint', 18)
    m.tube((.34, c-.27, z), (.34, c-.22, z), .20, 'steel', 'metal', 20, lip=.006)
    bolts(m, (.34, c-.27, z), .16, 8, (0, -1, 0), .02)
    m.tube((.34, c-.42, z), (.34, c-.27, z), .11, 'teal', 'paint', 16)
    m.box((.22, c-.12, .14), (.46, c+.12, .30), 'teal', 'paint', .02)
    m.tube((.34, c, .76), (.34, c, .84), .17, 'steel', 'metal', 20, lip=.006)
    bolts(m, (.34, c, .84), .14, 6, Z, .02)
    m.tube((.34, c, .84), (.34, c, h), .10, 'teal', 'paint', 16)
    m.tube((.34, c, .95), (.34, c, 1.03), .135, 'brass', 'metal', 16, lip=.01)
    m.tube((.46, c, .99), (.60, c, .99), .02, 'chrome', 'metal', 8)
    m.tube((.60, c, .99), (.625, c, .99), .10, 'red', 'paint', 18, lip=.006)
    m.tube((.12, c-.10, z+.24), (.12, c-.16, z+.24), .07, 'iron', 'paint', 16)
    m.print('d_a', (.12, c-.16, z+.24), X, Z, .12)


def ControlDesk(m, l, w, h, v):
    m.box((.05, .16, 0), (l-.05, w-.04, .09), 'dark', 'paint', .005)
    m.box((.02, .11, .09), (l-.02, w, .74), 'grey', 'paint', .010)
    for i in range(3):
        x0, x1 = .05+i*.905, .05+i*.905+.89
        with m.part(f'Door{i+1}', (x0, .11, .4)):
            m.box((x0, .092, .13), (x1, .112, .70), 'teal' if i != 1 else 'cream', 'paint', .008)
            for k in range(4):
                m.box((x0+.10, .086, .20+k*.035), (x0+.48, .094, .217+k*.035), 'dark', 'soft', 0)
            m.pull((x1-.08, .092, .52), .11, along=Z)
    # the sloped desk, the upright with its screens
    m.cut([(0, .74), (.52, .74), (.52, .90), (0, .80)], (l/2, 0, 0), Y, Z, l, 'cream', 'paint')
    m.cut([(.50, .74), (w, .74), (w, h), (.60, h), (.50, .92)], (l/2, 0, 0), Y, Z, l, 'grey', 'paint')
    up = Vector((0, .10, .90-.80+.13)).normalized()
    slope = Vector((0, .52, .10)).normalized()
    nrm = Vector((0, -.10, .52)).normalized()
    at = lambda x, y, k=0: Vector((x, 0, .80))+slope*y+nrm*k
    face_up = Vector((0, .10, h-.92)).normalized()
    face_n = Vector((0, -(h-.92), .10)).normalized()
    f = lambda x, z, k=0: Vector((x, .50, .92))+face_up*z+face_n*k
    names = ('s_power', 's_berth', 's_wave') if v != 2 else ('s_nav', 's_wave', 's_power')
    for i in range(3):
        c = .47+i*.93
        m.bar(f(c, .012, .004), f(c, .222, .004), .62, .02, 'dark', 'paint', up=face_n, r=.006)
        m.print(names[i], f(c, .117, .014), X, face_up, .56, .185)
        for k in range(6):
            p = at(c-.34+k*.075, .40)
            m.bar(p, p+nrm*.018, .045, .03, ('grey', 'grey', 'yellow', 'grey', 'green', 'red')[(k+i) % 6], 'alert' if (k+i) % 6 == 5 and i == 1 else 'soft', up=slope)
        for k in range(3):
            p = at(c-.30+k*.13, .28)
            m.tube(p, p+nrm*.03, .026, 'dark', 'soft', 12, lip=.005)
            m.tube(p+nrm*.029, p+nrm*.032, .006, 'white', 'soft', 6)
        for k in range(4):
            p = at(c-.32+k*.06, .13)
            m.bar(p, p+nrm*.008, .04, .05, 'dark', 'soft', up=slope)
            m.bar(p+nrm*.008, p+nrm*.035+slope*(.012 if k % 2 else -.012), .012, .014, 'chrome', 'metal', up=slope)
        p = at(c+.24, .24)
        m.bar(p-slope*.10, p+slope*.10, .07, .012, 'dark', 'soft', up=nrm)
        m.bar(p+nrm*.005, p+nrm*.10+slope*.03, .016, .03, 'chrome', 'metal', up=slope)
        m.ball(p+nrm*.11+slope*.032, .026, ('red', 'dark', 'yellow')[i], 'soft', 10)
        m.print(('l_seals', 'l_berths', 'l_tolls')[i], at(c-.10, .48, .0), X, slope, .12, .035)
    m.tube((0+.02, -.012+.0, .765), (l-.02, -.012, .765), .016, 'chrome', 'metal', 8)
    for x in (.12, l/2, l-.12):
        m.tube((x, .01, .765), (x, -.012, .765), .010, 'chrome', 'metal', 6)
    p = at(l-.13, .30)
    m.bar(p-slope*.10, p+slope*.10, .05, .04, 'dark', 'soft', up=nrm, r=.012)
    m.pipe([p-slope*.10, p-slope*.16+nrm*.01, p-slope*.20-X_(.05), p-slope*.10-X_(.09)], .006, 'dark', 'soft', 6)


def X_(k):
    return Vector((k, 0, 0))


def Radar(m, l, w, h, v):
    m.box((.10, .16, 0), (l-.10, w-.04, .08), 'dark', 'paint', .005)
    m.box((.07, .10, .08), (l-.07, w, .80), 'cream', 'paint', .025)
    with m.part('Door1', (.12, .10, .42)):
        m.box((.12, .085, .14), (l-.12, .102, .70), 'teal', 'paint', .008)
        for k in range(5):
            m.box((.22, .08, .22+k*.04), (l-.22, .087, .24+k*.04), 'dark', 'soft', 0)
    m.box((0, 0, .78), (l, w, .98), 'grey', 'paint', .035)
    c = (.45, .37)
    m.tube((*c, .97), (*c, 1.04), .335, 'iron', 'paint', 30, r1=.31, lip=.012)
    m.tube((*c, 1.03), (*c, 1.042), .285, 'dark', 'paint', 30)
    m.print('radar', (*c, 1.042), X, Y, .53)
    m.tube((*c, 1.04), (*c, 1.13), .325, 'dark', 'soft', 30, r1=.31, ends=False)
    for k in range(5):
        m.tube((.09+k*.18, .0, .88), (.09+k*.18, -.022, .88), .026, ('dark', 'dark', 'red', 'dark', 'dark')[k], 'soft', 12, lip=.005)
    m.box((.08, w-.17, .97), (l-.08, w, h), 'grey', 'paint', .02)
    m.print('s_wave', (.32, w-.17, 1.19), X, Z, .38, .24)
    for k in range(6):
        m.box((.58+(k % 3)*.075, w-.176, 1.12+(k//3)*.09), (.63+(k % 3)*.075, w-.168, 1.165+(k//3)*.09), 'white', 'glow' if k == 4 else 'soft', 0)


def Bed(m, l, w, h, v):
    t = 'teal' if v != 2 else 'coral'
    m.box((.03, .04, 0), (l-.03, w-.02, .05), 'dark', 'wood', .003)
    m.box((0, .02, .04), (l, w, .32), 'brown', 'wood', .008)
    for i in range(2):
        x0 = .08+i*(l-.12)/2
        x1 = x0+(l-.2)/2
        m.drawer(f'Drawer{i+1}', x0, x1, .07, .28, .5, 'wood', .0, pull=0, mat='wood', out=.08 if i == 0 and v != 2 else 0)
        m.pull(((x0+x1)/2, 0-(.08 if i == 0 and v != 2 else 0), .175), .12, 'brass')
    m.box((-.0, .02, .32), (.04, w, h), 'brown', 'wood', .010)
    m.box((.045, .035, .32), (l-.01, w-.015, .475), 'white', 'soft', .035)
    m.box((.75, .015, .345), (l, w-.005, .505), t, 'soft', .032)
    m.box((.68, .012, .36), (.86, w-.003, .515), 'cream', 'soft', .03)
    for y in (.30, .62):
        m.box((.9, y, .5005), (l-.03, y+.05, .508), 'cream', 'soft', 0)
    m.box((.09, .20, .455), (.50, w-.20, .575), 'white', 'soft', .05)
    m.sheet('letter', (1.4, .40, .5095), X, Y, .20, .5)


def Windlass(m, l, w, h, v):
    m.box((.06, .30, 0), (l-.06, w-.22, .12), 'iron', 'paint', .02)
    y, z = 1.2, .86
    for x in (.34, 1.52, 2.68):
        m.cut([(.58, .12), (1.82, .12), (1.46, 1.16), (.94, 1.16)], (x+.08, 0, 0), Y, Z, .16, 'teal', 'paint')
        m.tube((x-.03, y, z), (x+.19, y, z), .20, 'iron', 'metal', 18, lip=.015)
    m.tube((.0, y, z), (l, y, z), .085, 'chrome', 'metal', 14)
    # the cable lifter, the rope drum, a warping head at each end
    m.tube((.60, y, z), (.72, y, z), .56, 'iron', 'metal', 26, lip=.02)
    m.tube((1.22, y, z), (1.34, y, z), .56, 'iron', 'metal', 26, lip=.02)
    m.tube((.72, y, z), (1.22, y, z), .34, 'iron', 'metal', 14)
    for k in range(7):
        a = k*2*pi/7
        m.bar((.76, y+cos(a)*.38, z+sin(a)*.38), (1.18, y+cos(a)*.38, z+sin(a)*.38), .10, .12, 'steel', 'metal', up=(0, cos(a), sin(a)), r=.02)
    for x in (1.76, 2.56):
        m.tube((x, y, z), (x+.08, y, z), .62, 'teal', 'paint', 28, lip=.014)
    for k in range(9):
        m.tube((1.85+k*.079, y, z), (1.92+k*.079, y, z), .42+.012*(k % 2), 'sand', 'soft', 20, lip=.02)
    for x, s in ((.0, 1), (l, -1)):
        m.tube((x, y, z), (x+s*.05, y, z), .30, 'chrome', 'metal', 22, lip=.012)
        m.tube((x+s*.05, y, z), (x+s*.20, y, z), .22, 'chrome', 'metal', 22, r1=.18)
        m.tube((x+s*.20, y, z), (x+s*.32, y, z), .18, 'chrome', 'metal', 22, r1=.28)
    # chain up from its pipe and over
    pts = [(.97, .06+.17*i, .20+.09*i) for i in range(5)]
    pts += [(.97, y-.42*cos(a), z+.46*sin(a)) for a in (.35, .75, 1.15, 1.55)]
    for i, (a, b) in enumerate(zip(pts, pts[1:])):
        a, b = Vector(a), Vector(b)
        d = (b-a)*.14
        up = X if i % 2 else (0, 0, 1)
        side = Vector(X) if i % 2 == 0 else (b-a).normalized().cross(Vector(X))
        for s in (-1, 1):
            m.bar(a-d+side*s*.05, b+d+side*s*.05, .036, .036, 'iron', 'metal', r=.01)
        m.bar(a-d-side*.05, a-d+side*.05, .036, .036, 'iron', 'metal', r=.01)
        m.bar(b+d-side*.05, b+d+side*.05, .036, .036, 'iron', 'metal', r=.01)
    m.tube((.97, .10, 0), (.97, .10, .16), .17, 'iron', 'metal', 18, lip=.02)
    m.box((1.02, 1.92, .10), (2.10, w-.06, .92), 'cream', 'paint', .03)
    m.tube((1.56, 1.92, .55), (1.56, 1.60, .75), .10, 'iron', 'paint', 14)
    for k in range(5):
        m.box((1.16, w-.065, .30+k*.08), (1.96, w-.055, .34+k*.08), 'dark', 'soft', 0)
    m.tube((2.90, .62, 0), (2.90, .62, .95), .03, 'iron', 'paint', 10)
    m.tube((2.90, .56, .97), (2.90, .68, .97), .16, 'red', 'paint', 20, lip=.03)
    m.tube((1.6, y, h-.06), (1.6, y, h), .04, 'brass', 'metal', 10)
    m.box((1.5, y-.1, 1.14), (1.7, y+.1, h-.05), 'teal', 'paint', .02)
    m.print('halden', (1.56, w-.06, .74), (-1, 0, 0), Z, .30)


def Winch(m, l, w, h, v):
    m.box((0, .06, 0), (l, w-.06, .10), 'iron', 'paint', .015)
    for y in (.18, w-.30):
        m.box((.04, y, .10), (l-.04, y+.12, .16), 'iron', 'paint', .01)
    y, z = .80, .70
    for x in (.16, 1.46):
        m.cut([(.32, .16), (1.28, .16), (1.0, 1.06), (.60, 1.06)], (x+.05, 0, 0), Y, Z, .09, 'yellow', 'paint')
        m.tube((x-.03, y, z), (x+.13, y, z), .14, 'iron', 'metal', 16, lip=.012)
    for x in (.30, 1.36):
        m.tube((x, y, z), (x+.05, y, z), .52, 'yellow', 'paint', 26, lip=.012)
    for k in range(10):
        m.tube((.36+k*.10, y, z), (.452+k*.10, y, z), .355+.012*(k % 2), 'steel', 'metal', 20, lip=.02)
    m.pipe([(.9, y-.36, z-.05), (.9, .22, .30), (.9, .02, .20)], .024, 'steel', 'metal', 8)
    m.tube((1.62, .86, z), (l-.06, .86, z), .23, 'teal', 'paint', 20, lip=.025)
    for k in range(5):
        m.tube((1.72+k*.06, .86, z), (1.745+k*.06, .86, z), .245, 'teal', 'paint', 20)
    m.box((1.60, .60, .16), (l-.10, 1.12, .48), 'iron', 'paint', .02)
    m.box((1.66, .20, .10), (2.10, .46, 1.02), 'cream', 'paint', .02)
    m.box((1.70, .194, .72), (2.06, .204, .94), 'dark', 'paint', .003)
    for i, t in enumerate(('green', 'yellow', 'red')):
        m.tube((1.78+i*.10, .198, .84), (1.78+i*.10, .176, .84), .025, t, 'alert' if i == 2 else 'soft', 12, lip=.004)
    for x in (1.78, 1.96):
        m.tube((x, .32, 1.02), (x-.0, .28, h-.04), .012, 'chrome', 'metal', 8)
        m.ball((x, .278, h-.032), .03, 'dark' if x < 1.9 else 'red', 'soft', 10)
    m.print('hazard', (.90, .06, .05), X, Z, 1.2, .08)
    m.pipe([(1.66, .34, .22), (1.5, .30, .14), (1.4, .60, .12)], .02, 'dark', 'soft', 8)
    m.bar((.20, 1.30, .16), (.42, 1.44, .74), .05, .03, 'red', 'paint')
    m.box((.10, 1.24, .10), (.5, 1.42, .20), 'iron', 'metal', .01)


def Bitts(m, l, w, h, v):
    m.box((0, 0, 0), (l, w, .05), 'iron', 'metal', .012)
    for x in (.35, l-.35):
        m.tube((x, w/2, .05), (x, w/2, h-.10), .165, 'yellow', 'paint', 22, lip=.01)
        m.tube((x, w/2, .05), (x, w/2, .09), .21, 'iron', 'metal', 22, r1=.17)
        m.tube((x, w/2, h-.10), (x, w/2, h), .225, 'iron', 'metal', 22, lip=.03)
        for k in range(4):
            a = pi/4+k*pi/2
            m.tube((x+cos(a)*.26 if abs(x+cos(a)*.26-l/2) < l/2-.03 else x, w/2+sin(a)*.24, .05), (x+cos(a)*.26 if abs(x+cos(a)*.26-l/2) < l/2-.03 else x, w/2+sin(a)*.24, .075), .02, 'steel', 'metal', 6)
    # a mooring rope in figures of eight
    for i in range(4):
        z = .20+i*.066
        n = 28
        pts = []
        for k in range(n+1):
            a = 2*pi*k/n
            u = sin(a)
            pts.append(Vector((l/2+u*(l/2-.35+.21*abs(u)), w/2+sin(2*a)*.225, z+.03*(k % 14)/14)))
        for a, b in zip(pts, pts[1:]):
            m.tube(a, b, .031, 'sand', 'soft', 6, ends=False)


def Vent(m, l, w, h, v):
    c = (.45, .52)
    m.tube((*c, 0), (*c, .06), .33, 'iron', 'metal', 24, lip=.012)
    bolts(m, (*c, .06), .28, 10, Z, .02)
    m.tube((*c, .06), (*c, 1.12), .215, 'white', 'paint', 22)
    m.tube((*c, .30), (*c, .36), .225, 'orange', 'paint', 22)
    m.tube((*c, 1.06), (*c, 1.12), .235, 'steel', 'metal', 22, lip=.008)
    # the cowl: an elbow that opens to the front
    path = [((.45, .52, 1.12), .215, (0, 0, 1)), ((.45, .50, 1.24), .235, (0, -.25, 1)), ((.45, .42, 1.34), .27, (0, -.7, .7)), ((.45, .28, 1.37), .305, (0, -1, .25)), ((.45, .10, 1.37), .33, (0, -1, 0))]
    n = 22
    rings = []
    for p, r, d in path:
        d = Vector(d).normalized()
        u = Vector(X)
        t = d.cross(u)
        rings.append([Vector(p)+(u*cos(2*pi*k/n)+t*sin(2*pi*k/n))*r for k in range(n)])
    for (a, b), (p, q) in zip(zip(rings, rings[1:]), zip(path, path[1:])):
        mid = (Vector(p[0])+Vector(q[0]))/2
        for k in range(n):
            pts = [a[k], a[(k+1) % n], b[(k+1) % n], b[k]]
            m.face(pts, sum(pts, Vector())/4-mid, 'paint', 'white')
            m.face([x+(mid-x)*.05 for x in pts], mid-sum(pts, Vector())/4, 'paint', 'coral')
    m.face([Vector((.45, .42, 1.34))+(x-Vector(path[3][0]))*.80 for x in rings[3]], (0, -1, 0), 'soft', 'dark')
    end = rings[-1]
    for k in range(n):
        m.bar(end[k], end[(k+1) % n], .035, .035, 'steel', 'metal', up=Y, r=.01, ends=False)
    for s in (-1, 1):
        m.pipe([(.45+s*.21, .52, .80), (.45+s*.29, .52, .80), (.45+s*.29, .52, .98), (.45+s*.21, .52, .98)], .012, 'iron', 'metal', 6)
    m.tube((.45, .28, 1.66), (.45, .28, h), .012, 'steel', 'metal', 6)


def Condenser(m, l, w, h, v):
    for y in (.14, w-.22):
        m.box((0, y, 0), (l, y+.08, .12), 'iron', 'metal', .008)
    m.box((0, .05, .12), (l, w-.02, h-.14), 'white', 'paint', .016)
    for i in range(2):
        x0, x1 = .06+i*(l/2-.02), l/2-.04+i*(l/2-.02)
        m.box((x0, .035, .20), (x1, .05, h-.22), 'dark', 'soft', 0)
        for k in range(17):
            m.box((x0, .022, .21+k*.047), (x1, .044, .224+k*.047), 'steel', 'metal', 0)
        for lo, hi in (((x0-.02, .02, .18), (x0+.01, .055, h-.20)), ((x1-.01, .02, .18), (x1+.02, .055, h-.20)), ((x0, .02, .18), (x1, .055, .21)), ((x0, .02, h-.23), (x1, .055, h-.20))):
            m.box(lo, hi, 'white', 'paint', .003)
    m.box((-.0, .046, h-.19), (l, .05, h-.155), 'blue', 'paint', 0)
    for i in range(2):
        c = Vector((l*.27+i*l*.46, w/2+.01, h-.14))
        m.tube(c, c+Vector((0, 0, .12)), .43, 'white', 'paint', 26, lip=.012)
        m.tube(c+Vector((0, 0, .1205)), c+Vector((0, 0, .122)), .38, 'dark', 'soft', 26)
        for k in range(5):
            a = k*2*pi/5+i
            d = Vector((cos(a), sin(a), 0))
            m.bar(c+d*.07+Vector((0, 0, .126)), c+d*.36+Vector((0, 0, .128)), .15, .006, 'iron', 'paint')
        m.tube(c+Vector((0, 0, .12)), c+Vector((0, 0, .137)), .07, 'steel', 'metal', 14)
        for r in (.16, .27, .38):
            pts = [c+Vector((cos(q)*r, sin(q)*r, .138)) for q in [2*pi*k/18 for k in range(19)]]
            for a, b in zip(pts, pts[1:]):
                m.bar(a, b, .006, .006, 'steel', 'metal', r=0, ends=False)
    m.box((l-.02, .24, .34), (l+.02, .62, .92), 'grey', 'paint', .008)
    m.print('volt', (l+.02, .43, .74), Y, Z, .12)
    for z, r, t in ((.30, .03, 'copper'), (.40, .02, 'copper')):
        m.pipe([(l-.01, w-.22, z), (l+.02, w-.22, z), (l+.02, w-.06, z), (l+.02, w-.03, z)], r*.7, t, 'metal', 8)
    m.print('snow', (.16, .05, h-.175), X, Z, .001 if False else .06)


SIZES = dict(
    Desk=(1.6, .8, .78), Chair=(.6, .6, .95), Cabinets=(1.4, .5, 1.35), Shelves=(2., .5, 2.), Lockers=(1.8, .5, 1.9), Board=(1.6, .08, 1.1),
    MapBoard=(2.4, .08, 1.3), Safe=(.8, .7, 1.), Sofa=(1.9, .85, .85), Plant=(.6, .6, 1.3), Papers=(1.4, 1.2, .02), Kitbag=(.8, .45, .4),
    Conveyor=(4., 1., .85), SortHead=(1.6, 1.6, 2.2), PackTable=(2.4, 1., .9), Wrapper=(2.2, 1.6, 2.3), RollCage=(1.2, .9, 1.7),
    XRay=(3.4, 1.3, 1.5), Seized=(1.3, 1.1, 1.2), Turnstile=(1.4, 1., 1.1), ColdShelf=(2.4, .7, 2.1), MedCrates=(1.6, 1.2, 1.15),
    Fridge=(.9, .8, 1.95), Batteries=(2., .7, 1.7), RadioRack=(1.4, .6, 1.9), Unmarked=(2.4, 1.2, 1.3), ChartTable=(1.8, 1.1, .95), Counter=(3., .8, 1.1),
    Workbench=(2.4, .8, 1.), Lathe=(2.8, 1., 1.45), Drill=(.8, .8, 2.), ToolTrolley=(.9, .5, 1.), Welder=(.9, .6, 1.1), SparesRack=(2.4, .8, 2.2),
    Engine=(2.2, 1.4, 1.6), Press=(1.6, 1., 2.2), HookBlock=(1.4, 1., 1.8), CraneBogie=(3.2, 1.2, 1.3), SpareSpreader=(6.2, 2.5, 1.1),
    MessTable=(2., 1.7, .78), Range=(1.8, .8, .95), Sink=(1.6, .7, .95), Showers=(3., 1., 2.1), Washer=(1.4, .7, 1.), CoatRack=(1.8, .4, 1.8),
    Switchgear=(3.2, .8, 2.1), Transformer=(3.4, 2.4, 2.9), MainEngine=(10., 4., 3.4), Boiler=(2.2, 2.2, 3.2), Pump=(1.6, .9, 1.1),
    ControlDesk=(2.8, .9, 1.15), Radar=(.9, .8, 1.35), Bed=(2.1, 1., .6), Windlass=(3.2, 2.4, 1.5), Winch=(2.2, 1.6, 1.3), Bitts=(1.4, .6, .75),
    Vent=(.9, .9, 1.7), Condenser=(2.2, 1., 1.4))
VERSIONS = dict(Desk=2, Chair=2, Cabinets=2, Shelves=2, Lockers=3, Board=2, Sofa=2, Papers=3, Kitbag=2, Conveyor=3, PackTable=2, RollCage=3,
                Seized=3, ColdShelf=2, MedCrates=2, Counter=2,
                ToolTrolley=2, SparesRack=2, MessTable=2, ControlDesk=2, Bed=2)


if __name__ == '__main__':
    only = sys.argv[sys.argv.index('--')+1:] if '--' in sys.argv else []
    scene = bpy.context.scene
    sheet = prints()
    mats = materials()
    mats['print'] = sheet.material()
    x = y = row = 0.
    total = 0
    for kind, (l, w, h) in SIZES.items():
        if only and kind not in only:
            continue
        for v in range(1, VERSIONS.get(kind, 1)+1):
            m = Pen(sheet)
            globals()[kind](m, l, w, h, v)
            name = kind if v == 1 else f'{kind}.{v}'
            root, tris = m.build(name.replace('.', '-'), mats, (-l/2, -w/2, 0))
            pts = [p for _, faces in m.nodes.values() for f in faces for p in f[0]]
            lo = [min(p[i] for p in pts) for i in range(3)]
            hi = [max(p[i] for p in pts) for i in range(3)]
            over = [round(max(0-a, b-s), 3) for a, b, s in zip(lo, hi, (l, w, h))]
            print(f'{name:14} {tris:6} triangles, {len(m.nodes)-1:2} parts, past its box by {over}')
            total += tris
            if x+l > 24:
                x, y, row = 0., y+row+1.2, 0.
            root.location = (x+l/2, y+w/2, 0)
            root['at'] = (x, y)
            x += l+.8
            row = max(row, w)
    print('all together', total)
    bpy.ops.wm.save_as_mainfile(filepath=str(HERE/'fittings.blend'), compress=True)
    for ob in scene.objects:
        if ob.parent is None:
            ob.location = (0, 0, 0)
    vertex_tint.wire()
    bpy.ops.export_scene.gltf(filepath=str(ROOT/'game/assets/maps/harbour_front/fittings.glb'), export_format='GLB', export_apply=True,
                              export_yup=True, export_tangents=True, export_vertex_color='MATERIAL')
