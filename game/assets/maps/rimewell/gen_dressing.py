#!/usr/bin/env python3
"""RIMEWELL's dressing files (game/assets/maps/rimewell/dressing/*.ron), written from the tables below.

The story layout (design/maps/ice_station/STORY_LAYOUT.md) is the source; this file holds its coordinates as
authored tables and writes one kit document per zone. Run it from anywhere: `python gen_dressing.py`. Then
`kit_check rimewell` must be clean. Design frame: x east, y north, z up; yaw 0 = east, counter-clockwise.
Edit the tables here, not the .ron files.
"""
import math
import os

OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "dressing")
WIND_TO = 110.0  # the way the wind blows (it comes from 160 degrees, SSE): design degrees


def f(v):
    return ("%.2f" % v).rstrip("0").rstrip(".") if isinstance(v, float) else str(v)


def val(v):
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

    def piece(self, id, kit, x, y, size, yaw=0.0, z=0.0, settings=None, fallback=None, collides=None, tilt=None,
              on_ground=True, seed=None):
        assert id not in self.ids, id
        kit, settings = stand_in(kit, settings)
        fallback = None
        self.ids.add(id)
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
        if fallback:
            s += ', fallback: "%s"' % fallback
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

    def ribbon(self, id, kit, pts, width, settings=None, step=6.0, max_len=380.0):
        """A path piece along a polyline: its corners rounded, a point every `step` m (each drops onto the ground),
        cut into pieces at most `max_len` long."""
        pts = [(float(x), float(y)) for x, y in pts]
        for _ in range(2):  # Chaikin: round the corners, keep the ends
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
            assert pid not in self.ids, pid
            self.ids.add(pid)
            st = ""
            if settings:
                st = ", settings: {%s}" % ", ".join('"%s": %s' % (k, val(v)) for k, v in settings.items())
            self.pieces.append('        (id: "%s", kit: "%s", points: [%s], width_m: %s, on_ground: true%s),' % (
                pid, kit, ", ".join("[%s, %s, 0]" % (f(x), f(y)) for x, y in run), f(float(width)), st))

    def path(self, id, pts, width, tags):
        self.paths.append('        (id: "%s", points: [%s], width_m: %s, tags: [%s]),' % (
            id, ", ".join("[%s, %s, 0]" % (f(float(p[0])), f(float(p[1]))) for p in pts), f(float(width)),
            ", ".join('"%s"' % t for t in tags)))

    def area(self, id, outline, tags):
        self.areas.append('        (id: "%s", outline: [%s], tags: [%s]),' % (
            id, ", ".join("[%s, %s]" % (f(float(p[0])), f(float(p[1]))) for p in outline),
            ", ".join('"%s"' % t for t in tags)))

    def rule(self, text):
        self.rules.append("        " + text.strip() + ",")

    def write(self):
        out = ["// RIMEWELL's dressing: %s" % self.about,
               "// Written by ../gen_dressing.py from the story layout's tables: edit that, not this file.", "(",
               "    schema: 2,", '    map_id: "rimewell",']
        for key, items in (("areas", self.areas), ("paths", self.paths), ("pieces", self.pieces),
                           ("rules", self.rules)):
            if items:
                out += ["    %s: [" % key] + items + ["    ],"]
        out.append(")")
        with open(os.path.join(OUT, self.name + ".ron"), "w", encoding="utf-8", newline="\n") as fh:
            fh.write("\n".join(out) + "\n")


# Batch-4 pieces are drafts until the user approves them from the kit sheet, and a draft is refused in a map. Until a
# piece's id is in APPROVED, the approved piece that stands in for it is written instead (sizes are chosen to fit
# both); then add the id here and run this file again.
APPROVED = {"cargo_sledge", "tent", "lifeboat", "scrap_heap", "call_post", "aircraft_tug", "air_drop_pallet"}
FALLBACK = {"cargo_sledge": "flatrack", "tent": "hut_skid", "lifeboat": "skip", "scrap_heap": "tyre_stack",
            "call_post": "ev_charger", "aircraft_tug": "terminal_tractor",
            "air_drop_pallet": "crates"}


def stand_in(kit, settings):
    if kit in FALLBACK and kit not in APPROVED:
        return FALLBACK[kit], None
    return kit, settings


def offset(pts, d):
    """The polyline moved `d` metres to its left."""
    out = []
    for i, p in enumerate(pts):
        a, b = pts[max(i - 1, 0)], pts[min(i + 1, len(pts) - 1)]
        dx, dy = b[0] - a[0], b[1] - a[1]
        n = math.hypot(dx, dy)
        out.append((p[0] - dy / n * d, p[1] + dx / n * d))
    return out


# ------------------------------------------------------------------------------------------------ the roads
# (the same lines as rimewell.ron `terrain.roads`: the height field and the art's road bed read those)
ROADS = {
    "spine": (8, [(745, 345), (700, 356), (650, 360), (600, 358), (500, 354), (420, 352), (400, 352)]),
    "power_road": (8, [(400, 352), (330, 348), (290, 346), (268, 338)]),
    "ship_road": (8, [(290, 346), (293, 420), (296, 500), (288, 575), (285, 580)]),
    "rim_road": (8, [(288, 575), (340, 572), (430, 578), (520, 580), (600, 572), (690, 562), (745, 555)]),
    "apron_road": (8, [(745, 555), (748, 470), (748, 410), (745, 345)]),
    "gate_spur": (6, [(600, 358), (598, 386), (590, 386)]),
    "lift_spur": (8, [(353, 573), (353, 580)]),
    "cut": (7, [(285, 580), (284, 602), (288, 643)]),
}
TRACKS = {
    "knoll_road": [(566, 356), (568, 296), (580, 240), (584, 205), (582, 174)],
    "met_track": [(290, 346), (296, 290), (325, 235), (318, 160), (305, 100), (300, 52)],
    "camp_track": [(232, 290), (196, 276), (158, 282), (140, 330), (112, 366)],
    "hangar_track": [(745, 345), (800, 332), (832, 300)],
    "plane_track": [(790, 470), (800, 508), (815, 514)],
    "ice_road": [(332, 676), (350, 640), (353, 602)],
    "sounding_route": [(661, 640), (690, 700), (700, 720)],
}
HAND_LINES = [
    [(436, 510), (428, 470), (416, 455)], [(592, 380), (600, 362), (604, 352)], [(318, 500), (300, 500)],
    [(647, 340), (700, 350), (728, 394)], [(325, 235), (296, 290), (272, 320)], [(380, 562), (345, 570), (331, 577)],
]
# the power lines: from the plant along the Power Road and the spine (south of them, clear of the ploughed bed), a
# branch to the Stilts, one up the Knoll Road to the radar, one to the hangar; the east end feeds the tower
POWER_LINES = [
    [(268, 328), (330, 338), (408, 342), (418, 362)],
    [(330, 338), (318, 470), (330, 500)],
    [(408, 342), (500, 344), (570, 346), (640, 350), (700, 346), (735, 334)],
    [(735, 334), (738, 392)],
    [(570, 346), (560, 290), (572, 215), (580, 172)],
    [(735, 334), (805, 316), (834, 296)],
]
# the fuel line: the ship's manifold at the pier to the tank farm (the cliff's riser is the layout's own brush)
FUEL_LINE_ICE = [(300, 682), (270, 664), (270, 622)]
FUEL_LINE = [(270, 598), (278, 520), (276, 420), (262, 372), (222, 366)]


