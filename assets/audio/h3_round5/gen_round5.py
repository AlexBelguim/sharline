"""Round-5 weapon sounds with the local MiniMax H3 (tools/comfy_audio.py, turbo LoRA only: its default turbo4 =
minimax_h3_turbo_4step_pruned_comfyui). Generates every raw clip while holding the shared GPU flag, releases it,
unloads H3 from ComfyUI, then cuts the candidates on the CPU.

  python assets/audio/h3_round5/gen_round5.py [--only name,name] [--cut-only]

The flag (scratchpad/slots/gpu_busy) is created atomically and always removed, even on errors.
"""
import argparse
import os
import subprocess
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
PROJECT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
TOOL = os.path.join(PROJECT, "tools", "comfy_audio.py")
FLAG = (r"C:/Users/alexw/AppData/Local/Temp/claude/F--git-val-etf/2097aa01-5216-40bf-b3f2-abfa2a86e2fa/scratchpad/"
        r"slots/gpu_busy")
ROOT = HERE

RANGE_OUT = ("A static close-up of {gun} resting on a sandbag at an empty outdoor shooting range on a calm afternoon. "
             "It fires exactly one round: one muzzle flash, then it is still.")
INDOOR = ("A static close-up of {gun} clamped in a vise at an empty indoor shooting range with concrete walls. "
          "It fires exactly one round: one muzzle flash, then it is still.")
SUPP = ("A static close-up of {gun} fitted with a thick black suppressor, resting on a bench at an outdoor range. "
        "It fires exactly one round: no flash, only a small puff of smoke, then it is still.")
BENCH = "Close-up of hands on {gun} on a workbench in a quiet room: {act}"
ISO = "Foley recording, close microphone, isolated sound: "
CLOSE = "Foley recording, close microphone: "

SMG = "a compact boxy black submachine gun"
SG = "a black pump-action shotgun"
DMR = "a long black semi-automatic marksman rifle on a bipod"
HC = "a huge heavy black hand-cannon pistol"
LP = "a light slim black polymer pistol"

