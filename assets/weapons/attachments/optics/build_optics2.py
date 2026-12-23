"""The other sights, full rework (DIRECTION_LOG 84): red dot, pistol dot, projector, 1-3x, 3x prism, 4x, 6-12x and
thermal at the holo's level (build_holo2.py). Sizes, sockets, eye points and node names stay as they were; the finish
is baked (gunlib), the scales and engravings come from optics_sheets.py.

  python optics_sheets.py
  ../../gunlib/blender_run.sh build_optics2.py [--only=optic_3x,...] [--dry] [--no-pictures] [--frames]

`_Reticle` of the 1x sights is a pane the size of the window: the game draws the mark on it (reticle.wgsl).
--frames also renders the eyepiece as the eye sees it, clear in the window, for the scope view of the 1-3x and the 3x
(game/assets/ui/optics/frame_*.png, scope_view.wgsl).
"""
import os
import shutil
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "..", "gunlib"))
src = open(os.path.join(HERE, "build_optics.py"), encoding="utf-8").read()
src = src[:src.rindex("\nmain()")]
for a, b in (("steps=32", "steps=72"), ("steps=28", "steps=96"), ("steps=24", "steps=64"), ("steps=36", "steps=96"),
             ("0.0118, 28))", "0.0118, 96))"), ("0.0112, 28))", "0.0112, 96))"),
             ("rrect_off(0.0, SL, RW * s, RH * s, RR * s, off, 4)", "rrect_off(0.0, SL, RW * s, RH * s, RR * s, off, 10)")):
    assert a in src, a
    src = src.replace(a, b)
exec(compile(src, os.path.join(HERE, "build_optics.py"), "exec"), globals())
import gunlib as G  # noqa: E402
import importlib.util  # noqa: E402

DRY, PICS, FRAMES = "--dry" in ARGS, "--no-pictures" not in ARGS, "--frames" in ARGS
ONLY = next((a.split("=")[1].split(",") for a in ARGS if a.startswith("--only=")), None)
WORK = os.path.join(HERE, "_work", "rework")
SH = os.path.join(HERE, "textures", "rework")
R = os.path.join(HERE, "renders")
GAME = os.path.join(PROJECT, "game", "assets")
os.makedirs(WORK, exist_ok=True)
ZOOM.update(optic_1_3x=1.0, optic_2x=2.0, optic_4x=4.0, optic_pistol_dot=1.0)


def boxes():
    t = open(os.path.join(HERE, "optics_sheets.py"), encoding="utf-8").read()
    t = t[t.index("BOXES = {"):]
    ns = {}
    exec(t[:t.index("\n}") + 2], ns)
    return ns["BOXES"]


def lens_mat(name, image):
    m = gmat(name, (0.01, 0.015, 0.03), 0.06, 0.0, coat=1.0)
    p = next(n for n in m.node_tree.nodes if n.type == "BSDF_PRINCIPLED")
    t = m.node_tree.nodes.new("ShaderNodeTexImage")
    t.image = bpy.data.images.load(os.path.join(SH, image), check_existing=True)
    m.node_tree.links.new(t.outputs["Color"], p.inputs["Base Color"])
    return m


def materials():
    M = {k: bpy.data.materials.new("M_ATT_" + v) for k, v in dict(
        graphite="Graphite", warm="Warm", bone="Chipped", gunmetal="Gunmetal", rubber="Moulded", dark="Dark",
        lining="Lining", brass="Brass", olive="Olive").items()}
    M["shade"], M["icepaint"] = M["lining"], M["gunmetal"]
    M["reflex"] = gmat("M_ATT_ReflexGlass", (0.03, 0.07, 0.09), 0.03, 0.0, coat=0.35, alpha=0.30)
    M["glint"] = decal_mat("M_ATT_IceGlint", glint_texture("T_ATT_IceGlint"), 1.2)
    M["pane"] = gmat("M_ATT_ReticlePane", (0.0, 0.0, 0.0), 0.5, alpha=0.01)
    M["ret_reddot"], M["ret_reddot_half_moa"] = M["pane"], 10.0
    M["glow"] = gmat("M_ATT_Glow", (0.02, 0.10, 0.12), 0.3, emission=(0.10, 0.80, 1.0), strength=2.0)
    M["red"] = gmat("M_ATT_RedGlow", (0.12, 0.01, 0.01), 0.3, emission=(1.0, 0.08, 0.03), strength=2.0)
    M["emitter"] = M["glow"]
    M["ice"] = M["red"]
    M["objective"] = M["lensdeep"] = lens_mat("M_ATT_LensObjective", "lens_objective.png")
    M["ocular"] = lens_mat("M_ATT_LensOcular", "lens_ocular.png")
    M["display"] = gmat("M_ATT_Display", (0.004, 0.005, 0.007), 0.05, 0.2, coat=1.0)
    M["germanium"] = gmat("M_ATT_Germanium", (0.055, 0.030, 0.008), 0.08, 0.75, coat=1.0)
    M["amber"] = gmat("M_ATT_AmberGlow", (1.0, 0.50, 0.08), 0.30, emission=(1.0, 0.42, 0.05), strength=3.0)
    return M


