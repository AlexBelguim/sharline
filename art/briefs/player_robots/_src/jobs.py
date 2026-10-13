"""Player-robot concept jobs (Krea2 Turbo t2i, no LoRAs). Each job = id -> prompt, w, h. Seeds 11 and 12.

Round 1 (A android, C work-frame): one-image turnarounds (front three-quarter, side and back of ONE design, so the
views agree) plus single full-body views. Those prompts still drew a halo ring; the user then asked for no halo in
concept art (the game adds it), so round 1 images are cleaned with `dehalo.py`, and every later prompt leaves the
space above the head empty instead. Direction B (cyborg, partial human face) was dropped before it ran.

Round 2 (user feedback): variants A2 / C2, friendly screen-face frames (F1, F2) with an expression sheet, a hover
frame (H), a rear-camera frame (R), lineups of gimmick frames (L), and the modularity sheets (M).
Round 3: C3 / C4 replace C, R3 moves the rear camera to the upper back, the hover frame is rebuilt to fly (H2, H3)
with a ball-roller fallback (H4). Round 4: the painted game style (STYLE2), a signature colourway and three
alternates per frame (FRAMES, P*_turn / P*_col), F1 skins (SK1, SK2) and the head and upgrade sheets (M2).
Not every job here ran (A2 and C2 were planned, then replaced by later requests); generated_log.jsonl lists
what did.

The user's mood references are NEVER named in a prompt. Prompts describe original shapes and steer away from their
signatures: no monitor-box head with a glowing chest core, no single big round optic or round screen face, no tall
rabbit-ear antennae with chunky shoulder plates, no clean white body with a dark visor band."""

STYLE = ("Stylized 3D character concept art for a modern hero shooter game: clean planar hard-surface shapes, "
         "generous chamfered bevels, chunky readable silhouette, painted slightly flat materials with soft colour "
         "gradients, minimal grime, grounded near-future design, not cyberpunk, no neon, original design. "
         "Plain light grey studio background, soft even lighting. No text, no letters, no numbers, no logos, "
         "no weapons.")

# Round 1 body text, exactly as run (it asked for a halo; the images are de-haloed afterwards).
BODY_V1 = ("An original humanoid robot about 1.8 metres tall with normal adult human proportions. Its body is built "
           "like a jointed artist's mannequin from separate rigid armoured shells: a pelvis block, a torso shell, "
           "upper-arm shells, forearm shells, hands, thigh shells, shin shells and feet, linked by compact visible "
           "mechanical joints at the neck, shoulders, elbows, wrists, hips, knees and ankles. Nothing soft, no cloth. "
           "A flat mounting plate with short rails sits on its upper back for a compact jetpack, and each hip plate "
           "carries a short mounting rail for a holster or pouch. The top of the head is smooth and clear, with no "
           "antennas, no ears and no crest. A thin glowing white ring floats level above the head, a hand's width "
           "over it, like a tech halo.")

# Round 2 body text: no halo drawn, but nothing above the head either (the game puts the halo there).
BODY = ("An original humanoid robot about 1.75 metres tall with normal adult human proportions. Its body is built "
        "like a jointed artist's mannequin from separate rigid armoured shells: a pelvis block, a torso shell, "
        "upper-arm shells, forearm shells, hands, thigh shells, shin shells and feet, linked by compact visible "
        "mechanical joints at the neck, shoulders, elbows, wrists, hips, knees and ankles. Nothing soft, no cloth. "
        "A flat mounting plate with short rails sits on its upper back for a compact jetpack, and each hip plate "
        "carries a short mounting rail for a holster or pouch. Nothing rises above the top of the head: no "
        "antennas, no crest, only empty space above it.")

# Hover frame: the same family from the waist up, a pod instead of legs.
BODY_HOVER = ("An original robot with no legs. From the waist up it is a humanoid with normal adult human "
              "proportions, built like a jointed artist's mannequin from separate rigid armoured shells: a torso "
              "shell, upper-arm shells, forearm shells and hands, linked by compact visible mechanical joints at the "
              "neck, shoulders, elbows and wrists. A flat mounting plate with short rails sits on its upper back. "
              "Below the waist, instead of legs, it has one compact rounded lower-body pod, only as tall as from a "
              "person's knees to their hips, ending underneath in a downward-facing thruster ring with a soft glow, "
              "floating a little above the floor with a soft round shadow on the floor below it. The top of its "
              "head is at the height of a normal adult's head. Nothing rises above the top of the head: no "
              "antennas, no crest, only empty space above it.")

# Hover frames, round 3 (user: H "looks like a normal one with its legs chopped off"): built to hover from the ground
# up. A core body with the arms on it, a lower body that tapers into a thruster, no hips, no leg stumps. The user
# then freed its size: it may be smaller than the others and balances with less HP, not a matching hitbox.
BODY_HOVER2 = ("An original robot built to hover, with no legs, no hips and no pelvis. Its body plan: one compact "
               "rounded core body at chest height, the head on a short neck above it, and two humanoid arms mounted "
               "on the sides of the core, made of rigid upper-arm shells, forearm shells and hands linked by compact "
               "mechanical joints. Below the core the body tapers smoothly, clearly thinner than the core, down to "
               "about knee height, where it ends in a downward thruster nozzle with a visible glowing exhaust plume "
               "and a faint ring of distorted air beneath it, and a soft round shadow on the floor well below. Small "
               "vectoring thruster nozzles sit on its back and shoulders. It leans slightly forward as it flies. "
               "It is compact, clearly smaller than a person: the top of its head is at about an adult's chest "
               "height. Nothing rises above the top of the head: no "
               "antennas, no crest, only empty space above it.")
# Fallback: a ball-roller (a torso balanced on one ball), in case a hover body does not read as a peer.
BODY_ROLLER = ("An original robot that rolls on a single ball instead of legs, with no hips and no leg stumps. Its "
               "body plan: a compact rounded torso core at chest height, the head on a short neck above it, and two "
               "humanoid arms mounted on the sides of the core, made of rigid upper-arm shells, forearm shells and "
               "hands linked by compact mechanical joints. Below the core a tapered fairing narrows down to a cup "
               "that holds one big ball, as wide as a person's two knees, which rolls on the floor. It leans slightly "
               "forward. The top of its head is at a normal adult's head height. Nothing rises above the top of the "
               "head: no antennas, no crest, only empty space above it.")