def roads():
    d = Doc("roads", "the roads and tracks as paths, the drifted tracks' flag lines, the hand lines, the power "
            "lines and the fuel line (STORY_LAYOUT 5, 8).")
    for name, (w, pts) in ROADS.items():
        d.path("rw_" + name, pts, w, ["route", "road"])
    for name, pts in TRACKS.items():
        d.path("rw_" + name, pts, 5, ["track"])
    d.note("the roads in use: packed snow, the train's ruts, ploughed windrows, marker poles down both edges")
    for name, (w, pts) in ROADS.items():
        d.ribbon("road_" + name, "road_ribbon", pts, w)
    d.note("the drifted tracks: a flag every 12 m down the upwind side, as the last traverse left them")
    for name, pts in TRACKS.items():
        d.line("flags_" + name, "flag_line", offset(pts, 3.5), (0.3, 1.8), 36.0, {"kind": "flags", "every_m": 12.0},
               gap=2.0)
    d.note("the snowcat train (STORY_LAYOUT 8.1): placed at its first stop, by the Cat Barn; RIMEWELL's "
           "movers drive each piece round the haul loop by its mover id")
    cars = [("snowcat", (5.0, 2.9, 2.8), None), ("cargo_sledge", (6.0, 2.4, 1.8), {"load": "drums", "tarp": False}),
            ("cargo_sledge", (6.0, 2.4, 1.8), {"load": "crates"}), ("cargo_sledge", (6.0, 2.4, 1.8), {"load": "tubes", "tarp": False}),
            ("cargo_sledge", (6.0, 2.4, 1.8), {"load": "bags"})]
    # at its first stop (rimewell.ron `train.siding`): the nose at the loop's first point, the cars back along its
    # last leg
    nose, back = (610.0, 357.0), (650.0, 360.0)
    far = math.dist(nose, back)
    ux, uy = (back[0] - nose[0]) / far, (back[1] - nose[1]) / far
    yaw = math.degrees(math.atan2(-uy, -ux)) % 360.0
    front = 0.0
    for k, (kit, size, st) in enumerate(cars):
        st = dict(st or {}, mover="rw_train_%d" % k)
        mid = front + size[0] / 2
        d.piece("train_%d" % k, kit, nose[0] + ux * mid, nose[1] + uy * mid, size, yaw, settings=st)
        front += size[0] + 1.2
    d.note("the hand lines: a rope from stake to stake, to walk by in a whiteout")
    for i, pts in enumerate(HAND_LINES):
        d.line("hand_%d" % (i + 1), "flag_line", offset(pts, -1.6), (0.3, 1.2), 30.0,
               {"kind": "guide_line", "every_m": 4.0}, gap=1.0)
    d.note("the power lines from the plant")
    for i, pts in enumerate(POWER_LINES):
        d.line("power_%d" % (i + 1), "pole_line", pts, (2.4, 8.0), 120.0, {"every_m": 25.0})
    d.note("the fuel line from the pier's manifold to the tank farm, a valve where it comes over the rim")
    d.line("fuel_ice", "pipe_run", FUEL_LINE_ICE, (0.4, 0.5), 24.0, {"paint": "fuel"})
    d.line("fuel", "pipe_run", FUEL_LINE, (0.4, 0.5), 28.0, {"paint": "fuel"})
    d.piece("fuel_valve_rim", "pipe_run", 270.0, 602.0, (5.0, 0.6, 0.8), 90.0, settings={"paint": "fuel", "valve": True})
    d.write()


# ------------------------------------------------------------------------------------------------ the perimeter
YARD = (415.0, 366.0, 590.0, 478.0)
DRIFT_LINE = [[(305, 288), (395, 282)], [(415, 280), (558, 276)], [(650, 272), (738, 262)]]


def fences():
    d = Doc("fences", "the Glass Yard's fence, its two gates and two towers, and the Drift Line's snow fences "
            "(STORY_LAYOUT 6).")
    x0, y0, x1, y1 = YARD
    d.note("N6, the north tower in the yard's north-east corner: it watches the Assay Gate and the fan")
    d.piece("yard_tower_n", "watchtower", 584, 472, (3, 3, 8.6), 110.0, settings={"blind_sides": "s"})
    d.note("N7, the south tower in the south-west corner: it watches the spine and the Crew Gate's side")
    d.piece("yard_tower_s", "watchtower", 421, 372, (3, 3, 8.6), 162.0, settings={"blind_sides": "s"})
    d.note("the windward sides (south and west) are boarded against the drift, the snow banked on them")
    board = {"bank": 0.7, "gaps": 1}
    d.line("yard_s", "fence_drift_board", [(x0, y0), (x1, y0)], (0.4, 2.5), 45.0, board)
    d.line("yard_w_a", "fence_drift_board", [(x0, y0), (x0, 449.5)], (0.4, 2.5), 45.0, board)
    d.line("yard_w_b", "fence_drift_board", [(x0, 454.5), (x0, y1)], (0.4, 2.5), 45.0, board)
    d.note("the Crew Gate: the shift's turnstile in the west fence, on the path from the Stilts")
    d.piece("crew_gate", "fence_chain_link", x0, 452.0, (5.0, 0.2, 2.5), 90.0, settings={"turnstile": True})
    d.piece("crew_gate_lamp", "street_lamp", 412.0, 456.5, (1.0, 0.25, 4.0), 0.0)
    d.piece("crew_gate_notices", "notice_board", 411.2, 447.8, (1.6, 0.5, 2.0), 90.0)
    d.piece("crew_gate_brushes", "boot_brush_rack", 415.6, 455.6, (0.9, 0.5, 1.0), 90.0)
    d.note("the lee sides (north and east) are mesh; the blowout laid 90 m of the north run flat, toward the rim")
    mesh = (0.2, 2.5)
    d.line("yard_n_w", "fence_chain_link", [(x0, y1), (455, y1)], mesh, 30.0)
    d.line("yard_n_flat", "fence_chain_link", [(455, y1), (545, y1)], mesh, 30.0, {"state": "flat"})
    d.line("yard_n_lean", "fence_chain_link", [(545, y1), (557, y1)], mesh, 30.0, {"state": "leaning"})
    d.line("yard_n_e", "fence_chain_link", [(557, y1), (x1, y1)], mesh, 30.0)
    d.line("yard_e_n", "fence_chain_link", [(x1, y1), (x1, 394)], mesh, 30.0)
    d.line("yard_e_s", "fence_chain_link", [(x1, 378), (x1, y0)], mesh, 30.0)
    d.note("the Assay Gate: the vehicle gate on the spur from the spine; every core left through it, weighed and sealed")
    d.piece("assay_boom", "boom_barrier", x1, 382.6, (8.0, 0.35, 1.1), 90.0)
    d.piece("assay_booth", "gate_booth", 596.0, 397.5, (2.6, 1.9, 3.05), 270.0)
    d.piece("assay_block_n", "jersey_barrier", x1, 391.2, (5.0, 0.62, 0.9), 90.0)
    d.piece("assay_block_out", "jersey_barrier", 603.5, 379.0, (3.0, 0.62, 0.9), 20.0)
    d.note("the scanner arch: the foot lane between the boom and the barrier, its lamps to whoever arrives")
    d.piece("assay_scanner", "scanner_arch", x1, 387.65, (1.8, 0.6, 2.3), 90.0)
    d.piece("assay_lamp", "street_lamp", 592.5, 376.0, (2.0, 0.5, 8.0), 90.0)
    d.piece("assay_lamp_n", "street_lamp", 592.5, 396.0, (2.0, 0.5, 8.0), 270.0)
    d.note("the Drift Line: three runs of snow fence upwind of the station; each has built its bank on its lee side")
    for i, run in enumerate(DRIFT_LINE):
        d.line("drift_line_%d" % (i + 1), "snow_fence", run, (0.3, 2.0), 30.0)
    d.write()


