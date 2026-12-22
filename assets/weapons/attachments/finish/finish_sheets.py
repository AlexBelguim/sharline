"""Drawn side and top sheets of the stocks, muzzles, grips and tactical parts: engravings, rings, seams and marks
(run with system Python). finish_attachments.py lays them on the parts."""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "textures")
HEAVY = "BarlowCondensed-ExtraBold.ttf"
MAKER = "QUIET WATER"          # the muzzle devices' maker
# id: (y0, y1, v0, v1) in metres, a little past the part
BOX = {
    "supp_556": (-0.18, 0.01, -0.03, 0.03), "supp_9mm": (-0.16, 0.01, -0.03, 0.03),
    "supp_12g": (-0.21, 0.01, -0.03, 0.03), "supp_338": (-0.24, 0.01, -0.03, 0.03),
    "supp_50": (-0.15, 0.01, -0.03, 0.03), "supp_57": (-0.13, 0.01, -0.03, 0.03),
    "comp_556_t1": (-0.05, 0.01, -0.02, 0.02), "comp_556_t2": (-0.06, 0.01, -0.02, 0.02),
    "comp_556_t3": (-0.08, 0.01, -0.02, 0.02), "comp_9mm_t1": (-0.05, 0.01, -0.02, 0.02),
    "comp_9mm_t2": (-0.06, 0.01, -0.02, 0.02), "comp_9mm_t3": (-0.08, 0.01, -0.02, 0.02),
    "choke_tight": (-0.05, 0.01, -0.02, 0.02), "choke_wide": (-0.05, 0.01, -0.02, 0.02),
    "stock_tube_t1": (-0.11, 0.09, -0.12, 0.05), "stock_tube_t2": (-0.11, 0.09, -0.12, 0.05),
    "stock_tube_t3": (-0.11, 0.09, -0.12, 0.05),
    "grip_t1": (-0.03, 0.03, -0.11, 0.01), "grip_t2": (-0.03, 0.03, -0.11, 0.01),
    "grip_t3": (-0.05, 0.03, -0.11, 0.01), "grip_vertical": (-0.05, 0.04, -0.12, 0.01),
    "grip_angled": (-0.06, 0.06, -0.07, 0.01), "grip_stub": (-0.03, 0.03, -0.05, 0.01),
    "bipod": (-0.04, 0.04, -0.29, 0.01), "flashlight_R": (-0.07, 0.07, -0.05, 0.05),
    "laser_R": (-0.05, 0.04, -0.05, 0.05), "shield_front": (-0.05, 0.04, -0.11, 0.17),
    "ugl_launcher": (-0.12, 0.15, -0.18, 0.02),
}
SUPP = {"supp_556": ("QW-5", "CAL 5.56"), "supp_9mm": ("QW-9", "CAL 9 MM"), "supp_12g": ("QW-12", "GAUGE 12"),
        "supp_338": ("QW-8", "CAL .338"), "supp_50": ("QW-50", "CAL .50"), "supp_57": ("QW-57", "CAL 5.7")}


def suppressor(s, pid, text):
    y0, y1 = BOX[pid][0] + 0.010, -0.002
    if pid == "supp_12g":
        y1 = -0.018
    for y in (y0 + 0.012, y0 + 0.0135, y1 - 0.026):          # weld and wrench rings
        s.groove([(y, -0.03), (y, 0.03)], 0.0006, -0.0003)
    if text:
        name, cal = SUPP[pid]
        mid = (y0 + y1) / 2
        s.text(mid, 0.0022, name, 0.0056, -0.0003, 190, HEAVY, "mm", spacing=0.0003)
        s.text(mid, -0.0040, f"{MAKER}  {cal}", 0.0022, -0.0002, 160, anchor="mm", spacing=0.0001)


def comp(s, pid, text):
    s.groove([(-0.0075, -0.02), (-0.0075, 0.02)], 0.0005, -0.00026)


def choke(s, pid, text):
    s.groove([(-0.0080, -0.02), (-0.0080, 0.02)], 0.0005, -0.00026)


