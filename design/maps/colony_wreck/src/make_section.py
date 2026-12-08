"""Draws section.svg: A-A along the scar through Hold Fore, the Furrow, the Bow and the gorge (true scale, with the
Bow's four settle stages), and B-B across the scar through Hold Fore to the Lantern crater (true scale)."""
import math
import os
from layout import BOW_STAGES, LIP_S

OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
CW, CH = 2000, 1060
INK = "#1d1f29"


def text(x, y, s, size=13, weight="normal", fill=INK, anchor="middle", halo=True, italic=False):
    st_ = "paint-order:stroke;stroke:#ffffff;stroke-width:4px;stroke-linejoin:round;" if halo else ""
    it = ' font-style="italic"' if italic else ""
    return (f'<text x="{x:.1f}" y="{y:.1f}" font-size="{size}" font-weight="{weight}" fill="{fill}" '
            f'text-anchor="{anchor}" style="{st_}"{it}>{s}</text>')


class Panel:
    def __init__(self, x0, y_top, u0, u1, z0, z1, px):
        self.x0, self.y_top, self.u0, self.u1, self.z0, self.z1, self.px = x0, y_top, u0, u1, z0, z1, px

    def X(self, u):
        return self.x0 + (u - self.u0) * self.px

    def Y(self, z):
        return self.y_top + (self.z1 - z) * self.px

    def pts(self, pts):
        return " ".join(f"{self.X(u):.1f},{self.Y(z):.1f}" for u, z in pts)

    def poly(self, pts, **kw):
        return f'<polygon points="{self.pts(pts)}" {" ".join(f"{k.replace(chr(95), chr(45))}={chr(34)}{v}{chr(34)}" for k, v in kw.items())}/>'

    def line(self, pts, **kw):
        return f'<polyline points="{self.pts(pts)}" fill="none" {" ".join(f"{k.replace(chr(95), chr(45))}={chr(34)}{v}{chr(34)}" for k, v in kw.items())}/>'

    def t(self, u, z, s, **kw):
        return text(self.X(u), self.Y(z), s, **kw)

    def frame(self, svg, title, sub):
        w = (self.u1 - self.u0) * self.px
        h = (self.z1 - self.z0) * self.px
        svg.append(f'<rect x="{self.x0}" y="{self.y_top}" width="{w}" height="{h}" fill="#dceefa"/>')
        svg.append(text(self.x0, self.y_top - 30, title, 19, "bold", anchor="start", halo=False))
        svg.append(text(self.x0, self.y_top - 10, sub, 12, anchor="start", halo=False, fill="#444"))
        for z in range(int(math.ceil(self.z0 / 4.0)) * 4, int(self.z1) + 1, 4):
            svg.append(f'<line x1="{self.x0}" y1="{self.Y(z):.1f}" x2="{self.x0 + w}" y2="{self.Y(z):.1f}" '
                       f'stroke="#ffffff" stroke-opacity="0.7" stroke-width="{1.6 if z == 0 else 0.6}"/>')
            svg.append(text(self.x0 - 6, self.Y(z) + 4, f"{z:+d}" if z else "0", 10, anchor="end", halo=False, fill="#555"))

    def border(self, svg):
        w = (self.u1 - self.u0) * self.px
        h = (self.z1 - self.z0) * self.px
        svg.append(f'<rect x="{self.x0}" y="{self.y_top}" width="{w}" height="{h}" fill="none" stroke="{INK}" stroke-width="2"/>')


