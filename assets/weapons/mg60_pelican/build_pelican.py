"""MG-60 PELICAN: builds pelican_shape.py and bakes its wear, engravings and markings (round5/r5rework.py, gunlib).

  python pelican_sheets.py
  sh ../gunlib/blender_run.sh build_pelican.py [--part=base,box_200,stock_std] [--no-pictures] [--dry]
"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "round5"))
import r5rework as W  # noqa: E402
from r5rework import G, R  # noqa: E402

T = os.path.join(HERE, "textures")
# the dockers' own yellow: enamel chipped down to dark steel
G.RECIPES["Yellow"] = dict(G.RECIPES["Signal"], base=(0.62, 0.32, 0.022), wear=0.9)
os.makedirs(os.path.join(R.GAME_MODELS, "pelican"), exist_ok=True)


def sheets(key):
    return G.Sheets(left=f"{T}/sheet_left.png", right=f"{T}/sheet_right.png", box=(-0.85, 0.36, -0.17, 0.17))


SHOTS = [("pelican_left", (1.35, -0.72, 0.34), (0, -0.300, 0.010), 58),
         ("pelican_right", (-1.35, -0.72, 0.34), (0, -0.300, 0.010), 58),
         ("pelican_close", (-0.42, -0.40, 0.20), (-0.010, -0.140, 0.030), 44),
         ("pelican_close_left", (0.40, -0.12, 0.16), (0, -0.090, 0.040), 46)]
W.run(os.path.join(HERE, "pelican_shape.py"), sheets, lambda ns: None, SHOTS)
