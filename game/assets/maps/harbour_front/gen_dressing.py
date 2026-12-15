#!/usr/bin/env python3
"""HARBOUR FRONT's dressing files (game/assets/maps/harbour_front/dressing/*.ron), written from the tables below.

The map's own geometry (the port's buildings, their rooms and what stands in them) is code
(`crates/maps/harbour_front/sim/src/layout/`); what comes from the shared map kit is here: the town's houses, cars,
the coach, the ship's boats, bicycles, boards and the small things people dropped. Run it from anywhere:
`python gen_dressing.py`, then `cargo test -p vetf_map_harbour_front dressing`. Design frame: x east, y north, z up,
metres; yaw 0 = east, counter-clockwise. Edit the tables here, not the .ron files.
"""
import os

MAPS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
TERRACE, SQUARE, DECK = 1.8, 3.6, 12.0  # the town's two levels, the ship's deck


def val(v):
    if isinstance(v, bool):
        return "true" if v else "false"
    if isinstance(v, str):
        return '"%s"' % v
    if isinstance(v, (list, tuple)):
        ends = "[]" if isinstance(v, list) else "()"
        return ends[0] + ", ".join(val(x) for x in v) + ends[1]
    return ("%.3f" % v).rstrip("0").rstrip(".") if isinstance(v, float) else str(v)


class Doc:
    ids = set()

    def __init__(self, name, about, map="harbour_front"):
        self.name, self.about, self.map, self.lines = name, about, map, []

    def note(self, text):
        self.lines.append("        // " + text)

    def piece(self, id, kit, x, y, size, yaw=0, z=0.0, **settings):
        assert id not in Doc.ids, id
        Doc.ids.add(id)
        s = '        (id: "%s", kit: "%s", position: %s, dimensions_m: %s, yaw_deg: %s' % (
            id, kit, val([float(x), float(y), float(z)]), val([float(v) for v in size]), val(yaw % 360))
        if settings:
            s += ", settings: {%s}" % ", ".join('"%s": %s' % (k, val(v)) for k, v in settings.items())
        self.lines.append(s + "),")

    def write(self):
        out = ["// HARBOUR FRONT's dressing: %s" % self.about,
               "// Written by ../gen_dressing.py: edit that, not this file.", "(", "    schema: 2,",
               '    map_id: "%s",' % self.map, "    pieces: ["] + self.lines + ["    ],", ")"]
        folder = os.path.join(MAPS, self.map, "dressing")
        os.makedirs(folder, exist_ok=True)
        with open(os.path.join(folder, self.name + ".ron"), "w", encoding="utf-8", newline="\n") as fh:
            fh.write("\n".join(out) + "\n")


CAR = (4.3, 1.8, 1.45)
BIKE = (1.8, 0.5, 1.05)


