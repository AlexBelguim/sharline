"""Finishes the level 2 mock-ups (level2_mock.py) as paintings with the local generator, the way gen_orb_guns.py does for MOCK. The mock-up decides the outline; the prompt only
asks for finish. No real gun is named, and nothing that should stay away (orbs, rings, light bars) is mentioned, because naming it tends to bring it in.
  python level2_prompts.py rifle smg ... [--boost 1.2] [--seeds 11,12]  -> raw/level2_<type>_b<boost>_s<seed>.png; files that exist are skipped"""
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__)); ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
START = "Turn this rough mock-up into a finished, highly detailed painting of the same {what}. Keep the exact overall silhouette, the proportions and the place of every part: {keep}. "
STYLE = ("Give the off-white hull shells real sculpted volume: thick smooth armour shells with one long crisp crease along the side, bevelled edges, fine panel seams, a few small flush screws and light wear on the "
         "corners, wrapping around the dark graphite frame so that shell and frame flow into each other as one factory-made body. The narrow vermilion red stripe along the lower edge of the shells is flat matte paint. "
         "The dark parts are fine-grained graphite polymer and satin gunmetal with small believable details: pins, a safety lever, moulded grip texture. Calm, clean, practical design with quiet surfaces, all of it "
         "matte paint, polymer and metal under soft studio light from above. Stylized hand-painted video game weapon, premium AAA quality, exact side view, front pointing right, plain dark navy blue studio "
         "background. No text, no logos, no numbers.")
GUNS = {
 "pistol": ("futuristic semi-automatic pistol", "the white slide in two pieces with a raked gap between them, the three slanted cooling cuts in the fixed nose, the short dark barrel end, the low iron sights, the closed trigger guard, "
            "the dark grip with the white spine down its back and the solid dark foot of the magazine",
            "The rear shell is a sliding part with slanted finger grooves and a closed steel ejection cover on top; the short nose shell in front of the gap is fixed to the frame. "),
 "smg": ("short futuristic submachine gun", "the slim one-armed folding stock with its hinge, the two white shells with a raked gap between them, the long straight magazine just ahead of the trigger, the short dark hand stop under the "
         "nose, the short barrel and the small open sight on top",
         "The magazine is one solid closed dark box with smooth sides. The white nose shell slopes down over the barrel, with three slanted cooling cuts. "),
 "rifle": ("futuristic assault rifle", "the open triangular stock with the white cheek shell, the two white shells with a raked gap between them, the curved dark magazine, the dark grip, the dark belly under the front shell, the medium-length "
           "barrel with its muzzle and the small open sight on top",
           "The magazine is one solid closed dark shell with smooth sides. The long front shell has three slanted cooling cuts, and a dark inner frame shows through them. "),
 "shotgun": ("futuristic pump-action shotgun", "the sweeping one-piece stock and hand grip with the white shell along its top, the white body shell, the short white heat shield over the barrel, the thick barrel with its wide mouth above the "
             "second tube, the fat white boat-shaped pump grip and the small red front sight",
             "The pump grip slides on the lower tube and has three long shallow finger grooves. The closed steel ejection cover sits flush in the body shell. The barrel and tube are smooth heavy satin gunmetal. "),
 "sniper": ("long futuristic bolt-action sniper rifle", "the very long thin barrel with its muzzle brake, the big dark scope standing high above the body on two mounts, the raised white cheek rest on two posts, the open stock, the bolt "
            "handle with its round steel knob behind the body shell, the short dark magazine and the long flat dark rest under the slim white front shell",
            "The scope is a plain dark metal tube with a wide front lens hood, one thin red painted band and turned adjustment knobs. The magazine is solid and closed. "),
 "heavy": ("big heavy futuristic machine gun", "the deep body, the dark feed cover between the two white shells, the big rounded ammunition box with its white side shell hanging below it, the carry handle on top, the thick barrel with its "
           "muzzle, the folding two-legged stand, the open stock and the dark grip",
           "The ammunition box is one solid closed hull with a rounded belly, and the feed cover above it is a closed hinged dark steel lid with a stepped panel. The front shell has three large slanted cooling cuts. "
           "It looks heavy, thick and strong. "),
}
PROMPTS = {k: START.format(what=w, keep=p) + extra + STYLE for k, (w, p, extra) in GUNS.items()}


def main():
    a = sys.argv[1:]; opt = {"--boost": "1.2", "--seeds": "11"}
    for k in opt:
        if k in a: i = a.index(k); opt[k] = a[i + 1]; del a[i:i + 2]
    if not a or any(n not in PROMPTS for n in a): sys.exit("name one or more of: " + " ".join(PROMPTS))
    from gen_orb_guns import room                                    # waits while the PC is short on memory or someone plays
    for n in a:
        ref = os.path.join(HERE, "raw", f"level2_{n}.jpg")
        if not os.path.exists(ref): subprocess.run([sys.executable, os.path.join(HERE, "level2_mock.py"), n], check=True)
        for s in opt["--seeds"].split(","):
            out = os.path.join(HERE, "raw", f"level2_{n}_b{opt['--boost']}_s{s}.png")
            if os.path.exists(out): continue
            room()
            subprocess.run([sys.executable, os.path.join(ROOT, "tools", "comfy_gen.py"), "--prompt", PROMPTS[n], "--out", out, "--w", "1344", "--h", "768", "--seed", s,
                            "--ref", ref, "--ref-boost", opt["--boost"], "--grounding-px", "768"], check=True)


if __name__ == "__main__": main()
