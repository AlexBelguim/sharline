"""Draws OPALINE's story plan (story_plan.svg / .png) and the before/after sheet (story_before_after.png).

The story pass, DIRECTION_LOG 66-69; the text is design/maps/cruise_liner/STORY_LAYOUT.md. Same frame, scale and
strip style as make_plans.py (x east, stern 40 -> bow 304; y north, centreline 60, starboard = south = the low side).
The small points of interest and the nests live in the lists below; `--table` prints them as markdown for the doc.

    python make_story_plan.py [--table]
"""
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.dirname(HERE)
ROOT = os.path.abspath(os.path.join(OUT, "..", "..", ".."))
sys.path.insert(0, HERE)
from make_plans import C, GAP, HEADER, PX0, S, STRIP_H, TITLE_H, Strip, Svg, render_png  # noqa: E402

CREW = "#cfd9cc"      # crew-only floor (grey-green, as the crew decks' paint)
PAX = "#f6efe0"       # passenger floor
OPEN = "#ecd7ab"      # teak, open deck
SMALL = "#7a2e12"     # small points of interest
NEST = "#d98a00"
LANE = "#c0183a"
BLOCK = "#3a2a1c"
CABLE = "#e8590c"
FIRE = "#c22"
QUEUE = "#7b4bb3"
SALV = "#5b6b2a"      # the salvors' and stowaways' things

# ------------------------------------------------------------------------------------------------ the story's data
# (n, strip, x, y, name, deck, one-line story, what is there)
SMALLS = [
    (1, "top", 74, 61, "The half-painted fin", "L9", "The deck crew were repainting the funnel's fin when the charter "
     "came: a painters' stage hangs half-way up it, the stripe stops mid-stroke, the drums stand at its foot.",
     "the stage's frame and ropes at the funnel's aft foot (2 m), a pallet of paint drums, the bosun's locker"),
    (2, "top", 137, 74.3, "Strapped loungers", "L9", "The deck crew stacked and strapped the loungers for the crossing, "
     "as they do before weather. One stack burst its strap in a lurch: those are the loungers that slide.",
     "3 stacks 1.6 m tall under the port ring, 1 burst (the sliding rows)"),
    (3, "top", 192, 75.2, "The stowaway's cabana", "L9", "An Unlinked frame lives in the last cabana on the high, dry "
     "side: a tarp, cabin bedding, a rain barrel under the ring's downpipe, a hand line over the rail.",
     "tarp lean-to, bedding, barrel, a duffel stash"),
    (4, "top", 168, 44.6, "The downed Gull", "L10", "A Gull drone flew into a shade sail in a squall and hangs in it, "
     "still twitching. Someone has already had its battery.", "the sail sagging to the deck, the drone, electronics loot"),
    (5, "top", 174, 48.2, "Towel hut and lifeguard chair", "L9", "The pool attendants' post between the two pools. "
     "STEWARD's bellhops still fold the towels.", "hut 3 x 2 m, the tall chair, a medical box"),
    (6, "top", 246, 60, "Radomes and the mast", "L10", "The ship's satcom radomes and radar mast over the bridge. The "
     "salvors cracked one radome open for its dish.", "2 radomes 3 m across (one split), the mast's base, a tool bag"),
    (7, "l5", 92, 48.7, "The room-service jam", "L5", "A bellhop has pushed the same breakfast trolley into the same "
     "warped fire door every morning for eleven years. The plates are a drift.", "trolley, a heap of trays, the bellhop "
     "(a SKITTER), shelf loot"),
    (8, "l5", 126, 74.6, "The Squat", "L5", "Stowaways took the partition panels out of four balcony cabins (cabins "
     "are modules: the panels unscrew) and blocked the corridor with mattresses, leaving a crawl gap.",
     "a rat-run through 4 cabins beside the corridor, mattress barricade, 2 stashes"),
    (9, "l5", 141.5, 73.6, "The linen chute", "L5 to L1", "Housekeeping's chute from the cabin deck to the laundry. "
     "Its hatch stands open; the bin at the bottom is full.", "a one-way drop into the laundry (proposal, question 5)"),
    (10, "l5", 186, 60, "The housekeeping pantry", "L5", "The cabin stewards' pantry by stair D: linen shelves, a sink, "
     "the cleaning carts' park. The deck dogs of R2 charge here.", "shelves, 3 carts parked in a row, a medical box, "
     "the dogs' dock"),
    (11, "l5", 268, 66.5, "The drop frame", "L5", "The orbit's receiver came down in a shock frame under a chute. "
     "The frame and the empty cable reel stand by the pad door; the chute is draped over the bridge front.",
     "frame 2 x 2 m, cable reel, the crate (X1's supply crate)"),
    (12, "l3", 83, 39.6, "The jammed boat (X5)", "L3 starboard", "Boat 7 was being lowered for one more run when "
     "the call came that everyone was aboard. The winch was stopped mid-fall and its brake seized. She has hung there "
     "since, 2 m below her davit heads: the one boat that neither left nor was stowed.",
     "the boat on her falls, canopy level with the rail; the seized winch (tagged jammed); the frame-upgrade extract"),
    (13, "l3", 61, 79.2, "The salvors' net", "L3 port quarter", "How the Claimant salvage crew came aboard: a cargo net "
     "over the rail down to where their barge lay, a hand winch, two emptied gear cases.",
     "net, winch, 2 cases (one ammo box)"),
    (14, "l3", 47, 47.5, "The raft that never left", "L3 stern", "A liferaft inflated on the terrace and never "
     "launched. A turret's holes in it say why.", "a raft 3 m across (soft: bullets pass), its empty canister, a flare kit"),
    (15, "l3", 54, 60, "The captain's table", "L3", "Laid for the charter night's dinner at the stern windows. "
     "STEWARD lays it again every evening.", "one long table laid for 16, a wine crate"),
    (16, "l3", 118, 49.5, "The jeweller's shutter", "L3", "The roller shutter is forced up a third and jammed on a "
     "pry bar. Whoever did it did not come back for the bar.", "the half-open shutter (crouch under), the display safe"),
    (17, "l3", 200, 65.5, "The salvors' cut", "L3", "A lance cart and gas bottles in front of the cage, a scorched arc "
     "on the vault door, a salvor's frame under a toppled slot row. The Commodore's work.",
     "cart and bottle cage (cover), the toppled row (0.8 m), a tool crate"),
    (18, "l3", 290, 66, "The run-out anchor", "L3", "STEWARD let go the port anchor too late. The chain runs bar-taut "
     "from the windlass out through the hawse to the reef; the brake drum is blue from the heat.",
     "the chain across the deck (0.5 m), the other anchor still housed"),
    (19, "l3", 160, 44.2, "The boarded bay", "L3 starboard", "The hull racked on the reef and cracked the starboard sea "
     "bay's glass. Stowaways boarded it with table tops against the spray.", "3 panes boarded (block sight, not bullets "
     "past 1 layer), 2 still glass"),
    (20, "l2", 169, 64, "The Hush queue", "L2 to L1", "Rope stanchions snake from the gangway past the purser's desk to "
     "the CREW ONLY door of stair D, propped with a bell cart. A sign: ONE BAG. Behind it, the bags nobody could take.",
     "stanchion rows (many down), the bag drop (a 6 x 3 m bank of luggage, 1.4 m), life jackets down the stair"),
    (21, "l2", 154, 46, "The gangway checkpoint", "L2 starboard", "Ship security's screening at the passenger gangway: "
     "an arch, a belt scanner, card posts. Everyone who boarded that night walked through it.",
     "arch, scanner (1.1 m), 2 card posts, the security office's hatch"),
    (22, "l2", 154, 75.4, "The stores landing", "L2 port", "The crew's and the stores' way in, behind the purser's desk: "
     "a roller conveyor from the shell door, a pallet scale, the crew's time clock.",
     "conveyor (0.9 m), 2 pallets of bottled water, the clock"),
    (23, "l2", 118, 72, "Triage and the morgue", "L2", "The medical centre overflowed on the night: beds in the "
     "corridor, drips still hung. The two-berth morgue's drawers stand open and empty.",
     "4 beds and screens in the corridor, the morgue (2 drawers), medical boxes"),
    (24, "l2", 193, 60, "The photo wall", "L2", "The ship's photographers shot everyone at the gangway, as on any "
     "cruise. The gallery's racks hold the last night's prints: every face that boarded.",
     "6 print racks (1.8 m, block sight), a counter"),
    (25, "l2", 101, 72, "The stores lift", "L2 to L1", "The galley's goods lift: an open steel platform with a "
     "pallet of water still on it, a gate at each deck, a call button. It is how every meal's stores came up from the "
     "Spine.", "a working freight lift between the Spine and the galley (3 x 2.5 m, slow, loud; question 10)"),
    (26, "l1", 54, 50, "The garbage room", "L1", "Compactor, glass crusher, a wall of bales waiting for a port that "
     "never came. The bellhops still bring the bins.", "bales (1.2 m, stacked 2 high), bins, low loot"),
    (27, "l1", 96, 66, "The Kennel", "L1", "The deck dogs' charging bay beside engine room A, where security kept them "
     "out of the passengers' sight.", "3 docks, a parts cage, a tool locker"),
    (28, "l1", 132, 49, "The chief's workshop", "L1", "Lathe, vice, a spare pump impeller on the bench, the chief "
     "engineer's locker. His last job sheet is the watertight door at frame 210.", "benches, the locker (25 % coil)"),
    (29, "l1", 146, 50, "The brig", "L1", "Two cells by the security lockers. A stowaway's frame sits in one, locked in "
     "by the dogs years ago, with its bag.", "2 cells (bars: bullets pass), a duffel behind a door a map key opens"),
    (30, "l1", 146, 70, "The laundry", "L1", "Tunnel washers, presses, the linen chute's bin. The carts are jammed "
     "nose to tail where they slid.", "machines (1.8 m), a jam of 6 linen carts, the chute's landing"),
    (31, "l1", 164, 50, "The last hand", "L1", "The crew mess: a card game left mid-hand, the muster list for the "
     "night of the Hush still on the notice board, crew names ticked off last.", "mess tables, the board, crew lockers"),
    (32, "l1", 196, 50, "The marshalling area", "L1", "Where pallets from the stores waited for the Spine: two pallet "
     "jacks, wrapped pallets, the cold rooms' doors. The floor is taped in lanes.", "pallets (1.2 m), 2 pallet jacks, crates"),
    (33, "l1", 238, 68, "The prop store", "L1 (trap room)", "Under the stage: costume rails, a throne, a painted "
     "ship's wheel. The stage lift comes down into the middle of it every show.", "rails and flats (soft and hard cover), duffels"),
    (34, "l1", 268, 45, "The breach", "L1", "The reef itself, through the plating of the bow thruster room: grey rock, "
     "torn frames, green daylight in the water. This is why she lists.", "rock and torn plate, the tide line on every wall"),
]

