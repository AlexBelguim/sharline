"""DM-4 HERON, full rework (DIRECTION_LOG 84): build_heron.py's geometry with real fasteners, a clamped gas block and
steel plates, finished with baked wear, engravings and markings (round5/r5rework.py, gunlib).

  python heron_sheets.py
  sh ../gunlib/blender_run.sh build_heron2.py [--part=base,mag_10,...] [--no-pictures] [--dry]
"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "round5"))
import r5rework as W  # noqa: E402
from r5rework import G, L, R  # noqa: E402

T = os.path.join(HERE, "textures")


def sheets(key):
    if "mag" in key:
        cap = key.split("_")[-1]
        return G.Sheets(left=f"{T}/sheet_mag_{cap}_left.png", right=f"{T}/sheet_mag_{cap}_right.png",
                        box=(-0.21, -0.07, -0.18, 0.02))
    return G.Sheets(left=f"{T}/sheet_left.png", right=f"{T}/sheet_right.png", top=f"{T}/sheet_top.png",
                    box=(-0.79, 0.35, -0.18, 0.10), top_box=(-0.34, 0.05, -0.03, 0.03), top_from=0.088)


def wrap(ns):
    M, HW, BZ = ns["M"], ns["HG_HW"], ns["BZ"]
    steel = M("gunmetal")
    old = {k: ns[k] for k in ("build_handguard", "build_lower", "build_barrel", "build_hinge", "build_upper",
                              "stock_std", "stock_cheek")}

    def handguard():
        ex = []
        for sx in (1, -1):
            ex += [W.screw(steel, HW, -0.1830, z, sx, 0.0028) for z in (0.0445, 0.0645)]
            ex.append(W.plate(steel, L.round_poly([(-0.5450, 0.0400), (-0.5360, 0.0400), (-0.5330, 0.0440),
                                                   (-0.5330, 0.0600), (-0.5360, 0.0640), (-0.5450, 0.0640)], 0.001, 2),
                              HW - 0.0010, HW + 0.0012, sx))
        return W.add(old["build_handguard"](), ex)

    def barrel():
        gas = L.lathe_y("_gas", [(0, 0), (0.0136, 0), (0.0148, 0.0012), (0.0148, 0.0225), (0.0136, 0.0237), (0, 0.0237)],
                        -0.6130, 1, c=(0, BZ), steps=8, mat=M("charcoal"))
        L.finish(gas, bevel=0.0006, segs=1, uv=False)
        ex = [gas]
        for sx in (1, -1):
            ex += [W.screw(steel, 0.0136, y, BZ, sx, 0.0020, 0.0012) for y in (-0.6075, -0.5950)]
        for y in (-0.5640, -0.5560):
            r = L.lathe_y("_rg", [(0, 0), (0.0122, 0), (0.0122, 0.0040), (0, 0.0040)], y, 1, c=(0, BZ), steps=20, mat=steel)
            L.finish(r, bevel=0.0005, segs=1, uv=False)
            ex.append(r)
        return W.add(old["build_barrel"](), ex)

    def lower():
        ex = []
        for sx in (1, -1):
            ex += [W.screw(steel, 0.0178, y, z, sx, 0.0026, 0.0020) for y, z in ((-0.030, 0.010), (0.024, 0.016),
                                                                               (-0.160, 0.020))]
        return W.add(old["build_lower"](), ex)

    def hinge():
        ex = [W.screw(steel, 0.0170, 0.0540, z, sx, 0.0024) for sx in (1, -1) for z in (0.0430, 0.0650)]
        return W.add(old["build_hinge"](), ex)

    def std(col):
        st, kids = old["stock_std"](col)
        y0 = ns["STOCK_SOCKET"][1]
        ex = []
        for sx in (1, -1):
            # bolted steel gusset where the lower beam meets the butt upright
            ex.append(W.plate(M("charcoal"), L.round_poly([(y0 + 0.1960, BZ - 0.0400), (y0 + 0.2060, BZ - 0.0400),
                                                           (y0 + 0.2060, BZ - 0.0300), (y0 + 0.1500, BZ - 0.0300),
                                                           (y0 + 0.1500, BZ - 0.0400)], 0.001, 2),
                              0.0120, 0.0142, sx))
            ex += [W.screw(steel, 0.0138, y0 + y, BZ - 0.0350, sx, 0.0020, 0.0012) for y in (0.1580, 0.1960)]
        return W.add(st, ex), kids

    def cheek(col):
        st, kids = old["stock_cheek"](col)
        y0 = ns["STOCK_SOCKET"][1]
        ex = [W.screw(steel, 0.0160, y0 + y, BZ + z, sx, 0.0026) for sx in (1, -1) for y, z in ((0.0220, 0.0040),
                                                                                         (0.0640, -0.0820))]
        return W.add(st, ex), kids
    ns.update(build_handguard=handguard, build_barrel=barrel, build_lower=lower, build_hinge=hinge, stock_std=std,
              stock_cheek=cheek)


SHOTS = [("heron_left", (1.30, -0.80, 0.34), (0, -0.215, 0.005), 40),
         ("heron_right", (-1.25, 0.02, 0.28), (0, -0.215, 0.0), 42),
         ("heron_fp", (0.080, 0.36, 0.22), (0.0, -0.20, 0.03), 58),
         ("heron_close", (0.33, -0.02, 0.12), (0, -0.085, 0.025), 42)]
W.run(os.path.join(HERE, "build_heron.py"), sheets, wrap, SHOTS, hide=("mag_20", "stock_cheek"),
      weights={"Upper": 1.15, "Lower": 1.15})
