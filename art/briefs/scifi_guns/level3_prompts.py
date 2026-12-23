"""Painting prompts for the LEVEL 3 guns: each one finishes a base drawing of level3_mock.py (run that first; its pictures are in raw/, which is not in git).
  python level3_prompts.py [name ...] [--boost 1.2] [--seeds 11,12]   -> raw/level3_<name>_b<boost>_s<seed>.png; existing pictures are skipped, no name = all"""
import os, subprocess, sys
HERE = os.path.dirname(os.path.abspath(__file__)); ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
KEEP = "Turn this rough mock-up into a finished, highly detailed painting of the same weapon. Keep the exact overall silhouette, the proportions, every opening you can see through and the place of every part. "
STYLE = (" Materials: big calm shells of pale bone coloured ceramic with real sculpted volume, thick edges, crisp stepped bevels, fine panel gaps and a sharp fold line that catches the light; a gunmetal frame; dense, believable, finely "
         "engineered working parts of brushed steel and a little aged brass in the open between the shells, with small bolts, pins, clamps, oil sheen and deep shadows; ribbed dark petrol green rubber only where hands hold it; one single tiny "
         "amber lamp and no other light. Honest wear: paint rubbed off the edges down to metal, fine scratches, some soot near the muzzle. The shells flow into the frame like one body, nothing looks like a flat plate stuck on. Everything is held "
         "by something, nothing floats. Stylized hand-painted video game weapon, premium AAA quality, exact side view, front pointing right, the whole weapon in frame, plain dark navy blue studio background with soft light. "
         "No text, no numbers, no logos, no screens, no light bars.")
