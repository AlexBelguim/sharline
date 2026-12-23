"""Second round (Alex, 2026-12-23): the first five fit a scaled "dragon" line; the top guns belong to people who fold
space and time. Run: python gen_high_tier.py [name ...] [--seeds 31,32]    existing pictures are skipped; output in raw/"""
import os, subprocess, sys
HERE = os.path.dirname(os.path.abspath(__file__)); ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
VIEW = ("Exact side profile product view of one single handheld weapon, the whole weapon in frame, front pointing right, "
        "shoulder rest on the left, centred, on a plain dark navy blue studio background with soft light. ")
END = " No text, no letters, no numbers, no logos, no screens, no hands, no people."
DRAGON = (" Part of a matching family of guns armoured in large overlapping bone-white ceramic dragon scales, glowing ember "
          "coral light in the gaps between the scales, dark graphite metal frame, clean chunky shapes with bevels, small "
          "screws, seams and edge wear, stylized hand-painted video game weapon." + END)
FOLD = (" A handheld science fiction energy weapon like a small sleek spacecraft, white seamless hull panels over a matte black "
        "core, crisp thin light seams, big simple readable shapes with soft bevels, one short pistol grip with a trigger under the "
        "body and a short shoulder pad at the back. Made by a civilisation that bends space and time. It has no barrel, no wood, no "
        "magazine, no bolt, no hammer, nothing like an old gun. Stylized hand-painted video game weapon, high detail." + END)
GUNS = {
 "drake_carbine": (DRAGON, "A mid-size assault carbine, its whole body and handguard wrapped in rows of overlapping scales that grow larger toward the back, a short ribbed neck behind the muzzle, a curved horn-like stock, a box magazine."),
 "drake_long": (DRAGON, "A long heavy marksman rifle like a sleeping dragon, a long slim barrel shroud of overlapping scales tapering to a blunt muzzle, some scales lifted open like a raised crest to let heat out, ridged spine along the top, solid stock."),
 "drake_shotgun": (DRAGON, "A short brutal futuristic wide-mouthed scatter gun with a boxy sci-fi graphite body, a square blunt muzzle as thick as the body with coral light deep inside, bone-white rounded shingled armour scales with coral glowing edges in neat rows over the front half and pump grip, skeleton stock."),
 "fold_lens": (FOLD, "A chunky white body whose whole front is one large thick upright ring seen at a slight angle, a small perfectly black sphere hovers in the centre of the ring with a bright bent halo of light around it like a black hole, and the background around the sphere is visibly warped in circles."),
 "fold_door": (FOLD, "TWO SEPARATE OBJECTS with a wide gap of empty dark background between them. On the left: a compact white grip unit that ends in a tall flat glowing violet rectangular doorway frame. Far to the right: a white pointed nose piece floating alone, coming out of its own tall flat glowing violet rectangular doorway frame. The middle of the weapon is missing."),
 "fold_echo": (FOLD, "A long smooth arrow-shaped white hull, with three translucent glowing amber hologram copies of the same hull shifted behind and above it like after-images of a moving object, the copies fading away one by one, an open hourglass-shaped amber light core in the middle of the body."),
 "fold_origami": (FOLD, "The front is a cluster of large sharp folded triangular white plates opened like a paper flower, floating free without touching, and between the plates there is a window into deep space full of stars and a teal nebula, teal light leaks from every fold."),
 "fold_well": (FOLD, "The front is two long curved white claws above and below with open air between them, holding a floating dense black sphere, broken rock pieces circle the sphere in a thin glowing blue ring, blue light on the inner sides of the claws."),
}
if __name__ == "__main__":
    a = sys.argv[1:]; seeds = [31, 32]
    if "--seeds" in a: i = a.index("--seeds"); seeds = [int(s) for s in a[i + 1].split(",")]; del a[i:i + 2]
    for s in seeds:
        for n in a or GUNS:
            out = os.path.join(HERE, "raw", f"{n}_s{s}.png")
            if not os.path.exists(out):
                subprocess.run([sys.executable, os.path.join(ROOT, "tools", "comfy_gen.py"), "--prompt", VIEW + GUNS[n][1] + GUNS[n][0],
                                "--out", out, "--w", "1344", "--h", "768", "--seed", str(s)], check=True)
