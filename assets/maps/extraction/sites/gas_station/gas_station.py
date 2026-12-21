"""Blender 5.2 -b --factory-startup --python-exit-code 1 -P assets/maps/extraction/sites/gas_station/gas_station.py

The abandoned gas station on the Old Road, Landfall Valley (design/maps/extraction/LAYOUT.md). Art only: every
solid here stands on a collision volume that build_map_data.py already emits (the canopy's roof and four posts,
the three islands, the shop, the car wash, the price pylon). Measurements are metres in the map's design frame,
written relative to the site's south-west corner; glTF export does the one axis conversion.
"""
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
import site_kit as K

K.start(1193580, 'GS')
from site_kit import *      # noqa: E402,F403  (after start(): the shared paints exist now)

ORIGIN = (1193.0, 580.0, 2.899)     # the pad's south-west corner on the flat pad_concrete ground
ORANGE = np.array([.86, .47, .17], 'f')       # the station's one accent



def band_sheet():
    """Enamel fascia, u = 4 m, v = the band's height: orange over a cream stripe. Panels meet every 2 m."""
    w, h = 1024, 256
    u, v = grid(w, h)
    fade = steps(cloud((h, w), 4, 1), 5)
    rgb = np.empty((h, w, 3), 'f')
    rgb[:] = ORANGE * (.9 + .16 * fade[:, :, None])
    paint(rgb, fade * .22, (.93, .66, .42))      # sun-bleached patches
    stripe = v < .3
    paint(rgb, stripe * 1.0, CREAM * 1.02)
    paint(rgb, (abs(v - .3) < .012) * .8, (.25, .2, .17))
    seam = np.minimum(u % .5, .5 - u % .5)
    paint(rgb, (seam < .0025) * .7, (.2, .17, .15))
    relief = -.8 * (seam < .0025) - .4 * (abs(v - .3) < .012)
    # rust weeps from the bottom of each seam and from the fixing screws beside it
    weep = np.exp(-(seam / .006) ** 2) * clamp((.55 - v) / .5) * (.6 + .4 * noise((h, w), 8, 3))
    paint(rgb, weep * .7, RUST)
    screws = ((abs(seam - .02) < .0035) & ((abs(v - .12) < .014) | (abs(v - .88) < .014)))
    paint(rgb, screws * .9, (.32, .3, .28))
    relief += screws * .8
    edge = (cloud((h, w), 60, 6, 2) > .52 + 2.2 * np.minimum(v, .25)) | (cloud((h, w), 50, 8, 2) > .56 + 3 * (1 - v))
    paint(rgb, edge * .9, RUST * .8)
    relief -= edge * .3
    rough = .5 + .25 * edge + .2 * weep + .08 * fade
    return pbr('Enamel band', rgb, relief, rough, .15 * edge)



def soffit_sheet():
    """Canopy underside: 300 mm enamel planks, 2.4 m square. Stains spread from the plank joints."""
    w = h = 512
    u, v = grid(w, h)
    plank = (v * 8) % 1
    groove = np.minimum(plank, 1 - plank) < .035
    tone = steps(cloud((h, w), 3, 3), 5)
    rgb = np.empty((h, w, 3), 'f')
    rgb[:] = np.array([.88, .85, .76], 'f') * (.86 + .14 * tone[:, :, None])
    rgb *= (.94 + .06 * ((v * 8).astype('i') % 2))[:, :, None]
    paint(rgb, groove * .85, (.2, .19, .18))
    paint(rgb, clamp(cloud((h, w), 6, 6, 2) - .6) * 1.6 * clamp(1 - np.minimum(plank, 1 - plank) / .3), (.55, .47, .36))
    return pbr('Soffit', rgb, -1.0 * groove, .62 + .1 * tone, 0.)



def shutter_sheet():
    """Roller shutter, v = its height (42 slats). Road dirt at the foot, rub marks where it coils."""
    w, h = 256, 1024
    u, v = grid(w, h)
    slat = (v * 42) % 1
    curve = np.sin(slat * pi)
    tone = steps(cloud((h, w), 2, 4), 5)
    rgb = np.empty((h, w, 3), 'f')
    rgb[:] = np.array([.56, .58, .58], 'f') * (.88 + .12 * tone[:, :, None]) * (.82 + .18 * curve[:, :, None])
    paint(rgb, clamp((.14 + .06 * cloud((h, w), 4, 2) - v) / .1) * .6, GRIME)
    paint(rgb, (slat < .08) * .5, (.22, .22, .22))
    paint(rgb, clamp(cloud((h, w), 3, 40, 2) - .6) * 2.5 * clamp((v - .93) / .05), RUST * 1.1)      # under the hood box
    return pbr('Shutter', rgb, curve * 1.4, .5 + .2 * (1 - curve), .55, bump=1.5)



def glass_sheet():
    """Shop glass nobody has cleaned: dust thickest at the sill, one arc wiped by a sleeve, a taped crack."""
    w, h = 1536, 512                                   # three different panes side by side (pane())
    u, v = grid(w, h)
    dust = clamp(.35 + .5 * (1 - v) ** 1.6 + .25 * (cloud((h, w), 15, 5) - .5))
    rgb = np.empty((h, w, 3), 'f')
    rgb[:] = np.array([.10, .15, .17], 'f')
    paint(rgb, (v - .5) * .12 + .06, (.42, .55, .62))             # a little sky in the upper pane
    paint(rgb, dust * .62, (.62, .58, .5))
    wipe = (abs(np.hypot((u - .2) * 3, v - .2) - .34) < .05) & (v > .3) & (u < 1 / 3)      # one sleeve, one pane
    wipe = wipe | ((abs(u - .78) < .012) & (abs(v - .5) < .16))                           # and a finger's line
    paint(rgb, wipe * .5, (.12, .18, .2))
    rough = .12 + .6 * dust - .3 * wipe
    return pbr('Glass', rgb, cloud((h, w), 12, 4) * .05, clamp(rough), 0.)