# ------------------------------------------------------------------------------------------------ helpers
SLEDGE = (5.5, 2.2, 1.6)


def P(kit, size=None, at=None, yaw=None, id=None, **settings):
    """A rule's piece."""
    kit, settings = stand_in(kit, settings)
    settings = settings or {}
    s = 'kit: "%s"' % kit
    if id:
        s = 'id: "%s", ' % id + s
    if at is not None:
        s += ", at: [%s, %s]" % (f(float(at[0])), f(float(at[1])))
    if yaw is not None:
        s += ", yaw_deg: %s" % f(float(yaw))
    if size:
        t = "(%s, %s, %s)" % tuple(f(float(v)) for v in size)
        s += ", size: (%s, %s)" % (t, t)
    if settings:
        s += ", settings: {%s}" % ", ".join('"%s": %s' % (k, val(v)) for k, v in settings.items())
    return "(" + s + ")"


def ring(kit, count, radius, arc=(0, 360), size=None, **settings):
    return P(kit, size, **settings)[:-1] + ", count: (%d, %d), radius_m: (%s, %s), arc_deg: (%s, %s))" % (
        count[0], count[1], f(float(radius[0])), f(float(radius[1])), f(float(arc[0])), f(float(arc[1])))


def cluster(d, id, at, yaw, purpose, about, centre, parts=(), rings=(), radius=10.0, seed=1):
    """A place with a story: a centre piece, named parts at offsets in the place's own frame, a loose ring."""
    assert '"' not in about
    r = '(id: "%s", tool: "cluster", at: [%s, %s], yaw_deg: %s, seed: %d, purpose: "%s",\n' % (
        id, f(float(at[0])), f(float(at[1])), f(float(yaw)), seed, purpose)
    r += '         about: "%s",\n         centre: %s' % (about, centre)
    if parts:
        r += ",\n         parts: [%s]" % ",\n                 ".join(parts)
    if rings:
        r += ",\n         ring: [%s]" % ",\n                ".join(rings)
    r += ",\n         radius_m: %s)" % f(float(radius))
    d.rule(r)


def sledge(at=None, yaw=None, id=None, load="crates", tarp=True, tipped=False, size=SLEDGE):
    return P("cargo_sledge", size, at, yaw, id, load=load, tarp=tarp, tipped=tipped)


def fb(_kit):
    return None


# ------------------------------------------------------------------------------------------------ the Glass Yard
def yard(d):
    d.rule_note("pipe racks on sleepers along the south fence, where the trucks from the Assay Gate dropped them")
    d.rule('(id: "yard_pipe_racks", tool: "grid", origin: [446.0, 373.5], yaw_deg: 0.0, cols: 7, rows: 1, '
           'pitch_m: (16.0, 3.0), piece: (kit: "pipes", size: ((9.0, 2.6, 1.4), (9.0, 2.6, 1.4))), missing: 0.25, '
           'jitter_m: 0.4, yaw_jitter_deg: 3.0, purpose: "pipe_racks", '
           'about: "Drill pipe on sleepers, set down in a row along the fence by the trucks that came through the Assay Gate.")')
    d.note("the mud tanks by the drill house's west wall")
    d.piece("yard_mud_tank_1", "tank", 443.5, 408.0, (6.0, 2.4, 2.7), 90.0, settings={"lying": True})
    d.piece("yard_mud_tank_2", "tank", 443.5, 418.0, (6.0, 2.4, 2.7), 90.0, settings={"lying": True})
    d.piece("yard_mud_pump", "compressor", 444.0, 426.5, (3.0, 1.6, 1.45), 90.0)
    d.note("the assay office inside the east gate: every core was weighed and logged here")
    d.piece("assay_office", "site_cabin", 580.0, 399.5, (6.0, 3.3, 2.9), 90.0)
    d.piece("assay_scale", "pallets", 583.5, 391.0, (1.25, 1.05, 1.3), 0.0)
    d.note("a core sledge tipped at the gate, its tubes spilled")
    d.piece("assay_core_sledge", "cargo_sledge", 577.0, 381.5, SLEDGE, 25.0,
            settings={"load": "tubes", "tarp": False, "tipped": True}, fallback=fb("cargo_sledge"))
    d.note("barriers on the brine pits' open sides")
    for i, (x, y, yaw) in enumerate([(529.5, 425.0, 90), (529.5, 435.0, 90), (537.0, 417.5, 0), (547.0, 417.5, 0),
                                     (561.0, 417.5, 0), (571.0, 417.5, 0)]):
        d.piece("pit_barrier_%d" % (i + 1), "jersey_barrier", x, y, (3.0, 0.62, 0.9), yaw)
    d.note("the Crew Gate's side: a bench to pull boots off at, the rescue cabinet")
    d.piece("crew_gate_bench", "bench", 418.5, 448.0, (1.8, 0.65, 0.85), 90.0)
    d.piece("crew_gate_cabinet", "hose_cabinet", 418.0, 457.5, (1.0, 0.45, 1.75), 0.0)


