"""Labelled JPEG sheets for art/props_audit/sets/ from render_sets.py's raw renders.

  python assets/props/furniture_sets/make_set_sheets.py <raw_dir> [--dest art/props_audit/sets]

Per set (A sage modern, B warm oak, C slate loft): <set>_lineup.jpg, <set>_kitchen.jpg, <set>_bedroom.jpg,
<set>_living.jpg and <set>_pieces.jpg (every piece with its id, triangles and lootable parts); shared: bathroom.jpg,
lights_lit.jpg, lights_pieces.jpg; and A_upgrades_before_after.jpg (the nine existing ids: the library state before
this pass, cropped from before_after/<id>.jpg, next to the new piece).
"""
import json
import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
SETS = {"A": ("sage", "sage modern"), "B": ("oak", "warm oak family home"), "C": ("slate", "slate loft")}
UPGRADES = ["kitchen_base", "kitchen_wall", "kitchen_drawer", "dining_table", "bed", "bookcase", "wardrobe", "nightstand", "dresser"]


def font(size):
    for name in ("segoeui.ttf", "arial.ttf", "DejaVuSans.ttf"):
        try:
            return ImageFont.truetype(name, size)
        except OSError:
            pass
    return ImageFont.load_default()


def titled(img, title, sub=""):
    w, h = img.size
    out = Image.new("RGB", (w, h + 64), (236, 234, 228))
    out.paste(img, (0, 64))
    d = ImageDraw.Draw(out)
    d.text((16, 8), title, fill=(25, 25, 25), font=font(28))
    if sub:
        d.text((16, 40), sub, fill=(90, 90, 90), font=font(16))
    return out


def save(img, path):
    path.parent.mkdir(parents=True, exist_ok=True)
    img.convert("RGB").save(path, quality=88)
    print("SHEET", path)


def pieces(ids, cat, thumbs, title, sub, cols=6):
    tw, th = 400, 343
    rows = (len(ids) + cols - 1) // cols
    sheet = Image.new("RGB", (cols * tw, rows * (th + 46)), (236, 234, 228))
    d = ImageDraw.Draw(sheet)
    for k, pid in enumerate(ids):
        x, y = (k % cols) * tw, (k // cols) * (th + 46)
        p = thumbs / (pid + ".png")
        if p.exists():
            sheet.paste(Image.open(p).convert("RGB").resize((tw, th)), (x, y))
        r = cat[pid]
        opens = len(r.get("openable_parts", []))
        info = "%s  %d tris  %d col" % (r["category"], r["triangles"], r["collision_volumes"])
        if opens:
            info += "  %d open / %d loot" % (opens, len(r.get("loot_slots", [])))
        if r.get("lights"):
            info += "  light %d W" % r["lights"][0]["source_watts"]
        d.text((x + 8, y + th + 2), pid, fill=(20, 20, 20), font=font(18))
        d.text((x + 8, y + th + 24), info, fill=(90, 90, 90), font=font(13))
    return titled(sheet, title, sub)


def before_after(cat, thumbs, dest):
    """The nine upgraded set-A ids: before (the library state, from before_after/<id>.jpg) and after."""
    tw, th = 400, 343
    sheet = Image.new("RGB", (3 * 2 * tw + 2 * 20, 3 * (th + 40)), (236, 234, 228))
    d = ImageDraw.Draw(sheet)
    for k, pid in enumerate(UPGRADES):
        cx, cy = (k % 3) * (2 * tw + 20), (k // 3) * (th + 40)
        src = ROOT / "art/props_audit/before_after" / (pid + ".jpg")
        if src.exists():
            im = Image.open(src).convert("RGB")
            w, h = im.size
            # the old sheets: a 50 px header, a 120 px label column, two rows of four views (the 4th is three-quarter)
            col_w = (w - 120) / 4
            row_h = (h - 50) / 2
            tile = im.crop((int(120 + 3 * col_w), int(50 + row_h), int(w), int(h)))
            sheet.paste(tile.resize((tw, th)), (cx, cy))
        p = thumbs / (pid + ".png")
        if p.exists():
            sheet.paste(Image.open(p).convert("RGB").resize((tw, th)), (cx + tw, cy))
        d.text((cx + 8, cy + th + 6), "%s   before  |  after (%d tris)" % (pid, cat[pid]["triangles"]), fill=(20, 20, 20), font=font(18))
    save(titled(sheet, "Set A sage modern: the nine existing ids brought up to the bar",
                "left: the library prop before this pass (before_after/<id>.jpg); right: the rebuild, same id, same OPEN_* parts "
                "and loot slots"), dest / "A_upgrades_before_after.jpg")


def main():
    raw = Path(sys.argv[1])
    dest = Path(sys.argv[sys.argv.index("--dest") + 1]) if "--dest" in sys.argv else ROOT / "art/props_audit/sets"
    cat = {r["id"]: r for r in json.loads((ROOT / "game/assets/props/catalog.json").read_text())["props"]}
    thumbs = raw / "thumbs"
    mine = [r["id"] for r in cat.values() if "furniture_sets" in r.get("source", "")]
    for s, (key, label) in SETS.items():
        sub = "Set %s, %s" % (s, label)
        for shot, what in (("lineup", "every piece"), ("kitchen", "an L kitchen run on the fitted-kitchen grid"),
                           ("bedroom", "a bedroom"), ("living", "living and dining")):
            p = raw / ("%s_%s.png" % (shot, s))
            if p.exists():
                save(titled(Image.open(p), "%s: %s" % (sub, what), "EEVEE, from the staged game glbs"), dest / ("%s_%s.jpg" % (s, shot)))
        ids = [i for i in mine if cat[i].get("furniture_set") == key and cat[i]["category"] != "lighting"]
        save(pieces(sorted(ids, key=lambda i: (cat[i]["category"], i)), cat, thumbs, sub + ": the pieces",
                    "id, category, triangles, collision volumes, lootable parts"), dest / ("%s_pieces.jpg" % s))
    lights = sorted(i for i in mine if cat[i]["category"] == "lighting")
    save(pieces(lights, cat, thumbs, "Light fixtures", "each with a KHR_lights_punctual point light LIGHT_0 (watts in Blender units)"),
         dest / "lights_pieces.jpg")
    bath = [i for i in mine if cat[i].get("furniture_set") == "shared" and cat[i]["category"] != "lighting"]
    save(pieces(bath, cat, thumbs, "Bathroom (shared)", "", cols=4), dest / "bathroom_pieces.jpg")
    for shot, title in (("bathroom", "Bathroom (shared by all three sets)"),
                        ("lights_lit", "Light fixtures lit only by themselves (their lights x2 for the print, no shadows as in "
                                       "the game)")):
        p = raw / (shot + ".png")
        if p.exists():
            save(titled(Image.open(p), title), dest / (shot + ".jpg"))
    before_after(cat, thumbs, dest)


if __name__ == "__main__":
    main()