def plywood_sheet():
    """One 1.22 x 2.44 m board per repeat: face grain, a water line at the foot, a screw at each corner."""
    w, h = 256, 512
    u, v = grid(w, h)
    grain = noise((h, w), 3, 70) * .6 + noise((h, w), 2, 160) * .4
    rgb = np.empty((h, w, 3), 'f')
    rgb[:] = np.array([.72, .58, .40], 'f') * (.82 + .25 * steps(grain, 5)[:, :, None])
    paint(rgb, clamp((.18 + .08 * noise((h, w), 5, 1) - v) / .1) * .55, (.36, .29, .22))
    paint(rgb, clamp(1 - np.minimum(np.minimum(u, 1 - u), np.minimum(v, 1 - v)) / .02) * .5, (.4, .31, .22))
    screws = np.zeros_like(u)
    for su in (.07, .5, .93):
        for sv in (.04, .35, .65, .96):
            screws = np.maximum(screws, np.hypot((u - su) * .5, v - sv) < .009)
    paint(rgb, screws, (.3, .29, .28))
    return pbr('Plywood', rgb, grain * .3 + screws, .8, 0.)



def tarmac_sheet():
    """Fresh hot-rolled asphalt, 2 m: the one new surface on the site."""
    w = h = 512
    grit = noise((h, w), 150, 150)
    rgb = np.empty((h, w, 3), 'f')
    rgb[:] = np.array([.13, .13, .14], 'f') * (.85 + .3 * grit[:, :, None]) + .02 * (cloud((h, w), 4, 4)[:, :, None] - .5)
    return pbr('Fresh tarmac', rgb, grit * .7, .72 + .1 * grit, 0.)



def sign_sheet():
    white, ink, red = (238, 232, 214, 255), (46, 44, 42, 255), (176, 54, 38, 255)
    lettering('name', 'OLD ROAD SERVICES', 150, white, .24, 3, tracking=14)
    lettering('wash', 'CAR WASH', 150, white, .22, 5, tracking=14)
    lettering('shop', 'SHOP', 150, white, .2, 8, tracking=14)
    board('closed', 420, 220, (236, 230, 212, 255), [('CLOSED', 110, red, 44)], seed=2, border=red)
    board('notice', 560, 400, (236, 230, 212, 255), [
        ('STATION CLOSED', 54, red, 34), ('NO FUEL  ·  NO SERVICE', 34, ink, 120),
        ('NEAREST FUEL', 34, ink, 200), ('HIGHWAY SERVICES', 50, ink, 244), ('VIA THE OVERPASS', 30, ink, 320)],
        seed=4, border=ink)
    board('sand', 300, 110, (236, 230, 212, 255), [('FIRE SAND', 58, red, 20)], seed=6, grime=.3)
    board('air', 420, 110, (60, 84, 96, 255), [('AIR  ·  WATER', 58, white, 20)], seed=7, grime=.4)
    board('pay', 300, 220, (60, 84, 96, 255), [('WASH TOKENS', 36, white, 22), ('AT THE SHOP', 36, white, 74), ('OUT OF ORDER', 34, (236, 190, 80, 255), 150)], seed=9, grime=.4)
    for k in '123':
        im, at = cell('num' + k, 150, 150)
        d = ImageDraw.Draw(im)
        d.ellipse((4, 4, 145, 145), fill=white)
        f = font(108)
        d.text(((150 - f.getlength(k)) / 2, 8), k, font=f, fill=ink)
        put(im, at, .22, int(k) + 20, .3)
    # the pump's face: two blanked windows (no readouts anywhere) and the grade strip
    im, at = cell('face', 360, 300)
    d = ImageDraw.Draw(im)
    d.rounded_rectangle((0, 0, 359, 299), 14, fill=(38, 42, 46, 255))
    for y in (26, 112):
        d.rounded_rectangle((34, y, 326, y + 66), 8, fill=(142, 146, 132, 255), outline=(20, 22, 24, 255), width=5)
    for i, c in enumerate(((176, 54, 38), (214, 150, 52), (70, 110, 96))):
        d.rounded_rectangle((34 + i * 100, 212, 122 + i * 100, 268), 8, fill=c + (255,))
    put(im, at, 0, 31, .45)
    # hazard chevrons for the crash blocks and the height bar
    for name, w, h in (('hazard', 300, 300), ('bar', 900, 110)):
        im, at = cell(name, w, h)
        d = ImageDraw.Draw(im)
        d.rectangle((0, 0, w, h), fill=(226, 172, 52, 255))
        for x in range(-h, w + h, 110):
            d.polygon(((x, h), (x + 55, h), (x + 55 + h, 0), (x + h, 0)), fill=ink)
        if name == 'bar':
            d.rectangle((300, 14, 600, h - 14), fill=(226, 172, 52, 255))
            f = font(70)
            d.text(((w - f.getlength('MAX 2.4 M')) / 2, 12), 'MAX 2.4 M', font=f, fill=ink)
        put(im, at, .30 if name == 'hazard' else .2, 40 + w, .35)
    # two sun-bleached posters: only the big shapes are left
    for k, (a, b) in enumerate((((196, 170, 150), (150, 170, 176)), ((204, 190, 150), (176, 150, 140)))):
        im, at = cell(f'poster{k}', 260, 360)
        d = ImageDraw.Draw(im)
        d.rectangle((0, 0, 259, 359), fill=(226, 220, 204, 255))
        d.ellipse((40, 50, 220, 230), fill=a + (255,))
        d.rectangle((30, 262, 230, 292), fill=b + (255,))
        d.rectangle((30, 306, 170, 326), fill=b + (255,))
        put(im, at, .0, 50 + k, .5)
    # the road crew's marks: a new lane arrow and survey crosses in marking paint
    im, at = cell('arrow', 220, 520)
    d = ImageDraw.Draw(im)
    d.polygon(((110, 6), (214, 190), (146, 190), (146, 514), (74, 514), (74, 190), (6, 190)), fill=(244, 242, 236, 255))
    put(im, at, .03, 60)
    im, at = cell('cross', 160, 160)
    d = ImageDraw.Draw(im)
    d.line((20, 20, 140, 140), fill=(232, 96, 40, 255), width=22)
    d.line((140, 20, 20, 140), fill=(232, 96, 40, 255), width=22)
    put(im, at, .12, 61)
    im, at = cell('line', 64, 512)
    ImageDraw.Draw(im).rectangle((8, 0, 56, 511), fill=(244, 242, 236, 255))
    put(im, at, .03, 62)
    im, at = cell('oldline', 64, 512)
    ImageDraw.Draw(im).rectangle((8, 0, 56, 511), fill=(214, 206, 180, 255))
    put(im, at, .52, 63)
    weeds()
    return finish_signs()



PANES = [0]


def pane():
    PANES[0] += 1
    k = (PANES[0] * 2) % 3
    return (k / 3 + .004, 0, (k + 1) / 3 - .004, 1)


