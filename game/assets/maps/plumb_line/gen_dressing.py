#!/usr/bin/env python3
"""SKYFOOT's dressing files (game/assets/maps/plumb_line/dressing/*.ron), written from the tables below.

The story layout (design/maps/tether_base/STORY_LAYOUT.md; its plan's coordinates are in
design/maps/tether_base/src/make_story_plan.py) is the source; this file holds its coordinates as authored tables and
writes one kit document per zone. Run it from anywhere: `python gen_dressing.py`. Then `kit_check plumb_line` must be
clean. Design frame: x east, y north, z up (the plateau 0, Spindle's terrace -14); yaw 0 = east, counter-clockwise.
Edit the tables here, not the .ron files.

The map's own geometry (the buildings, the Rim, the yards, the ground's relief) is code and `plumb_line.ron`; the
ground's relief keeps flat under the roads listed here (`plumb_line.ron` `terrain.flat_lines`).
"""
import math
import os

OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "dressing")
# the wind comes from the east (MAP.md M7): drifts and tails lie to the west of what stops it
WIND_TO = 180.0


def f(v):
    return ("%.2f" % v).rstrip("0").rstrip(".") if isinstance(v, float) else str(v)


def val(v):
    if isinstance(v, list):
        return "[%s]" % ", ".join(val(x) for x in v)
    if isinstance(v, tuple):
        return "(%s)" % ", ".join(val(x) for x in v)
    if isinstance(v, bool):
        return "true" if v else "false"
    if isinstance(v, str):
        return '"%s"' % v
    return f(float(v)) if isinstance(v, float) else str(v)


