"""Rough mock-ups of the orb SMG for the generator to finish (gen_orb_guns.py mock_a): our own closed short body with a thumb hole and a flat top (the
idea of a P90, not its shape), with the ring, sight and nose cut from the picked rifle (orb_rifle_2.jpg).  python smg_mock.py -> raw/smg_mock_<a|b|c>.jpg"""
import os
from PIL import Image, ImageChops, ImageDraw, ImageFilter
H = os.path.dirname(os.path.abspath(__file__)); S = 3; W, HH = 1344, 768
R = Image.open(os.path.join(H, "orb_rifle_2.jpg")).convert("RGB")
RC, RR = (603, 352), 121                                    # the rifle's ring: centre and outer radius


def mask(poly, blur=5):
    """A polygon with rounded corners."""
    m = Image.new("L", (W * S, HH * S)); ImageDraw.Draw(m).polygon([(x * S, y * S) for x, y in poly], fill=255)
    return m.filter(ImageFilter.GaussianBlur(blur * S)).point(lambda v: 255 if v > 127 else 0).resize((W, HH), Image.LANCZOS)


def shell(im, poly, top, low, holes=(), edge=7):
    """A bevelled shell: lit from above, with a soft dark edge below."""
    m = mask(poly)
    for h in holes: m = ImageChops.subtract(m, mask(h, 9))
    ys = [y for _x, y in poly]; a, b = min(ys), max(ys); g = Image.new("RGB", (1, HH))
    for y in range(HH):
        k = min(max((y - a) / (b - a), 0), 1); g.putpixel((0, y), tuple(int(t + (l - t) * k) for t, l in zip(top, low)))
    im.paste(Image.new("RGB", (W, HH), (10, 11, 14)), (0, 3), m.filter(ImageFilter.GaussianBlur(3)))
    im.paste(g.resize((W, HH)), (0, 0), m)
    lit = ImageChops.subtract(m, ImageChops.offset(m, 0, edge)); dark = ImageChops.subtract(m, ImageChops.offset(m, 0, -edge))
    im.paste(tuple(min(255, t + 22) for t in top), (0, 0), lit.filter(ImageFilter.GaussianBlur(1.2)))
    im.paste(tuple(int(l * 0.62) for l in low), (0, 0), ImageChops.multiply(dark.filter(ImageFilter.GaussianBlur(1.5)), m))


WHITE, WLOW, BLACK, BLOW = (222, 219, 211), (176, 173, 167), (46, 47, 51), (24, 25, 28)
BACK = Image.new("RGB", (W, HH), (6, 11, 25))
THUMB = [(470, 408), (572, 408), (548, 512), (480, 500)]
TRIG = [(640, 410), (730, 410), (722, 486), (628, 486)]
FRONT = [(800, 440), (900, 440), (876, 530), (792, 522)]


def build(ring):
    im = BACK.copy()
    n = R.crop((1130, 218, 1318, 446)); n = n.resize((int(n.width * .86), int(n.height * .86)), Image.LANCZOS)      # the nose: the ends of the rifle's beams
    im.paste(n, (930, 252))
    shell(im, [(262, 262), (960, 262), (985, 300), (985, 420), (930, 462), (905, 560), (800, 566), (764, 512), (640, 520), (590, 600), (470, 590), (420, 526), (262, 520)],
          BLACK, BLOW, (THUMB, TRIG, FRONT))
    shell(im, [(276, 246), (470, 246), (500, 262), (486, 352), (440, 400), (440, 470), (400, 508), (276, 500)], WHITE, WLOW)            # rear shell: the shoulder rest
    shell(im, [(486, 246), (930, 246), (962, 276), (962, 330), (760, 340), (720, 384), (520, 384), (498, 350)], WHITE, WLOW)            # top shell
    shell(im, [(596, 396), (622, 396), (606, 500), (570, 588), (486, 580), (456, 540), (546, 536), (580, 470)], WHITE, WLOW)            # grip
    shell(im, [(770, 400), (950, 356), (962, 412), (918, 450), (890, 552), (806, 556), (790, 536), (870, 532), (896, 446), (778, 440)], WHITE, WLOW)   # front hold
    shell(im, [(248, 268), (272, 256), (272, 512), (248, 500)], BLACK, BLOW)                                              # butt pad
    d = ImageDraw.Draw(im)
    for x, y in ((300, 476), (300, 270), (520, 268), (900, 268), (592, 420), (520, 560), (930, 400), (840, 544)):
        d.ellipse((x - 6, y - 6, x + 6, y + 6), fill=(70, 70, 72)); d.ellipse((x - 3, y - 3, x + 3, y + 3), fill=(24, 24, 26))
    for x, y in ((330, 262), (790, 262)): d.rounded_rectangle((x, y, x + 58, y + 9), 4, fill=(30, 31, 35))
    d.line([(296, 440), (380, 440), (412, 408)], fill=(120, 118, 114), width=2); d.line([(560, 366), (700, 366), (735, 326), (940, 320)], fill=(120, 118, 114), width=2)
    k = {"a": 0.86, "b": 0.86, "c": 0.80}[ring]; x, y = {"a": (372, 368), "b": (612, 322), "c": (846, 330)}[ring]; r = RR + 4
    c = R.crop((RC[0] - r, RC[1] - r, RC[0] + r, RC[1] + r)).resize((int(2 * r * k),) * 2, Image.LANCZOS)
    m = Image.new("L", (c.width * 4,) * 2); ImageDraw.Draw(m).ellipse((8, 8, c.width * 4 - 8, c.width * 4 - 8), fill=255)
    im.paste(c, (x - c.width // 2, y - c.width // 2), m.resize(c.size, Image.LANCZOS))
    s = R.crop((430, 108, 700, 226)); sx = {"a": 560, "b": 500, "c": 500}[ring]                                           # the sight
    sm = s.convert("L").point(lambda v: 255 if v > 26 else 0).filter(ImageFilter.MaxFilter(3))
    im.paste(s, (sx, {"a": 138, "b": 112, "c": 138}[ring]), sm)
    im.save(os.path.join(H, "raw", f"smg_mock_{ring}.jpg"), quality=95)


for q in "abc": build(q)