RENDER, BAND, CONCRETE, SLAB = wall_sheet(), band_sheet(), concrete_sheet('Concrete', False), concrete_sheet('Forecourt slab', True)
SHEET, SOFFIT, SHUTTER, GLASS = sheet_cladding(), soffit_sheet(), shutter_sheet(), glass_sheet()
FELT, PLY, TARMAC = roof_sheet(), plywood_sheet(), tarmac_sheet()
SIGN = sign_sheet()
STAIN = stain_sheet()

# flat paints for the station's small parts (linear RGB)

PCREAM = flat('Pump enamel', (.62, .57, .44), .45, .1)
PORANGE = flat('Pump orange', (.68, .19, .035), .45, .1)
CONE = flat('Cone', (.80, .22, .03), .6)
BIN = flat('Bin green', (.06, .13, .11), .5, .2)
PALE = flat('Blank panel', (.66, .64, .57), .5, .1)
PALE2 = flat('Blank panel grey', (.50, .53, .53), .5, .1)
LID_R = flat('Fill lid red', (.40, .08, .05), .5, .5)
LID_G = flat('Fill lid green', (.07, .22, .13), .5, .5)
LID_Y = flat('Fill lid yellow', (.62, .40, .05), .5, .5)


# ------------------------------------------------------------------ the canopy (roof 32 x 20 at 4.65 to 5.0; four posts)
def canopy():
    x0, y0, x1, y1, zs, zt = 16., 6., 48., 26., 4.65, 5.0
    box((x0 - .02, y0 - .02, zs + .02), (x1 + .02, y1 + .02, zt + .012), FELT, 0, ('m', 5.))
    # underside: planks on a card just below the slab
    o = quad(((x0 + x1) / 2, (y0 + y1) / 2, zs), (0, 0, -1), (0, 1, 0), x1 - x0, y1 - y0, SOFFIT,
             (0, 0, (x1 - x0) / 2.4, (y1 - y0) / 2.4), .012)
    # fascia: enamel band panels on all four edges, 0.62 m deep, a drip flashing under them
    f0, f1, t = 4.2, 5.04, .09
    for lo, hi in (((x0 - t, y0 - t, f0), (x1 + t, y0, f1)), ((x0 - t, y1, f0), (x1 + t, y1 + t, f1)),
                   ((x0 - t, y0, f0), (x0, y1, f1)), ((x1, y0, f0), (x1 + t, y1, f1))):
        box(lo, hi, BAND, .008, ('strip', 4., f0, f1))
    ring(x0 - t - .02, y0 - t - .02, x1 + t + .02, y1 + t + .02, f1 - .005, f1 + .03, .16, IRON, .006)   # capping
    ring(x0 - .14, y0 - .14, x1 + .14, y1 + .14, f0 - .03, f0 + .005, .16, IRON, .006)                 # drip edge
    # the name on the road side and toward the highway; the letters that fell left their ghosts in clean enamel
    sign('name', ((x0 + x1) / 2, y0 - t, 4.75), (0, -1, 0), .46)
    sign('name', (x0 - t, (y0 + y1) / 2, 4.75), (-1, 0, 0), .46)
    sign('name', (x1 + t, (y0 + y1) / 2, 4.75), (1, 0, 0), .46)
    # columns with their base plates on cast plinths; one carries the roof drain, one the extinguisher box
    for k, (cx, cy) in enumerate(((x0 + .3, y0 + .3), (x1 - .3, y0 + .3), (x1 - .3, y1 - .3), (x0 + .3, y1 - .3))):
        box((cx - .2, cy - .2, .3), (cx + .2, cy + .2, zs), IRON, .02)
        box((cx - .34, cy - .34, -.05), (cx + .34, cy + .34, .32), CONCRETE, .03, ('m', 3.))
        box((cx - .27, cy - .27, .32), (cx + .27, cy + .27, .345), GALV, .004)
        bolts([(cx + sx * .225, cy + sy * .225, .345) for sx in (-1, 1) for sy in (-1, 1)], .018, .03)
        box((cx - .3, cy - .3, zs - .28), (cx + .3, cy + .3, zs - .2), IRON, .015)              # column head
        for sx, sy in ((1, 0), (-1, 0), (0, 1), (0, -1)):                                      # gussets under the slab
            box((cx + sx * .2 - (.16 if sx else .03), cy + sy * .2 - (.16 if sy else .03), zs - .2),
                (cx + sx * .2 + (.16 if sx else .03), cy + sy * .2 + (.16 if sy else .03), zs), IRON, .008)
        inward = (1 if cx < 30 else -1, 0, 0)
        if k in (1, 3):
            downpipe(cx + inward[0] * .2, cy, 0., zs - .3, inward)
        ground(8, cx + inward[0] * .9, cy + (.5 if cy < 15 else -.5), 1.6, .5, turn=20 * k)   # a bumper found this plinth
    box_at((x0 + .3 - .2 - .06, y0 + .3, 1.35), (.12, .3, .5), SRED, .012)                       # extinguisher cabinet
    # light troffers over each lane, dead; one diffuser hangs by its last two clips
    for i, lx in enumerate((22.5, 32.5, 42.5)):
        for j, ly in enumerate((12.6, 19.4)):
            box((lx - .9, ly - .22, zs - .075), (lx + .9, ly + .22, zs - .01), IRON, .01)
            if (i, j) == (1, 0):
                box_at((lx, ly - .19, zs - .29), (1.7, .36, .012), WHITE, 0, rot=(72, 0, 0))
                box((lx - .85, ly - .18, zs - .078), (lx + .85, ly + .18, zs - .074), LENS)
            else:
                box((lx - .85, ly - .18, zs - .085), (lx + .85, ly + .18, zs - .07), WHITE, .004)
    # conduit feeding the troffers, clipped to the planks
    for ly in (12.6, 19.4):
        rod((20., ly + .3, zs - .03), (44., ly + .3, zs - .03), .014, GALV, 6)
    rod((x0 + .52, y1 - .3, zs - .03), (x0 + .52, 12.9, zs - .03), .014, GALV, 6)
    rod((x0 + .52, y1 - .3, zs - .03), (x0 + .52, y1 - .3, .34), .014, GALV, 6)


