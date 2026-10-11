"""Extra concept art for the self-storage site (Krea2 Turbo text-to-image, no LoRA, through tools/comfy_gen.py).

    python gen_concepts.py <gpu flag file> [subject ...]

For each subject in art/briefs/extraction_sites/self_storage/_prompts.json: claim the shared GPU flag atomically
(O_CREAT | O_EXCL, the same as `set -o noclobber`), generate its seeds (1536 x 864), ask ComfyUI to unload its
models, release the flag. One subject per claim keeps each batch short. Candidates go to that folder's candidates/
(not committed); the picks are copied up by hand and contact_sheet.py builds the sheet. Needs ComfyUI on
127.0.0.1:8188.
"""
import datetime
import json
import os
import subprocess
import sys
import time
import urllib.request

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", "..", "..", "..", ".."))
ART = os.path.join(ROOT, "art", "briefs", "extraction_sites", "self_storage")
P = json.load(open(os.path.join(ART, "_prompts.json"), encoding="utf8"))
FLAG = sys.argv[1]
subjects = sys.argv[2:] or list(P["subjects"])
out = os.path.join(ART, "candidates")
os.makedirs(out, exist_ok=True)


def claim(job):
    tag = f"storage {job} {os.getpid()}"
    while True:
        try:
            fd = os.open(FLAG, os.O_CREAT | os.O_EXCL | os.O_WRONLY)
            os.write(fd, f"{tag} {datetime.datetime.now().ctime()}\n".encode())
            os.close(fd)
            return tag
        except FileExistsError:
            time.sleep(10)


def release(tag):
    try:
        if open(FLAG, encoding="utf8").read().startswith(tag + " "):
            os.remove(FLAG)
    except OSError:
        pass


def free():
    try:
        req = urllib.request.Request("http://127.0.0.1:8188/free", data=b'{"unload_models": true, "free_memory": true}',
                                     headers={"Content-Type": "application/json"}, method="POST")
        urllib.request.urlopen(req, timeout=30).read()
    except Exception as e:  # noqa: BLE001
        print("free failed:", e, flush=True)


for s in subjects:
    spec = P["subjects"][s]
    light = P["lighting_interior"] if spec["interior"] else P["lighting"]
    prompt = f"{spec['prompt']} {light} {P['style_suffix']}"
    todo = [seed for seed in P["seeds"] if not os.path.exists(os.path.join(out, f"{s}_s{seed}.png"))]
    if not todo:
        continue
    tag = claim(s)
    try:
        print(s, "claimed the GPU", datetime.datetime.now().ctime(), flush=True)
        for seed in todo:
            rc = subprocess.call([sys.executable, os.path.join(ROOT, "tools", "comfy_gen.py"), "--prompt", prompt,
                                  "--out", os.path.join(out, f"{s}_s{seed}.png"), "--w", "1536", "--h", "864",
                                  "--seed", str(seed)])
            print(s, seed, "rc", rc, flush=True)
        free()
    finally:
        release(tag)
