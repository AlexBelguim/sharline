"""Draws plan.svg (top-down layout) from layout.py. Render to PNG with render.py."""
import math
import os
from layout import *  # noqa: F401,F403

OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
PX, OX, OY = 1.6, 40.0, 92.0       # px per metre, map origin offsets
CW, CH = 2000, 1440                # canvas


def X(x):
    return OX + x * PX


def Y(y):
    return OY + (H - y) * PX


def P(p):
    return f"{X(p[0]):.1f},{Y(p[1]):.1f}"


def poly(pts, **kw):
    return f'<polygon points="{" ".join(P(p) for p in pts)}" {attrs(kw)}/>'


def line(pts, **kw):
    return f'<polyline points="{" ".join(P(p) for p in pts)}" fill="none" {attrs(kw)}/>'


def attrs(kw):
    return " ".join(f'{k.replace("_", "-")}="{v}"' for k, v in kw.items())


def text(x, y, s, size=13, weight="normal", fill="#1d1f29", anchor="middle", halo=True, italic=False, rot=0):
    st_ = "paint-order:stroke;stroke:#ffffff;stroke-width:4px;stroke-linejoin:round;" if halo else ""
    it = ' font-style="italic"' if italic else ""
    tr = f' transform="rotate({rot} {x:.1f} {y:.1f})"' if rot else ""
    return (f'<text x="{x:.1f}" y="{y:.1f}" font-size="{size}" font-weight="{weight}" fill="{fill}" '
            f'text-anchor="{anchor}" style="{st_}"{it}{tr}>{s}</text>')


def mtext(p, s, **kw):
    return text(X(p[0]), Y(p[1]), s, **kw)


def rect_st(s0, s1, t0, t1):
    return [q(s0, t0), q(s1, t0), q(s1, t1), q(s0, t1)]


def scar_poly(extra=0.0):
    left, right = [], []
    for s in range(0, 646, 5):
        w = width_at(s) + extra
        left.append(q(s, -w))
        right.append(q(s, w))
    return left + right[::-1]


def width_at(s):
    for (s0, w0), (s1, w1) in zip(SCAR_W, SCAR_W[1:]):
        if s0 <= s <= s1:
            return w0 + (w1 - w0) * (s - s0) / max(1e-6, s1 - s0)
    return SCAR_W[-1][1]


def offset_line(pts, d):
    """The river's bank: the polyline offset sideways by d metres (rough, per vertex)."""
    out = []
    for i, p in enumerate(pts):
        a = pts[max(0, i - 1)]
        b = pts[min(len(pts) - 1, i + 1)]
        dx, dy = b[0] - a[0], b[1] - a[1]
        l = math.hypot(dx, dy)
        out.append((p[0] - dy / l * d, p[1] + dx / l * d))
    return out


ROT = math.degrees(math.atan2(-D[1], D[0]))  # svg rotation of the scar axis (svg y points down)

svg = [f'<svg xmlns="http://www.w3.org/2000/svg" width="{CW}" height="{CH}" viewBox="0 0 {CW} {CH}" '
       f'font-family="Segoe UI, Arial, sans-serif">']
svg.append("""<defs>
<pattern id="trees" width="22" height="22" patternUnits="userSpaceOnUse">
  <rect width="22" height="22" fill="#4f8f5a"/><circle cx="5" cy="6" r="4.2" fill="#5d9e64"/>
  <circle cx="16" cy="15" r="4.6" fill="#5d9e64"/><circle cx="15" cy="4" r="2.4" fill="#447d4e"/>
  <circle cx="6" cy="17" r="2.6" fill="#447d4e"/></pattern>
<pattern id="burnt" width="18" height="18" patternUnits="userSpaceOnUse">
  <rect width="18" height="18" fill="#c3bab0"/><circle cx="4" cy="5" r="1.8" fill="#6e625b"/>
  <circle cx="13" cy="12" r="1.8" fill="#6e625b"/><line x1="9" y1="2" x2="12" y2="7" stroke="#8a7d74" stroke-width="1.2"/></pattern>
<pattern id="bosshatch" width="10" height="10" patternUnits="userSpaceOnUse" patternTransform="rotate(45)">
  <rect width="10" height="10" fill="none"/><line x1="0" y1="0" x2="0" y2="10" stroke="#d8453b" stroke-width="3" opacity="0.55"/></pattern>
<pattern id="glass" width="14" height="14" patternUnits="userSpaceOnUse">
  <rect width="14" height="14" fill="#a6ddd5"/><path d="M0 7 L6 4 L14 9 M6 4 L8 0" stroke="#6bb8b0" stroke-width="1" fill="none"/></pattern>
<marker id="arr" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse">
  <path d="M0 0 L10 5 L0 10 z" fill="#c97a00"/></marker>
<marker id="arrk" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="6" markerHeight="6" orient="auto-start-reverse">
  <path d="M0 0 L10 5 L0 10 z" fill="#1d1f29"/></marker>
<marker id="arrp" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="6" markerHeight="6" orient="auto-start-reverse">
  <path d="M0 0 L10 5 L0 10 z" fill="#7a3fc4"/></marker>
</defs>""")
svg.append(f'<rect width="{CW}" height="{CH}" fill="#f6f4ee"/>')
svg.append('<rect x="1658" y="76" width="342" height="1330" fill="#ffffff"/>')