# ------------------------------------------------------------------ the islands (4.0 x 1.2 x 1.0 solid each)
def island(cx, number, broken):
    cy = 16.0
    box((cx - 2.08, cy - .68, -.05), (cx + 2.08, cy + .68, .17), CONCRETE, .04, ('m', 3.))
    # steel kerb angle, scraped bright and then rusted where wheels rode up it
    for sy in (-1, 1):
        box((cx - 2.085, cy + sy * .685 - .012, .10), (cx + 2.085, cy + sy * .685 + .012, .175), OXIDE, .004)
        ground(8, cx + sy * .7, cy + sy * .95, 2.2, .45, turn=sy * 4)
    # crash blocks at both ends, chevrons toward the traffic
    for sx in (-1, 1):
        bx = cx + sx * 1.62
        box((bx - .38, cy - .56, .17), (bx + .38, cy + .56, 1.0), CONCRETE, .05, ('m', 3.))
        sign('hazard', (bx + sx * .38, cy, .6), (sx, 0, 0), .62, .9)
        rod((bx - .2, cy - .3, 1.0), (bx - .2, cy - .3, 1.03), .03, GALV, 8)               # lifting sockets
        rod((bx + .2, cy + .3, 1.0), (bx + .2, cy + .3, 1.03), .03, GALV, 8)
        ground(5, bx + sx * .2, cy, 1.4, 1.5, turn=90 * sx)
    # the dispenser
    box((cx - .5, cy - .27, .17), (cx + .5, cy + .27, .23), IRON, .01)                      # plinth frame
    box((cx - .47, cy - .25, .23), (cx + .47, cy + .25, 1.16), PCREAM, .03)
    box((cx - .43, cy - .22, 1.16), (cx + .43, cy + .22, 1.62), IRON, .02)                  # the head, set back
    box((cx - .5, cy - .28, 1.62), (cx + .5, cy + .28, 1.95), PORANGE, .04)
    box((cx - .46, cy - .24, 1.95), (cx + .46, cy + .24, 1.985), IRON, .01)
    for sy in (-1, 1):
        sign('face', (cx - .08, cy + sy * .22, 1.39), (0, sy, 0), .4)
        sign(f'num{number}', (cx, cy + sy * .28, 1.785), (0, sy, 0), .24)
        # service door with hinges and a lock; rust has started under the lower hinge
        box((cx - .4, cy + sy * .25, .3), (cx + .4, cy + sy * .262, 1.08), PCREAM, .006)
        for hz in (.42, .96):
            rod((cx - .41, cy + sy * .262, hz - .05), (cx - .41, cy + sy * .262, hz + .05), .014, GALV, 6)
        rod((cx + .33, cy + sy * .262, .7), (cx + .33, cy + sy * .275, .7), .02, BRASS, 8)
        stain(4, (cx - .41, cy + sy * .25, .24), (0, sy, 0), .1, .3, off=.014)
        # nozzle boot and hose on each side
        hx = cx + .36
        box((hx - .07, cy + sy * .22, 1.2), (hx + .07, cy + sy * .3, 1.5), IRON, .012)
        if broken and sy == 1:
            # torn off: the hose lies across the kerb with the nozzle a car's length away
            run([(hx, cy + .26, 1.52), (hx + .05, cy + .5, 1.2), (hx + .1, cy + .72, .25), (hx + .5, cy + 1.0, .03),
                 (hx + 1.3, cy + 1.25, .03), (hx + 1.9, cy + .95, .03), (hx + 2.5, cy + 1.3, .03)], .017, RUBBER)
            box_at((hx + 2.62, cy + 1.36, .035), (.26, .05, .05), GALV, .01, rot=(0, 0, 28))
            box_at((hx + 2.7, cy + 1.46, .03), (.05, .16, .04), RUBBER, .008, rot=(0, 0, 28))
        else:
            run([(hx, cy + sy * .27, 1.52), (hx + .1, cy + sy * .4, 1.75), (hx + .2, cy + sy * .46, 1.2), (hx + .1, cy + sy * .44, .55),
                 (hx - .2, cy + sy * .4, .5), (hx - .34, cy + sy * .33, .9), (hx - .3, cy + sy * .3, 1.28)], .017, RUBBER)
            box_at((hx - .3, cy + sy * .3, 1.36), (.05, .05, .2), GALV, .01)
            box_at((hx - .3, cy + sy * .33, 1.47), (.05, .14, .05), RUBBER, .01)
        ground(number % 3, cx + (.3 - .2 * number), cy + sy * 1.7, 1.9, 1.5, turn=number * 50 + sy * 30)
    # between the blocks and the pump: a bin and the fire-sand box
    bx = cx - .92
    box((bx - .24, cy - .24, .17), (bx + .24, cy + .24, .92), BIN, .025)
    box((bx - .26, cy - .26, .92), (bx + .26, cy + .26, .98), IRON, .015)
    box((bx - .15, cy - .265, .72), (bx + .15, cy - .255, .86), LENS)
    sx = cx + .92
    box((sx - .3, cy - .25, .17), (sx + .3, cy + .25, .78), SRED, .02)
    box_at((sx, cy, .84), (.66, .56, .05), SRED, .015, rot=(8, 0, 0))                       # the sloped lid
    for sy in (-1, 1):
        sign('sand', (sx, cy + sy * .25, .52), (0, sy, 0), .13)
    rod((sx - .2, cy - .27, .8), (sx + .2, cy - .27, .8), .012, GALV, 6)
    stain(5, (sx + .2, cy - .25, .4), (0, -1, 0), .14, .5)


