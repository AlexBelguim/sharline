"""Claim the shared GPU flag, generate the menu-redesign images with Krea2 (tools/comfy_gen.py), release the flag.

  python gen_menu.py <tools_dir> <out_dir> [job ...]      (no jobs: all)
"""
import datetime
import os
import subprocess
import sys
import time

SP = "C:/Users/alexw/AppData/Local/Temp/claude/F--git-val-etf/2097aa01-5216-40bf-b3f2-abfa2a86e2fa/scratchpad"
FLAG = SP + "/slots/gpu_busy"
TOOLS, OUT = sys.argv[1], sys.argv[2]
ONLY = set(sys.argv[3:])

STYLE = ("painted stylized game art, clean readable shapes, soft painterly brush textures, bright saturated but "
         "natural colours, crisp edges, no text, no letters, no logos, no watermark, no people, no characters")

JOBS = {
    # Map card thumbnails (16:9).
    "map_showhome": (1344, 768, 11, "Aerial three-quarter view of a half-built suburban street of new 3D-printed "
                     "concrete homes with rounded walls, scaffolding and a tower crane, fresh lawns, a worksite with "
                     "gravel piles and pallets, late afternoon sun, long soft shadows. " + STYLE),
    "map_showhome_v3": (1344, 768, 12, "Close aerial view of four new 3D-printed homes with rounded concrete walls, "
                        "small gardens with hedges, a corner worksite with a mixer truck and fencing, warm morning "
                        "light. " + STYLE),
    "map_showhome_full": (1344, 768, 13, "High wide aerial view of a whole new suburb of 3D-printed homes stretching "
                          "out to farm fields, curving roads, a small campus building, cranes on the edge, golden "
                          "hour. " + STYLE),
    "map_range": (1344, 768, 14, "An outdoor shooting range on a slate grey rocky moon: a covered firing deck with "
                  "eight lanes in front, long earth berms, target stands and steel plates far down the field, flat "
                  "topped mesas, a pale sky with a huge ringed planet low on the horizon. " + STYLE),
    # Main menu backdrops, one per direction (the frame's render goes over them).
    "bg_workshop": (1344, 768, 21, "Game menu background: a bright robot maintenance workshop bay, off-white and "
                    "charcoal panelled walls with bolts and seams, teal light strips, a maintenance gantry and tool "
                    "racks, warm daylight from high windows, the centre and right side kept open and calm. "
                    + STYLE + ", no robots"),
    "bg_hangar": (1344, 768, 22, "Game menu background: a dark hangar at night, the nose of a drop ship in shadow, "
                  "teal glowing light strips and rim light, light haze, deep slate and charcoal tones, the left "
                  "third dark and empty. " + STYLE + ", no robots"),
    "bg_yard": (1344, 768, 23, "Game menu background: an industrial freight yard at dusk, stacked shipping "
                "containers, safety yellow and black chevron stripes, olive drab and slate grey machinery, warm "
                "floodlights, the right side open sky. " + STYLE + ", no robots"),
}


def claim():
    os.makedirs(os.path.dirname(FLAG), exist_ok=True)
    tag = f"menu-redesign {os.getpid()}"
    last = None
    while True:
        try:
            fd = os.open(FLAG, os.O_CREAT | os.O_EXCL | os.O_WRONLY)
            os.write(fd, f"{tag} {datetime.datetime.now().ctime()}\n".encode())
            os.close(fd)
            return tag
        except FileExistsError:
            try:
                cur = open(FLAG, encoding="utf8").read().strip()
            except OSError:
                cur = "(gone)"
            if cur != last:
                print("waiting on:", cur, flush=True)
                last = cur
            time.sleep(0.5)


def release(tag):
    try:
        if open(FLAG, encoding="utf8").read().startswith(tag + " "):
            os.remove(FLAG)
            print("released", flush=True)
    except OSError:
        pass


os.makedirs(OUT, exist_ok=True)
tag = claim()
print("claimed", flush=True)
try:
    for name, (w, h, seed, prompt) in JOBS.items():
        if ONLY and name not in ONLY:
            continue
        out = os.path.join(OUT, name + ".png")
        t = time.time()
        rc = subprocess.call([sys.executable, os.path.join(TOOLS, "comfy_gen.py"), "--prompt", prompt, "--out", out,
                              "--w", str(w), "--h", str(h), "--seed", str(seed)])
        print(name, "rc", rc, f"{time.time() - t:.0f}s", flush=True)
finally:
    release(tag)