DIR = {
    # ---- round 1 (BODY_V1) ----
    "A": ("Design 'android': a slim, athletic, fully mechanical chassis. Smooth sculpted ivory-white polymer "
          "shell plates with clean panel seams over dark graphite joints, and a dark graphite inner frame visible "
          "at the waist, neck and inner elbows. Segmented fingers. The head is a smooth rounded ivory shell with no "
          "human face and no screen: the face is a dark graphite faceplate split by a single narrow vertical teal "
          "sensor slit that runs from the brow to the chin. Thin teal accent lines at the joints and one teal "
          "stripe on the chest. One accent colour only: teal."),
    "C": ("Design 'work-frame': a sturdy utilitarian labour robot from an abandoned world, still human height and "
          "human proportions but with chunkier blocky limbs, thick squared shoulder shells, a barrel-shaped chest "
          "housing with a tubular roll bar over the shoulders, thick shin guards and big flat-soled feet. The "
          "plates are painted olive green and sand with chipped paint edges, scuffs and a few mismatched "
          "replacement panels, bolted seams over a dark graphite frame. The head is a compact squared housing "
          "shaped like a hinged welder's face shield, with one wide narrow amber lens window and a small lamp on "
          "one side. A worn safety-orange paint stripe on the shoulders and shins is the only accent colour."),
    # ---- round 2 (BODY) ----
    # A2 = a second android take (angular plates, tri-sensor face).
    "A2": ("Design 'android', angular variant: a lean, athletic, fully mechanical chassis with crisp faceted "
           "ivory-white polymer plates, sharp chamfers and clean panel seams over dark graphite joints, and a dark "
           "graphite inner frame visible at the waist, neck and inner elbows. Segmented fingers. The head is a "
           "compact faceted ivory shell with no face and no screen: a dark recessed faceplate holds three small "
           "round teal sensor lenses arranged in a small triangle. A slim ivory collar guards the neck joint. Thin "
           "teal accent lines at the joints. One accent colour only: teal."),
    # C2 = a second work-frame take (exposed tube-frame chest around a power cell, miner's-helmet head).
    "C2": ("Design 'work-frame', salvage variant: a rugged, repaired cargo-loader robot, human height and human "
           "proportions, with blocky limbs, big rounded shoulder shells and heavy boots. The chest is an open "
           "tubular cage around a cylindrical power cell, with a solid back plate behind it. Mismatched salvaged "
           "plates: one arm sand-coloured, the other olive green, chipped paint, scuffs and patched panels held "
           "with bolts, over a dark graphite frame. The head is a rounded dome like a miner's helmet, with a "
           "hooded work lamp on the brow and a dark horizontal lens slot below it glowing faint amber. A worn "
           "safety-orange paint band on the forearms and the helmet rim is the only accent colour."),
    # F1 = friendly screen face, pebble head.
    "F1": ("Design 'friendly screen-face': an approachable, cheerful, fully mechanical robot with rounder "
           "proportions: a slightly large rounded head, soft rounded shell plates with big smooth bevels, a "
           "compact rounded chest and slightly oversized rounded hands and feet. Warm bone-white and sand two-tone "
           "polymer shells over dark graphite joints. The head is a wide, rounded pebble shape lying on its side; "
           "its whole front is a gently curved black display screen set in a thick bone-white bezel, and the "
           "screen shows only two simple glowing coral glyph eyes shaped like happy upturned arcs. A small rounded "
           "speaker pod on each side of the head, below the top of the head. The chest is a plain smooth plate "
           "with no glowing core. Coral is the only accent colour."),
    # F2 = friendly screen face, tall lantern head with ear fins.
    "F2": ("Design 'friendly screen-face', fin-eared variant: a friendly, expressive, fully mechanical robot with "
           "soft rounded proportions, sand-coloured and charcoal two-tone rounded shell plates over dark graphite "
           "joints. The head is an upright rounded lantern shape, taller than wide, and its front is a tall "
           "rounded-rectangle display screen in portrait orientation, framed by a sand-coloured bezel; the screen "
           "shows only two simple glowing teal glyph eyes, tall rounded ovals, looking curious. Two short, broad, "
           "flat fins sweep backwards from the sides of the head like expressive ears, staying below the top of "
           "the head. The chest is a plain smooth plate with no glowing core. Teal is the only accent colour."),
    # R = rear-camera frame: the gimmick is a backwards-looking camera (a rear-view mirror view for the player).
    "R": ("Design 'rear-view frame': a lean, alert, fully mechanical scout robot with smooth ivory-white shell "
          "plates over dark graphite joints. Its head is a compact rounded ivory shell with a dark faceplate holding "
          "two small teal sensor lenses side by side. Its gimmick is a second camera that looks backwards: a "
          "rounded camera pod with one big glossy teal lens is mounted on the back of the head, on a short neck "
          "stalk at the back of the skull, its lens clearly facing straight backwards, the opposite way to the "
          "face. A thin teal ring circles that rear lens. Teal is the only accent colour."),
    # R2 = R with the rear camera made bigger: in R's turnarounds the rear lens did not show from behind.
    "R2": ("Design 'rear-view frame': a lean, alert, fully mechanical scout robot with smooth ivory-white shell "
           "plates over dark graphite joints. Its head is a compact rounded ivory shell with a dark faceplate "
           "holding two small teal sensor lenses side by side. Its gimmick is a second camera that looks "
           "backwards: the back of its head carries a big rounded camera housing that bulges out behind the skull, "
           "with one big glossy teal lens facing straight backwards, the opposite way to its face. Seen from "
           "behind, this rear lens looks straight at the viewer like an eye in the back of its head. Teal is the "
           "only accent colour."),
    # F1b = F1 in warmer colour blocking with a hooded screen, to move it away from 'white body, dark face'.
    "F1b": ("Design 'friendly screen-face', hooded variant: an approachable, cheerful, fully mechanical robot with "
            "rounder proportions, soft rounded shell plates with big smooth bevels, slightly oversized rounded hands "
            "and feet. Warm sand-coloured shell plates over charcoal joints, with coral-painted forearm and shin "
            "plates. The head is a rounded, slightly wide shell with a deep hood-like brim over the face; inside the "
            "hood the face is a flat black display screen showing only two simple glowing coral-red glyph eyes "
            "shaped like happy upturned arcs. Small round speaker discs on the sides of the head. The chest is a "
            "plain smooth plate with no glowing core. Coral is the only accent colour."),
    # R3 = the rear camera as a second face: R and R2 never drew a rear lens in the back view of a turnaround.
    "R3": ("Design 'rear-view frame': a lean, alert, fully mechanical scout robot with smooth ivory-white shell "
           "plates over dark graphite joints. Its head has two faces. The front face is a dark faceplate with two "
           "small teal sensor lenses. The back of the head is a second face: a black display screen showing one big "
           "glowing teal camera-iris glyph, with a protruding round lens pod ringed in bright teal sticking out "
           "from its centre, looking straight backwards. In the view from behind, this back face with its teal "
           "lens pod is the most visible detail of the whole robot. Teal is the only accent colour."),
    # C3 / C4 replace C (round-1 C read too close to a known hero-shooter robot: chunky olive and sand with orange,
    # a box head, thick squared shoulder shells). New palettes, new heads, new shoulder masses; still salvaged.
    "C3": ("Design 'work-frame', slate variant: a lean but sturdy salvaged dock-worker robot, human height and "
           "human proportions, built on an exposed dark graphite tube frame with bolted slate blue-grey painted "
           "plates, chipped edges, scuffs and a few patched panels. Asymmetric shoulders: the right shoulder "
           "carries a compact boxy hydraulic lifting housing with a short piston, the left shoulder is only a bare "
           "round joint with a small cap plate. A flat chest plate with a rectangular cut-out showing the frame "
           "behind it, a narrow waist, sturdy shins with toe caps. The head is a short, wide work-lamp housing, a "
           "trapezoid with a protective wire cage over two round lamps that act as its eyes. Safety-yellow paint "
           "on the lifting housing and the forearms is the only accent colour. No olive green, no orange."),
    "C4": ("Design 'work-frame', clay variant: a stocky salvaged utility robot, human height and human "
           "proportions, with clay-red terracotta painted plates over a dark graphite frame, faded and chipped "
           "paint, scuffs and a few bare-metal patch plates. No separate shoulder pads: low sloped yoke plates "
           "run from a high collar out over the shoulders, the collar guarding the neck. A tall rectangular chest "
           "with a ribbed radiator panel, slim upper arms and heavier tool-like forearms, segmented shins. The head "
           "is a small rounded bucket shape set low in the collar, with a vertical row of three small round sensor "
           "lights down its face glowing warm white. Clay and graphite only, with warm white lights. No olive "
           "green, no orange."),
    # Round-3 hover frames (BODY_HOVER2) and the roller fallback (BODY_ROLLER).
    "H2": ("Design 'hover frame', spinning-top variant: the core is a smooth egg-shaped orb of ivory-white shell "
           "plates over dark graphite joints; below it the body narrows like a spinning top into a short cone and a "
           "thruster ring glowing soft teal. A thin gyro stabiliser ring orbits around its waist where the orb meets "
           "the cone. The head is rounded and friendly, its face a curved black screen showing two simple glowing "
           "teal glyph eyes. Teal is the only accent colour."),
    "H3": ("Design 'hover frame', teardrop variant: the whole body is a teardrop of bone-white and sand rounded "
           "shell plates, broad and round at the shoulders and tapering to a long point that ends in a slim "
           "thruster cone glowing coral, with three short swept stabiliser fins around the lower taper. The head is "
           "a small rounded hood with one small oval coral optic lens behind a sliding shutter lid, curious and "
           "friendly. Coral is the only accent colour."),
    "H4": ("Design 'roller frame': warm sand and charcoal rounded shell plates over dark graphite joints; the ball "
           "is dark graphite with a teal glowing seam, the fairing above it is sand-coloured. The head is rounded "
           "and friendly, its face a curved black screen showing two simple glowing teal glyph eyes. Teal is the "
           "only accent colour."),
    # H = hover frame (BODY_HOVER instead of BODY).
    "H": ("Design 'hover frame': ivory-white and sand rounded shell plates over dark graphite joints. The head is a "
          "smooth rounded shell whose face is a curved black display screen showing two simple glowing teal glyph "
          "eyes, short rounded dashes. The lower-body pod is a smooth rounded ivory capsule with a dark graphite "
          "band, and its thruster ring below glows soft teal. Teal is the only accent colour."),
}

