"""The Caretakers' machines (HOUND, SKITTER), built in Blender for the game (DIRECTION_LOG 52; rebuilt 2026-12-21).

    blender -b --factory-startup --python-exit-code 1 -P assets/machines/build_machines.py [-- --no-render]

Writes `game/assets/models/machines/machines.glb` (one object per piece, named as `val_etf` `machines::model::Piece`
names them; one material per paint slot: bone, orange, graphite, rubber, sensor), `assets/machines/machines.blend`
and the sheets `art/mocks/machines/blender_<kind>.jpg`.

The game poses the pieces itself (`machines/view.rs`: the legs' IK, the head's turn, the pod's rise, the breaks), so
every piece is rigid, with its pivot at the origin, in the machines' design frame: x to the machine's right, y
forward, z up, metres. Pivots and sizes follow `game/assets/data/machines.ron` (a part's hit box is `at`, `half`):
a piece stays inside its box plus 8 cm (`Piece::footprint`; the game's tests check the GLB). A limb hangs from its
pivot down -z; its built length is the object's `len` property (the game stretches it to `anim.thigh_m`, `shin_m`).

Original designs: bone-white shells over a graphite frame, safety-orange service parts, one sensor light.
"""
import math
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[1]
sys.path.insert(0, str(REPO / "assets" / "characters" / "robots"))
import bmesh  # noqa: E402
import bpy  # noqa: E402
from mathutils import Vector  # noqa: E402

import robot_lib as R  # noqa: E402
from robot_lib import Frame, bolt, box, circle, crect, cyl, loft, prism, rod, sphere, tube  # noqa: E402

X, Y, Z = R.X, R.Y, R.Z
OUT = REPO / "game" / "assets" / "models" / "machines" / "machines.glb"
SHEETS = REPO / "art" / "mocks" / "machines"
ARGV = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []

# sRGB, as `machines::model::colour`
PAINTS = {
    "bone": ((226, 220, 204), 0.55, 0.0, None),
    "orange": ((238, 124, 46), 0.5, 0.0, None),
    "graphite": ((62, 66, 78), 0.5, 0.3, None),
    "rubber": ((40, 42, 50), 0.9, 0.0, None),
    "sensor": ((80, 230, 214), 0.2, 0.0, (0.1, 0.9, 0.8)),
}

# Lofts along the machine's length: sections in (x, up).
FY = Frame((0, 0, 0), Y, X, Z)
# Across the machine: sections in (forward, up).
FX = Frame((0, 0, 0), X, Y, Z)
# Upward: sections in (x, forward).
FZ = Frame((0, 0, 0), Z, X, Y)
# Down a limb: sections in (x, forward).
FD = Frame((0, 0, 0), -Z, X, Y)

PANEL = dict(min_area=0.004, w=0.006, d=0.002)
PANEL_S = dict(min_area=0.0016, w=0.004, d=0.0015)


class Piece:
    def __init__(self, name, length=None):
        self.name = name
        self.length = length
        self.parts = []

    def add(self, shape, paint):
        assert paint in PAINTS, paint
        self.parts.append((shape, paint))
        return shape

    def sym(self, shape, paint):
        self.add(shape, paint)
        self.add(shape.mirrored(), paint)


def ybox(x, y, z, hx, hy, hz, ch=0.0, bevel=0.0, panel=None):
    """A box centred (x, y, z) with half sizes; `ch` cuts the edges that run along y."""
    return box(FY, (y, x, z), (hy, hx, hz), ch=ch, bevel=bevel, panel=panel)


def xdrum(x0, x1, y, z, r, n=16, bevel=0.004):
    """A drum across the machine."""
    return cyl(Frame((0, y, z), X, Y, Z), x0, x1, r, n, bevel=bevel)