# ------------------------------------------------------------------------------------------------ the kept places
def station(d):
    d.note("the Power Plant: the fuel line's manifold at the bund's gap, a hose sledge, a bowser at the hall's door")
    d.piece("pp_manifold", "pipe_run", 217.0, 366.0, (6.0, 0.6, 0.8), 0.0, settings={"paint": "fuel", "valve": True})
    d.piece("pp_hose_sledge", "cargo_sledge", 212.0, 373.0, SLEDGE, 15.0,
            settings={"load": "tubes", "tarp": False}, fallback=fb("cargo_sledge"))
    d.piece("pp_bowser", "fuel_bowser", 276.0, 325.0, (4.2, 1.9, 2.6), 100.0)
    d.note("the Cat Barn: a fuel point on its east side, two sledges waiting for the train north of the spine")
    d.piece("barn_fuel_tank", "tank", 651.0, 338.0, (4.0, 1.8, 1.9), 90.0, settings={"lying": True})
    d.piece("barn_fuel_cabinet", "hose_cabinet", 650.5, 333.5, (1.0, 0.45, 1.75), 0.0)
    d.piece("barn_wait_sledge_1", "cargo_sledge", 566.0, 364.0, SLEDGE, 2.0, settings={"load": "drums"},
            fallback=fb("cargo_sledge"))
    d.piece("barn_wait_sledge_2", "cargo_sledge", 559.0, 363.6, SLEDGE, 4.0, settings={"load": "crates"},
            fallback=fb("cargo_sledge"))
    d.note("the Met Garden: the instrument plot's low fence (open to the hut), the balloon gas by the shed")
    d.line("met_plot_fence", "snow_fence", [(312.0, 204.0), (302.0, 204.0), (302.0, 215.0), (312.0, 215.0)],
           (0.3, 1.2), 30.0)
    d.piece("met_gas_cage", "gas_cage", 334.6, 208.0, (2.0, 1.2, 1.9), 90.0)
    d.note("the Stilts: drift tails in the lee of the two north-west modules (hand-placed: a building is not a kit piece)")
    d.piece("stilts_lee_drift_1", "snow_drift", 328.2, 565.6, (9.0, 5.0, 1.4), WIND_TO)
    d.piece("stilts_lee_drift_2", "snow_drift", 358.2, 565.6, (9.0, 5.0, 1.2), WIND_TO)
    d.note("the hangar's lee drift, where the squatters dug in")
    d.piece("hangar_lee_drift", "snow_drift", 846.0, 316.0, (22.0, 9.0, 2.4), WIND_TO)


# ------------------------------------------------------------------------------------------------ the Cargo Lines
CARGO_SOUTH = [(642, 402), (659, 396), (676, 402), (693, 396)]


def cargo(d):
    d.rule_note("the Cargo Lines: four berms along the wind; what did not fit indoors stands on them in rows, with "
                "gaps where the season's last loads were taken")
    rows = [
        ("containers", '(kit: "container", settings: {"colour": 2})', 9.2, 0.3, "(1, 1)"),
        ("crates", '(kit: "crates", size: ((2.2, 1.5, 1.65), (3.0, 2.0, 2.2)))', 5.2, 0.35, "(1, 2)"),
        ("pipe", '(kit: "pipes", size: ((9.0, 2.6, 1.4), (9.0, 2.6, 1.4)))', 11.0, 0.3, "(1, 1)"),
        ("drums", '(kit: "drums", size: ((1.2, 1.2, 1.05), (1.2, 1.2, 1.05)))', 3.4, 0.4, "(1, 1)"),
    ]
    ux, uy = math.cos(math.radians(WIND_TO)), math.sin(math.radians(WIND_TO))
    for i, ((x, y), (name, piece, pitch, missing, stack)) in enumerate(zip(CARGO_SOUTH, rows)):
        cols = int(70.0 / pitch)
        d.rule('(id: "cargo_line_%d", tool: "grid", origin: [%s, %s], yaw_deg: %s, cols: %d, rows: 1, '
               'pitch_m: (%s, 3.0), piece: %s, missing: %s, jitter_m: 0.3, yaw_jitter_deg: 4.0, stack: %s, seed: %d, '
               'purpose: "cargo_line", about: "Berm %d of the Cargo Lines: %s set out along the wind so the drift '
               'does not bury them; the gaps are loads the last traverse took.")'
               % (i + 1, f(x + ux * 4.0), f(y + uy * 4.0), f(WIND_TO), cols, f(pitch), piece, f(missing), stack,
                  i + 3, i + 1, name))
    d.note("two loaded sledges that never left: in the lanes between the berms, hitched for the train")
    d.piece("cargo_sledge_1", "cargo_sledge", 640.5, 432.0, SLEDGE, WIND_TO, settings={"load": "crates"},
            fallback=fb("cargo_sledge"))
    d.piece("cargo_sledge_2", "cargo_sledge", 669.0, 446.0, SLEDGE, WIND_TO + 180, settings={"load": "drums"},
            fallback=fb("cargo_sledge"))
    d.piece("cargo_lamp", "light_tower", 700.0, 404.0, (3.6, 2.4, 8.6), 200.0)


# ------------------------------------------------------------------------------------------------ the Retro Yard
RETRO = (598.0, 578.0, 646.0, 594.0)