# ------------------------------------------------------------------------------------------------------ small parts
class Kit:
    """Adds parts to a sight's body."""

    def __init__(self, oid, col, M, body):
        self.P, self.col, self.M, self.body = "ATT_" + oid, col, M, body

    def add(self, o, w=0.0004, seg=2, ang=30):
        if w:
            bevel(o, w, seg)
        else:
            smooth(o, ang)
        self.body.append(o)
        return o

    def drop(self, *names):
        for o in [o for o in self.body if any(n in o.name for n in names)]:
            self.body.remove(o)
            bpy.data.objects.remove(o, do_unlink=True)

    def find(self, name):
        return next(o for o in self.body if name in o.name)

    def screw(self, at, axis, sign, r=0.0014, t=0.0007, mat="gunmetal"):
        self.body.append(screw_head(self.P + "_Sc", at, axis, sign, r, t, self.M[mat], self.col, steps=20))

    def turned(self, name, prof, axis, c, mat="graphite", steps=72, knurl=0.0, ang=25):
        o = lathe(self.P + "_" + name, prof, axis, c, steps=steps, mats=self.M[mat], col=self.col, knurl=knurl)
        return self.add(o, 0, ang=ang)

    def coin(self, o, axis, at, r, w=0.0006, deep=0.0007):
        """A coin slot across the end of a cap that points along `axis` ('+X', '-X', '+Z')."""
        s = 1 if axis[0] == "+" else -1
        i = "XYZ".index(axis[1])
        lo, hi = list(at), list(at)
        lo[i], hi[i] = sorted((at[i] - s * deep, at[i] + s * 0.003))
        lo[1], hi[1] = at[1] - r, at[1] + r
        j = 3 - i - 1
        lo[j], hi[j] = at[j] - w, at[j] + w
        cut(o, box("_c", lo[0], hi[0], lo[1], hi[1], lo[2], hi[2]), transfer_mat=self.M["dark"])

    def cable(self, pts, r=0.0011, mat="rubber"):
        cu = bpy.data.curves.new("_cable", "CURVE")
        cu.dimensions = "3D"
        sp = cu.splines.new("BEZIER")
        sp.bezier_points.add(len(pts) - 1)
        for b, p in zip(sp.bezier_points, pts):
            b.co = p
            b.handle_left_type = b.handle_right_type = "AUTO"
        cu.bevel_depth, cu.bevel_resolution, cu.resolution_u, cu.use_fill_caps = r, 4, 10, True
        tmp = bpy.data.objects.new("_cable", cu)
        self.col.objects.link(tmp)
        me = bpy.data.meshes.new_from_object(tmp.evaluated_get(bpy.context.evaluated_depsgraph_get()))
        bpy.data.objects.remove(tmp)
        o = bpy.data.objects.new(self.P + "_Cable", me)
        self.col.objects.link(o)
        me.materials.clear()
        me.materials.append(self.M[mat])
        return self.add(o, 0, ang=60)

    def flip_cap(self, y, r, ax, deg=108):
        """A flip-up lens cap, open: a ring on the tube, a hinge on top and the lid standing off it."""
        self.turned("CapRing", [(r - 0.0015, y), (r + 0.0014, y), (r + 0.0014, y + 0.0085), (r + 0.0006, y + 0.0095),
                                (r - 0.0015, y + 0.0095)], "Y", (0, 0, ax), "rubber")
        hz = ax + r + 0.0030
        lid = lathe(self.P + "_CapLid", [(0, y - 0.0030), (r - 0.0010, y - 0.0030), (r + 0.0012, y - 0.0018),
                                         (r + 0.0014, y + 0.0035), (r - 0.0002, y + 0.0035), (r - 0.0006, y - 0.0008),
                                         (0, y - 0.0008)], "Y", (0, 0, ax), steps=72, mats=self.M["rubber"], col=self.col)
        rotate_x(lid, -deg, (y + 0.0005, hz))
        self.add(lid, 0)
        k = lathe(self.P + "_CapHinge", [(0, -0.0065), (0.0021, -0.0065), (0.0021, 0.0065), (0, 0.0065)], "X",
                  (0, y + 0.0005, hz), steps=20, mats=self.M["rubber"], col=self.col)
        self.add(k, 0)

    def display(self, z, y, hw, hh, bars, lit, proud=0.0010):
        """A small charge display on a rear face: a bezel with a sunk screen and bars, never a number."""
        P, M, col = self.P, self.M, self.col
        bz = prism(P + "_Disp", rrect(0, z, hw, hh, 0.0008, 3), "Y", y - 0.0003, y + proud, M["gunmetal"], col)
        cut(bz, prism("_c", rrect(0, z, hw - 0.0007, hh - 0.0007, 0.0004, 3), "Y", y + proud - 0.0005, y + 0.01),
            transfer_mat=M["lining"])
        self.add(bz, 0.0002, 1)
        w = (hw - 0.0013) * 2 / bars
        for i in range(bars):
            x = hw - 0.0013 - w * (i + 0.5)
            self.body.append(prism(P + "_Bar", rrect(x, z, w * 0.36, hh - 0.0013, 0.0002, 1), "Y", y + proud - 0.0006,
                                   y + proud - 0.0003, M["glow" if i < lit else "dark"], col))


def pane(oid, col, M, pts, y, tilt=None):
    """The aiming pane: the window's outline just behind the glass, one face to the eye."""
    bm = bmesh.new()
    f = bm.faces.new([bm.verts.new((x, y, z)) for x, z in pts])
    bm.normal_update()
    if f.normal.y < 0:
        bmesh.ops.reverse_faces(bm, faces=[f])
    o = _new_obj("ATT_" + oid + "_Reticle", bm, M["pane"], col)
    if tilt:
        rotate_x(o, *tilt)
    bc.smart_uv(o)
    return o


def drop_all(objs):
    for o in objs or []:
        bpy.data.objects.remove(o, do_unlink=True)


# ------------------------------------------------------------------------------------------------------- the sights
def reddot2(col, M):
    d = build_reddot(col, M)
    K = Kit("optic_reddot", col, M, d["body"])
    SL, YS1 = 0.0490, -0.0055
    # battery cap on the shooter's left, a rotary brightness wheel on the right, the mount's cross screws
    c = K.turned("Battery", [(0, 0.0200), (0.0050, 0.0200), (0.0050, 0.0216), (0.0047, 0.0219, "k"),
                             (0.0047, 0.0236, "k"), (0.0040, 0.0243), (0, 0.0243)], "X", (0, -0.0102, 0.0292), knurl=0.0004)
    K.coin(c, "+X", (0.0243, -0.0102, 0.0292), 0.0030)
    K.turned("Wheel", [(0, -0.0200), (0.0044, -0.0200), (0.0044, -0.0214), (0.0049, -0.0218, "k"),
                       (0.0049, -0.0240, "k"), (0.0042, -0.0246), (0, -0.0246)], "X", (0, -0.0102, 0.0292), knurl=0.0005)
    for s in (1, -1):
        K.screw((s * 0.0168, 0.0125, 0.0062), "X", s, 0.0016, 0.0006)
        K.screw((s * 0.0118, YS1, SL + 0.0141), "Y", 1, 0.0007, 0.0003)
    # an emitter lens and the light sensor in the deck, a recoil lug under the front
    K.turned("Sensor", [(0, 0.0341), (0.0013, 0.0341), (0.0013, 0.0349), (0.0009, 0.0353), (0, 0.0353)], "Z",
             (-0.0110, 0.0035, 0), "dark", 20)
    K.add(box(K.P + "_Lug", -0.0118, 0.0118, -0.0182, -0.0168, 0.0010, 0.0046, M["graphite"], col), 0.0004)
    drop_all(d["reticle"])
    s = 1.0 + (0.0605 - 0.0440) / 0.0440 * 0.12
    d["reticle"] = [pane("optic_reddot", col, M, rrect(0, SL, 0.0165 * s, 0.0130 * s, 0.0040 * s, 10),
                         YS1 - 0.0030 + 0.0009, (-4, (YS1 - 0.0030, SL)))]
    return d, 1024


