"""Contact sheets of the fill plan's concept art.

    python contact_sheet.py candidates            # every candidate, two per row (for picking)
    python contact_sheet.py pick <name> [...]     # copy candidates/<name>.png up as concepts/<subject>.jpg
    python contact_sheet.py                       # the picks in ../concepts/ -> ../concepts/_sheet.jpg

Each image's name goes under it.
"""
import os
import sys

from PIL import Image, ImageDraw

HERE = os.path.dirname(os.path.abspath(__file__))
ART = os.path.normpath(os.path.join(HERE, "..", "concepts"))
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
    elif len(sys.argv) > 2 and sys.argv[1] == "pick":
        for name in sys.argv[2:]:
            subject = name.rsplit("_s", 1)[0]
            Image.open(os.path.join(ART, "candidates", name + ".png")).convert("RGB").save(
                os.path.join(ART, subject + ".jpg"), quality=92)
            print("picked", name, "->", subject + ".jpg")
    else:
        paths = sorted(os.path.join(ART, f) for f in os.listdir(ART) if f.endswith(".jpg") and not f.startswith("_"))
        sheet(paths, 2, os.path.join(ART, "_sheet.jpg"))
