"""Contact sheet of the container park concept art.

    python contact_sheet.py candidates     # every candidate, two seeds per row (for picking)
    python contact_sheet.py                # the picks in art/briefs/extraction_sites/container_park/

Writes _candidates.jpg or _sheet.jpg next to the images, with each image's name under it.
"""
import os
import sys

from PIL import Image, ImageDraw

HERE = os.path.dirname(os.path.abspath(__file__))
ART = os.path.normpath(os.path.join(HERE, "..", "..", "..", "..", "..", "art", "briefs", "extraction_sites",
                                    "container_park"))
W, H, PAD, TXT = 768, 432, 12, 26


def sheet(paths, cols, out):
    rows = (len(paths) + cols - 1) // cols
    im = Image.new("RGB", (cols * (W + PAD) + PAD, rows * (H + TXT + PAD) + PAD), (32, 34, 38))
    d = ImageDraw.Draw(im)
    for k, p in enumerate(paths):
        c, r = k % cols, k // cols
        x, y = PAD + c * (W + PAD), PAD + r * (H + TXT + PAD)
        im.paste(Image.open(p).convert("RGB").resize((W, H), Image.LANCZOS), (x, y))
        d.text((x + 4, y + H + 6), os.path.basename(p), fill=(220, 220, 220))
    im.save(out, quality=88)
    print(out)


if __name__ == "__main__":
    if len(sys.argv) > 1 and sys.argv[1] == "candidates":
        folder = os.path.join(ART, "candidates")
        paths = sorted(os.path.join(folder, f) for f in os.listdir(folder) if f.endswith(".png"))
        sheet(paths, 2, os.path.join(folder, "_candidates.jpg"))
    else:
        paths = sorted(os.path.join(ART, f) for f in os.listdir(ART) if f.endswith(".png"))
        sheet(paths, 2, os.path.join(ART, "_sheet.jpg"))
