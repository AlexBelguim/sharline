"""Ship-hub concept jobs (Krea2 Turbo t2i, no LoRAs). Each job = id, prompt, w, h, seeds."""

STYLE = ("Stylized 3D game environment concept art in the style of a modern hero shooter: clean planar "
         "hard-surface shapes, generous bevels, chunky readable silhouettes, painted slightly flat materials, "
         "soft colour gradients, minimal grime, grounded near-future design, not cyberpunk, no neon. "
         "No people, no text, no letters, no logos.")

SPACE_STYLE = ("Stylized painted game art in the style of a modern hero shooter: clean simplified shapes, soft "
               "colour gradients, readable forms, painted and slightly flat, not photoreal. "
               "No text, no letters, no logos.")

DIR = {
    "A": ("Art direction 'lived-in explorer': warm honey-toned wood panels and woven fabric in sage green and "
          "clay terracotta over slate-grey painted metal frames, cream ceiling panels, simple rounded fittings, "
          "potted plants and hanging greenery, soft warm lamp light, cosy and well cared for."),
    "B": ("Art direction 'sleek modern': smooth cream and warm white rounded panels, soft indirect cove "
          "lighting, pale sage upholstery, slate-grey floor, a few small soft violet accent lights used "
          "sparingly, calm, airy and minimal, gently curved walls."),
    "C": ("Art direction 'rugged hauler': heavy industrial slate-grey steel with chunky ribs and bolted "
          "plates, safety-orange painted frames and handrails, cream utility panels, grated metal floors, clear "
          "bright work lighting, practical and sturdy, clean and well maintained, not dirty."),
}

SKY = ("Outside in space: a huge Earth-like planet with blue oceans, green and tan continents and white cloud "
       "swirls; three moons hang in the sky, a small green-and-blue ocean moon, a white icy moon with pale blue "
       "cracks and an ochre sand-dune desert moon; two suns, a large warm white sun and a smaller orange sun, "
       "over a deep blue starfield.")

ROOM = {
    "cockpit": ("Interior of a small starship cockpit, viewed from behind and slightly above an empty pilot "
                "seat. A wide wrap-around panoramic canopy window fills most of the image. " + SKY +
                " The huge planet fills the lower right of the window, the suns are near the upper left. A low "
                "console wraps under the window with chunky physical controls and a few small screens that show "
                "only simple abstract shapes. The left third of the view is calm open space."),
    "lounge": ("Interior of the living quarters of a small starship: a cosy lounge with a built-in sofa bench "
               "and a low table, a compact galley kitchen counter with a cooktop, cupboards and a kettle along "
               "one wall, and a sleeping bunk set into a wall alcove with a curtain half drawn and a small "
               "reading light. A long porthole window shows a blue-green planet in space. Eye-level view down "
               "the room."),
    "workbench": ("Interior of an empty workshop bay on a small starship, ready to be furnished later: a long "
                  "sturdy workbench against the wall with an empty pegboard above it, empty storage shelves and "
                  "drawer cabinets, an overhead crane rail, a clear open floor with plain painted stripes, and a "
                  "large closed bay door at the far end. Eye-level view."),
    "hydro": ("Interior of a hydroponics farm bay on a small starship: rows of tiered grow racks with leafy "
              "green vegetables, herbs and small tomato plants under soft warm white grow lights, a narrow "
              "central walkway, water pipes and round tanks along the walls, a few hanging planters. Eye-level "
              "view down the walkway."),
    "range": ("Interior of a long cargo hold on a small starship converted into a shooting range: a waist-high "
              "shooting counter in the foreground, lanes marked on the floor with plain painted stripes, simple "
              "round targets and flat target boards on stands at different distances down the long hold, stacked "
              "cargo crates and containers along the sides, a big closed cargo ramp door at the far end. "
              "Eye-level view from the shooting counter."),
}

EXT = {
    "A": ("a stout rounded hull with a big bubble observation canopy at the nose, a small glass greenhouse dome "
          "on its back, short stubby wings and one large ring-shaped engine at the tail; warm cream and sage hull "
          "panels with clay-red stripes"),
    "B": ("a smooth flattened lens-shaped hull, wide and low like a river stone, a long slit canopy across the "
          "front, two small upright tail fins and a wide flat engine glow at the rear; cream and warm white "
          "panels with a slate-grey underside and one thin violet accent line"),
    "C": ("a chunky boxy hauler: a blunt cab cockpit at the front with a wide window, a long narrow spine, a big "
          "rectangular cargo module slung underneath with a rear ramp, and four heavy slab-sided engine pods; "
          "slate-grey hull with safety-orange stripes and frames"),
}

