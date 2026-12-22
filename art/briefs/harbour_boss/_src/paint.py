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
FIRST = [f"{k}:{s}" for k in JOBS if k not in EDITS for s in (11, 12)]

if __name__ == "__main__":
    for job in sys.argv[1:] or FIRST:
        key, seed = job.split(":")
        prompt, w, h = JOBS[key]
        generate(prompt, os.path.join(HERE, "../raw", f"{key}_s{seed}.png"), w, h, int(seed),
                 refs=[os.path.join(HERE, "../raw/A_hook_s12.png")] if key in EDITS else None)