# title
svg.append(text(40, 36, "HULLFALL (working name) · the crashed hauler map · top-down plan", 26, "bold", anchor="start",
                halo=False))
svg.append(text(40, 62, "Status: a proposal. Play area 1000 × 800 m (0.8 km², 56 % of Landfall Valley) · design frame: "
                "metres, x east, y north, origin SW corner · grid 50 m · s = metres along the impact scar from its "
                "first touch (NE), t = across it", 14, anchor="start", halo=False, fill="#444"))

# map frame + forest
svg.append(f'<rect x="{X(0)}" y="{Y(H)}" width="{W * PX}" height="{H * PX}" fill="url(#trees)"/>')

# ridge (north): banded contours
for crest_off, col in [(0, "#6a9e62"), (30, "#7fae6c"), (60, "#93bd77")]:
    pts = [(280, 800)]
    for x in range(280, 1001, 40):
        y = 690 + crest_off + 14 * math.sin(x / 70.0) + (0 if x > 340 else (340 - x) * 0.9)
        pts.append((x, min(800, y)))
    pts.append((1000, 800))
    svg.append(poly(pts, fill=col, opacity="0.55"))
svg.append(mtext((850, 748), "NORTH RIDGE  +24 m crest", size=13, weight="bold", fill="#3e5f36"))

# clearings
def blob(c, r, fill, n=14, wob=0.18, seed=1):
    pts = []
    for i in range(n):
        a = 2 * math.pi * i / n
        rr = r * (1 + wob * math.sin(3 * a + seed) + 0.5 * wob * math.cos(5 * a + seed))
        pts.append((c[0] + rr * math.cos(a), c[1] + rr * math.sin(a)))
    return poly(pts, fill=fill, stroke="#7aa868", stroke_width="1")


for c, r in [((540, 600), 58), ((905, 430), 62), ((485, 135), 55), ((118, 520), 34), ((58, 198), 40),
             ((976, 118), 30), ((742, 196), 22), ((430, 735), 26), ((700, 762), 26)]:
    svg.append(blob(c, r, "#a9cf86", seed=c[0] % 7))

# burnt woods around the Ember Field and the Tail
svg.append(poly([q(s, -62 - 14 * math.sin(s / 23.0)) for s in range(50, 301, 10)]
                + [q(s, 66 + 12 * math.cos(s / 19.0)) for s in range(300, 49, -10)],
                fill="url(#burnt)", stroke="#8a7d74", stroke_width="1"))

# roads
for name, pts in ROADS:
    svg.append(line(pts, stroke="#8c7d63", stroke_width="9", stroke_linejoin="round", stroke_linecap="round"))
    svg.append(line(pts, stroke="#e3d8bd", stroke_width="6", stroke_linejoin="round", stroke_linecap="round"))

# gorge + river
rim_e = offset_line(RIVER, -17)
rim_w = offset_line(RIVER, 17)
svg.append(poly(rim_e + rim_w[::-1], fill="#9b958c", stroke="#5c5750", stroke_width="1.5"))
svg.append(line(RIVER, stroke="#2ca8b6", stroke_width=f"{12 * PX}", stroke_linejoin="round"))
svg.append(line(RIVER, stroke="#7fd3d6", stroke_width="2", stroke_dasharray="8 10"))
svg.append(mtext((205, 700), "SILT RIVER GORGE", size=12, weight="bold", fill="#2a6f78", rot=-78))
svg.append(mtext((380, 175), "gorge 34 m wide, floor −12", size=11, fill="#2a6f78", italic=True, rot=-55))

# scar
svg.append(poly(scar_poly(8), fill="#b0804f", opacity="0.9"))      # berms / walls
svg.append(poly(scar_poly(0), fill="#d3a46f", stroke="#8a5f35", stroke_width="1.2"))
svg.append(poly([q(s, -width_at(s) + 4) for s in range(FURROW[0], FURROW[1] + 1, 5)]
                + [q(s, width_at(s) - 4) for s in range(FURROW[1], FURROW[0] - 1, -5)], fill="#c18e5b"))
svg.append(text(X(q(470, -46)[0]), Y(q(470, -46)[1]), "THE IMPACT SCAR  floor −4, berms +3", 13, "bold",
                fill="#6b4422", rot=ROT - 180 if ROT > 90 else ROT))