# name: (scene, sound, seconds, seeds, cut params)
JOBS = {
    # ---------------------------------------------------------------- shots
    "weapons/hornet_shot_snap": (INDOOR.format(gun=SMG), CLOSE + "one single sharp 9 mm submachine gun shot, a fast "
                                 "tight snappy crack with a little low punch and a very short dry tail, then silence.",
                                 3.0, 4, dict(max_len=0.45, tail_db=40)),
    "weapons/hornet_shot_punch": (RANGE_OUT.format(gun=SMG), CLOSE + "one single punchy compact submachine gun shot, "
                                  "a crisp pop with a quick metallic clack of the bolt and a short slap echo, then "
                                  "silence.", 3.0, 4, dict(max_len=0.45, tail_db=40)),
    "weapons/bison_shot_boom": (RANGE_OUT.format(gun=SG), CLOSE + "one single huge 12 gauge shotgun blast, a heavy "
                                "deep booming bang with a wide chest-thumping low end, followed by a short rolling "
                                "outdoor echo that fades within a second, then silence.",
                                4.0, 4, dict(max_len=1.4, tail_db=45)),
    "weapons/bison_shot_crack": (INDOOR.format(gun=SG), CLOSE + "one single very loud shotgun shot, a hard explosive "
                                 "crack with a thick low roar and a quick slap echo off the concrete walls, then "
                                 "silence.", 4.0, 4, dict(max_len=1.2, tail_db=45)),
    "weapons/heron_shot_crack": (RANGE_OUT.format(gun=DMR), CLOSE + "one single powerful rifle gunshot, a hard "
                                 "supersonic crack with a solid low thump and a clean metallic action clack, followed "
                                 "by an outdoor echo that fades within a second, then silence.",
                                 4.0, 4, dict(max_len=1.2, tail_db=45)),
    "weapons/heron_shot_heavy": (RANGE_OUT.format(gun=DMR), CLOSE + "one single heavy marksman rifle gunshot, a sharp "
                                 "loud crack layered with a deep boom, then a short rolling echo across the fields, "
                                 "then silence.", 4.0, 4, dict(max_len=1.3, tail_db=45)),
    "weapons/mastiff_shot_boom": (INDOOR.format(gun=HC), CLOSE + "one single enormous magnum pistol gunshot, a "
                                  "thunderous deep boom with a hard sharp crack and a short roomy echo, then silence.",
                                  4.0, 4, dict(max_len=1.0, tail_db=45)),
    "weapons/mastiff_shot_out": (RANGE_OUT.format(gun=HC), CLOSE + "one single huge hand-cannon gunshot, a massive "
                                 "punchy bang with a heavy low end and a rolling outdoor echo that fades within a "
                                 "second, then silence.", 4.0, 4, dict(max_len=1.1, tail_db=45)),
    "weapons/wren_shot_snap": (INDOOR.format(gun=LP), CLOSE + "one single light fast pistol shot, a bright sharp "
                               "snappy crack with a tiny metallic slide clack and a very short tail, then silence.",
                               3.0, 4, dict(max_len=0.5, tail_db=40)),
    "weapons/wren_shot_pop": (RANGE_OUT.format(gun=LP), CLOSE + "one single small-calibre pistol shot, a crisp high "
                              "pop with a quick light echo, then silence.", 3.0, 4, dict(max_len=0.5, tail_db=40)),
    # ---------------------------------------------------------------- suppressed, per calibre
    "weapons/supp_556_shot": (SUPP.format(gun="a black assault rifle"), CLOSE + "one single suppressed rifle shot, a "
                              "muffled hard thump with a sharp metallic clack of the action and a short airy hiss, "
                              "much quieter than a normal gunshot, then silence.", 3.0, 4,
                              dict(max_len=0.6, tail_db=40)),
    "weapons/supp_9mm_shot": (SUPP.format(gun=SMG), CLOSE + "one single suppressed submachine gun shot, a soft "
                              "muffled thud-pop with a quick metallic bolt clack, very short, then silence.", 3.0, 4,
                              dict(max_len=0.4, tail_db=40)),
    "weapons/supp_12g_shot": (SUPP.format(gun=SG), CLOSE + "one single suppressed shotgun shot, a deep muffled heavy "
                              "whump with a dull low thud and a short hiss, then silence.", 3.0, 4,
                              dict(max_len=0.8, tail_db=40)),
    "weapons/supp_338_shot": (SUPP.format(gun="a long heavy black bolt-action sniper rifle"), CLOSE + "one single "
                              "suppressed heavy sniper rifle shot, a deep muffled boom with a sharp supersonic crack "
                              "and a short hiss, then silence.", 3.0, 4, dict(max_len=1.0, tail_db=42)),
    "weapons/supp_50_shot": (SUPP.format(gun=HC), CLOSE + "one single suppressed big-bore pistol shot, a heavy "
                             "muffled thump and a metallic slide clack, then silence.", 3.0, 4,
                             dict(max_len=0.6, tail_db=40)),
    "weapons/supp_57_shot": (SUPP.format(gun=LP), CLOSE + "one single suppressed small pistol shot, a quick soft "
                             "muffled pop and a light slide click, then silence.", 3.0, 4,
                             dict(max_len=0.4, tail_db=40)),
    # ---------------------------------------------------------------- handling
    "weapons/bison_pump": (BENCH.format(gun=SG, act="the pump is racked back and pushed forward once, fast."),
                           ISO + "the hard metallic chk-chk of a shotgun pump racked back and slammed forward once, "
                           "then silence.", 3.0, 4, dict(max_len=0.9, tail_db=40, min_gap=0.8, attack_max=0.2)),
    "weapons/bison_shell_insert": (BENCH.format(gun=SG, act="a thumb pushes one shotgun shell up into the loading "
                                                "port under the receiver."),
                                   ISO + "one shotgun shell pushed into the magazine tube, a short plastic-and-brass "
                                   "slide and a firm metallic click as it locks in, then silence.", 3.0, 4,
                                   dict(max_len=0.6, tail_db=40, min_gap=0.6)),
    "weapons/hornet_charge": (BENCH.format(gun=SMG, act="the side charging handle is pulled back and let go, so the "
                                           "bolt snaps forward."),
                              ISO + "a quick metallic ratchet as the charging handle is pulled back and a sharp clack "
                              "as the bolt snaps forward, then silence.", 3.0, 4,
                              dict(max_len=0.8, tail_db=40, min_gap=0.7, attack_max=0.2)),
    "weapons/hornet_bolt_release": (BENCH.format(gun=SMG, act="a thumb presses the bolt release and the bolt slams "
                                                 "forward."),
                                    ISO + "one single sharp light metallic clack of a bolt slamming home, then "
                                    "silence.", 3.0, 4, dict(max_len=0.35, tail_db=40)),
    "weapons/heron_charge": (BENCH.format(gun="a black semi-automatic rifle", act="the charging handle is pulled all "
                                          "the way back and released, so the heavy bolt slams forward."),
                             ISO + "a heavy metallic scrape as the charging handle is pulled back and a loud solid "
                             "clack as the bolt slams forward, then silence.", 3.0, 4,
                             dict(max_len=0.9, tail_db=40, min_gap=0.8, attack_max=0.2)),
    "weapons/heron_bolt_release": (BENCH.format(gun="a black semi-automatic rifle", act="a thumb slaps the bolt "
                                                "catch and the bolt slams forward."),
                                   ISO + "one single heavy solid metallic clack of a rifle bolt slamming home, then "
                                   "silence.", 3.0, 4, dict(max_len=0.4, tail_db=40)),
    # ---------------------------------------------------------------- throwing knife (extra)
    "weapons/knife_throw": ("A hand throws a small slim knife across an empty room; it spins through the air.",
                            ISO + "a quick sharp whoosh of a spinning blade cutting the air, then silence.", 3.0, 4,
                            dict(max_len=0.5, tail_db=35, attack_max=0.25)),
    "weapons/knife_hit": ("A thrown knife sticks hard into a wooden target board, once.",
                          ISO + "one short hard thunk of a blade sticking into wood with a tiny metallic ring, then "
                          "silence.", 3.0, 4, dict(max_len=0.45, tail_db=40)),
}


