"""Draws the side sheets (system Python with Pillow + numpy): height, paint and polish seen from the left, the right
and the top of a gun, at 10 pixels per mm. See gunlib.Sheets for how they are laid on the parts."""
import math
import os

import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont

HERE = os.path.dirname(os.path.abspath(__file__))
FONTS = os.path.abspath(os.path.join(HERE, "..", "..", "..", "game", "assets", "fonts"))
PX = 10000.0          # pixels per metre
DEPTH = 0.0008        # metres for the full 0..255 range; 128 is flat


class Side:
    """One view. Coordinates in metres: u along the gun (y for the side views), v up."""

    def __init__(self, box, flip=False):
        self.box, self.flip = box, flip
        self.w, self.h = round((box[1] - box[0]) * PX), round((box[3] - box[2]) * PX)
        self.height = Image.new("L", (self.w, self.h), 128)
        self.paint = Image.new("L", (self.w, self.h), 0)
        self.polish = Image.new("L", (self.w, self.h), 0)
        self.dh, self.dp, self.dq = (ImageDraw.Draw(i) for i in (self.height, self.paint, self.polish))

    def p(self, u, v):
        x = (u - self.box[0]) * PX
        return (self.w - x if self.flip else x, (self.box[3] - v) * PX)

    def _lv(self, depth):
        return int(round(max(0, min(255, 128 + depth / DEPTH * 255))))

    def groove(self, pts, width=0.0005, depth=-0.00028, closed=False):
        q = [self.p(*a) for a in pts]
        if closed:
            q += q[:2]
        self.dh.line(q, fill=self._lv(depth), width=max(1, round(width * PX)), joint="curve")

    def rrect(self, u0, u1, v0, v1, r=0.002, depth=-0.0002, line=None, layer="h"):
        (x0, y0), (x1, y1) = self.p(u0, v1), self.p(u1, v0)
        b = [min(x0, x1), y0, max(x0, x1), y1]
        if line:
            self.dh.rounded_rectangle(b, r * PX, outline=self._lv(depth), width=max(1, round(line * PX)))
        elif layer == "h":
            self.dh.rounded_rectangle(b, r * PX, fill=self._lv(depth))
        else:
            self.dp.rounded_rectangle(b, r * PX, fill=int(depth))

    def poly(self, pts, depth=-0.0002, layer="h"):
        q = [self.p(*a) for a in pts]
        if layer == "h":
            self.dh.polygon(q, fill=self._lv(depth))
        else:
            self.dp.polygon(q, fill=int(depth))

    def disc(self, u, v, r, depth, layer="h"):
        x, y = self.p(u, v)
        b = [x - r * PX, y - r * PX, x + r * PX, y + r * PX]
        (self.dh if layer == "h" else self.dp).ellipse(b, fill=self._lv(depth) if layer == "h" else int(depth))

    def screw(self, u, v, r=0.0022, sides=6, turn=0.3):
        """A flush socket screw: a ring gap, the head, a hex or torx socket."""
        self.disc(u, v, r * 1.14, -0.00034)
        self.disc(u, v, r, 0.0)
        x, y = self.p(u, v)
        n = sides * 2 if sides > 4 else sides
        pts = []
        for k in range(n):
            a = turn + 2 * math.pi * k / n
            rr = r * (0.56 if (k % 2 == 0 or sides <= 4) else 0.42)
            pts.append((x + rr * PX * math.cos(a), y + rr * PX * math.sin(a)))
        self.dh.polygon(pts, fill=self._lv(-0.0004))

    def text(self, u, v, s, size=0.004, depth=-0.00022, paint=0, font="BarlowCondensed-Bold.ttf", anchor="lm",
             spacing=0.0):
        """Engraved (depth) and / or paint-filled (paint 0..255) text, `size` metres tall capitals."""
        f = ImageFont.truetype(os.path.join(FONTS, font), max(6, round(size / 0.70 * PX)))
        x, y = self.p(u, v)
        if spacing:
            w = sum(f.getlength(c) + spacing * PX for c in s)
            x -= {"l": 0, "m": w / 2, "r": w}[anchor[0]]
            for c in s:
                self._put(x, y, c, f, depth, paint, "l" + anchor[1])
                x += f.getlength(c) + spacing * PX
        else:
            self._put(x, y, s, f, depth, paint, anchor)

    def _put(self, x, y, s, f, depth, paint, anchor):
        if depth:
            self.dh.text((x, y), s, fill=self._lv(depth), font=f, anchor=anchor)
        if paint:
            self.dp.text((x, y), s, fill=int(paint), font=f, anchor=anchor)

    def ribs(self, u0, u1, v0, v1, pitch, width, depth, along="u"):
        a0, a1 = (v0, v1) if along == "u" else (u0, u1)
        n = int(round((a1 - a0) / pitch))
        for k in range(n + 1):
            a = a0 + (a1 - a0) * k / max(n, 1)
            self.groove([(u0, a), (u1, a)] if along == "u" else [(a, v0), (a, v1)], width, depth)

    def image(self, soft=1.3):
        h = self.height.filter(ImageFilter.GaussianBlur(soft))
        p = self.paint.filter(ImageFilter.GaussianBlur(0.6))
        return Image.merge("RGBA", (h, p, self.polish, Image.new("L", (self.w, self.h), 255)))

    def save(self, path, as_top=False):
        im = self.image()
        if as_top:                  # drawn with -x to the right and -y up; laid out as u = y, v = x
            im = im.transpose(Image.Transpose.TRANSPOSE)
        im.save(path, compress_level=3)
        print("wrote", path, im.size)


def scratches(path, size=2048, seed=5):
    """A tiling mask: fine scratches in R, soft smudges in G."""
    rng = np.random.default_rng(seed)
    im = Image.new("L", (size * 2, size * 2), 0)
    d = ImageDraw.Draw(im)

    def line(x, y, a, ln, w, lv):
        bend = rng.normal(0, 0.10)
        pts = []
        for k in range(9):
            t = k / 8
            pts.append((x + ln * t * math.cos(a + bend * t), y + ln * t * math.sin(a + bend * t)))
        for ox in (-2 * size, 0, 2 * size):
            for oy in (-2 * size, 0, 2 * size):
                d.line([(px + ox, py + oy) for px, py in pts], fill=lv, width=w)
    main = rng.uniform(0, math.pi)
    for _ in range(170):
        a = rng.normal(main, 0.5) if rng.random() < 0.6 else rng.uniform(0, math.pi)
        line(*rng.uniform(0, 2 * size, 2), a, rng.gamma(2.0, 120), int(rng.choice([2, 3, 3, 5])),
             int(rng.integers(90, 255)))
    s = im.resize((size, size), Image.Resampling.LANCZOS)
    f = np.fft.fft2(rng.normal(size=(size, size)))
    k = np.hypot(np.fft.fftfreq(size)[:, None] * 1.6, np.fft.fftfreq(size)[None]) * size
    g = np.fft.ifft2(f * np.exp(-((k - 7) / 9.0) ** 2)).real
    g = np.clip((g - np.percentile(g, 45)) / (np.percentile(g, 99) - np.percentile(g, 45)), 0, 1)
    g = Image.fromarray((g * 255).astype(np.uint8))
    Image.merge("RGB", (s, g, Image.new("L", (size, size)))).save(path)
    print("wrote", path)


if __name__ == "__main__":
    os.makedirs(os.path.join(HERE, "textures"), exist_ok=True)
    scratches(os.path.join(HERE, "textures", "scratches.png"))