# ember field fires
for fid, s, t, r, ph in FIRES:
    c = q(s, t)
    svg.append(f'<circle cx="{X(c[0]):.1f}" cy="{Y(c[1]):.1f}" r="{r * PX:.1f}" fill="#ff8a3a" opacity="0.8" '
               f'stroke="#d0421b" stroke-width="2"/>')
    svg.append(f'<circle cx="{X(c[0]):.1f}" cy="{Y(c[1]):.1f}" r="{r * PX * 0.45:.1f}" fill="#ffd45c"/>')
    svg.append(mtext((c[0], c[1] - r - 3), fid, size=10, weight="bold", fill="#a8300f"))
svg.append(mtext(q(180, -48), "EMBER FIELD", size=15, weight="bold", fill="#a8300f"))
svg.append(mtext(q(180, -40), "burning debris · fuel pools cycle (MV4)", size=11, fill="#a8300f", italic=True))

# debris scatter
import random
rnd = random.Random(7)
for _ in range(70):
    s = rnd.uniform(105, 560)
    t = rnd.uniform(-1, 1) * (width_at(s) - 3)
    c = q(s, t)
    if any(h[2] - 2 < s < h[3] + 2 and h[4] - 2 < t < h[5] + 2 for h in HULLS):
        continue
    a = rnd.uniform(0, 180)
    w, h_ = rnd.uniform(3, 9), rnd.uniform(2, 4)
    svg.append(f'<rect x="{X(c[0]) - w:.1f}" y="{Y(c[1]) - h_:.1f}" width="{2 * w:.1f}" height="{2 * h_:.1f}" '
               f'fill="#e9e6dc" stroke="#2a2c36" stroke-width="1" transform="rotate({a:.0f} {X(c[0]):.1f} {Y(c[1]):.1f})"/>')
# stray debris off the scar
for c, lab in [((660, 690), "pod in the pines"), ((880, 470), "hull plate through a house"), ((300, 470), "drive fin")]:
    svg.append(f'<rect x="{X(c[0]) - 7}" y="{Y(c[1]) - 4}" width="14" height="8" fill="#e9e6dc" stroke="#2a2c36"/>')
    svg.append(mtext((c[0], c[1] - 9), lab, size=10, italic=True, fill="#333"))

# hulls
for hid, name, s0, s1, t0, t1 in HULLS:
    svg.append(poly(rect_st(s0, s1, t0, t1), fill="#efeee6", stroke="#1d1f29", stroke_width="2.5"))
    # orange band near the ends, slate keel line
    svg.append(poly(rect_st(s0 + 4, s0 + 9, t0, t1), fill="#ee9834", stroke="#1d1f29", stroke_width="1"))
    svg.append(line([q(s0, (t0 + t1) / 2), q(s1, (t0 + t1) / 2)], stroke="#2e4678", stroke_width="2",
                    stroke_dasharray="6 5"))
# split cargo bays on the holds (dark slots)
for s0, s1 in [(258, 330), (356, 428)]:
    for k in range(5):
        a = s0 + k * (s1 - s0) / 5 + 2
        svg.append(poly(rect_st(a, a + (s1 - s0) / 5 - 5, -6, 6), fill="#6b6658", stroke="#1d1f29", stroke_width="1"))
# engine bells behind the tail
for t in (-14, 0, 14):
    c = q(22, t)
    svg.append(f'<circle cx="{X(c[0]):.1f}" cy="{Y(c[1]):.1f}" r="{6 * PX:.1f}" fill="#8f96a4" stroke="#1d1f29" stroke-width="2"/>')
    svg.append(f'<circle cx="{X(c[0]):.1f}" cy="{Y(c[1]):.1f}" r="{3.5 * PX:.1f}" fill="#3e4250"/>')
# bow stage 3 outline (dashed)
svg.append(poly(rect_st(560 + 16, 649 + 11, -16, 16), fill="none", stroke="#7a3fc4", stroke_width="2",
                stroke_dasharray="7 5"))
svg.append(line([q(612, 22), q(632, 22)], stroke="#7a3fc4", stroke_width="3", marker_end="url(#arrp)"))
svg.append(mtext(q(575, 60), "MV1 THE SETTLE", size=12, weight="bold", fill="#7a3fc4"))
svg.append(mtext(q(575, 68), "slides 4 m, tips 4° more at 07:00, 14:00, 20:00", size=10, fill="#7a3fc4", italic=True))
# keel spar
svg.append(line([q(SPAR[0], 0), q(SPAR[1], 0)], stroke="#3e4250", stroke_width="5"))
# hull labels
for hid, name, s0, s1, t0, t1 in HULLS:
    c = q((s0 + s1) / 2, (t0 + t1) / 2)
