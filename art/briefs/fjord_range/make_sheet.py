"""Turn the raw Krea2 PNGs (_work/) into the committed JPGs and the contact sheet for the fjord range concepts.

Run:  python make_sheet.py      -> <name>.jpg per image, contact_sheet.jpg (all images, labelled)
"""
import glob
import os

from PIL import Image, ImageDraw, ImageFont

HERE = os.path.dirname(os.path.abspath(__file__))
RAW = os.path.join(HERE, "_work")
CAPTIONS = {
    "01_overview_night": "01 Overview, planet-lit polar night (the recommended darkness)",
    "02_deck_view_night": "02 From a deck bay: flood pools, halos, holo target rims (too strong)",
    "02_deck_view_night_v2": "02v2 From a deck bay: no rim, graphite on bright snow",
    "02b_deck_view_holo_board": "02b From a deck bay: floods, a holo board, the planet",
    "03_arena_random_spawn": "03 Arena: random-spawn round from the stand",
    "04_grenade_yard": "04 Grenade yard: throw deck, kill house, lob wall, blast ring",
    "05_side_range_drill": "05 Side range: an Aim Lab drill (holo targets)",
    "06_holo_scoreboard": "06 The holo scoreboard over the arena",
    "07_tunnel_sniper_lane": "07 The lit tunnel: the sniper lane's 400 / 500 m lines",
    "08_overview_twilight": "08 Darkness option C: blue-hour twilight",
    "09_overview_deep_night": "09 Darkness option A: deep polar night",
    "sky_01_planet_aurora": "S1 Sky over the fjord: planet, moons, aurora",
    "sky_02_planet_no_aurora": "S2 Sky over the fjord: planet and moons, no aurora",
}


def font(size):
    for f in ("C:/Windows/Fonts/segoeuib.ttf", "C:/Windows/Fonts/arialbd.ttf"):
        if os.path.exists(f):
            return ImageFont.truetype(f, size)
    return ImageFont.load_default()


def main():
    names = [os.path.splitext(os.path.basename(p))[0] for p in sorted(glob.glob(os.path.join(RAW, "*.png")))]
    names = [n for n in CAPTIONS if n in names] + [n for n in names if n not in CAPTIONS]
    for n in names:
        Image.open(os.path.join(RAW, n + ".png")).convert("RGB").save(os.path.join(HERE, n + ".jpg"), quality=92)
    cols, tw, th, cap = 3, 768, 432, 44
    rows = (len(names) + cols - 1) // cols
    head = 70
    sheet = Image.new("RGB", (cols * tw + (cols + 1) * 12, head + rows * (th + cap + 12) + 12), (14, 20, 34))
    d = ImageDraw.Draw(sheet)
    d.text((14, 18), "FJORD RANGE (ice moon, polar night): concept images, Krea2 from the theme B concepts",
           fill=(230, 240, 250), font=font(30))
    for i, n in enumerate(names):
        r, c = divmod(i, cols)
        x, y = 12 + c * (tw + 12), head + r * (th + cap + 12)
        im = Image.open(os.path.join(RAW, n + ".png")).convert("RGB").resize((tw, th), Image.LANCZOS)
        sheet.paste(im, (x, y))
        d.text((x + 4, y + th + 8), CAPTIONS.get(n, n), fill=(120, 230, 215), font=font(22))
    out = os.path.join(HERE, "contact_sheet.jpg")
    sheet.save(out, quality=90)
    print("wrote", out, len(names), "images")


if __name__ == "__main__":
    main()