def pistol2(col, M):
    """The slide's open reflex: base 34 x 21 mm on the optic plate, a hood round a 22 x 18 mm window."""
    P = "ATT_optic_pistol_dot"
    K = Kit("optic_pistol_dot", col, M, [])
    g = M["graphite"]

    def win(o):
        return [(x, z) for x, z in rrect(0.0, 0.0181, 0.0108 + o, 0.0091 + o, 0.0040 + o, 10, (1.1, 1.1, 0.6, 0.6))]
    base = prism(P + "_Base", [(-0.0170, 0.0), (0.0170, 0.0), (0.0170, 0.0066), (0.0150, 0.0086), (0.0040, 0.0090),
                               (-0.0170, 0.0090)], "X", -0.0112, 0.0112, g, col)
    hood = prism("_c", rrect(0, 0.0170, 0.0130, 0.0127, 0.0062, 10, (1, 1, 0.35, 0.35)), "Y", -0.0170, -0.0075, g)
    cut(base, hood, op="UNION")
    cut(base, prism("_c", win(0.0), "Y", -0.03, -0.0074), transfer_mat=M["lining"])
    # raked front edge and a cut at the hood's shoulders, serrated flanks
    cut(base, prism("_c", [(-0.0174, 0.0120), (-0.0172, 0.0120), (-0.0150, 0.0310), (-0.0174, 0.0310)], "X", -0.02, 0.02))
    for s in (1, -1):
        for k in range(5):
            y = 0.0045 + k * 0.0022
            cut(base, box("_c", s * 0.0108, s * 0.0120, y - 0.0005, y + 0.0005, 0.0012, 0.0062), transfer_mat=M["dark"])
    K.add(base, 0.0006, 3)
    em = prism(P + "_Emitter", [(0.0052, 0.0088), (0.0112, 0.0088), (0.0112, 0.0104), (0.0098, 0.0116), (0.0052, 0.0116)],
               "X", -0.0036, 0.0036, g, col)
    K.add(em, 0.0004)
    K.body.append(box(P + "_EmWin", -0.0018, 0.0018, 0.0049, 0.0054, 0.0095, 0.0110, M["dark"], col))
    for s in (1, -1):
        K.turned("Btn", [(0, s * 0.0110), (0.0021, s * 0.0110), (0.0021, s * 0.0119), (0.0016, s * 0.0123), (0, s * 0.0123)],
                 "X", (0, -0.0010, 0.0048), "rubber", 28)
        K.screw((s * 0.0072, 0.0125, 0.0086), "Z", 1, 0.0021, 0.0006)
    K.screw((-0.0068, 0.0040, 0.0090), "Z", 1, 0.0010, 0.0004)
    # battery tray cap on the left of the deck
    c = K.turned("Tray", [(0, 0.0088), (0.0030, 0.0088), (0.0030, 0.0095), (0.0026, 0.0098), (0, 0.0098)], "Z", (0.0070, 0.0040, 0), "gunmetal", 40)
    K.coin(c, "+Z", (0.0070, 0.0040, 0.0098), 0.0020, 0.0004, 0.0004)
    glass = prism(P + "_Glass", win(0.0003), "Y", -0.0127, -0.0119, M["reflex"], col)
    smooth(glass, 30)
    ret = pane("optic_pistol_dot", col, M, win(0.0), -0.0116)
    return dict(body=K.body, glass=[glass], reticle=[ret], ads=(0.0, 0.0140, 0.0175), eye_relief=0.30, rear_y=0.017,
                magnification=1.0, kind="pistol reflex (slide plate mount)", keep_uv=("Reticle",), clamps=[]), 1024


def projector2(col, M):
    M["holo_png"] = os.path.join(TEXDIR, "T_ATT_ProjectorHologram.png")
    lay = os.path.join(HERE, "_work", "projector_reticle_layout.json")
    if not (os.path.exists(M["holo_png"]) and os.path.exists(lay)):
        subprocess.run(["python", os.path.join(HERE, "make_projector_reticle.py"), "--out", M["holo_png"], "--json", lay],
                       check=True, timeout=120)
    M["holo_layout"] = json.load(open(lay))
    M["hologram"] = hologram_mat("M_ATT_ProjectorHologram", M["holo_png"], ICE_GLOW, 1.3)
    M["bone"] = M["gunmetal"]
    d = build_projector(col, M)
    next(o for o in d["body"] if "Spine" in o.name).data.materials[0] = M["dark"]
    K = Kit("optic_projector", col, M, d["body"])
    PH, YPF, YPR, ZH = 0.0170, -0.0330, 0.0300, 0.0235
    # a glass-covered lens in the nose, a battery cap on the right, a display bar beside the power button, side screws
    K.turned("Nose", [(0.0052, YPF + 0.0010), (0.0040, YPF - 0.0008), (0.0030, YPF - 0.0008), (0.0026, YPF + 0.0010)],
             "Y", (0, 0, 0.0095), "gunmetal", 40)
    c = K.turned("Battery", [(0, -PH + 0.0005), (0.0050, -PH + 0.0005), (0.0050, -PH - 0.0010), (0.0047, -PH - 0.0012, "k"),
                             (0.0047, -PH - 0.0030, "k"), (0.0040, -PH - 0.0037), (0, -PH - 0.0037)], "X", (0, 0.0120, 0.0100),
                 knurl=0.0004)
    K.coin(c, "-X", (-PH - 0.0037, 0.0120, 0.0100), 0.0028)
    for i in range(4):
        z = 0.0092 + i * 0.0018
        K.body.append(prism(K.P + "_Bar", rrect(-0.0090, z, 0.0016, 0.0005, 0.0002, 1), "Y", YPR - 0.0002, YPR + 0.0002,
                            M["glow" if i < 3 else "dark"], col))
    for y in (-0.0185, 0.0200):
        K.screw((PH, y, 0.0078), "X", 1, 0.0014, 0.0006)
    K.add(box(K.P + "_Lug", -0.0135, 0.0135, -0.0252, -0.0238, 0.0010, 0.0046, M["graphite"], col), 0.0004)
    return d, 1024


