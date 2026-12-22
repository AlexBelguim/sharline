"""LF-3 LANTERNFISH, full rework (DIRECTION_LOG 84): build_lanternfish.py's geometry with real fasteners, power
cables and steel plates, finished with baked wear, engravings and markings (round5/r5rework.py, gunlib). The glowing
parts keep their own LANTERN_glow material, which the game lights from the heat.

  python lanternfish_sheets.py
  sh ../gunlib/blender_run.sh build_lanternfish2.py [--part=base,cell_std,...] [--no-pictures] [--dry]
"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "round5"))
import r5rework as W  # noqa: E402
from r5rework import G, L, R  # noqa: E402

T = os.path.join(HERE, "textures")


def sheets(key):
    if "cell" in key:
        k = key.replace("LANTERN_", "")
        return G.Sheets(left=f"{T}/sheet_{k}_left.png", right=f"{T}/sheet_{k}_right.png", box=(-0.32, -0.08, -0.06, 0.02))
    return G.Sheets(left=f"{T}/sheet_left.png", right=f"{T}/sheet_right.png", top=f"{T}/sheet_top.png",
                    box=(-0.67, 0.34, -0.13, 0.11), top_box=(-0.20, 0.02, -0.03, 0.03), top_from=0.103)


def wrap(ns):
    M, RW, HW = ns["M"], ns["RCV_HW"], ns["HG_HW"]
    steel, dark = M("gunmetal"), M("charcoal")
    old = {k: ns[k] for k in ("build_receiver", "build_handguard", "build_lantern", "build_stock", "build_cell_well")}

    def receiver():
        out = old["build_receiver"]()
        ex = []
        for sx in (1, -1):
            ex += [W.screw(steel, RW, y, z, sx, 0.0028, 0.0018) for y, z in ((-0.030, 0.010), (0.040, 0.018),
                                                                          (-0.186, 0.016))]
            ex += [W.screw(steel, RW - 0.0016, y, z, sx, 0.0018, 0.0012) for y, z in ((-0.1640, 0.0420), (-0.0230, 0.0720))]
        return [W.add(out[0], ex)] + out[1:]

    def handguard():
        out, uc, sc, rz = old["build_handguard"]()
        ex = []
        for sx in (1, -1):
            # the power cables from the receiver to the coil: two bends clear of the hand
            for z, d in ((0.0290, 0.0), (0.0240, 0.0045)):
                x = sx * (HW + 0.0034)
                ex += W.hose(M("rubber"), [(sx * (RW + 0.0010), -0.1920 + d, z - 0.0010), (x + sx * 0.0040, -0.2100, z),
                                           (x, -0.2300 - d, z + 0.0015), (sx * (HW - 0.0005), -0.2440 - d, z + 0.0010)],
                             0.0019, steel)
            ex.append(W.screw(steel, HW, -0.3400, 0.0125, sx, 0.0024))
        return [W.add(out[0], ex)] + out[1:], uc, sc, rz

    def lantern():
        out = old["build_lantern"]()
        ro = ns["LENS_RING_R"][0] * 0.924
        ex = []
        for sx in (1, -1):
            ex += [W.screw(steel, ro, y, ns["BZ"], sx, 0.0026, 0.0016) for y in (ns["CAGE"][0] + 0.0060,
                                                                               ns["CAGE"][1] - 0.0065)]
        return [W.add(out[0], ex)] + out[1:]

    def stock(col):
        st, kids = old["build_stock"](col)
        y0, z = ns["STOCK_SOCKET"][1], ns["STOCK_SOCKET"][2]
        ex = []
        for sx in (1, -1):
            ex.append(W.plate(dark, L.round_poly([(y0 + 0.0020, z - 0.0260), (y0 + 0.0080, z - 0.0260),
                                                  (y0 + 0.0080, z + 0.0220), (y0 + 0.0020, z + 0.0220)], 0.001, 2),
                              0.0140, 0.0162, sx))
        return W.add(st, ex), kids
    ns.update(build_receiver=receiver, build_handguard=handguard, build_lantern=lantern, build_stock=stock)


SHOTS = [("lanternfish_left", (1.15, -0.75, 0.32), (0, -0.165, 0.005), 42),
         ("lanternfish_right", (-1.10, -0.02, 0.26), (0, -0.165, 0.0), 44),
         ("lanternfish_fp", (0.080, 0.36, 0.23), (0.0, -0.18, 0.04), 58),
         ("lanternfish_close", (0.33, -0.10, 0.12), (0, -0.105, 0.030), 42)]
W.run(os.path.join(HERE, "build_lanternfish.py"), sheets, wrap, SHOTS, hide=("cell_hc",),
      weights={"Lens": 0.15, "LensHousing": 0.9, "Coil": 0.1, "Stack": 0.15, "Fins": 0.6})
