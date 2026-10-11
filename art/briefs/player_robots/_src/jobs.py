"""Player-robot concept jobs (Krea2 Turbo t2i, no LoRAs). Each job = id -> prompt, w, h.

Two directions (A android, C work-frame; B cyborg was dropped by the user) plus one variant each (A2, C2), each as
a turnaround (front three-quarter, side and back of ONE design in one image, so the views agree) and as single
full-body views. Seeds 11 and 12 for everything, 13 as an extra turnaround seed.
Mood references the user named (KAY/O, Chappie, Pathfinder) are NEVER put in a prompt: the prompts describe
original shapes only, and steer away from their signatures (no screen face with symbols, no antenna ears, no round
monitor head, no bar visor with ears)."""

STYLE = ("Stylized 3D character concept art for a modern hero shooter game: clean planar hard-surface shapes, "
         "generous chamfered bevels, chunky readable silhouette, painted slightly flat materials with soft colour "
         "gradients, minimal grime, grounded near-future design, not cyberpunk, no neon, original design. "
         "Plain light grey studio background, soft even lighting. No text, no letters, no numbers, no logos, "
         "no weapons.")

# What every direction shares: human proportions, rigid shells per bone, gear sockets, a clear head top for the halo.
BODY = ("An original humanoid robot about 1.8 metres tall with normal adult human proportions. Its body is built "
        "like a jointed artist's mannequin from separate rigid armoured shells: a pelvis block, a torso shell, "
        "upper-arm shells, forearm shells, hands, thigh shells, shin shells and feet, linked by compact visible "
        "mechanical joints at the neck, shoulders, elbows, wrists, hips, knees and ankles. Nothing soft, no cloth. "
        "A flat mounting plate with short rails sits on its upper back for a compact jetpack, and each hip plate "
        "carries a short mounting rail for a holster or pouch. The top of the head is smooth and clear, with no "
        "antennas, no ears and no crest. A thin glowing white ring floats level above the head, a hand's width "
        "over it, like a tech halo.")

DIR = {
    "A": ("Design 'android': a slim, athletic, fully mechanical chassis. Smooth sculpted ivory-white polymer "
          "shell plates with clean panel seams over dark graphite joints, and a dark graphite inner frame visible "
          "at the waist, neck and inner elbows. Segmented fingers. The head is a smooth rounded ivory shell with no "
          "human face and no screen: the face is a dark graphite faceplate split by a single narrow vertical teal "
          "sensor slit that runs from the brow to the chin. Thin teal accent lines at the joints and one teal "
          "stripe on the chest. One accent colour only: teal."),
    # Direction B ("cyborg", partial human face) was dropped by the user on 2026-10-11 before it ran:
    # fully mechanical only, no human parts or faces anywhere.
    # A2 = a second android take (angular plates, tri-sensor face), for variety within A.
    "A2": ("Design 'android', angular variant: a lean, athletic, fully mechanical chassis with crisp faceted "
           "ivory-white polymer plates, sharp chamfers and clean panel seams over dark graphite joints, and a dark "
           "graphite inner frame visible at the waist, neck and inner elbows. Segmented fingers. The head is a "
           "compact faceted ivory shell with no face and no screen: a dark recessed faceplate holds three small "
           "round teal sensor lenses arranged in a small triangle. A slim ivory collar guards the neck joint. Thin "
           "teal accent lines at the joints. One accent colour only: teal."),
    "C":("Design 'work-frame': a sturdy utilitarian labour robot from an abandoned world, still human height and "
          "human proportions but with chunkier blocky limbs, thick squared shoulder shells, a barrel-shaped chest "
          "housing with a tubular roll bar over the shoulders, thick shin guards and big flat-soled feet. The "
          "plates are painted olive green and sand with chipped paint edges, scuffs and a few mismatched "
          "replacement panels, bolted seams over a dark graphite frame. The head is a compact squared housing "
          "shaped like a hinged welder's face shield, with one wide narrow amber lens window and a small lamp on "
          "one side. A worn safety-orange paint stripe on the shoulders and shins is the only accent colour."),
    # C2 = a second work-frame take (exposed tube-frame chest around a power cell, miner's-helmet head).
    "C2": ("Design 'work-frame', salvage variant: a rugged, repaired cargo-loader robot, human height and human "
           "proportions, with blocky limbs, big rounded shoulder shells and heavy boots. The chest is an open "
           "tubular cage around a cylindrical power cell, with a solid back plate behind it. Mismatched salvaged "
           "plates: one arm sand-coloured, the other olive green, chipped paint, scuffs and patched panels held "
           "with bolts, over a dark graphite frame. The head is a rounded dome like a miner's helmet, with a "
           "hooded work lamp on the brow and a dark horizontal lens slot below it glowing faint amber. A worn "
           "safety-orange paint band on the forearms and the helmet rim is the only accent colour."),
}