VIEW_V1 = {
    "front34": ("Full-body front three-quarter view: the robot faces the viewer, turned about 30 degrees to its "
                "right, standing in a relaxed A-pose with its arms angled about 45 degrees down and away from the "
                "body, feet shoulder-width apart, the whole figure in frame from the halo to the feet."),
    "side": ("Full-body exact side profile view of the robot facing left, standing straight in a relaxed A-pose, "
             "the whole figure in frame from the halo to the feet, flat orthographic look like a model sheet."),
    "back": ("Full-body view from directly behind the robot, showing its back: the jetpack mounting plate on the "
             "upper back and the hip rails are clearly visible. It stands in a relaxed A-pose with its arms angled "
             "down and away from the body, the whole figure in frame from the halo to the feet."),
}
TURN_V1 = ("Character model turnaround sheet of one single robot design shown three times side by side, evenly "
           "spaced and the same size: on the left a front three-quarter view, in the middle an exact side profile "
           "facing left, on the right a view from directly behind. Each figure is full body in a relaxed A-pose with "
           "arms angled down and away from the body, the whole figure in frame from the halo to the feet. The design "
           "is identical in all three views.")

FRAME = "the whole figure in frame with clear empty space above the head"
VIEW = {
    "front34": ("Full-body front three-quarter view: the robot faces the viewer, turned about 30 degrees to its "
                "right, standing in a relaxed A-pose with its arms angled about 45 degrees down and away from the "
                f"body, feet shoulder-width apart, {FRAME}."),
    "back": ("Full-body view from directly behind the robot, showing its back and the back of its head. It stands in "
             f"a relaxed A-pose with its arms angled down and away from the body, {FRAME}."),
    # Hero shot for the friendly designs: expressive head tilt.
    "hero": ("Full-body front three-quarter view: the robot faces the viewer, standing relaxed with its head tilted "
             f"curiously to one side and one hand raised in a small friendly wave, {FRAME}."),
    # Hero shot for the rear-camera frame: from behind, so the rear lens faces the viewer.
    "rear34": ("Full-body back three-quarter view from behind and to one side of the robot, so the camera pod on the "
               "back of its head looks straight at the viewer while its face looks away, standing in a relaxed "
               f"A-pose, {FRAME}."),
}
TURN = ("Character model turnaround sheet of one single robot design shown three times side by side, evenly spaced "
        "and the same size: on the left a front three-quarter view, in the middle an exact side profile facing "
        "left, on the right a view from directly behind. Each figure is full body in a relaxed A-pose with arms "
        f"angled down and away from the body, {FRAME}. The design is identical in all three views.")
TURN_HOVER = TURN.replace("full body in a relaxed A-pose", "full body, floating, in a relaxed A-pose").replace(
    "arms angled down and away from the body", "arms angled down and away from the body, the pod and thruster ring "
    "below it")

TURN_FLY = ("Character model turnaround sheet of one single robot design shown three times side by side, evenly "
            "spaced and the same size: on the left a front three-quarter view, in the middle an exact side profile "
            "facing left, on the right a view from directly behind. Each figure is full body with its arms relaxed, "
            "angled down and away from the core, the whole figure in frame from just above the head down to its "
            "shadow on the floor, with clear empty space above the head. The design is identical in all three "
            "views.")

SHEET = ("Stylized 3D character design sheet for a modern hero shooter game: clean planar hard-surface shapes, "
         "generous chamfered bevels, painted slightly flat materials with soft colour gradients, grounded near-future "
         "design, not cyberpunk, original design. Plain light grey studio background, soft even lighting. No text, "
         "no letters, no numbers, no logos, no weapons, no human faces.")

FAMILY = ("All four share one family look: rigid rounded ivory-white and sand shell plates over dark graphite joints, "
          "built like jointed artist's mannequins from separate rigid parts, the same overall height and similar "
          "size, nothing rising above any head, clear empty space above every head.")
LINEUP = ("(1) a lean scout robot with a compact rounded head with two small teal lenses, and a big rounded camera "
          "housing bulging out from the back of its head with one big glossy teal lens facing straight backwards; "
          "(2) a hover robot with no legs: its humanoid upper body floats on a compact rounded lower-body pod at "
          "knee-to-hip height with a softly glowing teal thruster ring underneath, and its face is a curved black "
          "screen with two teal glyph eyes; "
          "(3) a cheerful rounder robot with a wide pebble-shaped head whose face is a curved black screen showing "
          "two coral glyph eyes shaped like happy arcs, its head tilted to one side; "
          "(4) a friendly robot with a tall upright lantern-shaped head whose face is a tall rounded screen showing "
          "two teal oval glyph eyes, with two short broad fins swept back from the sides of its head like ears.")