class Doc:
    def __init__(self, name, about):
        self.name, self.about = name, about
        self.pieces, self.paths, self.areas, self.rules = [], [], [], []
        self.ids = set()

    def note(self, text):
        self.pieces.append("        // " + text)

    def rule_note(self, text):
        self.rules.append("        // " + text)

    def piece(self, id, kit, x, y, size, yaw=0.0, z=0.0, settings=None, collides=None, tilt=None, on_ground=True,
              seed=None):
        assert id not in IDS, id
        IDS.add(id)
        PLACED.append(dict(id=id, kit=kit, x=float(x), y=float(y), z=float(z), size=tuple(map(float, size)),
                           yaw=float(yaw), collides=collides is not False, on_ground=on_ground, doc=self.name))
        s = '        (id: "%s", kit: "%s", position: [%s, %s, %s], dimensions_m: [%s, %s, %s], yaw_deg: %s' % (
            id, kit, f(float(x)), f(float(y)), f(float(z)), f(float(size[0])), f(float(size[1])), f(float(size[2])),
            f(float(yaw % 360.0)))
        if tilt:
            s += ", tilt_deg: [%s, %s]" % (f(float(tilt[0])), f(float(tilt[1])))
        if on_ground:
            s += ", on_ground: true"
        if collides is not None:
            s += ", collides: %s" % val(collides)
        if seed is not None:
            s += ", seed: %d" % seed
        if settings:
            s += ", settings: {%s}" % ", ".join('"%s": %s' % (k, val(v)) for k, v in settings.items())
        self.pieces.append(s + "),")

    def line(self, id, kit, pts, size_wh, max_len, settings=None, gap=0.0, **kw):
        """A run of straight pieces along a polyline, each at most `max_len` long (+X along the run)."""
        n = 0
        for a, b in zip(pts, pts[1:]):
            length = math.dist(a, b)
            if length < 0.5:
                continue
            k = max(1, math.ceil(length / max_len))
            yaw = math.degrees(math.atan2(b[1] - a[1], b[0] - a[0]))
            for i in range(k):
                t0, t1 = i / k, (i + 1) / k
                cx = a[0] + (b[0] - a[0]) * (t0 + t1) / 2
                cy = a[1] + (b[1] - a[1]) * (t0 + t1) / 2
                self.piece("%s_%d" % (id, n), kit, cx, cy, (length / k - gap, size_wh[0], size_wh[1]), yaw,
                           settings=settings, **kw)
                n += 1

    def ribbon(self, id, kit, pts, width, settings=None, step=6.0, max_len=380.0, round_corners=True):
        """A path piece along a polyline: its corners rounded, a point every `step` m (each drops onto the ground),
        cut into pieces at most `max_len` long."""
        pts = [(float(x), float(y)) for x, y in pts]
        for _ in range(2 if round_corners else 0):  # Chaikin: round the corners, keep the ends
            out = [pts[0]]
            for a, b in zip(pts, pts[1:]):
                out.append((a[0] * 0.75 + b[0] * 0.25, a[1] * 0.75 + b[1] * 0.25))
                out.append((a[0] * 0.25 + b[0] * 0.75, a[1] * 0.25 + b[1] * 0.75))
            out.append(pts[-1])
            pts = out
        dense = [pts[0]]
        for a, b in zip(pts, pts[1:]):
            k = max(1, math.ceil(math.dist(a, b) / step))
            dense += [(a[0] + (b[0] - a[0]) * i / k, a[1] + (b[1] - a[1]) * i / k) for i in range(1, k + 1)]
        runs, run, far = [], [dense[0]], 0.0
        for a, b in zip(dense, dense[1:]):
            far += math.dist(a, b)
            run.append(b)
            if far >= max_len:
                runs.append(run)
                run, far = [b], 0.0
        if len(run) > 1:
            runs.append(run)
        for n, run in enumerate(runs):
            pid = "%s_%d" % (id, n) if len(runs) > 1 else id
            assert pid not in IDS, pid
            IDS.add(pid)
            st = ""
            if settings:
                st = ", settings: {%s}" % ", ".join('"%s": %s' % (k, val(v)) for k, v in settings.items())
            self.pieces.append('        (id: "%s", kit: "%s", points: [%s], width_m: %s, on_ground: true%s),' % (
                pid, kit, ", ".join("[%s, %s, 0]" % (f(x), f(y)) for x, y in run), f(float(width)), st))

    def path(self, id, pts, width, tags):
        assert id not in IDS, id
        IDS.add(id)
        self.paths.append('        (id: "%s", points: [%s], width_m: %s, tags: [%s]),' % (
            id, ", ".join("[%s, %s, 0]" % (f(float(p[0])), f(float(p[1]))) for p in pts), f(float(width)),
            ", ".join('"%s"' % t for t in tags)))

    def area(self, id, outline, tags):
        assert id not in IDS, id
        IDS.add(id)
        self.areas.append('        (id: "%s", outline: [%s], tags: [%s]),' % (
            id, ", ".join("[%s, %s]" % (f(float(p[0])), f(float(p[1]))) for p in outline),
            ", ".join('"%s"' % t for t in tags)))

    def rule(self, text):
        self.rules.append("        " + text.strip() + ",")

    def write(self):
        out = ["// SKYFOOT's dressing: %s" % self.about,
               "// Written by ../gen_dressing.py from the story layout's tables: edit that, not this file.", "(",
               "    schema: 2,", '    map_id: "plumb_line",']
        for key, items in (("areas", self.areas), ("paths", self.paths), ("pieces", self.pieces),
                           ("rules", self.rules)):
            if items:
                out += ["    %s: [" % key] + items + ["    ],"]
        out.append(")")
        with open(os.path.join(OUT, self.name + ".ron"), "w", encoding="utf-8", newline="\n") as fh:
            fh.write("\n".join(out) + "\n")


IDS = set()
# every piece placed (for gen_story.check: nothing stands inside the map's own buildings)
PLACED = []


def offset(pts, d):
    """The polyline moved `d` metres to its left."""
    out = []
    for i, p in enumerate(pts):
        a, b = pts[max(i - 1, 0)], pts[min(i + 1, len(pts) - 1)]
        dx, dy = b[0] - a[0], b[1] - a[1]
        n = math.hypot(dx, dy)
        out.append((p[0] - dy / n * d, p[1] + dx / n * d))
    return out


