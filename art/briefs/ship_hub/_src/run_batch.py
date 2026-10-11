"""Run a list of ship-hub jobs: python run_batch.py <tools_dir> <out_dir> JOB[:SEED] [...]
JOB may be 'ID' (both default seeds) or 'ID:SEED'. Existing outputs are skipped. Appends to log.jsonl.
Uses comfy_gen's graph (Krea2 Turbo t2i, no LoRAs) but polls ComfyUI tolerantly: the server can stall for a
minute or more while another agent's TRELLIS job post-processes, and comfy_gen gives up on the first timeout."""
import json
import os
import sys
import time
import urllib.parse
import uuid

here = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, here)
tools_dir, out_dir = sys.argv[1], sys.argv[2]
sys.path.insert(0, tools_dir)
import comfy_gen  # noqa: E402
import jobs as J  # noqa: E402


def get_retry(path, tries=20):
    for i in range(tries):
        try:
            return comfy_gen._get(path)
        except Exception as e:  # noqa: BLE001
            print(f"  retry {i + 1} {path[:40]}: {e}", flush=True)
            time.sleep(5)
    raise RuntimeError("ComfyUI unreachable")


def generate(prompt, out, w, h, seed, steps=8):
    prefix = "valetf_shiphub_" + uuid.uuid4().hex[:8]
    graph = comfy_gen.build_graph(prompt, w, h, seed, steps, prefix)
    pid = comfy_gen._post("/prompt", {"prompt": graph, "client_id": str(uuid.uuid4())})["prompt_id"]
    t0 = time.time()
    while time.time() - t0 < 1200:
        entry = json.loads(get_retry(f"/history/{pid}")).get(pid)
        if entry:
            if entry.get("status", {}).get("status_str") == "error":
                raise RuntimeError(json.dumps(entry["status"])[:2000])
            imgs = [im for node in entry.get("outputs", {}).values() for im in node.get("images", [])]
            if imgs:
                im = imgs[0]
                q = urllib.parse.urlencode({"filename": im["filename"], "subfolder": im["subfolder"],
                                            "type": im["type"]})
                with open(out, "wb") as f:
                    f.write(get_retry("/view?" + q))
                print(f"saved {out} ({time.time() - t0:.1f}s)", flush=True)
                return
        time.sleep(1.5)
    raise TimeoutError(out)


jobs = J.all_jobs()
os.makedirs(out_dir, exist_ok=True)
log = open(os.path.join(out_dir, "log.jsonl"), "a", encoding="utf8")
for spec in sys.argv[3:]:
    jid, _, seed = spec.partition(":")
    seeds = [int(seed)] if seed else J.SEEDS
    job = jobs[jid]
    for s in seeds:
        out = os.path.join(out_dir, f"{jid}_s{s}.png")
        if os.path.exists(out):
            print("skip", out, flush=True)
            continue
        t0 = time.time()
        generate(job["prompt"], out, job["w"], job["h"], s, 8)
        log.write(json.dumps(dict(id=jid, seed=s, w=job["w"], h=job["h"], steps=8, cfg=1.0, sampler="euler/simple",
                                  model="krea2_turbo_fp8_scaled", secs=round(time.time() - t0, 1),
                                  prompt=job["prompt"])) + "\n")
        log.flush()
