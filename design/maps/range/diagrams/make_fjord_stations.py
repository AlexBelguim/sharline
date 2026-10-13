"""Writes game/assets/maps/fjord_range/stations.ron: the fjord range's stations for the range modes, in their schema
(design/systems/RANGE_MODES.md, range_stations.ron on the range-modes branch). Design frame as fjord_layout.py.

Run:  python make_fjord_stations.py
vetf_sim's fjord_range tests check every stand and dummy against the map's collision.
"""
import os

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.normpath(os.path.join(HERE, "..", "..", "..", "..", "game", "assets", "maps", "fjord_range",
                                    "stations.ron"))

BAYS = [-14.0 + 3.5 * (i + 0.5) for i in range(8)]
NEST_Z = 4.3                      # the deck roof's top (fjord_range.rs NEST_FLOOR)
NEST = [(-14.75, 1.2), (-11.25, 1.2), (-7.75, 1.2), (-4.25, 1.2)]
ARENA_STAND = (53.0, -1.0, 1.5)
ROOMS = [  # id, name, room x0, wall (y, z, width, height), drills (default first)
    ("gridshot", "GRIDSHOT", -72.0, (0.3, 1.6, 5.0, 2.6), ["gridshot", "flick", "tracking"]),
    ("flick", "FLICK", -60.0, (4.6, 2.0, 5.0, 2.4), ["flick", "gridshot", "tracking"]),
    ("tracking", "TRACKING", -48.0, (4.0, 1.6, 4.8, 2.4), ["tracking", "gridshot", "flick"]),
    ("reflex", "REFLEX", -36.0, (-2.3, 1.6, 4.0, 2.4), ["flick", "gridshot", "tracking"]),
]
YARD_DUMMIES = [(-55.0, -52.0), (-56.0, -49.5), (-60.5, -52.0), (-56.0, -56.5), (-51.5, -52.0),
                (-53.0, -38.5), (-55.5, -34.5), (-62.0, -39.0), (-63.5, -34.5), (-49.0, -27.5), (-49.0, -24.0)]


def f(v):
    s = f"{v:.2f}".rstrip("0")
    return s + "0" if s.endswith(".") else s


def tup(t):
    return "(" + ", ".join(f(v) for v in t) + ")"


def station(sid, name, kind, stand, facing, console, board, area, drills=None):
    (bc, bf, bw, bh) = board
    lines = [
        "            (",
        f'                id: "{sid}", name: "{name}", kind: {kind},',
        f"                stand: {tup(stand)}, facing_deg: {f(facing)}, console: {tup(console)},",
        f"                board: (centre: {tup(bc)}, facing_deg: {f(bf)}, width_m: {f(bw)}, height_m: {f(bh)}),",
        f"                area: {area},",
    ]
    if drills:
        lines.append("                drills: [" + ", ".join(f'"{d}"' for d in drills) + "],")
    lines.append("            ),")
    return "\n".join(lines)


