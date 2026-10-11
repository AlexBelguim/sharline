"""Catalog prop `backpack` (containers): a soft top-loading backpack, rebuilt 2026-10-11 from a TRELLIS.2 base.

  blender -b --factory-startup -P assets/props/containers/backpack/build_backpack.py -- <full.glb> <work dir>

The audit (art/props_audit) found the old procedural backpack read as a tub with a lid. This one is a TRELLIS.2 model
of an original Krea2 concept (assets/props/containers/_trellis/gen_inputs.py, pick in _trellis/inputs/), processed by
_trellis/bag_common.py: real size, exterior cull, game budget, CPU rebake, then its top lid cut off and hinged on its
back edge as OPEN_LID_Flap (axis X, exported 30 deg open: the bag-flap loot rule), a lined cavity with LOOT_SLOT_0 on
its floor, and fabric COL_Bag_End / COL_Bag_Side / COL_Flap volumes under the old names. Front faces -Y.
"""
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "_trellis"))
import bag_common as B  # noqa: E402

argv = sys.argv[sys.argv.index("--") + 1:]
FULL, WORK = argv[0], argv[1]
P = dict(yaw=float(argv[2]) if len(argv) > 2 else 0.0)

B.build_bag("backpack", FULL, WORK, yaw=P["yaw"], fit_axis=2, fit_m=.50, target=880, z_cut_frac=.80, ajar=30, back_keep=.10,
            cavity_depth_frac=.72, source_note="backpack, Krea2 seed pick in _trellis/inputs",
            input_png="assets/props/containers/_trellis/inputs/PICK_backpack.png")