BELT = "The belt is a closed chain of identical brass capsules with dark metal tips and dark links, packed side by side without a gap; it comes out from under one shell and disappears under another. "
G = {
    "smg_a": ("It is a short, round, two-handed compact gun. The back is one big curved loop: a shoulder rest with a hollow curve, a slim top bar, and a lower bar that sweeps forward and curls up into a free standing grip inside the loop, with an open gap "
              "between the top of the grip and the bar above; a slim steel trigger hangs in front of it. The body is a fat round belly. " + BELT + "It runs in the open around the front half of the belly, and a steel toothed feed wheel, half set into a round bite in "
              "the bone shell, grips it. In front of the belt sits a curved gunmetal collar with teeth, then a short stacked front: a steel tube on top, a finned barrel with a short muzzle, a bare coil spring with a brass end below, all held by one curved "
              "bracket under a beak shaped bone shell. Below hangs a curved rest for the front hand that ends in a hook."),
    "smg_b": ("It is a short, round, two-handed compact gun shaped like a sea snail. The back is one curved loop with a slanted grip inside it that makes two openings, a slim steel trigger in the front one. The body is a fat barrel shape wound with broad smooth "
              "bone shell bands that lie slanted around it like the turns of a snail shell and get smaller to the front. " + BELT + "It winds around the body in the two deep slanted grooves between the bone bands. In front a steel toothed collar, a short finned "
              "barrel with a stubby muzzle, a small steel tube above it and a brass one below, a short ribbed hose, under a drooping beak shaped bone shell. Below the collar hangs a curved claw shaped grip for the front hand."),
    "heavy": ("It is a big, deep, very heavy two-handed machine gun with a carrying handle on top. Two thick barrels lie one above the other with separate muzzles, the upper one longer, both through one block of cooling fins; between them a brass rocking arm on a "
              "big pivot joins two polished steel slides, so that one goes back while the other goes forward. Behind it, in a long open window under the bone cowl, a steel pump cylinder wound with a copper coil. Below the body hangs a big closed round drum, half "
              "covered by a comma shaped bone cap, with a folding steel crank in its middle. " + BELT + "A short stretch of it runs from the drum up into the body. A thick ribbed hose goes from the drum to the front. Two grips, a solid shoulder rest with an "
              "opening, a folded two-legged stand under the barrels."),
    "sniper": ("It is a very long, slender precision rifle with a big sight high on top. The barrel runs through a dark cooling sleeve covered in a woven crossing lattice of metal strands, with a short muzzle brake at the tip. Behind the sleeve the bare barrel "
               "slides between two polished hydraulic dampers held by a strong clamp. In the middle lies an open, brushed steel bolt with a straight handle and a rubber knob. One single long bone shell flows from the shoulder rest down past the grip and forward "
               "under the barrel to a thin tip. Raised rubber cheek rest on two steel posts, a small folding foot under the shoulder rest, a short closed ammo box, folded thin legs under the front. The sight is a dark tube with a big front lens, held by a "
               "smooth round-backed bone shell with one side knob, a rubber eye cup and a small second lens on top."),
    "rifle": ("It is a medium long two-handed assault rifle of no known make. One long bone shell arches from the shoulder rest over the whole top to a pointed nose. Under it, in a long open gallery along the side, two polished rods carry a steel bolt at the back and "
              "a heavy brass counterweight further forward, with bare coil springs between them. A second slim bone shell runs below the gallery to the front, with a rubber rest for the hand under it that ends in a down-curved hook. The lower bar of the "
              "shoulder rest and the back of the grip are one single curved bone piece around a big open gap. A curved, closed ammo box ahead of the trigger. A short finned barrel piece, a sturdy bracket and a short thick muzzle. A plain sight rail on top."),
    "shotgun": ("It is a long pump shotgun of no known make: a very fat barrel with a wide flared mouth above a second thick tube with a brass end cap. A slim bone spine runs along the top of the finned barrel. The front hand holds a fat sliding shell with a round "
                "ribbed rubber belly; from it a bright toothed steel bar runs back and turns a steel toothed wheel that sits half inside a round bite in the bone body. A polished bolt shows through a long window in the body. The shoulder part is open: a bone bar on "
                "top, under it a big bare buffer spring on a steel tube with one brass ring, and below a curved bone bar that flows into the short grip. Nothing hangs below the body."),
    "pistol": ("It is a big one-handed pistol of no known make. A smooth, slightly arched bone slide with a sloped nose has one long window; through it you see the finned steel barrel and two brass arms joined by pins into a shallow roof shape that folds as the slide "
               "runs back. Between the slide and the frame a bare coil spring on a steel rod is in plain sight. A gunmetal frame with a rounded trigger guard, a bone chin under the front, a curved bare steel hammer at the back, a short thick muzzle with one opening "
               "on the side. The grip has a bone back that sweeps out over the hand and a ribbed rubber front, with a gunmetal foot."),
}
PROMPTS = {k: KEEP + v + STYLE for k, v in G.items()}


def main():
    a = sys.argv[1:]; opt = {"--boost": "1.2", "--seeds": "11"}
    for k in opt:
        if k in a: i = a.index(k); opt[k] = a[i + 1]; del a[i:i + 2]
    bad = [n for n in a if n not in PROMPTS]
    if bad: sys.exit(f"unknown: {bad}; there are {list(PROMPTS)}")
    from gen_orb_guns import room                                           # waits while the PC is short on memory or someone plays
    for s in opt["--seeds"].split(","):
        for n in a or PROMPTS:
            out = os.path.join(HERE, "raw", f"level3_{n}_b{opt['--boost']}_s{s}.png"); ref = os.path.join(HERE, "raw", f"level3_{n}.jpg")
            if os.path.exists(out): continue
            if not os.path.exists(ref): sys.exit(f"no {ref}: run level3_mock.py first")
            room()
            subprocess.run([sys.executable, os.path.join(ROOT, "tools", "comfy_gen.py"), "--prompt", PROMPTS[n], "--out", out, "--w", "1344", "--h", "768", "--seed", s,
                            "--ref", ref, "--ref-boost", opt["--boost"], "--grounding-px", "768"], check=True)


if __name__ == "__main__":
    main()
