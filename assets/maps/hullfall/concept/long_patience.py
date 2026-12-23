"""LONG PATIENCE, rough model: a passenger ship in the hive ship's long smooth family that cannot fold space, so she has
real drives between her tail blades. Whole, and as she lies in HULLFALL's scar. A look to approve, not a game asset.

blender -b --factory-startup --python-exit-code 1 -P long_patience.py -- <outdir> [shot ...]
x is her length (0 the blade tips, 480 the nose), in units of 4/3 m; in the wreck x is the scar's own s, y its t, z up."""
import bpy, math, sys, os, random
from mathutils import Vector, Matrix, noise
args = sys.argv[sys.argv.index("--") + 1:]; OUT = args[0]; WANT = args[1:]
L, TOP, LOW, BEAM = 480., 34., 20., 36.                 # model units: SC metres each, so she is 640 m long, 96 m wide and 74 m high
SC = 4 / 3
KT = [(0, .06), (.1, .15), (.3, .34), (.5, .56), (.7, .85), (.83, 1), (.92, .9), (.97, .62), (.99, .34), (1, 0)]
KB = [(0, .26), (.1, .42), (.3, .56), (.5, .73), (.7, .93), (.83, 1), (.92, .88), (.97, .6), (.99, .34), (1, 0)]
KG = [(0, 6.5), (.12, 6.5), (.22, 5.), (.36, 1.4), (.5, .9), (1, .7)]
def key(K, u):
    u = min(max(u, 0), 1); n = len(K)
    for i in range(n - 1):
        (a, p), (b, q) = K[i], K[i + 1]
        if u <= b:
            t = (u - a) / (b - a); sl = lambda j: (K[min(j + 1, n - 1)][1] - K[max(j - 1, 0)][1]) / (K[min(j + 1, n - 1)][0] - K[max(j - 1, 0)][0])
            m0, m1 = sl(i) * (b - a), sl(i + 1) * (b - a)
            return max(0, (2*t**3 - 3*t*t + 1) * p + (t**3 - 2*t*t + t) * m0 + (3*t*t - 2*t**3) * q + (t**3 - t*t) * m1)
def ends(K, u):
    """The key curve, with a true round nose."""
    return key(K, u) if u < .93 else key(K, .93) * math.sqrt(max(0, 1 - ((u - .93) / .07) ** 2)) ** .9
def skin(x, a, up, k=1.):
    """A point of the upper or lower shell at angle a (0 one side, pi the other)."""
    u = x / L; c, s = math.cos(a), max(math.sin(a), 0); b = BEAM * ends(KB, u) * k; h = (TOP if up else LOW) * ends(KT, u) * k
    y = b * math.copysign(abs(c) ** .82, c); z = h * s ** .92
    g = key(KG, u); return Vector((x, y, g + z if up else -g - z))
def nz(*p): return noise.noise(Vector(p))
def mat(n, col, rough=.55, metal=0, emit=None, est=0, kind=None):
    m = bpy.data.materials.new(n); m.use_nodes = True; T = m.node_tree; N = T.nodes; P = next(q for q in N if q.type == "BSDF_PRINCIPLED")
    P.inputs["Base Color"].default_value = (*col, 1); P.inputs["Roughness"].default_value = rough; P.inputs["Metallic"].default_value = metal
    if emit: P.inputs["Emission Color"].default_value = (*emit, 1); P.inputs["Emission Strength"].default_value = est
    if kind:
        ln = T.links.new; t = N.new("ShaderNodeTexNoise"); t.inputs["Scale"].default_value = .12 if kind == "ground" else .06; t.inputs["Detail"].default_value = 8
        g = N.new("ShaderNodeNewGeometry") ; ln(g.outputs["Position"], t.inputs["Vector"])
        mx = N.new("ShaderNodeMixRGB"); mx.blend_type = "MULTIPLY"; mx.inputs[0].default_value = .55 if kind == "ground" else .22; mx.inputs[1].default_value = (*col, 1); ln(t.outputs["Fac"], mx.inputs[2]); last = mx
        if kind == "skin":
            uv = N.new("ShaderNodeUVMap"); br = N.new("ShaderNodeTexBrick"); ln(uv.outputs[0], br.inputs["Vector"]); br.inputs["Scale"].default_value = 1; br.inputs["Brick Width"].default_value = 12; br.inputs["Row Height"].default_value = 5; br.inputs["Mortar Size"].default_value = .07
            for i, v in ((1, 1.), (2, .95), (3, .42)): br.inputs[i].default_value = (v, v, v, 1)
            m2 = N.new("ShaderNodeMixRGB"); m2.blend_type = "MULTIPLY"; m2.inputs[0].default_value = 1; ln(mx.outputs[0], m2.inputs[1]); ln(br.outputs[0], m2.inputs[2])
            at = N.new("ShaderNodeVertexColor"); at.layer_name = "burn"; m3 = N.new("ShaderNodeMixRGB"); ln(at.outputs[0], m3.inputs[0]); ln(m2.outputs[0], m3.inputs[1]); m3.inputs[2].default_value = (.035, .03, .032, 1); last = m3
        ln(last.outputs[0], P.inputs["Base Color"])
    return m