PLANET_BLACK = ("A single {subj}, centred and fully visible with plenty of margin around it, lit from the upper "
                "left so the lower right side falls into soft shadow with a gentle terminator, isolated on a pure "
                "flat black background, no stars, no other objects. Stylized painted game asset reference: clean "
                "simplified shapes, soft colour gradients, readable forms, not photoreal. No text, no letters, "
                "no logos.")

PLANETS = {
    "planet_earthlike": ("Earth-like planet with deep blue oceans, green and tan continents with original "
                         "coastlines unlike Earth's, white swirling cloud bands, small polar ice caps and a thin "
                         "glowing blue atmosphere rim"),
    "moon_ocean": ("small Earth-like moon with turquoise shallow seas, many green island chains, thin wispy "
                   "clouds and a thin pale atmosphere rim"),
    "moon_ice": ("icy moon covered in white and pale blue ice sheets, long cyan fracture lines, a few frosted "
                 "craters and no atmosphere"),
    "moon_desert": ("desert moon with ochre, sand and rust-orange dune seas, dry canyons, pale salt flats, a few "
                    "craters and a faint dusty haze rim"),
}

# v2: v1 drew real Earth (North America) every time. Describe invented geography instead.
WORLD = ("a huge lush ocean world, Earth-like but clearly alien: deep blue oceans, one long hook-shaped "
         "green-and-tan supercontinent curving across it and scattered chains of small islands, white cloud "
         "swirls, a glowing blue atmosphere rim, no recognisable Earth continents")
SKY2 = ("Outside in space: " + WORLD + "; three moons hang in the sky, a small green-and-blue ocean moon, a white "
        "icy moon with pale blue cracks and an ochre sand-dune desert moon; two suns close together, a large warm "
        "white sun and a smaller orange sun, over a deep blue starfield.")
ROOM["cockpit_v2"] = ROOM["cockpit"].replace(SKY, SKY2)
ROOM["lounge_v2"] = ROOM["lounge"].replace("shows a blue-green planet in space",
                                           "shows a huge alien ocean world with a hook-shaped green continent")
PLANETS["planet_earthlike"] = ("lush Earth-like alien planet, clearly not Earth: deep blue oceans, one long "
                               "hook-shaped green-and-tan supercontinent and scattered chains of small islands, "
                               "white swirling cloud bands, small polar ice caps and a thin glowing blue "
                               "atmosphere rim, no recognisable Earth continents")

# ---- Round 1b (user picked direction A; twin suns = big white + small orange; full range on its own moon) ----
SKY_A = ("Outside in space: " + WORLD + "; four moons hang in the sky, a small green-and-blue ocean moon, a "
         "white icy moon with pale blue cracks, an ochre sand-dune desert moon and a small slate-grey rocky moon "
         "with flat mesas; one big bright white sun with a much smaller orange companion sun close beside it, "
         "over a deep blue starfield.")