# ------------------------------------------------------------------ shared wall parts
def window(face, a, b, z0, z1, boarded=False, poster=None, mullions=2):
    """A window bay on a wall plane. face = (axis value, normal): frames stand 45 mm proud, the pane 12 mm."""
    plane, n, along = face                 # along: 'x' or 'y' (the wall runs along it)
    def P(s, z, d):
        return (s, plane + n * d, z) if along == 'x' else (plane + n * d, s, z)
    nv = (0, n, 0) if along == 'x' else (n, 0, 0)
    def bar(s0, s1, za, zb, d0, d1, mat, r=.008):
        p, q = P(s0, za, d0), P(s1, zb, d1)
        box([min(p[k], q[k]) for k in range(3)], [max(p[k], q[k]) for k in range(3)], mat, r)
    bar(a - .06, b + .06, z0 - .1, z0 - .03, 0, .09, IRON)             # sill with a drip
    bar(a - .05, b + .05, z1, z1 + .07, 0, .06, IRON)
    for s in (a, b):
        bar(s - .035, s + .035, z0 - .03, z1, 0, .05, IRON)
    step = (b - a) / mullions
    for k in range(1, mullions):
        bar(a + k * step - .02, a + k * step + .02, z0, z1, 0, .045, IRON)
    for k in range(mullions):
        s0, s1 = a + k * step, a + (k + 1) * step
        c = P((s0 + s1) / 2, (z0 + z1) / 2, 0)
        if boarded and k % 2 == 0:
            o = quad(c, nv, (0, 0, 1), s1 - s0 - .04, z1 - z0, PLY, (0, 0, (s1 - s0) / 1.22, (z1 - z0) / 2.44), .03)
        else:
            quad(c, nv, (0, 0, 1), s1 - s0 - .04, z1 - z0, GLASS, pane(), .012)
            if poster is not None and k == mullions - 1:
                sign(f'poster{poster}', P((s0 + s1) / 2 + .1, z0 + (z1 - z0) * .55, 0), nv, .95, off=.016)
    stain(3, P((a + b) / 2, z0 - .5, 0), nv, (b - a) * .9, .8)                                # the sill drips down the wall


# ------------------------------------------------------------------ the shop (26 x 20 x 4.5 solid)
def shop():
    x0, y0, x1, y1, top = 54., 10., 80., 30., 4.5
    p, w, b0 = .45, 3.9, .03
    box((x0 - .06, y0 - .06, -.05), (x1 + .06, y1 + .06, p), CONCRETE, .025, ('m', 3.))
    box((x0 - b0, y0 - b0, p), (x1 + b0, y1 + b0, w), RENDER, 0, ('strip', 4., p, w))
    box((x0 - .08, y0 - .08, w), (x1 + .08, y1 + .08, top + .02), BAND, .01, ('strip', 4., w, top + .02))
    ring(x0 - .13, y0 - .13, x1 + .13, y1 + .13, top + .02, top + .07, .33, IRON, .008)           # coping
    box((x0 + .2, y0 + .2, top + .02), (x1 - .2, y1 - .2, top + .035), FELT, 0, ('m', 5.))
    W = (x0 - b0, -1, 'y')
    S = (y0 - b0, -1, 'x')
    E = (x1 + b0, 1, 'y')
    N = (y1 + b0, 1, 'x')
    # west front, to the pumps: two display windows, the doors, a boarded bay
    window(W, 11.6, 16.4, 1.0, 3.2, mullions=3, poster=0)
    window(W, 21.4, 28.4, 1.0, 3.2, mullions=4, boarded=True, poster=1)
    sign('shop', (x0 - .08, 14.0, 4.21), (-1, 0, 0), .34)
    sign('name', (x0 - .08, 22.5, 4.21), (-1, 0, 0), .3)
    # the doors: left leaf glass with the CLOSED card behind it, right leaf boarded; a chain through both pulls
    dx = x0 - b0
    for s in (17.35, 20.05):
        box((dx - .07, s - .05, 0.), (dx, s + .05, 2.72), IRON, .01)
    box((dx - .07, 17.3, 2.66), (dx, 20.1, 2.8), IRON, .01)
    box((dx - .09, 17.3, -.04), (dx + .02, 20.1, .03), GALV, .008)                             # threshold plate
    box((dx - .045, 18.68, .03), (dx, 18.72, 2.66), IRON, .006)
    quad((dx, 18.04, 1.36), (-1, 0, 0), (0, 0, 1), 1.24, 2.6, GLASS, pane(), .02)
    quad((dx, 19.37, 1.36), (-1, 0, 0), (0, 0, 1), 1.24, 2.6, PLY, (0, 0, 1, 1.06), .03)
    sign('closed', (dx, 18.04, 1.62), (-1, 0, 0), .3, off=.026)
    for s in (18.55, 18.85):
        rod((dx - .06, s, .95), (dx - .06, s, 1.35), .014, GALV, 8)
        rod((dx - .02, s, .95), (dx - .06, s, .95), .012, GALV, 6)
        rod((dx - .02, s, 1.35), (dx - .06, s, 1.35), .012, GALV, 6)
    run([(dx - .075, 18.55, 1.18), (dx - .1, 18.62, 1.1), (dx - .1, 18.78, 1.1), (dx - .075, 18.85, 1.18),
         (dx - .055, 18.78, 1.22), (dx - .055, 18.62, 1.22), (dx - .075, 18.55, 1.18)], .008, GALV)
    box_at((dx - .1, 18.7, 1.05), (.03, .06, .08), BRASS, .008)                                 # the padlock
    stain(8, (dx - .6, 18.7, .028), (0, 0, 1), 2.4, 1.2, up=(0, 1, 0), off=0)                    # the worn way in
    sign('notice', (dx, 16.85, 1.7), (-1, 0, 0), .62, off=.012)                                  # taped beside the door
    for s in (11.2, 20.6):
        bulkhead((x0 - b0, s, 3.5), (-1, 0, 0))
    # a channel drain along the front with its grating, silted
    box((x0 - 1.0, 11., -.03), (x0 - .78, 29., .024), IRON, .004)
    for s in np.arange(11.15, 29., .3):
        box((x0 - .98, s, .02), (x0 - .8, s + .05, .03), GALV)
    ground(9, x0 - 1.6, 24., 3.0, 2.4, turn=30)
    # south side, to the road: one window, the air and water point, the meter cabinet and its feed
    window(S, 57., 62., 1.0, 3.2, mullions=3, boarded=False)
    ax = 66.
    box((ax - .3, y0 - b0 - .16, .7), (ax + .3, y0 - b0, 1.7), IRON, .02)
    sign('air', (ax, y0 - b0 - .16, 1.52), (0, -1, 0), .12)
    rod((ax - .14, y0 - b0 - .17, 1.1), (ax - .14, y0 - b0 - .2, 1.1), .06, GALV, 12)            # the gauge
    rod((ax + .14, y0 - b0 - .17, 1.1), (ax + .14, y0 - b0 - .2, 1.1), .03, BRASS, 8)
    run([(ax + .2, y0 - b0 - .19, .9), (ax + .5, y0 - b0 - .25, .5), (ax + .9, y0 - b0 - .2, .9), (ax + .95, y0 - b0 - .12, 1.45),
         (ax + .75, y0 - b0 - .12, 1.6), (ax + .6, y0 - b0 - .12, 1.4), (ax + .7, y0 - b0 - .2, 1.0)], .014, RUBBER)
    rod((ax + .95, y0 - b0, 1.5), (ax + .95, y0 - b0 - .16, 1.5), .016, GALV, 6)                 # the hose hook
    stain(3, (ax, y0 - b0, .5), (0, -1, 0), 1.4, .9)
    ground(3, ax + .3, y0 - .9, 2.6, 1.8, turn=15)
    mx = 73.
    box((mx - .35, y0 - b0 - .14, .9), (mx + .35, y0 - b0, 1.9), GALV, .015)
    box((mx - .3, y0 - b0 - .15, .95), (mx + .3, y0 - b0 - .14, 1.85), GALV, .006)
    rod((mx + .25, y0 - b0 - .152, 1.4), (mx + .25, y0 - b0 - .17, 1.4), .018, IRON, 8)
    conduit([(mx - .2, y0 - b0 - .03, 1.9), (mx - .2, y0 - b0 - .03, 3.75), (60., y0 - b0 - .03, 3.75), (60., y0 - b0 - .03, 3.55)])
    bulkhead((60., y0 - b0, 3.5), (0, -1, 0))
    bulkhead((70., y0 - b0, 3.5), (0, -1, 0))
    conduit([(mx - .2, y0 - b0 - .03, 3.75), (70., y0 - b0 - .03, 3.75), (70., y0 - b0 - .03, 3.58)])
    stain(4, (mx - .3, y0 - b0, .62), (0, -1, 0), .2, .6)
    # east side, behind: the staff door, a louvre, downpipes
    ex = x1 + b0
    box((ex, 13.95, 0.), (ex + .06, 15.05, 2.2), IRON, .01)
    box((ex + .02, 14.0, .03), (ex + .075, 15.0, 2.15), PALE2, .01)
    for hz in (.35, 1.1, 1.85):
        rod((ex + .075, 14.03, hz - .06), (ex + .075, 14.03, hz + .06), .016, GALV, 6)
    box_at((ex + .09, 14.88, 1.05), (.03, .05, .16), GALV, .008)
    box((ex, 13.9, -.04), (ex + .5, 15.1, .03), CONCRETE, .01, ('m', 3.))
    stain(8, (ex + .8, 14.5, .03), (0, 0, 1), 1.6, 1.0, up=(1, 0, 0), off=0)
    bulkhead((ex, 14.5, 2.55), (1, 0, 0))
    for s in (20., 26.):
        box((ex, s - .5, 2.5), (ex + .05, s + .5, 3.2), GALV, .01)
        for z in np.arange(2.56, 3.18, .09):
            box_at((ex + .06, s, z), (.04, .9, .012), GALV, 0, rot=(0, 28, 0))
        stain(7, (ex, s, 3.45), (1, 0, 0), 1.2, .7, up=(0, 0, -1))                             # kitchen grease above the louvre
    downpipe(ex, 11.2, 0., w - .1, (1, 0, 0))
    downpipe(ex, 28.8, 0., w - .1, (1, 0, 0))
    # north side: blank, a downpipe, an outside tap over its gully
    downpipe(58., y1 + b0, 0., w - .1, (0, 1, 0))
    rod((70., y1 + b0, .7), (70., y1 + b0 + .1, .7), .014, BRASS, 6)
    rod((70., y1 + b0 + .1, .7), (70., y1 + b0 + .1, .62), .014, BRASS, 6)
    box((69.8, y1 + b0 + .02, -.03), (70.2, y1 + b0 + .42, .024), IRON, .006)
    stain(3, (70., y1 + b0, .34), (0, 1, 0), .5, .7)
    ground(3, 70., y1 + 1.0, 2.2, 1.8)
    for (wx, wy, k) in ((55.2, y1 + .25, 0), (63., y1 + .2, 1), (76.5, y1 + .28, 0), (x1 + .25, 23., 1), (x1 + .3, 17.5, 0), (67.2, y0 - .25, 1)):
        weed(wx, wy, .5, k)


