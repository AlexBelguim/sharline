"""The quick access upgrades (inventory.ron `rigs`, worn in the RIG port): data storage cartridges. Headless Blender 5.2:

  "C:/Program Files/Blender Foundation/Blender 5.2/blender.exe" -b --factory-startup -P assets/items/src/build_caches.py

A cache is a white shell with gold contacts along its foot, a lit edge in the colour of what it is best at, and one
real port for everything it holds, so its numbers can be read off it: a tall slot a magazine, a red vial cap a heal,
an olive hexagon a throwable, and a drawer a storage cell. The numbers here copy inventory.ron.

It stands on its contacts, its face toward -X (the icon camera), its long side along Y. Writes
game/assets/models/items/gear/<id>.glb and assets/items/gear/caches.blend.
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import items_lib as L  # noqa: E402

# id: (width, height) in metres, magazines, heals, throwables, storage (columns, rows), the lit edge, its paint
CACHES = {
    "rig_sling": ((0.20, 0.20), 3, 3, 2, (1, 2), "white_glow", "slate"),
    "rig_patrol": ((0.27, 0.18), 4, 4, 3, (2, 2), "teal_glow", "teal"),
    "rig_medic": ((0.22, 0.22), 3, 6, 2, (2, 2), "red_glow", "red"),
    "rig_breach": ((0.22, 0.22), 4, 2, 6, (1, 2), "gas_glow", "olive_light"),
    "rig_courier": ((0.27, 0.18), 2, 2, 2, (4, 2), "ice_glow", "ice"),
    "rig_assault": ((0.26, 0.26), 6, 5, 3, (0, 0), "amber_glow", "amber"),
}
D = 0.060  # how deep the shell is
FOOT = 0.016


def cache(cid):
    (w, h), mags, heals, throws, (cols, rows), glow, paint = CACHES[cid]
    n = "GEAR_" + cid
    z0, mid = FOOT, FOOT + h / 2
    f = -D / 2  # the face
    parts = [
        L.prism(n + "_shell", L.rounded_rect(w, h, 0.022), D, axis="X", loc=(0, 0, mid), swatch="ivory", bev=0.003, seg=2),
        L.prism(n + "_rim", L.rounded_rect(w + 0.008, h + 0.008, 0.025), 0.016, axis="X", loc=(0.012, 0, mid),
                swatch="graphite", bev=0.002),
        L.prism(n + "_face", L.rounded_rect(w - 0.026, h - 0.026, 0.012), 0.006, axis="X", loc=(f - 0.001, 0, mid),
                swatch="graphite", bev=0.0015),
        # the back: a cooling plate
        L.box(n + "_back", (0.010, w * 0.70, h * 0.66), loc=(-f + 0.003, 0, mid), swatch="gunmetal", bev=0.003),
        # the contacts it plugs in with
        L.box(n + "_plug", (D * 0.62, w * 0.72, FOOT), loc=(0, 0, FOOT / 2), swatch="graphite", bev=0.002),
        # the lit edge along its top, and the grip over it
        L.box(n + "_edge", (0.012, w * 0.58, 0.006), loc=(f + 0.012, 0, z0 + h + 0.001), swatch=glow, bev=0.001),
        L.box(n + "_grip", (0.016, w * 0.34, 0.010), loc=(0.012, 0, z0 + h + 0.018), swatch=paint, bev=0.003),
    ]
    for s in (-1, 1):
        parts.append(L.box(f"{n}_grip_{s}", (0.014, 0.010, 0.022), loc=(0.012, s * w * 0.155, z0 + h + 0.008),
                           swatch=paint, bev=0.002))
        parts.append(L.box(f"{n}_side_{s}", (D * 0.55, 0.008, h * 0.46), loc=(0.002, s * (w / 2 + 0.002), mid),
                           swatch=paint, bev=0.0025))
        for t in (-1, 1):
            parts.append(L.cyl(f"{n}_bolt_{s}_{t}", 0.0045, 0.004, loc=(f - 0.001, s * (w / 2 - 0.0085), mid + t * (h / 2 - 0.0085)),
                               rot=(0, 90, 0), verts=6, swatch="steel"))
    pins = int(w * 0.66 / 0.011)
    for i in range(pins):
        parts.append(L.box(f"{n}_pin_{i}", (D * 0.64, 0.005, FOOT * 0.62), loc=(0, (i - (pins - 1) / 2) * 0.011, FOOT * 0.36),
                           swatch="brass"))
    for i in range(6):
        parts.append(L.box(f"{n}_fin_{i}", (0.012, w * 0.62, 0.004), loc=(-f + 0.009, 0, mid + (i - 2.5) * h * 0.09), swatch="steel"))

    # The face, in two halves: magazines over, then heals and throwables; the drawers at the right of the magazines.
    # (The camera looks along +X, so the picture's left is +Y.)
    iw, ih = w - 0.044, h - 0.044
    top, foot = mid + ih / 2, mid - ih / 2
    small = min(ih * 0.36, iw / (heals + throws) * 0.98)
    tall = ih - small - 0.012
    store = min(tall / 2 * cols, iw * 0.62) if cols else 0.0
    room = iw - (store + 0.010 if cols else 0)
    step = room / mags
    left = iw / 2
    for i in range(mags):
        y, mz = left - step * (i + 0.5), top - tall / 2
        mw = min(step * 0.80, tall * 0.46)
        parts += [
            L.box(f"{n}_slot_{i}", (0.004, mw, tall * 0.96), loc=(f - 0.005, y, mz), swatch="slate", bev=0.0012),
            L.box(f"{n}_mag_{i}", (0.008, mw * 0.70, tall * 0.74), loc=(f - 0.007, y, mz - tall * 0.05), swatch="bone", bev=0.002),
            L.box(f"{n}_window_{i}", (0.004, mw * 0.16, tall * 0.42), loc=(f - 0.0105, y, mz - tall * 0.06), swatch="rubber"),
            L.box(f"{n}_lamp_{i}", (0.004, mw * 0.5, 0.0035), loc=(f - 0.0075, y, mz + tall * 0.41), swatch=glow),
        ]
    if cols:
        cw, ch = store / cols, tall / rows
        for c in range(cols):
            for r in range(rows):
                y = -left + store - cw * (c + 0.5)
                z = top - ch * (r + 0.5)
                parts += [
                    L.box(f"{n}_drawer_{c}_{r}", (0.008, cw * 0.88, ch * 0.90), loc=(f - 0.006, y, z), swatch="steel", bev=0.002),
                    L.box(f"{n}_pull_{c}_{r}", (0.006, cw * 0.42, ch * 0.12), loc=(f - 0.011, y, z + ch * 0.18), swatch=paint, bev=0.001),
                ]
    pitch = iw / (heals + throws)
    z = foot + small / 2
    for i in range(heals + throws):
        y, r = left - pitch * (i + 0.5), small * 0.42
        if i < heals:
            parts += [
                L.cyl(f"{n}_heal_{i}", r, 0.008, loc=(f - 0.006, y, z), rot=(0, 90, 0), verts=20, swatch="steel", bev=0.0012),
                L.cyl(f"{n}_vial_{i}", r * 0.74, 0.010, loc=(f - 0.009, y, z), rot=(0, 90, 0), verts=20, swatch="red", bev=0.0015),
                L.cyl(f"{n}_tip_{i}", r * 0.30, 0.006, loc=(f - 0.014, y, z), rot=(0, 90, 0), verts=12, swatch="ivory"),
            ]
        else:
            parts += [
                L.prism(f"{n}_throw_{i}", L.hexagon(r * 1.06, 0), 0.008, axis="X", loc=(f - 0.006, y, z), swatch="gunmetal", bev=0.001),
                L.prism(f"{n}_can_{i}", L.hexagon(r * 0.78, 0), 0.010, axis="X", loc=(f - 0.009, y, z), swatch="olive_light", bev=0.0015),
                L.torus(f"{n}_ring_{i}", r * 0.34, r * 0.09, loc=(f - 0.015, y, z), rot=(0, 90, 0), major=14, minor=6, swatch="yellow"),
            ]
    return L.finish(n, parts)


def main():
    L.reset()
    for i, cid in enumerate(CACHES):
        root, _m = cache(cid)
        L.export_glb(root, os.path.join(L.GAME_MODELS, "gear", cid + ".glb"))
        col = L.collection(cid)
        for o in [root] + list(root.children_recursive):
            for c in list(o.users_collection):
                c.objects.unlink(o)
            col.objects.link(o)
        root.location.y = i * 0.4
    L.save_blend(os.path.join(L.SRC_BLENDS, "gear", "caches.blend"))


if __name__ == "__main__":
    main()
