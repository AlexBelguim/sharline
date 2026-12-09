"""One picture of a kit sheet job's pieces, for the user's approval of a batch (design/maps/KIT_REQUESTS.md).

    python tools/kit_contact_sheet.py <the job's out folder> <contact.png> [columns]

Reads the job's capture.json for the shots and their notes, and lays the pieces' pictures in a grid with each
one's name, size and settings under it. The `sheet` overview shot is left out.
"""
import json
import re
import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont


def main():
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    cols = int(sys.argv[3]) if len(sys.argv) > 3 else 4
    shots = [s for s in json.loads((src / "capture.json").read_text(encoding="utf-8"))["shots"] if s["name"] != "sheet"]
    w, h, label = 640, 360, 44
    rows = -(-len(shots) // cols)
    sheet = Image.new("RGB", (cols * w, rows * (h + label)), (24, 26, 32))
    draw = ImageDraw.Draw(sheet)
    try:
        font = ImageFont.truetype("arial.ttf", 15)
    except OSError:
        font = ImageFont.load_default()
    for i, s in enumerate(shots):
        x, y = (i % cols) * w, (i // cols) * (h + label)
        sheet.paste(Image.open(src / f"{s['name']}.png").convert("RGB").resize((w, h), Image.LANCZOS), (x, y))
        note = s.get("note", "")
        size = re.search(r"([\d.]+ x [\d.]+ x [\d.]+ m)", note)
        settings = re.search(r"settings (\{.*?\}), materials", note)
        draw.text((x + 8, y + h + 4), f"{s['name']}   {size.group(1) if size else ''}", fill=(240, 240, 240), font=font)
        draw.text((x + 8, y + h + 23), (settings.group(1) if settings else "")[:86], fill=(170, 176, 190), font=font)
    sheet.save(dst)
    print(f"{dst}: {len(shots)} pieces, {sheet.width} x {sheet.height}")


main()