sub = {"tail": "engines · drive room · cell racks", "aft": "rolled 8° · cargo bays split open",
       "fore": "rolled 18° · the drift deck", "bow": "nose-down 10° → 22° · bridge"}
CALL = {"tail": (q(62, -60), q(62, -22)), "aft": (q(282, 50), q(282, 15)), "fore": (q(398, -62), q(398, -13)),
        "bow": (q(598, -52), q(598, -16))}
for hid, name, s0, s1, t0, t1 in HULLS:
    p, a = CALL[hid]
    svg.append(line([p, a], stroke="#1d1f29", stroke_width="1"))
    svg.append(mtext((p[0], p[1] + 3), f"{name}  [{POIS[hid][2]}]", size=14, weight="bold"))
    svg.append(mtext((p[0], p[1] - 9), sub[hid], size=10, italic=True))
svg.append(mtext(q(545, -9), "keel spar", size=10, italic=True))

# the Anvil and the west stair
an = q(663, 0)
svg.append(f'<circle cx="{X(an[0]):.1f}" cy="{Y(an[1]):.1f}" r="{6 * PX:.1f}" fill="#7d776e" stroke="#1d1f29" stroke-width="1.5"/>')
svg.append(line([an, q(681, -2)], stroke="#1d1f29", stroke_width="2.5", stroke_dasharray="3 2"))
svg.append(text(X(an[0]) - 14, Y(an[1]) + 26, "THE ANVIL", 11, "bold", fill="#333", anchor="end"))
svg.append(text(X(an[0]) - 14, Y(an[1]) + 38, "rock stack, top −8", 10, fill="#333", anchor="end", italic=True))

# Lantern crater
L = LANTERN
svg.append(f'<circle cx="{X(L[0]):.1f}" cy="{Y(L[1]):.1f}" r="{35 * PX:.1f}" fill="#8a6a4a" opacity="0.6"/>')
svg.append(f'<circle cx="{X(L[0]):.1f}" cy="{Y(L[1]):.1f}" r="{31 * PX:.1f}" fill="url(#glass)" stroke="#4e9e98" stroke-width="2"/>')
svg.append(f'<circle cx="{X(L[0]):.1f}" cy="{Y(L[1]):.1f}" r="{12 * PX:.1f}" fill="none" stroke="#2fbf71" stroke-width="3" stroke-dasharray="6 4"/>')
svg.append(f'<ellipse cx="{X(L[0]):.1f}" cy="{Y(L[1]):.1f}" rx="{13 * PX:.1f}" ry="{4.2 * PX:.1f}" fill="#f4f7f2" '
           f'stroke="#1d1f29" stroke-width="2.5" transform="rotate(-35 {X(L[0]):.1f} {Y(L[1]):.1f})"/>')
svg.append(f'<ellipse cx="{X(L[0]):.1f}" cy="{Y(L[1]):.1f}" rx="{8 * PX:.1f}" ry="{1.2 * PX:.1f}" fill="#7fe8bd" '
           f'transform="rotate(-35 {X(L[0]):.1f} {Y(L[1]):.1f})"/>')
svg.append(mtext((L[0], L[1] - 62), "THE LANTERN", size=15, weight="bold", fill="#1f6e54"))
svg.append(mtext((L[0], L[1] - 46), "glass crater, floor −6", size=10, italic=True, fill="#1f6e54"))
# boss area
svg.append(f'<circle cx="{X(L[0]):.1f}" cy="{Y(L[1]):.1f}" r="{52 * PX:.1f}" fill="url(#bosshatch)" stroke="#d8453b" stroke-width="2"/>')
lairs = [b[1] for b in BOSS_LAIRS]
svg.append(line(lairs + [lairs[0]], stroke="#d8453b", stroke_width="2", stroke_dasharray="2 6", stroke_linecap="round"))
for name, p, ch in BOSS_LAIRS:
    svg.append(f'<path d="M{X(p[0]):.1f} {Y(p[1]) - 10:.1f} l9 16 h-18 z" fill="#d8453b" stroke="#1d1f29" stroke-width="1.5"/>')
    off = {"crater": (0, 13), "bridge": (-4, -12), "core": (4, -22)}[name]
    svg.append(mtext((p[0] + off[0], p[1] + off[1]), f"boss {int(ch * 100)} %", size=11, weight="bold", fill="#b0281f"))

# Recovery camp details: cabins, light towers, pad base, crawler depot
for dx, dy, w, h_ in [(-30, 10, 12, 6), (-30, 0, 12, 6), (-14, 18, 12, 6), (8, 22, 6, 12), (20, -10, 16, 10)]:
    c = (540 + dx, 600 + dy)
    svg.append(f'<rect x="{X(c[0]):.1f}" y="{Y(c[1]):.1f}" width="{w * PX:.1f}" height="{h_ * PX:.1f}" fill="#5a6b8c" stroke="#1d1f29"/>')

