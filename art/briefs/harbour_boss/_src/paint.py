"""Concept pictures of THE STEVEDORE and its dockers with the local Krea2 (ComfyUI must be running).
python paint.py [KEY:SEED ...]   (no arguments: the whole first round)   Writes ../raw/<key>_s<seed>.png"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "../../../../tools"))
from comfy_gen import generate  # noqa: E402

STYLE = ("Polished stylized game concept art, painterly hard-surface rendering with fine dark line accents, crisp "
         "layered armour plates with panel lines, vents, bolts, pistons and hydraulic hoses in the exposed dark joints, "
         "chipped paint, stencils, scratches and salt rust, bright midday sun, soft shadows. Original robot design, no "
         "human skin, no face, no text captions, no watermark.")
QUAY = ("standing on the sunlit concrete quay of a container port, stacks of faded blue and red shipping containers and "
        "clear blue sky softly out of focus behind. A slim white humanoid robot of ordinary human height stands beside "
        "it for scale and only reaches its chest.")
HEAD = ("Its small angular head sits low and forward between the shoulders under a battered yellow steel hard hat bolted "
        "on, with a dark slit and one round glowing amber work lamp as its only eye.")
BOSS = {
    # the docs' boss, pushed up in size
    "A_hook": "Full body three-quarter front view of a towering, intense boss robot, 2.6 metres tall, rebuilt from a port "
              "loading machine, hunched, with a massive square chest and high square shoulders, short thick legs and broad "
              f"steel feet. {HEAD} Its left arm is a huge cargo hook launcher: a thick hydraulic arm ending in a big forged "
              "steel crane hook on a heavy chain that runs over the shoulder to a chain drum on its back. Its right hand is "
              "a strong five-finger robot hand. Safety yellow and rust orange armour cut from port machinery, black and "
              "yellow hazard stripes, reflective vest strips welded on as plates, graphite joints. An amber glowing "
              "cylinder is caged in the middle of its chest.",
    # tall: a crane that walks
    "B_crane": "Full body three-quarter front view of a towering, menacing boss robot, 2.8 metres tall, that looks like a "
               "walking harbour crane: long legs, a narrow waist, very wide square shoulders, and a yellow lattice crane "
               "boom rising from its back and folding forward over one shoulder with a huge steel cargo hook hanging on a "
               f"chain in front of it. {HEAD} Long heavy arms with big steel gripping hands. Faded safety yellow lattice and "
               "plates, rust orange, graphite joints. An amber glowing cylinder is caged in the middle of its chest.",
    # wide: armoured in container steel
    "C_container": "Full body three-quarter front view of a towering, brutal boss robot, 2.6 metres tall and nearly as wide, "
                   "armoured in cut-up shipping container steel: corrugated rust red container doors with locking bars as "
                   "chest plates and shoulder slabs, container corner castings as knuckles and knees, chains wrapped "
                   f"round one forearm with a big forged cargo hook held in that fist. {HEAD} Thick piston legs. Rust red "
                   "corrugated steel, safety yellow frame, graphite joints. An amber glowing cylinder is caged in the "
                   "middle of its chest behind the container doors.",
}
DOCKERS = ("Three original humanoid robot dock workers of one gang standing side by side on a sunlit container port quay, "
           "full body, each the height of a person, athletic and angular with square shoulders and exposed graphite "
           "joints, patched armour in worn safety yellow and grey with reflective vest strips. No faces: each has a dark "
           "angular visor with a small amber lamp. Left: the lasher, lean, a coil of chain and steel lashing bars "
           "strapped on its back, holding a rifle. Middle: the tallyman, a yellow hard hat, chalk tally marks scratched "
           "all over its chest plate, holding a rifle. Right: the winchman, the heaviest, a cable winch drum on its back "
           "and thick forearms, holding a light machine gun. Menacing and scavenged.")
JOBS = {k: (f"{v[:-1]}, {QUAY} {STYLE}", 1024, 1280) for k, v in BOSS.items()}
JOBS["D_dockers"] = (f"{DOCKERS} {STYLE}", 1536, 1024)
# round 2: A with the right head and size (a reference edit of A_hook_s12), and the tutorial's last moment
LAMP = ("Change its head: a low, wide, flat armoured steel head like a machine housing, sunk between the shoulders, with one "
        "single big round glowing amber work lamp in the middle and no eyes, no nose, no mouth, under the yellow hard hat. ")
EDITS = {
    "A2_lamp": (f"Keep this exact yellow and orange dock robot with the chain drum on its back and the crane hook arm. {LAMP}"
                "Make the slim white robot beside it much larger, so that its head reaches the bottom of the boss "
                "robot's chest. Same quay, same style.", 1024, 1280),
    "A3_kill": ("Show this exact yellow and orange dock robot with the chain drum on its back in a dramatic low-angle action "
                f"shot from the ground at dusk on a container quay. {LAMP}It leans over the camera and swings its huge "
                "steel crane hook back on its taut chain, about to strike, the amber cylinder in its chest glowing, "
                "sparks and dust in the air. Intense, terrifying. Same style.", 1536, 1024),
}
JOBS.update(EDITS)
# round 3: an enemy look of their own (the user: enemies share the white frame's quality, not its style)
ENEMY = ("Enemy machine look: blackened oily cast steel and bare iron over most of the body, thick faded crane yellow and "
         "rust red paint only on a few heavy outer plates, welded patches, mismatched plates, uneven left and right, "
         "chains, cages, thick hydraulic rams, dripping rust and salt streaks, black and yellow hazard stripes. Nothing "
         "white, no smooth helmet, no visor, no human face, no eyes, no mouth. ")
ROUND3 = {
    "E_boss": (f"Full body three-quarter front view of a towering, terrifying boss robot built from a port loading machine, "
               "hunched and massive, square chest and high square shoulders, short thick legs. Its head is only a heavy "
               "steel cage under a battered yellow hard hat, sunk low between the shoulders, and inside the cage hangs one "
               "single big round glowing amber work lamp. One arm is a huge hydraulic cargo hook launcher ending in a "
               "giant forged steel crane hook, its heavy chain running over the shoulder to a chain drum on its back. The "
               "other arm has a big steel hand. A glowing amber cylinder is caged in its chest. " + ENEMY +
               "On a container port quay at dusk, harbour cranes behind. " + STYLE, 1024, 1280),
    "E_dockers": ("Three different sinister humanoid robot dock workers of one gang standing side by side, full body, each "
                  "the height of a person, hunched and wiry, clearly built from port scrap. Each head is a different "
                  "piece of machinery with one single round amber lamp: left, a caged bulkhead lamp for a head, coils of "
                  "chain and steel lashing bars on the back; middle, a loudspeaker horn and lamp for a head under a "
                  "cracked yellow hard hat, chalk tally marks scratched all over the chest plate; right, the "
                  "heaviest, a wide winch housing for a head and a cable winch drum on its back. They hold black "
                  "military rifles. " + ENEMY + "On a container port quay at dusk, harbour cranes behind. " + STYLE,
                  1536, 1024),
}
JOBS.update(ROUND3)
# round 4: the user picked A3_kill_s22 as "the closest to something feasible" and liked the dockers (D_dockers_s12);
# the bosses were "a bit over the top". So: a big docker, not a giant mech.
GROUND = ("Believable, grounded, buildable engineering, not a giant mech: normal human proportions made heavier, about 2.3 "
          "metres tall, plain functional plates, slim joints, normal sized legs and boots, a small head in proportion "
          "with a yellow hard hat over a dark flat face plate with one round amber lamp. ")
ROUND4 = {
    "F_boss": ("Full body three-quarter front view of the heavy foreman of a gang of robot dock workers, a strong broad "
               f"humanoid robot. {GROUND}Worn crane yellow and rust orange plates over graphite steel, welded reflective "
               "stripes on the chest, hazard stripes on the shoulder of the hook arm. The right arm is a hydraulic cargo "
               "hook arm: a thick forearm with two rams that ends in a forged steel crane hook the size of its own head, on "
               "a chain that runs up to a small chain winch behind the shoulder. The other hand is a normal robot hand. A "
               "small amber cylinder behind bars in the chest. Beside it stands a slim robot dock worker in a hi-vis vest "
               "with a rifle, whose head reaches the foreman's shoulder. " + STYLE +
               " On a sunlit container port quay.", 1024, 1280),
    "F_edit": ("Show this exact robot with its yellow and orange plates, hazard striped shoulder, chain and crane hook arm "
               f"standing upright and relaxed in daylight on a container quay, full body. {GROUND}Make the hook much "
               "smaller, the size of its own head, make the chest and shoulders less wide, the feet smaller. Same style.",
               1024, 1280),
}
JOBS.update(ROUND4)
REFS = {k: "A_hook_s12.png" for k in EDITS} | {"F_edit": "A3_kill_s22.png"}
FIRST = [f"{k}:{s}" for k in JOBS if k not in {**EDITS, **ROUND3, **ROUND4} for s in (11, 12)]

if __name__ == "__main__":
    for job in sys.argv[1:] or FIRST:
        key, seed = job.split(":")
        prompt, w, h = JOBS[key]
        generate(prompt, os.path.join(HERE, "../raw", f"{key}_s{seed}.png"), w, h, int(seed),
                 refs=[os.path.join(HERE, "../raw", REFS[key])] if key in REFS else None)
