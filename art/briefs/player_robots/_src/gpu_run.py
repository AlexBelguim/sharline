"""Claim the GPU flag atomically (O_CREAT|O_EXCL, the same as bash noclobber), run a robot batch, release.
python gpu_run.py <label> JOB[:SEED] ...   (at most ~10 images per hold, then release and claim again)

Paths: ROBOTS_SP (scratch dir; the flag is <SP>/slots/gpu_busy, raw PNGs go to <SP>/robots/raw) and ROBOTS_TOOLS
(the repo's tools/ folder, for comfy_gen.py). Defaults are the 2026-10-11 session's paths."""
import datetime
import os
import subprocess
import sys
import time

SP = os.environ.get("ROBOTS_SP",
                    "C:/Users/alexw/AppData/Local/Temp/claude/F--git-val-etf/2097aa01-5216-40bf-b3f2-abfa2a86e2fa/scratchpad")
TOOLS = os.environ.get("ROBOTS_TOOLS", os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../tools"))
HERE = os.path.dirname(os.path.abspath(__file__))
FLAG = SP + "/slots/gpu_busy"
label, jobs = sys.argv[1], sys.argv[2:]
tag = f"robots {label} {os.getpid()}"
os.makedirs(SP + "/robots/raw", exist_ok=True)
last = None
while True:
    try:
        fd = os.open(FLAG, os.O_CREAT | os.O_EXCL | os.O_WRONLY)
        os.write(fd, f"{tag} {datetime.datetime.now().ctime()}\n".encode())
        os.close(fd)
        break
    except FileExistsError:
        try:
            cur = open(FLAG, encoding="utf8").read().strip()
        except OSError:
            cur = "(gone)"
        if cur != last:
            print(f"{datetime.datetime.now().isoformat(timespec='seconds')} waiting on: {cur}", flush=True)
            last = cur
        time.sleep(0.25)
print("claimed:", open(FLAG, encoding="utf8").read().strip(), flush=True)
try:
    rc = subprocess.call([sys.executable, os.path.join(HERE, "run_batch.py"), TOOLS, SP + "/robots/raw", *jobs])
finally:
    try:
        if open(FLAG, encoding="utf8").read().startswith(tag + " "):
            os.remove(FLAG)
            print("released", flush=True)
        else:
            print("flag not ours, left alone", flush=True)
    except OSError:
        print("flag already gone", flush=True)
sys.exit(rc)