# ================================================================================================ HOUND
def hound_body():
    p = Piece("HoundBody")
    # the graphite frame: a spine box from the hips to the chest, a keel under it
    p.add(loft(FY, [(-0.42, crect(0.085, 0.06, 0.025, 0.0, 0.0)), (0.36, crect(0.1, 0.07, 0.03, 0.0, 0.0))],
               bevel=0.008), "graphite")
    # the deep chest: a bone shell, widest at the shoulders, its front sloping back to the neck
    chest = [(0.0, (0.185, 0.14, 0.05, 0.0, -0.005)), (0.14, (0.235, 0.175, 0.06, 0.0, -0.01)),
             (0.32, (0.215, 0.16, 0.06, 0.0, 0.0)), (0.44, (0.125, 0.1, 0.04, 0.0, 0.03))]
    p.add(loft(FY, [(a, crect(*s)) for a, s in chest], bevel=0.022, panel=PANEL), "bone")
    # the chest's graphite collar where the neck leaves it, and a grille under the chest
    p.add(loft(FY, [(0.43, crect(0.095, 0.08, 0.03, 0.0, 0.03)), (0.47, crect(0.08, 0.066, 0.026, 0.0, 0.034))],
               bevel=0.006), "graphite")
    p.add(ybox(0.0, 0.17, -0.172, 0.13, 0.12, 0.022, ch=0.01, bevel=0.004), "graphite")
    for i in range(5):
        p.add(ybox(0.0, 0.08 + i * 0.045, -0.197, 0.11, 0.008, 0.005, bevel=0.002), "rubber")
    # the orange service stripe down the chest's back, between the pod's ring and the neck
    p.add(ybox(0.0, 0.375, 0.158, 0.045, 0.05, 0.006, bevel=0.002), "orange")
    # the pod's turret seat and the battery's cradle
    p.add(cyl(Frame((0, 0.2, 0), Z, X, Y), 0.15, 0.185, 0.105, 18, bevel=0.004), "graphite")
    p.add(ybox(0.0, -0.22, 0.135, 0.11, 0.16, 0.022, ch=0.012, bevel=0.004), "graphite")
    # the narrow waist: a bellows of rubber ribs round the spine
    for i in range(5):
        y = -0.115 + i * 0.03
        p.add(loft(FY, [(y - 0.011, crect(0.108, 0.086, 0.036)), (y + 0.011, crect(0.108, 0.086, 0.036))],
                   bevel=0.005), "rubber")
    # the hips: a smaller bone shell, tapering to the tail
    hips = [(-0.47, (0.1, 0.075, 0.035, 0.0, 0.02)), (-0.38, (0.165, 0.12, 0.05, 0.0, 0.01)),
            (-0.22, (0.185, 0.135, 0.05, 0.0, 0.0)), (-0.15, (0.14, 0.1, 0.04, 0.0, 0.0))]
    p.add(loft(FY, [(a, crect(*s)) for a, s in hips], bevel=0.02, panel=PANEL), "bone")
    p.add(ybox(0.0, -0.3, 0.137, 0.035, 0.07, 0.005, bevel=0.002), "orange")
    # the tail stub: a short antenna mast with an orange tip
    p.add(rod((0, -0.455, 0.05), (0, -0.49, 0.1), 0.02, 10, bevel=0.003), "graphite")
    p.add(sphere((0, -0.493, 0.103), 0.018, 10, 6), "orange")
    # the four leg sockets: a graphite housing, a rubber drum the leg hangs from, an orange hub cap
    for sy in (0.36, -0.36):
        p.sym(xdrum(0.1, 0.215, sy, -0.04, 0.082, 18), "graphite")
        p.sym(xdrum(0.21, 0.262, sy, -0.04, 0.07, 18), "rubber")
        p.sym(xdrum(0.26, 0.272, sy, -0.04, 0.034, 12, bevel=0.002), "orange")
        for a in range(6):
            ang = a * math.pi / 3
            c = Vector((0.262, sy + 0.052 * math.cos(ang), -0.04 + 0.052 * math.sin(ang)))
            p.sym(bolt(c, X, 0.007, 0.004), "graphite")
    # side vents on the chest, service bolts, a lifting eye each side of the hips
    for i in range(3):
        p.sym(ybox(0.233, 0.1 + i * 0.04, 0.02, 0.004, 0.012, 0.035, bevel=0.002), "graphite")
    for y in (0.03, 0.3):
        p.sym(bolt((0.19, y, 0.165), Z, 0.008, 0.005), "graphite")
    p.sym(tube(Frame((0.15, -0.3, 0.128), Y, X, Z), -0.006, 0.006, 0.022, 0.012, 12), "graphite")
    return p


