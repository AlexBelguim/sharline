"""Krea2 input images for the TRELLIS-first vehicle test (no LoRA, 8 steps, 1024 x 1024 unless --size says otherwise).

  python assets/props/vehicles/_trellis/gen_inputs.py [--only city_car,moving_truck] [--seeds 11,23] [--size 1536x640]

The truck_long_* subjects (2026-10-11) ask for the old mover's 10.5 m rigid truck seen side-on in a wide frame; the
pick, truck_long_f seed 11 at 1536x640, is inputs/PICK_moving_truck_long_f_s11.png. Non-square names get a _WxH suffix.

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
# The 2060s electric-vehicle recipe (art/STYLE_GUIDE.md 1-4 and the user's lore notes, 2026-10-11).
EV = ("a grounded near-future 2060s electric vehicle of original design, a smooth monolithic body with generous "
      "chamfers, big simple forms and a few crisp panel lines, a closed front with no grille and one slim light bar, "
      "flush door handles, large glass areas, a small charge-port flap on the front wing, chunky wheels with simple "
      "flat aero covers, slightly exaggerated chunky proportions with a readable silhouette, painted slightly flat "
      "matte colours, one accent colour over a neutral base, clean paint, no reflections, no grime, no rust, no "
      "logos, no text, blank number plates, not a present-day production car, not neon cyberpunk, not photoreal")
# Round-2 wording that made the SUV references read like the long truck's (chunky, painted, dark glass, no badge).
TOY = ("a chunky stylized game car, simplified toy-like shapes with big soft bevels like a hand-painted 3D game prop, ")
DARK = "dark tinted opaque windows that hide the interior, no badge or emblem on the nose"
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
    # 2026-10-11: the first truck came out 6.4 m long. These ask for the old mover's 10.5 m rigid truck, side-on enough
    # that the whole length shows, with clean flat-albedo paint (no grime or rust).
    "truck_long_a": "a long rigid three-axle electric box truck about ten and a half metres long, seen from the side "
                    "three-quarter view so its whole length shows from the front bumper to the rear doors, a short "
                    "flat-fronted cream cab-over cab, a very long tall cream cargo box about three times as long as the "
                    "cab, one broad muted clay-orange stripe along the box, graphite chassis, bumper and side skirts, one "
                    "front axle and a tandem rear axle with chunky dark tyres and grey hubs, clean new paint, no dirt, no "
                    "grime, no rust, flat even albedo colours, no logos, no text, no number plate.",
    "truck_long_b": "a long removal lorry, a rigid box truck on a three-axle chassis, viewed mostly from the side with a "
                    "little of the front visible and the full length in frame: a compact cream cab-over cab at the front "
                    "and a long cream box body three times its length, the box roof a little higher than the cab roof, a "
                    "single broad clay-orange stripe, graphite wheel arches and side skirts, chunky dark tyres, spotless "
                    "clean paint without weathering, dirt or rust, evenly lit flat colours, no logos, no text, no number "
                    "plate.",
    # Round 2: a and b came out about 2.3:1 in the image (real trucks are taller than the 3.2 m mover). Ask for a low,
    # stretched, stylized build and give it a wider frame (--size 1536x640).
    "truck_long_c": "an extra long low rigid box truck with very stretched proportions, the whole truck more than three "
                    "times as long as it is tall, seen from the side at a slight three-quarter angle that shows a little "
                    "of the front, the full length in frame with margin at both ends, a short cream cab-over cab, a long "
                    "low cream cargo box with its roof level with the cab roof and about three times as long as the cab, "
                    "one broad clay-orange stripe, graphite chassis and deep side skirts, one front axle and a tandem rear "
                    "axle with chunky dark tyres, clean flat paint, no dirt, no grime, no rust, no logos, no text, no "
                    "number plate.",
    "truck_long_d": "a chunky stylized toy-like game truck, long and low, a rigid three-axle box truck seen from the side "
                    "with a slight three-quarter angle, very elongated: a small rounded cream cab-over cab and a long flat "
                    "cream cargo box three times its length with the same roof height, big soft bevels, one wide "
                    "clay-orange stripe, graphite bumper, chassis and skirts, chunky dark tyres with grey hubs, spotless "
                    "flat colours with no weathering, dirt or rust, no logos, no text, no number plate.",
    # Round 3: c gives the side-on view, d the clean stylized look; e asks for both in a 3:1 frame.
    "truck_long_e": "a chunky stylized game truck, a long low rigid box truck seen mostly from the side at a slight "
                    "three-quarter angle that shows a little of the front, the full length in frame with margin at both "
                    "ends, very stretched proportions, more than three times as long as it is tall, a short rounded cream "
                    "cab-over cab, a long low flat cream cargo box about three times the cab's length with its roof level "
                    "with the cab roof, big soft bevels, one wide clay-orange stripe, graphite bumper, chassis and deep "
                    "side skirts, one front axle and a tandem rear axle with chunky dark tyres and grey hubs, spotless "
                    "flat colours with no weathering, dirt, grime or rust, no logos, no text, no number plate.",
    # Round 4: TRELLIS read e's near eye-level side view as too wide (3.1 m at 10.5 m). A higher camera shows the roof,
    # which gives it the width.
    "truck_long_f": "a chunky stylized game truck, a long narrow rigid box truck seen from a high side three-quarter "
                    "angle above, looking down so the long flat roof of the cargo box and a little of the front are "
                    "visible, the full length in frame with margin at both ends, very stretched proportions, the truck "
                    "four times as long as it is wide, a short rounded cream cab-over cab, a long cream cargo box about "
                    "three times the cab's length with its roof level with the cab roof, big soft bevels, one wide "
                    "clay-orange stripe, graphite bumper, chassis and side skirts, one front axle and a tandem rear axle "
                    "with chunky dark tyres, spotless flat colours with no weathering, dirt, grime or rust, no logos, no "
                    "text, no number plate.",
    # 2026-10-11, the vehicle set. Round 1 asked for present-day cars (sedan, pickup, van, semi tractor and trailer):
    # TRELLIS made them well, but the user rejected the look: "the car is really bad and also doesn't fit the style,
    # theme and lore". Round 2 follows the lore (art/STYLE_GUIDE.md 1-4): grounded 2060s electric vehicles of an
    # abandoned estate, clean and stylized like the long truck's reference. EV is the shared recipe; each subject
    # adds the archetype, the colours (one accent over a neutral base) and the view.
    "suv_car_a": "a compact family crossover SUV, " + EV + ", a cream body with a sage green roof and sage lower "
                 "cladding, seen from a high front three-quarter angle above so the roof and the whole length are "
                 "visible.",
    "suv_car_b": "a tall boxy utility crossover SUV with a near-vertical tailgate and a long flat roof, " + EV + ", a "
                 "warm grey body with clay-orange lower cladding and wheel arches, seen from a high front "
                 "three-quarter angle above so the roof and the whole length are visible.",
    "suv_car_c": "a rounded wedge-shaped crossover SUV with a sloping roofline and a wraparound glass canopy, " + EV
                 + ", a slate blue body with a cream roof, seen from a high front three-quarter angle above so the "
                 "roof and the whole length are visible.",
    # SUV round 2: round 1 (a-c) read as glossy present-day renders, showed the seats through clear glass and put a
    # badge on the nose. Push it toward the long truck's painted, chunky look; dark glass hides the interior.
    "suv_car_d": "a chunky stylized game car, a tall boxy utility crossover SUV with a near-vertical tailgate and a long "
                 "flat roof, simplified toy-like shapes with big soft bevels like a hand-painted 3D game prop, " + EV
                 + ", dark tinted opaque windows that hide the interior, no badge or emblem on the nose, a cream body "
                 "with clay-orange lower cladding and wheel arches, seen from a high front three-quarter angle above "
                 "so the roof and the whole length are visible.",
    "suv_car_e": "a chunky stylized game car, a compact family crossover SUV with a short bonnet and an upright cabin, "
                 "simplified toy-like shapes with big soft bevels like a hand-painted 3D game prop, " + EV + ", dark "
                 "tinted opaque windows that hide the interior, no badge or emblem on the nose, a sage green body with "
                 "a cream roof and graphite lower cladding, seen from a high front three-quarter angle above so the "
                 "roof and the whole length are visible.",
    # The other archetypes, with the round-2 wording that worked for the SUV (TOY + EV + DARK): two prompt variants
    # each, the user picks from a sheet before TRELLIS.
    "suv_car_open": TOY + "a compact family crossover SUV with a short bonnet and an upright cabin, " + EV + ", " + DARK
                    + ", a sage green body with a cream roof and graphite lower cladding, abandoned: its tailgate swung "
                    "up wide open over an empty boot and the driver's door left ajar, seen from a high rear "
                    "three-quarter angle above so the open tailgate, the roof and the whole length are visible.",
    "sedan_car_a": TOY + "a low four-door saloon with a smooth fastback roofline, " + EV + ", " + DARK + ", a slate blue "
                   "body with a cream roof, seen from a high front three-quarter angle above so the roof and the whole "
                   "length are visible.",
    "sedan_car_b": TOY + "a crisp three-box four-door saloon with a short flat boot, " + EV + ", " + DARK + ", a cream "
                   "body with clay-orange lower sills and mirror caps, seen from a high front three-quarter angle above "
                   "so the roof and the whole length are visible.",
    "pickup_truck_a": TOY + "a double-cab pickup truck with four doors and an open cargo bed with a closed tailgate, "
                      + EV + ", " + DARK + ", a sage green body with graphite lower cladding and bed rails, seen from a "
                      "high front three-quarter angle above so the empty bed, the roof and the whole length are visible.",
    "pickup_truck_b": TOY + "a boxy utility pickup truck with a short bonnet, a double cab and a long open cargo bed, "
                      + EV + ", " + DARK + ", a clay-orange body with a cream roof and graphite bed rails, seen from a "
                      "high front three-quarter angle above so the empty bed, the roof and the whole length are visible.",
    "panel_van_a": TOY + "a high-roof delivery panel van with a short sloped nose, " + EV + ", " + DARK + ", a cream "
                   "body with one broad clay-orange stripe, its two rear doors swung open showing parcels stacked "
                   "inside, seen from a high rear three-quarter angle above so the open doors and the whole length are "
                   "visible.",
    "panel_van_b": TOY + "a boxy forward-control delivery van with a flat front and a tall square body, " + EV + ", "
                   + DARK + ", a slate blue body with a cream roof, its side sliding door open showing parcel shelves, "
                   "seen from a high front three-quarter angle above so the open side door, the roof and the whole "
                   "length are visible.",
    "bulldozer_a": "a chunky stylized game construction machine, simplified toy-like shapes with big soft bevels like a "
                   "hand-painted 3D game prop, a compact grounded near-future 2060s electric crawler bulldozer of "
                   "original design, a wide curved front blade, two steel tracks, a small glazed operator cab with a "
                   "protective cage, a smooth battery pack housing instead of an engine stack, no exhaust, muted "
                   "mustard yellow paint with graphite tracks, blade edge and undercarriage, painted slightly flat matte "
                   "colours, clean, no grime, no rust, no logos, no text, seen from a high front three-quarter angle "
                   "above so the blade, the tracks and the whole length are visible.",
    "bulldozer_b": "a chunky stylized game construction machine, simplified toy-like shapes with big soft bevels like a "
                   "hand-painted 3D game prop, a grounded near-future 2060s electric bulldozer of original design with "
                   "a long low body, a wide straight front blade on two push arms, a rear ripper, chunky steel tracks, "
                   "an angular glazed cab, a flush battery housing with cooling slats, muted mustard yellow with a "
                   "cream cab roof and graphite tracks and blade, painted slightly flat matte colours, clean, no grime, "
                   "no rust, no logos, no text, seen from a high front three-quarter angle above so the blade, the "
                   "tracks and the whole length are visible.",
}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--only", default="")
    ap.add_argument("--seeds", default="11,23")
    ap.add_argument("--size", default="1024x1024", help="WxH; a wide frame gives a long truck more pixels")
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
            w, h = (int(v) for v in a.size.split("x"))
            name = f"{pid}_s{seed}" + ("" if (w, h) == (1024, 1024) else f"_{w}x{h}")
            out = os.path.join(out_dir, name + ".png")
            prompt = subject + " " + STYLE
            t0 = time.time()
            cg.generate(prompt, out, w, h, seed, 8)
            log[name] = {"prompt": prompt, "seed": seed, "secs": round(time.time() - t0, 1),
                         "model": "krea2_turbo_fp8_scaled, no LoRA, 8 steps, cfg 1"}
            json.dump(log, open(log_path, "w"), indent=1)
            print("wrote", out, flush=True)


if __name__ == "__main__":
    main()
