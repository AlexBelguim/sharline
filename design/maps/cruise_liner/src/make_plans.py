"""Draws the cruise liner map's deck plan (plan.svg) and sections (section.svg), then renders both to PNG with
headless Chrome. Every number here matches design/maps/cruise_liner/MAP.md (a proposal).

Frame: the ship frame. x east (stern 40 -> bow 304), y north (centreline 60, starboard side y 42, port side y 78),
z up (sea level at the start of a raid = 0 on the centreline), metres.

    python make_plans.py
"""
import math
import os
import subprocess

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.dirname(HERE)
CHROME = "C:/Program Files/Google/Chrome/Application/chrome.exe"
FONT = "Segoe UI, Arial, Helvetica, sans-serif"

# ---------------------------------------------------------------------------------------------------- colours
C = dict(
    sea="#bfe6ec", hull="#ffffff", hull_line="#22303c", open="#ecd7ab", interior="#f6efe0", void="#d8ebf7",
    casino="#c3e5d2", theatre="#e7cfe2", shops="#f7dfba", cabins="#e9e3f1", crew="#dde2da", engine="#cbd6d0",
    bridge="#cfdcf0", pool="#8fd3e0", sealed="#d4d4d4", stage="#c9b2d9", water="#5fb8d6",
    stair="#3a3f48", lift="#7a4fb0", mover="#d0307a", extract="#15994a", spawn="#2d6cdf", boss="#d42a2a",
    robot="#ee8420", loot="#b8860b", route="#0e7c7b", wt="#f2c230", text="#1d2329", note="#4a5560",
)

# ---------------------------------------------------------------------------------------------------- the list
RAID_MIN = 25.0


def list_deg(t, pumps=False):
    base = 3.0 + 3.5 * (t / RAID_MIN) ** 1.3 * (0.5 if pumps else 1.0)
    return base + 0.5 * (t >= 8) + 0.5 * (t >= 15) + 0.5 * (t >= 21)


def tide(t):
    return 1.0 * t / RAID_MIN


def sea_z(y, t, pumps=False):
    return tide(t) + (60.0 - y) * math.tan(math.radians(list_deg(t, pumps)))


# ---------------------------------------------------------------------------------------------------- svg helpers
class Svg:
    def __init__(self, w, h):
        self.w, self.h, self.parts = w, h, []

    def add(self, s):
        self.parts.append(s)

    def text(self, x, y, s, size=14, anchor="start", weight="normal", fill=None, bg=False, italic=False, rot=0):
        fill = fill or C["text"]
        s = s.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;")
        if bg:
            w = len(s) * size * (0.56 if weight == "normal" else 0.6) + 8
            x0 = x - (w / 2 if anchor == "middle" else (w - 4 if anchor == "end" else 4))
            self.add(f'<rect x="{x0:.1f}" y="{y - size * 0.95:.1f}" width="{w:.1f}" height="{size * 1.3:.1f}" '
                     f'rx="3" fill="#ffffff" fill-opacity="0.82"/>')
        st = ' font-style="italic"' if italic else ""
        tr = f' transform="rotate({rot} {x:.1f} {y:.1f})"' if rot else ""
        self.add(f'<text x="{x:.1f}" y="{y:.1f}" font-family="{FONT}" font-size="{size}" font-weight="{weight}" '
                 f'text-anchor="{anchor}" fill="{fill}"{st}{tr}>{s}</text>')

    def rect(self, x, y, w, h, fill="none", stroke="#000", sw=1.0, dash=None, op=1.0, rx=0):
        d = f' stroke-dasharray="{dash}"' if dash else ""
        self.add(f'<rect x="{x:.1f}" y="{y:.1f}" width="{w:.1f}" height="{h:.1f}" rx="{rx}" fill="{fill}" '
                 f'fill-opacity="{op}" stroke="{stroke}" stroke-width="{sw}"{d}/>')

    def line(self, pts, stroke="#000", sw=1.5, dash=None, arrow=False, op=1.0):
        d = f' stroke-dasharray="{dash}"' if dash else ""
        m = ' marker-end="url(#arr_%s)"' % stroke.strip("#") if arrow else ""
        p = " ".join(f"{a:.1f},{b:.1f}" for a, b in pts)
        self.add(f'<polyline points="{p}" fill="none" stroke="{stroke}" stroke-width="{sw}" stroke-opacity="{op}" '
                 f'stroke-linejoin="round" stroke-linecap="round"{d}{m}/>')

    def poly(self, pts, fill, stroke="#000", sw=1.0, op=1.0, dash=None):
        d = f' stroke-dasharray="{dash}"' if dash else ""
        p = " ".join(f"{a:.1f},{b:.1f}" for a, b in pts)
        self.add(f'<polygon points="{p}" fill="{fill}" fill-opacity="{op}" stroke="{stroke}" stroke-width="{sw}"{d}/>')

    def circle(self, x, y, r, fill, stroke="#000", sw=1.0, op=1.0, dash=None):
        d = f' stroke-dasharray="{dash}"' if dash else ""
        self.add(f'<circle cx="{x:.1f}" cy="{y:.1f}" r="{r:.1f}" fill="{fill}" fill-opacity="{op}" stroke="{stroke}" '
                 f'stroke-width="{sw}"{d}/>')

    def save(self, path):
        markers = "".join(
            f'<marker id="arr_{c.strip("#")}" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="7" markerHeight="7" '
            f'orient="auto-start-reverse"><path d="M0,0 L10,5 L0,10 z" fill="{c}"/></marker>'
            for c in {C["mover"], C["route"], C["boss"], C["text"], C["extract"], C["robot"], "#1f6fb2"})
        pats = (
            '<pattern id="hatch" width="8" height="8" patternUnits="userSpaceOnUse" patternTransform="rotate(45)">'
            '<line x1="0" y1="0" x2="0" y2="8" stroke="#7aa7c7" stroke-width="2"/></pattern>'
            '<pattern id="hatchg" width="7" height="7" patternUnits="userSpaceOnUse" patternTransform="rotate(45)">'
            '<line x1="0" y1="0" x2="0" y2="7" stroke="#9a9a9a" stroke-width="1.5"/></pattern>'
            '<pattern id="hatchw" width="9" height="9" patternUnits="userSpaceOnUse" patternTransform="rotate(-45)">'
            '<line x1="0" y1="0" x2="0" y2="9" stroke="#2f8fb8" stroke-width="2.2"/></pattern>'
            '<pattern id="wtp" width="8" height="8" patternUnits="userSpaceOnUse" patternTransform="rotate(45)">'
            '<rect width="4" height="8" fill="#111"/><rect x="4" width="4" height="8" fill="#f2c230"/></pattern>')
        body = "\n".join(self.parts)
        svg = (f'<svg xmlns="http://www.w3.org/2000/svg" width="{self.w}" height="{self.h}" '
               f'viewBox="0 0 {self.w} {self.h}"><defs>{markers}{pats}</defs>'
               f'<rect width="{self.w}" height="{self.h}" fill="#fbfaf6"/>\n{body}\n</svg>')
        with open(path, "w", encoding="utf-8") as f:
            f.write(svg)


def render_png(svg_path, png_path, w, h):
    url = "file:///" + svg_path.replace("\\", "/")
    subprocess.run([CHROME, "--headless=new", "--disable-gpu", "--hide-scrollbars", "--force-device-scale-factor=1",
                    f"--screenshot={png_path}", f"--window-size={w},{h}", url],
                   check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)


# ---------------------------------------------------------------------------------------------------- plan
S = 6.6
XMIN, XMAX, YMIN, YMAX = 26.0, 318.0, 30.0, 90.0
PX0 = 36.0
STRIP_H = (YMAX - YMIN) * S
TITLE_H = 36
GAP = 16
HEADER = 120


