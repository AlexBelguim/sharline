"""python assets/maps/hullfall/process_sheet.py <folder with process.png and process.json> <out.jpg>

Puts the steps' numbers and words on process.py's cutaway."""
import json
import sys
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

STEPS = {1: ('Boarding', 'You lie down in your pod on the\ndeck below. It closes and cools.'), 2: ('Up through the lid', 'The deck opens and the lift\ntakes the pod between its masts.'),
         3: ('Into the wall', 'The lift slides it into its cell,\nfeet first.'), 4: ('Plugged in', 'Power and coolant connect\nat the back of the cell.'),
         5: ('If the power fails', 'The hatch opens by hand. A ladder\nrolls along the wall to reach it.'), 6: ('Waking', 'The lift brings the pod back down.\nIt warms up and opens here.')}
LEFT, RIGHT = (4, 2, 1), (3, 5, 6)
ASIDE = {1: (-44, -30), 2: (-52, 0), 3: (50, -26), 4: (-34, -20), 5: (52, 26), 6: (44, -30)}           # so a number is beside its step, not on it
src, out = Path(sys.argv[1]), sys.argv[2]
font = lambda n, z: ImageFont.truetype(f'C:/Windows/Fonts/{n}.ttf', z)
im = Image.open(src/'process.png').convert('RGB')
w, h = im.size
at = {int(k): (v[0]*w+ASIDE[int(k)][0], (1-v[1])*h+ASIDE[int(k)][1]) for k, v in json.loads((src/'process.json').read_text()).items()}
d = ImageDraw.Draw(im)
INK, PAPER, AMBER = (28, 32, 52), (250, 246, 232), (255, 190, 60)
for side, ks in ((0, LEFT), (1, RIGHT)):
    for i, k in enumerate(ks):
        x0, y0 = (14, w-384)[side], (110, 380, 680)[i]
        d.rounded_rectangle((x0, y0, x0+370, y0+118), 10, fill=PAPER)
        d.text((x0+62, y0+12), STEPS[k][0], font=font('segoeuib', 25), fill=INK)
        d.multiline_text((x0+62, y0+48), STEPS[k][1], font=font('segoeui', 20), fill=INK, spacing=3)
        d.line(((x0+370, x0)[side], y0+59, *at[k]), fill=AMBER, width=3)
        for cx, cy, r in ((x0+32, y0+32, 21), (*at[k], 21)):
            d.ellipse((cx-r, cy-r, cx+r, cy+r), fill=AMBER, outline=INK, width=2)
            d.text((cx, cy), str(k), font=font('segoeuib', 25), fill=INK, anchor='mm')
im.save(out, quality=92)
