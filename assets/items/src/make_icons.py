"""Render a group's icons (and review shots) end to end. Plain Python 3; calls Blender 5.2 headless.

  python assets/items/src/make_icons.py --only heals,ammo [--review] [--work DIR] [--sheet NAME]

1. registry.py writes the jobs; 2. render_icons.py renders them in Blender (4x supersampled); 3. post_icons.py
downsamples them into game/assets/ui/items/; 4. sheets.py writes review sheets into the work dir.
Then run `python assets/items/src/registry.py ron` to refresh game/assets/data/item_visuals.ron.
"""
import argparse
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
BLENDER = os.environ.get("BLENDER", r"C:/Program Files/Blender Foundation/Blender 5.2/blender.exe")


def run(cmd):
    print("+", " ".join(cmd), flush=True)
    r = subprocess.run(cmd, capture_output=True, text=True)
    for line in (r.stdout + r.stderr).splitlines():
        if line.startswith(("[icons]", "wrote", "Error", "Traceback", "  File")) or "Error" in line:
            print("  ", line)
    if r.returncode != 0:
        sys.exit(f"failed: {cmd[0]} ({r.returncode})")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--only", required=True)
    ap.add_argument("--review", action="store_true")
    ap.add_argument("--work", default=os.path.join(os.environ.get("TEMP", "."), "item_icons"))
    ap.add_argument("--sheet", default=None)
    a = ap.parse_args()
    os.makedirs(a.work, exist_ok=True)
    name = a.sheet or a.only.replace(",", "_")
    raw = os.path.join(a.work, "raw")
    py = sys.executable
    jobs = os.path.join(a.work, f"jobs_{name}.json")
    run([py, os.path.join(HERE, "registry.py"), "jobs", jobs, "--only", a.only, "--raw-dir", raw])
    run([BLENDER, "-b", "--factory-startup", "-P", os.path.join(HERE, "render_icons.py"), "--", jobs])
    run([py, os.path.join(HERE, "post_icons.py"), jobs])
    run([py, os.path.join(HERE, "sheets.py"), "icons", jobs, os.path.join(a.work, f"{name}_icons.png"),
         "--cols-px", "1400", "--scale", "2"])
    if a.review:
        rjobs = os.path.join(a.work, f"jobs_{name}_review.json")
        run([py, os.path.join(HERE, "registry.py"), "jobs", rjobs, "--only", a.only, "--review", "--raw-dir", raw])
        run([BLENDER, "-b", "--factory-startup", "-P", os.path.join(HERE, "render_icons.py"), "--", rjobs])
        run([py, os.path.join(HERE, "sheets.py"), "models", rjobs, os.path.join(a.work, f"{name}_models.jpg"),
             "--cols", "6"])


if __name__ == "__main__":
    main()