svg = [f'<svg xmlns="http://www.w3.org/2000/svg" width="{CW}" height="{CH}" viewBox="0 0 {CW} {CH}" '
       f'font-family="Segoe UI, Arial, sans-serif">',
       f'<rect width="{CW}" height="{CH}" fill="#f6f4ee"/>',
       """<defs><pattern id="earth" width="12" height="12" patternUnits="userSpaceOnUse">
<rect width="12" height="12" fill="#c99a66"/><circle cx="3" cy="4" r="1.2" fill="#a97a4c"/><circle cx="9" cy="9" r="1" fill="#a97a4c"/></pattern>
<pattern id="rock" width="14" height="14" patternUnits="userSpaceOnUse"><rect width="14" height="14" fill="#9b958c"/>
<path d="M0 5 L7 2 L14 6 M3 14 L6 8 L12 11" stroke="#7d776e" fill="none"/></pattern>
<pattern id="glass" width="14" height="14" patternUnits="userSpaceOnUse"><rect width="14" height="14" fill="#a6ddd5"/>
<path d="M0 7 L6 4 L14 9" stroke="#6bb8b0" stroke-width="1" fill="none"/></pattern>
<marker id="arrk" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="6" markerHeight="6" orient="auto-start-reverse">
<path d="M0 0 L10 5 L0 10 z" fill="#1d1f29"/></marker>
<marker id="arrp" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse">
<path d="M0 0 L10 5 L0 10 z" fill="#7a3fc4"/></marker></defs>"""]
svg.append(text(40, 38, "HULLFALL (working name) · sections, true scale (no vertical exaggeration)", 26, "bold",
                anchor="start", halo=False))
svg.append(text(40, 62, "Status: a proposal. Heights in metres above the forest floor (0). Tilts are drawn at their real "
                "angles. Movement limits from movement.ron: walkable up to 46°, slides speed up downhill past 11.4° "
                "(slide friction 3.75 against gravity 19 × sin θ), mantle 2.2 m, jet rise 4.65 m (Heavy) to 5.65 m (Light), "
                "free fall 7 m.", 12, anchor="start", halo=False, fill="#444"))

# ================================================================ A-A
A = Panel(70, 140, 330, 702, -16, 48, 4.9)
A.frame(svg, "A-A  along the impact scar: Hold Fore, the Furrow, the Bow, the gorge",
        "s = metres along the scar (its first touch is s 0, off the left edge). Looking north-west. The Bow at start "
        "(solid), after settles 1 and 2 (dotted) and after settle 3 at 20:00 (dashed violet).")
ground = [(330, -4), (434, -4), (446, -6), (560, -6), (600, -4.5), (640, -2.5), (645, -2), (647, -12), (650, -12.5),
          (676, -12.5), (679, -12), (680.5, 0), (702, 0)]
svg.append(A.poly(ground + [(702, -16), (330, -16)], fill="url(#earth)", stroke="#8a5f35", stroke_width="1.5"))
svg.append(A.poly([(645, -2), (647, -12), (650, -12.5), (650, -16), (645, -16)], fill="url(#rock)"))
svg.append(A.poly([(676, -12.5), (679, -12), (680.5, 0), (684, 0), (684, -16), (676, -16)], fill="url(#rock)"))
svg.append(A.poly([(650, -12.5), (676, -12.5), (676, -11.6), (650, -11.6)], fill="#2ca8b6"))
svg.append(A.t(663, -15, "Silt River (wade; gravel bed −12.5)", size=10, italic=True, fill="#1c6a72"))
# the Anvil and its stair
svg.append(A.poly([(658, -12.5), (659, -8), (667, -8), (668, -12.5)], fill="#7d776e", stroke=INK, stroke_width="1.5"))
svg.append(A.line([(667, -8), (670, -6), (673, -4), (676, -2), (679.5, 0)], stroke=INK, stroke_width="2",
                  stroke_dasharray="4 2"))
svg.append(A.t(663, -6.3, "ANVIL −8", size=10, weight="bold"))
svg.append(A.t(690, -3, "recovery crew's stair", size=10, italic=True))
svg.append(A.t(692, 2.2, "WEST BANK 0", size=11, weight="bold"))

# Hold Fore (lengthwise, its centre line)
svg.append(A.poly([(349, -5), (434, -5), (434, 12), (420, 12), (414, 15), (404, 12), (349, 12)], fill="#efeee6",
                  stroke=INK, stroke_width="2.5"))
for z, lab in [(-2, "tank top −2"), (4, "mezzanine +4"), (8, "catwalk +8")]:
    svg.append(A.line([(351, z), (432, z)], stroke="#2e4678", stroke_width="2"))
    svg.append(A.t(354, z + 0.6, lab, size=10, anchor="start"))