# ------------------------------------------------------------------ the car wash (52 x 10 x 4.5 solid; closed)
def wash():
    x0, y0, x1, y1, top = 16., 42., 68., 52., 4.5
    p, w, b0 = .4, 3.9, .03
    box((x0 - .06, y0 - .06, -.05), (x1 + .06, y1 + .06, p), CONCRETE, .025, ('m', 3.))
    box((x0 - b0, y0 - b0, p), (x1 + b0, y1 + b0, w), SHEET, 0, ('strip', 2., p, w))
    box((x0 - .08, y0 - .08, w), (x1 + .08, y1 + .08, top + .02), BAND, .01, ('strip', 4., w, top + .02))
    ring(x0 - .13, y0 - .13, x1 + .13, y1 + .13, top + .02, top + .07, .33, IRON, .008)
    box((x0 + .2, y0 + .2, top + .02), (x1 - .2, y1 - .2, top + .035), FELT, 0, ('m', 5.))
    for sx, ex in ((-1, x0 - b0), (1, x1 + b0)):
        n = (sx, 0, 0)
        # the portal: a concrete surround, the shutter down to the ground, a height bar on chains' brackets
        for s0, s1 in ((44.3, 44.8), (49.2, 49.7)):
            box((min(ex, ex + sx * .1), s0, 0.), (max(ex, ex + sx * .1), s1, 3.7), CONCRETE, .02, ('m', 3.))
        box((min(ex, ex + sx * .1), 44.3, 3.4), (max(ex, ex + sx * .1), 49.7, 3.7), CONCRETE, .02, ('m', 3.))
        quad((ex, 47., 1.7), n, (0, 0, 1), 4.4, 3.4, SHUTTER, (0, 0, 2, 1), .035)
        box((min(ex + sx * .03, ex + sx * .075), 44.8, 0.), (max(ex + sx * .03, ex + sx * .075), 49.2, .09), IRON, .008)   # bottom rail
        for s in (44.84, 49.16):
            box((min(ex + sx * .02, ex + sx * .09), s - .04, 0.), (max(ex + sx * .02, ex + sx * .09), s + .04, 3.4), GALV, .006)
        sign('bar', (ex + sx * .1, 47., 3.55), n, .2, 4.2, off=.012)
        sign('wash', (ex + sx * .08, 47., 4.21), n, .34)
        # the signal head and the token box on the right-hand jamb
        right = 44.55 if sx == -1 else 49.45
        box_at((ex + sx * .16, right, 2.6), (.12, .3, .62), IRON, .02)
        for z in (2.75, 2.45):
            rod((ex + sx * .22, right, z), (ex + sx * .235, right, z), .09, LENS, 12)
            box_at((ex + sx * .25, right, z + .1), (.1, .22, .012), IRON, 0)
        box_at((ex + sx * .15, right, 1.3), (.1, .3, .45), GALV, .015)
        sign('pay', (ex + sx * .2, right, 1.72), n, .22, off=.008)
        # guide rails and the drain across the mouth; wheels dragged the wash's water out along two lines
        for s in (45.6, 48.4):
            a, b = (ex + sx * .3, s, .06), (ex + sx * 3.6, s + (s - 47.) * .25, .06)
            rod(a, b, .035, GALV, 8)
            for t in (.1, .5, .9):
                q = Vector(a).lerp(Vector(b), t)
                rod((q.x, q.y, 0.), (q.x, q.y, .06), .02, GALV, 6)
        box((min(ex + sx * .12, ex + sx * .34), 44.9, -.03), (max(ex + sx * .12, ex + sx * .34), 49.1, .024), IRON, .004)
        for s in np.arange(45., 49.05, .25):
            box((min(ex + sx * .14, ex + sx * .32), s, .02), (max(ex + sx * .14, ex + sx * .32), s + .05, .03), GALV)
        for s in (46.1, 47.9):
            ground(6, ex + sx * 4.2, s, 1.0, 8., turn=90)
        ground(3, ex + sx * 1.4, 47., 3.6, 2.6, turn=40 * sx)
    # the long sides: downpipes at the thirds, lance holders on the south wall, weeds along the foot
    for s in (24.5, 42., 59.5):
        downpipe(s, y0 - b0, 0., w - .1, (0, -1, 0))
        downpipe(s + 4., y1 + b0, 0., w - .1, (0, 1, 0))
    for s in (30., 36., 48., 54.):
        box_at((s, y0 - b0 - .05, 1.4), (.5, .1, .12), GALV, .01)
        for k in (-.15, .15):
            rod((s + k, y0 - b0 - .05, 1.46), (s + k, y0 - b0 - .14, 1.56), .012, GALV, 6)
    rod((30., y0 - b0 - .04, 1.9), (54., y0 - b0 - .04, 1.9), .02, GALV, 8)                   # the water main
    for s in np.arange(31., 54., 3.):
        box_at((s, y0 - b0 - .03, 1.9), (.06, .06, .08), GALV, .005)
    for s in (30., 36., 48., 54.):
        rod((s, y0 - b0 - .04, 1.9), (s, y0 - b0 - .04, 1.46), .012, GALV, 6)
        stain(4 + int(s) % 2, (s, y0 - b0, 1.0), (0, -1, 0), .2, .7)
    for k, s in enumerate((18.5, 21., 27.3, 33.8, 39.1, 45.5, 51.2, 57.7, 62., 66.3)):
        weed(s, y0 - .22 - .1 * (k % 2), .42 + .12 * (k % 3), k % 2)
        weed(s + 1.7, y1 + .25, .5, (k + 1) % 2)