h = lambda s: tuple(((int(s[i:i+2], 16) / 255) ** 2.2) for i in (0, 2, 4))
M = dict(up=mat("up", h("ece4d6"), .38, kind="skin"), low=mat("low", h("9d95bd"), .42, kind="skin"), rib=mat("rib", h("5b5a6b"), .5, .6), deck=mat("deck", h("b8a78e"), .8), wall=mat("wall", h("e3d2b4"), .8), teal=mat("teal", h("2a8f8a"), .6),
    orange=mat("orange", h("ee6a2c"), .5), glow=mat("glow", h("30d8c0"), .3, 0, h("38e8cc"), 3.), dead=mat("dead", h("14474b"), .12), dark=mat("dark", h("23232d"), .45, .7), bell=mat("bell", h("4a4652"), .35, .9), hot=mat("hot", h("ff7a2a"), .5, 0, h("ff6a20"), 9),
    earth=mat("earth", h("94643e"), 1, kind="ground"), grass=mat("grass", h("6d9a4c"), 1, kind="ground"), ash=mat("ash", h("77706c"), 1, kind="ground"), rock=mat("rock", h("8d8894"), 1, kind="ground"), water=mat("water", h("2c94a4"), .1), pine=mat("pine", h("2d6650"), 1), pine2=mat("pine2", h("47804c"), 1), trunk=mat("trunk", h("4c3a33"), 1), char=mat("char", h("2a2626"), 1), rig=mat("rig", h("e2a62e"), .5))
def mesh(name, V, F, ms, mi=None, par=None, smooth=False):
    me = bpy.data.meshes.new(name); me.from_pydata([tuple(v) for v in V], [], F); [me.materials.append(M[k]) for k in ms]
    if mi: me.polygons.foreach_set("material_index", mi)
    if smooth: me.polygons.foreach_set("use_smooth", [True] * len(F))
    me.update(); o = bpy.data.objects.new(name, me); bpy.context.scene.collection.objects.link(o); o.parent = par; return o
class Boxes:
    def __init__(s): s.V, s.F, s.I = [], [], []
    def quad(s, c, i, solid=True):
        n = len(s.V); s.V += c; s.F += [(0, 3, 2, 1), (4, 5, 6, 7), (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7)] if False else [tuple(n + j for j in f) for f in ((0, 3, 2, 1), (4, 5, 6, 7), (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7))]; s.I += [i] * 6
    def box(s, a, b, i): s.quad([Vector(p) for p in ((a[0], a[1], a[2]), (b[0], a[1], a[2]), (b[0], b[1], a[2]), (a[0], b[1], a[2]), (a[0], a[1], b[2]), (b[0], a[1], b[2]), (b[0], b[1], b[2]), (a[0], b[1], b[2]))], i)
    def beam(s, p, q, r, i):
        p, q = Vector(p), Vector(q); d = (q - p).normalized(); a = d.cross(Vector((0, 0, 1)) if abs(d.z) < .9 else Vector((0, 1, 0))).normalized() * r; b = d.cross(a)
        s.quad([p - a - b, p + a - b, p + a + b, p - a + b, q - a - b, q + a - b, q + a + b, q - a + b], i)
