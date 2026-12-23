"""Second mock-ups of the orb SMG (Alex, 2026-12-23: none of the first three; more of a P90, the orb further forward, because it shoots fast with less gathered energy).
Our own flowing one-piece body with curved hand holes and a long flat cooling block on top; no sight. The ring is cut from the picked rifle.
  python smg_mock2.py -> raw/smg_mock_<d|e|f>.jpg, finished by gen_orb_guns.py mock_d ..."""
import os
import sys
sys.argv = sys.argv[:1]
_s = open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "smg_mock.py"), encoding="utf-8").read()
exec(compile(_s[:_s.index("def build(ring)")], "smg_mock.py", "exec"), globals())


def flow(p, n=14):
    """A smooth closed curve through the points; a point given twice stays a corner."""
    o = []
    for i in range(len(p)):
        a, b, c, d = p[i - 1], p[i], p[(i + 1) % len(p)], p[(i + 2) % len(p)]
        if b == c: continue
        if a == b: a = (2 * b[0] - c[0], 2 * b[1] - c[1])
        for k in range(n):
            t = k / n
            o.append(tuple(0.5 * (2 * b[j] + (c[j] - a[j]) * t + (2 * a[j] - 5 * b[j] + 4 * c[j] - d[j]) * t * t + (3 * b[j] - a[j] - 3 * c[j] + d[j]) * t ** 3) for j in (0, 1)))
    return o


THUMB2 = flow([(505, 420), (560, 398), (612, 420), (606, 480), (560, 522), (512, 500), (494, 458)])
TRIG2 = flow([(694, 420), (740, 404), (792, 420), (800, 470), (770, 520), (716, 516), (688, 474)])


def ring(im, x, y, k):
    r = RR + 4
    c = R.crop((RC[0] - r, RC[1] - r, RC[0] + r, RC[1] + r)).resize((int(2 * r * k),) * 2, Image.LANCZOS)
    m = Image.new("L", (c.width * 4,) * 2); ImageDraw.Draw(m).ellipse((8, 8, c.width * 4 - 8, c.width * 4 - 8), fill=255)
    im.paste(c, (x - c.width // 2, y - c.width // 2), m.resize(c.size, Image.LANCZOS))


def build2(q):
    im = BACK.copy()
    steel, slow = (150, 150, 152), (70, 71, 75)
    cx, cy, k = {"d": (880, 350, 0.84), "e": (930, 338, 0.92), "f": (846, 376, 0.72)}[q]
    if q == "e":                                                              # two short prongs reach out of the ring; the shot forms between them
        shell(im, [(960, 262), (1080, 282), (1092, 304), (1080, 318), (960, 312)], WHITE, WLOW)
        shell(im, [(960, 366), (1080, 360), (1092, 376), (1080, 396), (960, 414)], WHITE, WLOW)
    else:                                                                     # a short stub right in front of the ring
        shell(im, [(940, cy - 26), (1052, cy - 22), (1060, cy), (1052, cy + 22), (940, cy + 26)], steel, slow)
        shell(im, [(1036, cy - 32), (1074, cy - 32), (1074, cy + 32), (1036, cy + 32)], BLACK, BLOW)
    # the body: high flat top, deep rounded back, a belly that swings up between the two hand holes
    shell(im, flow([(250, 270), (300, 238), (300, 238), (900, 238), (900, 238), (985, 290), (996, 372), (958, 440), (900, 470), (868, 540), (806, 582), (735, 572), (690, 556), (640, 588), (566, 606), (500, 566),
                    (420, 528), (320, 530), (262, 490), (240, 380)]), BLACK, BLOW, (THUMB2, TRIG2))
    shell(im, flow([(262, 292), (310, 258), (310, 258), (560, 258), (560, 258), (590, 318), (540, 372), (478, 400), (462, 460), (430, 506), (330, 510), (278, 470), (256, 380)]), WHITE, WLOW)      # rounded back shell
    shell(im, flow([(610, 300), (700, 292), (cx - 90, 300), (cx - 104, 350), (cx - 96, 396), (700, 388), (640, 392), (604, 350)]), WHITE, WLOW)                                                    # flank
    shell(im, flow([(628, 408), (672, 408), (676, 470), (664, 540), (628, 572), (570, 588), (524, 562), (584, 540), (622, 490)]), WHITE, WLOW)                                                     # grip sweep
    shell(im, flow([(820, 440), (884, 452), (892, 480), (862, 532), (806, 566), (742, 556), (790, 530), (818, 484)]), WHITE, WLOW)                                                                 # front hold sweep
    d = ImageDraw.Draw(im)
    shell(im, flow([(236, 262), (236, 262), (262, 250), (262, 250), (268, 380), (276, 500), (276, 500), (252, 494), (252, 494), (232, 380)]), (62, 63, 67), (34, 35, 38))     # rubber shoulder pad: this end rests on the shoulder
    for y in range(290, 480, 24): d.line([(238, y), (258, y + 3)], fill=(20, 21, 24), width=4)
    x1 = {"d": 850, "e": 850, "f": 960}[q]                                    # the long flat cooling block on top (no lit bar: it would read as an ammo gauge)
    d.rounded_rectangle((330, 204, x1, 250), 14, fill=(52, 54, 59), outline=(104, 107, 113), width=3)
    for x in range(362, x1 - 24, 17): d.rounded_rectangle((x, 212, x + 8, 243), 3, fill=(17, 18, 21))
    shell(im, [(300, 214), (344, 204), (344, 254), (300, 254)], WHITE, WLOW)
    ring(im, cx, cy, k)
    for x, y in ((300, 300), (300, 476), (560, 286), (640, 340), (650, 430), (560, 572), (866, 470), (800, 550)):
        d.ellipse((x - 6, y - 6, x + 6, y + 6), fill=(70, 70, 72)); d.ellipse((x - 3, y - 3, x + 3, y + 3), fill=(24, 24, 26))
    d.line([(300, 420), (400, 420), (450, 372), (540, 340)], fill=(120, 118, 114), width=2)
    d.line([(728, 408), (722, 440), (734, 474)], fill=(140, 141, 146), width=13, joint="curve")         # trigger, hanging from the top of the front hole
    im.save(os.path.join(H, "raw", f"smg_mock_{q}.jpg"), quality=95)


for q in "def": build2(q)