MOD = {
    "L_front": ("Lineup of four different robot frames from the same family, shown side by side in front "
                "three-quarter view, each full body in a relaxed standing pose: " + LINEUP + " " + FAMILY),
    "L_back": ("Lineup of four different robot frames from the same family, shown side by side from behind in back "
               "three-quarter view, each full body in a relaxed standing pose, showing their backs and their back "
               "mounting plates: " + LINEUP + " " + FAMILY),
    "F_faces": ("Design sheet of the same friendly robot head shown six times in two rows of three, all in front "
                "view and identical: a wide rounded pebble-shaped bone-white head whose face is a gently curved "
                "black display screen in a thick bezel. Each screen shows a different expression drawn only with "
                "two simple glowing coral glyph eyes: happy upturned arcs; calm round dots; surprised big rings; "
                "determined slanted bars; sleepy flat lines; dizzy little spirals. Robot heads only, no mouths, "
                "nothing above the heads."),
    "M_heads": ("Design sheet of four interchangeable heads for the same android robot, shown side by side at the "
                "same size in front three-quarter view, each on an identical short dark graphite neck joint stub. "
                "All four share one design language: smooth ivory-white polymer shells, dark graphite parts and "
                "teal accents. First: a smooth rounded ivory head with a blank sculpted faceplate and a round teal "
                "sensor ring on the side of the head. Second: a compact faceted ivory head with a dark recessed "
                "faceplate holding three small round teal lenses in a triangle. Third: a wide rounded pebble head "
                "whose face is a curved black display screen showing two simple teal glyph eyes. Fourth: a compact "
                "rounded head with two small teal lenses in a dark faceplate and a big rounded camera housing "
                "bulging out from the back of the skull, its big teal lens facing backwards. Robot heads only: no "
                "human features, no mouths, nothing rising above the heads."),
    "M_colours": ("Lineup of the same slim android robot design shown four times side by side, identical shapes, "
                  "identical size and the same relaxed A-pose, full body in front view, empty space above each "
                  "head. Its body is built like a jointed artist's mannequin from separate rigid shells with compact "
                  "mechanical joints, and its head is a smooth rounded shell with a blank faceplate and a round "
                  "sensor ring on the side. Four paint schemes from left to right: ivory-white plates over dark "
                  "graphite joints with teal accents; dark graphite plates over gunmetal joints with coral accents; "
                  "sand-coloured plates over olive-green joints with teal accents; bone-white and gunmetal-grey "
                  "two-tone plates with coral accents."),
    "M_upgrade": ("Progression sheet: the same slim android robot shown three times side by side at exactly the "
                  "same height, build and silhouette size, full body in front view in a relaxed A-pose, empty "
                  "space above each head. Its body is built like a jointed artist's mannequin from separate rigid "
                  "parts with compact mechanical joints, and its head is a smooth rounded shell with a blank "
                  "faceplate and a round sensor ring on the side. Left, level one, the plain frame: a bare dark "
                  "graphite skeletal chassis with exposed joints and frame struts, only a few flat matte grey "
                  "primer plates on the chest, forearms and shins, no accent lights. Middle, level two: a full set "
                  "of smooth ivory-white shell plates over the same frame, clean panel seams, a few thin teal lines "
                  "at the joints. Right, level three, the upgraded frame: the same plates refined with crisp "
                  "layered trim edges, inset dark graphite panels, glowing teal accent lines along the limbs and "
                  "the chest, small teal-lit joint rings and a sleek collar guard, still exactly the same size and "
                  "silhouette."),
}

# ---------------------------------------------------------------- round 4: the game's painted style, colourways, skins
# User: "a great base but too basic". Every frame gets the painted hero-shooter finish of the guns and props (painted
# panels, a darker trim colour, worn metal edges, readable decals, one strong accent), a signature colourway, three
# alternates, and the screen-face frame a skin sheet of socketed props plus texture swaps.
# STYLE2 v2 (from b9 on): v1 asked for 'blank number plates' and PA drew letters and digits; v2 bans them.
STYLE2 = ("Stylized 3D character art in a painted hero-shooter game style: clean hard-surface shapes with generous "
          "chamfered bevels and crisp edge highlights, hand-painted materials with rich material breakup: painted "
          "armour panels in the main colour, a darker trim colour on panel borders and frames, bare gunmetal on "
          "joints and plate edges with light stylized wear and small paint chips. Readable decals: panel stripes, "
          "plain rectangular decal plates with nothing written on them, small hazard chevrons and simple dot and "
          "line maintenance marks. One strong accent colour. Soft colour gradients, grounded near-future design, "
          "not cyberpunk, no neon, original design. Plain light grey studio background, soft even lighting. "
          "Absolutely no text, no letters and no numbers anywhere, no logos, no weapons.")

# Frame -> (body text, shape text, signature colourway, three alternates). Shapes come from the picked round 1-3
# designs; the hover frame uses round 3's own body plan; C uses the C3 redesign (slate + safety yellow).
FRAMES = {
    "A": (BODY,
          "Frame 'android': a slim, athletic, fully mechanical chassis with sculpted shell plates over gunmetal "
          "joints and a graphite inner frame at the waist, neck and inner elbows, segmented fingers. The head is a "
          "smooth rounded shell with a sculpted faceplate crossed by one thin horizontal visor slit, a single glowing "
          "light strip, and a round sensor ring on the side of the head.",
          "bone-white painted panels with graphite trim bands, a teal stripe down the chest, a teal visor strip, "
          "teal dot-and-line service marks on one shoulder and small hazard chevrons on the forearms",
          ["graphite panels with gunmetal trim and coral stripes and lights",
           "sand panels with olive trim and teal stripes and lights",
           "charcoal panels with bone-white trim and ice-blue stripes and lights"]),
    "F1": (BODY,
           "Frame 'friendly screen-face': an approachable, cheerful robot with rounder proportions, soft rounded "
           "shell plates with big bevels, slightly oversized rounded hands and feet. The head is a wide rounded "
           "pebble shape with a short hood-like brim; its face is a black display screen showing two simple glowing "
           "glyph eyes shaped like happy arcs; small round speaker discs on the sides of the head.",
           "warm sand painted panels with charcoal trim, coral forearm and shin plates, coral glyph eyes and a coral "
           "racing stripe over the top of the head",
           ["bone-white panels with graphite trim and teal plates and teal eyes",
            "olive panels with sand trim and coral plates and coral eyes",
            "charcoal panels with coral trim and ice-blue eyes"]),
    "F2": (BODY,
           "Frame 'friendly lantern': a friendly, expressive robot with soft rounded proportions. The head is an "
           "upright rounded lantern shape. Its face is not one big screen: it is a flat dark faceplate with just two "
           "thin separate glowing bars on it, one wide horizontal bar across the eyes and one short narrow bar "
           "lower down where a mouth would be, like a simple line face. Two short broad fins sweep backwards from "
           "the sides of the head and stay below its top.",
           "charcoal and ivory two-tone painted panels with ice-blue bar screens, ice-blue trim lines and hazard chevrons "
           "on the shins",
           ["bone-white panels with graphite trim and teal bar screens",
            "coral panels with charcoal trim and bone-white bar screens",
            "sand panels with graphite trim and teal bar screens"]),
    "R": (BODY,
          "Frame 'rear-view': a lean, alert scout robot. The head is a compact rounded shell whose face is a friendly "
          "cluster of three small round optics of different sizes, like an insect's sensor array. Its gimmick is a bold rear camera on its upper back between the shoulder "
          "blades: a protruding round lens pod in a raised housing, ringed in a bright glowing ring, looking "
          "straight backwards, clearly visible from behind and from the side.",
          "gunmetal-grey painted panels with bone-white trim, a bright teal ring around the rear lens, teal sensor "
          "lights and teal stripes on the shoulders",
          ["charcoal panels with sand trim and a coral lens ring",
           "bone-white panels with graphite trim and a teal lens ring",
           "sand panels with charcoal trim and a coral lens ring"]),
    "H": (BODY_HOVER2,
          "Frame 'hover': its core is a smooth egg-shaped body; below it the body narrows like a spinning top into "
          "a short cone that ends in the thruster nozzle, and a thin gyro stabiliser ring orbits its waist. The "
          "head is a rounded hood around one big round camera lens with a visible iris aperture ring, curious and "
          "friendly, no screen.",
          "ivory painted panels with sand trim and graphite bands, a coral-lit lens ring, a coral exhaust glow and coral "
          "stripes on the gyro ring",
          ["graphite panels with gunmetal trim and a teal exhaust glow",
           "sand panels with charcoal trim and a coral exhaust glow",
           "charcoal panels with bone-white trim and an ice-blue exhaust glow"]),
    "Hs": (BODY_HOVER2,
           "Frame 'hover', with the picked H2 screen face: its core is a smooth egg-shaped body; below it the "
           "body narrows like a spinning top into a short cone that ends in the thruster nozzle, and a thin gyro "
           "stabiliser ring orbits its waist. The head is rounded and friendly, its face a curved black screen "
           "showing two simple glowing glyph eyes shaped like happy arcs.",
           "ivory painted panels with sand trim and graphite bands, coral glyph eyes, a coral exhaust glow and "
           "coral stripes on the gyro ring",
           ["graphite panels with gunmetal trim and teal eyes and exhaust",
            "sand panels with charcoal trim and coral eyes and exhaust",
            "charcoal panels with bone-white trim and ice-blue eyes and exhaust"]),
    "C": (BODY,
          "Frame 'work-frame': a lean but sturdy salvaged dock-worker robot built on an exposed graphite tube frame "
          "with bolted plates, chipped paint, scuffs and a few patched panels. Asymmetric shoulders: the right "
          "shoulder carries a compact boxy hydraulic lifting housing with a short piston, the left is a bare round "
          "joint with a small cap plate. A flat chest plate with a rectangular cut-out, a narrow waist, sturdy "
          "shins with toe caps. The head is a short wide work-lamp housing with a wire cage over two round lamp "
          "eyes, and nothing on top of it.",
          "slate blue-grey painted panels with graphite trim, safety-yellow lifting housing and forearms with "
          "black hazard chevrons, warm white lamp eyes",
          ["clay-red panels with graphite trim and bone-white lamp eyes",
           "bone-white panels with graphite trim and coral hazard chevrons",
           "charcoal panels with gunmetal trim and teal hazard chevrons"]),
}

