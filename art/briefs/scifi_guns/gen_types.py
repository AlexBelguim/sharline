"""Third round (Alex, 2026-12-23): Horizon is the high-tier pistol; the high tier needs the other gun types in its style.
Run: python gen_types.py [name ...] [--seeds 71,72]    existing pictures are skipped; output in raw/"""
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import gen_high_tier as g
STYLE = (" A handheld science fiction weapon like a small sleek spacecraft: smooth white hull panels over a matte black core, crisp "
         "thin panel seams, a few tiny dark slots, big simple readable shapes with soft bevels. Made by a civilisation that bends "
         "space and time. It has no wood, no magazine, no bolt, no scope, nothing like an old gun. Stylized hand-painted video game "
         "weapon, high detail." + g.END)
ORB = " A perfectly smooth glossy black orb the size of a fist hovers without touching anything in a big round open hole through the body, you see the background through the hole around it, with a {c} glow around the orb."
G = {
 "o_smg": "A compact stubby two-handed energy weapon: short white body, folding shoulder stock at the back, rear grip with trigger, second angled grip at the front." + ORB.format(c="soft teal") + " Its nose is a fan of sharp folded triangular white plates opened like an origami flower, with a starry teal nebula visible between the plates.",
 "o_rifle": "A long two-handed energy weapon with a thick horizontal white body as long as an arm, a closed white shoulder stock, rear grip with trigger, smooth handguard." + ORB.format(c="warm pink") + " The nose is a long open two-pronged fork, and three translucent glowing copies of the fork are shifted above it one after another like after-images.",
 "o_shotgun": "A thick short two-handed energy weapon, very wide body, white shoulder stock, rear grip with trigger, chunky ribbed white sleeve under the front for the second hand." + ORB.format(c="hot red") + " The front is a huge flared open horn much taller than the body, with thin glowing curved wave rings rippling out of it.",
 "o_sniper": "An extremely long slender two-handed energy lance, white shoulder stock with cheek rest, rear grip with trigger, very long thin tapering white body reaching across the whole picture." + ORB.format(c="magenta") + " Near the front the long body is cut off by a gap of empty air, a small thin glowing rectangular doorway frame on each side of the gap, and the needle-thin white tip floats alone beyond it.",
 "o_heavy": "A massive two-handed cannon, bulky white armoured body with a top carry handle, thick shoulder rest, rear grip with trigger and a big side grip at the front. The front is three huge curved white claws holding a very large smooth glossy black orb that floats between them with a bright red glow around it, broken rocks circle the orb in a thin glowing ring.",
}
for k, v in G.items(): g.GUNS[k] = (STYLE, v)
g.GUNS["t_dragon_pistol"] = (g.DRAGON, "A futuristic heavy one-handed pistol, boxy graphite sci-fi slide, square muzzle with coral light deep inside, neat rows of large rounded overlapping bone-white armour scales with thin glowing coral orange gaps covering the frame under the slide and the grip, no stock.")
TOP = "Close product picture on a plain dark navy blue studio background with soft light, stylized hand-painted video game items, high detail. "
g.GUNS["orb_colours"] = (g.END, "Four identical perfectly smooth glossy black glass orbs floating in one horizontal row with wide even spacing. The first orb has a soft white glowing rim, the second a hot red glowing rim, the third a teal glowing rim, the fourth a magenta pink glowing rim.")
g.GUNS["orb_rings"] = (g.END, "Three identical perfectly smooth glossy black glass orbs with a soft teal rim floating in one horizontal row with wide even spacing. Around the first orb circles one thin white metal ring, around the second orb circle two thin white metal rings, around the third orb circle three thin white metal rings.")
VIEWS = {"orb_colours": TOP, "orb_rings": TOP}
if __name__ == "__main__":
    import subprocess
    a = sys.argv[1:]; seeds = [71, 72]
    if "--seeds" in a: i = a.index("--seeds"); seeds = [int(s) for s in a[i + 1].split(",")]; del a[i:i + 2]
    for s in seeds:
        for n in a or [*G, "t_dragon_pistol"]:
            out = os.path.join(g.HERE, "raw", f"{n}_s{s}.png")
            if not os.path.exists(out):
                subprocess.run([sys.executable, os.path.join(g.ROOT, "tools", "comfy_gen.py"), "--prompt", VIEWS.get(n, g.VIEW) + g.GUNS[n][1] + g.GUNS[n][0],
                                "--out", out, "--w", "1344", "--h", "768", "--seed", str(s)], check=True)