def clip(pts, keep):
    """The runs of polyline `pts` (resampled every 2 m) where `keep(x, y)` holds."""
    dense = [pts[0]]
    for a, b in zip(pts, pts[1:]):
        k = max(1, math.ceil(math.dist(a, b) / 2.0))
        dense += [(a[0] + (b[0] - a[0]) * i / k, a[1] + (b[1] - a[1]) * i / k) for i in range(1, k + 1)]
    runs, run = [], []
    for p in dense:
        if keep(*p):
            run.append(p)
        else:
            if len(run) > 1:
                runs.append(run)
            run = []
    if len(run) > 1:
        runs.append(run)
    return runs


def inside(r, x, y, m=0.0):
    return r[0] - m <= x <= r[2] + m and r[1] - m <= y <= r[3] + m


# ------------------------------------------------------------------------------------------------ the roads (5.1)
# name: (surface, width, points). Surfaces: asphalt, gravel, dirt (a gravel ribbon with ruts). The same lines are
# `plumb_line.ron` `terrain.flat_lines` where they cross the relief.
ROADS = {
    "west_road": ("asphalt", 8, [(14, 500), (108, 500), (220, 514), (300, 503), (345, 500), (420, 500)]),
    "camp_road": ("gravel", 6, [(220, 514), (220, 570), (220, 735), (220, 745), (196, 748), (169, 750)]),
    "shore_road": ("gravel", 6, [(220, 735), (220, 748), (300, 780), (420, 790), (520, 772), (600, 758), (660, 728),
                                 (662, 690), (662, 670), (684, 670)]),
    "bay_branch": ("gravel", 6, [(520, 772), (500, 740)]),
    "lamp_road": ("asphalt", 8, [(900, 115), (897, 330), (892, 560), (862, 590), (860, 600), (860, 616), (845, 650),
                                 (840, 660), (828, 690)]),
    "south_road": ("asphalt", 8, [(945, 14), (945, 115), (900, 115), (660, 115), (630, 115), (608, 150), (580, 188)]),
    "rim_road": ("asphalt", 8, [(608, 150), (546, 165), (536, 160), (536, 30)]),
    "low_road_east": ("asphalt", 8, [(536, 30), (500, 70), (440, 94), (291, 96)]),
    "yard_road": ("gravel", 6, [(897, 316), (690, 316)]),
    "low_road": ("asphalt", 8, [(291, 0), (291, 100)]),
    "main_street": ("asphalt", 10, [(291, 100), (291, 330)]),
    "depot_road": ("asphalt", 8, [(291, 345), (291, 380)]),
}
TRACKS = {
    "patrol_west": [(30, 410), (30, 850), (372, 852)],
    "patrol_east": [(972, 830), (972, 30), (556, 30)],
    "farm_track": [(28, 300), (100, 292), (172, 250)],
    "recovery_track": [(180, 118), (130, 112), (100, 108)],
    "bluff_service": [(169, 750), (169, 792)],
    "spoil_track": [(376, 716), (360, 690), (350, 650)],
}
# roads whose route is one lane where a story stands in the other (run, width, offset to the left): the Last Queue
# fills the Lamp Road's east lane from (897, 330) to (862, 590) (gen_story.py), so its route is the west lane there
LANES = {
    "lamp_road": [([(900, 115), (897, 330)], 8, 0.0),
                  ([(897, 330), (892, 560), (862, 590)], 3.5, 2.25),
                  ([(862, 590), (860, 600), (860, 616), (845, 650), (840, 660), (828, 690)], 8, 0.0)],
}
# where the map's own ground is already paved (the anchor's and the hall's apron, the yards' ballast, the tower's
# forecourt, Spindle's streets): the roads there are paths only, with no ribbon on top
PAVED = [(420, 390, 580, 740), (345, 494, 420, 506), (560, 462, 655, 478), (620, 330, 820, 545), (300, 480, 360, 530),
         (170, 100, 445, 330), (170, 330, 300, 380), (486, 290, 514, 403.5), (470, 205, 600, 290)]
# the culvert under the West Road where it crosses the Camp Wash (`plumb_line.ron` `terrain.culvert`): its footprint
# is a hole in the relief, its bank the map's boxes; it stands on the wash's floor
CULVERT = dict(x=108.0, y=501.0, length=8.0, width=14.0, r=1.0, floor=-1.8, top=1.5)
# (the route paths stop short of it: the culvert is the road's bed there, so a path over it reads as blocked)
CULVERT_RECT = (104.0, 494.0, 112.0, 508.0)