# ------------------------------------------------------------------ the price pylon (0.8 x 0.8 x 12; the landmark)
def pylon():
    cx, cy = 6., 12.
    box((cx - .62, cy - .62, -.05), (cx + .62, cy + .62, .35), CONCRETE, .04, ('m', 3.))
    box((cx - .5, cy - .5, .35), (cx + .5, cy + .5, .385), GALV, .005)
    bolts([(cx + sx * .43, cy + sy * .43 * t, .385) for sx in (-1, 1) for sy in (-1, 1) for t in (1, .3)] +
          [(cx + sx * .43 * .3, cy + sy * .43, .385) for sx in (-1, 1) for sy in (-1, 1)], .022, .04)
    box((cx - .38, cy - .38, .385), (cx + .38, cy + .38, 12.0), IRON, .03)
    for sx in (-1, 1):                                                                         # base stiffeners
        for sy in (-1, 1):
            box_at((cx + sx * .43, cy + sy * .2, .56), (.1, .02, .34), IRON, .004)
    box((cx - .2, cy - .395, .9), (cx + .2, cy - .38, 1.5), IRON, .008)                         # access hatch
    bolts([(cx + sx * .17, cy - .395, 1.2 + sz * .27) for sx in (-1, 1) for sz in (-1, 1)], .012, .012, (0, -1, 0))
    stain(5, (cx, cy - .38, .62), (0, -1, 0), .5, .5)
    ground(4, cx, cy - .95, 1.0, 1.2, turn=180)
    # the head: a frame 3.2 wide, the name panel on top, four price panels under it, one gone
    box((cx - 1.6, cy - .5, 7.9), (cx - 1.48, cy + .5, 12.0), IRON, .015)
    box((cx + 1.48, cy - .5, 7.9), (cx + 1.6, cy + .5, 12.0), IRON, .015)
    box((cx - 1.6, cy - .5, 11.9), (cx + 1.6, cy + .5, 12.02), IRON, .015)
    box((cx - 1.6, cy - .5, 7.9), (cx + 1.6, cy + .5, 8.0), IRON, .015)
    box((cx - 1.48, cy - .46, 10.55), (cx + 1.48, cy + .46, 11.88), BAND, .01, ('strip', 2.96, 10.2, 11.88))
    for sy in (-1, 1):
        sign('name', (cx, cy + sy * .46, 11.35), (0, sy, 0), .3, 2.7)
    cols = (PALE, PALE2, PALE, PALE2)
    for k in range(4):
        z0 = 8.06 + k * .62
        if k == 1:
            # the missing panel: the light box's cross bars, and the panel itself on the ground below
            for z in (z0 + .1, z0 + .45):
                rod((cx - 1.48, cy, z), (cx + 1.48, cy, z), .02, GALV, 6)
            rod((cx - .6, cy, z0), (cx - .6, cy, z0 + .56), .02, GALV, 6)
            rod((cx + .6, cy, z0), (cx + .6, cy, z0 + .56), .02, GALV, 6)
            continue
        box((cx - 1.48, cy - .45, z0), (cx + 1.48, cy + .45, z0 + .56), cols[k], .012)
    box_at((cx + 1.9, cy - 1.6, .04), (2.96, .56, .03), PALE2, .01, rot=(0, -1.5, 24))            # fell face down
    ground(8, cx + 1.9, cy - 1.6, 3.2, .9, turn=24)
    weed(cx + .75, cy + .7, .55, 0)
    weed(cx - .7, cy - .68, .45, 1)


