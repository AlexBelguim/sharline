"""The sidearms' full rework (DIRECTION_LOG 84): build_pistol.py's geometry with real fasteners, finished with baked
wear, engravings and markings (round5/r5rework.py, gunlib).

  python pistol_sheets.py
  sh ../gunlib/blender_run.sh build_pistol2.py --gun=mastiff|wren [--part=base,mag_7,...] [--no-pictures] [--dry]
"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "round5"))
import r5rework as W  # noqa: E402
from r5rework import G, L, R  # noqa: E402

GUN = R.FLAG.get("--gun", "mastiff")
T = os.path.join(HERE, "..", {"mastiff": "hc50_mastiff", "wren": "fp57_wren"}[GUN], "textures")
G.RECIPES["Brass"] = dict(G.RECIPES["Brass"], wear=0.4)
G.RECIPES["White"] = dict(G.RECIPES["White"], wear=0.36)          # its thin walls would bake half bare


def sheets(key):
    if "mag" in key:
        return None
    return G.Sheets(left=f"{T}/sheet_left.png", right=f"{T}/sheet_right.png", box=(-0.27, 0.09, -0.15, 0.08))


def wrap(ns):
    M, S = ns["M"], ns["SPEC"]
    old = {k: ns[k] for k in ("build_frame", "build_grip")}
    pin = M("brass_trim") if GUN == "mastiff" else M("gunmetal")

    def frame():
        out, sc, rz = old["build_frame"]()
        r, h = (0.0026, 0.0016) if GUN == "mastiff" else (0.0021, 0.0012)
        ex = [W.screw(pin, S["frame_hw"], y, z, sx, r, h) for sx in (1, -1) for y, z in ((-0.030, 0.006), (0.030, 0.008))]
        return [W.add(out[0], ex)] + out[1:], sc, rz

    def grip():
        g = old["build_grip"]()
        if GUN != "mastiff":
            return g
        ex = [W.screw(pin, S["grip_hw"] - 0.0008, y, z, sx, 0.0036, 0.0020) for sx in (1, -1)
              for y, z in ((0.022, -0.030), (0.034, -0.084))]
        return W.add(g, ex)
    ns.update(build_frame=frame, build_grip=grip)


SHOTS = [(f"{GUN}_left", (0.42, -0.24, 0.12), (0, -0.07, -0.02), 42),
         (f"{GUN}_right", (-0.42, -0.10, 0.10), (0, -0.07, -0.02), 42),
         (f"{GUN}_fp", (0.050, 0.30, 0.13), (0.0, -0.06, 0.01), 45)]
W.run(os.path.join(HERE, "build_pistol.py"), sheets, wrap, SHOTS, hide=("mag_9", "mag_30"), tag=GUN,
      sizes={f"{GUN}_base": 2048}, weights={"Barrel": 0.8})