# the pole lines (5.3): C along the West Road's north verge to the Main Gate (a pole either side of the wash, none in
# it), its branch up the Camp Road to the camp
# and the weather station; D down from the Plaza beside the Shift Incline, along the street under the Rim and down
# Main Street's west pavement (the plan's x 301 is the blocks' east row: the line keeps to the street)
POLE_LINES = {
    "c_west": [(300, 512), (226, 523)],
    "c_west_gate": [(214, 521), (116, 510), (36, 509)],
    "c_camp": [(226, 523), (226, 731)],
    "c_weather": [(212, 756), (176, 756)],
    "d_spindle": [(397, 330), (397, 300), (284, 300), (284, 100)],
}


def roads():
    d = Doc("roads", "the roads and tracks as paths (tagged road, track and route), their surfaces, the culvert "
            "under the West Road and the pole lines along them (STORY_LAYOUT 5.1, 5.3).")
    for name, (surface, w, pts) in ROADS.items():
        if name in LANES:
            for i, (run, lw, off) in enumerate(LANES[name]):
                d.path("road_%s_%d" % (name, i), offset(run, off) if off else run, lw, ["route", "road"])
            continue
        runs = clip(pts, lambda x, y: not inside(CULVERT_RECT, x, y, w / 2 + 0.6))
        for i, run in enumerate(runs):
            d.path("road_" + name + ("_%d" % i if len(runs) > 1 else ""), run, w, ["route", "road"])
    for name, pts in TRACKS.items():
        d.path("track_" + name, pts, 4, ["route", "track"])
    d.note("the roads' surfaces where the ground is bare (the paved aprons and Spindle's streets are the map's own)")
    for name, (surface, w, pts) in ROADS.items():
        runs = clip(pts, lambda x, y: not any(inside(r, x, y, 2.0) for r in PAVED))
        st = {"surface": surface, "ruts": surface == "gravel", "windrow": 0.0, "poles_every_m": 0.0}
        for i, run in enumerate(runs):
            d.ribbon("surface_%s_%d" % (name, i), "road_ribbon", run, w, st, round_corners=False)
    d.note("the dirt tracks: two ruts in the gravel, no verge")
    for name, pts in TRACKS.items():
        d.ribbon("surface_" + name, "road_ribbon", pts, 3.5,
                 {"surface": "gravel", "ruts": True, "windrow": 0.0, "poles_every_m": 0.0})
    c = CULVERT
    d.note("the culvert: the West Road crosses the Camp Wash on it, a 1.5 m hump in the road; the squat lives inside")
    d.piece("west_road_culvert", "culvert", c["x"], c["y"], (c["length"], c["width"], c["top"] - c["floor"]), 0.0,
            z=c["floor"], on_ground=False, settings={"r": c["r"]})
    d.note("pole lines C and D: wooden poles with wires, beside the roads they light")
    for name, pts in POLE_LINES.items():
        d.line("poles_" + name, "pole_line", pts, (2.4, 8.0), 120.0, {"every_m": 30.0})
    d.write()


# ------------------------------------------------------------------------------------------------ the perimeter (5.2)
# (kind, points, state): chain link 2.4 m (the Boundary, the compounds), 1.8 m (the rim-top fence), 3 m (the Line)
BOUNDARY = [
    [(14, 404), (14, 492)], [(14, 508), (14, 866), (380, 866), (380, 838)],
    [(986, 838), (986, 752)], [(986, 738), (986, 446)], [(986, 404), (986, 14), (955, 14)],
    [(935, 14), (668, 14)], [(660, 14), (645, 14)], [(615, 14), (542, 14)],
]
RIM_FENCE = [[(14, 404), (150, 404)], [(156, 404), (234, 404)], [(246, 404), (300, 404)]]
LINE_FENCE = [[(420, 390), (420, 494)], [(420, 506), (420, 740), (494, 740)], [(506, 740), (580, 740), (580, 478)],
              [(580, 462), (580, 390)]]
