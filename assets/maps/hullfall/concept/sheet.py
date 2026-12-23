"""The labelled cutaway sheet from long_patience.py's pictures: python sheet.py <pictures folder>"""
import sys, os
from PIL import Image, ImageDraw, ImageFont
D = sys.argv[1]; o = lambda n: Image.open(os.path.join(D, n + ".png")).convert("RGB"); F = lambda s, b=True: ImageFont.truetype("C:/Windows/Fonts/" + ("segoeuib.ttf" if b else "segoeui.ttf"), s)
W = 2400; c = o("cutaway").resize((W, 512)).crop((0, 90, W, 430)); S = Image.new("RGB", (W, 1960), (37, 48, 82)); S.paste(c, (0, 210)); d = ImageDraw.Draw(S)
d.text((40, 18), "LONG PATIENCE, cut open", font=F(50), fill="white"); d.text((680, 34), "640 m long, 96 m wide, 74 m high", font=F(32, False), fill="#ffd9a0")
X = lambda x: 1200 + (x - 240) * W / 500                                                                    # a model x on the sheet
for x0, x1, t, u in ((62, 125, "ENGINES", ""), (132, 174, "CABINS", ""), (178, 260, "CRYO HALL", "sleepers in racks"), (264, 348, "HUB", "a hall 29 m high"), (352, 434, "CREW DECKS", ""), (438, 476, "COCKPIT", "")):
    a, b = X(x0), X(x1); d.line((a, 200, b, 200), fill="#ffb35c", width=4); d.text(((a + b) / 2, 150 if not u else 122), t, font=F(30), fill="white", anchor="mt"); u and d.text(((a + b) / 2, 160), u, font=F(24, False), fill="#d5dcf2", anchor="mt")
a, b = X(178), X(434); d.line((a, 562, b, 562), fill="#ffb35c", width=4); d.text(((a + b) / 2, 572), "STORAGE, two decks under everything", font=F(30), fill="white", anchor="mt")
a = X(8); b = a + 163 * .75 * W / 500; d.rounded_rectangle((a, 560, b, 586), 8, fill="#5f7fd0"); d.text((a, 594), "the harbour ship, same scale", font=F(24, False), fill="white")
for i, (n, t) in enumerate((("cut_hub", "The hub, storage below (orange figures are people)"), ("cut_cryo", "The cryo hall"), ("whole_quarter", "The cockpit's big window"), ("wreck_bow", "The nose, crashed over the gorge"))):
    x, y = (i % 2) * 1200, 640 + (i // 2) * 660; S.paste(o(n).resize((1200, 675)).crop((0, 8, 1200, 660)), (x, y)); d.rectangle((x, y, x + d.textlength(t, font=F(28)) + 32, y + 48), fill=(37, 48, 82)); d.text((x + 16, y + 6), t, font=F(28), fill="white")
S.save(os.path.join(D, "cutaway_sheet.png"))