def retro_yard(d):
    x0, y0, x1, y1 = RETRO
    d.note("the Retro Yard: waste waiting for the ship, penned on the lee rim north of the Rim Road; its east end "
           "went down with the cornice")
    mesh = (0.2, 2.2)
    d.line("retro_s_w", "fence_chain_link", [(x0, y0), (618, y0)], mesh, 20.0)
    d.line("retro_s_e", "fence_chain_link", [(624, y0), (638, y0)], mesh, 20.0)
    d.line("retro_s_lean", "fence_chain_link", [(638, y0), (x1, y0)], mesh, 20.0, {"state": "leaning"})
    d.line("retro_w", "fence_chain_link", [(x0, y0), (x0, y1)], mesh, 20.0)
    d.line("retro_n", "fence_chain_link", [(x0, y1), (632, y1)], mesh, 20.0)
    d.line("retro_n_flat", "fence_chain_link", [(632, y1), (x1, y1)], mesh, 20.0, {"state": "flat"})
    d.piece("retro_skip_1", "skip", 604.0, 589.5, (4.0, 2.0, 1.75), 0.0)
    d.piece("retro_skip_2", "skip", 610.5, 589.5, (4.0, 2.0, 1.75), 3.0)
    d.piece("retro_drum_cage_1", "lashing_cage", 601.0, 582.0, (2.4, 1.2, 1.9), 90.0)
    d.piece("retro_drum_cage_2", "lashing_cage", 601.0, 585.5, (2.4, 1.2, 1.9), 90.0)
    d.piece("retro_scrap", "scrap_heap", 630.0, 588.0, (2.4, 2.4, 1.6), 20.0, fallback=fb("scrap_heap"))
    d.piece("retro_flatrack_1", "flatrack", 616.5, 589.0, (6.06, 2.44, 2.9), 0.0)
    d.piece("retro_flatrack_2", "flatrack", 637.0, 584.0, (6.06, 2.44, 2.9), 100.0)
    d.piece("retro_baler_hut", "site_cabin", 611.0, 581.5, (5.0, 2.75, 2.42), 0.0)
    d.piece("retro_tyres", "tyre_stack", 626.5, 582.0, (1.3, 1.3, 1.05), 0.0)
    d.note("debris down the slump, where the yard's edge went")
    d.piece("slump_drum_1", "drums", 655.0, 603.0, (1.2, 1.2, 1.05), 30.0, tilt=(12.0, 0))
    d.piece("slump_tyres", "tyre_stack", 662.0, 610.0, (1.3, 1.3, 1.05), 0.0)
    d.piece("slump_skip", "skip", 667.0, 618.0, (4.0, 2.0, 1.75), 70.0, tilt=(0, 10.0))
    d.note("the Slump Hoist's call posts, at the landing and at the foot")
    d.piece("hoist_call_top", "call_post", 677.5, 596.0, (0.3, 0.3, 2.2), 0.0, settings={"sound": "bell"},
            fallback=fb("call_post"))
    d.piece("hoist_call_foot", "call_post", 679.2, 604.6, (0.3, 0.3, 2.2), 0.0, settings={"sound": "bell"},
            fallback=fb("call_post"))


# ------------------------------------------------------------------------------------------------ the shore
def shore_places(d):
    d.note("the Shore Gate at the Cut's top: a boom over the vehicle lane, a booth, a light mast")
    d.piece("shore_boom", "boom_barrier", 286.6, 579.0, (6.0, 0.35, 1.1), 0.0)
    d.piece("shore_booth", "gate_booth", 277.0, 567.5, (2.6, 1.9, 3.05), 0.0)
    d.piece("shore_light", "light_tower", 297.8, 565.6, (3.6, 2.4, 8.6), 250.0)
    d.note("in the Cut: a snowcat stopped mid-pull, its sledge slid back against the wall")
    d.piece("cut_snowcat", "snowcat", 286.6, 597.0, (5.0, 2.9, 2.8), 267.0, tilt=(0, -9.0))
    d.piece("cut_sledge", "cargo_sledge", 288.6, 613.0, SLEDGE, 250.0, tilt=(0, -9.0), settings={"load": "drums"},
            fallback=fb("cargo_sledge"))
    d.note("the Ice Pier: the fuel hose on its reel, a pallet stack by the gangway")
    d.piece("pier_hose_reel", "cable_reel", 301.0, 683.5, (1.0, 1.7, 1.7), 0.0)
    d.piece("pier_pallets", "pallets", 290.5, 683.0, (1.25, 1.05, 1.3), 0.0)
    d.piece("pier_lamp", "street_lamp", 276.0, 668.0, (2.0, 0.5, 8.0), 45.0)
    d.rule_note("sledges queued for loading along the pier")
    d.rule('(id: "pier_sledge_queue", tool: "grid", origin: [308.0, 670.0], yaw_deg: 4.0, cols: 4, rows: 1, '
           'pitch_m: (6.8, 3.0), piece: %s, missing: 0.25, jitter_m: 0.2, yaw_jitter_deg: 3.0, seed: 5, purpose: "pier_queue", '
           'about: "Sledges queued nose to tail on the pier for the ship\'s crane; one is gone, taken up on the last lift.")' % sledge())
    d.note("the Pier Lift: the headframe over the bay, the winch house, a call post at each end, the apron's light")
    # the headframe straddles the bay on the rim, its -t side (the sheaves and cables) to the sea: 16 m over the
    # shelf, 28 m over the sea ice, the landmark of the north shore (DIRECTION_LOG: the user's pick)
    d.piece("pier_headframe", "headframe", 353.0, 597.5, (18.0, 5.0, 16.0), 180.0, z=12.0, on_ground=False,
            settings={"height_m": 16.0, "drop_m": 12.0})
    d.piece("pier_winch_house", "site_cabin", 366.5, 592.0, (5.0, 2.75, 2.42), 90.0)
    d.piece("pier_call_top", "call_post", 346.0, 583.5, (0.3, 0.3, 2.2), 0.0, fallback=fb("call_post"))
    d.piece("pier_call_foot", "call_post", 346.5, 609.0, (0.3, 0.3, 2.2), 0.0, fallback=fb("call_post"))
    d.piece("pier_apron_light", "light_tower", 341.5, 576.5, (3.6, 2.4, 8.6), 300.0)
    d.piece("pier_apron_sledge", "cargo_sledge", 362.0, 577.0, SLEDGE, 180.0, settings={"load": "tubes"},
            fallback=fb("cargo_sledge"))


# ------------------------------------------------------------------------------------------------ the air side
def air(d):
    d.note("the Air Gate: the arrivals hut, a boom on the hangar track, the last flight's bags on their sledges")
    d.piece("air_hut", "site_cabin", 729.0, 337.5, (6.0, 3.3, 2.9), 166.0)
    d.piece("air_bench", "bench", 729.5, 342.0, (1.8, 0.65, 0.85), 166.0)
    d.piece("air_boom", "boom_barrier", 753.0, 339.5, (6.0, 0.35, 1.1), 80.0)
    d.piece("air_windsock", "windsock", 754.0, 352.5, (0.3, 0.3, 6.0), 0.0, settings={"limp": 0.1, "lit": True})
    d.piece("air_lamp", "street_lamp", 741.0, 338.5, (2.0, 0.5, 8.0), 90.0)
    for i, (x, y) in enumerate([(722.5, 359.5), (729.0, 358.0), (735.5, 356.4)]):
        d.piece("air_bag_sledge_%d" % (i + 1), "cargo_sledge", x, y, SLEDGE, -13.5,
                settings={"load": "bags", "tarp": False}, fallback=fb("cargo_sledge"))
    d.line("air_walkway", "flag_line", [(748, 349), (760, 349)], (0.3, 1.8), 20.0, {"kind": "flags", "every_m": 3.0})
    d.note("the skiway: cargo spilled along the plane's gouge cuts the long lane in two")
    for i, (x, y, yaw) in enumerate([(769.0, 438.0, 20), (777.5, 447.0, 65), (786.0, 456.0, 40), (793.5, 466.0, 80)]):
        d.piece("gouge_pallet_%d" % (i + 1), "crates", x, y, (2.2, 1.5, 1.65), yaw)