# POI labels
lab = {
    "camp": ((540, 650), "RECOVERY CAMP", "salvage contractor's camp · crawler depot"),
    "lookout": ((430, 778), "FIRE LOOKOUT", "tower platform +40"),
    "pinewatch": ((905, 492), "PINEWATCH", "hamlet · clinic · store"),
    "sawmill": ((485, 192), "SAWMILL", "mill shed · log decks"),
    "lifeboat": ((742, 225), "THE LIFEBOAT", "sealed escape capsule"),
    "ranger": ((118, 556), "RANGER POST", "west bank"),
    "furrow": ((q(495, 44)), "THE FURROW", "torn trench · derrick (Z2)"),
}
for pid, (p, name, s) in lab.items():
    tier = POIS[pid][2]
    svg.append(mtext(p, f"{name}  [{tier}]", size=14, weight="bold"))
    svg.append(mtext((p[0], p[1] - 10), s, size=10, italic=True))
for pid in ["tail", "aft", "fore", "bow", "lantern", "ember"]:
    pass

# tiers on hull labels
tiers = {"lantern": (L[0] + 62, L[1] + 4)}
for pid, p in tiers.items():
    svg.append(mtext(p, f"[{POIS[pid][2]}]", size=12, weight="bold", fill="#7a4a00"))

# crossings
for cid, (name, p) in CROSSINGS.items():
    if cid == "AN":
        continue
    svg.append(f'<rect x="{X(p[0]) - 30}" y="{Y(p[1]) - 5}" width="60" height="10" fill="#c9b48a" stroke="#1d1f29" '
               f'stroke-width="1.5" transform="rotate({(-20 if cid == "FB" else -30)} {X(p[0])} {Y(p[1])})"/>')
    svg.append(mtext((p[0] + 4, p[1] + 14), name.upper(), size=11, weight="bold", fill="#333"))

# crawler loop
svg.append(line(CRAWLER, stroke="#c97a00", stroke_width="3", stroke_dasharray="10 6"))
for i in (2, 6, 10, 14):
    a, b = CRAWLER[i], CRAWLER[i + 1]
    m1 = (a[0] + (b[0] - a[0]) * 0.45, a[1] + (b[1] - a[1]) * 0.45)
    m2 = (a[0] + (b[0] - a[0]) * 0.55, a[1] + (b[1] - a[1]) * 0.55)
    svg.append(line([m1, m2], stroke="#c97a00", stroke_width="3", marker_end="url(#arr)"))
cr = q(200, -22)
svg.append(f'<rect x="{X(cr[0]) - 11}" y="{Y(cr[1]) - 6}" width="22" height="12" fill="#f2a91d" stroke="#1d1f29" '
           f'stroke-width="2" transform="rotate({ROT:.0f} {X(cr[0]):.1f} {Y(cr[1]):.1f})"/>')
svg.append(mtext(q(150, 88), "MV3 salvage crawler loop", size=12, weight="bold", fill="#9a5c00"))
svg.append(mtext(q(150, 80), "2.5 m/s · ~8 min loop · rideable", size=10, italic=True, fill="#9a5c00"))

# hold trolley
svg.append(line([q(352, 10), q(431, 10)], stroke="#c97a00", stroke_width="3", marker_end="url(#arr)",
                marker_start="url(#arr)"))
svg.append(mtext(q(442, 6), "MV2", size=11, weight="bold", fill="#9a5c00"))


# switches
def switch(p, lab_, dy=-12):
    svg.append(f'<rect x="{X(p[0]) - 6}" y="{Y(p[1]) - 6}" width="12" height="12" fill="#ffd23f" stroke="#1d1f29" stroke-width="2"/>')
    svg.append(mtext((p[0], p[1] - dy / PX * -1 + 0), "", size=1))
    svg.append(text(X(p[0]), Y(p[1]) + dy, lab_, 11, "bold", fill="#5c4300"))


switch(q(48, -12), "SW1a", -10)
switch(q(370, 19), "SW1b junction", 20)
switch(q(80, 21), "valve V1", 20)
switch(q(98, -21), "valve V2", -10)
switch(q(342, -14), "SW3", -10)
# power cable from the tail to the Lantern
svg.append(line([q(48, -12), q(100, 26), q(250, 27), q(370, 19), LANTERN], stroke="#ffd23f", stroke_width="2.5",
                stroke_dasharray="2 4"))
