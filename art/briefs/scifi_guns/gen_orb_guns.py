"""The orb guns after Alex's directions (2026-12-23). Rifle (r_*): grip and stock in one closed piece, a round socket above the middle that holds
the orb, a longer barrel like the orb sniper's, the holo sight on the ring around the orb. SMG (s_*): based on the
idea of a P90, short, grip and thumb hole in the body, flat top. Heavy (h_*): big and bulky, carried low beside the body by a top handle, a
laser fed by the orb. Shotgun (g_*): one shot is a burst of many bullets. The pistol or the sniper is the style picture.
Run: python gen_orb_guns.py [name ...] [--seeds 11,12] [--refs horizon,high_sniper]   existing pictures are skipped; raw/r8_*"""
import os, subprocess, sys, time, urllib.request
HERE = os.path.dirname(os.path.abspath(__file__)); ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
SAME = ("A different, {len} weapon by the same maker, in exactly the same materials, paint, light and picture style as the reference, but a "
        "completely new shape. ")
SIDE = ("Exact side profile product view of one single {size}, the whole weapon in frame, front pointing right, the back "
        "on the left, centred, on a plain dark navy blue studio background with soft light. ")
ANGLE = ("Three-quarter product view from the front right and slightly above of one single {size}, the whole weapon in frame, front "
         "pointing to the lower right, on a plain dark navy blue studio background with soft light. ")
REAR = ("The rear half is one closed solid piece: shoulder rest, thumb hole and pistol grip with trigger are all part of one matte black wedge-shaped body, "
        "wrapped by one thick white shell that runs along its top and down the front of the grip. ")
ORB = ("above the middle of the weapon, a big thick round white ring socket is cut straight through the body, and in its centre hovers one perfectly smooth "
       "glossy black orb with a soft glowing rim, touching nothing, the background visible all around it. ")
STYLE = ("Big calm white hull shells with soft bevels contrast with dense, finely engineered dark machinery in every gap: small pistons, cables, cooling "
         "fins, latches, brushed metal rings. Thin panel seams, a few tiny screws, light wear, one small blue accent light. It has no "
         "ammunition magazine, no wood, no telescope scope. Stylized hand-painted video game weapon, premium AAA quality, high detail. No text, no letters, no "
         "numbers, no logos, no hands, no people.")
HOVER = ("hovers one perfectly smooth glossy black orb with a soft glowing rim, touching nothing, the background visible all around it. ")
# Naming the P90 gives a real P90 painted white; describe the idea instead (closed bullpup body, thumb hole, flat top).
SMG = ("It is short, deep and compact, half the length of the reference: the rear end of the body is one solid deep white shell that serves as the shoulder rest, with no separate stock. A large smooth "
       "oval thumb hole is cut through the lower body, right behind the curved grip with the trigger, and a second rounded hand hold follows right in front of the trigger, so that "
       "the whole underside is one flowing wave. The top is one low straight line from end to end. The front ends right after the hand hold in a very short nose of two blunt white prongs. ")
HEAVY = ("It is huge, bulky and heavy, as long as a grown man is tall and very thick, made to be carried low at the hip next to the body: a strong carry handle arches over the "
         "top, a second grip with the trigger sits at the back end, and it has no shoulder rest at all. ")
SHOT = ("It is thick, stout and strong with a solid white and black shoulder stock, a pistol grip with trigger and a chunky ribbed white sliding fore grip. ")
SIZES = {"r": ("much longer", "long two-handed energy weapon"), "s": ("short compact", "short compact two-handed energy weapon"),
         "h": ("huge and heavy", "enormous heavy laser cannon"), "g": ("thick and stout", "stout two-handed energy weapon that fires many bullets at once")}