# ------------------------------------------------------------------------------------------------ Strain Camp
def camp(d):
    cluster(d, "strain_camp", (112, 374), 20, "field_camp",
            "The glaciologists' field camp at the crevasse field's edge: two skid huts back to the wind, three tents "
            "in their lee, the hot-water drill still on its sledge, a flagged cache.",
            P("hut_skid", (6.0, 2.6, 2.9)),
            parts=[P("hut_skid", (5.0, 2.4, 2.7), (8.5, -1.0), 8, "hut_2"),
                   P("tent", (4.0, 3.0, 2.75), (-2.0, 7.5), 100, "tent_1", kind="pyramid", paint="orange"),
                   P("tent", (4.0, 3.0, 2.75), (4.5, 8.5), 80, "tent_2", kind="pyramid", paint="yellow"),
                   P("tent", (4.0, 3.0, 2.75), (10.5, 7.0), 95, "tent_3", kind="ridge", paint="orange"),
                   sledge((-9.0, 2.0), 75, "drill_sledge", load="tubes", tarp=False),
                   P("survey_tripod", (2.4, 2.4, 3.0), (-9.0, 6.5), 0, "drill", kind="drill"),
                   P("crates", (2.2, 1.5, 1.65), (-6.0, -6.5), 10, "cache"),
                   P("flag_line", (4.0, 0.3, 2.2), (-6.0, -8.3), 10, "cache_flags", kind="flags", every_m=2.0),
                   P("bench", (1.8, 0.65, 0.85), (3.5, -3.2), 0, "rope_rack")],
            rings=[ring("drums", (2, 3), (11, 14), (150, 250), (1.2, 1.2, 1.05))], radius=16)


