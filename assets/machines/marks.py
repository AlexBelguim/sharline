"""Painted marks for the machines' hull and plates (panel lines, fasteners, slots, stencils), engraved and inked. Each
sheet is one view of a machine's pieces as its shapes lay them out for the bake, in metres; `robot_lib.sheet_layers` lays it
on what faces that way. Needs numpy, scipy and Pillow (Blender only calls `sheets`).
"""
from pathlib import Path

try:
    import numpy as np
    from PIL import Image, ImageDraw, ImageFont
    from scipy.ndimage import gaussian_filter, zoom
except ImportError:  # inside Blender
    pass

DEPTH = 0.0011
M = 2600
INK, OR, LIGHT, FADED = (30, 23, 17), (30, 27, 25), (236, 196, 122), (206, 156, 62)


def sheets(out, views):
    """The list the bake takes, for views of `name: (face, u range, v range, within)`."""
    return [dict(image=str(out / f"{n}.png"), height=str(out / f"{n}_h.png"), face=face, u=u, v=v, on="plate", depth=DEPTH,
                 within=within) for n, (face, u, v, within) in views.items()]


class View:
    def __init__(self, out, views, name, flip=False):
        self.out, self.name, self.flip = Path(out), name, flip
        self.out.mkdir(exist_ok=True)
        self.rng = np.random.default_rng(5)
        _, (self.u0, self.u1), (self.v0, self.v1), _ = views[name]
        size = (int((self.u1 - self.u0) * M), int((self.v1 - self.v0) * M))
        self.col, self.h = Image.new("RGBA", size, (*INK, 0)), Image.new("L", size, 128)
        self.c, self.g = ImageDraw.Draw(self.col), ImageDraw.Draw(self.h)

    def p(self, pts):
        return [((u - self.u0) * M, (self.v1 - v) * M) for u, v in pts]

    def line(self, *pts, w=0.0013):
        q, w = self.p(pts), max(2, round(w * M))
        self.c.line(q, fill=(*INK, 235), width=w, joint="curve")
        self.g.line(q, fill=40, width=w, joint="curve")
        self.c.line([(x + 2.6, y + 2.6) for x, y in q], fill=(*LIGHT, 120), width=2, joint="curve")

    def dots(self, *pts, r=0.0032):
        for (x, y), rr in ((self.p([q])[0], r * M) for q in pts):
            self.c.ellipse((x - rr, y - rr, x + rr, y + rr), fill=(120, 100, 86, 255), outline=(*INK, 255), width=2)
            self.c.line((x - rr * .55, y - rr * .35, x + rr * .55, y + rr * .35), fill=(*INK, 255), width=2)
            self.g.ellipse((x - rr, y - rr, x + rr, y + rr), fill=80)

    def slot(self, u, v, hu, hv):
        (x0, y0), (x1, y1) = self.p([(u - hu, v + hv), (u + hu, v - hv)])
        r = min(x1 - x0, y1 - y0) / 2
        self.c.rounded_rectangle((x0, y0, x1, y1), r, fill=(*INK, 255))
        self.g.rounded_rectangle((x0, y0, x1, y1), r, fill=10)

    def hazard(self, u, v, n, w=0.011, h=0.016, rgb=OR):
        for i in range(n):
            x = u + i * w * 1.7
            self.c.polygon(self.p([(x, v), (x + w, v), (x + w + h * .6, v + h), (x + h * .6, v + h)]), fill=(*rgb, 255))

    def fill(self, pts, rgb=OR):
        self.c.polygon(self.p(pts), fill=(*rgb, 255))

    def write(self, u, v, s, h, rgb=INK):
        try:
            f = ImageFont.truetype("arialbd.ttf", int(h * M * 1.25))
        except OSError:
            f = ImageFont.load_default(int(h * M * 1.25))
        t = Image.new("L", (int(len(s) * h * M * 1.1) + 20, int(h * M * 1.8)), 0)
        ImageDraw.Draw(t).text((t.width / 2, t.height / 2), s, font=f, fill=255, anchor="mm")
        if self.flip:
            t = t.transpose(Image.FLIP_LEFT_RIGHT)
        x, y = self.p([(u, v)])[0]
        self.col.paste(Image.new("RGBA", t.size, (*rgb, 255)), (int(x - t.width / 2), int(y - t.height / 2)), t)

    def save(self):
        a = np.asarray(self.col, float)
        H, W = a.shape[:2]

        def noise(cell):
            n = gaussian_filter(self.rng.standard_normal((H // 4 + 2, W // 4 + 2)), cell / 8)
            n = (n - n.mean()) / n.std()
            return np.clip(0.5 + 0.22 * zoom(n, 4, order=1)[:H, :W], 0, 1)

        # the marks wear away in places
        al = a[..., 3] * np.clip((0.80 - noise(26) * 0.6 - noise(9) * 0.4) * 9, 0.12, 1)
        Image.fromarray(np.dstack([a[..., :3], al]).astype("uint8")).save(self.out / f"{self.name}.png", optimize=True)
        self.h.save(self.out / f"{self.name}_h.png", optimize=True)