# (id, strip, x, y, name, heading deg (0 = east/bow, 90 = north/port), half angle, range m, text)
NESTS = [
    ("N1", "top", 120, 60, "The Crow's Nest (slide tower top, z 38)", 0, 30, 86, (42, 78),
     "The lifeguards' start platform. Sees the Lagoon Pool, the ring tops to x 166 and one far window on each ring "
     "(x 197-206, 80 m). The Opal Dome hides the Main Pool; the funnel hides everything aft. Up: three open flights, or "
     "a jet from the uplink. Counter: the uplink platform 5 m away, the flights' blind aft side, the sails."),
    ("N2", "top", 263, 80.5, "The bridge wings (z 22.6)", 180, 9, 63, (74, 84),
     "The lookouts' posts. Each sees the outer edge of its promenade through the gaps the missing boats left, as far "
     "as the first boat still on its davits (49-77 m, by which boats this raid has), and the helipad below. Up: the "
     "bridge, or the wing stair from the pad. A turret holds each on HOTEL and PUMPS. Counter: BEAM, the deck overhang "
     "(the inner 2.5 m of the promenade is never seen), the balcony line above and behind."),
    ("N2", "top", 263, 39.5, "", 180, 9, 49, (36, 46), ""),
    ("N3", "l3", 242, 72.5, "The fly floor (theatre, L4, z 9.5)", 232, 28, 24, (46, 74),
     "A stowaway's nest among the counterweights. Sees the stage and the first six rows, not the circle. Up: the wing "
     "ladder or the L4 crew door. Counter: the trap room under it, the door behind it, the flats when they fly."),
    ("N4", "l5", 158, 71.5, "The Captain's Gallery (atrium ring, L8, z 22.6)", 270, 40, 19, (50, 72),
     "Where the captain's cocktail party stood. Sees the lobby floor 20 m below and the three rings opposite. Up: "
     "the lifts, stairs D and B. Counter: any ring below is under its parapet; the lifts arrive behind it; banners."),
]


def table():
    print("| # | Small point of interest | Deck, about (x, y) | Its story | What is there |")
    print("|---|---|---|---|---|")
    for n, _, x, y, name, deck, story, what in SMALLS:
        print(f"| {n} | **{name}** | {deck}, ({x:g}, {y:g}) | {story} | {what} |")