ROOM_A = {
    # The boot camera: the game opens on this view (first person from the pilot seat, no UI).
    "cockpit_boot": ("First-person view from the pilot seat of a small starship, looking straight out through a "
                     "wide wrap-around panoramic canopy window that fills almost the whole image. " + SKY_A +
                     " The huge planet fills the lower right of the view, the moons are spread across the "
                     "middle, the two suns are in the upper left. Only a thin strip of the flight console with a "
                     "few chunky controls shows along the bottom edge, and the curved canopy frame struts show "
                     "at the left, right and top edges. No interface and no screens, a calm cinematic opening "
                     "shot."),
    # The ship console UI (ESC anywhere / F at a station), shown on the flight console screen.
    "console_ui": ("First-person view from the pilot seat of a small starship looking down at the flight "
                   "console: a large wide display screen built into the console, framed by a honey-toned wood "
                   "and slate-grey metal bezel, fills most of the image; a strip of the canopy window at the top "
                   "shows a huge alien ocean planet beyond. On the screen a clean game menu interface in cream and "
                   "sage panels: a navigation bar of six tabs along the top of the screen, each tab only a small "
                   "simple icon and a short grey placeholder bar, the first tab highlighted with a soft violet "
                   "underline; below it a large star map panel showing a stylized planet with thin orbit rings "
                   "and five small moons as circles; on the right a column of rounded cards with grey placeholder "
                   "bars instead of text; a big rounded clay-coloured button block at the lower right. No "
                   "letters, no words, no numbers, placeholder bars only."),
    "cockpit_v2": ("Interior of a small starship cockpit, viewed from behind and slightly above an empty pilot "
                   "seat. A wide wrap-around panoramic canopy window fills most of the image. " + SKY_A +
                   " The huge planet fills the lower right of the window, the suns are near the upper left. A low "
                   "console wraps under the window with chunky physical controls and a few small screens that "
                   "show only simple abstract shapes."),
    "lounge_bunk": ("Interior of the living quarters of a small starship: a cosy lounge with a built-in sofa bench "
                    "with cushions and a low table, and a sleeping bunk set into a wall alcove with a curtain half "
                    "drawn, a folded blanket and a small reading light. A long porthole window above the sofa shows "
                    "a huge alien ocean world with a hook-shaped green continent in space. Eye-level view."),
    "galley": ("Interior of a compact galley kitchen on a small starship: a counter with a two-ring cooktop, a "
               "kettle, cupboards and open shelves with jars and mugs, a small fold-down table with two stools, "
               "a porthole window showing stars and a distant planet. Eye-level view."),
    "workbench": ROOM["workbench"],
    "hydro": ROOM["hydro"],
    "hold": ("Interior of the cargo hold of a small starship, used as cargo storage: stacks of crates, cases and "
             "containers strapped down along both sides under cargo nets, a big closed cargo ramp door at the "
             "far end. Between the crate stacks runs a single improvised shooting lane about ten metres long: a "
             "small folding table with a mat at the near end, and one simple round target board on a stand at "
             "the far end in front of a stack of sandbags. Eye-level view down the lane from the table."),
}
PLANETS["moon_range"] = ("small rugged rocky moon in slate grey and muted sage tones, with flat-topped mesas, long "
                         "straight canyons, pale dusty plains, a few impact craters and a very faint thin "
                         "atmosphere rim")
EXT_A = {
    "ext1": ("a stout rounded hull with a big bubble observation canopy at the nose, a small glass greenhouse "
             "dome on its back, short stubby wings and one large ring-shaped engine at the tail"),
    "ext2": ("a chunky tug-like explorer: a raised cockpit with a wide wraparound window at the front, a long "
             "glass greenhouse strip along its back, two big round engine pods on short side pylons and a belly "
             "hatch for a drop pod"),
    "ext3": ("a broad flying-wing explorer with a long low body, a big wraparound canopy at the nose, a raised "
             "dorsal spine, a deep cargo belly with a rear ramp and two angled tail fins"),
}
EXT_A_PAINT = "warm cream and sage hull panels with clay-red stripes and a slate-grey underside"

W16, H16 = 1536, 864
SEEDS = [11, 12]