def stock(s, pid, text):
    if not text:
        return
    t = pid[-1]
    for y in (-0.080, -0.062, -0.044, -0.026):               # the tube's length marks
        s.groove([(y, 0.004), (y, 0.009)], 0.0006, -0.0003)
    s.text(0.020, 0.012, {"1": "UTILITY", "2": "FIELD", "3": "PRECISION"}[t], 0.0040, -0.00026, 180, HEAVY, "mm",
           spacing=0.0002)
    s.text(0.020, 0.006, "TUBE STOCK / LOCK BEFORE FIRING", 0.0016, -0.00016, 140, anchor="mm")
    s.screw(0.046, 0.010, 0.0019)
    s.screw(0.046, -0.070, 0.0019)
    s.groove([(0.0480, -0.090), (0.0480, 0.020)], 0.0005, -0.0002)


def grip(s, pid, text):
    if not text:
        return
    if pid in ("grip_t1", "grip_t2"):                        # the others' slots leave no flat for it
        s.text(0.0, -0.0040, "FORE GRIP", 0.0020, -0.00018, 160, anchor="mm")
    low = {"grip_t1": -0.080, "grip_t2": -0.080, "grip_vertical": -0.096}.get(pid)
    if low:
        y = 0.004
        for i in range(4):
            s.groove([(y - 0.009, low + 0.0035 * i), (y + 0.009, low + 0.0035 * i)], 0.0008, -0.00028)


def bipod(s, pid, text):
    if text:
        s.text(0.002, -0.0065, "BP-2", 0.0036, -0.00024, 180, HEAVY, "mm")
        for k in range(5):                                    # leg length marks
            s.groove([(-0.004, -0.150 - 0.012 * k), (0.004, -0.150 - 0.012 * k)], 0.0007, -0.0003)


def light(s, pid, text):
    for y in (-0.036, 0.034):
        s.groove([(y, -0.03), (y, 0.03)], 0.0006, -0.0003)
    if text:
        s.text(0.0, 0.0050, "LANTERN 900", 0.0040, -0.00026, 180, HEAVY, "mm")
        s.text(0.0, -0.0010, "900 LUMEN / 2 x CR", 0.0019, -0.00018, 150, anchor="mm")
        s.text(-0.050, 0.0, "HOT", 0.0024, -0.0002, 150, anchor="mm")


def laser(s, pid, text):
    if text:
        s.text(-0.004, 0.0040, "POINTER L2", 0.0036, -0.00026, 180, HEAVY, "mm")
        s.text(-0.004, -0.0010, "DO NOT LOOK INTO BEAM", 0.0016, -0.00016, 150, anchor="mm")
        s.rrect(-0.024, 0.016, -0.0045, 0.0085, 0.0015, -0.0002, line=0.0004)
        s.screw(-0.029, 0.013, 0.0014)
        s.screw(0.023, 0.013, 0.0014)


def shield(s, pid, text):
    if text:
        s.text(0.0, -0.040, "STAND BEHIND", 0.0030, -0.0002, 160, anchor="mm")


def ugl(s, pid, text):
    if text:
        s.text(-0.020, -0.0400, "UGL-40", 0.0080, -0.0003, 190, HEAVY, "mm")
        s.text(-0.020, -0.0480, "GRANITE ARMS CO.  40 MM", 0.0026, -0.0002, 160, anchor="mm")
    for y in (-0.085, -0.082, 0.052):
        s.groove([(y, -0.07), (y, -0.006)], 0.0007, -0.0003)


DRAW = {"supp": suppressor, "comp": comp, "choke": choke, "stock": stock, "grip": grip, "bipod": bipod,
        "flashlight": light, "laser": laser, "shield": shield, "ugl": ugl}

if __name__ == "__main__":              # Blender's Python reads only BOX, and has no Pillow
    sys.path.insert(0, os.path.join(HERE, "..", "..", "gunlib"))
    from sheets import Side
    os.makedirs(OUT, exist_ok=True)
    for pid, box in BOX.items():
        draw = DRAW[pid.split("_")[0]]
        for left in (True, False):
            s = Side(box, flip=not left)
            draw(s, pid, not (left and pid.endswith("_R")))      # an _R part's left side is its rail clamp
            s.save(os.path.join(OUT, f"{pid}_{'left' if left else 'right'}.png"))
