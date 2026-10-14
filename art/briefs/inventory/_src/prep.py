"""Gather the inventory mockups' pictures into _src/img/.

  python prep.py <repo_root> <render_dir>

<render_dir> holds render_items.py's output (Blender). Each render is trimmed to its visible pixels and scaled down; the
hangar backdrop and the frame portraits come from the menu redesign's sources, the raid backdrop from the self-storage
site brief.
"""
import os
import shutil
import sys

from PIL import Image

ROOT, RENDERS = sys.argv[1], sys.argv[2]
HERE = os.path.dirname(os.path.abspath(__file__))
IMG = os.path.join(HERE, "img")
os.makedirs(IMG, exist_ok=True)


def trim(src, dst, max_w, max_h):
    im = Image.open(src).convert("RGBA")
    box = im.getchannel("A").point(lambda a: 255 if a > 8 else 0).getbbox()
    if box:
        im = im.crop(box)
    im.thumbnail((max_w, max_h), Image.LANCZOS)
    im.save(dst, optimize=True)


for f in sorted(os.listdir(RENDERS)):
    if not f.endswith(".png"):
        continue
    src = os.path.join(RENDERS, f)
    if f.startswith("frame_"):
        trim(src, os.path.join(IMG, f), 700, 1100)
    elif f.endswith("_hero.png"):
        trim(src, os.path.join(IMG, f), 1400, 700)
    elif f.startswith("gun_") or f == "knife.png":
        trim(src, os.path.join(IMG, f), 640, 320)
    else:
        trim(src, os.path.join(IMG, f), 256, 256)
    print("img", f)

MENU = os.path.join(ROOT, "art", "briefs", "menu_redesign", "_src", "img")
for f in ("bg_hangar.jpg", "frame_R6_head.jpg", "frame_C3_head.jpg", "frame_A_head.jpg"):
    shutil.copy(os.path.join(MENU, f), os.path.join(IMG, f))
raid = Image.open(os.path.join(ROOT, "art", "briefs", "extraction_sites", "self_storage", "open_unit.png")).convert("RGB")
raid.resize((1920, 1080), Image.LANCZOS).save(os.path.join(IMG, "bg_raid.jpg"), quality=88)
print("backdrops ok")
