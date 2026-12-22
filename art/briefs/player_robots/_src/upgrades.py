"""Concept pictures of the other three frames as upgraded versions of the white one, edited from its render (ComfyUI must be
running): python upgrades.py [KEY:SEED ...]   Writes ../painted/up_<key>_s<seed>.png"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "../../../../tools"))
from comfy_gen import generate  # noqa: E402

REF = os.path.join(HERE, "../painted/up_ref_a1.png")
KEEP = ("Keep this exact humanoid robot: the same body proportions, the same ivory white armour plates with worn edges over dark "
        "graphite joints, the same narrow angular helmet with a black glass visor, orange service marks, the same plain grey studio, "
        "full body, standing, three-quarter front view. It is an upgraded, more advanced version of the same robot. ")
END = (" Crisp hard-surface game model render, detailed bolts, panel lines, hoses and pistons, scratched paint. Original design, no "
       "human skin, no text, no watermark.")
JOBS = {
    "rearview": KEEP + ("Upgrade it into a scout with better senses: a wide flat sensor bar with a round teal lens at each end mounted "
                        "across the top of the helmet, small extra camera eyes on both shoulders, a folded radar dish and two tall "
                        "antennas on its back, slimmer dark graphite plates on the arms and legs, teal lens lights.") + END,
    "workframe": KEEP + ("Upgrade it into a heavy worker: a steel exoskeleton frame bolted over the white body, thick hydraulic rams along "
                         "the arms and legs, much larger square shoulder plates, big reinforced forearms and gloves, a steel roll cage "
                         "behind the head, broad plated boots, tool boxes on the belt, orange and white striped plates.") + END,
    # the same, with more of the white robot left
    "workframe2": KEEP + ("Keep all its ivory white chest, thigh, shin and shoe plates. Bolt a dark steel exoskeleton over them: thick "
                          "hydraulic rams along the outside of the arms and legs, much larger square ivory shoulder plates with orange "
                          "stripes, big reinforced ivory forearms, a low steel roll bar behind the neck, tool boxes on the belt. The "
                          "whole head and both feet are in the picture.") + END,
    "claw": KEEP + ("Upgrade it into a fast close-combat fighter: replace its whole left arm with a big industrial steel crane claw with "
                    "three thick curved fingers on a heavy hydraulic arm, a power cable running from the claw to a round reactor on its "
                    "back, light stripped-down legs with bare pistons, a scarred helmet, no guns, leaning forward ready to strike.") + END,
    # the same, with one claw only
    "claw2": KEEP + ("Change only one arm: the arm on the right side of the picture becomes a big industrial steel crane claw with three "
                     "thick curved fingers on a heavy hydraulic forearm, with a power cable to a round reactor on its back. The other arm, "
                     "on the left side of the picture, keeps its normal slim ivory forearm and its normal small five-finger hand. "
                     "Stripped-down graphite legs with bare pistons, white chest, thigh plates and helmet, no guns.") + END,
    # not an upgrade: the free, worse robot for a first scav run (a quest idea)
    "scrap": ("Keep this humanoid robot's body proportions, pose, angular helmet shape and the plain grey studio, but make it a "
              "worn-out scrap version of the same robot, clearly weaker and older: heavy rust, most white paint gone, missing armour "
              "plates showing bare graphite frame and loose cables, one lower leg replaced with a thin steel pipe strut, mismatched "
              "salvaged plates tied on with wire, a cracked visor, no backpack, both hands intact with five fingers.") + END,
}

if __name__ == "__main__":
    for a in sys.argv[1:] or [f"{k}:7" for k in JOBS]:
        key, _, seed = a.partition(":")
        out = os.path.join(HERE, f"../painted/up_{key}_s{seed or 7}.png")
        generate(JOBS[key], out, 832, 1280, int(seed or 7), steps=10, refs=[REF])
        print(out, flush=True)