R = {
 "r_a": REAR + "Just in front of the grip, " + ORB + "On top of the ring stands a small slim dark frame with one thin tilted pane of clear glass, a holographic sight. "
      "The front is two long straight white tapering prongs, one above the other with a narrow dark gap between them, longer than the rest of the weapon. "
      "Under the front hangs a slanted open loop-shaped black hand grip.",
 "r_b": REAR + "Just in front of the grip, " + ORB + "The white shell flows around the ring and out of it in one unbroken curve into two very long slender white blades, upper and "
      "lower, that taper to needle tips with a dark gap between them. The top of the ring rises into two small white horns that hold a thin pane of clear glass, a holographic "
      "sight. A slanted black front hand grip under the body.",
 "r_c": REAR + "Just in front of the grip, " + ORB + "In front of the ring a thick white armoured front body with a long dark recess full of machinery on its side, and out of it reach two long "
      "slim parallel white prongs. A low dark sight housing with a small clear glass pane grows out of the top of the ring. Under the front body a slanted open loop-shaped "
      "black hand grip.",
 "r_d": REAR + "The ring is the largest part of the weapon, taller than the body, so that it stands out above and below: just in front of the grip, " + ORB + "The upper arc of the ring carries a "
      "small dark holographic sight with one clear glass pane. A long slim front made of an upper and a lower white blade with a dark gap, straight and very long. A slanted "
      "black front hand grip.",
 "s_a": SMG + "In the deep rear end of the body, behind the thumb hole, a big thick round white ring is cut straight through, and in it " + HOVER + "A small dark holographic sight with one clear glass pane "
        "on the flat top. ",
 "s_b": SMG + "In the upper middle of the body, above the grip, a big thick round white ring is cut straight through, its top edge level with the flat top, and in it " + HOVER + "A small dark holographic "
        "sight with one clear glass pane stands on the ring. ",
 "s_c": SMG + "The front of the body, above the front hand hold, is a big thick round white ring cut straight through, and in it " + HOVER + "Two very short thick white prongs reach out of the ring as the "
        "nose. A small dark holographic sight with one clear glass pane on the flat top. ",
 "s_d": SMG + "Along the flat top lies a long clear glass tube, half sunk into the body, and inside it three perfectly smooth glossy black orbs with soft blue glowing rims hover in a row. A small dark "
        "holographic sight with one clear glass pane above the front end of the tube. ",
 "h_a": HEAVY + "In the middle of the massive white armoured body a very big round white ring opening is cut straight through, and in it " + HOVER + "In front of the ring a very thick short cannon front made of "
        "four heavy white beams around a bright blue glowing glass lens. Thick cables and big cooling fins at the back. ",
 "h_b": HEAVY + "The front is three huge thick curved white claws, and between the claws one very large orb " + HOVER.replace("hovers one perfectly smooth glossy black orb", "hovers, perfectly smooth and glossy black,") +
        "Behind it a glowing blue lens in a round black machine body with stacked cooling rings, wrapped in thick white armour plates. ",
 "h_c": HEAVY + "A long heavy box-shaped white armoured body with a deep dark open channel along its side full of glowing blue coils; at the back of the channel, in a big round opening, " + HOVER + "The front ends in a "
        "wide square white frame around a dark glass laser lens. ",
 "h_d": HEAVY + "The rear is a giant thick white wheel-shaped ring, taller than the rest, open straight through, and in it " + HOVER + "From the ring a thick heavy dark beam barrel with white armour shells and blue glowing "
        "slots runs forward to a big round lens. ",
 "g_a": SHOT + "In the middle of the body a big round white ring opening is cut straight through, and in it " + HOVER + "The front is a tight cluster of eight short thick round black barrels, held together by two white bands. ",
 "g_b": SHOT + "In the middle of the body a big round white ring opening is cut straight through, and in it " + HOVER + "The front is one very wide flat white mouth, much taller than the body, with three rows of small dark "
        "round holes in it. ",
 "g_c": SHOT + "At the front end the body opens into a big thick white ring, open straight through, and in it " + HOVER + "From the ring six short white prongs stand forward in a circle like a crown, each with a small dark hole "
        "at its tip. ",
 "g_d": SHOT + "In the middle of the body a big round white ring opening is cut straight through, and in it " + HOVER + "The front is four long thick white barrels stacked in two rows, upper and lower, with dark gaps between them "
        "and square black mouths. ",
}
# Alex picked rifle 2 (orb_rifle_2.jpg, 2026-12-23): the same weapon, with the sight on the ring, and at an angle.
PICK = {
 "pick_side": "Exactly the same weapon as in the reference, same side view, same shapes, same colours, same position. One change: the holographic sight, a small dark frame with one thin upright pane "
              "of clear glass, is mounted directly on the very top of the big round white ring, centred above the orb, and the top of the body behind the ring is clean and flat. No text, no logos.",
 "pick_angle": "Exactly the same weapon as in the reference, the same shapes and colours, now photographed from the front right and slightly above in a three-quarter view, so that its thickness, the round "
               "tunnel of the ring with the floating glossy black orb inside, and the two long white beams of the front pointing toward the lower right are visible. The holographic sight, a small dark frame with one "
               "thin upright pane of clear glass, stands on the very top of the round white ring. The whole weapon in frame, plain dark navy blue studio background. No text, no logos, no hands.",
}

# Second way to the SMG: the closed body of a first painting, rebuilt with the rifle's parts and the orb.
BLEND = {
 "blend_a": "In the deep rear body behind the thumb hole", "blend_b": "In the middle of the body, above the trigger, reaching up to the flat top", "blend_c": "At the front of the body, above the front hand hold",
}
BLEND = {k: ("Redesign the weapon of the first picture as a new weapon by the maker of the second picture. Keep only its short closed body with the thumb hole and the flowing underside. " + v + " sits a big thick round "
             "white ring socket, cut straight through, and in its centre hovers one perfectly smooth glossy black orb with a soft blue glow, exactly like in the second picture. Remove the metal barrel, the brass strip and the "
             "black top housing: the front is a short nose of two thick white prongs with a dark gap, and on the low flat top folds up one small clear glass sight pane. White shells with crisp facets, panel seams and "
             "black machinery like in the second picture. Side view, front pointing right, plain dark navy blue studio background. No text, no logos.") for k, v in BLEND.items()}
