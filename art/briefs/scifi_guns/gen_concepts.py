"""Concept pictures for the high-level guns (local Krea2 through ComfyUI, tools/comfy_gen.py). Original designs only.
Run: python gen_concepts.py [name ...] [--seeds 11,12]     existing pictures are skipped; output in raw/"""
import os, subprocess, sys
HERE = os.path.dirname(os.path.abspath(__file__)); ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
VIEW = ("Exact side profile product view of one single futuristic firearm, the whole gun in frame, muzzle pointing right, "
        "stock on the left, centred, on a plain dark navy blue studio background with soft light. ")
STYLE = (" Stylized near-future 2060s video game weapon, clean chunky hard-surface shapes with generous bevels, readable "
         "bold silhouette, matte graphite metal and bone-white polymer panels, small real screws, seams and edge wear, "
         "hand-painted game texture, functional and heavy, believable engineering. No text, no letters, no numbers, no "
         "logos, no screens, no hands, no people.")
GUNS = {
 "narwhal": "A huge alien-looking railgun with NO round barrel: the front half is a giant two-pronged tuning fork, two long flat thick graphite blades, one above the other, with a wide open empty air gap between them that you can see straight through, pale icy-blue light glowing along the inner edges of the gap, copper-wound square coils clamping the blades together at three points, a big round capacitor drum at the back of the body, a bone-white armoured shell and shoulder stock. No scope, no magazine, no bipod, no muzzle brake.",
 "cuttlefish_short": "A very compact transforming submachine gun folded shut: a blunt stubby body where three nested square sleeves are pushed inside each other, bone-white shingled armour plates overlap tightly along the sides like closed fish scales, thin coral lines in the joints, a round rotary hinge in the middle of the body, polished steel guide rods, the stock folded away flat against the body, small box magazine, very short barrel.",
 "remora": "A compact heavy carbine that fires liquid: a clear glass tube filled with glowing violet liquid runs along "
           "the top of the body inside a protective cage, a short wide ceramic nozzle ringed with cooling fins at the "
           "muzzle, a braided steel hose leaves the bottom of the grip and hangs down with a metal coupling at its end, "
           "bone-white rounded shell, graphite frame, stubby stock.",
 "cuttlefish": "A transforming rifle opened out to full length: a very long barrel made of three nested square sleeves that telescope out of each other, thin glowing coral lines in the joints between the sleeves, bone-white shingled armour plates fanned open along the sides like fish scales, exposed polished steel guide rods, a round rotary hinge in the middle of the body, a slim folding stock, small box magazine.",
 "eel": "A short stocky electric arc gun: the front opens into three curved copper prongs around a dark ceramic core with "
        "a small teal electric arc between the prong tips, a fat ribbed insulator collar behind them, a chunky battery "
        "pack under the front as a foregrip, thick rubber cable from the battery to the body, graphite and bone-white "
        "panels, short padded stock.",
 "kingfisher": "A short fat airburst grenade rifle: a very wide stubby large-calibre cannon muzzle as thick as the body with an open dark bore and a heavy ring, a boxy bullpup body, a wide curved magazine with a window showing fat rounded shells, a big boxy rangefinder with one large teal glass lens on top, bone-white shell with a deep teal stripe, graphite rail.",
}
if __name__ == "__main__":
    a = sys.argv[1:]; seeds = [11, 12]
    if "--seeds" in a: i = a.index("--seeds"); seeds = [int(s) for s in a[i + 1].split(",")]; del a[i:i + 2]
    for n in a or GUNS:
        for s in seeds:
            out = os.path.join(HERE, "raw", f"{n}_s{s}.png")
            if not os.path.exists(out):
                subprocess.run([sys.executable, os.path.join(ROOT, "tools", "comfy_gen.py"), "--prompt", VIEW + GUNS[n] + STYLE,
                                "--out", out, "--w", "1344", "--h", "768", "--seed", str(s)], check=True)