svg.append(A.t(392, 0.6, "HOLD FORE · top deck +12 (split open)", size=12, weight="bold"))
# trolley rail and pod
svg.append(A.line([(352, 14.5), (432, 14.5)], stroke="#c97a00", stroke_width="3"))
svg.append(A.poly([(393, 8.6), (399, 8.6), (399, 11), (393, 11)], fill="#ee9834", stroke=INK, stroke_width="1.5"))
svg.append(A.line([(396, 11), (396, 14.5)], stroke=INK, stroke_width="1"))
svg.append(A.t(410, 16.5, "MV2 trolley rail +14.5, pod clears the mezzanine by 4.6 m", size=10, fill="#9a5c00"))
# spine gap (left edge) and the ramp
svg.append(A.poly([(330, -4), (335, -4), (335, 16), (330, 16)], fill="#efeee6", stroke=INK, stroke_width="2"))
svg.append(A.line([(335, 5), (349, 4)], stroke="#ffd23f", stroke_width="5"))
svg.append(A.line([(335, 16), (342, 19.5), (349, 12)], stroke="#7a3fc4", stroke_width="2", stroke_dasharray="4 3",
                  marker_end="url(#arrp)"))
svg.append(A.t(342, 22, "jet 14 m, drop 4", size=10, weight="bold", fill="#7a3fc4"))
svg.append(A.t(342, 1.2, "SW3 ramp", size=10, weight="bold", fill="#7a5a00"))
svg.append(A.t(330.5, 17.2, "AFT +16", size=9, weight="bold", anchor="start"))


# the Bow at each stage
def bow(k, pitch, slide):
    th = math.radians(pitch)
    over, back = 4 + slide, 86 - slide
    c, s_ = math.cos(th), math.sin(th)
    tip = (LIP_S + over * c, -2 - over * s_)
    stern = (LIP_S - back * c, -2 + back * s_)
    nrm = (s_, c)        # up from the keel

    def at(d, h):        # d metres along the keel from the stern, h up from it
        return (stern[0] + d * c + h * nrm[0], stern[1] - d * s_ + h * nrm[1])
    L = 90.0
    hull = [at(0, 0), at(L - 2, 0), at(L, 3), at(L - 4, 12), at(L - 12, 18), at(L - 26, 20), at(0, 20)]
    return hull, at, stern, tip


for k, clock, pitch, slide in BOW_STAGES:
    hull, at, stern, tip = bow(k, pitch, slide)
    if k == 0:
        svg.append(A.poly(hull, fill="#efeee6", stroke=INK, stroke_width="2.5"))
        for h, lab in [(3, "keel walk"), (9, "crew deck"), (15, None)]:
            d0 = 0 if h < 15 else 58
            svg.append(A.line([at(d0 + 1, h), at(86 - (2 if h == 3 else 8 if h == 9 else 16), h)], stroke="#2e4678",
                              stroke_width="2"))
            if lab:
                svg.append(A.t(*at(18, h + 0.7), lab, size=10, anchor="start"))
        svg.append(A.t(*at(66, 16), "bridge", size=10, weight="bold"))
        # bridge windows
        svg.append(A.line([at(72, 15.5), at(78, 15.5)], stroke="#4a7fb0", stroke_width="5"))
        # E4 crew pad
        bx, bz = at(62, 9)
        svg.append(f'<circle cx="{A.X(bx):.1f}" cy="{A.Y(bz) - 9:.1f}" r="9" fill="#2fbf71" stroke="#fff" stroke-width="2"/>')
        svg.append(text(A.X(bx), A.Y(bz) - 5, "E4", 9, "bold", fill="#fff", halo=False))
        # orange band
        svg.append(A.poly([at(4, 0), at(9, 0), at(9, 20), at(4, 20)], fill="#ee9834", stroke=INK, stroke_width="1"))
        svg.append(A.t(*at(40, 21.5), "THE BOW · stage 0: pitch 10°", size=12, weight="bold"))
        # keel spar and derrick
        svg.append(A.line([(520, -6), stern], stroke="#3e4250", stroke_width="6"))
        svg.append(A.t(528, 0, "keel spar 26°", size=10, italic=True, anchor="end"))
    else:
        dash = "7 5" if k == 3 else "2 4"
        col = "#7a3fc4" if k == 3 else "#8a7fa0"
        svg.append(A.poly(hull, fill="none", stroke=col, stroke_width="2.2" if k == 3 else "1.4", stroke_dasharray=dash))
        if k == 3:
            svg.append(A.t(576, 44, "stage 3 (20:00): pitch 22°, stern end +25.7", size=11,
                           weight="bold", fill="#7a3fc4", anchor="end"))
    svg.append(f'<circle cx="{A.X(tip[0]):.1f}" cy="{A.Y(tip[1]):.1f}" r="3.5" fill="{"#1d1f29" if k == 0 else "#7a3fc4"}"/>')