# ------------------------------------------------------------------------------------------------ drawing helpers
class St(Strip):
    def small(self, x, y, n):
        cx, cy = self.X(x), self.Y(y)
        self.g.circle(cx, cy, 10, "#fff7ef", SMALL, 2)
        self.g.text(cx, cy + 4.5, str(n), 12, "middle", "bold", SMALL)

    def cone(self, x, y, heading, half, rng, name, clamp=(30, 90)):
        pts = [self.P(x, y)]
        for i in range(0, 13):
            a = math.radians(heading - half + 2 * half * i / 12)
            px, py = x + rng * math.cos(a), y + rng * math.sin(a)
            if not clamp[0] <= py <= clamp[1]:  # the view ends at the ship's side: cut the ray there
                k = ((clamp[0] if py < clamp[0] else clamp[1]) - y) / (py - y)
                px, py = x + (px - x) * k, y + (py - y) * k
            pts.append(self.P(px, py))
        self.g.poly(pts, NEST, NEST, 1.4, 0.2, "7 4")
        if name:
            cx, cy = self.X(x), self.Y(y)
            self.g.poly([(cx, cy - 9), (cx + 9, cy), (cx, cy + 9), (cx - 9, cy)], NEST, "#3b2600", 1.6)
            self.g.text(cx + 12, cy - 9, name, 13, "start", "bold", "#7a4a00", True)

    def lane(self, x0, y0, x1, y1, text, dy=1.6):
        self.g.line([self.P(x0, y0), self.P(x1, y1)], LANE, 2.2, "8 5")
        for (x, y) in ((x0, y0), (x1, y1)):
            self.g.circle(self.X(x), self.Y(y), 3, LANE, LANE, 1)
        self.label((x0 + x1) / 2, (y0 + y1) / 2 + dy, text, 11, fill=LANE, weight="bold")

    def block(self, x0, y0, x1, y1, sw=5):
        self.g.line([self.P(x0, y0), self.P(x1, y1)], BLOCK, sw)

    def crew_door(self, x, y):
        self.g.rect(self.X(x) - 5, self.Y(y) - 5, 10, 10, "#fff", "#1d6b3a", 2.4)

    def tag(self, x, y, s, fill, size=11):
        self.label(x, y, s, size, fill=fill, weight="bold")

    def tier(self, x, y, t):
        col = {"L1": "#6b7a8c", "L2": "#2f7fbf", "L3": "#e07a12", "L4": "#c0183a"}[t[:2]]
        cx, cy = self.X(x), self.Y(y)
        w = 8 + 7 * len(t)
        self.g.rect(cx - w / 2, cy - 8, w, 16, col, "#fff", 1.2, rx=3)
        self.g.text(cx, cy + 4, t, 11, "middle", "bold", "#fff")

    def stairs(self, letters, y0=56, y1=64):
        xs = dict(A=(66, 72), B=(106, 112), D=(177, 183), E=(204, 210), F=(249, 255))
        for ch in letters:
            self.stair(xs[ch][0], xs[ch][1], y0, y1, ch)