COLOURS = ("Colourway sheet: the same robot design shown four times side by side in front three-quarter view, "
           "identical shapes, identical size and the same relaxed A-pose, with empty space above each head, each "
           "in a different paint scheme. From left to right: (1) {0}; (2) {1}; (3) {2}; (4) {3}.")

# Skins on F1: socketed props (head top, face, neck, back, shoulders) plus texture swaps.
SKIN_BASE = ("Skin sheet: the same friendly robot shown four times side by side in front three-quarter view, "
             "identical body shapes, identical size and the same relaxed standing pose, each wearing a different "
             "cosmetic skin. The robot has rounder proportions, soft rounded shell plates, slightly oversized rounded "
             "hands and feet, and a wide rounded pebble-shaped head whose face is a black display screen showing two "
             "glowing glyph eyes shaped like happy arcs.")
SKINS = {
    "SK1": ("From left to right: (1) outlaw: a sand-coloured felt cowboy hat with a curled brim sits on its head, "
            "and a coral bandana is tied over the lower edge of its screen, dusty sand paint; (2) punk: a mohawk "
            "crest of bristling coral cable fins runs front to back along the top of its head, and its graphite "
            "plates are tagged with abstract spray-paint swooshes, drips and stars, no letters; (3) hot rod: a "
            "glossy charcoal paint job with a bold orange-to-coral flame print licking back from the chest and "
            "the forearms; (4) roadworks: a small orange traffic-cone hat on its head and yellow-and-black hazard "
            "tape wrapped around its forearms and shins over bone-white paint."),
    "SK2": ("From left to right: (1) woodland: a camouflage paint job of olive, sand and charcoal blotches, and a "
            "chunky knitted scarf around its neck; (2) racer: a bone-white racing livery with two bold teal racing "
            "stripes running over the head and down the chest, and a blank round number disc on the chest; (3) "
            "sticker bomb: graphite plating covered in many small colourful stickers shaped like stars, hearts, "
            "arrows and smiley faces, no text, and two short springy antenna bobbles on the sides of its head; "
            "(4) trinkets: a teal paint job and a small backpack hung with dangling trinkets, a little plush toy, "
            "charms and a keychain."),
}

M2 = {
    "M2_upgrade": ("Progression sheet: the same slim android robot shown three times side by side at exactly the "
                   "same height, build and silhouette size, full body in front three-quarter view in a relaxed "
                   "A-pose, empty space above each head. Its body is built like a jointed artist's mannequin from "
                   "separate rigid parts with compact mechanical joints, and its head is a smooth rounded shell "
                   "with a blank faceplate and a round sensor ring on the side. Left, level one, the plain frame: a "
                   "bare graphite skeletal chassis with exposed gunmetal joints and frame struts and only a few flat "
                   "matte grey primer plates on the chest, forearms and shins, no decals, no accent lights. Middle, "
                   "level two: a full set of bone-white painted shell plates with graphite trim and a few teal "
                   "stripes. Right, level three, the upgraded frame: the same plates with crisp layered trim edges, "
                   "polished gunmetal edges, teal accent stripes and glowing teal joint rings, blank number plates, "
                   "hazard chevrons and service marks, still exactly the same size and silhouette."),
    # The six face types, one per frame (user: not every robot gets a full screen face).
    "M2_heads": ("Design sheet of six interchangeable robot heads that fit the same neck joint, in two rows of three, "
                 "all the same size in front three-quarter view, each on an identical short gunmetal neck stub, all "
                 "with bone-white painted shells, graphite trim, worn metal edges and teal accent light. Top row: "
                 "a smooth rounded head with a sculpted faceplate crossed by one thin horizontal glowing visor slit; "
                 "a wide pebble head with a short brim whose whole face is a black display screen with two glyph "
                 "eyes shaped like happy arcs; an upright lantern head with a dark faceplate holding a wide glowing "
                 "eye bar and a separate small mouth bar below it, with two short swept-back fins. Bottom row: a "
                 "compact rounded head whose face is a friendly cluster of three small round optics of different "
                 "sizes; a rounded hood around one big round camera lens with a visible iris aperture ring; a short "
                 "wide work-lamp head with a wire cage over two round lamp eyes. Robot heads only, no human features, "
                 "nothing rising above the heads."),
}

# ---------------------------------------------------------------- round 5: F2 and R get their own body plans
# User: keep A, F1, H2, C3; F2 and R "look too similar to the others; body style and shape can change". Each gets
# three silhouette options on the same skeleton (rigid shells, ~1.70 m, five-finger hands), with one colourway per
# frame across its options so only the shape changes: R olive drab (the only green frame), F2 charcoal (the only dark
# one). BODY_RIG drops BODY's "normal adult human proportions", which pulled every frame toward the same build.
BODY_RIG = ("An original robot about 1.70 metres tall to the top of its head, built from separate rigid armoured "
            "shells on a mechanical skeleton: a pelvis block, a torso shell, upper-arm shells, forearm shells, "
            "five-fingered hands, thigh shells, shin shells and feet, linked by compact visible mechanical joints. "
            "Nothing soft, no cloth. Nothing rises above the top of its head: no antennas, no crest, only empty "
            "space above it.")