# bulkheads
for s, t in [(270, 0), (315, 0), (370, 0), (412, 0), (585, 0), (612, 0), (630, 0), (45, 0), (90, 0)]:
    a, b = q(s, -6), q(s, 6)
    svg.append(line([a, b], stroke="#ffd23f", stroke_width="4"))
    svg.append(line([a, b], stroke="#1d1f29", stroke_width="1"))

# ziplines
for zid, a, b, note in ZIPLINES:
    svg.append(line([a[:2], b[:2]], stroke="#1d1f29", stroke_width="2", stroke_dasharray="1 5",
                    stroke_linecap="round", marker_end="url(#arrk)"))
    m = ((a[0] + b[0]) / 2, (a[1] + b[1]) / 2)
    svg.append(mtext((m[0], m[1] + 4), zid, size=12, weight="bold"))

# jet gaps
for p, lab_ in [(q(318, -44), "spine gap 14 m (jet or SW3 ramp)"), (q(690, 22), "jet hop onto the Anvil")]:
    svg.append(mtext(p, lab_, size=10, weight="bold", fill="#7a3fc4"))

# extracts
for eid, (name, p, kind, who, cond) in EXTRACTS.items():
    svg.append(f'<circle cx="{X(p[0]):.1f}" cy="{Y(p[1]):.1f}" r="13" fill="#2fbf71" stroke="#ffffff" stroke-width="3"/>')
    svg.append(text(X(p[0]), Y(p[1]) + 5, eid, 12, "bold", fill="#ffffff", halo=False))
    off = {"E1": (0, -22), "E2": (0, 22), "E3": (78, -14), "E4": (-70, 34), "E5": (-10, 22)}[eid]
    svg.append(text(X(p[0]) + off[0], Y(p[1]) - off[1], f"{eid} {name.upper()}", 12, "bold", fill="#13703f"))
    svg.append(text(X(p[0]) + off[0], Y(p[1]) - off[1] + 13, f"{kind} · {who}", 10, fill="#13703f", italic=True))

# spawns
for sid, (name, side, x0, y0, x1, y1, sixteen) in SPAWNS.items():
    fill = "#9bb6f2" if sixteen else "#3d6fd9"
    svg.append(f'<rect x="{X(x0)}" y="{Y(y1)}" width="{(x1 - x0) * PX}" height="{(y1 - y0) * PX}" fill="{fill}" '
               f'stroke="#1d3f8a" stroke-width="2"{" stroke-dasharray=\"6 4\"" if sixteen else ""}/>')
    cx, cy = (x0 + x1) / 2, (y0 + y1) / 2
    if x0 == 0:
        svg.append(text(X(x1) + 6, Y(cy) + 4, f"{sid} {name}", 12, "bold", fill="#1d3f8a", anchor="start"))
    elif x1 == W:
        svg.append(text(X(x0) - 6, Y(cy) + 4, f"{sid} {name}", 12, "bold", fill="#1d3f8a", anchor="end"))
    elif y0 == 0:
        svg.append(text(X(cx), Y(y1) - 8, f"{sid} {name}", 12, "bold", fill="#1d3f8a"))
    else:
        svg.append(text(X(cx), Y(y0) + 18, f"{sid} {name}", 12, "bold", fill="#1d3f8a"))
    # drop pods
    for k in range(3):
        px = x0 + (x1 - x0) * (k + 1) / 4 if (x1 - x0) > 20 else (x0 + x1) / 2
        py = (y0 + y1) / 2 if (x1 - x0) > 20 else y0 + (y1 - y0) * (k + 1) / 4
        svg.append(f'<circle cx="{X(px):.1f}" cy="{Y(py):.1f}" r="3.5" fill="#ffffff" stroke="#1d3f8a" stroke-width="1.5"/>')

# PvE and AI players
for kind, p, lab_ in PVE:
    col = {"dogs": "#d8453b", "drone": "#e0708a", "turret": "#8c2a24", "walker": "#5e1712"}[kind]
    sym = {"dogs": "D", "drone": "R", "turret": "T", "walker": "W"}[kind]
    svg.append(f'<path d="M{X(p[0]):.1f} {Y(p[1]) - 9:.1f} l8 14 h-16 z" fill="{col}" stroke="#ffffff" stroke-width="1.5"/>')
    svg.append(text(X(p[0]), Y(p[1]) + 3, sym, 8, "bold", fill="#ffffff", halo=False))
for p in AI_PLAYERS:
    svg.append(f'<path d="M{X(p[0]):.1f} {Y(p[1]) - 8:.1f} l7 8 l-7 8 l-7 -8 z" fill="#6b6f80" stroke="#ffffff" stroke-width="1.5"/>')

# key sightlines
SIGHT = [((430, 735), POIS["fore"][1], "L1 336 m"), ((700, 762), POIS["aft"][1], "L2 295 m"),
         (q(636, 0), (150, 330), "L3 bridge → west bank 210 m"), (q(30, 0), q(240, 0), "L4 Tail roof → Ember 210 m")]