class Strip:
    def __init__(self, svg, top):
        self.g, self.top = svg, top

    def X(self, x):
        return PX0 + (x - XMIN) * S

    def Y(self, y):
        return self.top + (YMAX - y) * S

    def P(self, x, y):
        return (self.X(x), self.Y(y))

    def box(self, x0, x1, y0, y1, fill, stroke="#55606b", sw=1.0, dash=None, op=1.0):
        self.g.rect(self.X(x0), self.Y(y1), (x1 - x0) * S, (y1 - y0) * S, fill, stroke, sw, dash, op)

    def label(self, x, y, s, size=13, anchor="middle", weight="normal", fill=None, bg=True, italic=False):
        self.g.text(self.X(x), self.Y(y) + size * 0.35, s, size, anchor, weight, fill, bg, italic)

    def hull(self, fill=C["hull"]):
        pts = []
        pts += [(44, 42), (266, 42)]
        for i in range(1, 13):  # the bow, a quadratic from (266,42) via (296,44) to (304,60)
            u = i / 12
            pts.append(((1 - u) ** 2 * 266 + 2 * (1 - u) * u * 296 + u * u * 304,
                        (1 - u) ** 2 * 42 + 2 * (1 - u) * u * 44 + u * u * 60))
        for i in range(1, 13):
            u = i / 12
            pts.append(((1 - u) ** 2 * 304 + 2 * (1 - u) * u * 296 + u * u * 266,
                        (1 - u) ** 2 * 60 + 2 * (1 - u) * u * 76 + u * u * 78))
        pts += [(44, 78), (41, 77), (40, 74), (40, 46), (41, 43)]
        self.g.poly([self.P(*p) for p in pts], fill, C["hull_line"], 2.2)

    def stair(self, x0, x1, y0, y1, letter):
        self.box(x0, x1, y0, y1, C["stair"], "#000", 1)
        self.g.text(self.X((x0 + x1) / 2), self.Y((y0 + y1) / 2) + 6, letter, 17, "middle", "bold", "#ffffff")

    def lift(self, x, y, name=""):
        self.g.circle(self.X(x), self.Y(y), 8.5, C["lift"], "#fff", 1.5)
        if name:
            self.g.text(self.X(x), self.Y(y) + 4, name, 10, "middle", "bold", "#fff")

    def extract(self, x, y, name, r=13):
        cx, cy = self.X(x), self.Y(y)
        self.g.circle(cx, cy, r, C["extract"], "#fff", 2.5)
        self.g.text(cx, cy + 5, name, 13, "middle", "bold", "#fff")

    def spawn(self, x, y, name):
        cx, cy = self.X(x), self.Y(y)
        self.g.poly([(cx, cy - 13), (cx + 12, cy + 9), (cx - 12, cy + 9)], C["spawn"], "#fff", 2)
        self.g.text(cx, cy + 6, name, 11, "middle", "bold", "#fff")

    def boss(self, x, y, name="B"):
        cx, cy = self.X(x), self.Y(y)
        self.g.poly([(cx, cy - 14), (cx + 14, cy), (cx, cy + 14), (cx - 14, cy)], C["boss"], "#fff", 2)
        self.g.text(cx, cy + 5, name, 13, "middle", "bold", "#fff")

    def robot(self, x, y, name):
        cx, cy = self.X(x), self.Y(y)
        self.g.rect(cx - 13, cy - 10, 26, 20, C["robot"], "#fff", 2, rx=9)
        self.g.text(cx, cy + 5, name, 12, "middle", "bold", "#fff")

    def turret(self, x, y):
        cx, cy = self.X(x), self.Y(y)
        self.g.poly([(cx, cy - 9), (cx + 9, cy + 7), (cx - 9, cy + 7)], "#fff", C["robot"], 3)

    def loot(self, x, y, ch):
        cx, cy = self.X(x), self.Y(y)
        self.g.rect(cx - 8, cy - 8, 16, 16, C["loot"], "#fff", 1.5, rx=2)
        self.g.text(cx, cy + 5, ch, 12, "middle", "bold", "#fff")

    def poi(self, x, y, n):
        cx, cy = self.X(x), self.Y(y)
        self.g.circle(cx, cy, 11, "#ffffff", C["text"], 2)
        self.g.text(cx, cy + 5, str(n), 13, "middle", "bold")

    def wt(self, x, y0, y1):
        self.box(x - 0.6, x + 0.6, y0, y1, "url(#wtp)", "#000", 1)

    def route(self, pts, color=None, dash="9 6", sw=3, arrow=True):
        self.g.line([self.P(*p) for p in pts], color or C["route"], sw, dash, arrow)

    def mover(self, x0, x1, y0, y1, label=None):
        self.box(x0, x1, y0, y1, C["mover"], C["mover"], 2.2, "6 4", 0.18)
        if label:
            self.label((x0 + x1) / 2, (y0 + y1) / 2, label, 11, fill=C["mover"], weight="bold")

    def title(self, s, sub):
        self.g.rect(PX0 - 10, self.top - TITLE_H + 2, 1948, TITLE_H - 6, "#22303c", "none", 0, rx=4)
        self.g.text(PX0, self.top - 11, s, 19, "start", "bold", "#ffffff")
        self.g.text(PX0 + 1938 - 10, self.top - 11, sub, 14, "end", "normal", "#d6dee6")

    def frame(self):
        self.box(XMIN, XMAX, YMIN, YMAX, C["sea"], "#9cc", 1)
        # x ticks every 20 m along the bottom
        for x in range(40, 320, 20):
            self.g.line([(self.X(x), self.Y(YMIN)), (self.X(x), self.Y(YMIN) - 6)], "#5c8f99", 1)
            self.g.text(self.X(x), self.Y(YMIN) - 9, f"x {x}", 10, "middle", fill="#4e7d86")
        self.g.text(self.X(XMIN) + 4, self.Y(YMAX) + 14, "PORT side (north, y 78) - the HIGH side", 11, fill="#3b6d78")
        self.g.text(self.X(XMIN) + 4, self.Y(YMIN) - 22, "STARBOARD side (south, y 42) - the LOW side", 11,
                    fill="#3b6d78")
        self.g.text(self.X(XMAX) - 6, self.Y(60) + 5, "BOW", 13, "end", "bold", "#3b6d78")
        self.g.text(self.X(XMIN) + 4, self.Y(60) + 5, "STERN", 13, "start", "bold", "#3b6d78")


