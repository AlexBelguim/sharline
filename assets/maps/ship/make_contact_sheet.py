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
    d.text((14, 12), "Rain's ship: interior, exterior and drop pod renders (Cycles; space, planet and plumes are render-only)",
           fill=(30, 30, 30), font=font(28))
    for i, f in enumerate(files):
        x = (i % cols) * w
        y = 70 + (i // cols) * (h + lab)
        sheet.paste(thumb(f, w).crop((0, 0, w, h)), (x, y + lab))
        d.text((x + 10, y + 4), f.stem, fill=(30, 30, 30), font=font(22))
    out = R / "_contact_sheet.jpg"
    sheet.save(out, quality=86, optimize=True)
    print("wrote", out, out.stat().st_size // 1024, "KB")


PAIRS = [
    ("A_lived_in/01_boot_view.jpg", "01_boot_view.jpg", "boot view (the shot the game opens on)"),
    ("A_lived_in/02_console_ui.jpg", "03_console.jpg", "ship console on the flight console (placeholder glyphs)"),
    ("A_lived_in/03_lounge_bunk.jpg", "05_lounge.jpg", "lounge: bench under the long porthole"),
    ("A_lived_in/03_lounge_bunk.jpg", "07_bunk.jpg", "bunk alcove: curtain, reading light, SETTINGS screen"),
    ("A_lived_in/04_galley.jpg", "06_galley.jpg", "galley: counter, kettle, fold-down table and stools"),
    ("A_lived_in/05_workbench_bay.jpg", "09_workbench_bay.jpg", "workbench bay (reserved, closed, lit)"),
    ("A_lived_in/06_hydroponics_bay.jpg", "10_hydroponics_bay.jpg", "hydroponics bay (reserved, closed, lit)"),
    ("A_lived_in/07_cargo_hold_lane.jpg", "11_hold_lane.jpg", "cargo hold and the one practice lane"),
    ("exterior/05_chosen_merged_side.jpg", "20_ext_side.jpg", "exterior from the side: 02's tug body, 01's bubble canopy, unarmed"),
    ("exterior/06_chosen_merged_three_quarter.jpg", "21_ext_three_quarter.jpg", "exterior, three-quarter front"),
    ("exterior/04_drop_pod_launch.jpg", "24_launch_1.jpg", "drop-pod launch: key 1 of 4 (the pod leaves the belly hatch)"),
    ("exterior/04_drop_pod_launch.jpg", "30_pod.jpg", "the drop pod"),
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
        sheet.paste(thumb(BRIEF / concept, w).crop((0, 0, w, h)), (0, y + lab))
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