svg.append(A.t(628, -10.5, "nose tip: −2.7 → −3.9 → −5.7 → −8.0", size=10, fill="#7a3fc4", anchor="end"))
svg.append(A.line([(629, -10), (650, -6)], stroke="#7a3fc4", stroke_width="1.5", marker_end="url(#arrp)"))
# lip pivot
svg.append(f'<circle cx="{A.X(645):.1f}" cy="{A.Y(-2):.1f}" r="5" fill="#ffd23f" stroke="{INK}" stroke-width="1.5"/>')
svg.append(A.t(640, -5, "rim lip (pivot)", size=10, anchor="end"))
# derrick + Z2
svg.append(A.line([(518, -6), (521, 24), (524, -6)], stroke="#c97a00", stroke_width="2.5"))
for z in range(-2, 24, 4):
    svg.append(A.line([(518.4 + (z + 6) * 0.1, z), (523.6 - (z + 6) * 0.1, z + 2)], stroke="#c97a00", stroke_width="1"))
svg.append(A.line([(521, 24), (560, 25.5), (600, 30)], stroke="none"))
svg.append(A.line([(521, 24), (702, 6)], stroke=INK, stroke_width="1.6", stroke_dasharray="1 4", stroke_linecap="round",
                  marker_end="url(#arrk)"))
svg.append(A.t(521, 26, "derrick +24", size=10, weight="bold", fill="#9a5c00"))
svg.append(A.t(690, 9.5, "Z2 (171 m, to the west bank)", size=10, weight="bold", anchor="end"))
svg.append(A.t(497, -5.2, "THE FURROW −6", size=11, weight="bold"))
svg.append(A.t(392, -8.5, "scar floor −4", size=10, italic=True))
A.border(svg)

# stage table under A
ty = A.Y(-16) + 28
cols = [70, 140, 240, 310, 420, 530, 760]
heads = ["Stage", "Raid clock", "Pitch", "Nose tip (z)", "Stern end (z)", "Slide on the decks", "Getting across the gorge at the nose"]
rows = [
    ("0", "start", "10°", "−2.7", "+12.9", "fades (below 11.4°)", "west only: jet-hop 13 m down 5.3 m onto the Anvil"),
    ("1", "07:00", "14°", "−3.9", "+17.8", "+0.8 m/s² downhill", "west only: sprint-jump 5 m down 4.1 m"),
    ("2", "14:00", "18°", "−5.7", "+22.1", "+2.1 m/s²: a chute", "both ways: hop down 2.3 m, or jump and mantle up"),
    ("3", "20:00", "22°", "−8.0", "+25.7", "+3.4 m/s²: 13 m/s cap in 1 s", "both ways on foot: the nose rests on the Anvil"),
]
for x, h in zip(cols, heads):
    svg.append(text(x, ty, h, 12, "bold", anchor="start", halo=False))
for i, r in enumerate(rows):
    for x, v in zip(cols, r):
        svg.append(text(x, ty + 18 * (i + 1), v, 12, anchor="start", halo=False))
svg.append(text(1310, ty, "What else each settle does", 12, "bold", anchor="start", halo=False))
for i, s_ in enumerate(["20 s warning: groans, dust, lights flicker red", "the hull slides 4 m in 6 s; anyone inside rides it",
                        "stern-end entry over the keel spar: walk, mantle, jet, then gone", "two bulkheads jam shut, one jams open (stage 2)",
                        "E4 Bow Crew Pad switches off at stage 3"]):
    svg.append(text(1310, ty + 18 * (i + 1), "· " + s_, 12, anchor="start", halo=False))

