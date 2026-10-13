"""Polar-night concept images for the fjord range (design/maps/range/FJORD_RANGE.md), with Krea2 via ComfyUI.

Run:  python gen_concepts.py [name ...]     (ComfyUI on 127.0.0.1:8188; existing images are skipped)
Uses tools/comfy_gen.py: `refs` runs the wrapper's Krea2 identity edit (the only LoRA allowed), with the theme B
concepts (design/maps/range/concepts/themeB_*) as the scene and, for the sky views, the planet art from
art/briefs/ship_hub/planets/ as the subject. No brands, no logos, no text; original designs only.

The identity edit keeps the reference's composition even at a low ref_boost (03 with the deck view at 1.5 came out as
the deck view again: kept as 02b_deck_view_holo_board, seed 103), so the new compositions (03-07) are text-to-image
with the same style prompt the theme B concepts were made with (design/maps/range/_work/gen_concepts.sh).
"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(ROOT, "tools"))
import comfy_gen  # noqa: E402

CONCEPTS = os.path.join(ROOT, "design", "maps", "range", "concepts")
PLANETS = os.path.join(ROOT, "art", "briefs", "ship_hub", "planets")
OV1 = os.path.join(CONCEPTS, "themeB_overview_s31.png")
OV2 = os.path.join(CONCEPTS, "themeB_overview_s32.png")
GROUND = os.path.join(CONCEPTS, "themeB_ground_v2_s61.png")
PLANET = os.path.join(PLANETS, "02_planet_earthlike.jpg")

STYLE = ("Stylized hand-painted video game environment concept art, clean chunky hard-surface shapes with generous "
         "bevels, flat painted materials, saturated clean colours, no photoreal grime, near-future 2060s, readable "
         "silhouettes. No text, no letters, no numbers, no logos.")
NIGHT = ("Polar night on an icy moon: a deep navy blue night sky full of stars, a huge blue and green planet with white "
         "clouds hanging low over the fjord, nearly full, glowing with a bright blue atmosphere rim and lighting the "
         "snow with cool blue light; a teal-green aurora with violet tops ripples above the mountains. Clean bright "
         "snow on the ground and the mountains, dark fjord water with shore ice.")
FACILITY = ("Cream panels with dark graphite frames and glowing teal light strips, warm amber hazard edges, lit "
            "windows, warm floodlight masts casting pools of light on the snow, glowing teal holographic signs.")

JOBS = [
    # name, prompt, refs, ref_boost, seed
    ("01_overview_night",
     "Change this scene to polar night on an icy moon. Keep the same layout, buildings, covered firing deck, long "
     "range, tunnel in the cliff, movement course and fjord. Cover the ground, the range, the berms and the mountains "
     "in clean bright snow, with ice along the shore. Make the sky a deep navy night full of stars with a huge glowing "
     "blue and green planet low over the fjord on the right and a teal-green aurora above the mountains. The "
     "buildings glow with teal light strips and lit windows, warm floodlight masts make pools of light along the "
     "range, the tunnel in the cliff is lit from inside, glowing teal holographic signs. " + STYLE,
     [OV1], 4.0, 101),
    ("02_deck_view_night",
     "Change this scene to polar night on an icy moon. Keep the same first-person view from the bench under the "
     "roof. The gravel range becomes packed bright snow lit by warm floodlight pools; the training robots still face "
     "us, each with its glowing halo ring and a thin glowing red-orange outline; the teal light strips in the roof "
     "glow; the bench screen shows a teal hologram. Above the dark snowy cliffs a deep navy starry sky with a "
     "teal-green aurora, and a huge glowing blue planet low over the fjord on the right. " + STYLE,
     [GROUND], 4.0, 102),
    ("03_arena_random_spawn",
     "View from a raised covered shooting stand over a snowy training arena about fifty metres deep, at polar night "
     "on an icy moon. Low concrete walls and crates as cover, a small raised platform and a tower; dark humanoid "
     "training robots with glowing halo rings rise out of glowing round floor hatches at different distances; a "
     "giant floating teal holographic scoreboard of glowing panels and bars hovers above the far snow berm; warm "
     "floodlight masts at the corners. Dark snowy mountains, a starry navy sky with a teal-green aurora and a huge "
     "blue planet low on the right. Teal and red-orange holographic accents. " + FACILITY + " " + STYLE,
     [], 4.0, 103),
    ("04_grenade_yard",
     "A grenade training yard against a snowy granite cliff at polar night on an icy moon, seen from a raised "
     "throwing deck with railings in the foreground. Glowing teal distance arcs on the snow, a small two-room "
     "concrete kill house with open doorways and windows, a three metre wall to lob grenades over, a ring of dark "
     "training robots with glowing halo rings around a glowing target marker, a dense grey smoke dome sitting on the "
     "ground, warm floodlights. Starry navy sky with an aurora. " + FACILITY + " " + STYLE,
     [], 4.0, 104),
    ("05_side_range_drill",
     "First-person view from a booth pad under a covered concourse, looking into a small open-air walled "
     "aim-training range at polar night on an icy moon. A dark slate floor with a faint teal grid, tall dark walls on "
     "both sides with teal light strips, a dark backdrop wall at the far end, and in front of it glowing red-orange "
     "holographic sphere targets floating in a loose grid. A small teal holographic console beside the pad. Above "
     "the walls a starry navy sky with a teal-green aurora and the edge of a huge blue planet. " + STYLE,
     [], 4.0, 105),
    ("06_holo_scoreboard",
     "A giant floating teal holographic scoreboard above a snowy training arena at polar night on an icy moon: "
     "glowing translucent panels, bars, rings and simple abstract icons with no readable writing, scanlines and "
     "glowing edges, hovering above a snow berm. Below it the snowy arena with low walls, glowing round floor "
     "hatches and dark training robots with glowing halo rings, warm floodlights. A huge blue planet and a "
     "teal-green aurora in the starry navy sky. " + STYLE,
     [], 4.0, 106),
    ("07_tunnel_sniper_lane",
     "A long snowy shooting range at polar night on an icy moon, seen from the far end of the range looking at a "
     "big lit tunnel portal cut into a dark snowy granite cliff. Inside, the tunnel is lit by rows of glowing teal "
     "ceiling ribs and warm spotlights; far inside, dark training robots with glowing halo rings and bone-white "
     "steel target plates stand in pools of light. Warm floodlight masts on snow berms along the range, starry navy "
     "sky with a teal-green aurora above the cliff. " + STYLE,
     [], 4.0, 107),
    ("08_overview_twilight",
     "Change this scene to a blue-hour twilight on an icy moon: the twin suns are just below the horizon behind the "
     "viewer, the sky is a luminous deep blue with a warm orange and teal glow along the horizon, a huge pale blue "
     "planet hangs low over the fjord on the right, a few stars. Keep the same layout, buildings, firing deck, range, "
     "tunnel and course. Clean snow everywhere, ice on the shore, building lights and teal strips on, floodlights "
     "on. " + STYLE,
     [OV1], 4.0, 108),
    # 02_deck_view_night_v2: 02's rim tinted the whole robots red, this re-roll shows no rim at all (both kept).
    # 09_overview_deep_night: the first roll (OV2, seed 109) kept the bare gravel ground; this one replaced it.
    ("02_deck_view_night_v2",
     "Change this scene to polar night on an icy moon. Keep the same first-person view from the bench under the "
     "roof. The gravel range becomes packed bright snow lit by warm floodlight pools; the training robots still face "
     "us, their bodies dark graphite, each with its glowing halo ring and only a very thin glowing red-orange line "
     "along the edge of its silhouette; the teal light strips in the roof glow; the bench screen shows a teal "
     "hologram. Above the dark snowy cliffs a deep navy starry sky with a teal-green aurora, and a huge glowing blue "
     "planet low over the fjord on the right. " + STYLE,
     [GROUND], 4.0, 112),
    ("09_overview_deep_night",
     "Change this scene to a very dark polar night on an icy moon. Keep the same layout, buildings, firing deck, "
     "range, tunnel and course. Thick clean snow now covers all the ground, the range, the course platform, the "
     "roofs and the mountains, and the shore is frozen. The planet is only a thin bright crescent low over the fjord; "
     "the scene is lit almost only by the facility: glowing teal light strips, lit windows, warm floodlight pools on "
     "the snow, the lit tunnel. A black-blue sky with dense stars and a strong teal-green aurora. " + STYLE,
     [OV1], 4.0, 119),
    ("sky_01_planet_aurora",
     "Put this planet into the sky of this scene and make it polar night on an icy moon. The planet is huge, about a "
     "third of the picture wide, hanging low over the fjord between the snowy mountains, nearly full, with a "
     "glowing blue atmosphere rim. Add two small moons, one grey and one teal, and a small orange moon; a dense "
     "starfield with a faint purple band; a bright teal-green aurora with violet tops arcing across the sky. The "
     "fjord water is dark with the planet's reflection and shore ice. Clean snow on the land and the buildings, teal "
     "light strips glowing. " + STYLE,
     [OV2, PLANET], 4.0, 110),
    ("sky_02_planet_no_aurora",
     "Put this planet into the sky of this scene and make it polar night on an icy moon. The planet is huge, about a "
     "third of the picture wide, hanging low over the fjord between the snowy mountains, nearly full, with a "
     "glowing blue atmosphere rim. Add two small moons, one grey and one teal, and a small orange moon, and a dense "
     "starfield with a faint purple band. No aurora: a clear calm navy sky. The fjord water is dark with the "
     "planet's reflection and shore ice. Clean snow on the land and the buildings, teal light strips glowing. "
     + STYLE,
     [OV2, PLANET], 4.0, 111),
]


def main(names):
    for name, prompt, refs, boost, seed in JOBS:
        if names and name not in names:
            continue
        out = os.path.join(HERE, "_work", name + ".png")     # raw PNGs (gitignored); make_sheet.py -> JPGs
        if os.path.exists(out):
            print("exists", out)
            continue
        try:
            comfy_gen.generate(prompt, out, 1536, 864, seed, 8, refs=refs, ref_boost=boost)
        except Exception as e:  # keep going; the log says which failed
            print("FAILED", name, e)
    print("ALLDONE")


if __name__ == "__main__":
    main(sys.argv[1:])