def hound_head():
    p = Piece("HoundHead")
    # the skull: a low wedge, wide at the back, its muzzle narrow and dropped
    skull = [(-0.13, (0.085, 0.07, 0.03, 0.0, 0.0)), (-0.04, (0.108, 0.082, 0.034, 0.0, 0.0)),
             (0.06, (0.1, 0.07, 0.03, 0.0, -0.008)), (0.15, (0.07, 0.042, 0.018, 0.0, -0.022))]
    p.add(loft(FY, [(a, crect(*s)) for a, s in skull], bevel=0.014, panel=PANEL_S), "bone")
    # the sensor bar across the face in a graphite brow housing
    p.add(ybox(0.0, 0.118, 0.012, 0.104, 0.03, 0.03, ch=0.01, bevel=0.004), "graphite")
    p.add(ybox(0.0, 0.147, 0.012, 0.09, 0.006, 0.014, bevel=0.002), "sensor")
    # the jaw: a graphite block with two rubber bumpers
    p.add(loft(FY, [(-0.06, crect(0.07, 0.022, 0.012, 0.0, -0.088)), (0.13, crect(0.052, 0.018, 0.01, 0.0, -0.078))],
               bevel=0.005), "graphite")
    p.sym(ybox(0.03, 0.14, -0.072, 0.014, 0.012, 0.012, bevel=0.004), "rubber")
    # the neck: a ribbed graphite trunk back into the chest's collar
    p.add(rod((0, -0.2, -0.038), (0, -0.1, -0.005), 0.058, 14, bevel=0.004), "graphite")
    for t in (0.25, 0.55, 0.85):
        c = Vector((0, -0.2, -0.038)).lerp(Vector((0, -0.1, -0.005)), t)
        d = (Vector((0, -0.1, -0.005)) - Vector((0, -0.2, -0.038))).normalized()
        p.add(rod(c - d * 0.009, c + d * 0.009, 0.068, 14, bevel=0.003), "rubber")
    # ear fins, swept back, and cheek hubs
    fin = [(-0.13, 0.06), (-0.02, 0.07), (-0.075, 0.145), (-0.125, 0.15)]
    for sx in (1, -1):
        p.add(prism(Frame((0.072 * sx, 0, 0), X, Y, Z), fin, -0.009, 0.009, bevel=0.004), "orange")
    p.sym(xdrum(0.1, 0.122, -0.03, 0.0, 0.03, 14, bevel=0.003), "graphite")
    p.sym(xdrum(0.12, 0.128, -0.03, 0.0, 0.014, 10, bevel=0.002), "orange")
    return p


def hound_battery():
    p = Piece("HoundBattery")
    # the cell: an orange block with chamfered shoulders in a graphite cradle, ribbed
    p.add(loft(FY, [(-0.15, crect(0.118, 0.05, 0.03, 0.0, -0.012)), (0.15, crect(0.118, 0.05, 0.03, 0.0, -0.012))],
               bevel=0.01, panel=PANEL_S), "orange")
    for y in (-0.105, 0.0, 0.105):
        p.add(loft(FY, [(y - 0.012, crect(0.124, 0.056, 0.032, 0.0, -0.012)),
                        (y + 0.012, crect(0.124, 0.056, 0.032, 0.0, -0.012))], bevel=0.003), "graphite")
    # end caps with a terminal each, a carry handle on top
    for sy in (1, -1):
        p.add(ybox(0.0, 0.158 * sy, -0.012, 0.1, 0.01, 0.04, ch=0.02, bevel=0.003), "graphite")
        p.add(cyl(Frame((0.05, 0, -0.012), Y * sy, X, Z), 0.166, 0.18, 0.016, 10, bevel=0.002), "bone")
    p.add(ybox(0.0, 0.0, 0.05, 0.07, 0.085, 0.012, ch=0.006, bevel=0.003), "graphite")
    for y in (-0.06, 0.06):
        p.add(rod((-0.04, y, 0.058), (-0.04, y, 0.082), 0.007, 8), "graphite")
    p.add(rod((-0.04, -0.066, 0.082), (-0.04, 0.066, 0.082), 0.008, 8, bevel=0.002), "rubber")
    # the whip antenna on a spring base
    p.add(cyl(Frame((0.075, -0.09, 0), Z, X, Y), 0.05, 0.085, 0.016, 10, bevel=0.003), "graphite")
    p.add(rod((0.075, -0.09, 0.08), (0.092, -0.135, 0.4), 0.006, 6), "graphite")
    p.add(sphere((0.093, -0.137, 0.41), 0.014, 8, 6), "orange")
    return p