def plan():
    n = 7
    H = int(HEADER + n * (STRIP_H + TITLE_H + GAP) + 330)
    g = Svg(2000, H)
    g.text(36, 44, "OPALINE REEF (working name): the cruise liner MS Opaline, grounded on a reef - deck plan", 28,
           "start", "bold")
    g.text(36, 74, "A proposal (design/maps/cruise_liner/MAP.md). Ship frame: x east (stern 40 -> bow 304), y north, "
           "z up, metres; sea level z 0 on the centreline at the start of a raid. North (port) is up.", 15,
           fill=C["note"])
    g.text(36, 98, "The ship lists to starboard (south, down on this plan) from 3 deg to 8 deg over a 25-minute raid. "
           "Decks are drawn level: the sim keeps them level and tilts the world around the ship.", 15, fill=C["note"])
    tops = [HEADER + TITLE_H + i * (STRIP_H + TITLE_H + GAP) for i in range(n)]
    strips = [Strip(g, t) for t in tops]
    for s in strips:
        s.frame()

    # ---------------------------------------------------------------- 1. L9 pool deck, L10 sun deck, L8 bridge
    s = strips[0]
    s.title("TOP: L9 POOL DECK (z 26.0), L10 SUN DECK (z 29.5), slide tower (38), funnel uplink (37) | forward: "
            "L8 BRIDGE (z 22.6)", "the open top of the ship: slides, zipline, funnel uplink, the bridge")
    s.hull("#eef3f6")
    s.box(40, 58, 44, 76, C["open"], dash="5 4")
    s.label(49, 63, "Stern", 11, bg=False)
    s.label(49, 58, "terraces", 11, bg=False)
    s.label(49, 53, "(L3-L9)", 10, bg=False, italic=True)
    s.box(58, 104, 43, 77, C["open"])
    s.box(82, 102, 52, 68, "#f6c27a", "#7a4a12", 1.6)
    s.label(92, 63, "FUNNEL", 12, weight="bold", bg=False)
    s.label(92, 58, "to z 44", 10, bg=False)
    s.label(76, 46.5, "Aft Sun Deck (L9)", 12)
    s.spawn(70, 70, "P2")
    s.box(104, 222, 43, 77, C["open"])
    s.box(104, 222, 42, 47, "url(#hatchg)", "#888", 1, op=0.9)
    s.box(104, 222, 73, 78, "url(#hatchg)", "#888", 1, op=0.9)
    s.label(140, 75.5, "L10 sun deck ring above (z 29.5), cabanas and bars under it", 11)
    s.label(186, 44.5, "L10 sun deck ring above (z 29.5)", 11)
    s.box(102, 107, 56, 64, "#fff", C["extract"], 2.5, "4 3")
    s.extract(104.5, 60, "X4", 12)
    s.box(112, 124, 54, 66, "#f39c8b", "#8a2c1c", 2)
    s.label(118, 62, "SLIDE", 11, weight="bold", bg=False)
    s.label(118, 58, "TOWER 38", 10, bg=False)
    s.box(128, 142, 51, 69, C["pool"], "#2d7f95", 1.5)
    s.label(135, 66, "Lagoon", 11, bg=False)
    s.label(135, 62, "Pool", 11, bg=False)
    s.box(146, 170, 50, 70, C["void"], "#2d6f95", 2)
    s.box(148.5, 167.5, 52.5, 67.5, "url(#hatch)", "#2d6f95", 1)
    s.label(158, 64.5, "THE LANTERN", 12, weight="bold")
    s.label(158, 60.5, "glass pavilion, dome 31", 10)
    s.label(158, 56.5, "atrium void below", 10)
    for (x, y, nm) in [(151, 68.6, "N1"), (164, 68.6, "N2"), (151, 51.4, "S1"), (164, 51.4, "S2")]:
        s.lift(x, y, nm)
    s.box(176, 204, 50, 70, C["pool"], "#2d7f95", 1.5)
    s.label(190, 65.5, "MAIN POOL", 13, weight="bold", bg=False)
    s.label(190, 61, "1.4 m deep; tilts", 10, bg=False)
    s.label(190, 57.5, "with the list (dry", 10, bg=False)
    s.label(190, 54, "north edge late)", 10, bg=False)
    s.box(206, 214, 55, 65, "#f3e2c4", "#6b5a3a", 1.4)
    s.label(210, 60, "bar", 11, bg=False)
    s.box(222, 240, 44, 76, C["interior"], "#55606b", 1.5)
    s.label(231, 68, "LIDO", 12, weight="bold", bg=False)
    s.label(231, 64, "BUFFET", 12, weight="bold", bg=False)
    s.label(231, 60, "(L9)", 10, bg=False)
    s.box(222, 256, 43, 77, "none", "#555", 1.5, "7 5")
    s.label(239, 73.5, "L10 Fwd Sun Deck above", 10)
    s.spawn(232, 50, "P3")
    # L8 bridge forward
    s.box(240, 256, 44, 76, C["bridge"], "#4a5a78", 1.2, "4 3", 0.7)
    s.label(248, 70, "L8 captain's", 10, bg=False)
    s.label(248, 66.5, "quarters", 10, bg=False)
    s.loot(248, 61, "4")
    s.box(256, 270, 37, 83, C["bridge"], "#2c3f66", 2.2)
    s.label(263, 70, "BRIDGE", 13, weight="bold", bg=False)
    s.label(263, 66, "L8 z 22.6", 10, bg=False)
    s.label(263, 39.2, "wing", 10, bg=False)
    s.label(263, 80.6, "wing", 10, bg=False)
    s.boss(263, 58, "B")
    s.turret(263, 43.5)
    s.turret(263, 76.5)
    s.box(270, 293, 49, 71, "none", "#777", 1.3, "3 4")
    s.label(283, 60, "helipad below (L5, z 13)", 10)
    s.route([(270, 40), (277, 46)], C["route"], "5 4", 2.5)
    s.route([(270, 80), (277, 74)], C["route"], "5 4", 2.5)
    # slides and zipline
    s.route([(118, 60), (128, 60), (133, 60)], C["mover"], "2 0", 3)
    s.label(126, 57, "Plunge", 10, fill=C["mover"])
    s.route([(122, 55), (132, 46), (146, 37), (162, 34.5), (178, 37), (192, 45), (198, 52)], C["mover"], "2 0", 3)
    s.label(162, 32.5, "Corkscrew slide: out over the starboard side and back (about 110 m, 9 s)", 11,
            fill=C["mover"], weight="bold")
    s.route([(124, 64), (236, 66)], "#1f6fb2", "12 5", 3)
    s.g.circle(s.X(236), s.Y(66), 5, "#1f6fb2", "#fff", 1.5)
    s.label(196, 72.5, "SKYLINE zipline 38 -> 33.5 m, 118 m, 11 s", 11, fill="#1f6fb2", weight="bold")
    s.robot(214, 71, "G1")
    s.g.circle(s.X(170), s.Y(60), 26 * S / 2 * 1.0, "none", C["robot"], 2, dash="6 5")
    s.loot(118, 67.5, "3")
    s.poi(96, 74, 15)
    s.poi(110, 69, 3)
    s.poi(158, 72, 4)
    s.poi(263, 48, 2)
    s.label(115, 37.5, "AI drop 6:00", 11, fill=C["robot"], weight="bold")
    s.g.rect(s.X(108) - 6, s.Y(37.5) - 6, 12, 12, "#fff", C["robot"], 2.5)

    # ---------------------------------------------------------------- 2. L5 cabin deck + helipad
    s = strips[1]
    s.title("L5 CABIN DECK (z 13.0) and the HELIPAD (z 13.0)",
            "tight CQB: two corridors, 5 stair lobbies, the atrium ring; balconies outboard")
    s.hull()
    s.box(43, 270, 42, 78, C["cabins"], "#7a6f8c", 1.4)
    s.box(40, 46, 46, 74, C["open"], "#555", 1)
    # corridors
    for (y0, y1) in [(47.6, 49.8), (70.2, 72.4)]:
        s.box(46, 262, y0, y1, "#ffffff", "#7a6f8c", 0.8)
    for (x0, x1) in [(42.5, 270)]:
        s.box(x0, x1, 42, 43.4, "#f4ead3", "#9a8f7a", 0.6)
        s.box(x0, x1, 76.6, 78, "#f4ead3", "#9a8f7a", 0.6)
    # cabin divisions every 3.2 m (outboard rows)
    x = 46.0
    while x < 262:
        for (y0, y1) in [(43.4, 47.6), (72.4, 76.6), (49.8, 56), (64, 70.2)]:
            if 140 <= x < 176 and y0 in (49.8, 64):
                continue
            s.box(x, x + 3.2, y0, y1, "none", "#b9b0c9", 0.6)
        x += 3.2
    s.box(46, 262, 56, 64, C["crew"], "#7d867a", 0.8)
    s.label(88, 60, "linen and service core", 11, bg=False, italic=True)
    s.label(230, 60, "linen and service core", 11, bg=False, italic=True)
    # atrium
    s.box(140, 176, 50, 70, C["void"], "#2d6f95", 2)
    s.box(142, 174, 52, 68, "url(#hatch)", "#2d6f95", 1)
    s.label(158, 62, "ATRIUM VOID", 12, weight="bold")
    s.label(158, 58, "ring gallery round it", 10)
    for (x, y, nm) in [(151, 68.6, "N1"), (164, 68.6, "N2"), (151, 51.4, "S1"), (164, 51.4, "S2")]:
        s.lift(x, y, nm)
    for (x0, x1, l) in [(66, 72, "A"), (106, 112, "B"), (177, 183, "D"), (204, 210, "E"), (249, 255, "F")]:
        s.box(x0 - 2, x1 + 2, 47.6, 72.4, "#ffffff", "#7a6f8c", 0.8)
        s.stair(x0, x1, 56, 64, l)
    # open cabins (loot) - a sample of the 40
    for (x, y) in [(52, 45.5), (78, 45.5), (94, 74.5), (121, 45.5), (128, 74.5), (189, 45.5), (196, 74.5),
                   (222, 45.5), (236, 74.5), (243, 45.5), (60, 67), (86, 53), (118, 67), (200, 53), (226, 67)]:
        s.loot(x, y, "S")
    s.label(100, 52.4, "~40 of 196 cabins open", 11, fill=C["loot"], weight="bold")
    # forward: suites, pad door
    s.box(255, 270, 50, 70, "#efe6f5", "#7a6f8c", 1.2)
    s.label(262.5, 63, "fwd", 10, bg=False)
    s.label(262.5, 59.5, "suites", 10, bg=False)
    # helipad
    s.g.circle(s.X(282), s.Y(60), 11 * S, "#7fbf8f", "#205a33", 3)
    s.g.circle(s.X(282), s.Y(60), 12.6 * S, "none", "#5a6a5a", 1.4, dash="3 3")
    s.g.circle(s.X(282), s.Y(60), 4 * S, "#ffffff", C["extract"], 3)
    s.extract(282, 60, "X1", 14)
    s.label(282, 73.5, "HELIPAD + BEAM STATION", 12, weight="bold")
    s.label(282, 45.8, "safety net 1.5 m below the rim", 10)
    s.turret(272.5, 51)
    s.turret(272.5, 69)
    s.route([(270, 38.5), (273, 50)], C["route"], "5 4", 2.5)
    s.route([(270, 81.5), (273, 70)], C["route"], "5 4", 2.5)
    s.label(262, 36, "stairs down from the bridge wings (22.6 -> 13)", 10, fill=C["route"])
    s.robot(186, 60, "R2")
    s.loot(194, 60, "B")
    s.loot(124, 60, "B")
    s.poi(158, 74.5, 8)
    s.poi(282, 52, 1)
    s.route([(70, 48.7), (106, 48.7)], C["route"], "4 5", 2, arrow=False)
    s.label(52, 36.5, "Balcony line: 1.2 m planter dividers, vaultable; lifeboat roofs 3 m below (L3)", 11,
            fill=C["route"], anchor="start")
    s.g.line([(s.X(176), s.Y(33)), (s.X(176), s.Y(39))], "#1f6fb2", 4, arrow=True)
    s.label(205, 34, "LIST: low side is starboard (south); drift pushes this way", 11, fill="#1f6fb2", weight="bold")

    # ---------------------------------------------------------------- 3. L4 gallery deck
    s = strips[2]
    s.title("L4 GALLERY DECK (z 9.5)", "upper floors of the dining room and the Arcade, the atrium ring, "
            "the card room, the theatre circle and the fly floor")
    s.hull()
    s.box(43, 270, 43, 77, C["interior"], "#6a6458", 1.4)
    s.box(46, 100, 44, 76, C["interior"], "#6a6458", 1.2)
    s.box(52, 96, 51, 69, C["void"], "#2d6f95", 1.5)
    s.label(85, 65, "DINING ROOM", 12, weight="bold")
    s.label(85, 61, "mezzanine round a", 10)
    s.label(85, 57, "two-storey void", 10)
    s.box(112, 140, 44, 76, C["shops"], "#8b6a3c", 1.2)
    s.box(112, 140, 55, 65, C["void"], "#2d6f95", 1.5)
    s.box(123, 127, 55, 65, C["shops"], "#8b6a3c", 1.2)
    s.label(126, 72, "ARCADE upper gallery", 11, weight="bold")
    s.label(117, 60, "street", 10, bg=False)
    s.label(117, 57, "void", 10, bg=False)
    s.label(125, 50, "bridge at x 125", 10)
    s.box(140, 176, 50, 70, C["void"], "#2d6f95", 2)
    s.box(142, 174, 52, 68, "url(#hatch)", "#2d6f95", 1)
    s.label(158, 61, "ATRIUM RING (L4)", 12, weight="bold")
    for (x, y, nm) in [(151, 68.6, "N1"), (164, 68.6, "N2"), (151, 51.4, "S1"), (164, 51.4, "S2")]:
        s.lift(x, y, nm)
    s.box(183, 204, 44, 76, "#efe6d2", "#6a6458", 1.2)
    s.label(193.5, 64, "CARD ROOM", 11, weight="bold", bg=False)
    s.label(193.5, 60, "and LIBRARY", 11, weight="bold", bg=False)
    s.label(193.5, 56, "quiet route", 10, bg=False, italic=True)
    s.box(210, 222, 44, 76, C["theatre"], "#6b3a5e", 1.4)
    s.label(216, 64, "CIRCLE", 11, weight="bold", bg=False)
    s.label(216, 60, "balcony", 10, bg=False)
    s.box(222, 236, 44, 76, C["void"], "#2d6f95", 1.2)
    s.label(229, 60, "over stalls", 10, bg=False)
    s.box(236, 248, 44, 76, "url(#hatch)", "#6b3a5e", 1.2)
    s.box(236, 248, 44, 49, C["theatre"], "#6b3a5e", 1.2)
    s.box(236, 248, 71, 76, C["theatre"], "#6b3a5e", 1.2)
    s.label(242, 73.5, "fly floor", 10, bg=False)
    s.label(242, 46.5, "fly floor", 10, bg=False)
    s.label(242, 60, "FLY TOWER", 10, weight="bold")
    for (x0, x1, l) in [(66, 72, "A"), (106, 112, "B"), (177, 183, "D"), (204, 210, "E"), (249, 255, "F")]:
        s.stair(x0, x1, 56, 64, l)
    s.box(255, 270, 44, 76, C["crew"], "#7d867a", 1.2)
    s.label(262.5, 60, "crew", 10, bg=False)
    s.loot(132, 70, "4")
    s.poi(74, 72, 11)
    s.poi(132, 48, 5)
    s.poi(216, 70, 7)
    s.robot(152, 46, "G2")
    s.label(170, 45.5, "Gulls spiral the atrium void L2-L9", 10, fill=C["robot"], anchor="start")
    s.label(160, 36.5, "lifeboats hang outboard below this deck (see L3); L4's outer walls are set 1 m in, "
            "under the L5 balconies", 11, italic=True)

    # ---------------------------------------------------------------- 4. L3 promenade deck
    s = strips[3]
    s.title("L3 PROMENADE DECK (z 6.0)", "the boat deck: lifeboats outboard, the casino, the Arcade, the dining room, "
            "the forecastle")
    s.hull()
    s.box(60, 250, 42, 46, C["open"], "#8a7a5a", 1)
    s.box(60, 250, 74, 78, C["open"], "#8a7a5a", 1)
    s.box(46, 250, 46, 74, C["interior"], "#6a6458", 1.4)
    s.box(40, 46, 44, 76, C["open"], "#555", 1)
    s.box(46, 60, 42, 46, C["open"], "#8a7a5a", 1)
    s.box(46, 60, 74, 78, C["open"], "#8a7a5a", 1)
    s.spawn(43.5, 60, "P1")
    s.box(46, 100, 46, 74, "#f3e6cf", "#6a6458", 1.2)
    s.label(84, 66, "MAIN DINING ROOM", 12, weight="bold")
    s.label(84, 62, "two storeys, stern windows", 10)
    s.box(112, 140, 46, 74, C["shops"], "#8b6a3c", 1.2)
    s.box(112, 140, 56, 64, "#fbf1de", "#8b6a3c", 0.8)
    for x0 in (112, 119, 126, 133):
        s.box(x0, x0 + 7, 46, 56, "none", "#b89464", 0.7)
        s.box(x0, x0 + 7, 64, 74, "none", "#b89464", 0.7)
    s.label(126, 60, "THE ARCADE (street)", 11, weight="bold")
    s.label(115.5, 51, "jewel", 10, bg=False)
    s.loot(122.5, 51, "4")
    s.label(129.5, 69, "pharm.", 10, bg=False)
    s.box(140, 176, 46, 74, C["interior"], "#6a6458", 1.2)
    s.box(140, 176, 50, 70, C["void"], "#2d6f95", 2)
    s.box(142, 174, 52, 68, "url(#hatch)", "#2d6f95", 1)
    s.box(140, 176, 42, 46, "#e5f1f6", "#2d6f95", 1)
    s.box(140, 176, 74, 78, "#e5f1f6", "#2d6f95", 1)
    s.label(158, 44, "sea bay (glass lounge)", 10, bg=False)
    s.label(158, 76, "sea bay (glass lounge)", 10, bg=False)
    s.label(158, 60, "ATRIUM RING (L3)", 12, weight="bold")
    s.label(158, 56, "grand stair top at x 141-147", 10)
    for (x, y, nm) in [(151, 68.6, "N1"), (164, 68.6, "N2"), (151, 51.4, "S1"), (164, 51.4, "S2")]:
        s.lift(x, y, nm)
    s.box(183, 204, 46, 74, C["casino"], "#2e6b4c", 1.6)
    s.label(193, 64, "CASINO", 13, weight="bold", bg=False)
    s.label(193, 60, "slots 1.6 m, tables 1 m", 10, bg=False)
    s.box(197, 204, 67, 74, "#ffe9a8", "#8a6a00", 2)
    s.loot(200.5, 70.5, "V")
    s.label(193, 51, "the Cage: vault", 10, bg=False)
    s.label(193, 48, "opens 7:00, 17:00", 10, bg=False)
    s.turret(198, 65)
    s.box(210, 236, 46, 74, C["theatre"], "#6b3a5e", 1.4)
    s.label(223, 64, "THEATRE", 12, weight="bold", bg=False)
    s.label(223, 60, "stalls' rear doors", 10, bg=False)
    s.label(223, 56.5, "(stalls rise to 5.6)", 10, bg=False)
    s.box(236, 248, 46, 74, "url(#hatch)", "#6b3a5e", 1.2)
    s.label(242, 60, "fly", 10)
    s.box(255, 270, 46, 74, C["crew"], "#7d867a", 1.2)
    s.label(262.5, 62, "mooring", 10, bg=False)
    s.label(262.5, 58.5, "deck", 10, bg=False)
    s.box(270, 293, 47, 73, "#dfe5df", "#6a786a", 1.2)
    s.label(281, 63, "FORECASTLE", 11, weight="bold", bg=False)
    s.label(281, 59, "winches, chain pipes", 10, bg=False)
    s.label(281, 55.5, "under the helipad", 10, bg=False)
    s.spawn(298, 60, "P6")
    for (x0, x1, l) in [(66, 72, "A"), (106, 112, "B"), (177, 183, "D"), (204, 210, "E"), (249, 255, "F")]:
        s.stair(x0, x1, 56, 64, l)
    # lifeboats
    for x0 in (92, 106, 120, 186, 200, 214):
        for (y0, y1) in [(37.5, 41.5), (78.5, 82.5)]:
            s.g.rect(s.X(x0), s.Y(y1), 11 * S, 4 * S, "#f6a04d", "#a8501a", 1.6, rx=12)
    s.mover(92, 103, 37.5, 41.5)
    s.mover(200, 211, 78.5, 82.5)
    s.label(176, 35, "LIFEBOATS: 6 davits a side, 2-3 working per side per raid (green lamp). Port (high) side "
            "jams at 5 deg list (about 13:00)", 11, weight="bold", fill=C["extract"])
    s.extract(97.5, 33.8, "X2", 11)
    s.extract(205.5, 86.4, "X2", 11)
    for x0 in (95, 123, 203):
        s.loot(x0 + 3, 39.5, "K")
    s.spawn(76, 76, "P4")
    s.spawn(232, 44, "P5")
    s.poi(84, 52, 11)
    s.poi(132, 66, 5)
    s.poi(193, 55, 6)
    s.poi(120, 44, 9)
    s.poi(281, 50, 16)
    s.label(150, 87, "AI drop 14:00 (promenades)", 11, fill=C["robot"], weight="bold")
    s.g.rect(s.X(130) - 6, s.Y(87) - 6, 12, 12, "#fff", C["robot"], 2.5)

    # ---------------------------------------------------------------- 5. L2 lobby deck
    s = strips[4]
    s.title("L2 LOBBY DECK (z 2.4)", "the atrium floor, the tender platforms, the theatre and its stage, "
            "the medical centre; floods on the starboard side late")
    s.hull()
    s.box(43, 270, 43, 77, C["crew"], "#7d867a", 1.2)
    s.label(56, 60, "aft stores", 10, bg=False, italic=True)
    s.label(56, 56.5, "(sealed)", 10, bg=False, italic=True)
    s.box(72, 104, 46, 74, C["crew"], "#5f6a5c", 1.4)
    s.label(88, 65, "GALLEY", 12, weight="bold", bg=False)
    s.label(88, 61, "steel counters, cold rooms", 10, bg=False)
    s.box(112, 138, 46, 74, C["interior"], "#6a6458", 1.4)
    s.label(125, 70, "MEDICAL CENTRE", 11, weight="bold", bg=False)
    s.loot(119, 66, "M")
    s.loot(126, 66, "M")
    s.label(125, 54, "guest services back office", 10, bg=False)
    s.robot(132, 50.5, "R3")
    s.box(140, 176, 42, 78, "#f4ead2", "#6a6458", 1.6)
    s.box(140, 176, 50, 70, "#f9f1df", "#2d6f95", 2)
    s.label(158, 64, "GRAND LOBBY", 13, weight="bold", bg=False)
    s.label(158, 60, "atrium floor; void to z 31", 10, bg=False)
    s.box(149, 167, 71, 75, "#e9d6a8", "#6a5a2a", 1.4)
    s.label(158, 76.3, "purser's desk", 10, bg=False)
    s.turret(158, 72.5)
    s.box(141, 147, 52, 68, "#e4d3b0", "#6a5a2a", 1.2)
    s.label(144, 60, "grand stair", 9, bg=False)
    for (x, y, nm) in [(151, 68.6, "N1"), (164, 68.6, "N2"), (151, 51.4, "S1"), (164, 51.4, "S2")]:
        s.lift(x, y, nm)
    s.g.rect(s.X(160), s.Y(63.5), 4 * S, 2.6 * S, "#333", "#000", 1, rx=4)
    s.route([(162, 60.5), (162, 52.5)], C["mover"], "4 3", 3)
    s.label(170.5, 56, "piano slides", 10, fill=C["mover"], weight="bold")
    s.loot(154, 46, "B")
    s.loot(170, 74, "B")
    # tender platforms
    s.box(146, 162, 35, 42, "#cbd3d8", "#3a4a56", 1.8)
    s.label(154, 38.5, "stbd pontoon z 2.4", 10, bg=False)
    s.box(146, 162, 78, 85, "#cbd3d8", "#3a4a56", 1.8)
    s.label(154, 83, "port landings", 10, bg=False)
    s.label(154, 80, "2.4 / 0.9 / -0.6", 10, bg=False)
    s.g.rect(s.X(142), s.Y(34), 20 * S, 4.6 * S, C["mover"], C["mover"], 2, rx=14)
    s.label(152, 31.7, "TENDER (stbd until about 15:00)", 11, fill="#ffffff", weight="bold", bg=False)
    s.g.rect(s.X(148), s.Y(90), 20 * S, 4.4 * S, C["mover"], C["mover"], 2, rx=14)
    s.label(158, 87.8, "TENDER (port from 17:30)", 11, fill="#ffffff", weight="bold", bg=False)
    s.extract(166, 38.5, "X3", 12)
    s.extract(166, 81.5, "X3", 12)
    s.box(140, 176, 42, 50, "url(#hatchw)", "#2f8fb8", 1.8, op=0.9)
    s.label(158, 46, "floods late: 1.1 m at the wall by 25:00", 10, fill="#1a5f80", weight="bold")
    # forward
    s.box(183, 204, 46, 74, C["interior"], "#6a6458", 1.2)
    s.label(193.5, 64, "PHOTO GALLERY", 11, weight="bold", bg=False)
    s.label(193.5, 60, "and EXCURSIONS", 11, weight="bold", bg=False)
    s.box(210, 234, 44, 76, C["theatre"], "#6b3a5e", 1.6)
    for i in range(9):
        x0 = 212 + i * 2.5
        s.g.line([(s.X(x0), s.Y(47)), (s.X(x0), s.Y(73))], "#a77a9a", 1.2)
    s.label(222, 68, "THEATRE STALLS", 12, weight="bold")
    s.label(222, 64, "raked 2.4 -> 5.6 toward the back", 10)
    s.box(234, 236, 46, 74, "#3b2b4a", "#000", 1)
    s.box(236, 248, 46, 74, C["stage"], "#4b2a5e", 2)
    s.mover(237, 245, 56, 64, "lift")
    for xf in (238, 240.5, 243, 245.5):
        s.box(xf - 0.25, xf + 0.25, 53, 67, C["mover"], C["mover"], 1.2)
    s.label(242, 70.5, "STAGE z 3.4", 11, weight="bold", bg=False)
    s.label(242, 49, "4 fly flats drop", 10, fill=C["mover"], weight="bold")
    s.box(248, 256, 46, 74, C["crew"], "#7d867a", 1.2)
    s.label(252, 70, "wings", 10, bg=False)
    s.loot(252, 50, "D")
    s.boss(241, 76.6, "B")
    s.label(232, 78.6, "alt. boss spawn (30 %): stage lift", 10, fill=C["boss"], anchor="end", weight="bold")
    for (x0, x1, l) in [(66, 72, "A"), (106, 112, "B"), (177, 183, "D"), (204, 210, "E"), (249, 255, "F")]:
        s.stair(x0, x1, 56, 64, l)
    s.route([(252, 64), (244, 66), (226, 66), (212, 66), (190, 68), (172, 68), (160, 72), (150, 66)], C["boss"],
            "10 6", 2.5)
    s.label(200, 70.5, "Captain's Rounds (boss patrol)", 10, fill=C["boss"], weight="bold")
    s.poi(158, 55, 4)
    s.poi(125, 50, 10)
    s.poi(222, 50, 7)
    s.poi(146, 37, 10)

    # ---------------------------------------------------------------- 6. L1 spine and L0 engine room
    s = strips[5]
    s.title("L1 CREW SPINE (z -3.5) over L0 ENGINE FLAT (z -7.0)",
            "watertight compartments C1-C7, the power switch, the Citadel, the breach; floods from the bow")
    s.hull()
    bulk = [64, 104, 140, 176, 210, 248]
    comps = [(40, 64, "C7"), (64, 104, "C6"), (104, 140, "C5"), (140, 176, "C4"), (176, 210, "C3"), (210, 248, "C2"),
             (248, 304, "C1")]
    flood = {"C1": "wading at 0:00, head-deep 12:00", "C2": "wading 6:00, head 18:00",
             "C3": "wading 12:00, chest 20:00", "C4": "wading 18:00", "C5": "dry",
             "C6": "dry", "C7": "dry"}
    for (x0, x1, nm) in comps:
        s.label((x0 + x1) / 2, 86.2, nm, 13, weight="bold", fill="#1a5f80")
        s.label((x0 + x1) / 2, 82.8, flood[nm], 10, fill="#1a5f80")
    s.box(44, 64, 44, 76, C["engine"], "#4c5a52", 1.2)
    s.label(54, 70, "POD ROOMS", 10, weight="bold", bg=False)
    s.label(54, 66.5, "L0, azipods", 10, bg=False)
    s.box(64, 140, 44, 76, C["engine"], "#4c5a52", 1.6)
    for (x0, x1, y0, y1, nm) in [(68, 82, 48, 55, "GA1"), (68, 82, 65, 72, "GA2"), (108, 122, 48, 55, "GB1"),
                                 (108, 122, 65, 72, "GB2")]:
        s.box(x0, x1, y0, y1, "#8fa69a", "#2f3e36", 1.6)
        s.label((x0 + x1) / 2, (y0 + y1) / 2, nm, 11, weight="bold", bg=False)
    s.label(90, 47, "ENGINE ROOM A (L0)", 11, weight="bold")
    s.label(92, 73, "catwalks at L1", 10)
    s.box(126, 140, 62, 76, "#f1e7b8", "#6b5a12", 2)
    s.label(133, 72.5, "ECR", 12, weight="bold", bg=False)
    s.g.rect(s.X(130.5), s.Y(69.5), 5 * S, 3 * S, "#222", "#fff", 1.5, rx=3)
    s.g.text(s.X(133), s.Y(68) + 5, "PWR", 12, "middle", "bold", "#f2c230")
    s.label(133, 64.5, "switchboard", 10, bg=False)
    s.box(126, 138, 44, 54, "#e6e0c8", "#6b5a12", 1.2)
    s.label(132, 51, "chief eng.", 10, bg=False)
    s.loot(132, 47, "C")
    s.box(140, 176, 44, 76, "#cfd9de", "#4c5a52", 1.4)
    s.label(158, 72, "PUMP ROOM (L0) / crew bar, laundry (L1)", 10, weight="bold")
    s.box(185, 201, 63, 73, "#b9c4d6", "#22304a", 2.4)
    s.label(193, 70, "CITADEL", 11, weight="bold", bg=False)
    s.label(193, 66.5, "Master Key", 10, bg=False)
    s.loot(198.5, 65, "4")
    s.box(196, 210, 44, 56, C["crew"], "#5f6a5c", 1)
    s.label(203, 50, "provisions", 10, bg=False)
    s.box(212, 246, 44, 56, C["crew"], "#5f6a5c", 1)
    s.label(229, 50, "cold stores", 10, bg=False)
    s.box(236, 246, 64, 76, "#d7c9df", "#4b2a5e", 1.2)
    s.label(241, 72, "trap room", 10, bg=False)
    s.label(241, 68.5, "(up to stage)", 9, bg=False)
    s.box(250, 272, 46, 74, "#cfd9de", "#4c5a52", 1.2)
    s.label(261, 68, "BOW THRUSTER", 10, weight="bold", bg=False)
    s.box(274, 288, 50, 70, C["crew"], "#4c5a52", 1.2)
    s.label(281, 60, "chain", 10, bg=False)
    s.label(281, 57, "locker", 10, bg=False)
    s.g.poly([s.P(258, 42.2), s.P(272, 42.2), s.P(268, 46), s.P(262, 46.5)], "#2f8fb8", "#123", 2)
    s.label(265, 39, "THE BREACH (on the reef)", 11, weight="bold", fill="#1a5f80")
    # spine
    pts = []
    s.box(44, 290, 58, 62, "#ffffff", "#4c5a52", 1.2)
    s.label(229, 60, "THE SPINE (4 m)", 11, weight="bold", bg=False)
    for xb in bulk:
        s.wt(xb, 56.5, 63.5)
    s.box(210, 266, 42.5, 77.5, "url(#hatchw)", "#2f8fb8", 1, op=0.55)
    s.g.poly([s.P(266, 42.5), s.P(286, 46), s.P(298, 54), s.P(298, 66), s.P(286, 74), s.P(266, 77.5)], "url(#hatchw)", "#2f8fb8", 1, 0.55)
    for (x0, x1, l) in [(106, 112, "B"), (177, 183, "D"), (204, 210, "E"), (249, 255, "F")]:
        s.stair(x0, x1, 63, 69, l)
    s.robot(96, 64, "R1")
    s.poi(133, 58, 12)
    s.poi(193, 75.5, 14)
    s.poi(158, 56, 13)
    s.label(40, 36.5, "WT doors (yellow-black): the bridge's door board closes them all (10 s warning); a lever "
            "either side opens one while held. Dogs cannot open them.", 11, anchor="start", weight="bold")
    s.label(196, 88.6, "", 1, bg=False)

    # ---------------------------------------------------------------- 7. outside: the reef and the boats' lanes
    s = strips[6]
    s.title("THE SHIP IN ITS WATER: bounds, the reef, the boats' lanes and the timetable",
            "map bounds x 0-340, y 0-120; the strip shows the ship's waters at the plan's scale")
    s.g.poly([s.P(262, 31), s.P(318, 30.5), s.P(318, 89.5), s.P(276, 88), s.P(294, 70), s.P(300, 52), s.P(284, 40)],
             "#9fd9c9", "#3c8f80", 1.5, 0.8)
    s.hull("#ffffff")
    s.label(310, 84, "REEF", 13, weight="bold", fill="#2b6e60", bg=False)
    s.label(310, 80, "(scenery)", 10, fill="#2b6e60", bg=False)
    s.route([(154, 35), (154, 31)], C["mover"], "2 0", 3)
    s.label(176, 33, "tender lane: south, out of bounds in 20 s", 11, fill=C["mover"], weight="bold")
    s.route([(158, 85), (158, 89)], C["mover"], "2 0", 3)
    s.label(212, 87.5, "port tender lane: round the stern, north", 11, fill=C["mover"], weight="bold")
    for x0 in (92, 106, 120, 186, 200, 214):
        s.route([(x0 + 5.5, 41), (x0 + 5.5, 32)], C["extract"], "3 4", 2)
        s.route([(x0 + 5.5, 79), (x0 + 5.5, 88)], C["extract"], "3 4", 2)
    s.label(108, 72, "lifeboats motor straight out to the shore station (off the map, 1.2 km south)", 11,
            fill=C["extract"], weight="bold")
    s.label(170, 60, "Timetable (default, HOTEL power)", 14, weight="bold")
    rows = ["0:00 low tide, list 3.0 deg; doors open; HOTEL", "1:30 theatre show (every 5:00)",
            "2:30 tender (stbd), then 7:30 and 12:30", "6:00 AI raiders drop: pool deck",
            "7:00 casino vault opens 90 s (again 17:00)", "8:00 lurch: +0.5 deg (props slide)",
            "about 13:00 port lifeboats jam (5 deg)", "14:00 AI raiders drop: promenades",
            "15:00 lurch: stbd pontoon awash", "17:30 tender at the PORT landings (and 22:30)",
            "21:00 lurch: list 7.3 deg", "25:00 raid ends: list 8.0, tide +1.0 m"]
    for i, r in enumerate(rows):
        col, row = divmod(i, 6)
        s.label(70 + col * 112, 54 - row * 3.6, r, 12, anchor="start")

    # ---------------------------------------------------------------- legend and scale
    ly = tops[-1] + STRIP_H + 40
    g.rect(26, ly - 10, 1948, 300, "#ffffff", "#c8c8c8", 1, rx=6)
    g.text(40, ly + 18, "LEGEND", 18, "start", "bold")
    items = [
        ("stair", "Stair tower A, B, D, E, F (doors at every deck it serves)"),
        ("lift", "Glass lift (N1, N2, S1, S2): L2, L3, L4, L5, L8, L9"),
        ("extract", "Extract X1 helipad beam, X2 lifeboat, X3 tender, X4 funnel uplink"),
        ("spawn", "Player drop-pod zone P1-P6 (two pods each)"),
        ("boss", "Boss: THE COMMODORE (bridge 70 %, theatre stage 30 %)"),
        ("robot", "Robot group: R dog pack (kennel), G Gull drones"),
        ("turret", "Bollard anti-piracy turret (offline on BEAM power)"),
        ("loot", "Loot: 3/4 high-tier spot; S cabin safe, B bell cart, V cage vault, K lifeboat locker, "
                 "M medical, D duffels, C coil chance"),
        ("mover", "Moving or scripted (magenta): lifts, boats, stage, piano, slides"),
        ("route", "Route: outside stairs, slides, zipline (blue)"),
        ("wt", "Watertight door (sliding, hold-to-open)"),
        ("water", "Floods during a raid (blue hatch)"),
        ("poi", "POI number (MAP.md, section 5)"),
    ]
    for i, (kind, txt) in enumerate(items):
        col, row = divmod(i, 7)
        x = 50 + col * 960
        y = ly + 52 + row * 34
        if kind == "stair":
            g.rect(x - 10, y - 10, 20, 20, C["stair"], "#000", 1)
        elif kind == "lift":
            g.circle(x, y, 9, C["lift"], "#fff", 1.5)
        elif kind == "extract":
            g.circle(x, y, 11, C["extract"], "#fff", 2)
        elif kind == "spawn":
            g.poly([(x, y - 11), (x + 10, y + 8), (x - 10, y + 8)], C["spawn"], "#fff", 2)
        elif kind == "boss":
            g.poly([(x, y - 12), (x + 12, y), (x, y + 12), (x - 12, y)], C["boss"], "#fff", 2)
        elif kind == "robot":
            g.rect(x - 12, y - 9, 24, 18, C["robot"], "#fff", 2, rx=8)
        elif kind == "turret":
            g.poly([(x, y - 9), (x + 9, y + 7), (x - 9, y + 7)], "#fff", C["robot"], 3)
        elif kind == "loot":
            g.rect(x - 8, y - 8, 16, 16, C["loot"], "#fff", 1.5, rx=2)
        elif kind == "mover":
            g.rect(x - 12, y - 8, 24, 16, C["mover"], C["mover"], 2, "5 3", 0.25)
        elif kind == "route":
            g.line([(x - 14, y), (x + 14, y)], C["route"], 3, "8 5")
        elif kind == "wt":
            g.rect(x - 4, y - 10, 8, 20, "url(#wtp)", "#000", 1)
        elif kind == "water":
            g.rect(x - 12, y - 8, 24, 16, "url(#hatchw)", "#2f8fb8", 1.5)
        elif kind == "poi":
            g.circle(x, y, 10, "#fff", C["text"], 2)
            g.text(x, y + 4, "4", 12, "middle", "bold")
        g.text(x + 24, y + 5, txt, 14)
    # scale bar
    sx, sy = 1480, ly + 260
    for i in range(5):
        g.rect(sx + i * 10 * S, sy, 10 * S, 10, "#222" if i % 2 == 0 else "#fff", "#222", 1)
    for i in range(6):
        g.text(sx + i * 10 * S, sy - 6, f"{i * 10}", 12, "middle")
    g.text(sx + 50 * S + 12, sy + 10, "m", 13)
    g.text(sx, sy + 32, "scale 1 : 6.6 px per metre (all deck strips)", 12, fill=C["note"])
    g.text(50, ly + 290, "Hull 264 m x 36 m; bridge wings to 46 m. Every deck strip shows the same x and y window "
           "(x 26-318, y 30-90).", 13, fill=C["note"])
    svg = os.path.join(OUT, "plan.svg")
    g.save(svg)
    render_png(svg, os.path.join(OUT, "plan.png"), g.w, g.h)
    return g.w, g.h