def town():
    d = Doc("town", "the Town Steps: three houses on the square, what their people left")

    def house(id, x0, x1, colour, openings, **more):
        # its front wall on the square's back line, its box the walls
        d.piece(id, "building_shell", (x0 + x1) / 2, -87.0, (x1 - x0, 8.0, more.pop("h", 5.6)), 0, SQUARE,
                footprint="walls", floors=1, floor_h_m=3.2, door_side="n", stairs=False, vary=0.0, colour=colour,
                openings=openings, **more)

    d.note("the cafe: its shop front on the square")
    house("cafe", 38.0, 48.0, "coral", [("n", 2.2, 0, "door", 1.3, 2.3, 0.0), ("n", 5.8, 0, "shop", 3.6, 2.2, 0.5),
                                        ("w", 4.0, 0, "window", 1.6, 1.2, 1.0), ("e", 5.4, 0, "window", 1.2, 1.2, 1.0)],
          use="shop", style="render", roof="pitched", chimneys=1)
    d.note("a docker's family house")
    house("home", 49.4, 59.0, "cream", [("n", 5.0, 0, "door", 1.2, 2.2, 0.0), ("n", 2.2, 0, "window", 1.8, 1.3, 0.9),
                                        ("n", 7.6, 0, "window", 1.8, 1.3, 0.9), ("w", 5.2, 0, "window", 1.2, 1.2, 1.0),
                                        ("e", 5.2, 0, "window", 1.2, 1.2, 1.0)],
          use="house", style="render", roof="hipped", porch="none", chimneys=1, h=6.0)
    d.note("the chandler's: rope, lamps and oilskins for the boats")
    house("chandler", 60.4, 70.4, "teal", [("n", 7.6, 0, "door", 1.4, 2.3, 0.0), ("n", 3.4, 0, "shop", 4.2, 2.2, 0.5),
                                           ("w", 5.2, 0, "window", 1.2, 1.2, 1.0)],
          use="shop", style="plank", roof="pitched", h=5.4)
    d.note("on the square and the terraces")
    d.piece("town_board", "notice_board", 55.4, -75.0, (1.6, 0.5, 2.0), 180, SQUARE)
    d.piece("town_bags_1", "luggage_pile", 53.4, -81.6, (1.6, 1.1, 0.7), 20, SQUARE, count=9, spill=0.4)
    d.piece("town_bags_2", "luggage_pile", 68.6, -81.8, (1.2, 1.0, 0.5), 80, SQUARE, count=6, spill=0.3)
    d.piece("town_cart", "handcart", 64.4, -79.2, (1.9, 1.0, 0.9), 35, SQUARE, load=True)
    d.piece("town_bike_1", "bicycle", 48.7, -81.6, BIKE, 90, SQUARE, colour=1)
    d.piece("town_bike_2", "bicycle", 59.7, -81.4, BIKE, 60, SQUARE, colour=2, lying=True)
    d.piece("town_bike_3", "bicycle", 70.6, -63.4, BIKE, 90, TERRACE, colour=0)
    d.piece("town_cart_2", "handcart", 45.0, -70.2, (1.9, 1.0, 0.9), 200, TERRACE, load=False)
    for i, (x, y, yaw, z, fallen) in enumerate([
            (38.9, -81.0, 70, SQUARE, False), (40.0, -80.6, 160, SQUARE, False), (46.2, -81.2, 200, SQUARE, True),
            (62.6, -69.8, 30, TERRACE, False), (61.4, -71.2, 130, TERRACE, True)]):
        d.piece("town_chair_%d" % i, "camp_chair", x, y, (0.6, 0.6, 0.85), yaw, z, colour=i % 4, fallen=fallen)
    d.piece("steps_board", "sign_board", 58.6, -58.8, (2.4, 0.3, 2.4), 180, kind="map_board")
    return d


def staff():
    d = Doc("staff", "the staff district: the cars nobody came back to, the last shift's coach")
    d.note("the west bays (x 131.6 to 136.6, 2.7 m apart), then the east ones")
    west = [(-44.15, 0, "sedan", 0), (-38.75, 180, "hatch", 3), (-33.35, 0, "sedan", 4), (-27.95, 180, "hatch", 1)]
    east = [(-41.45, 180, "sedan", 2), (-38.75, 0, "sedan", 5), (-30.65, 180, "hatch", 0), (-25.25, 0, "sedan", 1)]
    for side, x, rows in (("w", 134.5, west), ("e", 160.1, east)):
        for i, (y, yaw, kind, colour) in enumerate(rows):
            more = {}
            if (side, i) == ("e", 0):
                more = {"doors_open": True}
            if (side, i) == ("e", 2):
                more = {"wrecked": True}
            d.piece("car_%s%d" % (side, i), "car", x, y, CAR, yaw, kind=kind, colour=colour, **more)
    d.note("the coach that came for the last shift, and the bags that never went in")
    d.piece("shift_coach", "truck", 149.8, -38.6, (12.0, 2.5, 3.2), 93, kind="coach", colour=2)
    d.piece("shift_bags_1", "luggage_pile", 147.2, -34.4, (2.0, 1.2, 0.7), 90, count=12, spill=0.5)
    d.piece("shift_bags_2", "luggage_pile", 147.0, -41.6, (1.2, 1.0, 0.5), 30, count=6, spill=0.4)
    d.piece("shift_hat_1", "hard_hat", 146.2, -36.8, (0.3, 0.24, 0.15), 40, colour=1)
    d.piece("shift_hat_2", "hard_hat", 145.4, -37.9, (0.3, 0.24, 0.15), 200, colour=0, upturned=True)
    d.piece("shift_board", "notice_board", 107.0, -28.4, (1.6, 0.5, 2.0), 90)
    d.piece("staff_map", "sign_board", 129.0, -22.6, (2.4, 0.3, 2.4), 150, kind="map_board")
    for i, (x, lying) in enumerate([(110.4, False), (111.2, False), (112.0, False), (114.4, True)]):
        d.piece("staff_bike_%d" % i, "bicycle", x, -37.4, BIKE, 90 if not lying else 20, colour=i, lying=lying)
    d.piece("kitchen_cart", "handcart", 117.2, -39.6, (1.9, 1.0, 0.9), 10, load=True)
    d.piece("sub_cans", "jerrycan_row", 156.6, -57.4, (1.0, 0.4, 0.5), 90, count=4)
    d.piece("sub_hat", "hard_hat", 155.6, -53.6, (0.3, 0.24, 0.15), 90, colour=2, upturned=True)
    return d


