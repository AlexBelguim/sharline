"""HX-9 HORNET, full rework (DIRECTION_LOG 84): build_hornet.py's geometry with real fasteners, a finned barrel collar
and steel plates, finished with baked wear, engravings and markings (round5/r5rework.py, gunlib).

  python hornet_sheets.py
  sh ../gunlib/blender_run.sh build_hornet2.py [--part=base,mag_30,...] [--no-pictures] [--dry]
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
                        box=(-0.13, -0.07, -0.25, 0.03))
    return G.Sheets(left=f"{T}/sheet_left.png", right=f"{T}/sheet_right.png", top=f"{T}/sheet_top.png",
                    box=(-0.28, 0.24, -0.12, 0.10), top_box=(-0.22, 0.07, -0.03, 0.03), top_from=0.086)


def wrap(ns):
    M, UW, BZ = ns["M"], ns["UP_HW"], ns["BZ"]
    steel, dark = M("gunmetal"), M("charcoal")
    old = {k: ns[k] for k in ("build_upper", "build_lower", "build_rear", "build_barrel")}

    def upper():
        ex = []
        for sx in (1, -1):
            ex += [W.screw(steel, UW, y, z, sx, 0.0026) for y, z in ((-0.1390, 0.0330), (-0.1390, 0.0660))]
            ex.append(W.screw(steel, UW, 0.0655, 0.0340, sx, 0.0026))
            # steel nose bumper
            ex.append(W.plate(dark, L.round_poly([(-0.2195, 0.0600), (-0.2130, 0.0600), (-0.2130, 0.0730),
                                                  (-0.2160, 0.0760), (-0.2195, 0.0725)], 0.0008, 2),
                              UW - 0.0010, UW + 0.0010, sx))
        return W.add(old["build_upper"](), ex)

    def lower():
        ex = []
        for sx in (1, -1):
            ex += [W.screw(steel, 0.0205, y, z, sx, 0.0026, 0.0018) for y, z in ((-0.030, 0.008), (0.050, 0.010),
                                                                               (-0.100, 0.012))]
            # a steel lip round the mouth of the magazine well
            ex.append(W.plate(dark, [(-0.1265, -0.0640), (-0.0665, -0.0640), (-0.0665, -0.0605), (-0.1265, -0.0605)],
                              0.0195, 0.0216, sx))
        return W.add(old["build_lower"](), ex)

    def rear():
        out = old["build_rear"]()
        ex = [W.screw(steel, 0.0215, 0.0960, z, sx, 0.0024) for sx in (1, -1) for z in (0.0300, 0.0620)]
        return [W.add(out[0], ex)] + out[1:]

    def barrel():
        ex = W.fins(steel, -0.2430, -0.2270, 0.0118, BZ, 0.0050, 0.0022)
        return W.add(old["build_barrel"](), ex)
    ns.update(build_upper=upper, build_lower=lower, build_rear=rear, build_barrel=barrel)


SHOTS = [("hornet_left", (0.75, -0.42, 0.22), (0, -0.02, 0.0), 40),
         ("hornet_right", (-0.72, -0.10, 0.18), (0, -0.02, -0.005), 42),
         ("hornet_fp", (0.075, 0.33, 0.20), (0.0, -0.10, 0.03), 58),
         ("hornet_close", (0.27, -0.10, 0.09), (0, -0.075, 0.015), 42)]
W.run(os.path.join(HERE, "build_hornet.py"), sheets, wrap, SHOTS, hide=("mag_45",), weights={"Barrel": 1.0})