def main():
    out = []
    for i, xc in enumerate(BAYS):
        x0, x1 = max(xc - 3.5, -15.0), min(xc + 3.5, 15.0)
        out.append(station(f"lane_{i + 1}", f"LANE {i + 1}", "Lane", (xc, -1.3, 0.0), 90.0, (xc + 1.35, -1.05, 1.1),
                           ((xc, 8.0, 3.2), -90.0, 3.0, 0.9), f"Field(min: {tup((x0, 8.0))}, max: {tup((x1, 300.0))})"))
    # The whole field, from the deck roof (on the deck floor every spot is a bay's).
    out.append(station("field", "THE FIELD", "Arena", (3.5, 1.2, NEST_Z), 90.0, (4.8, 0.6, NEST_Z + 1.1),
                       ((3.5, 30.0, 8.0), -90.0, 8.0, 2.4), "Field(min: (-15.0, 10.0), max: (15.0, 300.0))",
                       ["round", "lane", "ar", "sniper"]))
    for i, (x, y) in enumerate(NEST):
        out.append(station(f"nest_{i + 1}", f"NEST {i + 1}", "Lane", (x, y, NEST_Z), 90.0, (x + 1.2, y - 0.6, NEST_Z + 1.1),
                           ((x, 7.0, 9.0), -90.0, 3.0, 0.9), "Field(min: (-15.0, 100.0), max: (15.0, 300.0))",
                           ["sniper", "lane", "ar"]))
    sx, sy, sz = ARENA_STAND
    out.append(station("arena", "THE ARENA", "Arena", ARENA_STAND, 90.0, (sx + 2.5, sy - 0.6, sz + 1.1),
                       ((53.0, 64.0, 11.0), -90.0, 24.0, 8.0), "Field(min: (31.0, 7.0), max: (75.0, 59.0))",
                       ["round", "lane", "ar"]))
    for key, name, x0, (wy, wz, ww, wh), drills in ROOMS:
        for booth, dx in (("a", 3.0), ("b", 9.0)):
            xb = x0 + dx
            out.append(station(f"{key}_{booth}", f"{name} {booth.upper()}", "SideRange", (xb, -10.0, 0.0), 90.0,
                               (xb + 1.3, -10.0, 1.1), ((xb, 1.0, 4.2), -90.0, 4.0, 1.1),
                               f"Wall(centre: {tup((xb, wy, wz))}, width_m: {f(ww)}, height_m: {f(wh)})", drills))
    for i, xc in enumerate([24.0, 28.0]):
        out.append(station(f"recoil_{i + 1}", f"RECOIL {i + 1}", "SideRange", (xc, -1.3, 0.0), 90.0,
                           (xc + 1.3, -1.0, 1.1), ((xc, 6.0, 3.0), -90.0, 3.0, 0.8),
                           "Wall(centre: " + tup((xc, 15.0, 1.6)) + ", width_m: 3.2, height_m: 2.6)",
                           ["gridshot", "flick", "tracking"]))
    dummies = ",\n".join("                        " + tup((x, y, 0.0)) for x, y in YARD_DUMMIES)
    out.append(station("yard", "GRENADE YARD", "GrenadeYard", (-32.0, -44.0, 0.3), 180.0, (-30.6, -46.0, 1.4),
                       ((-79.0, -44.0, 6.0), 0.0, 8.0, 2.4),
                       "Yard(\n                    min: (-80.0, -66.0), max: (-28.0, -22.0),\n"
                       "                    dummies: [\n" + dummies + ",\n                    ],\n                )"))
    head = """// The fjord range's stations for the range modes (DIRECTION_LOG 35, 36; design/maps/range/FJORD_RANGE.md section 3.8).
// Written by design/maps/range/diagrams/make_fjord_stations.py, in the range modes' schema (design/systems/RANGE_MODES.md
// and game/assets/data/range_stations.ron on the range-modes branch): the "fjord_range" entry below goes into that file's
// `maps` beside "range". Design frame: metres, x east, y north (downrange), z up; yaws in degrees, 0 = east, 90 = north.
// vetf_sim's fjord_range tests pin every stand and dummy on walkable ground.
//
// - lane_1..8: the deck's bays (The Yard's numbers), fields to the 300 m line (the tunnel's 400 / 500 m lines are
//   static targets: the modes' bands stop at 300 m).
// - field: the whole main field, from the deck roof; nest_1..4: the sniper nest on the deck roof, sniper first.
// - arena: the random-spawn round's arena; its board is the holo scoreboard over the backstop.
// - gridshot / flick / tracking / reflex _a/_b: the four indoor side rooms' booths; recoil_1/2: the Recoil Lab.
// - yard: the grenade yard (throw deck, blast pit, kill house, lob wall).
(
    maps: {
        "fjord_range": (
            stations: [
"""
    tail = """            ],
        ),
    },
)
"""
    os.makedirs(os.path.dirname(OUT), exist_ok=True)
    with open(OUT, "w", encoding="utf-8", newline="\n") as fh:
        fh.write(head + "\n".join(out) + "\n" + tail)
    print("wrote", OUT, len(out), "stations")


if __name__ == "__main__":
    main()