FACE_BARS = ("Its face has no round eyes: a flat dark faceplate with just two thin glowing horizontal lines on it, "
             "one long line straight across where the eyes would be and one short line centred below it where a "
             "mouth would be, a simple friendly line face.")
REAR_CAM = ("Its gimmick is a big rear camera on its upper back between the shoulder blades: a bold protruding round "
            "lens pod in a raised housing, ringed in glowing teal, looking straight backwards, clearly visible from "
            "behind and from the side.")
SIG_R = ("olive-drab painted panels with sand trim and gunmetal joints, teal optics, a teal ring around the rear lens "
         "and thin teal stripes on the forearms")
SIG_F2 = ("charcoal painted panels with gunmetal trim and graphite joints, ice-blue glowing face lines, thin ice-blue "
          "stripes and small bone-white hazard chevrons on the forearms")
R5 = {
    # (shape text, hero view key)
    "R5": ("Frame 'rear-view', periscope scout build: lean and long-limbed, with thin limbs, long forearms and long "
           "shins, a narrow chest, and a hunched, forward-leaning posture with its shoulders rolled forward. Its "
           "head is tall and narrow like a periscope: an upright rectangular sensor column on a long thin neck, with "
           "a slanted hood on top and a cluster of three small round optics of different sizes on its front. Its "
           "gimmick is a big rear camera on the back face of that tall head: a bold round lens ringed in glowing "
           "teal, looking straight backwards, clearly visible from behind and from the side."),
    "R6": ("Frame 'rear-view', wide-shouldered build: very broad angular shoulder armour and a deep chest that "
           "tapers to a very narrow wasp waist and slim hips, with long slim legs, a strong V-shaped silhouette. Its "
           "head is a low, wide hammerhead sensor bar, a flat horizontal head much wider than it is tall, with a "
           "small round optic at each end and a third in the middle. A short folding sensor mast stands on its left "
           "shoulder and ends below the top of the head. " + REAR_CAM),
    "R7": ("Frame 'rear-view', sprinter build with digitigrade legs: light and agile, with reverse-knee legs like a "
           "running bird's, long thighs angled forward, a joint halfway down the leg that bends backwards, and long "
           "slim feet it stands on the balls of. A slim forward-leaning torso and slim arms. Its head is a compact "
           "forward-pointing wedge, like a bird's head without a beak, with a cluster of three small round optics "
           "at the front. " + REAR_CAM),
}
F2N = {
    "F2a": ("Frame 'lantern', stocky bruiser build: short thick legs with big flat feet, a huge rounded barrel chest, "
            "and very long heavy arms whose big hands hang down to its knees. Its small boxy head sits low between "
            "its shoulders on a very short neck. " + FACE_BARS),
    "F2b": ("Frame 'lantern', tall slender build: very slim and elegant, a slender narrow torso and narrow waist, "
            "long thin arms and long thin legs with delicate joints and slim tapered shells, and a small rounded head "
            "on a long slender neck, with two short swept-back fins on the sides of the head that stay below its "
            "top. " + FACE_BARS),
    "F2c": ("Frame 'lantern', dome build with no neck: its head and chest are one big rounded dome-shaped upper body "
            "like an upturned bowl, with the face set into the upper front of the dome; heavy rounded shoulders sit "
            "low on the sides of the dome, with sturdy arms, a compact pelvis and sturdy legs of normal length. "
            + FACE_BARS),
}
# Round 5 v2, after reviewing v1: the lens on the back of R5's head never showed (back on the upper back, as decided);
# R6's mast rose above its head; R7's legs came out as a plain crouch, not digitigrade; no F2 got the bar face (two
# eye lights every time), F2c grew a head on a neck, and all-charcoal F2 read as a black blob. v2 pushes each shape
# harder, uses the head sheet's wording for the bar face, and makes F2 two-tone charcoal and pale ice blue.
FACE_BARS2 = ("Its face is a big dark faceplate holding a wide glowing eye bar, one single horizontal light bar right "
              "across the face instead of two eyes, and below it a separate small glowing mouth bar.")
SIG_F2b = ("two-tone paint: charcoal torso and pelvis, pale ice-blue painted shoulder, forearm and shin plates, "
           "bone-white trim lines, graphite joints and ice-blue glowing face bars")
R5V2 = {
    "R5v2": ("Frame 'rear-view', periscope scout build: lean and long-limbed, with thin limbs, long forearms and long "
             "shins, a narrow chest, and a hunched, stooped posture: its upper back curves forward and its head "
             "juts out ahead of its chest on a long thin neck. Its head is tall and narrow like a periscope: an "
             "upright rectangular sensor column with a slanted hood on top and a cluster of three small round optics "
             "of different sizes on its front. " + REAR_CAM),
    "R6v2": ("Frame 'rear-view', V-shaped build: enormous broad angular shoulder armour, shoulders more than twice "
             "as wide as its hips, a deep chest that tapers to a very narrow wasp waist and slim hips, long slim "
             "legs. Its head is a low, wide hammerhead sensor bar, a flat horizontal head much wider than it is "
             "tall, with a small round optic at each end and a third in the middle. A short stubby sensor stalk "
             "sticks out from its left shoulder and ends well below the top of its head, at ear height. "
             + REAR_CAM),
    "R7v2": ("Frame 'rear-view', sprinter build with digitigrade legs: its legs bend the other way from a human's, "
             "like an ostrich's legs or a dog's hind legs. Each thigh angles forward and down to a forward knee, "
             "then a long shin angles backwards and down to a raised heel joint well above the ground that points "
             "backwards, and it stands on long splayed toes, so in the side view each leg is a clear zigzag. A slim "
             "forward-leaning torso and slim arms. Its head is a compact forward-pointing wedge with a cluster of "
             "three small round optics at the front. " + REAR_CAM),
}
F2V2 = {
    "F2av2": ("Frame 'lantern', stocky bruiser build: short thick legs with big flat feet, a huge rounded barrel "
              "chest, and very long heavy arms whose big hands hang down to its knees. Its boxy lantern-shaped head "
              "sits low between its shoulders on a very short neck. " + FACE_BARS2),
    "F2bv2": ("Frame 'lantern', tall slender build: very slim and elegant, a slender narrow torso and narrow waist, "
              "long thin arms and long thin legs with delicate joints and slim tapered shells, and a small upright "
              "lantern-shaped head on a long slender neck, with two short swept-back fins on the sides of the head "
              "that stay below its top. " + FACE_BARS2),
    "F2cv2": ("Frame 'lantern', dome build: it has no separate head and no neck at all. The top of its torso is a "
              "big smooth rounded dome like an upturned bowl, and its face, a big dark faceplate holding a wide "
              "glowing eye bar (one single horizontal light bar instead of two eyes) and below it a separate small "
              "glowing mouth bar, is set into the front of that dome near the top. Heavy rounded shoulders sit low "
              "on the sides of the dome, with sturdy arms, a compact pelvis and sturdy legs of normal length."),
}
# ---------------------------------------------------------------- scrap robots (free runs, DIRECTION_LOG 29)
# User: "design a few of these scrap robots, should like really rusty and maybe half broken mabye some lsot a leg or arm
# that have some gameplay gimick". Junk frames from the ship's salvage pile, run by a partly erased copy of the mind.
# Five body plans, each damaged in the way its gimmick comes from. STYLE_SCRAP keeps the painted game style but swaps
# STYLE2's "light stylized wear" for heavy stylized rust, faded paint, mismatched parts, welds and wiring.
STYLE_SCRAP = ("Stylized 3D character art in a painted hero-shooter game style: clean, readable hard-surface shapes "
               "with chamfered bevels and crisp edge highlights, hand-painted materials. This robot is old salvage: "
               "heavy stylized rust in orange-brown patches and streaks, faded and chipped old paint, mismatched "
               "salvaged panels in different colours, weld seams and bolted patch plates, dents and scrapes, exposed "
               "wiring and cable bundles at the joints. Grounded near-future design, not cyberpunk, no neon, original "
               "design. Plain light grey studio background, soft even lighting. Absolutely no text, no letters and no "
               "numbers anywhere, no logos, no weapons.")