# ------------------------------------------------------------------------------------------------ the small places
def small(d):
    hut = (5.0, 2.4, 2.7)
    cluster(d, "p01_stranded_snowcat", (580, 240), 55, "stranded_vehicle",
            "A snowcat that threw a track hauling fuel to the radar's generator, slewed across the Knoll Road; "
            "someone has since cut its sledge's tarp and taken half the drums.",
            P("snowcat", (5.0, 2.9, 2.8), track_thrown=True),
            parts=[sledge((-8.5, -1.5), 18, "sledge", load="drums", tarp=False),
                   P("twistlock_bin", (1.2, 1.0, 0.95), (2.0, 3.4), 30, "tool_box")],
            rings=[ring("drums", (1, 2), (5, 8), (140, 220), (0.6, 0.6, 0.53))], radius=12)
    cluster(d, "p02_fuel_cache_f3", (314, 150), 15, "fuel_cache",
            "Fuel cache F-3, the met track's refuelling stop on the way to the saddle beacon: six drums on pallets, "
            "a hand pump, a tall flag.",
            P("drums", (1.2, 1.2, 1.05)),
            parts=[P("drums", (1.2, 1.2, 1.05), (1.5, 0.1), 5, "pallet_2"),
                   P("hose_cabinet", (1.0, 0.45, 1.75), (-1.6, 0.4), 90, "pump"),
                   P("flag_line", (2.0, 0.3, 2.2), (0.6, -1.6), 0, "flag", kind="flags", every_m=2.0)], radius=5)
    cluster(d, "p03_crashed_drone", (470, 190), 200, "wreck",
            "A LOOKOUT survey drone that came down in a storm at the end of its own furrow; the recovery sledge "
            "with its lifting frame was sent for it and stopped 15 m short.",
            P("machine_wreck", (2.4, 2.4, 1.2), kind="lookout", furrow_m=10.0),
            parts=[sledge((-15.0, 0.5), 8, "recovery_sledge", load="none", tarp=False),
                   P("survey_tripod", (2.4, 2.4, 3.0), (-15.5, 3.6), 0, "lifting_frame", kind="winch")], radius=18)
    cluster(d, "p04_snow_pit_7", (690, 200), 20, "science_site",
            "Snow pit 7: a sample pit the glaciologists dug and never filled in, a windbreak on its upwind side, "
            "the sample boxes still stacked beside it.",
            P("snow_pit", (3.0, 2.4, 1.5), depth=1.5),
            parts=[P("snow_fence", (4.0, 0.3, 1.6), (0.5, -3.4), 0, "windbreak"),
                   P("crates", (1.1, 0.75, 0.83), (-3.0, 0.6), 10, "sample_boxes")], radius=6)
    cluster(d, "p05_threshold_hut", (750, 128), 100, "hut",
            "The skiway marker crew's hut at the strip's south threshold, with its generator, flag bundles and a "
            "spare light bar.",
            P("hut_skid", (6.0, 2.6, 2.9)),
            parts=[P("genset", (1.6, 0.65, 0.95), (4.6, 0.3), 90, "generator"),
                   P("pallets", (1.25, 1.05, 1.3), (-4.4, 1.0), 0, "flag_bundles"),
                   P("cones", (2.2, 0.8, 0.75), (0.5, 3.0), 0, "light_bar")], radius=8)
    cluster(d, "p06_skiway_fuel_pit", (811, 367), 85, "fuel_point",
            "The skiway's fuel pit, where planes were refuelled across the strip from the Air Gate: a bladder, its "
            "pump sledge, a fire point.",
            P("fuel_bladder", (7.0, 3.5, 1.2), fill=0.5),
            parts=[sledge((0.5, 5.2), 5, "pump_sledge", load="tubes", tarp=False),
                   P("hose_cabinet", (1.0, 0.45, 1.75), (-5.2, -1.0), 0, "fire_point")],
            rings=[ring("drums", (1, 2), (6, 8), (200, 320), (0.6, 0.6, 0.53))], radius=10)
    cluster(d, "p07_recovery_tug", (895, 420), 124, "stranded_vehicle",
            "The hangar's tug set out to right the slewed plane and bogged to its axles halfway, its sledge of "
            "jacks and lifting bags behind it.",
            P("aircraft_tug", (4.2, 2.0, 1.8), bogged=True),
            parts=[sledge((-7.0, 0.4), 4, "jack_sledge", load="bags", tarp=False)],
            rings=[ring("crates", (1, 2), (4, 6), (200, 300), (1.1, 0.75, 0.83))], radius=10)
    cluster(d, "p08_refuge_hut", (905, 165), 200, "hut",
            "The emergency shelter at the far end of the skiway's marker line, for anyone caught out: a hut, a "
            "flag, a drum of stove fuel.",
            P("hut_skid", hut),
            parts=[P("flag_line", (2.0, 0.3, 2.2), (3.6, 0.0), 90, "flag", kind="flags", every_m=2.0),
                   P("drums", (0.6, 0.6, 0.53), (-3.2, 1.2), 0, "stove_fuel")], radius=6)
    cluster(d, "p09_seismic_hut", (75, 235), 265, "hut",
            "The recording hut at the end of a geophone line that listened to the ice: a cable drum on its sledge, "
            "a line of stakes running off toward the ridge.",
            P("hut_skid", (4.0, 2.2, 2.7)),
            parts=[sledge((0.0, 4.6), 0, "cable_sledge", load="none", tarp=False),
                   P("cable_reel", (1.0, 1.7, 1.7), (-4.2, 4.2), 0, "cable_drum"),
                   P("flag_line", (40.0, 0.3, 0.8), (26.0, 0.0), 0, "geophone_line", kind="capped", every_m=8.0)],
            radius=47)
    cluster(d, "p10_rescue_cache", (244, 402), 40, "rescue_cache",
            "The crevasse rescue cache where the black-flag line meets the path from the Power Plant: a rescue "
            "sledge, a tripod, the rope rack.",
            sledge(load="bags"),
            parts=[P("survey_tripod", (2.0, 2.0, 2.6), (1.0, 3.6), 0, "tripod", kind="winch"),
                   P("bench", (1.8, 0.65, 0.85), (-4.4, 1.6), 90, "rope_rack"),
                   P("flag_line", (4.0, 0.3, 1.2), (0.0, -2.6), 0, "black_flags", kind="capped", every_m=2.0)], radius=8)
    cluster(d, "p11_scout_team", (150, 470), 10, "earlier_visitors",
            "The scout team: three frames that dropped before you and did not read the flags. One sits at the lip "
            "by the snow bridge, two lie where they fell.",
            P("frame_wreck", (2.0, 0.9, 0.45), pose="lying", drift=0.3),
            parts=[P("frame_wreck", (2.0, 0.9, 0.45), (3.2, 1.6), 70, "frame_2", pose="lying", drift=0.7),
                   P("frame_wreck", (2.0, 0.9, 0.45), (1.2, 4.0), 150, "frame_3", pose="lying", drift=0.8, pack=False)],
            radius=10)
    cluster(d, "p12_valve_hut", (282.5, 506), 90, "utility",
            "The fuel line's isolating valve, halfway up from the ship: a hut over the valve, a drum, a spill tray.",
            P("hut_skid", (3.5, 2.2, 2.7)),
            parts=[P("pipe_run", (4.0, 0.6, 0.8), (0.0, 3.4), 0, "valve", paint="fuel", valve=True),
                   P("drums", (0.6, 0.6, 0.53), (2.6, 1.8), 0, "drum"),
                   P("pallets", (1.25, 1.05, 0.65), (-2.8, 1.9), 0, "spill_tray")], radius=5)
    cluster(d, "p13_winch_head", (566, 590), 90, "winch",
            "The tripod and winch that lowered samples and people to the sea cave under the rim.",
            P("survey_tripod", (3.0, 3.0, 3.8), kind="winch"),
            parts=[P("compressor", (3.0, 1.6, 1.45), (-4.6, 1.0), 0, "winch"),
                   P("lashing_cage", (1.2, 0.6, 0.95), (-1.0, -2.6), 0, "basket"),
                   P("hose_cabinet", (1.0, 0.45, 1.75), (-5.0, -1.6), 90, "rope_locker")], radius=7)
    cluster(d, "p14_sounding_hut", (700, 722), 30, "science_site",
            "A hut over a hole in the sea ice, sounding the ocean beside the lead; a flag route leads to it from "
            "the East Slump.",
            P("hut_skid", hut),
            parts=[P("survey_tripod", (2.0, 2.0, 2.6), (4.4, 0.4), 0, "winch", kind="winch"),
                   sledge((-0.5, -4.4), 6, "sledge", load="crates"),
                   P("survey_tripod", (1.6, 1.6, 2.0), (-4.6, 1.0), 0, "auger", kind="drill")], radius=8)
    cluster(d, "p15_lifeboat_camp", (300, 744), 350, "camp",
            "Someone lowered a lifeboat onto the ice on the ship's blind side and waited: the boat under its "
            "tarp, a drum stove gone cold, spent flare tubes.",
            P("lifeboat", (7.0, 2.6, 1.8), tarp=True),
            parts=[P("drums", (0.6, 0.6, 0.53), (1.0, -3.0), 0, "stove"),
                   P("cones", (1.1, 0.4, 0.38), (-2.6, -2.6), 40, "flare_tubes")], radius=7)
    cluster(d, "p16_lead_b_sledges", (152, 654), 205, "stranded_sledges",
            "The ship's crew were sledging the western ice anchor's gear back when Lead B opened under the front "
            "sledge; it refroze where it stopped, nose down.",
            sledge(load="crates", tipped=True),
            parts=[sledge((-7.5, 0.6), -6, "rear_sledge", load="bags"),
                   P("flag_line", (2.0, 0.3, 2.2), (-3.6, 2.6), 0, "marker", kind="flags", every_m=2.0)], radius=10)
    cluster(d, "p17_relay_buoy", (862, 705), 0, "buoy",
            "A beam-relay buoy for the ship's approach, frozen in where it floated, with its battery sledge.",
            P("survey_tripod", (3.0, 3.0, 3.8), kind="level"),
            parts=[sledge((4.4, 1.0), 80, "battery_sledge", load="crates", size=(3.1, 1.7, 1.5))], radius=6)
    cluster(d, "p19_skiway_groomer", (806, 586), 95, "parked_machine",
            "The skiway's groomer, parked off the strip's north end when the season stopped: the tractor, its "
            "drag, flag bundles, a fuel drum.",
            P("snowcat", (5.0, 2.9, 2.8)),
            parts=[P("flatrack", (4.0, 2.4, 1.45), (-5.6, 0.0), 0, "drag"),
                   P("pallets", (1.25, 1.05, 1.3), (1.0, 3.4), 0, "flag_bundles"),
                   P("drums", (0.6, 0.6, 0.53), (-2.0, -2.8), 0, "fuel_drum")], radius=9)
    cluster(d, "p20_stray_drop", (545, 768), 30, "air_drop",
            "A winter air drop that missed the skiway by 400 m and was never fetched: three pallets on crushed "
            "pads, their parachutes frozen stiff across the ice, one burst open.",
            P("air_drop_pallet", (1.8, 1.8, 1.4), burst=True),
            parts=[P("air_drop_pallet", (1.8, 1.8, 1.4), (6.5, 1.5), 25, "pallet_2"),
                   P("air_drop_pallet", (1.8, 1.8, 1.4), (-5.0, 4.5), -20, "pallet_3")],
            rings=[ring("crates", (2, 3), (2.5, 4.5), (150, 300), (1.1, 0.75, 0.83))], radius=12)
    cluster(d, "p21_lee_camp", (852, 324), 20, "camp",
            "Unlinked frames dug into the hangar's lee drift, out of the wind and out of the turret's arc: a tarp "
            "over a dug-out, a dead drum stove, scavenged panels as a windbreak.",
            P("tent", (4.0, 3.0, 2.75), kind="ridge", paint="olive"),
            parts=[P("fence_drift_board", (4.0, 0.4, 1.4), (0.0, -3.0), 0, "windbreak", bank=0.9, gaps=3),
                   P("drums", (0.6, 0.6, 0.53), (3.2, 0.6), 0, "stove"),
                   P("crates", (1.1, 0.75, 0.83), (-3.0, 1.0), 15, "stash")], radius=7)


