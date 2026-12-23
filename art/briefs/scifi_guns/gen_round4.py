"""Fourth round (Alex, 2026-12-23): pistol (Horizon) and sniper (Doorway) are good, the heavy is close, SMG, rifle and
shotgun were bad: ordinary guns with an effect on the front. Here the orb and the empty space around it ARE the gun.
Run: python gen_round4.py [name ...] [--seeds 101]    existing pictures are skipped; output in raw/"""
import os, subprocess, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import gen_high_tier as g
VIEW = "Exact side profile product view of one single object, whole object in frame, front pointing right, centred, on a plain dark navy blue studio background with soft light. "
STYLE = (" It is a handheld device of an advanced space civilisation. Very simple bold silhouette, only a few big smooth white shell pieces over a thin matte black inner frame, crisp panel seams, a few tiny screws and dark slots, soft bevels, large clean empty openings you can see through. One slim white hand grip with a trigger below. It has no barrel, no muzzle, no receiver, no magazine, no rail, no scope, no spikes, no horn. Stylized hand-painted video game item, high detail." + g.END)
ORB = " A smooth glossy black orb with a soft pale glowing halo floats free in the opening and touches nothing."
G = {
 "smg_a": "A compact device made of one thick smooth white band looped into a lying figure eight: the big front loop is a wide round opening, the smaller rear loop is the open shoulder rest, they cross in the middle above the hand grip. A second short grip under the front loop." + ORB,
 "smg_b": "A compact device made of one thick white band folded into an open triangle pointing forward, like a folded paper ribbon with three sharp folds, a large triangular opening in the middle, the tail of the band runs back as a short thin shoulder rest. A second short grip under the front." + ORB,
 "smg_c": "A compact device made of two thick white crescent moons, one opening forward and one opening backward, overlapping in the middle like two interlocked letters C, a round opening between them, the rear crescent ends as the shoulder rest. A second short grip under the front crescent." + ORB,
 "rifle_a": "A long slim device that is one single stretched white loop, like a very long flat oval link of a chain lying on its side, open all the way through from the shoulder rest at the back to the rounded tip at the front, a long narrow empty slot along its whole length." + ORB + " Two fainter ghost copies of the orb float behind it in the same slot.",
 "rifle_b": "A long device made of two long slim smooth white blades, one above the other and shifted forward, that do not touch each other, a long empty gap between them, joined only at the back by a thin black arc at the shoulder rest." + ORB + " The orb hovers in the middle of the gap.",
 "rifle_c": "A long device made of one thin straight white spine with three open white rings standing on it in a row, the biggest ring at the back above the hand grip and each next ring smaller toward the front, the spine curves down at the back into a slim open shoulder rest." + ORB + " The orb hovers in the biggest ring.",
 "shotgun_a": "A short heavy device whose front is one huge thick white crescent moon standing upright and opening forward, much taller than the rest, like a wide drawn bow, joined by a short thick smooth white arm to an open curved shoulder rest. A second grip under the arm." + ORB + " The large orb hovers in the hollow of the crescent.",
 "shotgun_b": "A short heavy device whose front is one big thick white square frame with rounded corners standing upright like an open window, empty in the middle, and a short thick smooth white arm goes back from it to an open shoulder rest. A second grip under the arm." + ORB + " The large orb hovers in the middle of the window.",
 "shotgun_c": "A short heavy device: behind, a round white open ring with the shoulder rest, and in front of it three separate thick curved white shell plates float one after another like parentheses, each one taller than the one before, with clear empty gaps between them." + ORB + " The orb hovers in the ring.",
 "heavy_a": "A massive two-handed device that is almost only two giant thick smooth white claws, one above and one below, forming a huge open letter C toward the front, behind them a short simple smooth white egg-shaped body with one top carry handle and an open shoulder rest, a side grip under the lower claw." + ORB + " The orb is very large, as big as a head.",
 "heavy_b": "A massive two-handed device that is one huge very thick white ring, broken open at the front with a wide gap, a flat shoulder pad on its rear outer edge, one carry handle on top of the ring, two hand grips below the ring." + ORB + " The orb is very large, as big as a head, in the middle of the ring.",
}
if __name__ == "__main__":
    a = sys.argv[1:]; seeds = [101]
    if "--seeds" in a: i = a.index("--seeds"); seeds = [int(s) for s in a[i + 1].split(",")]; del a[i:i + 2]
    for s in seeds:
        for n in a or G:
            out = os.path.join(g.HERE, "raw", f"r4_{n}_s{s}.png")
            if not os.path.exists(out):
                subprocess.run([sys.executable, os.path.join(g.ROOT, "tools", "comfy_gen.py"), "--prompt", VIEW + G[n] + STYLE,
                                "--out", out, "--w", "1344", "--h", "768", "--seed", str(s)], check=True)
