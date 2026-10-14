"""The halo core, its socket glyph source and the key fob (DIRECTION_LOG 41).

  "C:/Program Files/Blender Foundation/Blender 5.2/blender.exe" -b --factory-startup -P assets/items/src/build_halo_keys.py

- HALO CORE (`halo_core`, 1 x 1, stackable): the one halo loot item. Dragged onto a body slot (HEAD, TORSO, ARMS,
  LEGS: eight core sockets each), every core adds shield to that part and every two raise its tier. In the halo's
  language (art/HALO_SHIELD_SPEC.md): a glowing hexagonal crystal (the hex shards) in a gyroscope cage of two thin
  rings (the halo ring) on a bone collar. It carries no tier colour: the tier comes from how many cores a part holds,
  so the crystal glows a neutral pale energy cyan.
- The core socket (glyph source only, kept in the art folder): a hexagonal socket plate. render_icons.py draws it
  straight on, empty and with a core's crystal seated, as ui/items/core_socket_empty.png and core_socket_full.png.
- KEY FOB (every `loot.ron` key): a graphite access fob with a teal chip stripe and an amber button, a steel key blade
  and a ring; lying flat.
Writes game/assets/models/items/halo/halo_core.glb, game/assets/models/items/keys/key_fob.glb,
assets/items/halo/core_socket.glb, core_socket_full.glb and assets/items/halo/halo_keys.blend.
"""
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import items_lib as L  # noqa: E402


def crystal(n, R, h, z0, swatch="core_glow"):
    """A hexagonal crystal standing on Z: a hex prism with pointed ends."""
    tip = R * 1.1
    prof = [(0, 0), (R * 0.5, tip * 0.45), (R, tip), (R, tip + h), (R * 0.5, tip + h + tip * 0.55), (0, 2 * tip + h)]
    return L.lathe(n, prof, loc=(0, 0, z0), steps=6, swatch=swatch, sm=5)


def halo_core():
    n = "HALO_core"
    parts = [
        L.cyl(n + "_collar", 0.020, 0.008, loc=(0, 0, 0.004), verts=12, swatch="bone", bev=0.0015),
        L.cyl(n + "_foot", 0.016, 0.006, loc=(0, 0, 0.011), verts=12, swatch="graphite"),
        crystal(n + "_crystal", 0.0115, 0.026, 0.012),
        # the gyroscope cage: a level ring and a tilted ring, held by two graphite posts
        L.torus(n + "_ring_a", 0.024, 0.0022, loc=(0, 0, 0.037), major=24, minor=6, swatch="ice_glow"),
        L.torus(n + "_ring_b", 0.022, 0.0020, loc=(0, 0, 0.037), rot=(62, 0, 25), major=24, minor=6,
                swatch="graphite"),
        L.box(n + "_post_a", (0.003, 0.003, 0.026), loc=(0.024, 0, 0.024), swatch="graphite"),
        L.box(n + "_post_b", (0.003, 0.003, 0.026), loc=(-0.024, 0, 0.024), swatch="graphite"),
        L.box(n + "_pip", (0.006, 0.006, 0.006), loc=(0, -0.0245, 0.037), rot=(45, 0, 0), swatch="white_glow"),
    ]
    return L.finish(n, parts)


def core_socket(full):
    n = "HALO_socket_full" if full else "HALO_socket"
    parts = [
        L.prism(n + "_plate", L.hexagon(0.030, 0), 0.008, loc=(0, 0, 0.004), swatch="graphite", bev=0.0015),
        L.ngon_ring(n + "_rim", 0.026, 0.020, 0.004, sides=6, loc=(0, 0, 0.0095), swatch="slate", turn=0),
        L.ngon_ring(n + "_glow", 0.0205, 0.0185, 0.002, sides=6, loc=(0, 0, 0.0085), swatch="ice_glow", turn=0),
        L.prism(n + "_floor", L.hexagon(0.0195, 0), 0.002, loc=(0, 0, 0.0075), swatch="rubber"),
    ]
    if full:
        parts.append(crystal(n + "_crystal", 0.0125, 0.004, 0.006))
    return L.finish(n, parts)


def key_fob():
    n = "KEY_fob"
    t = 0.013
    parts = [
        L.prism(n + "_body", L.rounded_rect(0.034, 0.056, 0.012), t, loc=(0, 0, t / 2), swatch="graphite",
                bev=0.003, seg=2),
        L.box(n + "_chip", (0.022, 0.026, 0.002), loc=(0, 0.004, t + 0.0003), swatch="teal_glow"),
        L.cyl(n + "_button", 0.0055, 0.003, loc=(0, -0.017, t + 0.0008), verts=12, swatch="amber"),
        # the steel blade out of the front (-Y) with a cut edge
        L.box(n + "_blade", (0.010, 0.042, 0.0035), loc=(0.0015, -0.049, t / 2), swatch="steel", bev=0.0008),
        L.box(n + "_cut_a", (0.004, 0.006, 0.0036), loc=(-0.0045, -0.040, t / 2), swatch="steel"),
        L.box(n + "_cut_b", (0.004, 0.005, 0.0036), loc=(-0.0045, -0.056, t / 2), swatch="steel"),
        # the ring through a lug at the back (+Y)
        L.box(n + "_lug", (0.012, 0.010, 0.006), loc=(0, 0.031, t / 2), swatch="graphite", bev=0.0015),
        L.torus(n + "_ring", 0.013, 0.0016, loc=(0, 0.046, t / 2 - 0.001), major=20, minor=6, swatch="steel"),
    ]
    return L.finish(n, parts)


def main():
    L.reset()
    jobs = (
        (halo_core, os.path.join(L.GAME_MODELS, "halo", "halo_core.glb"), "halo_core"),
        (lambda: core_socket(False), os.path.join(L.SRC_BLENDS, "halo", "core_socket.glb"), "core_socket"),
        (lambda: core_socket(True), os.path.join(L.SRC_BLENDS, "halo", "core_socket_full.glb"), "core_socket_full"),
        (key_fob, os.path.join(L.GAME_MODELS, "keys", "key_fob.glb"), "key_fob"),
    )
    for build, path, name in jobs:
        root, _m = build()
        L.export_glb(root, path)
        col = L.collection(name)
        for o in [root] + list(root.children_recursive):
            for c in list(o.users_collection):
                c.objects.unlink(o)
            col.objects.link(o)
    L.save_blend(os.path.join(L.SRC_BLENDS, "halo", "halo_keys.blend"))


if __name__ == "__main__":
    main()
