"""Player-robot concept jobs (Krea2 Turbo t2i, no LoRAs). Each job = id -> prompt, w, h. Seeds 11 and 12.

Round 1 (A android, C work-frame): one-image turnarounds (front three-quarter, side and back of ONE design, so the
views agree) plus single full-body views. Those prompts still drew a halo ring; the user then asked for no halo in
concept art (the game adds it), so round 1 images are cleaned with `dehalo.py`, and every later prompt leaves the
space above the head empty instead. Direction B (cyborg, partial human face) was dropped before it ran.

Round 2 (user feedback): variants A2 / C2, friendly screen-face frames (F1, F2) with an expression sheet, a hover
frame (H), a rear-camera frame (R), lineups of gimmick frames (L), and the modularity sheets (M).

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
                "whose face is a curved black display screen showing two simple teal glyph eyes. Fourth: a squarer "
                "head with a deep overhanging brow plate shading a narrow dark sensor recess with a teal glint, and "
                "a hinged jaw guard. Robot heads only: no human features, no mouths, nothing rising above the "
                "heads."),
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

W_V, H_V = 896, 1344       # single views, portrait
W_T, H_T = 1792, 1024      # turnarounds, three figures; sheets
SEEDS = [11, 12]


def all_jobs():
    jobs = {}
    for d in ("A", "C"):
        for v, view in VIEW_V1.items():
            jobs[f"{d}_{v}"] = dict(prompt=f"{view} {BODY_V1} {DIR[d]} {STYLE}", w=W_V, h=H_V)
        jobs[f"{d}_turn"] = dict(prompt=f"{TURN_V1} {BODY_V1} {DIR[d]} {STYLE}", w=W_T, h=H_T)
    for d in ("A2", "C2", "F1", "F1b", "F2", "R", "R2"):
        jobs[f"{d}_turn"] = dict(prompt=f"{TURN} {BODY} {DIR[d]} {STYLE}", w=W_T, h=H_T)
    for d in ("A2", "C2"):
        jobs[f"{d}_front34"] = dict(prompt=f"{VIEW['front34']} {BODY} {DIR[d]} {STYLE}", w=W_V, h=H_V)
    for d in ("F1", "F1b", "F2"):
        jobs[f"{d}_hero"] = dict(prompt=f"{VIEW['hero']} {BODY} {DIR[d]} {STYLE}", w=W_V, h=H_V)
    jobs["R_rear34"] = dict(prompt=f"{VIEW['rear34']} {BODY} {DIR['R']} {STYLE}", w=W_V, h=H_V)
    jobs["H_turn"] = dict(prompt=f"{TURN_HOVER} {BODY_HOVER} {DIR['H']} {STYLE}", w=W_T, h=H_T)
    jobs["H_hero"] = dict(prompt=f"{VIEW['hero']} {BODY_HOVER} {DIR['H']} {STYLE}", w=W_V, h=H_V)
    for k, text in MOD.items():
        jobs[k] = dict(prompt=f"{text} {SHEET}", w=W_T, h=H_T)
    return jobs


if __name__ == "__main__":
    for k, j in all_jobs().items():
        print(k, j["w"], j["h"], len(j["prompt"]))
