"""Four paintings as one numbered sheet.  python sheet4.py <out.jpg> <raw name> x4"""
import glob, os, sys
from PIL import Image, ImageDraw, ImageFont
H = os.path.dirname(os.path.abspath(__file__))
f = ImageFont.truetype(glob.glob(os.path.join(H, "../../../game/assets/**/BarlowCondensed-Bold.ttf"), recursive=True)[0], 96)
s = Image.new("RGB", (2000, 1144)); d = ImageDraw.Draw(s)
for i, n in enumerate(sys.argv[2:6]):
    s.paste(Image.open(os.path.join(H, "raw", n + ".png")).convert("RGB").resize((1000, 572), Image.LANCZOS), (i % 2 * 1000, i // 2 * 572))
    d.text((i % 2 * 1000 + 36, i // 2 * 572 + 14), str(i + 1), font=f, fill=(240, 236, 226))
s.save(os.path.join(H, sys.argv[1]), quality=92)
