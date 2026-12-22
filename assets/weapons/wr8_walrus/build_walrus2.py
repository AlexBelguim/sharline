"""WR-8 WALRUS, full rework (DIRECTION_LOG 84): build_walrus.py's geometry with real brass and steel fasteners and a
finned barrel inside the shroud, finished with baked wear, engravings and markings (round5/r5rework.py, gunlib).

  python walrus_sheets.py
  sh ../gunlib/blender_run.sh build_walrus2.py [--part=base,tube_5,...] [--no-pictures] [--dry]
"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "round5"))
import r5rework as W  # noqa: E402
from r5rework import G, L, R  # noqa: E402

T = os.path.join(HERE, "textures")
G.RECIPES["Hull"] = G.RECIPES["Yellow"]          # the 8 gauge shells have yellow hulls


def sheets(key):
    return G.Sheets(left=f"{T}/sheet_left.png", right=f"{T}/sheet_right.png", top=f"{T}/sheet_top.png",
                    box=(-0.62, 0.33, -0.14, 0.13), top_box=(-0.20, 0.03, -0.03, 0.03), top_from=0.122)


def wrap(ns):
    M, RW, BZ, SH = ns["M"], ns["RCV_HW"], ns["BZ"], ns["SH_HW"]
    steel, brass = M("gunmetal"), M("brass")
    old = {k: ns[k] for k in ("build_receiver", "build_belly", "build_barrel", "build_pump", "build_stock")}

    def receiver():
        ex = [W.screw(brass, RW, y, z, sx, 0.0036, 0.0018) for sx in (1, -1)
              for y, z in ((-0.190, 0.106 - 0.004), (-0.190, 0.040), (0.046, 0.090), (0.046, 0.040))]
        return W.add(old["build_receiver"](), ex)

    def belly():
        ex = [W.screw(brass, RW + 0.0012, y, z, sx, 0.0038, 0.0022) for sx in (1, -1)
              for y, z in ((-0.030, 0.010), (0.042, 0.012), (-0.188, 0.008))]
        return W.add(old["build_belly"](), ex)

    def barrel():
        objs, sc = old["build_barrel"]()
        b, sh, collar, brake, band = objs[:5]
        W.add(b, W.fins(steel, -0.4900, -0.2250, 0.0200, BZ, 0.0100, 0.0030))
        W.add(brake, [W.screw(steel, 0.0300, -0.5435, BZ + z, sx, 0.0024, 0.0016) for sx in (1, -1)
                      for z in (0.0180, -0.0200)])
        W.add(collar, [W.screw(steel, SH + 0.0030, -0.2100, BZ + z, sx, 0.0028, 0.0016) for sx in (1, -1)
                       for z in (0.0150, -0.0150)])
        W.add(band, [W.screw(steel, 0.0215, -0.5310, 0.0440, sx, 0.0028, 0.0016) for sx in (1, -1)])
        return objs, sc

    def pump():
        pm, kids, uc = old["build_pump"]()
        y0, y1 = ns["PUMP"]
        ex = [W.screw(steel, ns["PUMP_HW"], y0 + 0.0180, z, sx, 0.0028, 0.0014) for sx in (1, -1) for z in (0.0300, -0.0040)]
        return W.add(pm, ex), kids, uc

    def stock(col):
        st, kids = old["build_stock"](col)
        y0, z = ns["STOCK_SOCKET"][1], ns["STOCK_SOCKET"][2]
        ex = [W.screw(brass, 0.0190, y0 + y, z + zz, sx, 0.0030, 0.0016) for sx in (1, -1)
              for y, zz in ((0.0600, 0.0020), (0.1720, 0.0020), (0.1740, -0.0780))]
        return W.add(st, ex), kids
    ns.update(build_receiver=receiver, build_belly=belly, build_barrel=barrel, build_pump=pump, build_stock=stock)


SHOTS = [("walrus_left", (1.10, -0.70, 0.32), (0, -0.140, 0.010), 42),
         ("walrus_right", (-1.05, -0.02, 0.28), (0, -0.140, 0.005), 44),
         ("walrus_fp", (0.080, 0.36, 0.25), (0.0, -0.18, 0.05), 58),
         ("walrus_close", (0.36, -0.08, 0.14), (0, -0.085, 0.045), 42)]
W.run(os.path.join(HERE, "build_walrus.py"), sheets, wrap, SHOTS, hide=("tube_7",))
