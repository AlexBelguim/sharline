"""BK-12 BISON, full rework (DIRECTION_LOG 84): build_bison.py's geometry with real fasteners, sling loops and steel
plates, finished with baked wear, oiled walnut grain, engravings and markings (round5/r5rework.py, gunlib).

  python bison_sheets.py
  sh ../gunlib/blender_run.sh build_bison2.py [--part=base,tube_6,...] [--no-pictures] [--dry]
"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "round5"))
import r5rework as W  # noqa: E402
from r5rework import G, L, R  # noqa: E402

T = os.path.join(HERE, "textures")


def sheets(key):
    return G.Sheets(left=f"{T}/sheet_left.png", right=f"{T}/sheet_right.png", top=f"{T}/sheet_top.png",
                    box=(-0.72, 0.26, -0.13, 0.12), top_box=(-0.20, 0.03, -0.03, 0.03), top_from=0.106)


def wrap(ns):
    M, RW, LW, BZ, TZ = ns["M"], ns["RCV_HW"], ns["LO_HW"], ns["BZ"], ns["TZ"]
    steel, brass = M("gunmetal"), M("brass_trim")
    old = {k: ns[k] for k in ("build_upper", "build_lower", "build_wrist", "build_barrel", "build_grip", "build_pump")}

    def upper():
        ex = []
        for sx in (1, -1):
            ex += [W.screw(steel, RW, y, 0.034, sx, 0.0030) for y in (-0.176, 0.034)]
            ex.append(W.screw(steel, RW, -0.1880, 0.0560, sx, 0.0022, 0.0012))
        return W.add(old["build_upper"](), ex)

    def lower():
        ex = [W.screw(steel, LW, y, z, sx, 0.0028, 0.0018) for sx in (1, -1)
              for y, z in ((-0.030, 0.008), (0.040, 0.016), (-0.180, 0.012))]
        return W.add(old["build_lower"](), ex)

    def wrist():
        ex = [W.screw(brass, 0.0195, 0.0720, 0.0300, sx, 0.0030) for sx in (1, -1)]
        for sx in (1, -1):                # a steel band where the wrist grips the stock tube
            ex.append(W.plate(steel, [(0.1080, 0.0300), (0.1150, 0.0300), (0.1150, 0.0560), (0.1080, 0.0560)],
                              0.0185, 0.0206, sx))
        return W.add(old["build_wrist"](), ex)

    def grip():
        out = old["build_grip"]()
        ex = []
        for sx in (1, -1):                # brass medallion under the thumb
            d = L.lathe_y("_md", [(0, -0.002), (0.0056, -0.002), (0.0056, 0.0004), (0.0050, 0.0009), (0.0042, 0.0009),
                                  (0.0040, 0.0005), (0, 0.0005)], 0.0, 1, steps=20, mat=brass)
            L.finish(d, bevel=0, smooth_angle=35, uv=False)
            L.rotate(d, "Z", -90 if sx > 0 else 90)
            L.move(d, (sx * 0.0158, 0.0050, -0.0080))
            ex.append(d)
        return [W.add(out[0], ex)] + out[1:]

    def barrel():
        objs, sc, rz = old["build_barrel"]()
        b, hs, band = objs[0], objs[1], objs[2]
        W.add(hs, [W.screw(steel, 0.0180, y, BZ, sx, 0.0022, 0.0014) for sx in (1, -1) for y in (-0.3925, -0.2030)])
        W.add(band, [W.screw(steel, 0.0175, -0.6460, z, sx, 0.0026, 0.0016) for sx in (1, -1) for z in (0.0640, 0.0140)])
        rings = []
        for y in (-0.6260, -0.4060):      # clamping rings either side of the bare barrel
            r = L.lathe_y("_rg", [(0, 0), (0.0142, 0), (0.0142, 0.0050), (0, 0.0050)], y, 1, c=(0, BZ), steps=24,
                          mat=steel)
            L.finish(r, bevel=0.0006, segs=1, uv=False)
            rings.append(r)
        W.add(b, rings)
        return objs, sc, rz

    def pump():
        pm, kids, uc = old["build_pump"]()
        y0, y1 = ns["PUMP"]
        ex = [W.screw(brass, 0.0215, y, TZ - 0.0040, sx, 0.0030, 0.0014) for sx in (1, -1)
              for y in (y0 + 0.0080, y1 - 0.0080)]
        return W.add(pm, ex), kids, uc
    ns.update(build_upper=upper, build_lower=lower, build_wrist=wrist, build_grip=grip, build_barrel=barrel,
              build_pump=pump)


SHOTS = [("bison_left", (1.20, -0.75, 0.30), (0, -0.215, 0.02), 40),
         ("bison_right", (-1.15, -0.02, 0.26), (0, -0.215, 0.015), 42),
         ("bison_fp", (0.080, 0.33, 0.22), (0.0, -0.18, 0.04), 58),
         ("bison_close", (0.33, -0.05, 0.12), (0, -0.075, 0.035), 42),
         ("bison_pump", (0.35, -0.55, 0.14), (0, -0.42, 0.035), 42)]
W.run(os.path.join(HERE, "build_bison.py"), sheets, wrap, SHOTS, hide=("tube_8",), weights={"HeatShield": 0.9})
