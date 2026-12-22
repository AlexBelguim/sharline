"""The SKITTER's painted marks: panel lines, fasteners and stencils on its drum and plates (`marks`).

    python assets/machines/skitter_sheets.py        (needs numpy, scipy and Pillow; writes skitter_sheets/*.png)
"""
import math
from pathlib import Path

from marks import FADED, View

OUT = Path(__file__).resolve().parent / "skitter_sheets"
# name: (face, u range, v range, within = (axis, lo, hi) on the absolute coordinate)
VIEWS = {
    "top": ("top", (-0.20, 0.20), (-0.20, 0.20), (0, 0.0, 0.25)),
    "side": ("side", (-0.20, 0.20), (0.15, 0.45), (0, 0.0, 0.25)),
    "side_l": ("side_l", (-0.20, 0.20), (0.15, 0.45), (0, 0.0, 0.25)),
}


def main():
    t = View(OUT, VIEWS, "top")
    for i in range(6):
        a = math.radians(60 * i + 30)
        at = lambda r, d, a=a: (r * math.cos(a + d), 1.1 * r * math.sin(a + d))  # noqa: E731
        t.line(at(0.074, -0.34), at(0.092, -0.20), at(0.092, 0.20), at(0.074, 0.34), w=0.0010)
        t.dots(at(0.066, -0.30), at(0.066, 0.30), at(0.104, -0.36), at(0.104, 0.36), r=0.0024)
    t.write(-0.088, 0.046, "S-14", 0.012)
    t.save()
    for nm in ("side", "side_l"):  # (front, z), the drum round z 0.30
        s = View(OUT, VIEWS, nm, nm == "side_l")
        for f in (-0.100, -0.060, 0.060, 0.100):
            s.line((f, 0.278), (f * 0.86, 0.236), w=0.0010)
        s.dots((-0.080, 0.262), (-0.042, 0.262), (0.042, 0.262), (0.080, 0.262), r=0.0022)
        s.write(0.0, 0.262, "DANGER", 0.0090, FADED)
        s.save()


if __name__ == "__main__":
    main()