def var2(col, M):
    """The 1-3x: a painted box housing round a big round window with a lit inner edge, a zoom ring with a throw lever,
    a charge display and two buttons under it, a brightness knob on the left with a cable to the front."""
    P = "ATT_optic_1_3x"
    K = Kit("optic_1_3x", col, M, [])
    g, bo, gm, rb, dk = M["graphite"], M["bone"], M["gunmetal"], M["rubber"], M["dark"]
    AX, Y0, Y1 = 0.0500, -0.0400, 0.0360
    K.body.append(rail_clamp(P + "_Clamp", -0.0280, 0.0280, W=0.034, top=0.0060, mat=g, col=col))
    neck = prism(P + "_Neck", [(-0.0265, 0.0055), (0.0265, 0.0055), (0.0265, 0.0165), (0.0225, 0.0215),
                               (-0.0225, 0.0215), (-0.0265, 0.0165)], "X", -0.0140, 0.0140, g, col)
    cut(neck, prism("_c", rrect(0.0, 0.0135, 0.0130, 0.0032, 0.0030, 6), "X", -0.02, 0.02), transfer_mat=dk)
    K.add(neck, 0.0010)
    hs = prism(P + "_Housing", rrect(0, AX, 0.0240, 0.0300, 0.0095, 5), "Y", Y0, Y1, bo, col)
    # the front slopes back at the top, a graphite belly shows under a cut on both flanks
    cut(hs, prism("_c", [(Y0, 0.015), (Y1, 0.015), (Y1, 0.0785), (Y1 - 0.0020, 0.085), (-0.0290, 0.085), (Y0, 0.0700)],
                  "X", -0.03, 0.03), op="INTERSECT")
    for s in (1, -1):
        cut(hs, prism("_c", rrect(-0.0100, 0.0500, 0.0150, 0.0145, 0.0050, 5), "X", s * 0.0225, s * 0.03), transfer_mat=g)
    K.add(hs, 0.0009, 2)
    # guards beside the elevation cap
    for s in (1, -1):
        w = prism(P + "_Guard", [(-0.0310, 0.0775), (-0.0010, 0.0775), (-0.0045, 0.0850), (-0.0260, 0.0850)], "X",
                  s * 0.0128, s * 0.0168, bo, col)
        cut(w, prism("_c", rrect(-0.0155, 0.0815, 0.0062, 0.0014, 0.0013, 5), "X", -0.03, 0.03), transfer_mat=dk)
        K.add(w, 0.0008, 2)
    c = K.turned("Elev", [(0, 0.0790), (0.0098, 0.0790), (0.0098, 0.0808), (0.0091, 0.0812, "k"), (0.0091, 0.0846, "k"),
                          (0.0082, 0.0854), (0, 0.0854)], "Z", (0, -0.0155, 0), steps=96, knurl=0.0006)
    K.coin(c, "+Z", (0, -0.0155, 0.0854), 0.0055, 0.0008, 0.0009)
    c = K.turned("Wind", [(0, -0.0220), (0.0098, -0.0220), (0.0098, -0.0245), (0.0091, -0.0249, "k"), (0.0091, -0.0283, "k"),
                          (0.0082, -0.0291), (0, -0.0291)], "X", (0, -0.0100, AX), steps=96, knurl=0.0006)
    K.coin(c, "-X", (-0.0291, -0.0100, AX), 0.0055, 0.0008, 0.0009)
    # brightness knob (left): a wide toothed wheel on a collar, a red index
    K.turned("Knob", [(0, 0.0220), (0.0112, 0.0220), (0.0112, 0.0246), (0.0104, 0.0250, "k"), (0.0104, 0.0316, "k"),
                      (0.0094, 0.0325), (0.0060, 0.0325), (0.0055, 0.0318), (0, 0.0318)], "X", (0, -0.0100, AX), steps=96,
             knurl=0.0009)
    K.body.append(box(P + "_KnobMark", 0.0318, 0.0327, -0.0104, -0.0096, AX + 0.0062, AX + 0.0092, M["red"], col))
    # the cable from the rear corner round under the knob to a connector at the front
    for y in (0.0245, -0.0340):
        K.turned("Ferrule", [(0, 0.0230), (0.0027, 0.0230), (0.0027, 0.0262), (0.0020, 0.0270), (0, 0.0270)], "X",
                 (0, y, 0.0335), "gunmetal", 28)
    K.cable([(0.0262, 0.0245, 0.0335), (0.0305, 0.0190, 0.0318), (0.0300, -0.0040, 0.0290), (0.0305, -0.0285, 0.0318),
             (0.0262, -0.0340, 0.0335)], 0.0013)
    clip = box(P + "_CableClip", 0.0225, 0.0320, -0.0060, -0.0020, 0.0272, 0.0308, g, col)
    K.add(clip, 0.0006)
    # objective: bezel, bell with a grip band and a crenellated shade
    ob = lathe(P + "_Objective", [(0, -0.0655), (0.0172, -0.0655), (0.0172, -0.0725), (0.0196, -0.0725), (0.0204, -0.0717),
                                  (0.0204, -0.0660), (0.0198, -0.0652, "k"), (0.0198, -0.0560, "k"), (0.0190, -0.0548),
                                  (0.0190, -0.0470), (0.0212, -0.0440), (0.0212, -0.0385), (0, -0.0385)], "Y", (0, 0, AX),
               steps=96, mats=[g, dk], seg_mat=[1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], knurl=0.0006, col=col)
    for k in range(4):
        n = box("_c", -0.0045, 0.0045, -0.08, -0.0708, 0.010, 0.030)
        n.data.transform(Matrix.Translation((0, 0, AX)) @ Matrix.Rotation(math.radians(45 + 90 * k), 4, "Y"))
        cut(ob, n, transfer_mat=dk)
    K.add(ob, 0)
    # eyepiece: flange, zoom ring with a throw lever, the window's rim with the lit edge inside
    K.turned("Flange", [(0, 0.0355), (0.0212, 0.0355), (0.0212, 0.0374), (0.0202, 0.0382), (0, 0.0382)], "Y", (0, 0, AX))
    K.turned("ZoomRing", [(0, 0.0380), (0.0205, 0.0380), (0.0205, 0.0392, "k"), (0.0205, 0.0452, "k"), (0.0196, 0.0460),
                          (0, 0.0460)], "Y", (0, 0, AX), steps=96, knurl=0.0008)
    K.turned("Rim", [(0, 0.0455), (0.0190, 0.0455), (0.0190, 0.0490), (0.0184, 0.0508), (0.0174, 0.0508), (0.0167, 0.0500),
                     (0.0167, 0.0480), (0, 0.0480)], "Y", (0, 0, AX), "rubber", 96)
    e = lathe(P + "_Edge", [(0.0163, 0.0490), (0.0168, 0.0490), (0.0168, 0.0499), (0.0164, 0.0499)], "Y", (0, 0, AX), steps=96,
              mats=M["glow"], col=col)
    K.add(e, 0)
    fin = prism(P + "_Throw", [(0.0198, -0.0032), (0.0285, -0.0022), (0.0300, 0.0), (0.0285, 0.0022), (0.0198, 0.0032)],
                "Y", 0.0394, 0.0450, g, col)
    fin.data.transform(Matrix.Translation((0, 0, AX)) @ Matrix.Rotation(math.radians(180 + 32), 4, "Y"))
    K.add(fin, 0.0007)
    K.display(0.0238, Y1, 0.0062, 0.0024, 5, 4)
    for s in (1, -1):
        b = prism(P + "_Button", rrect(s * 0.0125, 0.0250, 0.0032, 0.0017, 0.0010, 4), "Y", Y1 - 0.0003, Y1 + 0.0012, rb, col)
        K.add(b, 0.0004)
    lev = prism(P + "_Lever", rrect(0.0010, 0.0, 0.0190, 0.0038, 0.0030, 5), "X", -0.0203, -0.0168, gm, col)
    K.add(lev, 0.0007)
    K.body.append(hex_nut(P + "_ClampNut", 0.0170, 0.0180, -0.0001, 1, gm, col, r=0.0042, t=0.0026))
    lo = lathe(P + "_LensObj", [(0, -0.0676), (0.0090, -0.0673), (0.0171, -0.0664), (0.0171, -0.0656), (0, -0.0656)], "Y",
               (0, 0, AX), steps=72, mats=M["objective"], col=col)
    le = lathe(P + "_LensEye", [(0, 0.0490), (0.0080, 0.0488), (0.0166, 0.0484), (0.0166, 0.0481), (0, 0.0481)], "Y",
               (0, 0, AX), steps=72, mats=M["ocular"], col=col)
    for o in (lo, le):
        smooth(o, 40)
    return dict(body=K.body, objective=[lo], ocular=[le], ads=(0.0, 0.0508, AX), eye_relief=0.065, magnification="1-3",
                clamps=[(-0.0280, 0.0280)], kind="variable 1-3x"), 2048


