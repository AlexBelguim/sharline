"""Writes the fjord range's stations for the range modes into game/assets/data/range_stations.ron (its "fjord_range"
entry, replaced in place), in the range modes' schema (design/systems/RANGE_MODES.md). Design frame as
fjord_layout.py: metres, x east, y north, z up; yaws in degrees, 0 = east, 90 = north.

Run:  python make_fjord_stations.py
vetf_sim's fjord_range tests check every stand, pad and dummy against the map's collision.
"""
import os
import re

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.normpath(os.path.join(HERE, "..", "..", "..", "..", "game", "assets", "data", "range_stations.ron"))

BAYS = [-14.0 + 3.5 * (i + 0.5) for i in range(8)]
NEST_Z = 4.3                      # the deck roof's top (fjord_range.rs NEST_FLOOR)
NEST = [(-14.75, 1.2), (-11.25, 1.2), (-7.75, 1.2), (-4.25, 1.2)]
# The nest's pads: the field from 60 to 300 m and the tunnel's 310-500 m (bots under the tunnel's roof stand on these
# pads; a plain field's spots are traced from 30 m up, inside the rock there).
NEST_PADS = [(x, float(y), 0.0) for y in range(60, 301, 12) for x in (-12.0, -6.0, 0.0, 6.0, 12.0)] + \
            [(x, float(y), 0.0) for y in range(310, 501, 10) for x in (-5.0, 0.0, 5.0)]
ARENA_STAND = (53.0, -1.0, 1.5)
# fjord_range.rs ARENA_PADS: close 8-16 m, mid 16-32 m, far 32-56 m, and three high ones (platform 2.5 m, tower 5 m)
ARENA_PADS = [(46.0, 6.0, 0.0), (51.0, 9.0, 0.0), (58.0, 7.0, 0.0), (61.0, 10.0, 0.0), (43.0, 12.0, 0.0),
              (55.0, 13.0, 0.0), (36.0, 18.0, 0.0), (44.0, 22.0, 0.0), (50.0, 26.0, 0.0), (58.0, 21.0, 0.0),
              (66.0, 17.0, 0.0), (62.0, 28.0, 0.0), (71.0, 24.0, 0.0), (34.0, 40.0, 0.0), (42.0, 36.0, 0.0),
              (50.0, 46.0, 0.0), (58.0, 38.0, 0.0), (66.0, 44.0, 0.0), (73.0, 36.0, 0.0), (46.0, 53.0, 0.0),
              (60.0, 54.0, 0.0), (65.5, 30.0, 2.5), (68.5, 30.0, 2.5), (37.0, 46.0, 5.0)]
ORB = ["gridshot", "flick", "tracking", "reaction"]
ROOMS = [  # id, name, room x0, wall (y, z, width, height), default drill
    ("gridshot", "GRIDSHOT", -72.0, (0.3, 1.6, 5.0, 2.6), "gridshot"),
    ("flick", "FLICK", -60.0, (4.6, 2.0, 5.0, 2.4), "flick"),
    ("tracking", "TRACKING", -48.0, (4.0, 1.6, 4.8, 2.4), "tracking"),
    ("reaction", "REACTION", -36.0, (-2.3, 1.6, 4.0, 2.4), "reaction"),
]
YARD_DUMMIES = [(-55.0, -52.0), (-56.0, -49.5), (-60.5, -52.0), (-56.0, -56.5), (-51.5, -52.0),
                (-53.0, -38.5), (-55.5, -34.5), (-62.0, -39.0), (-63.5, -34.5), (-49.0, -27.5), (-49.0, -24.0)]
IND = "                "      # a station's brackets (as The Yard's entries)
FLD = IND + "    "           # its fields


def f(v):
    s = f"{v:.2f}".rstrip("0")
    return s + "0" if s.endswith(".") else s


def tup(t):
    return "(" + ", ".join(f(v) for v in t) + ")"


def tuples(points, per_line):
    rows = [", ".join(tup(p) for p in points[i:i + per_line]) for i in range(0, len(points), per_line)]
    return "[\n" + ",\n".join(FLD + "        " + r for r in rows) + ",\n" + FLD + "    ]"


def station(sid, name, kind, stand, facing, console, board, area, drills=None, note=None):
    (bc, bf, bw, bh) = board
    lines = []
    if note:
        lines.append(IND + "// " + note)
    lines += [
        IND + "(",
        f'{FLD}id: "{sid}", name: "{name}", kind: {kind},',
        f"{FLD}stand: {tup(stand)}, facing_deg: {f(facing)}, console: {tup(console)},",
        f"{FLD}board: (centre: {tup(bc)}, facing_deg: {f(bf)}, width_m: {f(bw)}, height_m: {f(bh)}),",
        f"{FLD}area: {area},",
    ]
    if drills:
        lines.append(f"{FLD}drills: [" + ", ".join(f'"{d}"' for d in drills) + "],")
    lines.append(IND + "),")
    return "\n".join(lines)