# ------------------------------------------------------------------------------------------------ the lifts
def lifts(shore, retro):
    """The two lifts' cars (their collision and motion are the map's movers: rimewell.ron `lifts`)."""
    shore.note("the Pier Lift's car at the bottom of its bay (a mover: rimewell.ron `lifts`), sunk a deck's depth so "
               "it is flush with the ice and with the apron")
    shore.piece("pier_lift_car", "lift_platform", 353, 593, (14, 8, 1.4), 90.0, z=-0.25, on_ground=False,
                settings={"kind": "freight", "mover": "rw_pier_lift"})
    retro.note("the Slump Hoist: the mast on the ice against the cliff, its cage (a mover) with its door to the west")
    retro.piece("slump_hoist_mast", "hoist_mast", 682.2, 603.1, (1.5, 1.5, 13.3), 0.0,
                settings={"cage": False, "landing_side": "w"})
    retro.piece("slump_hoist_cage", "lift_platform", 682.2, 601.2, (2.4, 2.0, 2.38), 0.0, z=-0.25, on_ground=False,
                settings={"kind": "cage", "mover": "rw_slump_hoist"})


# ------------------------------------------------------------------------------------------------ natural detail
FAN = [(470, 452), (500, 452), (530, 478), (512, 560), (500, 598), (432, 594), (428, 540), (452, 480)]


def nature(d):
    """Scatter only, and drifts in the lee of what stands in the wind. No free-standing drift anywhere."""
    d.area("rw_ridge_foot", [(20, 96), (940, 96), (940, 130), (20, 130)], ["open"])
    d.area("rw_cliff_foot", [(20, 612), (940, 612), (940, 642), (20, 642)], ["open"])
    d.area("rw_sea_ice", [(20, 650), (940, 650), (940, 790), (20, 790)], ["open"])
    d.area("rw_fan", FAN, ["open"])
    ways = '["track", "road"]'
    d.rule('(id: "rw_ridge_stones", tool: "scatter", area: "rw_ridge_foot", seed: 11, '
           'pieces: [(kit: "rock", size: ((0.9, 0.7, 0.45), (3.4, 2.6, 1.7)))], spacing_m: 12.0, fill: 0.4, '
           'yaw: Random, align: Slope(max_deg: 14.0), avoid: [Routes(4.0), Tags(%s, 4.0), Pieces(3.0), Spawns(6.0), Loot(2.0)])' % ways)
    d.rule('(id: "rw_cliff_rubble", tool: "scatter", area: "rw_cliff_foot", seed: 12, '
           'pieces: [(kit: "ice_block", size: ((1.2, 1.0, 0.6), (4.5, 3.4, 2.4)))], spacing_m: 13.0, fill: 0.45, '
           'yaw: Random, align: Slope(max_deg: 8.0), avoid: [Routes(6.0), Tags(%s, 6.0), Pieces(4.0), Spawns(8.0), Extracts(6.0), Loot(3.0)])' % ways)
    d.rule('(id: "rw_sea_rubble", tool: "scatter", area: "rw_sea_ice", seed: 13, '
           'pieces: [(kit: "ice_block", size: ((1.5, 1.2, 0.8), (6.0, 4.5, 3.0)))], spacing_m: 28.0, fill: 0.4, '
           'yaw: Wind(spread_deg: 40.0), align: Slope(max_deg: 6.0), avoid: [Routes(6.0), Tags(%s, 6.0), Pieces(6.0), Spawns(10.0), Extracts(8.0), Loot(3.0)])' % ways)
    d.rule('(id: "rw_fan_hummocks", tool: "scatter", area: "rw_fan", seed: 14, '
           'pieces: [(kit: "brine_hummock", size: ((1.5, 1.2, 0.5), (5.5, 4.5, 1.8)), settings: {"stain": 0.7})], '
           'spacing_m: 13.0, fill: 0.6, yaw: Wind(spread_deg: 25.0), align: Slope(max_deg: 8.0), '
           'avoid: [Routes(3.0), Pieces(2.5), Loot(2.0)])')
    d.rule_note("drifts in the lee of what stands in the wind: the huts and cabins, the parked machines, the containers")
    for i, (kits, per_m, cap) in enumerate([(["hut_skid", "site_cabin"], 3.0, 12.0), (["snowcat", "container"], 2.5, 9.0),
                                            (["tank", "skip", "fuel_bladder"], 2.0, 6.0)]):
        d.rule('(id: "rw_lee_%d", tool: "lee_of", lee_of: [%s], piece: (kit: "snow_drift"), length_per_m: %s, max_length_m: %s, seed: %d, avoid: [Loot(1.5), Routes(1.0)])'
               % (i + 1, ", ".join('"%s"' % k for k in kits), f(per_m), f(cap), 20 + i))


if __name__ == "__main__":
    os.makedirs(OUT, exist_ok=True)
    roads()
    fences()
    shore = Doc("shore", "the Shore Gate, the Cut, the Ice Pier and the Pier Lift (STORY_LAYOUT 6, 6.1).")
    retro = Doc("retro", "the Retro Yard and the Slump Hoist (STORY_LAYOUT 6, 6.1).")
    lifts(shore, retro)
    shore_places(shore)
    retro_yard(retro)
    docs = [shore, retro]
    for name, about, fn in [
        ("yard", "inside the Glass Yard's fence (STORY_LAYOUT 6).", yard),
        ("station", "what the story layout adds at the kept buildings (STORY_LAYOUT 6).", station),
        ("cargo", "the Cargo Lines (STORY_LAYOUT 6: four berms along the wind).", cargo),
        ("air", "the Air Gate and the skiway (STORY_LAYOUT 6).", air),
        ("camp", "Strain Camp (STORY_LAYOUT 6).", camp),
        ("small", "the small places, each a one-look story (STORY_LAYOUT 7).", small),
        # (named to load last: its rules keep off every piece and rule before them)
        ("zz_nature", "natural detail: stones, ice rubble, brine hummocks, lee drifts (STORY_LAYOUT 9).", nature),
    ]:
        doc = Doc(name, about)
        fn(doc)
        docs.append(doc)
    for doc in docs:
        doc.write()