def prism2(col, M):
    d = build_3x(col, M)
    K = Kit("optic_3x", col, M, d["body"])
    AX = 0.0500
    drop_all(d["reticle"])
    d["reticle"] = []
    # a light-gathering fibre along the top in a sunk channel, held by two clips; caps you turn with a coin
    K.drop("TurretElev", "TurretWind")
    c = K.turned("Elev", [(0, 0.0735), (0.0092, 0.0735), (0.0092, 0.0765), (0.0085, 0.0769, "k"), (0.0085, 0.0808, "k"),
                          (0.0076, 0.0816), (0, 0.0816)], "Z", (0, -0.0128, 0), steps=96, knurl=0.0006)
    K.coin(c, "+Z", (0, -0.0128, 0.0816), 0.0050, 0.0007, 0.0009)
    c = K.turned("Wind", [(0, -0.0206), (0.0092, -0.0206), (0.0092, -0.0236), (0.0085, -0.0240, "k"), (0.0085, -0.0279, "k"),
                          (0.0076, -0.0287), (0, -0.0287)], "X", (0, 0.0040, AX), steps=96, knurl=0.0006)
    K.coin(c, "-X", (-0.0287, 0.0040, AX), 0.0050, 0.0007, 0.0009)
    f = prism(K.P + "_Fibre", rrect(0, 0.0, 0.0011, 0.0011, 0.0010, 5), "Y", -0.0010, 0.0200, M["red"], col)
    # the top slopes from (-0.004, 0.075) to (0.020, 0.0655)
    a = math.degrees(math.atan2(0.0095, 0.024))
    translate(f, (0, 0, 0.0752))
    rotate_x(f, -a, (-0.0040, 0.0750))
    K.add(f, 0)
    for y in (0.0010, 0.0100, 0.0180):
        z = 0.0750 - (y + 0.0040) * 0.0095 / 0.024
        b = box(K.P + "_FibreClip", -0.0034, 0.0034, y - 0.0012, y + 0.0012, z - 0.0020, z + 0.0018, M["graphite"], col)
        rotate_x(b, -a, (y, z))
        K.add(b, 0.0005)
    K.flip_cap(-0.0752, 0.0216, AX, 112)
    K.turned("EyeRing", [(0.0150, 0.0268), (0.0162, 0.0270, "k"), (0.0162, 0.0338, "k"), (0.0150, 0.0342)], "Y", (0, 0, AX),
             "graphite", 96, 0.0006)
    # a tether from the wind cap to the housing
    K.cable([(-0.0262, 0.0125, 0.0470), (-0.0285, 0.0180, 0.0405), (-0.0250, 0.0200, 0.0350), (-0.0206, 0.0190, 0.0330)], 0.0005, "gunmetal")
    return d, 2048


def simple2(col, M):
    """The fixed 2x: a plain, short, cheap sight. A cast olive box with a wide eyecup, a rain hood, screw-down clamp
    nuts instead of a lever, one battery cap, and cloth tape wound round its front."""
    P = "ATT_optic_2x"
    K = Kit("optic_2x", col, M, [])
    g, ol, gm, rb, dk = M["graphite"], M["olive"], M["gunmetal"], M["rubber"], M["dark"]
    AX, Y0, Y1 = 0.0480, -0.0215, 0.0190
    K.body.append(rail_clamp(P + "_Clamp", -0.0210, 0.0210, W=0.034, top=0.0060, mat=g, col=col))
    neck = prism(P + "_Neck", [(-0.0190, 0.0055), (0.0190, 0.0055), (0.0190, 0.0130), (0.0150, 0.0240), (-0.0150, 0.0240),
                               (-0.0190, 0.0130)], "X", -0.0120, 0.0120, ol, col)
    K.add(neck, 0.0012)
    hs = prism(P + "_Housing", rrect(0, AX - 0.0010, 0.0196, 0.0236, 0.0070, 5), "Y", Y0, Y1, ol, col)
    # the roof falls away to the front, the chin is cut back
    cut(hs, prism("_c", [(Y0, 0.0300), (Y0 + 0.0060, 0.0200), (Y1, 0.0200), (Y1, 0.0725), (-0.0060, 0.0725), (Y0, 0.0665)],
                  "X", -0.03, 0.03), op="INTERSECT")
    for s in (1, -1):                 # a cast panel sunk in each flank
        cut(hs, prism("_c", rrect(-0.0010, 0.0320, 0.0135, 0.0046, 0.0022, 5), "X", s * 0.0186, s * 0.03))
    K.add(hs, 0.0014, 3)
    for s in (1, -1):
        for y in (-0.0175, 0.0150):
            K.screw((s * 0.0196, y, 0.0610), "X", s, 0.0015, 0.0006)
    # one low cap on top, one on the right, a wide battery cap on the left
    c = K.turned("Elev", [(0, 0.0690), (0.0080, 0.0690), (0.0080, 0.0735), (0.0074, 0.0739, "k"), (0.0074, 0.0768, "k"),
                          (0.0066, 0.0775), (0, 0.0775)], "Z", (0, 0.0050, 0), steps=96, knurl=0.0006)
    K.coin(c, "+Z", (0, 0.0050, 0.0775), 0.0045, 0.0007, 0.0009)
    c = K.turned("Wind", [(0, -0.0180), (0.0080, -0.0180), (0.0080, -0.0212), (0.0074, -0.0216, "k"), (0.0074, -0.0246, "k"),
                          (0.0066, -0.0253), (0, -0.0253)], "X", (0, -0.0010, AX), steps=96, knurl=0.0006)
    K.coin(c, "-X", (-0.0253, -0.0010, AX), 0.0045, 0.0007, 0.0009)
    c = K.turned("Battery", [(0, 0.0180), (0.0104, 0.0180), (0.0104, 0.0210), (0.0098, 0.0214, "k"), (0.0098, 0.0258, "k"),
                             (0.0088, 0.0267), (0, 0.0267)], "X", (0, -0.0010, AX), steps=96, knurl=0.0008)
    K.coin(c, "+X", (0.0267, -0.0010, AX), 0.0066, 0.0009, 0.0010)
    # front: a short tube wound with tape, then a rain hood cut away underneath
    K.turned("Tube", [(0, -0.0200), (0.0172, -0.0200), (0.0172, -0.0240), (0.0162, -0.0248), (0.0162, -0.0360), (0, -0.0360)],
             "Y", (0, 0, AX))
    for i, (a, b, rr) in enumerate(((-0.0262, -0.0318, 0.0168), (-0.0290, -0.0345, 0.0172))):
        tp = K.turned("Tape", [(0.0150, a), (rr, a), (rr + 0.0001, (a + b) / 2), (rr, b), (0.0150, b)], "Y", (0, 0, AX), "rubber")
        rotate_x(tp, 1.6 - 2.6 * i, ((a + b) / 2, AX))
    hood = lathe(P + "_Hood", [(0.0150, -0.0350), (0.0182, -0.0350), (0.0188, -0.0358), (0.0188, -0.0488), (0.0180, -0.0496),
                               (0.0168, -0.0496), (0.0168, -0.0392), (0.0150, -0.0392)], "Y", (0, 0, AX), steps=96,
                 mats=[g, dk], seg_mat=[0, 0, 0, 0, 0, 1, 1, 1], col=col)
    cut(hood, prism("_c", [(-0.0600, AX - 0.03), (-0.0410, AX - 0.03), (-0.0410, AX - 0.0100), (-0.0500, AX - 0.0020),
                           (-0.0600, AX - 0.0020)], "X", -0.03, 0.03), transfer_mat=g)
    K.add(hood, 0)
    # back: a flange and a wide, stepped rubber eyecup
    K.turned("Flange", [(0, 0.0180), (0.0184, 0.0180), (0.0184, 0.0206), (0.0176, 0.0214), (0, 0.0214)], "Y", (0, 0, AX))
    K.turned("Eyecup", [(0, 0.0210), (0.0170, 0.0210), (0.0170, 0.0232), (0.0163, 0.0238), (0.0163, 0.0256), (0.0170, 0.0262),
                        (0.0170, 0.0280), (0.0164, 0.0286), (0.0164, 0.0302), (0.0174, 0.0312), (0.0180, 0.0372),
                        (0.0174, 0.0382), (0.0162, 0.0382), (0.0154, 0.0372), (0.0150, 0.0330), (0, 0.0330)], "Y", (0, 0, AX),
             "rubber", 96, ang=30)
    # two screw-down nuts hold it on the rail
    for y in (-0.0120, 0.0120):
        n = K.turned("Nut", [(0, 0.0160), (0.0050, 0.0160), (0.0050, 0.0178), (0.0056, 0.0182, "k"), (0.0056, 0.0222, "k"),
                             (0.0048, 0.0229), (0, 0.0229)], "X", (0, y, 0.0), "gunmetal", 64, 0.0008)
        K.coin(n, "+X", (0.0229, y, 0.0), 0.0040, 0.0007, 0.0009)
        K.body.append(hex_nut(P + "_ClampNut", -0.0170, y, 0.0, -1, gm, col, r=0.0036, t=0.0022))
    lo = lathe(P + "_LensObj", [(0, -0.0386), (0.0080, -0.0384), (0.0150, -0.0376), (0.0150, -0.0364), (0, -0.0364)], "Y",
               (0, 0, AX), steps=72, mats=M["objective"], col=col)
    le = lathe(P + "_LensEye", [(0, 0.0346), (0.0080, 0.0343), (0.0150, 0.0337), (0.0150, 0.0332), (0, 0.0332)], "Y",
               (0, 0, AX), steps=72, mats=M["ocular"], col=col)
    for o in (lo, le):
        smooth(o, 40)
    return dict(body=K.body, objective=[lo], ocular=[le], ads=(0.0, 0.0382, AX), eye_relief=0.060, magnification=2.0,
                clamps=[(-0.0210, 0.0210)], kind="fixed 2x"), 2048


