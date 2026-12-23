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

# The second three (after Alex pointed at the reference pictures again): hard painted metal instead of bone ceramic.
END = (" Everything is held by something, nothing floats, no part looks like a flat sticker. Stylized hand-painted video game weapon, premium AAA quality, exact side view, front pointing right, the whole weapon in frame, plain dark navy blue studio "
       "background with soft light. No text, no numbers, no logos, no screens, no light strips.")
METAL = {
    "smg_c": (" Materials: worn off-white painted metal in thick smoothly curved plates with crisp chamfered edges, the paint chipped to bare grey steel along every edge, scratched and stained with age; dark gunmetal underneath; oily steel, aged brass and a "
              "little copper in the small parts; dark teal rubber only on the grip, the shoulder pad and the hand rest; one tiny amber lamp. Dense, finely made, believable small mechanics everywhere between the plates."),
    "heavy_b": (" Materials: hard industrial machinery. Thick armour plates in muted grey-blue paint with wide crisp chamfers, sharp straight edges, recessed panels and big bolts, the paint chipped to bare metal at the corners; brushed steel with dents and oil stains; "
                "rough dark charcoal polymer; black rubber on the handles; one tiny amber lamp. Heavy, square, strong and used hard, like mining equipment."),
    "sniper_b": (" Materials: precise, clean, expensive engineering. Calm smooth white painted metal plates with sharp straight chamfered edges and very fine panel gaps, only light wear at the corners; satin black and dark graphite metal; brushed steel; black "
                 "rubber; a few small bright orange parts and no other colour."),
}
G2 = {
    "smg_c": ("It is a two-handed gun with a long front. The back is one big closed curved loop with a slanted grip strut across it: a thick rubber grip in front, a slim metal spine with a long slot behind it, and a slim steel trigger ahead of the grip inside the loop. Right in "
              "front of the loop a tall belt arches from the top of the gun to the bottom. " + BELT + "Beside the belt runs a curved toothed steel rail with small feed parts. A big side shell, shaped like a shark fin with four short level vents and a dark "
              "three-cornered plate low on it, covers the front of the belt. The front is long, slender and busy: a long slim steel tube on top, a fat dark tube with round holes in the middle, a short one with a bare coil spring and a brass end below, held "
              "together by one upright bracket, a small pointed off-white plate over the middle tube that leaves its open muzzle free, with a polished strut, thin cables and a copper pipe. High on top a dark rifle scope is held by a wing shaped metal mount with an eye shaped opening, swept up and back. Under the front a long "
              "curved hand rest with an upturned tip and a ribbed rubber underside."),
    "heavy_b": ("It is a big, long, low two-handed heavy weapon. The dark back is one block: thick shoulder stock, grip and trigger guard in one piece with recessed panels. The painted body is made of chunky bolted armour blocks. In the open bay between them lie a big "
                "steel recoil cylinder with a bare spring, a clamp and a copper pipe; next to it a tall stack of slanted steel cooling fins. The front is the heaviest part: a thick bolted armour block, and from it one huge long barrel with "
                "oval openings and a thick end ring, with a thinner steel tube below. Slung under the body hangs a big round steel keg, lying along the gun, with steel bands, held by two bolted painted straps; from its front end a thick ribbed "
                "green-grey hose curves back up into the body. A squared carrying handle and a small closed sight box on top, a short grip under the front block."),
    "sniper_b": ("It is a very long, straight precision rifle. The front half is a deep dark barrel housing covered by one strong repeating relief: a row of thick raised arrowheads, all pointing forward, with a small dark hole in the heart of each; a flat sight "
                 "rail along its top and a short squared muzzle brake. Behind it a polished steel breech cylinder lies in the open with a small orange catch. Long flat white plates form the body, a slim white blade runs forward under the housing. The shoulder "
                 "stock is an open skeleton: a straight beam on top and one slanted beam below it that make a triangle, a cheek plate on two posts and a very thick black pad. A slanted grip with a white back. A big flat closed dark ammo box with a plain "
                 "recessed panel and an orange pull tab. A folding two-legged stand under the housing with orange rings. High on top a chunky white box sight shaped like a stepped wedge, tall at the front, with a dark lens hood and one round "
                 "orange knob."),
}
PROMPTS.update({k: KEEP + v + METAL[k] + END for k, v in G2.items()})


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
