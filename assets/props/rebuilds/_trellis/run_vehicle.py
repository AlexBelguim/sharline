"""Run the vehicle set's process_vehicle.py unchanged, optionally without its four-corner tyre check (2026-10-11).

  blender -b --factory-startup -P assets/props/rebuilds/_trellis/run_vehicle.py -- <the process_vehicle.py arguments>

With VEH_NO_TYRE_SHIFT=1 the tyre check reports its corners but never moves the model, so the lowest point stays on
Z = 0. Use it for a model whose wheels are not at the four corners (the caravan: axles in the middle, a jockey wheel at
the drawbar), after ground_fix.py has levelled its underside.
"""
import os
import runpy
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[4]
VEH = ROOT / "assets/props/vehicles/_trellis"
sys.path.insert(0, str(VEH))
if os.environ.get("VEH_NO_TYRE_SHIFT"):
    import check_tyres

    _contact = check_tyres.tyre_contact

    def tyre_contact(verts, polys):
        z, corners = _contact(verts, polys)
        print("run_vehicle: tyre check corners", corners, "median", z, "(not applied: VEH_NO_TYRE_SHIFT)")
        return 0.0, corners
    check_tyres.tyre_contact = tyre_contact
runpy.run_path(str(VEH / "process_vehicle.py"), run_name="__main__")