def dmr2(col, M):
    """The Heron's 4x: a 32 mm tube scope in two split rings on one base, octagonal shade, exposed turrets."""
    P = "ATT_optic_4x"
    K = Kit("optic_4x", col, M, [])
    g, gm, dk, rb = M["graphite"], M["gunmetal"], M["dark"], M["rubber"]
    AX = 0.0420
    K.body.append(rail_clamp(P + "_Clamp", -0.0340, 0.0340, W=0.030, top=0.0065, mat=g, col=col))
    for k, y in enumerate((-0.0260, 0.0240)):
        ro = 0.0205
        out = [(ro * math.cos(math.radians(a)), AX + ro * math.sin(math.radians(a))) for a in range(0, 181, 10)]
        out += [(-ro, AX - 0.0050), (-0.0135, 0.0215), (-0.0135, 0.0055), (0.0135, 0.0055), (0.0135, 0.0215), (ro, AX - 0.0050)]
        r = prism(P + "_Ring%d" % k, out, "Y", y - 0.0078, y + 0.0078, g, col)
        for s in (1, -1):
            cut(r, box("_c", s * 0.0170, s * 0.0230, y - 0.01, y + 0.01, AX - 0.0005, AX + 0.0005), transfer_mat=dk)
            K.screw((s * 0.0198, y - 0.0042, AX + 0.0042), "X", s, 0.0017, 0.0012)
            K.screw((s * 0.0198, y + 0.0042, AX + 0.0042), "X", s, 0.0017, 0.0012)
        K.add(r, 0.0009)
        K.body.append(hex_nut(P + "_Nut%d" % k, 0.0150, y, -0.0004, 1, gm, col, r=0.0043, t=0.0028))
        K.body.append(hex_nut(P + "_Bolt%d" % k, -0.0150, y, -0.0004, -1, gm, col, r=0.0036, t=0.0020))
    t = lathe(P + "_Tube", [(0, -0.1040), (0.0208, -0.1040), (0.0218, -0.1050), (0.0218, -0.0880), (0.0225, -0.0825),
                            (0.0165, -0.0620), (0.0165, 0.0420), (0.0190, 0.0432, "k"), (0.0190, 0.0560, "k"), (0.0176, 0.0572),
                            (0.0176, 0.0640), (0.0208, 0.0665), (0.0208, 0.0930), (0.0216, 0.0940), (0.0216, 0.0988),
                            (0.0204, 0.1000), (0.0180, 0.1000), (0.0180, 0.0905), (0, 0.0905)], "Y", (0, 0, AX), steps=96,
              mats=[g, rb, dk], seg_mat=[2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 0], knurl=0.0007, col=col)
    K.add(t, 0)
    c8 = [(0.0268 * math.cos(math.radians(22.5 + 45 * i)), AX + 0.0268 * math.sin(math.radians(22.5 + 45 * i))) for i in range(8)]
    sh = prism(P + "_Shade", c8, "Y", -0.1160, -0.0900, g, col)
    cut(sh, lathe("_c", [(0, -0.13), (0.0212, -0.13), (0.0212, -0.08), (0, -0.08)], "Y", (0, 0, AX), steps=72), transfer_mat=dk)
    K.add(sh, 0.0010)
    sd = prism(P + "_Saddle", rrect(0, AX, 0.0195, 0.0190, 0.0060, 4), "Y", -0.0175, 0.0045, g, col)
    K.add(sd, 0.0012, 3)
    y = -0.0065
    K.turned("Elev", [(0, AX + 0.018), (0.0088, AX + 0.018), (0.0088, AX + 0.0210), (0.0102, AX + 0.0214, "k"),
                      (0.0102, AX + 0.0295, "k"), (0.0094, AX + 0.0303), (0, AX + 0.0303)], "Z", (0, y, 0), steps=96, knurl=0.0007)
    c = K.turned("ElevCap", [(0, AX + 0.0300), (0.0088, AX + 0.0300), (0.0088, AX + 0.0312), (0.0080, AX + 0.0318), (0, AX + 0.0318)],
                 "Z", (0, y, 0), "bone")
    K.coin(c, "+Z", (0, y, AX + 0.0318), 0.0050, 0.0007, 0.0009)
    K.turned("Wind", [(0, -0.018), (0.0086, -0.018), (0.0086, -0.0210), (0.0098, -0.0214, "k"), (0.0098, -0.0290, "k"),
                      (0.0090, -0.0298), (0, -0.0298)], "X", (0, y, AX), steps=96, knurl=0.0007)
    c = K.turned("WindCap", [(0, -0.0295), (0.0084, -0.0295), (0.0084, -0.0307), (0.0076, -0.0313), (0, -0.0313)], "X",
                 (0, y, AX), "bone")
    K.coin(c, "-X", (-0.0313, y, AX), 0.0050, 0.0007, 0.0009)
    c = K.turned("Lamp", [(0, 0.018), (0.0080, 0.018), (0.0080, 0.0205), (0.0076, 0.0209, "k"), (0.0076, 0.0245, "k"),
                          (0.0068, 0.0252), (0, 0.0252)], "X", (0, y, AX), steps=96, knurl=0.0005)
    K.coin(c, "+X", (0.0252, y, AX), 0.0045, 0.0006, 0.0008)
    lo = lathe(P + "_LensObj", [(0, -0.1062), (0.0100, -0.1058), (0.0207, -0.1046), (0.0207, -0.1041), (0, -0.1041)], "Y",
               (0, 0, AX), steps=72, mats=M["objective"], col=col)
    le = lathe(P + "_LensEye", [(0, 0.0922), (0.0090, 0.0918), (0.0179, 0.0910), (0.0179, 0.0906), (0, 0.0906)], "Y",
               (0, 0, AX), steps=72, mats=M["ocular"], col=col)
    for o in (lo, le):
        smooth(o, 40)
    return dict(body=K.body, objective=[lo], ocular=[le], ads=(0.0, 0.1000, AX), eye_relief=0.075, magnification=4.0,
                clamps=[(-0.034, 0.034)], kind="4x DMR scope"), 2048


