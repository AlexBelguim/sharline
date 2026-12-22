"""What the upgraded frames (`frame_r6.py`, `frame_c3.py`) share: the white robot's body (`frame_a1.py`) with other plates on
it, and the port a pack is hung on (DIRECTION_LOG 82: "upgraded versions of the default").

The back is not part of these bodies: `port` gives every frame the same socket.
"""
import math

import frame_a1 as A
from frame_a1 import cut, fwd
from robot_lib import Frame, X, Y, Z, bolt, box, cyl, prism, tube

SKELETON = A.SKELETON
BAKE_SHIFT = A.BAKE_SHIFT
LOD1_TRIS = A.LOD1_TRIS
EMIT_STRENGTH = A.EMIT_STRENGTH
HERO = A.HERO
UV_WEIGHTS = A.UV_WEIGHTS
SOCKETS = {**A.SOCKETS, "Back": ("spine_03", (0.0, 0.115, 1.285))}  # the port's face, where a pack plugs in
# The dark plates take the painted marks as the ivory ones do: `plate_red` finds them by their red, so it never varies.
DARK = 0.070
PALETTE = dict(
    A.PALETTE,
    dark=dict(color=(DARK, 0.071, 0.078), rough=0.42, metal=0.25, wear=0.5, vary=0.0),
    lens=dict(color=(0.10, 0.62, 0.62), rough=0.15, metal=0.0, wear=0.0, vary=0.0, emit=(0.08, 0.95, 0.90)),
    stripe=dict(color=(0.80, 0.19, 0.015), rough=0.5, metal=0.0, wear=0.3, vary=0.0, pattern=1),
)


def look(**kw):
    return dict(A.LOOK, **{"plate_red": ((DARK - 0.002, DARK + 0.002), (0.5, 9.0)), **kw})


class Dress:
    """A kit whose parts change on the way in: `rule(bone, zone)` gives the zone to use, or None to leave the part out."""

    def __init__(self, k, rule):
        self.k, self.rule = k, rule

    def __getattr__(self, name):
        return getattr(self.k, name)

    def add(self, shape, bone, zone, *a, **kw):
        z = self.rule(bone, zone)
        return self.k.add(shape, bone, z, *a, **kw) if z else None

    def add_sym(self, shape, bone, zone, *a, **kw):
        z = self.rule(bone, zone)
        return self.k.add_sym(shape, bone, z, *a, **kw) if z else None


# The port: its middle on the back as (front, up), how far its face stands off the spine, and its lock ring's radius. Every frame
# has it in this place and size, so every pack fits every frame.
PORT_F, PORT_Z, PORT_R = -0.0900, 1.285, 0.058


def port(k):
    """The universal port on the back: a square steel plate with cut corners, a big twist-lock ring with four lugs round a
    contact face, a guide rail either side and two latches below."""
    b = "spine_03"
    P = Frame(fwd(0.0, PORT_F, PORT_Z), Y, X, Z)
    corner = [(-0.086, -0.062), (-0.062, -0.090), (0.062, -0.090), (0.086, -0.062), (0.086, 0.066), (0.062, 0.092), (-0.062, 0.092),
              (-0.086, 0.066)]
    base = prism(P, corner, -0.030, -0.002, bevel=0.003)
    k.add(cut(base, cyl(P, -0.012, 0.1, PORT_R + 0.004, 40)), b, "gunmetal", mirror=False)
    k.add(cyl(P, -0.028, -0.010, PORT_R + 0.006, 36), b, "graphite", mirror=False)
    ring = tube(P, -0.012, 0.006, PORT_R, PORT_R - 0.013, 48)
    for i in range(4):  # the bayonet's slots
        t = math.radians(45 + 90 * i)
        c = Frame(P.p(0.0, (PORT_R - 0.010) * math.cos(t), (PORT_R - 0.010) * math.sin(t)), Y,
                  X * math.cos(t) + Z * math.sin(t), Z * math.cos(t) - X * math.sin(t))
        ring = cut(ring, box(c, (0.004, 0.0, 0.0), (0.006, 0.008, 0.0095)))
    k.add(ring.bevel(0.0012, 1, 40.0), b, "steel", mirror=False)
    k.add(tube(P, -0.010, 0.0015, PORT_R - 0.016, PORT_R - 0.021, 40), b, "glow", mirror=False)
    k.add(cyl(P, -0.010, 0.0005, 0.033, 32, bevel=0.0015), b, "graphite", mirror=False)
    for i in range(6):  # contacts round a middle pin
        t = math.radians(60 * i)
        k.add(cyl(Frame(P.p(0.0, 0.021 * math.cos(t), 0.021 * math.sin(t)), Y, X, Z), 0.0, 0.0022, 0.0042, 10), b, "strap", lod1=False,
              mirror=False)
    k.add(cyl(P, 0.0, 0.0050, 0.0085, 16, bevel=0.0012), b, "steel", lod1=False, mirror=False)
    for sx in (1, -1):
        k.add(box(P, (0.002, sx * 0.0745, 0.002), (0.0055, 0.0045, 0.052), bevel=0.0014), b, "steel", mirror=False)
        k.add(box(P, (0.002, sx * 0.040, -0.0765), (0.0065, 0.0130, 0.0075), bevel=0.0014), b, "orange", mirror=False)
        for z in (-0.068, 0.072):
            k.add(bolt(P.p(-0.002, sx * 0.060, z), Y, r=0.0046, h=0.0022, n=6), b, "steel", lod1=False, mirror=False)