def all_jobs():
    jobs = {}
    for d, mat in DIR.items():
        for room, text in ROOM.items():
            jobs[f"{d}_{room}"] = dict(prompt=f"{text} {mat} {STYLE}", w=W16, h=H16)
        jobs[f"{d}_exterior"] = dict(
            prompt=(f"Side profile of a mid-sized personal starship about 35 metres long, flying in space above "
                    f"a blue-green planet, clear readable silhouette, the whole ship in frame: {EXT[d]}. Stylized "
                    f"3D game vehicle concept art in the style of a modern hero shooter: clean planar hard-surface "
                    f"shapes, generous bevels, chunky readable silhouette, painted slightly flat materials, soft "
                    f"colour gradients, grounded near-future design, original design. No people, no text, no "
                    f"letters, no logos."),
            w=W16, h=H16)
    for room, text in ROOM_A.items():
        jobs[f"A1b_{room}"] = dict(prompt=f"{text} {DIR['A']} {STYLE}", w=W16, h=H16)
    for k, shape in EXT_A.items():
        jobs[f"A1b_{k}"] = dict(
            prompt=(f"Side profile of a mid-sized personal starship about 35 metres long, flying in space above "
                    f"a blue-green alien ocean planet, clear readable silhouette, the whole ship in frame: {shape}; "
                    f"{EXT_A_PAINT}. Stylized 3D game vehicle concept art in the style of a modern hero shooter: "
                    f"clean planar hard-surface shapes, generous bevels, chunky readable silhouette, painted "
                    f"slightly flat materials, soft colour gradients, grounded near-future design, original "
                    f"design. No people, no text, no letters, no logos."),
            w=W16, h=H16)
    # Round 1c: the user's exterior pick = 02's tug body + 01's bubble canopy, unarmed.
    merged = ("a chunky tug-like unarmed civilian explorer ship: a big round glass bubble canopy at the nose "
              "wrapping around the cockpit, a long glass greenhouse strip along its back, two big round engine "
              "pods on short side pylons near the rear, a closed cargo ramp at the flat tail and a small drop pod "
              "docked in a hatch under its belly; smooth clean hull with no weapons; " + EXT_A_PAINT)
    ext_style = ("Stylized 3D game vehicle concept art in the style of a modern hero shooter: clean planar "
                 "hard-surface shapes, generous bevels, chunky readable silhouette, painted slightly flat materials, "
                 "soft colour gradients, grounded near-future design, original design. No people, no text, no "
                 "letters, no logos.")
    jobs["A1c_ext_merged_side"] = dict(
        prompt=(f"Side profile of a mid-sized personal starship about 35 metres long, flying in space above a "
                f"blue-green alien ocean planet, clear readable silhouette, the whole ship in frame: {merged}. "
                f"{ext_style}"), w=W16, h=H16)
    jobs["A1c_ext_merged_34"] = dict(
        prompt=(f"Three-quarter front view from slightly above of a mid-sized personal starship about 35 metres "
                f"long, flying in space above a blue-green alien ocean planet, one big white sun and a small "
                f"orange companion sun in the sky, the whole ship in frame: {merged}. {ext_style}"), w=W16, h=H16)
    jobs["P_sky_v2"] = dict(
        prompt=("Space view from high orbit: " + WORLD + ", fills the lower half of the picture. Around it hang "
                "four moons at different distances: a smaller green-and-blue ocean moon with islands, a white icy "
                "moon with pale blue cracks, an ochre desert moon with dunes and craters, and a small slate-grey "
                "rocky moon with flat mesas. In the upper left sky one big bright white sun with a much smaller "
                "orange companion sun close beside it. Deep blue-black starfield with a faint soft violet haze. "
                + SPACE_STYLE + " No spacecraft."),
        w=W16, h=H16)
    jobs["P_twin_suns_v2"] = dict(
        prompt=("Two suns in black space: one big bright white sun with a soft wide glow halo, and a much smaller "
                "deep orange companion sun close beside it to the lower right with its own small glow, a few faint "
                "stars, nothing else. " + SPACE_STYLE),
        w=W16, h=H16)
    jobs["X_drop_launch_v2"] = dict(
        prompt=("A small armoured drop pod with stubby fins drops out of the belly hatch of a stout rounded "
                "explorer starship with warm cream and sage hull panels and clay-red stripes, and dives toward a "
                "huge blue-green alien ocean planet with a hook-shaped green continent, its thrusters firing small "
                "blue flames, seen from behind and above the drop pod with the mothership above it, one big white "
                "sun and a small orange companion sun in the upper left. Dynamic launch moment. " + SPACE_STYLE +
                " Original spacecraft design."),
        w=W16, h=H16)
    jobs["P_sky"] = dict(
        prompt=("Space view from high orbit: " + WORLD + ", fills the lower half of the picture. Around it "
                "hang three moons at different distances: a smaller green-and-blue ocean moon with islands, a white "
                "icy moon with pale blue cracks, and an ochre desert moon with dunes and craters. Two suns shine in "
                "the upper left sky: a large warm white sun and a smaller orange sun beside it. Deep blue-black "
                "starfield with a faint soft violet haze. " + SPACE_STYLE + " No spacecraft."),
        w=W16, h=H16)
    for k, subj in PLANETS.items():
        jobs[f"P_{k}"] = dict(prompt=PLANET_BLACK.format(subj=subj), w=1024, h=1024)
    jobs["P_twin_suns"] = dict(
        prompt=("Two suns side by side in black space: a large warm white-yellow star and a smaller deep orange "
                "star a short distance to its right, each with a soft round glow halo and gentle lens bloom, a "
                "few faint stars, nothing else. " + SPACE_STYLE),
        w=W16, h=H16)
    jobs["X_drop_launch"] = dict(
        prompt=("A small armoured drop pod with stubby fins detaches from the open belly hatch of a larger "
                "mothership and dives toward a huge blue-green Earth-like planet, its thrusters firing small blue "
                "flames, seen from behind and above the drop pod, the mothership hull above, two suns in the "
                "upper left, a moon in the distance. Dynamic launch moment. " + SPACE_STYLE +
                " Original spacecraft design."),
        w=W16, h=H16)
    return jobs


if __name__ == "__main__":
    for k, v in all_jobs().items():
        print(k, v["w"], v["h"], len(v["prompt"]))