def sniper2(col, M):
    d = build_sniper(col, M)
    K = Kit("optic_sniper", col, M, d["body"])
    AX = 0.0405
    K.flip_cap(-0.2352, 0.0330, AX, 112)
    # top caps with a coin slot and a set screw round them, a parallax scale ring, a level on the tube
    e = K.find("TurretElev")
    K.coin(e, "+Z", (0, 0, AX + 0.0500), 0.0070, 0.0009, 0.0010)
    w = K.find("TurretWind")
    K.coin(w, "-X", (-0.0478, 0, AX), 0.0066, 0.0009, 0.0010)
    for a in (30, 150, 270):
        x, y = 0.0136 * math.cos(math.radians(a)), 0.0136 * math.sin(math.radians(a))
        K.screw((x, y, AX + 0.0200 + 0.0264), "Z", 1, 0.0011, 0.0004)
    y = 0.0880
    K.turned("LevelRing", [(0.0225, y - 0.0040), (0.0246, y - 0.0040), (0.0252, y - 0.0034), (0.0252, y + 0.0034),
                           (0.0246, y + 0.0040), (0.0225, y + 0.0040)], "Y", (0, 0, AX))
    lv = box(K.P + "_Level", -0.0075, 0.0075, y - 0.0032, y + 0.0032, AX + 0.0245, AX + 0.0300, M["graphite"], col)
    K.add(lv, 0.0007)
    K.turned("Vial", [(0, -0.0050), (0.0019, -0.0046), (0.0019, 0.0046), (0, 0.0050)], "X", (0, y + 0.0016, AX + 0.0292), "brass", 24)
    # four cap screws on each ring instead of one
    for ry in (-0.0600, 0.0600):
        for s in (1, -1):
            for dy in (-0.0058, 0.0058):
                K.screw((s * 0.0252, ry + dy, AX + 0.0048), "X", s, 0.0021, 0.0014)
    K.drop("CapScrew")
    return d, 2048


def thermal2(col, M):
    d = build_thermal(col, M)
    K = Kit("optic_thermal", col, M, d["body"])
    hs = K.find("Housing")
    hs.data.materials[0] = M["warm"]
    # cable from the battery box to a sealed socket on the flank, a dial, screws on the hood, a lens cover on the front
    K.turned("Socket", [(0, 0.0285), (0.0042, 0.0285), (0.0042, 0.0318), (0.0034, 0.0326), (0, 0.0326)], "X", (0, 0.0420, 0.0620), "gunmetal", 40)
    K.cable([(0.0318, 0.0400, 0.0420), (0.0330, 0.0520, 0.0450), (0.0380, 0.0540, 0.0540), (0.0372, 0.0460, 0.0615), (0.0316, 0.0420, 0.0620)], 0.0014)
    K.turned("Dial", [(0, -0.0285), (0.0088, -0.0285), (0.0088, -0.0300), (0.0082, -0.0304, "k"), (0.0082, -0.0345, "k"),
                      (0.0072, -0.0354), (0, -0.0354)], "X", (0, 0.0400, 0.0725), steps=96, knurl=0.0007)
    for x in (1, -1):
        for z in (1, -1):
            K.screw((x * 0.0215, -0.0838 - (0.0095 if z > 0 else 0.0028) * 0.9, 0.0520 + z * 0.0215), "Y", -1, 0.0018, 0.0010)
    # cooling fins on the right standing out of the old grooves
    for i in range(4):
        z = 0.0440 + i * 0.0080
        K.add(box(K.P + "_Fin%d" % i, -0.0312, -0.0280, -0.0375, 0.0075, z - 0.0011, z + 0.0011, M["graphite"], col), 0.0005)
    return d, 2048


SIGHTS = {"optic_reddot": reddot2, "optic_pistol_dot": pistol2, "optic_projector": projector2, "optic_1_3x": var2,
          "optic_2x": simple2, "optic_3x": prism2, "optic_4x": dmr2, "optic_sniper": sniper2, "optic_thermal": thermal2}


def planar_uv(o):
    """The lens picture laid flat on a lens, upright."""
    me = o.data
    lay = me.uv_layers.active or me.uv_layers.new(name="UVMap")
    zs = [v.co.z for v in me.vertices]
    cz, r = (min(zs) + max(zs)) / 2, (max(zs) - min(zs)) / 2
    for lp in me.loops:
        c = me.vertices[lp.vertex_index].co
        lay.data[lp.index].uv = (0.5 + c.x / r * 0.49, 0.5 + (c.z - cz) / r * 0.49)


