"""Small left-behind objects for the furniture sets: plates, mugs, pans, tins, books, a towel. All original, low poly,
stylized. Each takes a 4x4 matrix (its base centre on the surface it rests on) so it can sit tipped or toppled."""
import math
import random

from mathutils import Matrix, Vector

import fs_lib as F


def _m(loc, rz=0.0, rx=0.0, ry=0.0):
    return F.at(loc, rz, rx, ry)


def plate(loc, r=.12, rz=0.0, mat="ceramic", parent=None, mtx=None):
    m = mtx if mtx is not None else _m(loc, rz)
    return F.lathe("Plate", [(0, 0), (r * .55, 0), (r * .62, .006), (r, .018), (r - .006, .021), (r * .6, .010), (0, .010)],
                   mat, 20, parent, mtx=m)


def plate_stack(loc, n=3, r=.12, rz=0.0, parent=None):
    rng = random.Random(int(abs(loc[0]) * 1000 + abs(loc[1]) * 77))
    for k in range(n):
        plate((loc[0] + rng.uniform(-.006, .006), loc[1] + rng.uniform(-.006, .006), loc[2] + k * .011), r, rz + k * 9,
              parent=parent)


def bowl(loc, r=.08, h=.06, mat="ceramic", parent=None, mtx=None):
    m = mtx if mtx is not None else _m(loc)
    return F.lathe("Bowl", [(0, 0), (r * .5, 0), (r, h), (r - .006, h), (r * .47, .007), (0, .007)], mat, 18, parent, mtx=m)


def mug(loc, rz=0.0, mat="ceramic", toppled=False, parent=None):
    """A mug (r 4 cm, 9.5 cm tall) with a handle; toppled lies on its side."""
    r, h = .04, .095
    if toppled:
        m = _m((loc[0], loc[1], loc[2] + r), rz, 90, 0)
        m = m @ Matrix.Translation((0, 0, -h / 2))
    else:
        m = _m(loc, rz)
    F.lathe("Mug", [(0, 0), (r * .9, 0), (r, .006), (r, h), (r - .005, h), (r - .005, .012), (0, .012)], mat, 16, parent, mtx=m)
    F.tube("Mug_Handle", [m @ Vector(p) for p in ((r - .002, 0, .075), (r + .03, 0, .07), (r + .032, 0, .03),
                                                  (r - .002, 0, .025))], .007, mat, 6, parent)


def glass_tumbler(loc, parent=None):
    F.lathe("Tumbler", [(0, 0), (.032, 0), (.036, .11), (.033, .11), (.029, .006), (0, .006)], "glass", 14, parent,
            mtx=_m(loc))


def bottle(loc, rz=0.0, toppled=False, mat="glass", h=.28, parent=None):
    r = .036
    prof = [(0, 0), (r, 0), (r, h * .62), (r * .45, h * .8), (r * .35, h), (0, h)]
    if toppled:
        m = _m((loc[0], loc[1], loc[2] + r), rz, 0, 90)
    else:
        m = _m(loc, rz)
    return F.lathe("Bottle", prof, mat, 12, parent, mtx=m)


def tin(loc, r=.038, h=.11, mat="tin", parent=None, mtx=None):
    m = mtx if mtx is not None else _m(loc)
    F.lathe("Tin", [(0, 0), (r - .003, 0), (r, .004), (r, h - .004), (r - .003, h), (0, h)], mat, 14, parent, mtx=m)


def jar(loc, r=.045, h=.13, parent=None):
    F.lathe("Jar", [(0, 0), (r, 0), (r, h * .85), (r * .8, h * .9), (r * .8, h), (0, h)], "glass", 14, parent, mtx=_m(loc))
    F.lathe("Jar_Lid", [(0, 0), (r * .82, 0), (r * .84, .018), (0, .018)], "accent", 14, parent,
            mtx=_m((loc[0], loc[1], loc[2] + h)))


def box_pack(loc, size, rz=0.0, mat="cardboard", tilt=0.0, parent=None):
    """A cereal box / food carton."""
    sx, sy, sz = size
    m = _m(loc, rz) @ Matrix.Rotation(math.radians(tilt), 4, "Y") @ Matrix.Translation((0, 0, sz / 2))
    return F.ob_box("Carton", size, m, mat, .004, parent=parent)


def saucepan(loc, r=.09, h=.09, rz=0.0, lid=True, parent=None, mat="pan"):
    m = _m(loc, rz)
    F.lathe("Pan", [(0, 0), (r - .006, 0), (r, .008), (r, h), (r - .004, h), (r - .004, .006), (0, .006)], mat, 16, parent, mtx=m)
    F.ob_box("Pan_Handle", (.17, .022, .016), m @ Matrix.Translation((r + .085, 0, h - .02)), "dark", .006, parent=parent)
    if lid:
        F.lathe("Pan_Lid", [(0, 0), (r + .004, 0), (r * .7, .02), (.012, .028), (.012, .045), (0, .045)], mat, 16, parent,
                mtx=m @ Matrix.Translation((0, 0, h)))


def frying_pan(loc, r=.13, rz=0.0, parent=None):
    m = _m(loc, rz)
    F.lathe("Frypan", [(0, 0), (r - .02, 0), (r, .045), (r - .005, .045), (r - .024, .006), (0, .006)], "grate", 20, parent, mtx=m)
    F.ob_box("Frypan_Handle", (.2, .028, .018), m @ Matrix.Translation((r + .095, 0, .04)) @
             Matrix.Rotation(math.radians(-8), 4, "Y"), "wood_dark", .007, parent=parent)


def kettle(loc, rz=0.0, parent=None, mat="appliance"):
    m = _m(loc, rz)
    F.lathe("Kettle", [(0, 0), (.085, 0), (.092, .03), (.088, .16), (.06, .2), (.03, .215), (0, .215)], mat, 18, parent, mtx=m)
    F.tube("Kettle_Handle", [m @ Vector(p) for p in ((-.05, 0, .2), (-.03, 0, .27), (.04, 0, .27), (.06, 0, .19))],
           .012, "dark", 6, parent)
    F.tube("Kettle_Spout", [m @ Vector(p) for p in ((.08, 0, .06), (.13, 0, .14), (.15, 0, .17))],
           [.022, .014, .012], mat, 8, parent)


def book(loc, size=(.16, .03, .23), rz=0.0, rx=0.0, ry=0.0, mat="book_a", parent=None, bevel=.003):
    sx, sy, sz = size
    m = _m(loc, rz, rx, ry) @ Matrix.Translation((0, 0, sz / 2))
    return F.ob_box("Book", size, m, mat, bevel, parent=parent)


def towel(x, y, z_top, w=.22, drop=.30, parent=None, mat="fab3"):
    """A tea towel hung over a bar or a drawer front: two hanging layers and a fold over the top."""
    F.bx("Towel_Fold", (x - w / 2, y - .012, z_top - .004), (x + w / 2, y + .012, z_top + .004), mat, .003, parent=parent)
    F.bx("Towel_Front", (x - w / 2, y - .012, z_top - drop), (x + w / 2, y - .006, z_top), mat, .002, parent=parent)
