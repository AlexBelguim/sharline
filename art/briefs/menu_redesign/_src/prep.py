"""Gather the mockups' pictures into _src/img/ (small JPGs, PNG cutouts).

  python prep.py <repo_root> <scratch_dir>

- Frame portraits: each frame cropped from the concept lineup (art/briefs/player_robots/_P_lineup.jpg); R6 also as
  the in-game model, rendered in Blender from game/assets/characters/r6/r6.glb (render_frame.py, transparent PNGs in
  <scratch>/r6/), cropped to its silhouette.
- Map thumbnails: the game's (game/assets/ui/maps/*.jpg, maps/wervik/thumbnail.jpg), and the painted ones generated
  for weak greybox shots (<scratch>/gen/map_*.png) where present.
- Backdrops: <scratch>/gen/bg_*.png.
"""
import os
import sys

from PIL import Image

ROOT, SCRATCH = sys.argv[1], sys.argv[2]
OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "img")
os.makedirs(OUT, exist_ok=True)


def save_jpg(im, name, size=None, q=86):
    im = im.convert("RGB")
    if size:
        im = im.resize(size, Image.LANCZOS)
    im.save(os.path.join(OUT, name), quality=q, optimize=True)


def save_png(im, name, max_h=None):
    if max_h and im.height > max_h:
        im = im.resize((round(im.width * max_h / im.height), max_h), Image.LANCZOS)
    im.save(os.path.join(OUT, name), optimize=True)


# Concept portraits from the lineup (original 2464x1114; robots stand between y ~60 and ~690).
lineup = Image.open(os.path.join(ROOT, "art/briefs/player_robots/_P_lineup.jpg"))
for name, cx in [("A", 228), ("F1", 647), ("F2a", 1096), ("R6", 1546), ("H2", 1946), ("C3", 2285)]:
    full = lineup.crop((cx - 170, 62, cx + 170, 690))
    save_jpg(full, f"frame_{name}_full.jpg", (340, 628))
    head = lineup.crop((cx - 120, 62, cx + 120, 302))
    save_jpg(head, f"frame_{name}_head.jpg", (240, 240))

# R6 in-game model renders, cropped to their silhouettes.
r6 = os.path.join(SCRATCH, "r6")
for src in ["r6_hero", "r6_portrait", "r6_turn_0", "r6_turn_1", "r6_turn_2", "r6_turn_3"]:
    p = os.path.join(r6, src + ".png")
    if not os.path.exists(p):
        continue
    im = Image.open(p).convert("RGBA")
    box = im.getchannel("A").point(lambda a: 255 if a > 8 else 0).getbbox()
    if box and src != "r6_portrait":
        pad = 12
        box = (max(box[0] - pad, 0), max(box[1] - pad, 0), min(box[2] + pad, im.width), min(box[3] + pad, im.height))
        im = im.crop(box)
    save_png(im, src + ".png", 1000)

# Map thumbnails: the game's, then the painted replacements.
maps = {
    "extraction": "game/assets/ui/maps/extraction.jpg",
    "showhome": "game/assets/ui/maps/showhome.jpg",
    "showhome_v3": "game/assets/ui/maps/showhome_v3.jpg",
    "showhome_full": "game/assets/ui/maps/showhome_full.jpg",
    "range": "game/assets/ui/maps/range.jpg",
    "wervik": "game/assets/maps/wervik/thumbnail.jpg",
}
for name, rel in maps.items():
    save_jpg(Image.open(os.path.join(ROOT, rel)), f"map_{name}_game.jpg", (400, 225))
gen = os.path.join(SCRATCH, "gen")
for name in maps:
    p = os.path.join(gen, f"map_{name}.png")
    src = p if os.path.exists(p) else os.path.join(OUT, f"map_{name}_game.jpg")
    save_jpg(Image.open(src), f"map_{name}.jpg", (640, 360))
# The Mako for LOADOUT's primary (the old mockups' render).
save_jpg(Image.open(os.path.join(ROOT, "design/ui/mockups/img/mako_dark.jpg")), "mako.jpg", (480, 270))
for bg in ["bg_workshop", "bg_hangar", "bg_yard"]:
    p = os.path.join(gen, bg + ".png")
    if os.path.exists(p):
        save_jpg(Image.open(p), bg + ".jpg", (1920, 1080), 84)
print("ok:", sorted(os.listdir(OUT)))
