"""Write the shared item atlas (palette.py) as three small PNGs in assets/items/textures/.

  python assets/items/src/make_atlas.py

- items_atlas_color.png: base colour (sRGB), each swatch a soft vertical gradient (dark at the bottom, light on top);
- items_atlas_mr.png: glTF metallic-roughness (G = roughness, B = metallic), flat per swatch;
- items_atlas_emit.png: emissive colour (sRGB), black where a swatch does not glow.
The Blender builds (items_lib.atlas_material) wire these into M_Item_Atlas, and every GLB embeds them (a few kB).
"""
import os
import sys

import numpy as np
from PIL import Image

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import palette as P  # noqa: E402

OUT = os.path.join(HERE, "..", "textures")


def to_srgb(c):
    c = np.clip(np.asarray(c, np.float64), 0.0, 1.0)
    return np.where(c <= 0.0031308, c * 12.92, 1.055 * np.power(c, 1 / 2.4) - 0.055)


def main():
    os.makedirs(OUT, exist_ok=True)
    color = np.zeros((P.SIZE, P.SIZE, 3), np.float64)
    mr = np.zeros((P.SIZE, P.SIZE, 3), np.float64)
    emit = np.zeros((P.SIZE, P.SIZE, 3), np.float64)
    # Unused swatches: mid grey, so a stray UV shows up in review renders.
    color[:] = 0.18
    mr[..., 1] = 0.6
    inner = P.SWATCH - 2 * P.GRAD_MARGIN
    for i, (name, base, rough, metal, glow) in enumerate(P.SWATCHES):
        col, row = i % P.GRID, i // P.GRID
        y0, x0 = row * P.SWATCH, col * P.SWATCH
        for y in range(P.SWATCH):
            # image row y counts from the top; t = 1 at the top inner row, 0 at the bottom inner row
            t = 1.0 - min(max((y - P.GRAD_MARGIN) / max(inner - 1, 1), 0.0), 1.0)
            k = P.GRAD_LOW + (P.GRAD_HIGH - P.GRAD_LOW) * t
            if glow is not None:
                k = 1.0  # glows stay flat
            color[y0 + y, x0:x0 + P.SWATCH] = np.asarray(base) * k
        mr[y0:y0 + P.SWATCH, x0:x0 + P.SWATCH] = (0.0, rough, metal)
        if glow is not None:
            emit[y0:y0 + P.SWATCH, x0:x0 + P.SWATCH] = glow
    Image.fromarray((to_srgb(color) * 255 + 0.5).astype(np.uint8)).save(os.path.join(OUT, "items_atlas_color.png"))
    Image.fromarray((np.clip(mr, 0, 1) * 255 + 0.5).astype(np.uint8)).save(os.path.join(OUT, "items_atlas_mr.png"))
    Image.fromarray((to_srgb(emit) * 255 + 0.5).astype(np.uint8)).save(os.path.join(OUT, "items_atlas_emit.png"))
    print("wrote", os.path.abspath(OUT))


if __name__ == "__main__":
    main()