# ================================================================ B-B
B = Panel(70, 700, -205, 185, -16, 26, 4.6)
B.frame(svg, "B-B  across the scar at Hold Fore (s 391), from the Recovery Camp (left, north-west) to the Lantern (right)",
        "t = metres across the scar, positive to the south-east. Hold Fore is rolled 18° to the south-east: its low side is dug 5 m into the floor.")
prof = [(-205, 1), (-160, 1), (-120, 0.4), (-80, 0), (-48, 0.5), (-38, 3), (-28, -4), (28, -4), (38, 3), (42, 3),
        (50, 0), (83, 0), (85, 1.5), (100, -6), (140, -6), (155, 1.5), (162, 0), (185, 0)]
svg.append(B.poly(prof + [(185, -16), (-205, -16)], fill="url(#earth)", stroke="#8a5f35", stroke_width="1.5"))
svg.append(B.poly([(85, 1.5), (100, -6), (140, -6), (155, 1.5), (151, 1.5), (138, -5), (102, -5), (89, 1.5)], fill="url(#glass)",
                  stroke="#4e9e98", stroke_width="1.5"))
# trees
for t_ in [-195, -110, -92, -70, -58, 60, 70, 78, 168, 178]:
    svg.append(B.line([(t_, 0), (t_, 5)], stroke="#78593f", stroke_width="4"))
    svg.append(f'<circle cx="{B.X(t_):.1f}" cy="{B.Y(9):.1f}" r="{4.4 * B.px:.1f}" fill="#5d9e64" stroke="{INK}" stroke-width="1.5"/>')
for t_ in [-50, 46]:  # burnt trees by the berms
    svg.append(B.line([(t_, 0), (t_, 7)], stroke="#6e625b", stroke_width="4"))
# camp
svg.append(B.poly([(-162, 1), (-156, 1), (-156, 3.9), (-162, 3.9)], fill="#5a6b8c", stroke=INK, stroke_width="1.5"))
svg.append(B.poly([(-162, 3.9), (-156, 3.9), (-156, 6.8), (-162, 6.8)], fill="#5a6b8c", stroke=INK, stroke_width="1.5"))
svg.append(B.line([(-146, 1), (-146, 9.6)], stroke=INK, stroke_width="2"))
svg.append(B.poly([(-148, 9.2), (-144, 9.2), (-144, 10.4), (-148, 10.4)], fill="#ffd45c", stroke=INK))
svg.append(B.t(-152, 16.5, "RECOVERY CAMP", size=12, weight="bold"))
svg.append(B.t(-152, 14.2, "cabins 2 high (+5.8), light tower", size=10, italic=True))
svg.append(B.t(-38, 4.6, "berm +3", size=10))
svg.append(B.t(38, 4.6, "berm +3", size=10))
svg.append(B.t(-62, -7, "scar floor −4 · its walls 35°, walkable", size=10, italic=True))

# Hold Fore rolled 18 deg
th = math.radians(-18)
cx, cz = 2.0, 4.0


def R(x, y):
    return (cx + x * math.cos(th) - y * math.sin(th), cz + x * math.sin(th) + y * math.cos(th))


hullB = [R(-15, -9), R(15, -9), R(15, 9), R(6, 9), R(4, 7), R(-4, 7), R(-6, 9), R(-15, 9)]
svg.append(B.poly(hullB, fill="#efeee6", stroke=INK, stroke_width="2.5"))
for y, x0, x1 in [(-6, -14, 14), (0, -14, 14), (4, -14, -6)]:
    svg.append(B.line([R(x0, y), R(x1, y)], stroke="#2e4678", stroke_width="2"))