def ship():
    d = Doc("ship", "the Sanderling: her boats, one of them gone down on one fall")
    d.piece("boat_stbd", "lifeboat", 131.8, 66.6, (7.0, 2.4, 1.6), 0, DECK, tarp=True, hang="stowed")
    d.piece("boat_port", "lifeboat", 131.8, 93.4, (7.0, 2.4, 1.6), 180, DECK, tarp=False, hang="one_fall")
    d.piece("ship_bags", "luggage_pile", 126.0, 91.6, (1.2, 1.0, 0.5), 10, DECK, count=7, spill=0.5)
    d.piece("ship_hat_1", "hard_hat", 138.6, 91.0, (0.3, 0.24, 0.15), 120, DECK, colour=0)
    d.piece("ship_hat_2", "hard_hat", 197.4, 78.4, (0.3, 0.24, 0.15), 30, DECK, colour=1, upturned=True)
    d.piece("ship_cans", "jerrycan_row", 186.8, 78.2, (1.0, 0.4, 0.5), 0, DECK, count=5)
    d.piece("ship_chair", "camp_chair", 203.2, 81.6, (0.6, 0.6, 0.85), 200, DECK, colour=2)
    return d


def yard():
    d = Doc("yard", "the yards: the Backreach's leftovers, the boards at the depots' doors, small things")
    d.piece("back_scrap", "scrap_heap", 225.6, 36.0, (4.0, 3.0, 1.4), 90)
    d.piece("back_pipe_1", "pipe_run", 203.0, 41.0, (6.0, 0.6, 0.8), 0, paint="fuel", valve=True)
    d.piece("back_pipe_2", "pipe_run", 209.2, 41.0, (6.0, 0.6, 0.8), 0, paint="fuel")
    d.piece("back_call", "call_post", 197.2, 22.6, (0.3, 0.3, 2.4), 90)
    d.piece("back_barrow", "wheelbarrow", 213.2, 33.8, (1.5, 0.65, 0.7), 130, load="sand")
    d.piece("back_cans", "jerrycan_row", 172.0, 29.0, (1.0, 0.4, 0.5), 0, count=6)
    d.piece("back_hat_1", "hard_hat", 198.4, 33.2, (0.3, 0.24, 0.15), 10, colour=1)
    d.piece("back_hat_2", "hard_hat", 214.0, 15.6, (0.3, 0.24, 0.15), 70, colour=0)
    d.piece("back_chair_1", "camp_chair", 219.6, 19.4, (0.6, 0.6, 0.85), 100, colour=1)
    d.piece("back_chair_2", "camp_chair", 221.0, 19.2, (0.6, 0.6, 0.85), 70, colour=3)
    d.piece("back_board", "notice_board", 214.4, 16.8, (1.6, 0.5, 2.0), 90)
    d.piece("lane_chair", "camp_chair", 254.4, 36.0, (0.6, 0.6, 0.85), 200, colour=0)
    return d


def raid():
    """The beam pads out (data/new_maps/harbour_front_raid.ron): the zone is the pad's middle."""
    d = Doc("raid", "the raid's four beam pads")
    for n, x, y, yaw, z in [("x1", 22.0, 58.0, 270, 0.0), ("x2", 195.0, 36.8, 90, 0.0), ("x3", 91.0, -30.0, 90, 0.0),
                            ("x4", 274.0, 49.0, 0, -4.2)]:
        d.piece("pad_" + n, "beam_pad", x, y, (4.725, 4.0, 2.8), yaw, z)
    return d