def entry():
    out = []
    for i, xc in enumerate(BAYS):
        x0, x1 = max(xc - 3.5, -15.0), min(xc + 3.5, 15.0)
        out.append(station(f"lane_{i + 1}", f"LANE {i + 1}", "Lane", (xc, -1.3, 0.0), 90.0, (xc + 1.35, -1.05, 1.1),
                           ((xc, 8.0, 3.2), -90.0, 3.0, 0.9), f"Field(min: {tup((x0, 8.0))}, max: {tup((x1, 300.0))})",
                           note="The deck's eight bays (The Yard's), their lanes to the 300 m line." if i == 0 else None))
    out.append(station("field", "THE FIELD", "Arena", (3.5, 1.2, NEST_Z), 90.0, (4.8, 0.6, NEST_Z + 1.1),
                       ((3.5, 30.0, 8.0), -90.0, 8.0, 2.4), "Field(min: (-15.0, 10.0), max: (15.0, 300.0))",
                       ["round", "lane", "ar", "sniper"],
                       note="The whole field, from the deck roof (on the deck floor every spot is a bay's)."))
    for i, (x, y) in enumerate(NEST):
        out.append(station(f"nest_{i + 1}", f"NEST {i + 1}", "Lane", (x, y, NEST_Z), 90.0, (x + 1.2, y - 0.6, NEST_Z + 1.1),
                           ((x, 7.0, 9.0), -90.0, 3.0, 0.9),
                           "Field(\n" + FLD + "    min: (-15.0, 56.0), max: (15.0, 505.0),\n" + FLD + "    pads: "
                           + tuples(NEST_PADS, 5) + ",\n" + FLD + ")",
                           ["sniper", "lane", "ar"],
                           note="The sniper nest on the deck roof: pads over the field (60-300 m) and in the tunnel "
                                "(310-500 m)." if i == 0 else None))
    sx, sy, sz = ARENA_STAND
    out.append(station("arena", "THE ARENA", "Arena", ARENA_STAND, 90.0, (sx + 2.5, sy - 0.6, sz + 1.1),
                       ((53.0, 64.0, 11.0), -90.0, 24.0, 8.0),
                       "Field(\n" + FLD + "    min: (31.0, 2.0), max: (75.0, 59.0),\n" + FLD + "    pads: "
                       + tuples(ARENA_PADS, 4) + ",\n" + FLD + ")",
                       ["round", "lane", "ar"],
                       note="The random-spawn arena from its stand: bots rise on its 24 pop-up pads; its board is the "
                            "holo scoreboard over the backstop."))
    for key, name, x0, (wy, wz, ww, wh), default in ROOMS:
        drills = [default] + [d for d in ORB if d != default]
        for booth, dx in (("a", 3.0), ("b", 9.0)):
            xb = x0 + dx
            out.append(station(f"{key}_{booth}", f"{name} {booth.upper()}", "SideRange", (xb, -10.0, 0.0), 90.0,
                               (xb + 1.3, -10.0, 1.1), ((xb, 1.0, 4.2), -90.0, 4.0, 1.1),
                               f"Wall(centre: {tup((xb, wy, wz))}, width_m: {f(ww)}, height_m: {f(wh)})", drills,
                               note="The four indoor side rooms, two booths each (DIRECTION_LOG 36)."
                               if (key, booth) == ("gridshot", "a") else None))
    for i, xc in enumerate([24.0, 28.0]):
        out.append(station(f"recoil_{i + 1}", f"RECOIL {i + 1}", "SideRange", (xc, -1.3, 0.0), 90.0,
                           (xc + 1.3, -1.0, 1.1), ((xc, 6.0, 3.0), -90.0, 3.0, 0.8),
                           "Wall(centre: " + tup((xc, 15.0, 1.6)) + ", width_m: 3.2, height_m: 2.6)", ORB,
                           note="The Recoil Lab's two bays." if i == 0 else None))
    dummies = [(x, y, 0.0) for x, y in YARD_DUMMIES]
    out.append(station("yard", "GRENADE YARD", "GrenadeYard", (-32.0, -44.0, 0.3), 180.0, (-30.6, -46.0, 1.4),
                       ((-79.0, -44.0, 6.0), 0.0, 8.0, 2.4),
                       "Yard(\n" + FLD + "    min: (-80.0, -66.0), max: (-28.0, -22.0),\n" + FLD + "    dummies: "
                       + tuples(dummies, 4) + ",\n" + FLD + ")",
                       note="The grenade yard against the cliff: the throw deck (throwing west), the blast pit's ring, "
                            "the kill house, the lob wall."))
    head = ("        // The fjord range (vetf_sim maps/fjord_range.rs, design/maps/range/FJORD_RANGE.md; written by\n"
            "        // design/maps/range/diagrams/make_fjord_stations.py).\n"
            '        "fjord_range": (\n            stations: [\n')
    return head + "\n".join(out) + "\n            ],\n        ),\n"


def main():
    raw = open(OUT, "rb").read()
    crlf = b"\r\n" in raw
    text = raw.decode("utf-8").replace("\r\n", "\n")
    block = entry()
    start = text.find("        // The fjord range (vetf_sim maps/fjord_range.rs")
    if start >= 0:
        end = text.index("            ],\n        ),\n", start) + len("            ],\n        ),\n")
        text = text[:start] + block + text[end:]
    else:
        tail = re.search(r"\n    },\n\)\s*$", text)
        assert tail, "range_stations.ron ends with its maps' closing brace"
        text = text[:tail.start() + 1] + block + text[tail.start() + 1:]
    if crlf:
        text = text.replace("\n", "\r\n")
    open(OUT, "wb").write(text.encode("utf-8"))
    print("wrote the fjord_range entry into", OUT)


if __name__ == "__main__":
    main()