def hound_pod():
    p = Piece("HoundPod")
    # the turret ring and its neck
    p.add(cyl(FZ, -0.085, -0.05, 0.098, 18, bevel=0.004), "graphite")
    p.add(cyl(FZ, -0.055, -0.03, 0.07, 14, bevel=0.003), "rubber")
    # the housing: a bone shell with a sloped front, a graphite cheek plate each side
    hs = [(-0.1, (0.09, 0.05, 0.022, 0.0, 0.01)), (0.02, (0.1, 0.055, 0.024, 0.0, 0.01)),
          (0.1, (0.088, 0.042, 0.02, 0.0, 0.0))]
    p.add(loft(FY, [(a, crect(*s)) for a, s in hs], bevel=0.01, panel=PANEL_S), "bone")
    p.sym(ybox(0.102, -0.01, 0.008, 0.005, 0.06, 0.03, ch=0.008, bevel=0.002), "graphite")
    p.add(ybox(0.0, -0.03, 0.066, 0.03, 0.05, 0.005, bevel=0.002), "orange")
    # twin barrels with shrouds and orange muzzle rings, a rangefinder lens between them
    for x in (-0.045, 0.045):
        B = Frame((x, 0, 0.0), Y, X, Z)
        p.add(cyl(B, 0.06, 0.135, 0.028, 12, bevel=0.003), "graphite")
        p.add(cyl(B, 0.13, 0.205, 0.017, 10, bevel=0.002), "graphite")
        p.add(tube(B, 0.185, 0.21, 0.025, 0.012, 12), "orange")
    p.add(cyl(Frame((0, 0, 0.034), Y, X, Z), 0.085, 0.108, 0.016, 12, bevel=0.002), "graphite")
    p.add(cyl(Frame((0, 0, 0.034), Y, X, Z), 0.106, 0.112, 0.011, 10), "sensor")
    # an ammunition drum at the back
    p.add(xdrum(-0.07, 0.07, -0.125, 0.012, 0.04, 14), "graphite")
    return p


def hound_thigh(l=0.27):
    p = Piece("HoundThigh", l)
    # the hip drum the body's socket holds, the thigh's bone shell, an orange service band, the knee
    p.add(xdrum(-0.062, 0.062, 0.0, 0.0, 0.056, 16), "rubber")
    sec = [(0.02, (0.046, 0.06, 0.02, 0.0, 0.0)), (0.1, (0.05, 0.068, 0.022, 0.0, -0.006)),
           (l - 0.05, (0.04, 0.05, 0.018, 0.0, 0.0))]
    p.add(loft(FD, [(a, crect(*s)) for a, s in sec], bevel=0.012, panel=PANEL_S), "bone")
    p.add(loft(FD, [(l * 0.44, crect(0.0495, 0.0655, 0.022, 0.0, -0.004)),
                    (l * 0.56, crect(0.047, 0.061, 0.021, 0.0, -0.003))]), "orange")
    p.add(xdrum(-0.052, 0.052, 0.0, -l, 0.042, 14), "rubber")
    p.add(xdrum(-0.057, 0.057, 0.0, -l, 0.02, 10, bevel=0.002), "graphite")
    # the actuator along the back of the thigh
    p.add(rod((0, -0.058, -0.05), (0, -0.05, -l + 0.07), 0.016, 8, bevel=0.002), "graphite")
    p.add(rod((0, -0.054, -l * 0.5), (0, -0.046, -l + 0.03), 0.009, 8), "bone")
    return p