# the Line wall: precast, 3 m, the public south face, with wire on top (KR-022 `wall_precast`): (from, to, its
# broken stretches in metres from `from`). The ribbon came down through it at x 440-452; the Processional's gap
# (486-514) is the wall's gate
LINE_WALL = [((420, 390), (446, 390), [(20.0, 26.0)]), ((446, 390), (486, 390), [(0.0, 6.0)]),
             ((514, 390), (547, 390), []), ((547, 390), (580, 390), [])]
COMPOUNDS = {
    "plant": [[(680, 676), (680, 815), (930, 815), (930, 608), (868, 608)], [(852, 608), (680, 608), (680, 664)]],
    "camp": [[(150, 570), (214, 570)], [(226, 570), (291, 570), (291, 735), (226, 735)],
             [(214, 735), (150, 735), (150, 570)]],
    "podworks": [[(682, 142), (770, 142)], [(790, 142), (886, 142), (886, 312), (780, 312)], [(760, 312), (682, 312)]],
}
# the breaches (5.2): each a span laid flat across its gap, with its reason
BREACHES = [
    ("drift", [(986, 446), (986, 404)], "the Drift: sand over the east fence, eleven years of wind"),
    ("salvagers", [(668, 14), (660, 14)], "the salvagers' cut: the mesh rolled back for the salvage camp's run"),
    ("rim_hide", [(246, 404), (234, 404)], "the rim fence pushed down at the rim hide (N7)"),
]
# the gates (5.2; request KR-025 `gate` on the fence, meanwhile a gap): (name, at, the fence's yaw, width, booth at,
# note). Where a road goes through, the boom stands open: swung back along the road's edge, clear of it
GATES = [
    ("main_gate", (14, 500), 90, 16, None, "the Main Gate: the West Road's way in; the gatehouse is the map's own"),
    ("freight_gate", (945, 14), 0, 20, (956, 22), "the Freight Gate: a booth only (the relay pad is X3)"),
    ("shore_gate", (986, 745), 90, 14, None, "Shore Gate: chained shut, its boom down"),
    ("rail_gate", (630, 14), 0, 30, None, "the rail gate where the Cut leaves the site"),
    ("line_west", (420, 500), 90, 12, (414, 510), "the Line's west gate, under the skybridge"),
    ("line_east", (580, 470), 90, 16, (586, 482), "the Line's east gate, the yards' road in"),
    ("line_north", (500, 740), 0, 12, (512, 734), "the Line's north gate, the Tension Bay's road"),
    ("plant_south", (860, 608), 0, 16, (874, 614), "the plant's south gate, at the head of the Last Queue"),
    ("plant_west", (680, 670), 90, 12, None, "the plant's west gate, the Shore Road's end"),
    ("camp_south", (220, 570), 0, 12, None, "the camp's south gate, the Camp Road in"),
    ("camp_north", (220, 735), 0, 12, None, "the camp's north gate, to the Shore Road"),
    ("podworks_south", (780, 142), 0, 20, None, "the Pod Works yard's south gate, on the South Road"),
    ("podworks_north", (770, 312), 0, 20, None, "the Pod Works yard's north gate, on the yard road"),
]