for a, b, lab_ in SIGHT:
    svg.append(line([a, b], stroke="#c0182d", stroke_width="1.4", opacity="0.85"))
    m = (a[0] * 0.4 + b[0] * 0.6, a[1] * 0.4 + b[1] * 0.6)
    svg.append(mtext((m[0] + 6, m[1]), lab_, size=10, weight="bold", fill="#c0182d"))

# grid labels
for x in range(0, 1001, 100):
    svg.append(f'<line x1="{X(x)}" y1="{Y(0)}" x2="{X(x)}" y2="{Y(H)}" stroke="#ffffff" stroke-opacity="0.18" stroke-width="1"/>')
    svg.append(text(X(x), Y(0) + 18, str(x), 11, fill="#555", halo=False))
for y in range(0, 801, 100):
    svg.append(f'<line x1="{X(0)}" y1="{Y(y)}" x2="{X(W)}" y2="{Y(y)}" stroke="#ffffff" stroke-opacity="0.18" stroke-width="1"/>')
    svg.append(text(X(0) - 6, Y(y) + 4, str(y), 11, fill="#555", anchor="end", halo=False))
svg.append(f'<rect x="{X(0)}" y="{Y(H)}" width="{W * PX}" height="{H * PX}" fill="none" stroke="#1d1f29" stroke-width="3"/>')

# boundary notes
svg.append(text(X(500), Y(H) - 8, "BOUNDARY: the ridge's far slope, dense pine (clip)", 11, italic=True, fill="#444", halo=False))
svg.append(text(X(500), Y(0) + 34, "BOUNDARY: dense old forest and a deer fence (clip)", 11, italic=True, fill="#444", halo=False))

# scale bar + north arrow
sx, sy = 1690, 1100
for i in range(3):
    svg.append(f'<rect x="{sx + i * 50 * PX}" y="{sy}" width="{50 * PX}" height="8" fill="{"#1d1f29" if i % 2 == 0 else "#ffffff"}" stroke="#1d1f29"/>')
    svg.append(text(sx + i * 50 * PX, sy - 4, str(i * 50), 11, "bold"))
svg.append(text(sx + 150 * PX, sy - 4, "150 m", 11, "bold"))
svg.append(text(sx, sy - 22, "SCALE (1.6 px = 1 m)", 11, "bold", anchor="start", halo=False))
nx, ny = 1966, 1100
svg.append(f'<path d="M{nx} {ny - 34} l12 30 l-12 -8 l-12 8 z" fill="#1d1f29" stroke="#ffffff" stroke-width="2"/>')
svg.append(text(nx, ny + 12, "N", 16, "bold"))

# ---------------------------------------------------------------- legend
lx = 1668
ly = 100
svg.append(f'<rect x="{lx - 10}" y="{ly - 24}" width="{CW - lx}" height="{CH - ly - 10}" fill="none" stroke="#c9c5bb"/>')
svg.append(text(lx, ly, "LEGEND", 18, "bold", anchor="start", halo=False))
y = ly + 26


def leg(sw, label, sub_=None):
    global y
    svg.append(sw.format(x=lx, y=y))
    svg.append(text(lx + 40, y + 5, label, 12, anchor="start", halo=False))
    if sub_:
        y += 15
        svg.append(text(lx + 40, y + 5, sub_, 10, anchor="start", halo=False, fill="#555", italic=True))
    y += 22