def hound_shin(l=0.27):
    p = Piece("HoundShin", l)
    # a graphite strut, a bone shin guard in front, a piston behind, the padded foot
    p.add(loft(FD, [(0.02, crect(0.03, 0.036, 0.012)), (l - 0.06, crect(0.024, 0.028, 0.01))], bevel=0.006),
          "graphite")
    p.add(loft(FD, [(0.05, crect(0.036, 0.012, 0.008, 0.0, 0.034)), (l - 0.1, crect(0.028, 0.01, 0.006, 0.0, 0.028))],
               bevel=0.005), "bone")
    p.add(rod((0, -0.04, -0.035), (0, -0.034, -l * 0.62), 0.012, 8, bevel=0.002), "bone")
    p.add(rod((0, -0.036, -l * 0.5), (0, -0.03, -l + 0.07), 0.007, 6), "graphite")
    # the ankle and the foot: a rubber pad with a toe, an orange wear ring
    p.add(xdrum(-0.036, 0.036, 0.0, -l + 0.062, 0.026, 12, bevel=0.003), "graphite")
    p.add(cyl(FD, l - 0.058, l - 0.02, 0.04, 14, rb=0.058, bevel=0.004), "rubber")
    p.add(cyl(FD, l - 0.02, l, 0.058, 14, rb=0.052, bevel=0.004), "rubber")
    p.add(tube(FD, l - 0.064, l - 0.054, 0.043, 0.026, 14), "orange")
    return p


# ================================================================================================ SKITTER
def skitter_body():
    p = Piece("SkitterBody")
    # the seed pod: a graphite hull, pointed at the tail, blunt at the lamp
    hull = [(-0.2, 0.03, 0.03), (-0.14, 0.095, 0.075), (-0.02, 0.135, 0.1), (0.09, 0.115, 0.085), (0.16, 0.06, 0.05)]
    p.add(loft(FY, [(y, circle(rx, 12, 0.0, 0.0, rz, math.pi / 12)) for y, rx, rz in hull], bevel=0.0), "graphite")
    # the bone carapace: three overlapping plates over the back
    for y, w, lz in ((-0.11, 0.1, 0.07), (-0.01, 0.125, 0.09), (0.085, 0.1, 0.075)):
        p.add(sphere((0, y, 0.03), 1.0, 14, 8, scale=(w, 0.07, lz)), "bone")
    # blunt spikes along the back
    for x, y in ((0.0, -0.12), (-0.055, -0.03), (0.055, -0.03), (0.0, 0.035), (-0.06, 0.09), (0.06, 0.09)):
        base = Vector((x, y, 0.085))
        tip = Vector((x * 1.5, y - 0.01, 0.19))
        a = (tip - base).normalized()
        b = (Y - a * Y.dot(a)).normalized()
        p.add(cyl(Frame(base, a, b, a.cross(b)), 0.0, (tip - base).length, 0.024, 8, rb=0.007, bevel=0.002), "bone")
    # the orange belly plate (its charge), ribbed
    p.add(ybox(0.0, -0.01, -0.105, 0.07, 0.09, 0.02, ch=0.012, bevel=0.004), "orange")
    for y in (-0.06, -0.01, 0.04):
        p.add(ybox(0.0, y, -0.128, 0.06, 0.008, 0.004, bevel=0.0015), "graphite")
    # the lamp at the front in a graphite ring, two feelers
    L = Frame((0, 0, 0.012), Y, X, Z)
    p.add(tube(L, 0.14, 0.19, 0.046, 0.032, 14), "graphite")
    p.add(cyl(L, 0.15, 0.184, 0.033, 12, bevel=0.003), "sensor")
    p.sym(rod((0.04, 0.15, 0.05), (0.075, 0.235, 0.085), 0.005, 6), "graphite")
    p.sym(sphere((0.076, 0.238, 0.087), 0.01, 8, 6), "orange")
    # the six leg sockets
    for y in (0.09, 0.0, -0.09):
        x0 = 0.1 if y else 0.12
        p.sym(xdrum(x0 - 0.03, x0 + 0.035, y, -0.02, 0.03, 10, bevel=0.003), "rubber")
    return p


def skitter_thigh(l=0.13):
    p = Piece("SkitterThigh", l)
    p.add(sphere((0, 0, 0), 0.026, 10, 6), "rubber")
    p.add(loft(FD, [(0.0, crect(0.016, 0.02, 0.007)), (l, crect(0.013, 0.016, 0.006))], bevel=0.004), "graphite")
    p.add(rod((0, -0.02, -0.02), (0, -0.016, -l + 0.02), 0.005, 6), "bone")
    p.add(xdrum(-0.022, 0.022, 0.0, -l, 0.02, 10, bevel=0.003), "orange")
    return p