def export(path, root, anim):
    G.select([root] + list(root.children_recursive))
    bpy.context.scene.frame_set(0)
    kw = dict(export_animations=True, export_animation_mode="ACTIONS", export_frame_range=True,
              export_force_sampling=True) if anim else dict(export_animations=False)
    bpy.ops.export_scene.gltf(filepath=path, export_format="GLB", use_selection=True, export_apply=True, export_yup=True,
                              export_extras=True, export_image_format="AUTO", **kw)
    G.log("exported", path, f"{os.path.getsize(path) / 1e6:.2f} MB")


def frame_picture(oid, parts, d, share, res=1080):
    """The eyepiece as the eye sees it, clear in the window: `share` of the picture's height is the window."""
    oc = parts["Ocular"]
    hold = bpy.data.materials.new("_hold")
    hold.use_nodes = True
    hold.node_tree.nodes.clear()
    h, out = hold.node_tree.nodes.new("ShaderNodeHoldout"), hold.node_tree.nodes.new("ShaderNodeOutputMaterial")
    hold.node_tree.links.new(h.outputs[0], out.inputs["Surface"])
    old = oc.data.materials[0]
    oc.data.materials[0] = hold
    eye = Vector(d["ads"]) + Vector((0, d["eye_relief"], 0))
    zs = [(oc.matrix_world @ v.co) for v in oc.data.vertices]
    r = max((v.z - eye.z) / (eye.y - v.y) for v in zs)
    sc = bpy.context.scene
    cd = bpy.data.cameras.new("Eye")
    cam = bpy.data.objects.new("Eye", cd)
    sc.collection.objects.link(cam)
    cd.sensor_fit, cd.clip_start = "VERTICAL", 0.005
    cd.angle = 2 * math.atan(r / share)
    cd.dof.use_dof, cd.dof.focus_distance, cd.dof.aperture_fstop = True, d["eye_relief"] + 0.006, 16.0
    cam.location, cam.rotation_euler = eye, (math.radians(90), 0, math.radians(180))
    sc.camera = cam
    # its own light: one soft lamp over the left shoulder, little from round it
    lamps = [o for o in sc.objects if o.type == "LIGHT"]
    for o in lamps:
        o.hide_render = True
    bg = next(n for n in sc.world.node_tree.nodes if n.type == "BACKGROUND").inputs[1]
    was, bg.default_value = bg.default_value, 0.30
    ld = bpy.data.lights.new("Eye", "AREA")
    ld.energy, ld.size = 0.55, 0.10
    lo = bpy.data.objects.new("EyeLamp", ld)
    lo.location = eye + Vector((0.16, 0.03, 0.20))
    lo.rotation_euler = (lo.location - Vector(d["ads"])).to_track_quat("Z", "Y").to_euler()
    sc.collection.objects.link(lo)
    sc.render.resolution_x, sc.render.resolution_y, sc.render.resolution_percentage = int(res * 1.5), res, 100
    sc.render.film_transparent = True
    sc.cycles.samples = 192
    sc.render.image_settings.file_format, sc.render.image_settings.color_mode = "PNG", "RGBA"
    p = os.path.join(GAME, "ui", "optics", "frame_%s.png" % oid.replace("optic_", ""))
    sc.render.filepath = p
    bpy.ops.render.render(write_still=True)
    sc.render.film_transparent = False
    bpy.data.objects.remove(lo)
    bg.default_value = was
    for o in lamps:
        o.hide_render = False
    bpy.data.objects.remove(cam)
    oc.data.materials[0] = old
    G.log("frame", p)


for oid, make in SIGHTS.items():
    if ONLY and oid not in ONLY:
        continue
    bc.reset_scene()
    col = bc.collection("ATT_" + oid)
    M = materials()
    d, size = make(col, M)
    root, parts, ads, (mn, mx) = finalize(oid, col, d)
    try:
        near_check(oid, dict(parts=parts, d=d, ads=ads, root=root))
    except Exception as e:  # noqa: BLE001
        print("near check:", e)
    for k in ("Objective", "Ocular"):
        if k in parts:
            planar_uv(parts[k])
    baked = [parts[k] for k in ("Body", "Flap_L", "Flap_R") if k in parts]
    for o in baked:
        bc.apply_modifiers(o)
    # the flaps are baked standing open, so their inner faces get their own light
    rest = {}
    for k in ("Flap_L", "Flap_R"):
        if k in parts:
            rest[k] = parts[k].rotation_quaternion.copy()
            parts[k].rotation_quaternion = Quaternion((0.0, 1.0, 0.0), math.radians(d["pivots"][k][1]))
    bpy.context.view_layer.update()
    G.atlas(baked, size=size)
    y0, y1, z0, z1, hw = boxes()[oid]
    k = os.path.join(SH, oid.replace("optic_", ""))
    G.bake(baked, "ATT_" + oid, WORK, size=size, bevel=0.0004, edge_m=0.0018 if oid in ("optic_1_3x", "optic_2x") else 0.0010, sheets=G.Sheets(
        left=k + "_left.png", right=k + "_right.png", top=k + "_top.png", rear=k + "_rear.png",
        box=(y0, y1, z0, z1), top_box=(y0, y1, -hw, hw), rear_box=(-hw, hw, z0, z1)))
    for f, q in rest.items():
        parts[f].rotation_quaternion = q
    G.log(oid, "body tris", sum(len(p.vertices) - 2 for o in baked for p in o.data.polygons))
    anim = bool(d.get("anim"))
    if anim:
        make_ads_anim(oid, parts, d)
    if not DRY:
        path = os.path.join(HERE, "ATT_" + oid + ".glb")
        export(path, root, anim)
        shutil.copyfile(path, os.path.join(GAME, "models", "weapons", "optics", "ATT_" + oid + ".glb"))
    if anim:
        bpy.context.scene.frame_set(ANIM_END)
    if PICS or FRAMES:
        G.studio()
        c = (mn + mx) / 2
        s = max((mx - mn).length, 0.05)
        n = os.path.join(R, oid.replace("optic_", "") + "_rework_%s.png")
        if "Hologram" in parts:
            parts["Hologram"].hide_render = True
        if PICS:
            G.shoot(n % "rear", c + Vector((0.42, 0.90, 0.42)).normalized() * s * 2.1, c, 36, (1600, 1000))
            G.shoot(n % "front", c + Vector((0.75, -0.85, 0.38)).normalized() * s * 2.1, c, 36, (1600, 1000))
            G.shoot(n % "right", c + Vector((-1.0, 0.35, 0.25)).normalized() * s * 2.1, c, 36, (1600, 1000))
        if FRAMES and oid in ("optic_1_3x", "optic_2x", "optic_3x"):
            frame_picture(oid, parts, d, 0.66)
