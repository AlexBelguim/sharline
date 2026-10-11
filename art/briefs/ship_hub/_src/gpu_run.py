"""Claim the GPU flag atomically (O_CREAT|O_EXCL, same as bash noclobber), run a ship-hub batch, release.
python gpu_run.py <label> JOB[:SEED] ...   Logs every flag holder change it sees to flag_watch.log.

Paths: SHIPHUB_SP (scratch dir; the flag is <SP>/slots/gpu_busy, raw PNGs go to <SP>/shiphub/raw) and
SHIPHUB_TOOLS (the repo's tools/ folder, for comfy_gen.py). Defaults are the 2026-10-11 session's paths."""
import datetime
import os
import subprocess
import sys
import time

SP = os.environ.get("SHIPHUB_SP",
                    "C:/Users/alexw/AppData/Local/Temp/claude/F--git-val-etf/2097aa01-5216-40bf-b3f2-abfa2a86e2fa/scratchpad")
TOOLS = os.environ.get("SHIPHUB_TOOLS", os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../tools"))
HERE = os.path.dirname(os.path.abspath(__file__))
FLAG = SP + "/slots/gpu_busy"
label, jobs = sys.argv[1], sys.argv[2:]
tag = f"shiphub {label} {os.getpid()}"
os.makedirs(SP + "/shiphub/raw", exist_ok=True)
watch = open(SP + "/shiphub/flag_watch.log", "a", encoding="utf8")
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
            watch.write(f"{datetime.datetime.now().isoformat(timespec='milliseconds')} {cur}\n")
            watch.flush()
            last = cur
        time.sleep(0.2)
print("claimed:", open(FLAG, encoding="utf8").read().strip(), flush=True)
try:
    rc = subprocess.call([sys.executable, os.path.join(HERE, "run_batch.py"), TOOLS, SP + "/shiphub/raw", *jobs])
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