def skitter_shin(l=0.15):
    p = Piece("SkitterShin", l)
    # a bone blade that tapers to an orange spike
    p.add(loft(FD, [(0.005, crect(0.012, 0.022, 0.006)), (l * 0.45, crect(0.011, 0.018, 0.005, 0.0, 0.004)),
                    (l - 0.035, crect(0.007, 0.009, 0.003))], bevel=0.003), "bone")
    p.add(cyl(FD, l - 0.04, l, 0.013, 8, rb=0.002), "orange")
    return p


PIECES = [hound_body, hound_head, hound_battery, hound_pod, hound_thigh, hound_shin, skitter_body, skitter_thigh,
          skitter_shin]


# ================================================================================================ meshes
def material(name):
    rgb, rough, metal, emit = PAINTS[name]
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    P = next(n for n in m.node_tree.nodes if n.type == "BSDF_PRINCIPLED")
    lin = [((c / 255) / 12.92 if c / 255 <= 0.04045 else ((c / 255 + 0.055) / 1.055) ** 2.4) for c in rgb]
    P.inputs["Base Color"].default_value = (*lin, 1.0)
    P.inputs["Roughness"].default_value = rough
    P.inputs["Metallic"].default_value = metal
    if emit:
        P.inputs["Emission Color"].default_value = (*emit, 1.0)
        P.inputs["Emission Strength"].default_value = 4.0
    return m


def mesh_object(piece, mats):
    bm = bmesh.new()
    used = []
    for shape, paint in piece.parts:
        if paint not in used:
            used.append(paint)
        verts, faces, _ = shape.data()
        vs = [bm.verts.new(v) for v in verts]
        for f in faces:
            try:
                face = bm.faces.new([vs[i] for i in f])
            except ValueError:
                continue
            face.material_index = used.index(paint)
    bmesh.ops.triangulate(bm, faces=bm.faces[:], quad_method="BEAUTY", ngon_method="BEAUTY")
    me = bpy.data.meshes.new(piece.name)
    bm.to_mesh(me)
    bm.free()
    for paint in used:
        me.materials.append(mats[paint])
    ob = bpy.data.objects.new(piece.name, me)
    bpy.context.scene.collection.objects.link(ob)
    if piece.length is not None:
        ob["len"] = float(piece.length)
    R.normals(ob, 42.0)
    return ob


def bounds(ob):
    xs = [v.co for v in ob.data.vertices]
    lo = Vector((min(v.x for v in xs), min(v.y for v in xs), min(v.z for v in xs)))
    hi = Vector((max(v.x for v in xs), max(v.y for v in xs), max(v.z for v in xs)))
    return lo, hi


def export(objs):
    OUT.parent.mkdir(parents=True, exist_ok=True)
    for o in bpy.context.view_layer.objects:
        o.select_set(o in objs)
    bpy.context.view_layer.objects.active = objs[0]
    props = {p.identifier for p in bpy.ops.export_scene.gltf.get_rna_type().properties}
    want = dict(
        filepath=str(OUT), export_format="GLB", use_selection=True, export_yup=True, export_apply=True,
        export_texcoords=False, export_normals=True, export_tangents=False, export_materials="EXPORT",
        export_animations=False, export_skins=False, export_morph=False, export_extras=True, export_cameras=False,
        export_lights=False, export_vertex_color="NONE",
    )
    bpy.ops.export_scene.gltf(**{k: v for k, v in want.items() if k in props})
    R.log("exported", OUT, f"{OUT.stat().st_size / 1e3:.0f} kB")


# ================================================================================================ the sheets
def copy_at(ob, loc, rot=(0, 0, 0), scale_z=1.0):
    c = bpy.data.objects.new(ob.name + "_shown", ob.data)
    c.location = loc
    c.rotation_euler = rot
    c.scale = (1, 1, scale_z)
    bpy.context.scene.collection.objects.link(c)
    return c