BODY_SCRAP = ("An original salvaged scrap robot about 1.70 metres tall to the top of its head, built from separate rigid "
              "armoured shells on a mechanical skeleton, linked by visible mechanical joints; wherever it still has a "
              "hand, the hand has five fingers. Nothing soft. Nothing rises above the top of its head: no antennas, no "
              "crest, only empty space above it.")
SCRAP = {
    "SC1": ("Scrap robot 'peg-leg': a stocky, top-heavy dock-labourer robot with a broad hunched back, thick arms "
            "and a small low head. Its left leg is gone below the hip and replaced by a crude peg leg: a bent steel "
            "pipe welded to a hip bracket, wrapped with wire, ending in a worn rubber foot cap. Its right leg is a "
            "normal sturdy robot leg with a big foot, and it leans its weight onto that good leg. Its head is a small "
            "dented box with one round lamp eye and one broken, empty eye socket. Faded ochre-yellow paint on the "
            "original plates, one mismatched grey replacement shoulder plate."),
    "SC2": ("Scrap robot 'claw': a tall, lanky, asymmetric robot. Its right arm is a normal thin robot arm with a "
            "five-fingered hand. Its left arm is gone and replaced by a long salvaged crane arm ending in a big "
            "three-pronged industrial grabber claw with hydraulic hoses, heavier and longer than the right arm, "
            "hanging almost to its knee. Long thin legs with mismatched shins. Its head is an old bucket-shaped "
            "housing with two small round optics, one of them cracked. Faded teal-green paint over rust, the claw arm "
            "in chipped orange-red paint from another machine."),
    "SC3": ("Scrap robot 'sparky': a short, squat robot with a round barrel-shaped body like an old water tank, short "
            "thick legs and two short arms with five-fingered hands. A big cracked battery pack is strapped to its "
            "back with straps and twisted wire, leaking a faint glowing teal fluid, with loose cables throwing small "
            "blue-white electric sparks. Its head is a small dome set low into the top of the barrel body, with a "
            "dark visor slit. Faded coral-red paint over heavy rust, mismatched bolted patch plates."),
    "SC4": ("Scrap robot 'cyclops': a thin, gaunt, long-limbed robot with a narrow ribcage of exposed frame struts; "
            "most of its chest plates are missing, so cable bundles and wiring show through. Its head is one big round "
            "camera lens in a rusty housing, the lens glass cracked in a spider-web pattern, with a dim amber glow "
            "behind the crack. Its right arm is a mismatched replacement from a different robot, thicker and painted "
            "another colour. Faded bone-white paint flaking off rusty metal."),
    "SC5": ("Scrap robot 'shield-side': a heavy, broad-chested robot. A big slab of thick steel plate, like a cut-out "
            "car door with no window, is welded onto its left forearm like a shield, covering its left side from the "
            "shoulder down to the hip, dented and pocked with old impact dents; its left hand sticks out below the "
            "plate. Its right arm is a strong robot arm with a five-fingered hand. Sturdy legs. Its head is a squat "
            "welded box with one narrow horizontal glowing slit. Faded olive-drab paint, the plate in bare rusty "
            "steel with weld beads."),
}
# Scrap v2, after reviewing v1: SC1 got two normal legs (no peg leg), SC4's chest stayed plated, and all five read
# as worn rather than "really rusty, half broken". v2 asks for more rust than paint, missing panels and dangling
# cables, and spells out the peg leg and the open ribcage.
STYLE_SCRAP2 = STYLE_SCRAP.replace(
    "This robot is old salvage: heavy stylized rust in orange-brown patches and streaks, faded and chipped old paint,",
    "This robot is old, half-broken salvage, really rusty: more rust than paint, thick stylized orange-brown rust "
    "over most surfaces with only faded patches of the old paint left, a few panels missing so the inner frame shows, "
    "torn cables dangling from the gaps,")
assert STYLE_SCRAP2 != STYLE_SCRAP
SCRAP2 = dict(SCRAP)
SCRAP2["SC1"] = ("Scrap robot 'peg-leg': a stocky, top-heavy dock-labourer robot with a broad hunched back, thick arms "
                 "and a small low head. It has only one real leg. Its right leg is a sturdy robot leg with a big foot. "
                 "Its left leg is missing from the hip down: in its place is a crude peg leg, one plain straight steel "
                 "pipe as thin as a broom handle, welded to a bracket at the hip, wrapped in wire, ending in a worn "
                 "rubber cap on the floor, like a pirate's peg leg made of plumbing. It leans its weight onto the good "
                 "leg. Its head is a small dented box with one round lamp eye and one broken, empty eye socket. Faded "
                 "ochre-yellow paint, one mismatched grey replacement shoulder plate.")
SCRAP2["SC4"] = ("Scrap robot 'cyclops': a thin, gaunt, long-limbed robot. Its chest is open: the chest plates are "
                 "gone, leaving a ribcage of thin frame struts with cable bundles and wiring visible through it. Its "
                 "head is one big round camera lens in a rusty housing, and the lens glass is badly cracked right "
                 "across in a spider-web pattern, with a dim amber glow behind the crack. Its right arm is a "
                 "mismatched replacement from a different robot, thicker and painted olive green. Faded bone-white "
                 "paint flaking off rusty metal.")
# Scrap v3: v2 still drew SC1 with two legs in every turnaround and the rust stayed moderate. The generator weights
# the start of a prompt most, so v3 opens with the damage itself (SCRAP_LEAD) before the view text.
SCRAP_LEAD = {
    "SC1": ("A badly rusted, half-broken one-legged robot: it stands on one sturdy robot leg and one thin bare steel "
            "pipe peg leg, the two legs clearly different."),
    "SC2": "A badly rusted, half-broken robot covered in orange-brown rust, with a crane claw instead of a left arm.",
    "SC3": "A badly rusted, half-broken barrel-bodied robot covered in orange-brown rust, a leaking battery on its back.",
    "SC4": "A badly rusted, half-broken skeletal robot with an open ribcage and one big cracked camera-lens eye.",
    "SC5": "A badly rusted, half-broken robot covered in orange-brown rust, a steel slab welded to its left forearm.",
}
# SC1 v4: three tries never drew a thin pipe peg leg (the generator keeps two legs and only changes the paint), so the
# lost lower leg becomes a thing it can draw: a big coil spring, which also explains the hop.
SC1_SPRING = ("Scrap robot 'spring-leg': a stocky, top-heavy dock-labourer robot with a broad hunched back, thick arms "
              "and a small low head. Its right leg is a sturdy robot leg with a big foot. Its left leg is broken off "
              "below the knee and replaced by a big heavy steel coil spring, like a truck's suspension spring, "
              "bolted under the knee and ending in a round rubber foot pad, so its two legs are clearly different. "
              "Its head is a small dented box with one round lamp eye and one broken, empty eye socket. Faded "
              "ochre-yellow paint, one mismatched grey replacement shoulder plate.")
