"""Contact sheets for the ship interior renders (plain Python + PIL).

Run:  python assets/maps/ship/make_contact_sheet.py
Writes assets/maps/ship/renders/_contact_sheet.jpg (every render) and art/briefs/ship_hub/_built_vs_concept.jpg
(each room beside its style-A concept image, kept under 1 MB like the other sheets there).
"""
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
R = HERE / "renders"
BRIEF = ROOT / "art/briefs/ship_hub"


def font(size):
    for name in ("segoeui.ttf", "arial.ttf", "DejaVuSans.ttf"):
        try:
            return ImageFont.truetype(name, size)
        except OSError:
            continue
    return ImageFont.load_default()


def thumb(path, w):
    im = Image.open(path).convert("RGB")
    return im.resize((w, int(im.height * w / im.width)), Image.LANCZOS)


def all_renders():
    files = sorted(p for p in R.glob("*.jpg") if not p.name.startswith("_"))
    cols, w = 3, 640
    h = 360
    lab = 34
    rows = (len(files) + cols - 1) // cols
    sheet = Image.new("RGB", (cols * w, 70 + rows * (h + lab)), (236, 232, 222))
    d = ImageDraw.Draw(sheet)
    d.text((14, 12), "Rain's ship interior: built renders (Cycles; the space outside is render-only)", fill=(30, 30, 30),
           font=font(30))
    for i, f in enumerate(files):
        x = (i % cols) * w
        y = 70 + (i // cols) * (h + lab)
        sheet.paste(thumb(f, w).crop((0, 0, w, h)), (x, y + lab))
        d.text((x + 10, y + 4), f.stem, fill=(30, 30, 30), font=font(22))
    out = R / "_contact_sheet.jpg"
    sheet.save(out, quality=86, optimize=True)
    print("wrote", out, out.stat().st_size // 1024, "KB")


PAIRS = [
    ("01_boot_view.jpg", "01_boot_view.jpg", "boot view (the shot the game opens on)"),
    ("02_console_ui.jpg", "03_console.jpg", "ship console on the flight console (placeholder glyphs)"),
    ("03_lounge_bunk.jpg", "05_lounge.jpg", "lounge: bench under the long porthole"),
    ("03_lounge_bunk.jpg", "07_bunk.jpg", "bunk alcove: curtain, reading light, SETTINGS screen"),
    ("04_galley.jpg", "06_galley.jpg", "galley: counter, kettle, fold-down table and stools"),
    ("05_workbench_bay.jpg", "09_workbench_bay.jpg", "workbench bay (reserved, closed)"),
    ("06_hydroponics_bay.jpg", "10_hydroponics_bay.jpg", "hydroponics bay (reserved, closed)"),
    ("07_cargo_hold_lane.jpg", "11_hold_lane.jpg", "cargo hold and the one practice lane"),
]


def built_vs_concept():
    w = 600
    h = 338
    lab = 30
    sheet = Image.new("RGB", (2 * w + 10, 60 + len(PAIRS) * (h + lab + 8)), (236, 232, 222))
    d = ImageDraw.Draw(sheet)
    d.text((12, 10), "Ship hub, style A: concept (left) and the built interior (right)", fill=(30, 30, 30), font=font(26))
    for i, (concept, built, label) in enumerate(PAIRS):
        y = 60 + i * (h + lab + 8)
        d.text((12, y + 2), label, fill=(30, 30, 30), font=font(20))
        sheet.paste(thumb(BRIEF / "A_lived_in" / concept, w).crop((0, 0, w, h)), (0, y + lab))
        sheet.paste(thumb(R / built, w).crop((0, 0, w, h)), (w + 10, y + lab))
    out = BRIEF / "_built_vs_concept.jpg"
    q = 84
    while True:
        sheet.save(out, quality=q, optimize=True)
        if out.stat().st_size < 1_000_000 or q <= 60:
            break
        q -= 4
    print("wrote", out, out.stat().st_size // 1024, "KB", "q", q)


if __name__ == "__main__":
    all_renders()
    built_vs_concept()
