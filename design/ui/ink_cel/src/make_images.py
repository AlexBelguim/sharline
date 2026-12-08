"""Crops the ink-and-cel views into mockup backdrops and map-card thumbnails.

Run from anywhere: python make_images.py. Sources: art/mocks/harbour_views/*.png (renders of Harbour Yard).
Each source sheet is a grid of 960x540 panels with a caption in the top-left corner; the crops skip the caption.
"""
from pathlib import Path
from PIL import Image

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[3]
VIEWS = REPO / "art" / "mocks" / "harbour_views"
OUT = HERE / "img"
OUT.mkdir(exist_ok=True)

player = Image.open(VIEWS / "player_views.png").convert("RGB")
bird = Image.open(VIEWS / "bird_views.png").convert("RGB")


def panel(sheet, col, row, top=44, w=960, h=540):
    """A panel of a sheet, cropped below its caption to 16:9."""
    x0, y0 = col * w, row * h
    ch = h - top
    cw = round(ch * 16 / 9)
    dx = (w - cw) // 2
    return sheet.crop((x0 + dx, y0 + top, x0 + dx + cw, y0 + h))


def save(img, name, size, q=90):
    img.resize(size, Image.LANCZOS).save(OUT / name, quality=q)


save(panel(player, 0, 2), "hud_yard.jpg", (1920, 1080))          # the east yard block from the fence lane
save(panel(player, 1, 2), "hud_apron.jpg", (1920, 1080))         # the apron under the quay cranes
save(panel(player, 0, 0), "spawn_a.jpg", (1920, 1080))           # team A spawn
save(panel(player, 1, 3), "ship_apron.jpg", (1920, 1080))        # from the ship down on the apron
save(panel(bird, 1, 0), "bird_se.jpg", (1920, 1080))             # Harbour Yard from the south-east
save(panel(bird, 0, 0), "thumb_harbour_yard.jpg", (640, 360))
save(panel(bird, 1, 1), "thumb_harbour_front.jpg", (640, 360))
print("ok", sorted(p.name for p in OUT.iterdir()))