SC1_SPRING_LEAD = ("A badly rusted, half-broken robot whose left lower leg is a big coil spring with a rubber foot pad "
                   "instead of a shin and foot.")
VIEW_SCRAP_HERO = ("Full-body front three-quarter view: the robot stands in a characterful pose that shows off its "
                   "damage and its salvaged parts, the whole figure in frame with clear empty space above the head.")

VIEW_REAR_HERO = ("Full-body back three-quarter view: the robot stands alert, seen from behind and to one side, "
                  "glancing back over its shoulder toward the viewer, so its back and its rear camera face the "
                  "viewer; the whole figure in frame with clear empty space above the head.")

W_V, H_V = 896, 1344       # single views, portrait
W_T, H_T = 1792, 1024      # turnarounds, three figures; sheets
SEEDS = [11, 12]


def all_jobs():
    jobs = {}
    for d in ("A", "C"):
        for v, view in VIEW_V1.items():
            jobs[f"{d}_{v}"] = dict(prompt=f"{view} {BODY_V1} {DIR[d]} {STYLE}", w=W_V, h=H_V)
        jobs[f"{d}_turn"] = dict(prompt=f"{TURN_V1} {BODY_V1} {DIR[d]} {STYLE}", w=W_T, h=H_T)
    for d in ("A2", "C2", "C3", "C4", "F1", "F1b", "F2", "R", "R2", "R3"):
        jobs[f"{d}_turn"] = dict(prompt=f"{TURN} {BODY} {DIR[d]} {STYLE}", w=W_T, h=H_T)
    for d in ("A2", "C2", "C3", "C4"):
        jobs[f"{d}_front34"] = dict(prompt=f"{VIEW['front34']} {BODY} {DIR[d]} {STYLE}", w=W_V, h=H_V)
    jobs["R3_back"] = dict(prompt=f"{VIEW['back']} {BODY} {DIR['R3']} {STYLE}", w=W_V, h=H_V)
    for d in ("F1", "F1b", "F2"):
        jobs[f"{d}_hero"] = dict(prompt=f"{VIEW['hero']} {BODY} {DIR[d]} {STYLE}", w=W_V, h=H_V)
    jobs["R_rear34"] = dict(prompt=f"{VIEW['rear34']} {BODY} {DIR['R']} {STYLE}", w=W_V, h=H_V)
    jobs["H_turn"] = dict(prompt=f"{TURN_HOVER} {BODY_HOVER} {DIR['H']} {STYLE}", w=W_T, h=H_T)
    jobs["H_hero"] = dict(prompt=f"{VIEW['hero']} {BODY_HOVER} {DIR['H']} {STYLE}", w=W_V, h=H_V)
    for d, body in (("H2", BODY_HOVER2), ("H3", BODY_HOVER2), ("H4", BODY_ROLLER)):
        jobs[f"{d}_turn"] = dict(prompt=f"{TURN_FLY} {body} {DIR[d]} {STYLE}", w=W_T, h=H_T)
        jobs[f"{d}_hero"] = dict(prompt=f"{VIEW['hero']} {body} {DIR[d]} {STYLE}", w=W_V, h=H_V)
    for k, text in MOD.items():
        jobs[k] = dict(prompt=f"{text} {SHEET}", w=W_T, h=H_T)
    # round 4 (painted style)
    for f, (body, shape, sig, alts) in FRAMES.items():
        turn = TURN_FLY if body is BODY_HOVER2 else TURN
        jobs[f"P{f}_turn"] = dict(prompt=f"{turn} {body} {shape} Signature paint scheme: {sig}. {STYLE2}",
                                  w=W_T, h=H_T)
        jobs[f"P{f}_col"] = dict(prompt=f"{COLOURS.format(sig, *alts)} {body} {shape} {STYLE2}", w=W_T, h=H_T)
    for k, text in SKINS.items():
        jobs[k] = dict(prompt=f"{SKIN_BASE} {text} {STYLE2}", w=W_T, h=H_T)
    for k, text in M2.items():
        jobs[k] = dict(prompt=f"{text} {STYLE2}", w=W_T, h=H_T)
    # round 5
    for opts, sig, hero in ((R5, SIG_R, VIEW_REAR_HERO), (F2N, SIG_F2, VIEW["hero"]),
                            (R5V2, SIG_R, VIEW_REAR_HERO), (F2V2, SIG_F2b, VIEW["hero"])):
        for k, shape in opts.items():
            paint = f"Signature paint scheme: {sig}."
            jobs[f"{k}_turn"] = dict(prompt=f"{TURN} {BODY_RIG} {shape} {paint} {STYLE2}", w=W_T, h=H_T)
            jobs[f"{k}_hero"] = dict(prompt=f"{hero} {BODY_RIG} {shape} {paint} {STYLE2}", w=W_V, h=H_V)
    # scrap robots
    for k, shape in SCRAP.items():
        jobs[f"{k}_turn"] = dict(prompt=f"{TURN} {BODY_SCRAP} {shape} {STYLE_SCRAP}", w=W_T, h=H_T)
        jobs[f"{k}_hero"] = dict(prompt=f"{VIEW_SCRAP_HERO} {BODY_SCRAP} {shape} {STYLE_SCRAP}", w=W_V, h=H_V)
    for k, shape in SCRAP2.items():
        jobs[f"{k}v2_turn"] = dict(prompt=f"{TURN} {BODY_SCRAP} {shape} {STYLE_SCRAP2}", w=W_T, h=H_T)
        jobs[f"{k}v2_hero"] = dict(prompt=f"{VIEW_SCRAP_HERO} {BODY_SCRAP} {shape} {STYLE_SCRAP2}", w=W_V, h=H_V)
        lead = SCRAP_LEAD[k]
        jobs[f"{k}v3_turn"] = dict(prompt=f"{lead} {TURN} {BODY_SCRAP} {shape} {STYLE_SCRAP2}", w=W_T, h=H_T)
        jobs[f"{k}v3_hero"] = dict(prompt=f"{lead} {VIEW_SCRAP_HERO} {BODY_SCRAP} {shape} {STYLE_SCRAP2}",
                                   w=W_V, h=H_V)
    jobs["SC1v4_turn"] = dict(prompt=f"{SC1_SPRING_LEAD} {TURN} {BODY_SCRAP} {SC1_SPRING} {STYLE_SCRAP2}", w=W_T, h=H_T)
    jobs["SC1v4_hero"] = dict(prompt=f"{SC1_SPRING_LEAD} {VIEW_SCRAP_HERO} {BODY_SCRAP} {SC1_SPRING} {STYLE_SCRAP2}",
                              w=W_V, h=H_V)
    return jobs


if __name__ == "__main__":
    for k, j in all_jobs().items():
        print(k, j["w"], j["h"], len(j["prompt"]))
