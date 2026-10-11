"""Krea2 input images for the TRELLIS-first vehicle test (no LoRA, 1024 x 1024, 8 steps).

  python assets/props/vehicles/_trellis/gen_inputs.py [--only city_car,moving_truck] [--seeds 11,23]

The style suffix is the one the TRELLIS.2 prop test used (assets/props/_tests/trellis2/inputs/_prompts.json),
with a front three-quarter view asked for in the subject (a rear three-quarter view for the abandoned cars with an
open boot). Writes inputs/<id>_s<seed>.png and inputs/_prompts.json.
Take the shared gpu_busy flag around this script (see the art lead's GPU rule).
"""
import argparse
import json
import os
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", "..", ".."))
sys.path.insert(0, os.path.join(ROOT, "tools"))
import comfy_gen as cg  # noqa: E402

STYLE = ("stylized 3D game prop render, single isolated object centered, three-quarter view from slightly above, the "
         "whole object fully in frame with empty margin around it, plain flat light grey studio background, soft even "
         "diffuse lighting, shadowless, hand-painted stylized texture, chunky simplified readable shapes, soft bevelled "
         "edges, clean color blocks, Valorant and Fortnite prop style, clean game asset")
SUBJECTS = {
    "city_car": "a compact near-future electric city hatchback car seen from the front three-quarter view, muted sage "
                "green body paint, dark tinted wrap-around windows, short sloped bonnet, rounded boxy cabin, matte "
                "graphite bumpers and wheel-arch trims, slim pale headlight strip, chunky dark tyres with simple light "
                "grey wheel covers, no logos, no text, no number plate.",
    "moving_truck": "a near-future electric cab-over box truck seen from the front three-quarter view, flat-fronted cream "
                    "cab with a wide dark windscreen, a long tall cream cargo box behind the cab with one broad muted "
                    "clay-orange stripe along its side, graphite chassis, bumper and side skirts, three axles with chunky "
                    "dark tyres and grey hubs, no logos, no text, no number plate.",
    "kerb_pod": "a small driverless parcel delivery pod vehicle seen from the front three-quarter view, rounded boxy cream "
                "body on four small wheels, a wrap-around dark glass band at the front, a side panel of small light grey "
                "locker doors in a neat grid, a graphite lower skirt, one thin teal light strip, no logos, no text.",
    # Abandoned cars (DIRECTION_LOG 19: "cars left with open boots and doors"). A REAR three-quarter view, so the
    # open boot reads in the input and TRELLIS builds it.
    "city_car_open": "a small near-future European-style hatchback city car seen from the rear three-quarter view, "
                     "showing its back and its left side, the rear hatch tailgate raised wide open upward revealing the "
                     "boot with a packed suitcase and a soft duffel bag inside, the left front driver door swung wide "
                     "open showing the seat inside, muted terracotta clay-red body paint, dark tinted windows, matte "
                     "graphite bumpers and wheel-arch trims, slim pale tail-light strips, chunky dark tyres with simple "
                     "light grey wheel covers, no logos, no text, no number plate.",
    "estate_car_open": "a near-future estate station wagon car seen from the rear three-quarter view, showing its back "
                       "and its left side, a long flat roof with slim roof rails, the large rear tailgate raised wide "
                       "open upward revealing a deep boot with stacked cardboard boxes and a bag inside, the left rear "
                       "passenger door swung wide open, muted slate blue body paint, dark tinted windows, matte graphite "
                       "bumpers and wheel-arch trims, slim pale tail-light strip, chunky dark tyres with simple light "
                       "grey wheel covers, no logos, no text, no number plate.",
    "burnt_car": "a burnt-out wrecked car shell seen from the rear three-quarter view, showing its back and its left "
                 "side, a compact sedan body charred matte black and dark charcoal grey all over, scorched faded muted "
                 "clay-orange paint left only along the lower edges, all windows gone leaving empty black window "
                 "frames, a sooty blackened empty interior with bare seat frames, the tyres melted flat and burnt "
                 "away so the car sits low on bare dark steel wheel rims touching the ground, broad flat painted "
                 "colour shapes, no rust streaks, no logos, no text, no number plate.",
    "city_car_open_b": "a compact near-future electric city microcar seen from the rear three-quarter view, showing its "
                       "back and its left side, a short tall rounded boxy body, the left door swung wide open showing "
                       "the seat inside, muted cream body paint, dark tinted wrap-around windows, matte graphite "
                       "bumpers and wheel-arch trims, slim pale tail-light strip, chunky dark tyres with simple light "
                       "grey wheel covers, no logos, no text, no number plate.",
}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--only", default="")
    ap.add_argument("--seeds", default="11,23")
    ap.add_argument("--out-dir", default=os.path.join(HERE, "inputs"),
                    help="where the candidates go (keep work files off a full drive; copy the picks back)")
    a = ap.parse_args()
    only = set(filter(None, a.only.split(",")))
    out_dir = a.out_dir
    os.makedirs(out_dir, exist_ok=True)
    log_path = os.path.join(out_dir, "_prompts.json")
    log = json.load(open(log_path)) if os.path.exists(log_path) else {}
    for pid, subject in SUBJECTS.items():
        if only and pid not in only:
            continue
        for seed in [int(s) for s in a.seeds.split(",")]:
            name = f"{pid}_s{seed}"
            out = os.path.join(out_dir, name + ".png")
            prompt = subject + " " + STYLE
            t0 = time.time()
            cg.generate(prompt, out, 1024, 1024, seed, 8)
            log[name] = {"prompt": prompt, "seed": seed, "secs": round(time.time() - t0, 1),
                         "model": "krea2_turbo_fp8_scaled, no LoRA, 8 steps, cfg 1"}
            json.dump(log, open(log_path, "w"), indent=1)
            print("wrote", out, flush=True)


if __name__ == "__main__":
    main()