def take_flag():
    while True:
        try:
            fd = os.open(FLAG, os.O_CREAT | os.O_EXCL | os.O_WRONLY)
            os.write(fd, f"round5-weapon-sfx {os.getpid()} {time.ctime()}".encode())
            os.close(fd)
            print("GPU flag taken", flush=True)
            return
        except FileExistsError:
            time.sleep(0.3)


def drop_flag():
    try:
        os.remove(FLAG)
        print("GPU flag released", flush=True)
    except FileNotFoundError:
        pass


def args_for(name, job, gen=True):
    scene, sound, seconds, seeds, cut = job
    a = [sys.executable, TOOL, "gen" if gen else "cut", "--name", name, "--root", ROOT, "--variations", "4"]
    for k, v in cut.items():
        a += ["--" + k.replace("_", "-"), str(v)]
    if gen:
        a += ["--scene", scene, "--sound", sound, "--seconds", str(seconds), "--seeds", str(seeds), "--seed", "501",
              "--lora", "turbo4", "--no-cut"]
    return a


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--only", default="")
    ap.add_argument("--cut-only", action="store_true")
    a = ap.parse_args()
    names = [n for n in JOBS if not a.only or n in a.only.split(",")]
    if not a.cut_only:
        take_flag()
        try:
            for n in names:
                print("== gen", n, flush=True)
                subprocess.run(args_for(n, JOBS[n]), check=True, cwd=PROJECT)
        finally:
            try:
                import urllib.request
                import json
                req = urllib.request.Request("http://127.0.0.1:8188/free", data=json.dumps(
                    {"unload_models": True, "free_memory": True}).encode(), headers={"Content-Type": "application/json"})
                urllib.request.urlopen(req, timeout=60).read()
            except Exception as e:  # noqa: BLE001
                print("free failed", e)
            drop_flag()
    for n in names:
        print("== cut", n, flush=True)
        subprocess.run(args_for(n, JOBS[n], gen=False), check=True, cwd=PROJECT)


if __name__ == "__main__":
    main()