# ---------------------------------------------------------------------------------------------------- section
def section():
    W, H = 2000, 1110
    g = Svg(W, H)
    g.text(36, 42, "OPALINE REEF: long section along the centreline (seen from starboard), cross-section through "
           "the atrium, and the raid's list", 26, "start", "bold")
    g.text(36, 70, "Ship frame: decks stay level in the sim; the sea (blue) is level with the world, so it tilts "
           "against the ship as the list grows. Heights in metres (z), sea level 0 at the start.", 15,
           fill=C["note"])
    # ---------------- long section
    s_ = 6.4
    zmin, zmax = -12.0, 46.0
    ox, top = 60.0, 100.0

    def X(x):
        return ox + (x - 26) * s_

    def Z(z):
        return top + (zmax - z) * s_

    def B(x0, x1, z0, z1, fill, stroke="#55606b", sw=1.0, dash=None, op=1.0):
        g.rect(X(x0), Z(z1), (x1 - x0) * s_, (z1 - z0) * s_, fill, stroke, sw, dash, op)

    def T(x, z, t, size=12, anchor="middle", weight="normal", fill=None, bg=False):
        g.text(X(x), Z(z) + size * 0.35, t, size, anchor, weight, fill, bg)

    g.rect(X(26), Z(zmax), (318 - 26) * s_, (zmax - zmin) * s_, "#eef6fa", "#bcd", 1)
    g.rect(X(26), Z(0), (318 - 26) * s_, (0 - zmin) * s_, "#bfe6ec", "none", 0)
    # reef
    g.poly([(X(250), Z(-12)), (X(250), Z(-10.5)), (X(272), Z(-8.6)), (X(300), Z(-5.5)), (X(318), Z(-3)),
            (X(318), Z(-12))], "#9fd9c9", "#3c8f80", 1.5)
    T(306, -8.5, "REEF", 12, weight="bold", fill="#2b6e60")
    # hull profile
    hull = [(40, 6.0), (40, -6.0), (44, -9.0), (262, -9.0), (276, -8.0), (292, -4.5), (300, 0), (305, 6.0),
            (306, 10.5), (270, 10.5), (270, 6.0)]
    g.poly([(X(x), Z(z)) for x, z in hull], "#ffffff", C["hull_line"], 2.2)
    # superstructure with stern terraces
    sup = [(40, 6.0), (40, 9.5), (43, 9.5), (43, 13.0), (46, 13.0), (46, 16.2), (49, 16.2), (49, 19.4), (52, 19.4),
           (52, 22.6), (55, 22.6), (55, 26.0), (58, 26.0), (58, 29.5), (104, 29.5), (104, 26.0), (222, 26.0),
           (222, 33.0), (256, 33.0), (256, 26.0), (270, 26.0), (270, 6.0)]
    g.poly([(X(x), Z(z)) for x, z in sup], "#ffffff", C["hull_line"], 2.0)
    decks = [("L0", -7.0, 44, 176), ("L1", -3.5, 44, 290), ("L2", 2.4, 43, 270), ("L3", 6.0, 40, 270),
             ("L4", 9.5, 43, 270), ("L5", 13.0, 46, 270), ("L6", 16.2, 49, 256), ("L7", 19.4, 52, 256),
             ("L8", 22.6, 55, 270), ("L9", 26.0, 58, 256), ("L10", 29.5, 58, 256)]
    for nm, z, x0, x1 in decks:
        g.line([(X(x0), Z(z)), (X(x1), Z(z))], "#7d8790", 1.3)
        g.text(X(26) - 6, Z(z) + 4, f"{nm} {z:+.1f}", 11, "end", "bold" if nm in ("L1", "L2", "L3", "L5", "L9")
               else "normal")
    # spaces
    B(64, 140, -7.0, -0.4, C["engine"], "#4c5a52", 1.4)
    T(95, -2.6, "ENGINE", 10, weight="bold")
    T(95, -4.2, "ROOM", 10, weight="bold")
    for x0 in (68, 108):
        B(x0, x0 + 14, -7.0, -1.0, "#8fa69a", "#2f3e36", 1.2)
    B(126, 140, -3.5, -0.4, "#f1e7b8", "#6b5a12", 1.5)
    T(133, -2.0, "ECR", 11, weight="bold")
    B(44, 64, -7.0, -0.4, C["engine"], "#4c5a52", 1.0)
    T(54, -4.5, "pods", 10)
    B(140, 176, -7.0, -3.5, "#cfd9de", "#4c5a52", 1.0)
    T(158, -5.3, "pump room", 10)
    B(140, 290, -3.5, -0.4, "#ffffff", "#4c5a52", 1.0)
    T(229, -1.9, "SPINE: floods from the bow", 10, weight="bold")
    B(180, 196, -3.5, -0.4, "#b9c4d6", "#22304a", 1.6)
    T(188, -1.9, "CITADEL", 9, weight="bold")
    B(44, 270, -0.4, 2.4, "#e2e2e2", "#aaa", 0.6)
    T(100, 1.0, "tanks, crew cabins (not playable)", 10, fill="#777")
    B(140, 176, 2.4, 26.0, C["void"], "#2d6f95", 1.8)
    T(158, 22.0, "ATRIUM", 12, weight="bold")
    T(158, 19.6, "void L2-L9", 10)
    g.add(f'<path d="M{X(146):.1f},{Z(26):.1f} Q{X(158):.1f},{Z(33.5):.1f} {X(170):.1f},{Z(26):.1f}" '
          f'fill="#d8ebf7" stroke="#2d6f95" stroke-width="2"/>')
    T(158, 28.1, "Lantern", 9)
    for xl in (151, 164):
        g.line([(X(xl), Z(2.4)), (X(xl), Z(26))], C["lift"], 2.5, "6 3")
    g.rect(X(149.7), Z(13.0 + 2.6), 2.6 * s_, 2.6 * s_, C["lift"], "#fff", 1)
    g.rect(X(162.7), Z(6.0 + 2.6), 2.6 * s_, 2.6 * s_, C["lift"], "#fff", 1)
    B(210, 248, 2.4, 13.0, C["theatre"], "#6b3a5e", 1.4)
    g.poly([(X(210), Z(5.6)), (X(234), Z(2.4)), (X(234), Z(2.4)), (X(210), Z(2.4))], "#c8a7bf", "#6b3a5e", 1)
    B(210, 222, 9.5, 10.3, "#a77a9a", "#6b3a5e", 1)
    T(216, 11.4, "circle", 9)
    B(236, 248, 3.4, 22.6, "url(#hatch)", "#6b3a5e", 1.2)
    B(236, 248, -0.4, 3.4, "#d7c9df", "#4b2a5e", 1.0)
    B(237, 245, 3.2, 3.6, C["mover"], C["mover"], 1)
    T(229, 7.0, "THEATRE", 11, weight="bold")
    T(242, 16.0, "fly", 9)
    T(242, 14.4, "tower", 9)
    T(242, 1.3, "trap", 8)
    B(183, 204, 6.0, 9.5, C["casino"], "#2e6b4c", 1.2)
    T(193.5, 7.75, "CASINO", 10, weight="bold")
    B(112, 140, 6.0, 13.0, C["shops"], "#8b6a3c", 1.2)
    T(126, 9.5, "ARCADE", 10, weight="bold")
    B(46, 100, 6.0, 13.0, "#f3e6cf", "#6a6458", 1.2)
    T(86, 9.5, "DINING ROOM", 10, weight="bold")
    B(46, 140, 13.0, 16.2, C["cabins"], "#7a6f8c", 1.2)
    B(176, 270, 13.0, 16.2, C["cabins"], "#7a6f8c", 1.2)
    T(86, 14.6, "L5 CABIN DECK (playable)", 10, weight="bold")
    T(230, 14.6, "L5 CABIN DECK", 10, weight="bold")
    B(49, 140, 16.2, 22.6, "url(#hatchg)", "#999", 0.8)
    B(176, 256, 16.2, 22.6, "url(#hatchg)", "#999", 0.8)
    T(86, 19.4, "L6-L7 sealed (rings, stairs)", 10, fill="#555", bg=True)
    B(256, 270, 22.6, 26.0, C["bridge"], "#2c3f66", 1.8)
    T(263, 24.3, "BRIDGE", 10, weight="bold")
    B(240, 256, 22.6, 26.0, C["bridge"], "#4a5a78", 1.0, None, 0.6)
    B(222, 256, 26.0, 29.5, C["interior"], "#55606b", 1.0)
    T(239, 27.75, "Lido / Observatory", 9)
    # helipad
    B(271, 293, 12.4, 13.0, "#7fbf8f", "#205a33", 1.8)
    for xs in (276, 288):
        g.line([(X(xs), Z(12.4)), (X(xs - 3), Z(6.0))], "#555", 2)
    g.rect(X(278), Z(30), 8 * s_, 17 * s_, "#bff0cf", "none", 0, op=0.55)
    T(282, 22, "beam", 10, fill=C["extract"], weight="bold")
    T(282, 14.8, "HELIPAD X1", 10, weight="bold", fill=C["extract"])
    T(287, 7.8, "forecastle", 9)
    # pool deck items
    B(112, 124, 26.0, 38.0, "#f39c8b", "#8a2c1c", 1.6)
    T(118, 36.6, "slide", 9, weight="bold")
    T(118, 35.0, "tower", 9, weight="bold")
    B(82, 102, 29.5, 44.0, "#f6c27a", "#7a4a12", 1.6)
    T(92, 41.5, "FUNNEL", 10, weight="bold")
    B(102, 107, 36.5, 37.0, C["extract"], C["extract"], 1)
    T(104.5, 38.6, "X4", 10, weight="bold", fill=C["extract"])
    B(128, 142, 24.8, 26.0, C["pool"], "#2d7f95", 1)
    B(176, 204, 24.6, 26.0, C["pool"], "#2d7f95", 1)
    g.line([(X(124), Z(38)), (X(236), Z(33.5))], "#1f6fb2", 2.4, "10 5")
    g.line([(X(236), Z(29.5)), (X(236), Z(34))], "#1f6fb2", 3)
    T(180, 37.6, "SKYLINE zipline 118 m", 10, fill="#1f6fb2", weight="bold")
    # stairs
    for (x0, x1, l, z0, z1) in [(66, 72, "A", 2.4, 29.5), (106, 112, "B", -7.0, 29.5), (177, 183, "D", -3.5, 26.0),
                                (204, 210, "E", -3.5, 26.0), (249, 255, "F", -3.5, 22.6)]:
        B(x0, x1, z0, z1, C["stair"], "#000", 1, None, 0.85)
        g.text(X((x0 + x1) / 2), Z(z1) - 5, l, 14, "middle", "bold")
    # bulkheads
    for xb in (64, 104, 140, 176, 210, 248):
        g.line([(X(xb), Z(-9)), (X(xb), Z(-3.5))], "#111", 3.2)
        g.line([(X(xb), Z(-1.2)), (X(xb), Z(2.4))], "#111", 3.2)
        g.rect(X(xb) - 3, Z(-1.2), 6, 2.3 * s_, "url(#wtp)", "#000", 1)
    for (x0, x1, nm) in [(40, 64, "C7"), (64, 104, "C6"), (104, 140, "C5"), (140, 176, "C4"), (176, 210, "C3"),
                         (210, 248, "C2"), (248, 304, "C1")]:
        T((x0 + x1) / 2, -10.6, nm, 12, weight="bold", fill="#1a5f80")
    # flood at end of raid (default): C1 to -1.0, C2 -1.9, C3 -2.6 (centreline)
    for (x0, x1, zt) in [(250, 290, -1.0), (210, 248, -1.9), (176, 210, -2.9)]:
        B(x0, x1, -3.5, zt, "url(#hatchw)", "#2f8fb8", 1)
    g.poly([(X(258), Z(-9)), (X(270), Z(-8.6)), (X(266), Z(-7.4))], "#2f8fb8", "#123", 1.5)
    T(262, -6.2, "breach", 9, weight="bold", fill="#1a5f80")
    # sea lines
    g.line([(X(26), Z(0)), (X(318), Z(0))], "#1f6fb2", 2)
    g.line([(X(26), Z(1.0)), (X(318), Z(1.0))], "#1f6fb2", 2, "8 5")
    g.text(X(318) + 4, Z(0) + 4, "sea 0:00", 11, "start", fill="#1f6fb2")
    g.text(X(318) + 4, Z(1.0) - 4, "25:00 +1.0", 11, "start", fill="#1f6fb2")
    # lifeboats and tender (near side)
    for x0 in (92, 106, 120, 186, 200, 214):
        g.rect(X(x0), Z(10.0), 11 * s_, 3.4 * s_, "#f6a04d", "#a8501a", 1.2, rx=8, op=0.35)
    T(160, 11.6, "", 1)
    g.rect(X(142), Z(2.2), 20 * s_, 2.6 * s_, C["mover"], C["mover"], 1.2, rx=8, op=0.85)
    T(152, -1.6, "tender", 9, weight="bold", fill=C["mover"])
    # vertical routes text
    T(42, 33.6, "stern terraces: jet + mantle, L3 -> L9", 10, fill=C["route"], anchor="start", weight="bold")
    # scale bar
    for i in range(5):
        g.rect(X(30) + i * 10 * s_, Z(-12) + 22, 10 * s_, 8, "#222" if i % 2 == 0 else "#fff", "#222", 1)
    g.text(X(30), Z(-12) + 46, "0", 11, "middle")
    g.text(X(30) + 50 * s_, Z(-12) + 46, "50 m", 11, "middle")
    g.text(X(30) + 50 * s_ + 40, Z(-12) + 32, "true scale, 6.4 px per metre", 11, fill=C["note"])

    # ---------------- cross-section at x 154 (looking forward: port left, starboard right)
    cs = 7.6
    cx0, ctop = 70.0, 600.0
    czmin, czmax = -12.0, 44.0
    g.text(cx0 - 20, ctop - 26, "CROSS-SECTION at x 154, looking forward",
           17, "start", "bold")

    def CX(y):  # port (y 90) on the left
        return cx0 + (92 - y) * cs

    def CZ(z):
        return ctop + (czmax - z) * cs

    def CB(y0, y1, z0, z1, fill, stroke="#55606b", sw=1.0, dash=None, op=1.0):
        g.rect(CX(y1), CZ(z1), (y1 - y0) * cs, (z1 - z0) * cs, fill, stroke, sw, dash, op)

    def CT(y, z, t, size=11, anchor="middle", weight="normal", fill=None, bg=False):
        g.text(CX(y), CZ(z) + size * 0.35, t, size, anchor, weight, fill, bg)

    g.rect(CX(92), CZ(czmax), 64 * cs, (czmax - czmin) * cs, "#eef6fa", "#bcd", 1)
    g.poly([(CX(42), CZ(6)), (CX(42), CZ(-6)), (CX(46), CZ(-9)), (CX(74), CZ(-9)), (CX(78), CZ(-6)),
            (CX(78), CZ(6))], "#ffffff", C["hull_line"], 2.2)
    g.poly([(CX(42), CZ(6)), (CX(42), CZ(29.5)), (CX(78), CZ(29.5)), (CX(78), CZ(6))], "#ffffff", C["hull_line"], 2)
    for nm, z in [("L0", -7.0), ("L1", -3.5), ("L2", 2.4), ("L3", 6.0), ("L4", 9.5), ("L5", 13.0), ("L6", 16.2),
                  ("L7", 19.4), ("L8", 22.6), ("L9", 26.0)]:
        g.line([(CX(78), CZ(z)), (CX(70), CZ(z))], "#7d8790", 1.2)
        g.line([(CX(50), CZ(z)), (CX(42), CZ(z))], "#7d8790", 1.2)
        g.text(CX(92) - 6, CZ(z) + 4, nm, 11, "end")
    CB(50, 70, 2.4, 26.0, C["void"], "#2d6f95", 1.6)
    CT(60, 18, "ATRIUM", 12, weight="bold")
    CT(60, 15.6, "VOID", 12, weight="bold")
    g.add(f'<path d="M{CX(70):.1f},{CZ(26):.1f} Q{CX(60):.1f},{CZ(33):.1f} {CX(50):.1f},{CZ(26):.1f}" '
          f'fill="#d8ebf7" stroke="#2d6f95" stroke-width="2"/>')
    CB(42, 50, 2.4, 6.0, "#f4ead2", "#6a6458", 1)
    CB(70, 78, 2.4, 6.0, "#f4ead2", "#6a6458", 1)
    CT(46, 4.2, "lobby", 9)
    CT(74, 4.2, "lobby", 9)
    for yl in (51.3, 68.7):
        g.line([(CX(yl), CZ(2.4)), (CX(yl), CZ(26))], C["lift"], 2.5, "6 3")
    CB(57.5, 62.5, -3.5, -0.4, "#ffffff", "#4c5a52", 1)
    CT(60, -1.9, "Spine", 9)
    CB(44, 76, -7.0, -3.5, "#cfd9de", "#4c5a52", 1)
    CT(60, -5.3, "pump room", 9)
    # tender platforms
    CB(35, 42, 2.0, 2.4, "#3a4a56", "#3a4a56", 1)
    CT(38.5, 3.6, "stbd pontoon", 9, weight="bold")
    for (z, y0) in [(2.4, 78), (0.9, 80.5), (-0.6, 83)]:
        CB(y0, y0 + 2.5, z - 0.3, z, "#3a4a56", "#3a4a56", 1)
    CT(84, 3.6, "port landings", 9, weight="bold")
    # lifeboats (behind, dashed)
    CB(37.5, 41.5, 6.6, 10.0, "#f6a04d", "#a8501a", 1.2, "4 3", 0.6)
    CB(78.5, 82.5, 6.6, 10.0, "#f6a04d", "#a8501a", 1.2, "4 3", 0.6)
    CT(39.5, 11.6, "boat", 9)
    CT(80.5, 11.6, "boat", 9)
    CT(84, 15.4, "high side: jams", 9, fill=C["boss"], weight="bold")
    CT(84, 14.0, "at 5 deg", 9, fill=C["boss"], weight="bold")
    # water planes
    for (t, col, dash, lab) in [(0.0, "#1f6fb2", None, "0:00  3.0 deg"), (15.0, "#e07b00", "6 4", "15:00 5.8 deg"),
                                (25.0, "#c0262c", "9 4", "25:00 8.0 deg")]:
        za, zb = sea_z(90, t), sea_z(30, t)
        g.line([(CX(90), CZ(za)), (CX(30), CZ(zb))], col, 2.4, dash)
        ly_ = CZ(42) + 18 * [0.0, 15.0, 25.0].index(t)
        g.line([(CX(90) + 8, ly_), (CX(90) + 40, ly_)], col, 2.4, dash)
        g.text(CX(90) + 46, ly_ + 4, "sea plane " + lab, 11, "start", "bold", col)
    zw = sea_z(42, 25.0)
    g.poly([(CX(42), CZ(2.4)), (CX(42), CZ(zw)), (CX(50), CZ(2.4))], "#5fb8d6", "#1f6fb2", 1, 0.8)
    g.text(CX(28) - 4, CZ(-10.2), "by 25:00 the lobby floods to the void edge", 10, "end", "bold", "#1a5f80")
    g.text(CX(92), CZ(czmin) + 22, "PORT (north, high side)", 12, "start", "bold", "#3b6d78")
    g.text(CX(28), CZ(czmin) + 22, "STARBOARD (south, low side)", 12, "end", "bold", "#3b6d78")
    for i in range(3):
        g.rect(CX(90) + i * 10 * cs, CZ(czmin) + 32, 10 * cs, 7, "#222" if i % 2 == 0 else "#fff", "#222", 1)
    g.text(CX(90) + 30 * cs + 6, CZ(czmin) + 40, "30 m", 11)

    # ---------------- timeline chart
    tx0, ty0, tw, th = 640.0, 600.0, 1300.0, 380.0
    g.text(tx0, ty0 - 26, "THE RAID'S LIST and the starboard sea height (data curve; PUMPS halves the base rate)",
           17, "start", "bold")
    g.rect(tx0, ty0, tw, th, "#ffffff", "#bbb", 1)

    def TX(t):
        return tx0 + t / 25.0 * tw

    def TY(d):
        return ty0 + th - d / 9.0 * th

    def TY2(z):
        return ty0 + th - (z + 0.0) / 4.5 * th

    for d in range(0, 10):
        g.line([(tx0, TY(d)), (tx0 + tw, TY(d))], "#eee", 1)
        g.text(tx0 - 6, TY(d) + 4, f"{d} deg", 11, "end")
    for z in (0, 1, 2, 3, 4):
        g.text(tx0 + tw + 6, TY2(z) + 4, f"{z} m", 11, "start", fill="#1f6fb2")
    for t in range(0, 26, 5):
        g.line([(TX(t), ty0), (TX(t), ty0 + th)], "#eee", 1)
        g.text(TX(t), ty0 + th + 18, f"{t}:00", 12, "middle")
    pts = []
    ptsp = []
    ptsz = []
    t = 0.0
    while t <= 25.0001:
        pts.append((TX(t), TY(list_deg(t))))
        ptsp.append((TX(t), TY(list_deg(t, True))))
        ptsz.append((TX(t), TY2(sea_z(42, t))))
        t += 0.05
    g.line(ptsz, "#1f6fb2", 2.2, "7 4")
    g.line(ptsp, "#7a8a96", 2.2, "4 4")
    g.line(pts, "#c0262c", 3.2)
    g.line([(tx0, TY2(2.3)), (tx0 + tw, TY2(2.3))], "#1f6fb2", 1, "2 4")
    g.text(TX(0.3), TY2(2.3) - 5, "stbd pontoon awash (sea at 2.3 m)", 11, "start", fill="#1f6fb2")
    g.line([(tx0, TY(5.0)), (tx0 + tw, TY(5.0))], C["boss"], 1, "2 4")
    g.text(TX(0.3), TY(5.0) - 5, "port lifeboats jam (5.0 deg)", 11, "start", fill=C["boss"])
    for i, (col, dash, lab) in enumerate([("#c0262c", None, "list, HOTEL or BEAM power (left axis)"),
                                          ("#7a8a96", "4 4", "list, PUMPS the whole raid"),
                                          ("#1f6fb2", "7 4", "sea height at the starboard side (right axis)")]):
        yy = TY(1.9) + i * 20
        g.line([(TX(16.2), yy), (TX(17.4), yy)], col, 3 if i == 0 else 2.2, dash)
        g.text(TX(17.6), yy + 4, lab, 12, "start", "bold", col)
    ev = [(1.5, "show"), (2.5, "tender"), (6.0, "AI drop"), (7.0, "vault"), (7.5, "tender"), (8.0, "lurch"),
          (12.5, "tender"), (14.0, "AI drop"), (15.0, "lurch"), (17.0, "vault"), (17.5, "tender (port)"),
          (21.0, "lurch"), (22.5, "tender (port)")]
    for i, (t, lab) in enumerate(ev):
        y = ty0 + 16 + (i % 3) * 15
        g.line([(TX(t), ty0), (TX(t), ty0 + th)], "#d0307a" if "lurch" not in lab else "#c0262c", 1, "3 3")
        g.text(TX(t) + 3, y, lab, 11, "start", "bold", "#d0307a" if "lurch" not in lab else "#c0262c")
    g.text(tx0, ty0 + th + 44, "Lurches at 8:00, 15:00 and 21:00 add 0.5 deg each over 1.5 s (shake, sliding props, "
           "a short push toward starboard). The tide rises 1.0 m over the raid.", 13, fill=C["note"])
    g.text(tx0, ty0 + th + 64, "Theatre shows (1:30 + every 5:00), the vault (7:00, 17:00) and the lifts run on the "
           "HOTEL clock: it stops while the power is on PUMPS or BEAM.", 13, fill=C["note"])
    svg = os.path.join(OUT, "section.svg")
    g.save(svg)
    render_png(svg, os.path.join(OUT, "section.png"), W, H)
    return W, H


if __name__ == "__main__":
    print("plan", plan())
    print("section", section())
    for t in (8, 12, 13, 14, 15, 17.5, 21, 25):
        print(f"t {t:5.1f} list {list_deg(t):.2f} (pumps {list_deg(t, True):.2f})  sea stbd {sea_z(42, t):.2f}  "
              f"port {sea_z(78, t):.2f}")