def perimeter():
    d = Doc("perimeter", "the Boundary, the rim-top fence, the Line fence and wall, the compounds, their gates and "
            "the breaches (STORY_LAYOUT 3.1, 5.2).")
    d.note("the Boundary: chain link, 2.4 m, 14 m inside the map's edge; the reservoir closes the north")
    for i, run in enumerate(BOUNDARY):
        if run == [(986, 738), (986, 446)]:
            # beside the Drift the sand has piled up the fence for 40 m before it went over (STORY_LAYOUT 4, 12)
            d.line("boundary_%d" % i, "fence_chain_link", [(986, 738), (986, 486)], (0.2, 2.4), 30.0)
            d.piece("boundary_%d_drifted" % i, "fence_chain_link", 986.0, 466.0, (40.0, 0.2, 2.4), 270.0,
                    settings={"buried": [(6.0, 40.0)]})
            continue
        d.line("boundary_%d" % i, "fence_chain_link", run, (0.2, 2.4), 30.0)
    d.note("the rim-top fence on the camp side: lower, with a gap where the Camp Hoist comes up")
    for i, run in enumerate(RIM_FENCE):
        d.line("rim_fence_%d" % i, "fence_chain_link", run, (0.2, 1.8), 30.0)
    d.note("the Line fence round the anchor and the hall: chain link, 3 m")
    for i, run in enumerate(LINE_FENCE):
        d.line("line_fence_%d" % i, "fence_chain_link", run, (0.2, 3.0), 30.0)
    d.note("the Line wall on the public south face: precast panels with wire on top, broken down at x 440-452 "
           "where the ribbon came down through it")
    for i, (a, b, breach) in enumerate(LINE_WALL):
        settings = {"breach": breach} if breach else None
        d.piece("line_wall_%d" % i, "wall_precast", (a[0] + b[0]) / 2, (a[1] + b[1]) / 2,
                (math.dist(a, b), 0.4, 3.0), math.degrees(math.atan2(b[1] - a[1], b[0] - a[0])), settings=settings)
    d.note("the compounds: the plant, the camp, the Pod Works' yard")
    for name, runs in COMPOUNDS.items():
        for i, run in enumerate(runs):
            d.line("%s_fence_%d" % (name, i), "fence_chain_link", run, (0.2, 2.4), 30.0)
    for name, run, about in BREACHES:
        d.note(about)
        d.line("breach_" + name, "fence_chain_link", run, (0.2, 2.4), 30.0, {"state": "flat"})
    def road_dist(x, y):
        best = 1e9
        for _, _, pts in ROADS.values():
            for a, b in zip(pts, pts[1:]):
                L2 = (b[0] - a[0]) ** 2 + (b[1] - a[1]) ** 2
                t = max(0.0, min(1.0, ((x - a[0]) * (b[0] - a[0]) + (y - a[1]) * (b[1] - a[1])) / L2))
                best = min(best, math.dist((x, y), (a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t)))
        return best

    for name, (x, y), yaw, w, booth, about in GATES:
        d.note(about)
        a = math.radians(yaw)
        ux, uy = math.cos(a), math.sin(a)
        on_road = road_dist(x, y) < 2.0
        if on_road:
            # the boom swung open: its post at the gap's end, its arm along the road, into the site
            L = min(w / 2 - 1.0, 6.0)
            nx, ny = -uy, ux
            cx, cy = x + ux * (w / 2 - 0.4), y + uy * (w / 2 - 0.4)
            inward = 1.0 if (500 - cx) * nx + (440 - cy) * ny > 0 else -1.0
            d.piece(name + "_boom", "boom_barrier", cx + nx * inward * L / 2, cy + ny * inward * L / 2,
                    (L, 0.35, 1.1), yaw + 90 * inward)
        elif w > 14:
            # two booms meeting in the middle (at most 9.6 m each: a wide gap keeps a gap)
            for k, s in enumerate((-1, 1)):
                L = min(w / 2 - 0.5, 9.6)
                d.piece("%s_boom_%d" % (name, k), "boom_barrier", x + ux * s * (w / 2 - L / 2), y + uy * s * (w / 2 - L / 2),
                        (L, 0.35, 1.1), yaw + (180 if s > 0 else 0))
        else:
            d.piece(name + "_boom", "boom_barrier", x, y, (min(w - 1.0, 9.6), 0.35, 1.1), yaw)
        if booth:
            d.piece(name + "_booth", "gate_booth", booth[0], booth[1], (2.6, 1.9, 3.05), yaw)
    d.write()


# ------------------------------------------------------------------------------------------------ utilities (5.3)
HV_A = [(746, 612), (690, 598), (630, 584), (585, 566), (572, 558)]
# the lattice pylons (KR-093 `pylon_lattice`): line A's three and line B's four, each strung to the next (the last to
# its substation's gantry)
PYLONS = {"a": [(690, 598), (630, 584), (585, 566), (572, 558)],
          "b": [(925, 596), (932, 500), (932, 400), (930, 318), (876, 280)]}