def draw():
    n = 5
    H = int(HEADER + n * (STRIP_H + TITLE_H + GAP) + 650)
    g = Svg(2000, H)
    g.text(36, 44, "OPALINE: the story layout (approved, DIRECTION_LOG 72)", 28, "start", "bold")
    g.text(36, 74, "MS Opaline, 264 x 36 m, to scale, every strip the same window. North (port, the HIGH side) is up; "
           "she lists to starboard (down). The decks, rooms and stairs stay where they are built:", 15, fill=C["note"])
    g.text(36, 98, "what changes is why each thing is there, the crew's ship behind the passengers' ship, the cover, "
           "the views and the small stories. Text: design/maps/cruise_liner/STORY_LAYOUT.md.", 15, fill=C["note"])
    tops = [HEADER + TITLE_H + i * (STRIP_H + TITLE_H + GAP) for i in range(n)]
    st = dict(zip(["top", "l5", "l3", "l2", "l1"], [St(g, t) for t in tops]))
    for s in st.values():
        s.frame()

    # ---------------------------------------------------------------- TOP: L9 pool deck, L10 rings, L8 bridge
    s = st["top"]
    s.title("TOP: L9 POOL DECK (z 26), L10 SUN DECK RINGS (z 29.5), SLIDE TOWER (38), FUNNEL (44) | forward: L8 BRIDGE",
            "three deck rooms, not one 120 m lane: the dome, the screen and the sails cut it")
    s.hull("#eef3f6")
    s.box(40, 58, 44, 76, OPEN, dash="5 4")
    s.label(49, 60, "stern terraces", 10, bg=False, italic=True)
    s.box(58, 222, 43, 77, OPEN)
    s.box(104, 222, 42, 47, "url(#hatchg)", "#888", 1, op=0.8)
    s.box(104, 222, 73, 78, "url(#hatchg)", "#888", 1, op=0.8)
    s.box(82, 102, 52, 68, "#f6c27a", "#7a4a12", 1.6)
    s.label(92, 62, "FUNNEL", 12, weight="bold", bg=False)
    s.label(92, 58, "uptakes, fan rooms", 10, bg=False)
    s.box(102, 107, 56, 64, "#fff", C["extract"], 2.5, "4 3")
    s.box(112, 124, 54, 66, "#f39c8b", "#8a2c1c", 2)
    s.label(118, 57, "SLIDE TOWER", 10, weight="bold", bg=False)
    s.box(128, 142, 51, 69, C["pool"], "#2d7f95", 1.5)
    s.label(135, 55, "Lagoon Pool", 10, bg=False)
    s.box(146, 170, 50, 70, "#e6e2f2", "#6a5a9a", 2.4)
    s.label(158, 62.5, "THE OPAL DOME", 12, weight="bold", bg=False)
    s.label(158, 58.5, "milky glass: light, no view", 10, bg=False)
    s.box(176, 204, 50, 70, C["pool"], "#2d7f95", 1.5)
    s.label(190, 60, "Main Pool", 11, bg=False)
    s.box(206, 214, 55, 65, "#f3e2c4", "#6b5a3a", 1.4)
    s.label(210.5, 57, "bar", 10, bg=False)
    s.block(206, 47, 206, 63, 7)
    s.tag(203, 80.3, "dark bar at x 206: THE SCREEN (7.5 m, on the bar's gantry)", BLOCK, 10)
    for (x0, x1, y0, y1) in [(150, 170, 42, 47), (150, 170, 73, 78), (108, 122, 73, 78)]:
        s.box(x0, x1, y0, y1, "#fff", BLOCK, 1.6, "3 3", 0.75)
    s.tag(132, 80.3, "white boxes: shade sails over the ring bars (block views down from the tower)", BLOCK, 10)
    s.box(222, 240, 44, 76, PAX, "#55606b", 1.5)
    s.label(231, 71, "LIDO", 11, weight="bold", bg=False)
    s.box(222, 256, 43, 77, "none", "#555", 1.5, "7 5")
    s.label(231, 60, "L10 sun deck above", 10, bg=False)
    s.box(240, 256, 44, 76, C["bridge"], "#4a5a78", 1.2, "4 3", 0.6)
    s.label(248.5, 74, "captain's", 10, bg=False)
    s.box(256, 270, 37, 83, C["bridge"], "#2c3f66", 2.2)
    s.label(263, 62, "BRIDGE", 13, weight="bold", bg=False)
    s.label(263, 58, "door board", 10, bg=False)
    s.g.circle(s.X(246), s.Y(53), 1.5 * S, "#fff", "#555", 1.2)
    s.g.circle(s.X(246), s.Y(67), 1.5 * S, "#fff", "#555", 1.2)
    s.g.circle(s.X(282), s.Y(60), 11 * S, "none", "#777", 1.3, dash="3 4")
    s.label(283, 60, "helipad below", 10)
    for nid, strip, x, y, nm, hd, half, rng, cl, _ in NESTS:
        if strip == "top":
            s.cone(x, y, hd, half, rng, nid if nm else "", cl)
    s.label(246, 35.5, "N2, both wings: the view ends at the first boat still on its davits", 10, fill="#7a4a00")
    s.lane(124, 75.5, 150, 75.5, "ring top 46 m (to the sail)", -3.2)
    s.lane(197, 44.5, 206, 44.5, "far window", 2.2)
    s.lane(176, 71.5, 204, 71.5, "pool apron 28 m", 1.8)
    s.route([(124, 64), (236, 66)], "#1f6fb2", "12 5", 2.5)
    s.label(226, 68, "Skyline zipline", 10, fill="#1f6fb2")
    s.extract(104.5, 60, "X4", 12)
    s.spawn(64, 47, "P2")
    s.spawn(78, 73, "P2")
    s.spawn(228, 50, "P3")
    s.spawn(251, 70, "P3")
    s.boss(263, 68, "B")
    s.turret(258, 39.5)
    s.turret(258, 80.5)
    s.poi(96, 73.5, 15)
    s.poi(126, 49, 3)
    s.poi(263, 49, 2)
    s.tier(133, 46, "L1-L2")
    s.tier(270, 46, "L4")
    s.label(88, 38.6, "OPEN ON PURPOSE: the aft sun deck and the Lagoon Pool apron", 10, fill="#3b6d78", italic=True)
    s.label(160, 35.5, "SQUALL: 40 m on every open deck. CLEAR: nothing above reads further than the cones show", 10,
            fill="#3b6d78", italic=True)

    # ---------------------------------------------------------------- L5 cabin deck + helipad
    s = st["l5"]
    s.title("L5 CABIN DECK (z 13) and the HELIPAD | the atrium's rings above it (L6-L8)",
            "passengers' corridors outside, the stewards' service core inside; no view past one fire door")
    s.hull()
    s.box(44, 262, 42, 43.4, "#e3ecd9", "#7a8a6a", 0.8)
    s.box(44, 262, 76.6, 78, "#e3ecd9", "#7a8a6a", 0.8)
    s.box(46, 262, 43.4, 47.6, C["cabins"], "#8d82a6", 0.8)
    s.box(46, 262, 72.4, 76.6, C["cabins"], "#8d82a6", 0.8)
    s.box(46, 262, 47.6, 49.8, PAX, "#8d82a6", 0.8)
    s.box(46, 262, 70.2, 72.4, PAX, "#8d82a6", 0.8)
    s.box(46, 262, 49.8, 70.2, C["cabins"], "#8d82a6", 0.6, op=0.6)
    for (x0, x1) in [(74, 104), (114, 138), (185, 202), (212, 247)]:
        s.box(x0, x1, 53, 67, CREW, "#55606b", 1, "4 3")
    s.label(89, 60, "service core (crew): linen, pantries", 10, bg=False, italic=True)
    s.label(229, 60, "service core (crew)", 10, bg=False, italic=True)
    s.box(140, 176, 50, 70, C["void"], "#2d6f95", 2)
    s.box(143, 173, 53, 67, "url(#hatch)", "#2d6f95", 1)
    s.label(158, 60, "ATRIUM VOID", 12, weight="bold")
    s.box(255, 270, 50, 70, C["cabins"], "#8d82a6", 1)
    s.label(262.5, 55, "suites", 10, bg=False)
    s.stairs("ABDEF")
    for x in (65, 73, 105, 113, 139, 177, 184, 203, 211, 248):
        s.block(x, 47.6, x, 49.8, 3)
        s.block(x, 70.2, x, 72.4, 3)
    s.g.circle(s.X(282), s.Y(60), 11 * S, "#7fbf8a", "#1d5a2c", 2.2)
    s.g.circle(s.X(282), s.Y(60), 12.5 * S, "none", "#555", 1, dash="3 3")
    s.extract(282, 60, "X1")
    s.turret(274.5, 53.5)
    s.turret(274.5, 66.5)
    for x in (74, 104, 114, 185, 212, 247):
        s.crew_door(x, 53)
    s.box(114, 138, 72.4, 76.6, "#d9e3b8", SALV, 1.8, "5 3")
    s.block(120, 70.2, 120, 72.4, 4)
    s.lane(114, 48.7, 138, 48.7, "a segment: 24-36 m, then a fire door and a jog", 2.4)
    s.g.line([s.P(109, 64.8), s.P(109, 66.5), s.P(176, 66.5), s.P(176, 69), s.P(184, 69), s.P(184, 66.5), s.P(252, 66.5),
              s.P(262, 66.5), s.P(279, 61)], CABLE, 2.6, "2 0")
    s.tag(226, 68.6, "the orbit's feeder cable: ECR, stair B, the service core, the pad", CABLE, 10)
    for nid, strip, x, y, nm, hd, half, rng, cl, _ in NESTS:
        if strip == "l5":
            s.cone(x, y, hd, half, rng, nid, cl)
    s.poi(158, 46, 8)
    s.poi(291, 70, 1)
    s.tier(100, 45.5, "L2-L3")
    s.tier(294, 52, "L2")
    s.label(206, 45.5, "balcony line: quiet, outside, vault every screen", 10, italic=True)
    s.label(78, 80.5, "TIDY = STEWARD's bellhops reach it. MESS = someone else has been here (the Squat, the jam).", 10,
            fill="#3b6d78", italic=True)
    s.label(250, 36, "the chute of the drop frame hangs over the bridge front", 10, fill=SMALL, italic=True)

    # ---------------------------------------------------------------- L3 promenade deck (+ L4 notes)
    s = st["l3"]
    s.title("L3 PROMENADE DECK (z 6): the passengers' main street and the boat deck | L4 notes in brackets",
            "dining room - Arcade - atrium - casino - theatre; outside, the boats tell the night of the Hush")
    s.hull()
    s.box(60, 250, 42, 46, OPEN, "#8a6a3a", 1)
    s.box(60, 250, 74, 78, OPEN, "#8a6a3a", 1)
    s.box(40, 46, 46, 74, OPEN, "#8a6a3a", 1)
    s.box(46, 100, 46, 74, PAX)
    s.label(69, 70.5, "MAIN DINING ROOM", 12, weight="bold", bg=False)
    s.block(84, 46, 84, 52, 4)
    s.block(84, 56, 84, 74, 4)
    s.tag(91, 54, "folding wall, drawn", BLOCK, 10)
    s.box(94, 100, 66, 72, CREW, "#1d6b3a", 1.4)
    s.g.text(s.X(93.2), s.Y(69) + 4, "waiters' escalators (galley)", 10, "end", "bold", "#1d6b3a", True)
    s.box(112, 140, 46, 74, C["shops"])
    s.label(126, 60, "THE ARCADE", 12, weight="bold", bg=False)
    s.box(140, 176, 46, 74, PAX)
    s.box(140, 176, 42, 46, C["void"], "#2d6f95", 1)
    s.box(140, 176, 74, 78, C["void"], "#2d6f95", 1)
    s.label(158, 76, "sea bay", 10, bg=False)
    s.box(143, 173, 51, 69, "url(#hatch)", "#2d6f95", 1.2)
    s.label(158, 60, "ATRIUM (L3 ring)", 11, weight="bold")
    s.box(183, 204, 46, 74, C["casino"])
    s.label(192, 54, "CASINO", 12, weight="bold", bg=False)
    s.box(197, 204, 67, 74, "#f4dc7a", "#7a5a00", 1.6)
    s.label(200.5, 72.6, "cage", 10, bg=False)
    s.box(210, 236, 46, 74, C["theatre"])
    s.label(223, 56, "THEATRE", 12, weight="bold", bg=False)
    s.label(223, 52, "muster station D", 10, bg=False)
    s.box(236, 248, 46, 74, C["stage"], "#55606b", 1, "4 3")
    s.label(242, 60, "fly tower", 10, bg=False)
    s.box(256, 298, 47, 73, CREW, "#55606b", 1)
    s.label(274, 56, "FORECASTLE (crew): mooring deck", 11, weight="bold", bg=False)
    s.stairs("ABDEF")
    boats = {  # x: (starboard state, port state)
        92: ("jam", "gone"), 106: ("work", "work"), 120: ("gone", "gone"), 186: ("gone", "rail"),
        200: ("work", "work"), 214: ("rail", "gone")}
    for x, (sb, pt) in boats.items():
        for side, state in ((0, sb), (1, pt)):
            y0 = 37.5 if side == 0 else 79.2
            yd = 42 if side == 0 else 76.8
            s.box(x - 1.2, x + 1.2, yd, yd + 1.2, "#666", "#222", 0.8)
            if state == "work":
                s.box(x - 4.5, x + 4.5, y0, y0 + 3.3, "#f08a30", "#15994a", 2.6)
            elif state == "rail":
                s.box(x - 4.5, x + 4.5, y0 + (0.9 if side == 0 else -0.9), y0 + 3.3 + (0.9 if side == 0 else -0.9),
                      "#f08a30", BLOCK, 2.6)
            elif state == "jam":
                s.box(x - 4.5, x + 4.5, 38.0, 41.3, "#f08a30", C["extract"], 2.6, "5 3")
            else:
                s.box(x - 4.5, x + 4.5, y0, y0 + 3.3, "none", "#999", 1.2, "4 3")
    s.label(152, 35.2, "BOATS: green edge = works this raid (X2); dark edge = left at the rail that night (blocks the "
            "wing's view); dashed = gone, run as a tender and never hoisted; X5 = the jammed boat", 10, fill="#3b6d78")
    s.extract(113.5, 39, "X2", 10)
    s.g.circle(s.X(92), s.Y(39.6), 10, "#fff", C["extract"], 3, dash="4 3")
    s.g.text(s.X(92), s.Y(39.6) + 4.5, "X5", 12, "middle", "bold", C["extract"])
    s.g.text(s.X(80.5), s.Y(39.6) + 4, "X5 the jammed boat: needs PRY JAW", 10, "end", "bold", C["extract"], True)
    s.extract(207.5, 81, "X2", 10)
    s.lane(124, 44, 182, 44, "promenade: 40-58 m", -4.6)
    s.lane(47, 49, 84, 49, "38 m", 1.8)
    for nid, strip, x, y, nm, hd, half, rng, cl, _ in NESTS:
        if strip == "l3":
            s.cone(x, y, hd, half, rng, nid + " (L4)", cl)
    for (x, y, nm) in [(41.5, 54, "P1"), (41.5, 68, "P1"), (70, 76, "P4"), (84, 76, "P4"), (222, 44, "P5"),
                       (240, 44, "P5"), (296, 56, "P6"), (296, 64, "P6")]:
        s.spawn(x, y, nm)
    s.turret(199.5, 69)
    for x in (76, 232):
        s.box(x - 2, x + 2, 42.3, 43.5, "#fff", "#444", 1)
        s.box(x - 2, x + 2, 76.5, 77.7, "#fff", "#444", 1)
    s.poi(51, 70.5, 11)
    s.poi(130, 68, 5)
    s.poi(188, 48.5, 6)
    s.poi(216, 68, 7)
    s.poi(256.5, 44.5, 9)
    s.poi(270, 68, 16)
    s.tier(126, 54, "L3")
    s.tier(192, 60, "L3")
    s.tier(200.5, 77.4, "L4")
    s.tier(90, 60, "L2")

    # ---------------------------------------------------------------- L2 lobby deck
    s = st["l2"]
    s.title("L2 LOBBY DECK (z 2.4): the way aboard, and the galley behind the green doors",
            "passengers came in to starboard, stores and crew to port; the Hush queue leads from the gangway to stair D")
    s.hull()
    s.box(44, 64, 44, 76, C["sealed"], "#777", 1)
    s.label(54, 60, "aft stores (sealed)", 10, bg=False, italic=True)
    s.box(72, 104, 44, 76, CREW, "#1d6b3a", 1.6)
    s.label(86, 62, "THE GALLEY (crew)", 12, weight="bold", bg=False)
    s.label(86, 58, "hot line, cold pantry, dish pit, bakery", 10, bg=False)
    s.box(94, 100, 66, 72, "#fff", "#1d6b3a", 1.4)
    s.box(112, 138, 60, 76, PAX)
    s.label(127, 66, "MEDICAL CENTRE", 11, weight="bold", bg=False)
    s.box(112, 138, 44, 58, CREW, "#55606b", 1)
    s.label(125, 52, "guest services back office", 10, bg=False)
    s.label(125, 48.5, "security office (CCTV)", 10, bg=False)
    s.box(140, 176, 44, 76, PAX, "#55606b", 1.4)
    s.label(162, 58.5, "GRAND LOBBY", 13, weight="bold", bg=False)
    s.box(140, 176, 44, 50, "url(#hatchw)", "#2f8fb8", 1, op=0.5)
    s.label(166, 47, "awash late", 10, fill="#1f6fb2")
    s.box(150, 166, 70.6, 72.6, "#e6cf9a", "#6b5a3a", 1.4)
    s.label(158, 68.6, "purser's desk", 10, bg=False)
    s.box(150, 158, 35, 42, "#b9c0c8", "#444", 1.4)
    s.label(145, 37.5, "passenger pontoon", 10)
    s.box(150, 158, 78, 84, "#b9c0c8", "#444", 1.4)
    s.label(145, 82, "port landings", 10)
    s.box(183, 204, 44, 76, PAX)
    s.label(193, 68, "PHOTO GALLERY", 11, weight="bold", bg=False)
    s.label(193, 52, "shore excursions", 10, bg=False)
    s.box(210, 236, 44, 76, C["theatre"])
    s.label(223, 60, "THEATRE STALLS", 11, weight="bold", bg=False)
    s.box(236, 246, 48, 72, C["stage"], "#333", 1.6)
    s.label(241, 60, "stage", 10, bg=False)
    s.box(246, 256, 44, 76, CREW, "#55606b", 1)
    s.label(252, 70, "wings", 10, bg=False)
    s.stairs("ABDEF")
    s.g.line([s.P(154, 42), s.P(154, 48), s.P(149, 52), s.P(149, 64), s.P(156, 68), s.P(166, 68), s.P(172, 64),
              s.P(177, 61)], QUEUE, 3, "3 5")
    s.tag(160, 65.4, "THE HUSH QUEUE", QUEUE, 10)
    s.box(168, 174, 65, 68, "#b99ad6", QUEUE, 1.4)
    s.crew_door(177, 61)
    s.crew_door(112, 52)
    s.crew_door(104, 60)
    s.crew_door(246, 60)
    s.crew_door(154, 77.4)
    s.extract(154, 38.5, "X3")
    s.extract(154, 81, "X3")
    s.turret(163, 74.6)
    s.boss(241, 52, "B")
    s.robot(128, 55, "R3")
    s.lane(141, 52.6, 175, 52.6, "lobby floor 34 m, seen from every ring", -1.7)
    s.lane(211, 50, 235, 50, "the bowl 24 m", 1.8)
    s.poi(171, 56, 4)
    s.poi(164, 37, 10)
    s.poi(82, 49, 17)
    s.poi(134, 72, 20)
    s.tier(170, 72, "L2-L3")
    s.tier(133, 63, "L3")
    s.tier(78, 72, "L2")
    s.label(88, 80.5, "GREEN SQUARE = a CREW ONLY door (pastel on the passengers' side, grey-green and scuffed behind)", 10,
            fill="#1d6b3a")

    # ---------------------------------------------------------------- L1 crew spine (L0 engine flat under it aft)
    s = st["l1"]
    s.title("L1 THE CREW SPINE (z -3.5) over L0 ENGINE FLAT | compartments C7 (stern) to C1 (bow)",
            "the crew's street: stores forward, the galley lift aft, the laundry, the mess; the reef comes in at the bow")
    s.hull()
    s.box(210, 290, 44, 76, "url(#hatchw)", "#2f8fb8", 1, op=0.35)
    s.box(44, 64, 44, 76, C["engine"])
    s.box(64, 126, 44, 76, C["engine"])
    s.label(78, 64.6, "ENGINE ROOM A", 11, weight="bold", bg=False)
    s.label(115, 73.5, "ENGINE ROOM B", 11, weight="bold", bg=False)
    for (x0, x1, y0, y1) in [(70, 84, 46, 53), (70, 84, 67, 74)]:
        s.box(x0, x1, y0, y1, "#9fb0a8", "#44524c", 1)
    s.box(112, 124, 46, 53, "#9fb0a8", "#44524c", 1)
    s.box(126, 140, 62, 76, "#f3e6a8", "#7a6a00", 1.8)
    s.label(133, 71, "ECR", 12, weight="bold", bg=False)
    s.label(133, 67, "power switch", 10, bg=False)
    s.box(126, 138, 44, 54, CREW, "#55606b", 1)
    s.box(141, 152, 63, 76, CREW, "#55606b", 1)
    s.box(154, 175, 63, 76, CREW, "#55606b", 1)
    s.label(165, 70, "crew bar", 10, bg=False)
    s.box(141, 150, 44, 57, CREW, "#55606b", 1)
    s.box(152, 175, 44, 57, CREW, "#55606b", 1)
    s.label(164, 54.4, "crew mess", 10, bg=False)
    s.box(185, 201, 62, 72, "#c9cfdd", "#1c2a4a", 2.4)
    s.label(193, 67, "THE CITADEL", 11, weight="bold", bg=False)
    s.box(184, 208, 44, 56, CREW, "#55606b", 1)
    s.box(212, 246, 44, 56, CREW, "#55606b", 1)
    s.label(226, 53.4, "cold stores", 10, bg=False)
    s.box(232, 244, 64, 72, C["stage"], "#55606b", 1)
    s.box(256, 280, 44, 56, CREW, "#55606b", 1)
    s.label(270, 53.6, "bow thruster room", 10, bg=False)
    s.box(256, 280, 64, 74, CREW, "#55606b", 1)
    s.label(268, 69, "dry stores", 10, bg=False)
    s.box(282, 292, 54, 66, CREW, "#55606b", 1)
    s.label(287, 60, "chain", 10, bg=False)
    s.box(44, 290, 58, 62, "#ffffff", "#55606b", 1.2)
    s.label(229.5, 60, "THE SPINE (4 m): pallet lane, fire main", 10, bg=False)
    s.stairs("BDEF")
    for x in (64, 104, 140, 176, 210, 248):
        s.wt(x, 56.5, 63.5)
    for (x, nm, note) in [(52, "C7", "dry"), (84, "C6", "dry"), (122, "C5", "dry"), (158, "C4", "wading 18:00"),
                          (193, 60, "C3 wading 12:00"), (229, "C2", "over the head 18:00"),
                          (274, "C1", "over the head 12:00")]:
        if isinstance(nm, str):
            s.label(x, 84, f"{nm}: {note}", 10, fill="#1f6fb2", weight="bold")
    s.label(193, 84, "C3: wading 12:00", 10, fill="#1f6fb2", weight="bold")
    s.g.poly([s.P(260, 42), s.P(264, 47), s.P(270, 45), s.P(276, 48), s.P(279, 42.6)], "#7d8a8a", "#222", 1.6)
    s.g.line([s.P(47, 61.4), s.P(288, 61.4)], FIRE, 1.6, "10 3")
    s.g.line([s.P(133, 64), s.P(133, 66.2), s.P(110, 66.2), s.P(110, 64.4)], CABLE, 2.6)
    s.tag(120, 68.4, "feeder cable up stair B", CABLE, 10)
    s.g.line([s.P(180, 62.6), s.P(180, 64.4), s.P(186, 64.4)], QUEUE, 3, "3 5")
    s.tag(180, 75, "the queue ends at the vault door", QUEUE, 10)
    s.g.circle(s.X(242), s.Y(48), 9, "none", "#666", 2, dash="3 3")
    s.label(232, 40, "the stores pad: a dead ring, its coil taken for the funnel uplink. No extract", 10, fill="#555")
    s.robot(92, 55, "R1")
    s.crew_door(101, 72)
    s.label(101, 75.4, "stores lift", 10, fill="#1d6b3a")
    s.lane(141, 56.8, 175, 56.8, "one compartment: 34-40 m, then a door and a jog", -2.2)
    s.poi(137, 64.4, 12)
    s.poi(76, 60, 13)
    s.poi(193, 71.8, 14)
    s.poi(160, 73.5, 18)
    s.poi(250, 50, 19)
    s.tier(129, 74, "L3")
    s.tier(201, 76, "L4")
    s.tier(216, 66, "L2")
    s.label(98, 38, "THE TIDE LINE: weed and barnacles on every wall of C1-C2 at the height the water will reach", 10,
            fill="#1f6fb2", italic=True)

    for n_, strip, x, y, *_ in SMALLS:
        st[strip].small(x, y, n_)

    # ---------------------------------------------------------------- legend and lists
    y0 = tops[-1] + STRIP_H + 28
    g.rect(26, y0, 1948, 600, "#f7f6f1", "#d5d5cf", 1.2, rx=6)
    g.text(44, y0 + 30, "LEGEND", 18, "start", "bold")
    lx, ly = 44, y0 + 58

    def row(i, draw_fn, text, sub=""):
        yy = ly + i * 30
        draw_fn(lx + 14, yy - 5)
        g.text(lx + 40, yy, text, 12.5)
        if sub:
            g.text(lx + 40, yy + 13, sub, 10, fill=C["note"])

    row(0, lambda x, y: (g.circle(x, y, 11, "#fff", C["text"], 2), g.text(x, y + 5, "4", 13, "middle", "bold")),
        "Major point of interest 1-20", "1-16 as MAP.md; 17 galley, 18 crew quarter, 19 forward stores, 20 medical")
    row(1, lambda x, y: (g.circle(x, y, 10, "#fff7ef", SMALL, 2), g.text(x, y + 4.5, "7", 12, "middle", "bold", SMALL)),
        "Small point of interest 1-34", "list on the right")
    row(2, lambda x, y: g.poly([(x, y - 9), (x + 9, y), (x, y + 9), (x - 9, y)], NEST, "#3b2600", 1.6),
        "Sniper nest N1-N4 with its view cone", "a place with a story, a way up and a blind side")
    row(3, lambda x, y: g.line([(x - 12, y), (x + 12, y)], LANE, 2.2, "8 5"), "Deliberate lane, with its length",
        "the longest view a zone allows in clear weather")
    row(4, lambda x, y: g.line([(x - 12, y), (x + 12, y)], BLOCK, 5), "Blocks views",
        "the screen, sails, a folding wall, fire doors, boats at the rail")
    row(5, lambda x, y: g.rect(x - 6, y - 6, 12, 12, "#fff", "#1d6b3a", 2.4), "CREW ONLY door (the inner perimeter)",
        "grey-green floors are the crew's ship")
    row(6, lambda x, y: g.line([(x - 12, y), (x + 12, y)], QUEUE, 3, "3 5"), "The Hush queue (the abandoned road)",
        "stanchions, dropped life jackets, the bag drop")
    row(7, lambda x, y: g.line([(x - 12, y), (x + 12, y)], CABLE, 2.6), "The orbit's feeder cable",
        "from the switchboard to the helipad's receiver")
    row(8, lambda x, y: g.line([(x - 12, y), (x + 12, y)], FIRE, 1.6, "10 3"), "Fire main with hydrant stations")
    row(9, lambda x, y: g.circle(x, y, 11, C["extract"], "#fff", 2.5), "Extract X1-X4; hollow X5 (the jammed boat) needs PRY JAW")
    row(10, lambda x, y: g.poly([(x, y - 11), (x + 10, y + 8), (x - 10, y + 8)], C["spawn"], "#fff", 2),
        "Drop pods P1-P6 (unchanged)")
    row(11, lambda x, y: g.poly([(x, y - 8), (x + 8, y + 6), (x - 8, y + 6)], "#fff", C["robot"], 3),
        "Bollard turret (a PICKET): STEWARD's checkpoints")
    row(12, lambda x, y: g.rect(x - 12, y - 7, 24, 14, "url(#wtp)", "#000", 1), "Watertight door")
    row(13, lambda x, y: g.rect(x - 12, y - 7, 24, 14, "url(#hatchw)", "#2f8fb8", 1), "Floods during the raid")
    row(14, lambda x, y: (g.rect(x - 12, y - 8, 24, 16, "#e07a12", "#fff", 1.2, rx=3),
                         g.text(x, y + 4, "L3", 11, "middle", "bold", "#fff")), "Loot tier L1-L4 (unchanged)")

    cx = 420
    g.text(cx, y0 + 30, "SNIPER NESTS (four; each sees one place, never an always-open extract's way in)", 15, "start",
           "bold")
    yy = y0 + 52
    for nid, _, _, _, nm, _, _, _, _, txt in NESTS:
        if not nm:
            continue
        g.text(cx, yy, f"{nid} {nm}", 12.5, "start", "bold", "#7a4a00")
        words, line, lines = txt.split(), "", []
        for w in words:
            if len(line) + len(w) > 112:
                lines.append(line)
                line = w
            else:
                line = (line + " " + w).strip()
        lines.append(line)
        for k, ln in enumerate(lines):
            g.text(cx, yy + 16 + k * 15, ln, 11.5, fill=C["note"])
        yy += 22 + 15 * len(lines)

    g.text(cx, yy + 14, "HOW FAR YOU SEE", 15, "start", "bold")
    for k, ln in enumerate([
            "Outside. CLEAR: the layout sets it. Tower lane 86 m; ring tops 46 m; promenade 40-58 m; pool aprons 28 m.",
            "SQUALL (rain, 3-4 min, once or twice a raid, 60 s of warning on the horizon): 40 m on every open deck; rain",
            "hides footsteps outside; glass streams, so nobody sees through a window past 10 m.",
            "Inside. HOTEL light: a corridor segment or a compartment, 24-40 m. EMERGENCY light (PUMPS, BEAM): 22 m.",
            "FLOODED and dark (the water has reached the lamps): 10 m, and the breach's green glow.",
            "No spot on the ship sees more than one of its rooms; no nest sees a second point of interest."]):
        g.text(cx, yy + 34 + k * 15, ln, 11.5, fill=C["note"])
    yy += 34 + 6 * 15 + 22
    g.text(cx, yy, "WHAT THE GROUNDING DID", 15, "start", "bold")
    for k, ln in enumerate([
            "The reef is in the bow (34). Everything loose slid to starboard: heaps along the low walls are the cover.",
            "The hull racked: L6-L7 doors jammed (why they are sealed), the starboard sea bay cracked (19), one fire",
            "door on L5 warped (7). The port anchor ran out (18). The pools emptied down the starboard side."]):
        g.text(cx, yy + 18 + k * 15, ln, 11.5, fill=C["note"])
    yy += 18 + 3 * 15 + 22
    g.text(cx, yy, "WHAT GOES", 15, "start", "bold")
    for k, ln in enumerate([
            "The 12 promenade lockers at even spacing; the 14 pool planters and 3 sun-deck planters dotted about; the 3",
            "lone crates on the Spine and the engine room's; the 6 evenly parked housekeeping carts; the lone luggage",
            "pile; the 120 m top-deck lane; the pale sand rectangles under the water; the funnel and tower as plain boxes."]):
        g.text(cx, yy + 18 + k * 15, ln, 11.5, fill=C["note"])

    sx = 1130
    g.text(sx, y0 + 30, "SMALL POINTS OF INTEREST (one per corridor segment or 30-40 m of deck; a third stay plain)", 15,
           "start", "bold")
    half = (len(SMALLS) + 1) // 2
    for i, (n_, _, _, _, name, deck, *_r) in enumerate(SMALLS):
        col, r = divmod(i, half)
        g.text(sx + col * 420, y0 + 56 + r * 19, f"{n_}  {name}  ({deck})", 12)
    g.text(sx, y0 + 56 + half * 19 + 22, "SCALE", 13, "start", "bold")
    bx, by = sx, y0 + 56 + half * 19 + 36
    for i in range(5):
        g.rect(bx + i * 10 * S, by, 10 * S, 8, "#1d2329" if i % 2 == 0 else "#fff", "#1d2329", 1)
    for i in range(6):
        g.text(bx + i * 10 * S, by + 24, str(i * 10), 11, "middle")
    g.text(bx + 50 * S + 14, by + 24, "m", 11)
    g.text(sx, by + 60, "The built ship is mirrored port to starboard, as a real ship is. What breaks the mirror is "
           "what happened:", 11.5, fill=C["note"])
    g.text(sx, by + 75, "the list (heaps on the low side), the boats (which left), the salvors (port quarter, the cage), "
           "the stowaways (the high side).", 11.5, fill=C["note"])

    svg = os.path.join(OUT, "story_plan.svg")
    g.save(svg)
    png = os.path.join(OUT, "story_plan.png")
    render_png(svg, png, 2000, H)
    return png, H


