"""Catalog prop `duffel_bag` (containers): a soft lying barrel duffel, rebuilt 2026-10-11 from a TRELLIS.2 base.

  blender -b --factory-startup -P assets/props/containers/duffel_bag/build_duffel_bag.py -- <full.glb> <work dir>

The audit (art/props_audit) found the old procedural duffel read as a pot with a lid. This one is a TRELLIS.2 model
of an original Krea2 concept (assets/props/containers/_trellis/gen_inputs.py, pick in _trellis/inputs/), processed by
_trellis/bag_common.py: real size, exterior cull, game budget, CPU rebake, then its zipped top panel cut off and
hinged on its back edge as OPEN_LID_Flap (axis X, exported 25 deg open: the zip half open, the bag-flap loot rule), a
lined cavity with LOOT_SLOT_0 on its floor, and fabric COL_Bag_End / COL_Bag_Side / COL_Flap volumes under the old
names. It lies along X; the front faces -Y.
"""
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "_trellis"))
import bag_common as B  # noqa: E402

argv = sys.argv[sys.argv.index("--") + 1:]
FULL, WORK = argv[0], argv[1]
P = dict(yaw=float(argv[2]) if len(argv) > 2 else 0.0)

B.build_bag("duffel_bag", FULL, WORK, yaw=P["yaw"], fit_axis=0, fit_m=.68, target=820, z_cut_frac=.87, ajar=25, band=False,
            cavity_depth_frac=.70, source_note="duffel, Krea2 seed pick in _trellis/inputs",
            input_png="assets/props/containers/_trellis/inputs/PICK_duffel_bag.png")