leg('<rect x="{x}" y="{y}" width="30" height="12" fill="url(#trees)" transform="translate(0,-6)"/>', "forest (pine and round trees)")
leg('<rect x="{x}" y="{y}" width="30" height="12" fill="#a9cf86" transform="translate(0,-6)"/>', "clearing / POI ground")
leg('<rect x="{x}" y="{y}" width="30" height="12" fill="url(#burnt)" transform="translate(0,-6)"/>', "burnt woods (open lines)")
leg('<rect x="{x}" y="{y}" width="30" height="12" fill="#d3a46f" stroke="#8a5f35" transform="translate(0,-6)"/>', "impact scar (−4), berms (+3)")
leg('<rect x="{x}" y="{y}" width="30" height="12" fill="#9b958c" transform="translate(0,-6)"/>', "gorge (−12) and river")
leg('<rect x="{x}" y="{y}" width="30" height="12" fill="#efeee6" stroke="#1d1f29" stroke-width="2" transform="translate(0,-6)"/>', "hull section (walkable inside)")
leg('<rect x="{x}" y="{y}" width="30" height="12" fill="none" stroke="#7a3fc4" stroke-dasharray="5 3" stroke-width="2" transform="translate(0,-6)"/>', "the Bow after the third settle")
leg('<circle cx="{x}" cy="{y}" r="7" fill="#ff8a3a" stroke="#d0421b" stroke-width="2" transform="translate(15,0)"/>', "fuel-pool fire (cycles, MV4)")
leg('<line x1="{x}" y1="{y}" x2="{x}" y2="{y}" stroke="#c97a00" stroke-width="3" stroke-dasharray="8 5" transform="translate(0,0)"/><path d="M{x} {y} h30" stroke="#c97a00" stroke-width="3" stroke-dasharray="8 5"/>', "scripted mover path (MV2, MV3)")
leg('<rect x="{x}" y="{y}" width="12" height="12" fill="#ffd23f" stroke="#1d1f29" stroke-width="2" transform="translate(9,-6)"/>', "switch / valve (SW1-SW3, V1-V2)")
leg('<path d="M{x} {y} h30" stroke="#ffd23f" stroke-width="5"/>', "bulkhead door (SW2, F to close)")
leg('<path d="M{x} {y} h30" stroke="#ffd23f" stroke-width="2.5" stroke-dasharray="2 4"/>', "Lantern power cable (lights up)")
leg('<path d="M{x} {y} h30" stroke="#1d1f29" stroke-width="2" stroke-dasharray="1 5" stroke-linecap="round"/>', "zipline (Z1-Z4), arrow = way down")
leg('<path d="M{x} {y} h30" stroke="#e3d8bd" stroke-width="6"/>', "gravel road / track")
leg('<rect x="{x}" y="{y}" width="30" height="10" fill="#c9b48a" stroke="#1d1f29" transform="translate(0,-5)"/>', "gorge crossing")
leg('<circle cx="{x}" cy="{y}" r="9" fill="#2fbf71" stroke="#fff" stroke-width="2" transform="translate(15,0)"/>', "extract (beam station) E1-E5")
leg('<rect x="{x}" y="{y}" width="30" height="12" fill="#3d6fd9" stroke="#1d3f8a" transform="translate(0,-6)"/>', "spawn zone, drop pods (o)")
leg('<rect x="{x}" y="{y}" width="30" height="12" fill="#9bb6f2" stroke="#1d3f8a" stroke-dasharray="5 3" transform="translate(0,-6)"/>', "spawn zone, 16-player raids only")
leg('<circle cx="{x}" cy="{y}" r="9" fill="url(#bosshatch)" stroke="#d8453b" stroke-width="2" transform="translate(15,0)"/>', "boss area, lairs (▲) and patrol")
leg('<path d="M{x} {y} l8 14 h-16 z" fill="#d8453b" transform="translate(15,-8)"/>', "robot group: D dogs, R drones,", "T turret, W walker")
leg('<path d="M{x} {y} l7 8 l-7 8 l-7 -8 z" fill="#6b6f80" transform="translate(15,-8)"/>', "AI players at the start")
leg('<path d="M{x} {y} h30" stroke="#c0182d" stroke-width="1.5"/>', "key sightline (L1-L4)")
leg('<text x="{x}" y="{y}" font-size="12" font-weight="bold" fill="#7a4a00" transform="translate(0,5)">[L3]</text>', "loot tier, L1 low to L4 high")

y += 8
svg.append(text(lx, y, "EXTRACTS", 15, "bold", anchor="start", halo=False))
y += 20
for eid, (name, p, kind, who, cond) in EXTRACTS.items():
    svg.append(text(lx, y, f"{eid} {name}", 12, "bold", anchor="start", halo=False, fill="#13703f"))
    y += 14
    words, cur = cond.split(), ""
    for w_ in words:
        if len(cur) + len(w_) > 48:
            svg.append(text(lx + 10, y, cur, 10, anchor="start", halo=False, fill="#444"))
            y += 13
            cur = ""
        cur += w_ + " "
    svg.append(text(lx + 10, y, cur + f"({who})", 10, anchor="start", halo=False, fill="#444"))
    y += 18

y += 4
svg.append(text(lx, y, "MOVERS AND SWITCHES", 15, "bold", anchor="start", halo=False))
y += 18
for s_ in ["MV1 the Settle: the Bow slides, tips (3 times)", "MV2 hold trolley moves cargo pods (~2 min)",
           "MV3 salvage crawler, rideable (~8 min)", "MV4 Ember Field fires (90 s cycle)",
           "SW1 wake the Lantern: breaker, junction", "SW2 bulkheads (F, 2 s)",
           "SW3 spine ramp over the 14 m gap", "V1, V2 fuel valves: fire on demand"]:
    svg.append(text(lx, y, s_, 11, anchor="start", halo=False))
    y += 15

svg.append("</svg>")
with open(os.path.join(OUT, "plan.svg"), "w", encoding="utf-8") as f:
    f.write("\n".join(svg))
print("wrote plan.svg")