VIEW = {
    "front34": ("Full-body front three-quarter view: the robot faces the viewer, turned about 30 degrees to its "
                "right, standing in a relaxed A-pose with its arms angled about 45 degrees down and away from the "
                "body, feet shoulder-width apart, the whole figure in frame from the halo to the feet."),
    "side": ("Full-body exact side profile view of the robot facing left, standing straight in a relaxed A-pose, "
             "the whole figure in frame from the halo to the feet, flat orthographic look like a model sheet."),
    "back": ("Full-body view from directly behind the robot, showing its back: the jetpack mounting plate on the "
             "upper back and the hip rails are clearly visible. It stands in a relaxed A-pose with its arms angled "
             "down and away from the body, the whole figure in frame from the halo to the feet."),
}

TURN = ("Character model turnaround sheet of one single robot design shown three times side by side, evenly spaced "
        "and the same size: on the left a front three-quarter view, in the middle an exact side profile facing "
        "left, on the right a view from directly behind. Each figure is full body in a relaxed A-pose with arms "
        "angled down and away from the body, the whole figure in frame from the halo to the feet. The design is "
        "identical in all three views.")

SHEET = ("Stylized 3D character design sheet for a modern hero shooter game: clean planar hard-surface shapes, "
         "generous chamfered bevels, painted slightly flat materials with soft colour gradients, grounded near-future "
         "design, not cyberpunk, original design. Plain light grey studio background, soft even lighting. No text, "
         "no letters, no numbers, no logos, no weapons, no human faces.")

# Modularity sheets for the recommended direction (A, android).
MOD = {
    "M_heads": ("Design sheet of three interchangeable heads for the same android robot, shown side by side at the "
                "same size in front three-quarter view, each on an identical short dark graphite neck joint stub. "
                "All three share one design language: smooth ivory-white polymer shells, dark graphite parts and "
                "teal accents. Left: a smooth rounded ivory head with a blank sculpted faceplate and a round teal "
                "sensor ring on the side of the head. Middle: a compact faceted ivory head with a dark recessed "
                "faceplate holding three small round teal lenses in a triangle. Right: a squarer ivory head with a "
                "deep overhanging brow plate shading a narrow dark sensor recess with a teal glint, and a hinged "
                "jaw guard. Robot heads only: no human features, no mouths, no antennas, no ears, smooth clear "
                "head tops."),
    "M_heads_b": ("Design sheet of three more interchangeable heads for the same android robot, shown side by side "
                  "at the same size in front three-quarter view, each on an identical short dark graphite neck "
                  "joint stub. All share smooth ivory-white polymer shells, dark graphite parts and teal accents. "
                  "Left: a rounded head whose whole front is one dark glossy graphite visor panel with a single "
                  "thin vertical teal light line down its centre. Middle: a narrow wedge-shaped head with two "
                  "small rectangular teal sensors set low in a dark slotted faceplate. Right: a smooth head with a "
                  "dark visor shaped like a downward-pointing chevron and a small vented chin plate. Robot heads "
                  "only: no human features, no mouths, no antennas, no ears, smooth clear head tops."),
    "M_colours": ("Lineup of the same slim android robot design shown four times side by side, identical shapes, "
                  "identical size and the same relaxed A-pose, full body in front view, a thin glowing white ring "
                  "floating level above each head. Its body is built like a jointed artist's mannequin from "
                  "separate rigid shells with compact mechanical joints. Four paint schemes from left to right: "
                  "ivory-white plates over dark graphite joints with teal accents; dark graphite plates over "
                  "gunmetal joints with coral accents; sand-coloured plates over olive-green joints with teal "
                  "accents; bone-white and gunmetal-grey two-tone plates with coral accents."),
    "M_upgrade": ("Progression sheet: the same slim android robot shown three times side by side at exactly the "
                  "same height, build and silhouette size, full body in front view in a relaxed A-pose. Its body "
                  "is built like a jointed artist's mannequin from separate rigid parts with compact mechanical "
                  "joints. Left, level one, the plain frame: a bare dark graphite skeletal chassis with exposed "
                  "joints and frame struts, only a few flat matte grey primer plates on the chest, forearms and "
                  "shins, a plain smooth head shell, no accent lights. Middle, level two: a full set of smooth "
                  "ivory-white shell plates over the same frame, clean panel seams, a few thin teal lines at the "
                  "joints. Right, level three, the upgraded frame: the same plates refined with crisp layered trim "
                  "edges, inset dark graphite panels, glowing teal accent lines along the limbs and the chest, small "
                  "teal-lit joint rings and a sleek collar guard, still exactly the same size and silhouette."),
}

W_V, H_V = 896, 1344       # single views, portrait
W_T, H_T = 1792, 1024      # turnarounds, three figures
SEEDS = [11, 12]


def all_jobs():
    jobs = {}
    for d, look in DIR.items():
        for v, view in VIEW.items():
            jobs[f"{d}_{v}"] = dict(prompt=f"{view} {BODY} {look} {STYLE}", w=W_V, h=H_V)
        jobs[f"{d}_turn"] = dict(prompt=f"{TURN} {BODY} {look} {STYLE}", w=W_T, h=H_T)
    for k, text in MOD.items():
        jobs[k] = dict(prompt=f"{text} {SHEET}", w=W_T, h=H_T)
    return jobs


if __name__ == "__main__":
    for k, j in all_jobs().items():
        print(k, j["w"], j["h"], len(j["prompt"]))