def sections():
    """What closes each deathmatch section (data/new_maps/harbour_front_sections.ron): a chained gate in every gap of
    its fences, site fence on blocks either side of a truck lane. Each goes on top of the port's own dressing."""
    out = []

    def doc(id, about):
        out.append(Doc("edge", about, "harbour_front_" + id))
        return out[-1], id

    def shut(d, n, x, y, length, yaw=0, z=0.0, h=2.4):
        # a real gate where there is room for its leaves, else a plain span
        more = dict(gate="swing", gate_m=min(length - 1.0, 6.0), chained=True) if length >= 4.0 else {}
        d[0].piece("%s_gate_%s" % (d[1], n), "fence_chain_link", x, y, (length, 0.2, h), yaw, z, **more)

    def site(d, n, x, y, length, yaw=0, z=0.0):
        d[0].piece("%s_site_%s" % (d[1], n), "fence_chain_link", x, y, (length, 0.2, 2.2), yaw, z, on_blocks=True)

    def port_gates(d):  # Harbour Yard's two gates on the street
        shut(d, "west", 11.0, -0.15, 6.0)
        shut(d, "east", 94.0, -0.15, 6.0)

    def block_gates(d):  # and its two on the block
        shut(d, "mid", 105.15, 25.0, 6.0, 90)
        shut(d, "quay", 105.15, 53.0, 6.0, 90)

    def back_gates(d):  # between the truck road and the Backreach
        shut(d, "road_1", 165.15, 17.0, 8.0, 90)
        shut(d, "road_2", 165.15, 36.0, 15.8, 90)

    d = doc("yard", "the Container Yard's four gates, shut")
    port_gates(d)
    block_gates(d)
    # across the two rows where one team's spawns would look down at the other's
    for n, x, y, colour in [("west", 44.0, 39.0, 2), ("east", 61.0, 39.0, 5), ("mid", 52.5, 47.0, 1)]:
        d[0].piece("yard_box_" + n, "container", x, y, (6.06, 2.44, 2.59), 90, colour=colour)
    d = doc("customs", "the Customs Court: the yard's gates, the town steps and the street's east end shut")
    port_gates(d)
    shut(d, "steps", 53.0, -60.3, 8.0)
    shut(d, "strip", 105.15, -54.0, 7.0, 90)
    shut(d, "canteen", 105.15, -21.0, 6.0, 90)
    site(d, "verge", 105.15, -14.6, 6.6, 90)
    d = doc("ship", "the Sanderling: her gangways and the crane's walkway shut off")
    shut(d, "gangway", 156.75, 64.8, 3.4, 0, DECK)
    shut(d, "stores", 181.25, 64.8, 3.4, 0, DECK)
    shut(d, "crane", 209.8, 65.2, 2.6, 0, DECK)
    d = doc("cranes", "the Crane District: the block's gates, the street and the apron's east half shut off")
    block_gates(d)
    back_gates(d)
    site(d, "street_1", 108.4, -0.15, 6.0)
    site(d, "street_2", 148.2, -0.15, 8.0)
    site(d, "apron_1", 190.15, 46.0, 3.6, 90)
    shut(d, "back_1", 171.6, 43.85, 12.8)
    shut(d, "gangway", 133.0, 62.15, 4.0)
    d = doc("freight", "the Freight Terminal: the Backreach's lanes and Berth 0's fence shut")
    back_gates(d)
    shut(d, "apron_1", 171.6, 43.85, 12.8)
    shut(d, "apron_2", 197.4, 43.85, 14.8)
    shut(d, "apron_3", 230.5, 43.85, 11.0)
    shut(d, "apron_4", 251.5, 43.85, 9.0)
    shut(d, "berth", 256.15, 48.75, 5.5, 90)
    return out


if __name__ == "__main__":
    for doc in [town(), staff(), ship(), yard(), raid()] + sections():
        doc.write()
        print(doc.map, doc.name, sum(not t.strip().startswith("//") for t in doc.lines))