HV_B = [(776, 620), (925, 596), (932, 500), (932, 400), (930, 318), (876, 280)]
# (line B crosses the Lamp Road twice: its pieces stop either side, the wires' span over the road left out)
HV_RUNS = {"a": HV_A, "b_plant": [(776, 620), (850, 608)],
           "b_east": [(872, 604), (925, 596), (932, 500), (932, 400), (930, 318), (906, 301)],
           "b_podworks": [(888, 288), (876, 280)]}
COOLING = [(668, 826), (722, 800), (722, 700)]
WATER_MAIN = [(640, 826), (520, 780), (420, 798), (300, 788), (258, 740), (255, 704)]
WATER_MAIN_SOUTH = [(255, 696), (200, 560), (162, 500), (160, 402), (160, 386)]


def along_every(pts, every, start=0.0):
    """Points every `every` m along a polyline (from `start` m), with the heading there."""
    out, s, nxt = [], 0.0, start
    for a, b in zip(pts, pts[1:]):
        L = math.dist(a, b)
        while nxt <= s + L:
            t = (nxt - s) / L
            out.append((a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t,
                        math.degrees(math.atan2(b[1] - a[1], b[0] - a[0]))))
            nxt += every
        s += L
    return out


def utilities():
    d = Doc("utilities", "pylon lines A and B, the cooling pipes, the water main's valves and the substations "
            "(STORY_LAYOUT 5.3).")
    d.note("pylon lines A and B, from the plant's transformer yard: lattice pylons strung each to the next")
    for name, pts in PYLONS.items():
        for i, (a, b) in enumerate(zip(pts, pts[1:])):
            span = math.dist(a, b)
            d.piece("pylon_%s_%d" % (name, i), "pylon_lattice", a[0], a[1], (8.0, 8.0, 28.0),
                    math.degrees(math.atan2(b[1] - a[1], b[0] - a[0])),
                    settings={"wires_m": round(span, 1), "sag_m": 7.0 if span > 40 else 2.0})
    d.note("the cooling pipes: twin pipes on saddles from the pump house to the turbine hall's north wall")
    for k, side in enumerate((-0.9, 0.9)):
        d.line("cooling_%d" % k, "pipe_run", offset(COOLING, side), (0.8, 1.2), 30.0, {"paint": "water"})
    d.note("the water main is buried: a valve riser every 80 m along it")
    for k, (x, y, yaw) in enumerate(along_every(WATER_MAIN + WATER_MAIN_SOUTH[1:], 80.0, 40.0)):
        # (where it runs under a road, the riser stands on the verge)
        for _, w, pts in ROADS.values():
            for a, b in zip(pts, pts[1:]):
                L2 = (b[0] - a[0]) ** 2 + (b[1] - a[1]) ** 2
                t = max(0.0, min(1.0, ((x - a[0]) * (b[0] - a[0]) + (y - a[1]) * (b[1] - a[1])) / L2))
                px, py = a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t
                dd = math.dist((x, y), (px, py))
                if dd < w / 2 + 2.0:
                    nx, ny = (-(b[1] - a[1]), b[0] - a[0]) if dd < 1e-6 else (x - px, y - py)
                    n = math.hypot(nx, ny)
                    x, y = px + nx / n * (w / 2 + 2.5), py + ny / n * (w / 2 + 2.5)
        d.piece("water_valve_%d" % k, "pipe_run", x, y, (2.4, 0.5, 0.6), yaw, settings={"paint": "water", "valve": True})
    d.note("the substations at the lines' far ends: the anchor's and the Pod Works'")
    d.piece("substation_anchor", "substation", 572.0, 552.0, (5.2, 3.2, 4.7), 0.0)
    d.piece("substation_podworks", "substation", 876.0, 286.0, (5.2, 3.2, 4.7), 0.0)
    d.write()


def main():
    os.makedirs(OUT, exist_ok=True)
    roads()
    perimeter()
    utilities()
    import gen_story
    gen_story.main()


if __name__ == "__main__":
    import gen_dressing  # one module, so gen_story shares IDS and PLACED with the roads

    gen_dressing.main()