def piece(name, x0, x1, par, torn=(True, True), gone=lambda x, a, up: False, seed=0., lit=True, only=None, insides=True, half=False):
    """The ship from x0 to x1. Torn ends are ragged; `gone` strips plates and leaves the frames and decks behind them."""
    NA = 64; st = 2.; n = int(round((x1 - x0) / st))
    def end(a, up, hi): return 5.5 + 9 * nz(a * 1.6, 3.1 * up + seed, 7 * hi) + 4 * nz(a * 7, seed, 5 * hi + up)
    for up in (True, False):
        if only is not None and up != only: continue
        V, F, uv, bn = [], [], [], []; GL = []
        ls = [(end(math.pi * j / NA, up, 0) if torn[0] else 0, end(math.pi * j / NA, up, 1) if torn[1] else 0) for j in range(NA + 1)]
        xs = lambda i, j: min(max(x0 + i * st, x0 + max(ls[j][0], 0)), x1 - max(ls[j][1], 0))
        for i in range(n + 1):
            for j in range(NA + 1):
                x = xs(i, j); V.append(skin(x, math.pi * j / NA, up)); d = min(x - x0 if torn[0] else 99, x1 - x if torn[1] else 99)
                bn.append(min(max((24 - d) / 22 + 1.1 * nz(x * .05, j * .16, seed + up), 0), 1) if d < 60 else 0)
        for i in range(n):
            for j in range(NA):
                xa, xb = xs(i, j), xs(i + 1, j); xm = x0 + (i + .5) * st
                if (xb - xa < .05 and xs(i + 1, j + 1) - xs(i, j + 1) < .05) or gone(xm, math.pi * (j + .5) / NA, up): continue
                if up and 453 < xm < 473 and .3 < math.pi * (j + .5) / NA < math.pi - .3: GL.append((xm, j)); continue
                q = (i * (NA + 1) + j, (i + 1) * (NA + 1) + j, (i + 1) * (NA + 1) + j + 1, i * (NA + 1) + j + 1); F.append(q[::-1] if up else q)
        o = mesh(f"{name}_{'up' if up else 'low'}", V, F, ["up" if up else "low", "rib"], None, par, True); me = o.data
        ul = me.uv_layers.new(); ca = me.color_attributes.new("burn", "FLOAT_COLOR", "POINT")
        for v, b in enumerate(bn): ca.data[v].color = (b, b, b, 1)
        for l in me.loops:
            v = V[l.vertex_index]; ul.data[l.index].uv = (v.x, math.atan2(abs(v.z), v.y) * 26)
        s = o.modifiers.new("t", "SOLIDIFY"); s.thickness = .7; s.offset = -1; s.material_offset_rim = 1
        if GL:                                                                                                     # the cockpit's glass
            GV, GF = [], []
            for xm, j in GL:
                c = [skin(xx, math.pi * jj / NA, True, .99) for xx, jj in ((xm - 1, j), (xm + 1, j), (xm + 1, j + 1), (xm - 1, j + 1))]; n0 = len(GV); GV += c; GF.append((n0 + 3, n0 + 2, n0 + 1, n0))
            mesh("cockpit_glass", GV, GF, ["dead"], None, par); bb = Boxes()
            for k in range(1, 9):
                for xx in range(453, 473, 2): a = .3 + (math.pi - .6) * k / 9; (not half or a < 1.57) and bb.beam(skin(xx, a, True, .995), skin(xx + 2, a, True, .995), .22, 0)
            mesh("mullions", bb.V, bb.F, ["rib"], bb.I, par)
    B = Boxes(); ms = ["rib", "deck", "wall", "teal", "orange", "glow" if lit else "dead", "dark"]
    for up in (True, False):                                                                                   # frames, windows
        if only is not None and up != only: continue
        x = x0 + 1.5
        while x < min(x1 - .5, 464):
            for j in range(0, 20 if half else 40):
                a, b = math.pi * j / 40, math.pi * (j + 1) / 40
                ed = min(x - x0 if torn[0] else 99, x1 - x if torn[1] else 99)
                if x < 130 and ed > 9 and not gone(x, a, up): continue                                        # the blades are thinner than a frame
                if ed < 7 and nz(a * 2.2, x, seed + 9) < -.12: continue
                p, q = skin(x, a, up, .955), skin(x, b, up, .955)
                if (p - q).length > .05: B.beam(p, q, .38, 0)
            x += 6
        for a0, w in ((.44, 1.), (.68, 1.), (.95, .9)) if up else ((.5, .7),):
            for sd in ((0,) if half else (0, 1)):
                x = math.ceil(max(x0, 150) / 5) * 5 + 1.
                while x < min(x1, 452) - 3:
                    a = math.pi - a0 if sd else a0; e = (x - x0 if torn[0] else 99, x1 - x if torn[1] else 99); hi = (TOP if up else LOW) * key(KT, x / L)
                    if min(e) > 15 and hi > 11 and not gone(x, a, up) and not gone(x + 3, a, up) and (up or int(x / 5) % 3 == 0):
                        da = w * .9 / max(hi, 8); k = 1.004
                        c = [skin(x, a - da, up, k), skin(x + 3.4, a - da, up, k), skin(x + 3.4, a + da, up, k), skin(x, a + da, up, k)]; c2 = [skin(p.x, aa, up, .985) for p, aa in zip(c, (a - da, a - da, a + da, a + da))]
                        B.quad(c2 + c, 5 if (lit and nz(x, a0 * 9, 2) > -.25) else 6)
                    x += 5
    if insides and only is None:
        z = -LOW + 2.5
        while z < TOP - 3:                                                                                         # decks and the cabins between them
            dz = 3.45; yy = -BEAM + 1
            while yy < BEAM:
                e0 = x0 + (3 + 10 * abs(nz(yy * .15, z, seed)) + 2 * nz(yy, z, seed) if torn[0] else 1); e1 = x1 - (3 + 10 * abs(nz(yy * .15, z, seed + 4)) + 2 * nz(yy, z, seed + 4) if torn[1] else 1)
                def fits(x, m=1.2):
                    u = x / L; g = key(KG, u); b = BEAM * key(KB, u) * .95; hh = (TOP if z + dz > 0 else LOW) * key(KT, u) * .95
                    zz = max(abs(z), abs(z + (dz if m > 1 else 0))) - g; return hh > 1 and (max(abs(yy), abs(yy + 2)) / b) ** 2.3 + (max(zz, 0) / hh) ** 2.2 < 1 and not (u < .3 and abs(z) < g + 3)
                run = None; x = e0
                while x <= e1 + .01:
                    ok = fits(x, 0) and x < e1 - .1
                    if ok and run is None: run = x
                    if not ok and run is not None:
                        if x - run > 1.5: B.box((run, yy, z - .35), (x, yy + 2, z), 1)
                        run = None
                    x += 2
                if int((yy + BEAM - 1) / 2) % 3 == 0:
                    for xa in (e0 + 1.5, e1 - 10.5):
                        if all(fits(xa + q) for q in (0, 9)): B.box((xa, yy, z), (xa + 9, yy + .25, z + dz - .4), 3 if z < 0 else 2)
                if (xa := e0 + 5) and all(fits(xa + q) for q in (0, 2)): B.box((xa, yy, z), (xa + .25, yy + (2 if int(yy) % 3 else .7), z + dz - .4), 2)
                if (xa := e1 - 5) and all(fits(xa + q) for q in (0, 2)): B.box((xa, yy, z), (xa + .25, yy + (2 if int(yy) % 3 else .7), z + dz - .4), 2 if nz(yy, z, 1) > -.2 else 4)
                yy += 2
            z += dz
    x = max(x0 + (7 if torn[0] else 0), 60)                                                                           # the glazed promenade in the seam
    while x < min(x1 - (7 if torn[1] else 0), 474) and only is None:
        for sd in ((1,) if half else (-1, 1)):
            b0, b1 = BEAM * key(KB, x / L) * .97, BEAM * key(KB, (x + 4) / L) * .97; g0, g1 = key(KG, x / L), key(KG, (x + 4) / L); t = .4
            if x > 125: B.quad([Vector(p) for p in ((x, sd * b0, -g0), (x + 4, sd * b1, -g1), (x + 4, sd * (b1 - t), -g1), (x, sd * (b0 - t), -g0), (x, sd * b0, g0), (x + 4, sd * b1, g1), (x + 4, sd * (b1 - t), g1), (x, sd * (b0 - t), g0))], 5)
        x += 4
    if x0 < 60 and only is None:                                                                                      # the drives she needs because she cannot fold
        B.box((62, -13, -7), (min(x1, 100) - 6, 13, 7), 6); [B.box((66 + 5 * i, -13.6, -5.5), (68.5 + 5 * i, 13.6, 5.5), 4 if i % 3 == 1 else 0) for i in range(5)]
        for y in (-9.2, 0, 9.2):
            VV, FF = [], []; prof = [(63, 1.6), (60, 1.5), (57, 2.6), (52, 3.6), (45, 4.3), (45, 4.0), (52, 3.3), (57, 2.2), (59, 1.2), (59, 0)]
            for px, r in prof: VV += [Vector((px, y + r * math.cos(t * math.pi / 14), r * math.sin(t * math.pi / 14))) for t in range(28)]
            for i in range(len(prof) - 1): FF += [(i * 28 + t, i * 28 + (t + 1) % 28, (i + 1) * 28 + (t + 1) % 28, (i + 1) * 28 + t) for t in range(28)]
            mesh("bell", VV, FF, ["bell", "hot" if lit else "dark"], [1 if f // 28 >= 6 else 0 for f in range(len(FF))], par, True)
        for sd in (-1, 1):
            for i in range(4): B.quad([Vector(p) for p in ((66 + i * 7, sd * 13, -.3), (71 + i * 7, sd * 13, -.3), (67 + i * 7, sd * 27, -.3), (62 + i * 7, sd * 27, -.3), (66 + i * 7, sd * 13, .3), (71 + i * 7, sd * 13, .3), (67 + i * 7, sd * 27, .3), (62 + i * 7, sd * 27, .3))], 3)
    mesh(name + "_in", B.V, B.F, ms, B.I, par)
def wid(x, z):
    """Her half width inside at height z."""
    u = x / L; g = key(KG, u); f = max(abs(z) - g, 0) / max((TOP if z > 0 else LOW) * ends(KT, u) * .93, .01)
    return 0 if f >= 1 else BEAM * ends(KB, u) * .93 * math.cos(math.asin(f ** (1 / .92))) ** .82
def cutaway(par):
    """Her far half with the rooms in it."""
    piece("cut", 0, 480, par, (False, False), lambda x, a, up: a > math.pi / 2, 0., True, None, False, True); B = Boxes(); ms = ["rib", "deck", "wall", "teal", "orange", "glow", "dark", "rig", "low"]; R = random.Random(2)
    def floor(x0, x1, z, i=1, y0=0., t=.3):
        x = x0
        while x < x1 - .1:
            w = min(wid(x, z), wid(x + 2, z), wid(x, z - t))
            if w > y0 + .5: B.box((x, y0, z - t), (x + 2, w, z), i)
            x += 2
    def wall(x, z0, z1, i=2):
        z = z0
        while z < z1 - .1:
            w = min(wid(x, z), wid(x, min(z + 1, z1)));
            if w > .5: B.box((x, 0, z), (x + .3, w, min(z + 1, z1)), i)
            z += 1
    man = lambda x, y, z: B.box((x - .2, y - .2, z), (x + .2, y + .2, z + 1.35), 4)
    DZ = 3.45
    def cabins(x0, x1, z0, up=True):
        z = z0
        while (z < TOP if up else z > -LOW):
            if wid((x0 + x1) / 2, z + DZ if up else z) > 5:
                floor(x0, x1, z); x = x0
                while x <= x1:
                    y = 1.
                    w = min(wid(x, z + .2), wid(x, z + DZ - .4))
                    if w > 6: B.box((x, 4, z), (x + .2, w - .3, z + DZ - .3), 2)
                    if w > 6 and x < x1 - 3: B.box((x, w - 1.2, z), (x + 3.4, w - .4, z + 1.), 3 if R.random() < .7 else 4)
                    x += 4.
            z += DZ if up else -DZ
    for x in (130, 176, 262, 350, 436): wall(x, -LOW, TOP)
    cabins(132, 174, 2.6); cabins(352, 434, 5.)                                                                     # cabins aft, crew forward
    for x in range(180, 260, 2):                                                                                # the cryo hall: tier on tier of pods
        for k in range(9):
            z = 2.4 + k * 2.1; w = min(wid(x, z + 1.7), wid(x + 2, z + 1.7), wid(x, z), wid(x + 2, z))
            for y in (w - 1.6, w - 9., w - 16.) if x % 14 else ():
                if w > 4 and 2 < y and (y > w - 2 or k < 5): B.box((x + .3, y, z), (x + 1.6, y + 1.2, z + 1.5), 6); B.box((x + .5, y - .1, z + .25), (x + 1.4, y + .05, z + 1.25), 5 if R.random() < .72 else (6 if R.random() < .7 else 4))
    floor(178, 262, 2.); [floor(178, 262, 2.4 + k * 4.2, 0, max(0, wid(220, 2.4 + k * 4.2) - 4.), .2) for k in range(1, 4)]; [man(x, 1, 2.) for x in (190, 214, 241)]
    floor(264, 350, 1.4, 2)                                                                                     # the hub: one tall round hall with galleries
    for k in range(1, 7): floor(264, 350, 1.4 + k * DZ, 1, max(1., wid(306, 1.4 + k * DZ) - 6 - 1.2 * (k % 2)), .45); [B.box((x, max(1., wid(306, 1.4 + k * DZ) - 6 - 1.2 * (k % 2)), 1.4 + k * DZ), (x + .15, max(1., wid(306, 1.4 + k * DZ) - 6 - 1.2 * (k % 2)) + .15, 2.2 + k * DZ), 0) for x in range(265, 350, 3)]
    for x in (292, 320): B.box((x, 9, 1.4), (x + 3.5, 12.5, 1.4 + 6.2 * DZ), 5); B.box((x - .6, 8.4, 1.4), (x + 4.1, 13.1, 2.6), 0); B.box((x - .4, 8.6, 1.4 + 6.2 * DZ), (x + 3.9, 12.9, 2 + 6.2 * DZ), 0)
    for x in (274, 303, 333): B.box((x, 3, 1.4), (x + 7, 7, 2.2), 0); [B.beam((x + 1.5 + 2 * q, 5, 2.2), (x + 1.5 + 2 * q, 5, 5.5), .15, 0) for q in range(3)]; [B.box((x + .4 + 2 * q, 3.9, 4.4), (x + 2.6 + 2 * q, 6.1, 6.6 + q % 2), 3) for q in range(3)]
    [man(x, y, 1.4) for x, y in ((284, 1), (287, 1.4), (312, 1), (327, 2), (299, 1))]
    for x0, x1 in ((178, 262), (264, 350), (352, 434)):                                                          # storage under it all, two decks
        for z in (-8.4, -14.6):
            floor(x0, x1, z, 6); x = x0 + 2
            while x < x1 - 9:
                for y in (3, 9, 15, 21):
                    for k in (0, 1):
                        if R.random() < .72 and wid(x, z + 2. * k) > y + 4 and wid(x + 8, z + 2. * k) > y + 4 and (k == 0 or z + 4 < -1): B.box((x, y, z + 2 * k), (x + 8.6, y + 2.2, z + 2 * k + 1.9), R.choice((3, 4, 7, 8)))
                x += 10
    floor(178, 434, -1.6, 0); [man(x, .8, -8.4) for x in (230, 371)]
    floor(438, 474, 3.2, 1); floor(438, 454, 9., 1); floor(438, 446, 14., 1)                                   # the cockpit under the glass
    for i, x in enumerate((468, 463, 458)): [B.box((x, y, 3.2 + i * .5), (x + 1, y + 1.5, 4.7 + i * .5), 6) for y in (1, 4, 7, 10)]; [B.box((x + 2, y - .3, 3.2 + i * .5), (x + 2.8, y + 1.8, 4.4 + i * .5), 5) for y in (1, 4, 7, 10)]
    man(455, 1, 3.2); mesh("rooms", B.V, B.F, ms, B.I, par)
def empty(loc, rot, off):
    o = bpy.data.objects.new("P", None); bpy.context.scene.collection.objects.link(o)
    o.matrix_world = Matrix.Translation(loc) @ Matrix.Rotation(math.radians(rot[2]), 4, "Z") @ Matrix.Rotation(math.radians(rot[1]), 4, "Y") @ Matrix.Rotation(math.radians(rot[0]), 4, "X") @ Matrix.Translation(-Vector(off)); return o
S = bpy.context.scene
def text(t, x, a0, size, par, k):
    """The name, laid on the upper shell's -y side from angle a0 up."""
    c = bpy.data.curves.new("t", "FONT"); c.body = t; c.size = size; c.resolution_u = 6; o = bpy.data.objects.new("t", c); S.collection.objects.link(o); bpy.context.view_layer.update(); me = bpy.data.meshes.new_from_object(o); bpy.data.objects.remove(o)
    for v in me.vertices:
        xx = x + v.co.x; hh = TOP * ends(KT, xx / L); v.co = skin(xx, math.pi - (a0 + v.co.y / hh), True, 1.012)
    me.materials.clear(); me.materials.append(M[k]); o = bpy.data.objects.new("t", me); S.collection.objects.link(o); o.parent = par; return o
def lerp(T, x):
    for (a, p), (b, q) in zip(T, T[1:]):
        if x <= b: return p + (q - p) * max(0, (x - a) / (b - a))
    return T[-1][1]
FLOOR = [(-60, 0), (0, 0), (40, -6), (118, -5), (160, -7), (226, -4), (250, -7), (430, -8), (482, -10), (560, -9), (640, -4), (650, 0)]
WID = [(-60, 4), (0, 10), (40, 30), (110, 34), (180, 27), (250, 36), (340, 40), (440, 44), (500, 34), (560, 42), (650, 40)]
def mid(s): return 13 * math.sin(math.pi * min(max((s - 110) / 137, 0), 1)) ** 2 - 12 * math.sin(math.pi * min(max((s - 436) / 110, 0), 1)) ** 2
def gz(x, y):
    base = 5 * nz(x * .006, y * .006, 1) + 1.6 * nz(x * .022, y * .022, 4) + max(0, (-y - 160)) * .1; t = y - mid(x); w = lerp(WID, x) * (1 + .22 * nz(x * .03, 7, 2 if y > 0 else 9)); a = abs(t); f = lerp(FLOOR, x)
    if -40 < x < 652:
        if a < w: k = min(max((w - a) / 13, 0), 1); k = k * k * (3 - 2 * k); z = base * (1 - k) + (4.6 + 2 * nz(x * .06, 3, y > 0)) * (1 - k) + f * k + k * 1.1 * nz(x * .05, y * .22, 5)
        else: z = base + (4.6 + 2 * nz(x * .06, 3, y > 0)) * max(0, 1 - (a - w) / 16) ** 1.5 * min(1, (x + 40) / 50)
    else: z = base
    r = x - (668 + 8 * nz(y * .012, 2, 2) + .14 * y); rr = abs(r) + 5 * nz(x * .05, y * .05, 8)
    if rr < 26: k = min(max((26 - rr) / 9, 0), 1); z = z * (1 - k) + (-24 + 1.5 * nz(x * .1, y * .1, 3)) * k
    return z
def world():
    x0, x1, y0, y1, d = -140, 860, -330, 330, 2.5; nx, ny = int((x1 - x0) / d), int((y1 - y0) / d); V = [(x0 + i * d, y0 + j * d, gz(x0 + i * d, y0 + j * d)) for i in range(nx + 1) for j in range(ny + 1)]; F, I = [], []
    for i in range(nx):
        for j in range(ny):
            q = i * (ny + 1) + j; F.append((q, q + ny + 1, q + ny + 2, q + 1)); x, y = x0 + (i + .5) * d, y0 + (j + .5) * d; zz = [V[k][2] for k in F[-1]]; t = abs(y - mid(x)); w = lerp(WID, x) + 13 + 9 * nz(x * .05, y * .05, 6); st = max(zz) - min(zz)
            I.append(3 if (abs(x - 668 - .14 * y) < 34 and (st > 2.2 or zz[0] < -8)) else 1 if (-30 < x < 655 and t < w and not (95 < x < 250)) else 2 if (60 < x < 262 and t < w + 26 + 30 * nz(x * .02, y * .02, 3)) else 0)
    mesh("ground", V, F, ["grass", "earth", "ash", "rock"], I, None, True); mesh("river", [(600, y0, -20.5), (740, y0, -20.5), (740, y1, -20.5), (600, y1, -20.5)], [(0, 1, 2, 3)], ["water"])
    q = 5000
    for a, b, c, e in ((-q, -q, 860, -329), (-q, 329, 860, q), (-q, -329, -139, 329), (859, -q, q, q)): mesh("far", [(a, b, -3), (c, b, -3), (c, e, -3), (a, e, -3)], [(0, 1, 2, 3)], ["grass"])
    V, F, I = [], [], []; R = random.Random(4)
    def cone(p, r0, r1, h_, i, k=7):
        n = len(V); V.extend([p + Vector((r0 * math.cos(6.283 * t / k), r0 * math.sin(6.283 * t / k), 0)) for t in range(k)] + [p + Vector((r1 * math.cos(6.283 * t / k), r1 * math.sin(6.283 * t / k), h_)) for t in range(k)]); F.extend([(n + t, n + (t + 1) % k, n + k + (t + 1) % k, n + k + t) for t in range(k)]); I.extend([i] * k)
    for _ in range(8200):
        x, y = R.uniform(-130, 850), R.uniform(-320, 320); t = abs(y - mid(x))
        if (-40 < x < 660 and t < lerp(WID, x) + 13 + R.random() * 8) or abs(x - 668 - .14 * y) < 33 or nz(x * .012, y * .012, 11) < -.18: continue
        p = Vector((x, y, gz(x, y) - .3)); hh = R.uniform(8, 16); b = 60 < x < 262 and t < 95 + 40 * nz(x * .02, y * .02, 3)
        if b: cone(p, .35, .12, hh * R.uniform(.35, .8), 3, 5); continue
        cone(p, .4, .3, hh * .3, 2, 5); g = 0 if R.random() < .6 else 1
        for q, r in ((.16, .23), (.4, .18), (.64, .12)): cone(p + Vector((0, 0, hh * q)), hh * r, .1, hh * .37, g)
    mesh("woods", V, F, ["pine", "pine2", "trunk", "char"], I)
    V.clear(); F.clear(); I.clear(); bb = Boxes()                                                             # thrown plates, pods, rigging of the strippers
    for i in range(170):
        x = R.choice((R.uniform(105, 246), R.uniform(105, 246), R.uniform(440, 545), R.uniform(20, 640))); y = mid(x) + R.gauss(0, 17); s = R.uniform(.8, 5.5); z = gz(x, y); ax = Vector((R.uniform(-1, 1), R.uniform(-1, 1), R.uniform(-.7, .7))).normalized(); ay = ax.cross(Vector((R.random(), R.random(), 1))).normalized(); n = ax.cross(ay) * .12
        c = Vector((x, y, z + s * .16)); a, b = ax * s, ay * s * R.uniform(.4, .8); bb.quad([c - a - b - n, c + a - b * .5 - n, c + a * .7 + b - n, c - a + b * .8 - n, c - a - b + n, c + a - b * .5 + n, c + a * .7 + b + n, c - a + b * .8 + n], R.choice((0, 0, 1, 2, 3)))
    mesh("scrap", bb.V, bb.F, ["up", "low", "rib", "dark"], bb.I)
    gb = Boxes()                                                                                              # the claim's gantry over the stripped flank
    for x in (392, 424):
        for y in (-52, 6): z = gz(x, y); [gb.beam((x + dx, y, z - 1), (x, y, 52), .5, 0) for dx in (-5, 5)]; [gb.beam((x - 5 + 10 * (k % 2) * (1 - k / 7), y, z + (52 - z) * k / 7), (x + 5 * (1 - (k + 1) / 7) * (1 if k % 2 else -1), y, z + (52 - z) * (k + 1) / 7), .22, 0) for k in range(6)]
        gb.beam((x, -58, 52), (x, 12, 52), .9, 0)
    gb.beam((388, -40, 53.5), (428, -40, 53.5), .9, 0); gb.beam((408, -40, 53), (408, -40, 30), .1, 0); mesh("gantry", gb.V, gb.F, ["rig"], gb.I)
def light(az=-128, el=33, st=4.2, bg="a9c4e4", far="e9dcc4"):
    s = bpy.data.lights.new("sun", "SUN"); s.energy = st; s.color = (1, .9, .76); s.angle = .01; o = bpy.data.objects.new("sun", s); S.collection.objects.link(o); d = Vector((math.cos(math.radians(az)) * math.cos(math.radians(el)), math.sin(math.radians(az)) * math.cos(math.radians(el)), math.sin(math.radians(el)))); o.rotation_euler = d.to_track_quat("Z", "Y").to_euler()
    w = bpy.data.worlds.new("w"); S.world = w; w.use_nodes = True; N = w.node_tree.nodes; b = next(n for n in N if n.type == "BACKGROUND"); tc = N.new("ShaderNodeTexCoord"); sp = N.new("ShaderNodeSeparateXYZ"); r = N.new("ShaderNodeValToRGB"); w.node_tree.links.new(tc.outputs["Generated"], sp.inputs[0]); w.node_tree.links.new(sp.outputs[2], r.inputs[0]); w.node_tree.links.new(r.outputs[0], b.inputs[0])
    r.color_ramp.elements[0].color = (*h(far), 1); r.color_ramp.elements[1].position = .4; r.color_ramp.elements[1].color = (*h(bg), 1); b.inputs[1].default_value = .75
def shoot(name, eye, at, fov, w=1920, hgt=1080, ortho=None):
    if WANT and name not in WANT: return
    c = bpy.data.cameras.new(name); o = bpy.data.objects.new(name, c); S.collection.objects.link(o); o.location = eye; o.rotation_euler = (Vector(at) - Vector(eye)).to_track_quat("-Z", "Y").to_euler(); c.clip_end = 9000; c.angle = math.radians(fov)
    if ortho: c.type = "ORTHO"; c.ortho_scale = ortho
    S.camera = o; S.render.resolution_x, S.render.resolution_y = w, hgt; S.render.filepath = os.path.join(OUT, name + ".png"); bpy.ops.render.render(write_still=True); print("SHOT", name, flush=True)
def clear():
    for o in list(S.collection.objects): bpy.data.objects.remove(o)
def human(p, k="orange"): b = Boxes(); b.box((p[0] - .25, p[1] - .3, p[2]), (p[0] + .25, p[1] + .3, p[2] + 1.35), 0); mesh("man", b.V, b.F, [k], b.I)
clear()
for e in ("BLENDER_EEVEE", "BLENDER_EEVEE_NEXT"):
    try: S.render.engine = e; break
    except TypeError: pass
S.eevee.taa_render_samples = 32
try: S.eevee.use_raytracing = True
except AttributeError: pass
S.view_settings.view_transform = "Standard"; S.view_settings.exposure = -.45
WHOLE = ("whole_side", "whole_quarter", "whole_stern")
if not WANT or "cutaway" in WANT:
    light(-80, 40, 3.2, "26324f", "36456a"); p = empty((0, 0, 0), (0, 0, 0), (0, 0, 0)); cutaway(p); shoot("cutaway", (240, -900, 6), (240, 0, 6), 30, 3000, 640, 500); shoot("cut_hub", (306, -62, 14), (308, 0, 10), 72); shoot("cut_cryo", (212, -34, 9), (222, 0, 8), 72); clear()
if not WANT or set(WANT) & set(WHOLE):
    light(-70, 38, 4., "e08a3a", "f6c274"); p = empty((0, 0, 0), (0, 0, 0), (0, 0, 0)); piece("ship", 0, 480, p, (False, False)); text("LONG PATIENCE", 352, .1, 8.5, p, "orange")
    shoot("whole_side", (240, -900, 40), (240, 0, 4), 30, 1920, 760); shoot("whole_quarter", (610, -250, 75), (300, 0, 0), 48); shoot("whole_stern", (-75, -95, 38), (95, 0, 2), 50); clear()
if not WANT or set(WANT) - set(WHOLE) - {"cutaway", "cut_hub", "cut_cryo"}:
    light(); world()
    panel = lambda x, a, n: (int(x // 6) * 7 + int(a * 9) * 13 + n) % 11
    tail = empty((62, 2, 6), (7, 7, -7), (55, 0, 0)); piece("tail", 0, 104, tail, (False, True), lambda x, a, up: (up is False and x < 26 + 5 * nz(a * 4, 1, 1)) or (up and 66 < x < 90 and .5 < a < 1.3 and panel(x, a, 3) < 6), 1., False)
    aft = empty((291, 3, 6), (8, 1, 5), (216, 0, 0)); piece("aft", 170, 262, aft, (True, True), lambda x, a, up: up and (196 < x < 232 and 1.15 < a + .25 * nz(x * .2, 0, 3) < 2.1), 2., False)
    fore = empty((394, 1, 7), (17, 2.5, -7), (307, 0, 0)); piece("fore", 262, 352, fore, (True, True), lambda x, a, up: up and ((278 < x < 338 and a > 1.75 and a < 2.95 and panel(x, a, 0) < 9) or (300 < x < 330 and abs(a - 1.25 - .2 * nz(x * .2, 1, 1)) < .3)), 3., False)
    bow = empty((598, 0, 15), (3, 9, 3), (424, 0, 0)); piece("bow", 366, 480, bow, (True, False), lambda x, a, up: (up and 392 < x < 416 and .35 < a + .2 * nz(x * .15, 2, 2) < .95) or (up and 425 < x < 449 and 2.2 < a < 2.9 and panel(x, a, 5) < 7), 4., False); text("PATIENCE", 396, .1, 8.5, bow, "orange")
    for n, x0, x1, loc, rot, only in (("w1", 118, 146, (150, 22, 1), (200, 8, 60), True), ("w2", 134, 160, (205, -4, 0), (28, -12, -35), True), ("w3", 112, 128, (180, 36, 1), (70, 0, 10), False), ("n1", 346, 368, (497, -14, -8), (155, 6, 52), True)):
        e = empty(loc, rot, ((x0 + x1) / 2, 0, 0)); piece(n, x0, x1, e, (True, True), lambda x, a, up: False, 5. + x0, False, only)
    for x, y in ((455, -20), (240, -14), (530, 12)): human((x, y, gz(x, y)))
    shoot("wreck_bird", (770, -430, 330), (330, 10, -20), 48); shoot("wreck_bow", (735, -150, 22), (590, 0, 14), 60); shoot("wreck_break", (478, -34, gz(478, -34) + 2.2), (420, 2, 17), 78); shoot("wreck_tail", (-70, -75, 24), (85, 0, 10), 52); shoot("wreck_ember", (120, 26, gz(120, 26) + 3), (285, 0, 14), 68); shoot("wreck_stripped", (420, -145, 42), (390, 0, 14), 58)