# The white robot (the default frame) carrying a painted heavy (raw/heavy_<n>.jpg), to judge size and carry. Two reference pictures.
HOLD = {f"hold_{n}": ("Show this exact white robot, full body from head to feet, standing in a wide steady stance on a plain dark navy blue studio floor, seen from its front right side. It carries the exact big heavy "
        "weapon from the second picture very low beside its right thigh, below the hip, with straight arms: the left hand holds the arched carry handle on top, the right hand holds the rear grip with the trigger. The "
        "weapon is enormous, almost as long as the robot is tall, thick and heavy, and points forward to the right, its underside close to knee height. Stylized hand-painted video game art, high detail. No text, no logos.")
        for n in (1, 3)}


def room():
    """Waits while the PC is short on memory or someone plays the game; the generator gives its memory back meanwhile."""
    ask = ("$g = Get-CimInstance Win32_Process -Filter \"Name='val_etf.exe'\" | ?{ $_.CommandLine -notmatch 'capture|exit-after' }; "
           "'{0} {1}' -f [int]((Get-CimInstance Win32_OperatingSystem).FreePhysicalMemory/1KB), @($g).Count")
    t, freed = time.time(), False
    while True:
        free, playing = map(int, subprocess.run(["powershell", "-NoProfile", "-c", ask], capture_output=True, text=True).stdout.split())
        if not playing and free > (12000 if freed else 3500): return
        if not freed and (playing or time.time() - t > 15):
            urllib.request.urlopen(urllib.request.Request("http://127.0.0.1:8188/interrupt", b""), timeout=20)
            body = b'{"unload_models": true, "free_memory": true}'
            urllib.request.urlopen(urllib.request.Request("http://127.0.0.1:8188/free", body, {"Content-Type": "application/json"}), timeout=20)
            freed = True; print("stepping aside: free", free, "playing", playing, flush=True)
        time.sleep(6)


if __name__ == "__main__":
    a = sys.argv[1:]; opt = {"--seeds": "11", "--refs": "horizon", "--boost": "1.2", "--view": "side"}
    for k in opt:
        if k in a: i = a.index(k); opt[k] = a[i + 1]; del a[i:i + 2]
    for s in opt["--seeds"].split(","):
        for n in [k for k in PICK if k in a]:
            out = os.path.join(HERE, "raw", f"r8_{n}_b{opt['--boost']}_s{s}.png")
            if os.path.exists(out): continue
            room()
            subprocess.run([sys.executable, os.path.join(ROOT, "tools", "comfy_gen.py"), "--prompt", PICK[n], "--out", out, "--w", "1344", "--h", "768", "--seed", s,
                            "--ref", os.path.join(HERE, "orb_rifle_2.jpg"), "--ref-boost", opt["--boost"], "--grounding-px", "768"], check=True)
        for n in [k for k in HOLD if k in a]:
            out = os.path.join(HERE, "raw", f"r8_{n}_b{opt['--boost']}_s{s}.png")
            if os.path.exists(out): continue
            room()
            subprocess.run([sys.executable, os.path.join(ROOT, "tools", "comfy_gen.py"), "--prompt", HOLD[n], "--out", out, "--w", "1344", "--h", "1024", "--seed", s,
                            "--ref", os.path.join(ROOT, "art/briefs/player_robots/painted/up_ref_a1.png"), "--ref", os.path.join(HERE, "raw", f"heavy_{n[-1]}.jpg"),
                            "--ref-boost", opt["--boost"], "--grounding-px", "768"], check=True)
        for n in [k for k in BLEND if k in a]:
            out = os.path.join(HERE, "raw", f"r8_{n}_b{opt['--boost']}_s{s}.png")
            if os.path.exists(out): continue
            room()
            subprocess.run([sys.executable, os.path.join(ROOT, "tools", "comfy_gen.py"), "--prompt", BLEND[n], "--out", out, "--w", "1344", "--h", "768", "--seed", s,
                            "--ref", os.path.join(HERE, "raw", "smg_body.jpg"), "--ref", os.path.join(HERE, "orb_rifle_2.jpg"), "--ref-boost", opt["--boost"], "--grounding-px", "768"], check=True)
        if a and all(k in PICK or k in HOLD or k in BLEND for k in a): continue
        for ref in opt["--refs"].split(","):
            for n in [k for k in R if not a or k in a or k[0] in a]:
                out = os.path.join(HERE, "raw", f"r8_{n}_{ref[:5]}_{opt['--view']}_s{s}.png")
                if os.path.exists(out): continue
                room()
                subprocess.run([sys.executable, os.path.join(ROOT, "tools", "comfy_gen.py"), "--prompt", (SAME + (SIDE if opt["--view"] == "side" else ANGLE)).format(len=SIZES[n[0]][0], size=SIZES[n[0]][1]) + R[n] + STYLE,
                                "--out", out, "--w", "1344", "--h", "768", "--seed", s, "--ref", os.path.join(HERE, ref + ".jpg"), "--ref-boost", opt["--boost"], "--grounding-px", "384"], check=True)
