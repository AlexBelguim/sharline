"""Finishes the level 2 mock-ups (level2_mock.py) as paintings with the local generator, the way gen_orb_guns.py does for MOCK. The mock-up decides the outline; the prompt only
asks for finish. No real gun is named, and nothing that should stay away (orbs, rings, light bars) is mentioned, because naming it tends to bring it in.
  python level2_prompts.py rifle_b sight_4x ... [--boost 1.2] [--seeds 11,12]  -> raw/level2_<name>_b<boost>_s<seed>.png; files that exist are skipped
Names ending in _b and the sights are the second round (level2_mock2.py, raw/level2b_*.jpg); the plain names are the first, which Alex found too simple."""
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

# ---- second round: the drawing already holds the detail, so the prompt asks to keep it and paint it
KEEP = ("Turn this clean mock-up into a finished, highly detailed painting of the same {what}. Keep the exact outline, the long low stretched proportions and every single part, seam, slot, screw and colour where it is: {keep}. ")
FINE = ("Paint it with the precision of a professional weapon concept sheet: several overlapping flat-faced shells in clean off-white and in warm light grey over a dark graphite frame, crisp narrow chamfers with thin bright "
        "highlight lines on every edge, soft exact shading, razor-thin panel lines that follow the shapes, recessed slots with round ends and real depth, tiny flush screws. In the narrow gaps between the shells the dark frame shows "
        "fine satin steel rods, blocks, latches and sockets. {accent} {blank}Everything is matte paint, fine-grained polymer and satin metal with very light wear on the corners, lit by soft studio light "
        "from above. Stylized video game {kind}, premium AAA quality, exact side view, front pointing right, plain dark navy blue studio background. No text, no logos, no numbers.")
NORTHLIGHT = "The one bold accent is matte vermilion red paint: a broad diagonal band that crosses the shells, with a few tiny touches in the same red."
VESPER = "The one accent is matte mustard yellow paint: a long thin tapering flash along the flank, with a few tiny touches in the same yellow."
GRANITE = "The one accent is matte moss green paint: a broad upright band around the body, with a few tiny touches in the same green. The shells are thick blocks with cut corners, held by big six-sided bolts."
ROUND2 = {
 "rifle_b": ("long lean futuristic assault rifle", "the stock with its long cut-through opening and thick light rim, the long wedge-shaped upper shell, the slim lower front shell with the dark gap and steel rods between them, the solid curved "
             "magazine, the short grip, the long thin barrel that reaches far past the shells, and the small low telescopic sight on two feet", NORTHLIGHT),
 "sniper_b": ("very long, very slim futuristic bolt-action sniper rifle", "the extremely long thin barrel, the two long pointed shells sliding past each other, the flat dark hand rest under the front, the bolt handle with its round steel knob, the "
              "short solid magazine, the open hooked stock with the raised cheek rest on two posts, and the slim low scope with a shell at each end and a bare tube between", NORTHLIGHT),
 "smg_b": ("light low futuristic submachine gun", "the straight solid magazine BEHIND the grip near the shoulder end, the grip in the middle, the low swept-back upper shell that ends in a point, the cut-through opening at the back, the swept "
           "hand stop under the nose, the short barrel and the small low open sight with its leaning window", VESPER),
 "pistol_b": ("long low futuristic pistol", "the low slide with its opening on top, the fixed front block with three slanted cuts, the separate light shell under the nose, the grip that leans far back with a light spine, the wide trigger guard, the "
              "barrel that sticks out in front and the small low open sight with its leaning window", VESPER),
 "shotgun_b": ("long futuristic pump-action shotgun", "the stock with a cut-through opening, the short grip, the low blocky body in two shells, the long guard over the barrel with five openings, the long barrel over a second tube, the long light pump "
               "grip with three grooves, the wide muzzle and the small low sight on top", GRANITE),
 "heavy_b": ("long low futuristic machine gun", "the stock with a cut-through opening, the thick low body in two shells, the closed ammunition box with its light side cover, the slotted barrel jacket, the low bridge-shaped carry handle over it, the "
             "clamp block with the two folding legs, the long bare barrel and the low sight at the back", GRANITE),
 "sight_dot": ("low slim futuristic open aiming sight, on its own", "the low clamping foot, the light base shell, the long fin that leans far back over a thin tilted glass pane with an open cut-out behind it, the small raised block at the back "
               "and the ribbed round knob", "The one accent is matte mustard yellow paint: two thin stripes along the front edge of the fin."),
 "sight_2x": ("long low futuristic telescopic sight, on its own", "the wide clamping foot, the low housing with cut corners in two layers, the ribbed eye end, the lens end with a small roof over it, the flat knob on top and the "
              "round knob on the side", GRANITE.replace("The shells are", "The housing shells are")),
 "sight_4x": ("long slim futuristic telescopic sight, on its own", "the two clamping feet, the straight dark tube, the ribbed zoom ring with a small upright thumb lever at the back, the slim pointed housing in two layers, the flat knob on top, the "
              "round knob on the side and the straight-cut lens hood with fine rings", NORTHLIGHT),
 "sight_8x": ("very long slim futuristic sniper scope, on its own", "the two clamping feet with openings, the small pointed shell at the eye end, the bare dark tube in the middle with a ribbed knob on top and a round knob on the side, and the "
              "two pointed shells around the front lens", NORTHLIGHT),
}
PROMPTS |= {k: KEEP.format(what=w, keep=p) + FINE.format(accent=a, **({"kind": "gun sight", "blank": ""} if k.startswith("sight") else {"kind": "weapon", "blank": "The small grey plate stays blank. "})) for k, (w, p, a) in ROUND2.items()}


def main():
    a = sys.argv[1:]; opt = {"--boost": "1.2", "--seeds": "11"}
    for k in opt:
        if k in a: i = a.index(k); opt[k] = a[i + 1]; del a[i:i + 2]
    if not a or any(n not in PROMPTS for n in a): sys.exit("name one or more of: " + " ".join(PROMPTS))
    from gen_orb_guns import room                                    # waits while the PC is short on memory or someone plays
    for n in a:
        new = n in ROUND2; base = n.removesuffix("_b"); ref = os.path.join(HERE, "raw", f"level2{'b' if new else ''}_{base}.jpg")
        if not os.path.exists(ref): subprocess.run([sys.executable, os.path.join(HERE, "level2_mock2.py" if new else "level2_mock.py"), base], check=True)
        for s in opt["--seeds"].split(","):
            out = os.path.join(HERE, "raw", f"level2_{n}_b{opt['--boost']}_s{s}.png")
            if os.path.exists(out): continue
            room()
            subprocess.run([sys.executable, os.path.join(ROOT, "tools", "comfy_gen.py"), "--prompt", PROMPTS[n], "--out", out, "--w", "1344", "--h", "768", "--seed", s,
                            "--ref", ref, "--ref-boost", opt["--boost"], "--grounding-px", "768"], check=True)


if __name__ == "__main__": main()