def before_after(plan_png):
    from PIL import Image, ImageDraw, ImageFont
    cap = os.path.join(ROOT, "art", "mocks", "maps", "opaline")
    bird = Image.open(os.path.join(cap, "capture", "pass3", "bird.png")).convert("RGB")
    block = Image.open(os.path.join(cap, "blockout.png")).convert("RGB")
    plan = Image.open(plan_png).convert("RGB")
    lw = 1500
    bird = bird.resize((lw, round(bird.height * lw / bird.width)), Image.LANCZOS)
    block = block.resize((lw, round(block.height * lw / block.width)), Image.LANCZOS)
    head = 70
    lh = bird.height + 12 + block.height
    ph = lh
    plan = plan.resize((round(plan.width * ph / plan.height), ph), Image.LANCZOS)
    W = lw + 24 + plan.width + 48
    img = Image.new("RGB", (W, head + lh + 24), "#fbfaf6")
    d = ImageDraw.Draw(img)
    try:
        f = ImageFont.truetype("segoeuib.ttf", 26)
        f2 = ImageFont.truetype("segoeui.ttf", 17)
    except OSError:
        f = f2 = ImageFont.load_default()
    d.text((24, 10), "TODAY: the capture (bird) and the built decks (blockout)", font=f, fill="#1d2329")
    d.text((24, 44), "evenly spaced lockers and planters, plain boxes for the funnel and the tower, no crew ship, a "
           "120 m lane along the top", font=f2, fill="#4a5560")
    d.text((lw + 48, 10), "THE STORY LAYOUT (proposal)", font=f, fill="#1d2329")
    d.text((lw + 48, 44), "same decks and rooms; every object has a reason", font=f2, fill="#4a5560")
    img.paste(bird, (24, head))
    img.paste(block, (24, head + bird.height + 12))
    img.paste(plan, (lw + 48, head))
    out = os.path.join(OUT, "story_before_after.png")
    img.save(out, optimize=True)
    return out, img.size


if __name__ == "__main__":
    if "--table" in sys.argv:
        table()
    else:
        p, h = draw()
        print("story_plan", p, h)
        print("before_after", before_after(p))
