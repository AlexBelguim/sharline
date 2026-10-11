"""Draw the game's per-zone hitboxes (game/assets/data/hitboxes.ron) over a legged frame and the hover frame.

python hitbox_overlay.py <base_dir> <out.jpg>

Each figure is calibrated by hand from its back view in a turnaround: the head top (taken as 1.70 m, the height
the hitboxes were fitted to on Rain), the ground (the feet, or the hover frame's floor shadow) and the centre line.
The legged frame gets the boxes as they are. On the hover frame the two leg boxes become one pod box, measured from
the pod as drawn; the standard leg boxes are dashed for comparison."""
import os
import sys

from PIL import Image, ImageDraw, ImageFont

base_dir, out = sys.argv[1:3]
FONT = "C:/Windows/Fonts/arial.ttf"
FONT_B = "C:/Windows/Fonts/arialbd.ttf"

# hitboxes.ron, front view: zone -> list of (x_centre, y_centre, half_x, half_y) in metres, feet at 0.
STD = {
    "head": [(0.0, 1.535, 0.11, 0.13)],
    "torso": [(0.0, 1.1125, 0.22, 0.2925)],
    "arms": [(-0.25, 1.11, 0.06, 0.31), (0.25, 1.11, 0.06, 0.31)],
    "legs": [(-0.11, 0.41, 0.075, 0.41), (0.11, 0.41, 0.075, 0.41)],
}
COL = {"head": (235, 87, 70), "torso": (240, 170, 40), "arms": (0, 170, 150), "legs": (120, 70, 220)}

# (file, crop box, head-top y, ground y, centre x) in source pixels; measured by eye from the back views.
LEGGED = ("nohalo/A_turn_s11.png", (1040, 40, 1740, 1010), 78, 980, 1388)
HOVER = ("raw/H_turn_s11.png", (1040, 60, 1760, 990), 107, 928, 1400)
# The hover pod as drawn (metres): its waist top, its band bottom and its half width.
POD = (0.0, (0.855 + 0.255) / 2, 0.245, (0.855 - 0.255) / 2)


def panel(spec, boxes, ghosts, caption):
    f, crop, top, ground, cx = spec
    img = Image.open(os.path.join(base_dir, f)).convert("RGB")
    ppm = (ground - top) / 1.70
    ov = Image.new("RGBA", img.size, (0, 0, 0, 0))
    d = ImageDraw.Draw(ov)

    def rect(x, y, hx, hy):
        return (cx + (x - hx) * ppm, ground - (y + hy) * ppm, cx + (x + hx) * ppm, ground - (y - hy) * ppm)

    for zone, bs in boxes.items():
        for b in bs:
            d.rectangle(rect(*b), fill=COL[zone] + (60,), outline=COL[zone] + (255,), width=4)
    for zone, bs in ghosts.items():
        for b in bs:
            x0, y0, x1, y1 = rect(*b)
            for yy in range(int(y0), int(y1), 18):           # dashed outline
                d.line((x0, yy, x0, min(yy + 9, y1)), fill=COL[zone] + (255,), width=3)
                d.line((x1, yy, x1, min(yy + 9, y1)), fill=COL[zone] + (255,), width=3)
            for xx in range(int(x0), int(x1), 18):
                d.line((xx, y0, min(xx + 9, x1), y0), fill=COL[zone] + (255,), width=3)
                d.line((xx, y1, min(xx + 9, x1), y1), fill=COL[zone] + (255,), width=3)
    d.line((crop[0], ground, crop[2], ground), fill=(60, 60, 60, 200), width=2)
    img = Image.alpha_composite(img.convert("RGBA"), ov).convert("RGB").crop(crop)
    return img, caption


legged = panel(LEGGED, STD, {}, "Legged frame (A): the boxes as in hitboxes.ron")
hover = panel(HOVER, {**{k: v for k, v in STD.items() if k != "legs"}, "legs": [POD]}, {"legs": STD["legs"]},
              "Hover frame (H): the legs zone becomes one pod box (dashed: the legged boxes)")

pad, title_h, cap_h, foot_h = 16, 60, 34, 150
W = pad * 3 + legged[0].width + hover[0].width
H = title_h + max(legged[0].height, hover[0].height) + cap_h + foot_h
S = Image.new("RGB", (W, H), (34, 38, 44))
d = ImageDraw.Draw(S)
d.text((pad, 16), "Hitbox read: the hover frame's pod is its legs zone (back views, head top = 1.70 m)",
       fill=(245, 238, 220), font=ImageFont.truetype(FONT_B, 26))
x = pad
maxh = max(legged[0].height, hover[0].height)
for im, cap in (legged, hover):
    S.paste(im, (x, title_h))
    d.text((x + 2, title_h + maxh + 6), cap, fill=(225, 220, 205), font=ImageFont.truetype(FONT, 18))
    x += im.width + pad
y = title_h + max(legged[0].height, hover[0].height) + cap_h + 8
f = ImageFont.truetype(FONT, 18)
lines = [
    "Zones: red head, amber torso, teal arms, violet legs. Head, torso and arms are identical on both frames. The arm "
    "boxes fit the in-game stance (hands on the gun), not this A-pose.",
    "Pod as drawn: 0.26-0.86 m high, 0.49 m wide = 0.29 m2 of front area; two leg boxes are 0.25 m2. Below 0.26 m "
    "(thruster, floor gap) there is no hitbox.",
    "A pod cut to knee-to-hip only (0.45-0.85 m, 0.40 m wide) would be 0.16 m2, a third smaller than legs: fine for a "
    "gimmick frame,",
    "but then the pod must sit higher (or the frame floats higher) so it does not look bigger than its hitbox.",
]
for ln in lines:
    d.text((pad, y), ln, fill=(225, 220, 205), font=f)
    y += 28
for q in (90, 86, 82, 78):
    S.save(out, "JPEG", quality=q, optimize=True, progressive=True)
    if os.path.getsize(out) < 1_000_000:
        break
print(out, S.size, os.path.getsize(out) // 1024, "KB")