# ------------------------------------------------------------------ the forecourt
def forecourt():
    # the slab under and round the canopy: 4 m bays, 20 mm over the pad
    o = quad((32., 16., .02), (0, 0, 1), (0, 1, 0), 40., 24., SLAB, (0, 0, 10, 6), 0)
    # wheel paths through both lanes, and out toward the road
    for ly in (13.2, 18.8):
        ground(6, 32., ly - .9, 1.1, 34., turn=90)
        ground(6, 32., ly + .9, 1.1, 34., turn=90)
    # old bay lines, mostly worn away
    for lx in (18.5, 28.5, 38.5, 46.5):
        for ly in (9.2, 22.8):
            quad((lx, ly, .026), (0, 0, 1), (0, 1, 0), .12, 3.0, SIGN, SIGNS['oldline'], 0)
    # the underground tanks' fill points on their own apron, and the vent stack
    box((8.5, 20., -.03), (13.5, 26., .035), CONCRETE, .012, ('m', 3.))
    for k, (lid, fx) in enumerate(((LID_R, 9.6), (LID_G, 11.), (LID_Y, 12.4))):
        rod((fx, 23., .03), (fx, 23., .05), .34, IRON, 16)
        rod((fx, 23., .05), (fx, 23., .062), .28, lid, 16, .004)
        bolts([(fx + .22 * cos(a), 23. + .22 * sin(a), .062) for a in (.4, 2.5, 4.6)], .016, .01)
        ground(k % 3, fx + .1, 23.6 + .15 * k, 1.3, 1.1, turn=70 * k)
    for k, fx in enumerate((9.3, 9.7, 10.1)):
        rod((fx, 27., 0.), (fx, 27., 4.2 - .15 * k), .035, GALV, 8)
        rod((fx, 27., 4.2 - .15 * k), (fx, 27., 4.28 - .15 * k), .06, GALV, 8)
    box((9.1, 26.95, 1.5), (10.3, 27.05, 1.56), GALV, .005)
    box((9.1, 26.95, 3.2), (10.3, 27.05, 3.26), GALV, .005)
    box((9.0, 26.7, -.03), (10.4, 27.3, .06), CONCRETE, .015, ('m', 3.))
    stain(5, (9.7, 26.95, .9), (0, -1, 0), .4, .9)
    # the road crew still keeps the dead station's forecourt: one bay freshly relaid, lined and coned off
    px0, py0, px1, py1 = 25.2, 8.6, 31.4, 12.4
    box((px0, py0, .0), (px1, py1, .038), TARMAC, .012, ('m', 2.))
    quad((px0 + .25, (py0 + py1) / 2, .041), (0, 0, 1), (0, 1, 0), .12, py1 - py0 - .2, SIGN, SIGNS['line'], 0)
    quad((px1 - .25, (py0 + py1) / 2, .041), (0, 0, 1), (0, 1, 0), .12, py1 - py0 - .2, SIGN, SIGNS['line'], 0)
    sign('arrow', ((px0 + px1) / 2, (py0 + py1) / 2, .041), (0, 0, 1), 2.6, off=0, up=(1, 0, 0))
    for (qx, qy) in ((px0 - .5, py1 + .5), (px1 + .6, py0 - .45), (34.5, 10.2), (36.1, 9.1)):  # the next repairs, marked out
        sign('cross', (qx, qy, .027), (0, 0, 1), .4, off=0, up=(0, 1, 0), turn=qx * 31 % 90)
    cones = [(px0 - .3, py0 - .3, 0), (px1 + .3, py0 - .3, 0), (px1 + .3, py1 + .3, 0), (px0 - .3, py1 + .3, 0), ((px0 + px1) / 2, py0 - .35, 0)]
    for k, (qx, qy, _) in enumerate(cones):
        cone(qx, qy, fallen=(k == 2))
    for k in range(3):                                                                         # the stack they have not put out yet
        cone(33.2, 7.4, z=k * .05)
    # the tamper and a tar bucket left at the patch's edge
    box((32.2, 11.3, .0), (32.62, 11.6, .035), IRON, .008)
    rod((32.41, 11.45, .03), (32.41, 11.6, 1.25), .018, flat('Ash handle', (.42, .28, .13), .75), 8)
    rod((32.9, 10.6, 0.), (32.9, 10.6, .3), .15, IRON, 14, .01)
    rod((32.9, 10.6, .3), (32.9, 10.6, .305), .135, RUBBER, 14)
    ground(7, 32.9, 10.7, .9, .9)
    # weeds in the slab's joints where nothing drives
    for k, (wx, wy) in enumerate(((16., 28.), (20., 4.), (44., 28.), (48., 4.05), (52., 8.), (12., 12.), (40., 4.), (12., 20.2), (52., 24.))):
        weed(wx + .1 * k % 1, wy, .34 + .1 * (k % 3), k % 2)


def cone(x, y, fallen=False, z=0.):
    base = box((x - .19, y - .19, z), (x + .19, y + .19, z + .03), RUBBER, .01)
    a, b, c = Vector((x, y, z + .03)), Vector((x, y, z + .33)), Vector((x, y, z + .6))
    parts = [base]
    for (p, q, r0, r1, mat) in ((a, b, .14, .085, CONE), (b, b + (c - b) * .45, .085, .058, WHITE), (b + (c - b) * .45, c, .058, .03, CONE)):
        o = bc.cylinder(mat.name, r0, (q - p).length, (p + q) / 2, verts=12, mat=mat, radius2=r1, smooth=40)
        UVS.append((o, None))
        parts.append(o)
    if fallen:
        piv = Vector((x + .19, y, z))
        R = Matrix.Translation(piv) @ Matrix.Rotation(radians(97), 4, 'Y') @ Matrix.Rotation(radians(35), 4, 'Z') @ Matrix.Translation(-piv)
        for o in parts:
            o.matrix_world = Matrix.Translation((0, 0, .11)) @ R @ o.matrix_world


canopy()
for k, cx in enumerate((22.5, 32.5, 42.5)):
    island(cx, k + 1, broken=(k == 2))
shop()
wash()
pylon()
forecourt()


finish('Gas station', ORIGIN, ROOT / 'game/assets/maps/extraction/kit/gas_station.glb', HERE / 'gas_station.blend',
       flat_cards=('Glass', 'Plywood', 'Soffit', 'Shutter'))
