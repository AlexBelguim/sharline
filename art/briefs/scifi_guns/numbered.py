"""Base drawings as one numbered sheet, two in a row.  python numbered.py <out.jpg> <first number or letter> <raw name> ..."""
import glob, os, sys
from PIL import Image, ImageDraw, ImageFont
H = os.path.dirname(os.path.abspath(__file__)); W, HH = 1008, 576; n = sys.argv[3:]; k = sys.argv[2]
f = ImageFont.truetype(glob.glob(os.path.join(H, "../../../game/assets/**/BarlowCondensed-Bold.ttf"), recursive=True)[0], 84)
s = Image.new("RGB", (W * 2, HH * ((len(n) + 1) // 2)), (4, 9, 24)); d = ImageDraw.Draw(s)
for i, name in enumerate(n):
    x = W // 2 if i == len(n) - 1 and i % 2 == 0 else i % 2 * W; y = i // 2 * HH
    im = next(q for q in (os.path.join(H, "raw", name + e) for e in (".png", ".jpg")) if os.path.exists(q))
    s.paste(Image.open(im).convert("RGB").resize((W, HH), Image.LANCZOS), (x, y)); d.text((x + 30, y + 10), str(int(k) + i) if k.isdigit() else chr(ord(k) + i), font=f, fill=(240, 236, 226))
s.save(os.path.join(H, sys.argv[1]), quality=92)