svg.append(B.poly([R(8, 0), R(13, 0), R(13, 2.4), R(8, 2.4)], fill="#ee9834", stroke=INK, stroke_width="1"))
svg.append(B.poly([R(9, -6), R(13.5, -6), R(13.5, -3.6), R(9, -3.6)], fill="#ee9834", stroke=INK, stroke_width="1"))
svg.append(B.line([R(-12, 1.2), R(9, 1.2)], stroke="#7a3fc4", stroke_width="2", marker_end="url(#arrp)"))
svg.append(B.t(*R(-2, 2.6), "slide 18°: speeds up", size=10, weight="bold", fill="#7a3fc4"))
svg.append(B.t(-6, 19.5, "HOLD FORE (rolled 18°)", size=12, weight="bold"))
svg.append(B.t(*R(-10, 5.2), "catwalk", size=9))
svg.append(B.t(*R(-9, -5.2), "tank top", size=9))
svg.append(B.t(18, -12, "pods slid to the low side", size=10, italic=True, anchor="start"))
# crawler beside it
svg.append(B.poly([(-27, -4), (-20, -4), (-20, -1), (-27, -1)], fill="#f2a91d", stroke=INK, stroke_width="2"))
svg.append(B.poly([(-27, -1), (-24, -1), (-24, 1), (-27, 1)], fill="#f2a91d", stroke=INK, stroke_width="1.5"))
svg.append(B.t(-24, 2.5, "MV3 crawler", size=10, weight="bold", fill="#9a5c00"))
# junction box SW1b on the south flank
svg.append(B.poly([(20, -4), (22, -4), (22, -2), (20, -2)], fill="#ffd23f", stroke=INK, stroke_width="1.5"))
svg.append(B.t(22, -6.3, "SW1b junction", size=10, weight="bold", fill="#7a5a00"))

# Lantern
L_c, L_z = 120.0, -0.5
ang = math.radians(28)
pts = []
for i in range(40):
    a = 2 * math.pi * i / 40
    x, y = 13 * math.cos(a), 4.2 * math.sin(a)
    pts.append((L_c + x * math.cos(ang) - y * math.sin(ang), L_z + x * math.sin(ang) + y * math.cos(ang)))
svg.append(B.poly(pts, fill="#f4f7f2", stroke=INK, stroke_width="2.5"))
pts2 = [(L_c + x * math.cos(ang), L_z + x * math.sin(ang)) for x in (-9, 9)]
svg.append(B.line(pts2, stroke="#7fe8bd", stroke_width="5"))
svg.append(B.t(L_c, 12.8, "THE LANTERN (tip +10)", size=12, weight="bold", fill="#1f6e54"))
svg.append(B.t(L_c, -9.5, "glass crater floor −6 · E3 beam ring r 12", size=10, italic=True, fill="#1f6e54"))
svg.append(B.line([(108, -5.6), (132, -5.6)], stroke="#2fbf71", stroke_width="5"))
svg.append(B.t(L_c - 2, 3.6, "vault", size=9, weight="bold"))
# sightline from the hull's top to the crater
svg.append(B.line([R(-14, 9), (100, -5)], stroke="#c0182d", stroke_width="1.4", stroke_dasharray="6 4"))
svg.append(B.t(84, 16, "high deck sees the crater floor (≈110 m)", size=10, fill="#c0182d", weight="bold"))
B.border(svg)

# heights table
hy = B.Y(-16) + 34
svg.append(text(70, hy, "HEIGHT LAYERS (m)", 14, "bold", anchor="start", halo=False))
layers = [
    ["river bed −12.5 · gorge floor −12", "Anvil top −8", "Lantern crater floor −6", "Furrow floor −6",
     "scar floor −4", "forest floor 0 · berms +3"],
    ["Hold Fore: tank top −2, mezz +4, catwalk +8, top +12 (±4.6 across)", "Hold Aft: −1, +5, +10, top +16 (±2.1)",
     "spine ramp +5 → +4 · jet gap +16 → +12", "Tail: decks 0, +7, +14, roof +28 · bells Ø 12"],
    ["Bow: keel walk, crew deck (E4 ≈ +11), bridge (≈ +14)", "Bow stern end +12.9 → +25.7", "Lantern tip +10",
     "ridge crest +24 · Lookout +40 · Mast base +26", "ceiling clip +60"],
]
for c, col in enumerate(layers):
    for i, s_ in enumerate(col):
        svg.append(text(70 + c * 620, hy + 20 + 17 * i, "· " + s_, 12, anchor="start", halo=False))

svg.append("</svg>")
with open(os.path.join(OUT, "section.svg"), "w", encoding="utf-8") as f:
    f.write("\n".join(svg))
print("wrote section.svg")
