"""What makes each gun type readable from its outline, to one scale (own generic outlines, not any one gun; lengths are typical
ones). Orange = the cue people know the type by. Writes type_outlines.jpg. The units are millimetres, muzzle to the right."""
import glob, os
from PIL import Image, ImageDraw, ImageFont
HERE = os.path.dirname(os.path.abspath(__file__))
F = glob.glob(os.path.join(HERE, "../../../game/assets/**/BarlowCondensed-*.ttf"), recursive=True)
B = next(f for f in F if f.endswith("-Bold.ttf")); R = next((f for f in F if "SemiBold" in f or "Medium" in f), B)
GREY, CUE, INK, DIM = (150, 160, 178), (240, 150, 60), (240, 236, 226), (170, 178, 194)
# name, length, words, [(cue?, polygon)]: y up, 0 = the line of the shot
G = [
 ("SMG", 680, ["Short. The hands sit close together,", "with little gun in front of them.", "One straight stick of ammo below."],
  [(0, [(0, 20), (12, 22), (12, -62), (0, -62)]), (0, [(12, 16), (200, 14), (200, 0), (12, 0)]), (0, [(12, -40), (200, -12), (200, 0), (12, -26)]),
   (0, [(195, 30), (440, 30), (450, 24), (450, -28), (195, -28)]), (0, [(222, -26), (262, -26), (250, -126), (206, -120)]), (0, [(262, -28), (330, -28), (330, -52), (262, -52)]),
   (1, [(345, -28), (382, -28), (390, -205), (353, -208)]), (0, [(450, 26), (600, 22), (600, -30), (450, -34)]), (1, [(600, 10), (680, 10), (680, -10), (600, -10)]), (0, [(560, 22), (578, 22), (574, 48), (564, 48)]), (0, [(225, 30), (250, 30), (246, 48), (230, 48)])]),
 ("Rifle", 850, ["Three even parts: shoulder, body, front.", "The front hand sits halfway along.", "Curved ammo just ahead of the trigger."],
  [(0, [(0, 22), (20, 26), (215, 22), (215, -10), (90, -26), (20, -92), (0, -90)]), (0, [(210, 34), (455, 34), (455, -34), (210, -30)]), (0, [(240, -30), (285, -30), (262, -135), (212, -126)]),
   (0, [(285, -32), (352, -34), (352, -58), (285, -56)]), (1, [(358, -34), (418, -34), (424, -90), (446, -168), (392, -182), (366, -100)]), (0, [(455, 32), (690, 26), (690, -26), (455, -30)]),
   (0, [(690, 9), (850, 9), (850, -9), (690, -9)]), (0, [(290, 34), (420, 34), (412, 64), (300, 64)]), (0, [(655, 24), (675, 24), (670, 58), (660, 58)])]),
 ("Shotgun", 1000, ["A thick double front: tube over tube.", "A fat sliding grip for the front hand.", "Nothing hangs below, and a wide mouth."],
  [(0, [(0, 6), (300, 28), (300, -22), (240, -40), (150, -46), (24, -118), (0, -114)]), (0, [(295, 34), (520, 34), (520, -34), (295, -30)]), (0, [(330, -30), (410, -32), (400, -58), (340, -58)]),
   (1, [(520, 30), (985, 30), (985, 2), (520, 2)]), (1, [(520, -4), (930, -4), (930, -32), (520, -32)]), (1, [(590, 2), (790, 2), (780, -50), (600, -50)]), (0, [(985, 36), (1000, 36), (1000, -4), (985, -4)])]),
 ("Sniper", 1270, ["The longest and thinnest front.", "A big sight high above the body.", "A long flat rest under the front."],
  [(0, [(0, 14), (30, 20), (250, 22), (330, 12), (330, -34), (260, -120), (215, -112), (240, -44), (150, -48), (30, -106), (0, -102)]), (0, [(325, 28), (590, 28), (590, -36), (325, -36)]),
   (0, [(330, -36), (400, -36), (396, -60), (336, -60)]), (0, [(430, -36), (500, -36), (500, -86), (434, -82)]), (1, [(580, -4), (840, -8), (840, -40), (580, -40)]), (1, [(590, 14), (1210, 9), (1210, -9), (590, -8)]), (0, [(1205, 16), (1270, 16), (1270, -16), (1205, -16)]),
   (1, [(340, 44), (400, 44), (415, 52), (560, 52), (585, 40), (640, 40), (640, 92), (585, 92), (560, 80), (415, 80), (400, 88), (340, 88)]), (0, [(420, 26), (436, 26), (436, 54), (420, 54)]), (0, [(540, 26), (556, 26), (556, 54), (540, 54)])]),
 ("Heavy", 1035, ["The deepest body, heavy at the front.", "A big box of ammo below it.", "A handle on top to carry it by."],
  [(0, [(0, 34), (220, 34), (220, -30), (120, -34), (24, -100), (0, -98)]), (0, [(215, 52), (560, 52), (560, -52), (215, -44)]), (0, [(250, -44), (298, -44), (276, -150), (226, -140)]), (0, [(298, -46), (366, -48), (366, -72), (298, -70)]),
   (1, [(384, -50), (548, -50), (548, -196), (384, -196)]), (0, [(560, 40), (770, 34), (770, -44), (560, -46)]), (0, [(770, 15), (1035, 15), (1035, -15), (770, -15)]), (0, [(985, 22), (1035, 22), (1035, -22), (985, -22)]),
   (1, [(460, 50), (478, 50), (500, 100), (640, 100), (640, 124), (488, 124)]), (0, [(780, -40), (800, -40), (770, -180), (752, -180)])]),
 ("Pistol", 220, ["Only one hand and no shoulder rest.", "The grip is the ammo."],
  [(0, [(0, 26), (214, 26), (220, 20), (220, -8), (0, -8)]), (1, [(18, -8), (82, -8), (58, -126), (-2, -120)]), (0, [(82, -8), (136, -8), (130, -40), (82, -40)])]),
]
S, W, RH = 2, 1800, 345
im = Image.new("RGB", (W * S, (RH * 3 + 90) * S), (14, 20, 34)); d = ImageDraw.Draw(im)
f = lambda p, z: ImageFont.truetype(p, z * S)
d.text((34 * S, 22 * S), "What the outline tells you, all to the same scale", font=f(B, 40), fill=INK)
d.rectangle([1395 * S, 36 * S, 1425 * S, 58 * S], fill=CUE); d.text((1436 * S, 30 * S), "what gives the type away", font=f(R, 28), fill=DIM)
K = 0.60
for i, (n, ln, words, polys) in enumerate(G):
    x0, y0 = (34 + (i % 2) * 900), 90 + (i // 2) * RH
    for cue in (0, 1):
        for c, p in polys:
            if c == cue: d.polygon([((x0 + x * K) * S, (y0 + 110 - y * K) * S) for x, y in p], fill=CUE if c else GREY)
    d.text((x0 * S, (y0 + 4) * S), n, font=f(B, 34), fill=INK)
    tx = x0 if n != "Pistol" else x0
    for k, w in enumerate(words): d.text((tx * S, (y0 + 244 + k * 28) * S), w, font=f(R, 25), fill=DIM)
im.resize((W, RH * 3 + 90), Image.LANCZOS).save(os.path.join(HERE, "type_outlines.jpg"), quality=92)