def limb(thigh, shin, hip, foot, lt, ls, bend):
    """A leg from `hip` to `foot` (two-bone, the knee toward `bend`), as the game poses it."""
    hip, foot = Vector(hip), Vector(foot)
    d = foot - hip
    dist = min(d.length, lt + ls - 1e-4)
    dn = d.normalized()
    a = (lt * lt - ls * ls + dist * dist) / (2 * dist)
    h = math.sqrt(max(lt * lt - a * a, 0.0))
    b = Vector(bend)
    b = (b - dn * b.dot(dn)).normalized()
    knee = hip + dn * a + b * h
    out = []
    for ob, p0, p1 in ((thigh, hip, knee), (shin, knee, hip + dn * dist)):
        down = (p1 - p0).normalized()
        zax = -down
        xax = (X - zax * X.dot(zax)).normalized()
        yax = zax.cross(xax)
        c = bpy.data.objects.new(ob.name + "_shown", ob.data)
        from mathutils import Matrix
        m = Matrix((xax, yax, zax)).transposed().to_4x4()
        m.translation = p0
        c.matrix_world = m
        bpy.context.scene.collection.objects.link(c)
        out.append(c)
    return out


def assemble_hound(obs, at):
    at = Vector(at)
    shown = [copy_at(obs["HoundBody"], at + Vector((0, 0, 0.5)))]
    shown.append(copy_at(obs["HoundHead"], at + Vector((0, 0.64, 0.58)), (0, 0, math.radians(-18))))
    shown.append(copy_at(obs["HoundBattery"], at + Vector((0, -0.22, 0.75))))
    shown.append(copy_at(obs["HoundPod"], at + Vector((0, 0.2, 0.76))))
    for sx in (-1, 1):
        for sy, bend in ((0.36, Y), (-0.36, -Y)):
            hip = at + Vector((0.22 * sx, sy, 0.46))
            foot = at + Vector((0.24 * sx, sy + (0.02 if sy > 0 else -0.04), 0.0))
            shown += limb(obs["HoundThigh"], obs["HoundShin"], hip, foot, 0.27, 0.27, bend)
    return shown


def assemble_skitter(obs, at):
    at = Vector(at)
    shown = [copy_at(obs["SkitterBody"], at + Vector((0, 0, 0.21)))]
    for sx in (-1, 1):
        for y, hx in ((0.12, 0.13), (0.0, 0.16), (-0.12, 0.13)):
            hip = at + Vector((hx * sx, y, 0.16))
            foot = at + Vector(((hx + 0.15) * sx, y * 1.7, 0.0))
            shown += limb(obs["SkitterThigh"], obs["SkitterShin"], hip, foot, 0.13, 0.15, Vector((sx, 0, 0.8)))
    return shown


def sheets(obs):
    import os
    os.environ["VALETF_RENDER_CPU"] = "1"
    R.studio()
    for o in obs.values():
        o.hide_render = True
    SHEETS.mkdir(parents=True, exist_ok=True)
    tmp = Path(os.environ.get("VALETF_ROBOT_WORK") or (HERE / "_work")) / "machines"
    tmp.mkdir(parents=True, exist_ok=True)
    for name, build, centre, height in (("hound", assemble_hound, (0, 0.1, 0.5), 1.45),
                                        ("skitter", assemble_skitter, (0, 0, 0.16), 0.75)):
        shown = build(obs, (0, 0, 0))
        tiles = []
        for v, d in (("front34", (0.75, 1, 0.32)), ("side", (1, 0.04, 0.12)), ("back34", (-0.7, -1, 0.4))):
            tiles.append(R.shoot(tmp / f"{name}_{v}.png", d, centre, height, res=(1000, 760), lens=70, samples=48))
        R.sheet(tiles, SHEETS / f"blender_{name}.jpg", cols=3)
        for o in shown:
            bpy.data.objects.remove(o)


def main():
    for o in list(bpy.data.objects):
        bpy.data.objects.remove(o)
    mats = {n: material(n) for n in PAINTS}
    obs = {}
    for build in PIECES:
        piece = build()
        ob = mesh_object(piece, mats)
        lo, hi = bounds(ob)
        R.log(piece.name, len(ob.data.polygons), "tris, x", round(lo.x, 3), round(hi.x, 3), "y", round(lo.y, 3),
              round(hi.y, 3), "z", round(lo.z, 3), round(hi.z, 3))
        obs[piece.name] = ob
    export(list(obs.values()))
    bpy.ops.wm.save_as_mainfile(filepath=str(HERE / "machines.blend"), compress=True)
    if "--no-render" not in ARGV:
        sheets(obs)


main()
