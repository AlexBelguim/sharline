"""Round-5 sound picks: measure every H3 candidate (gen_round5.py -> tools/comfy_audio.py cut) against the shipped
game sounds, pick the variations, copy them into game/assets/audio/weapons/ and write listen.html + picks.json.

  python assets/audio/h3_round5/pick_round5.py

Loudness = the loudest 100 ms of A-weighted RMS (dB(A) re full scale), the same measure for the references and the
candidates. A shipped sound's in-game level is its file level + 20 log10(its sounds.ron volume). Each new sound gets
a TARGET in-game level relative to the Mako's shot (or the bolt / magazine sounds for handling), and the picker
reports the sounds.ron `volume` that lands it there (files stay peak-normalised at -1 dBFS; nothing is boosted).
The picks are NOT wired into sounds.ron (the code agent owns it): see the table printed at the end / picks.json.
"""
import glob
import html
import json
import math
import os
import re
import shutil
import sys

import numpy as np
from scipy.signal import bilinear, lfilter

HERE = os.path.dirname(os.path.abspath(__file__))
PROJECT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(PROJECT, "tools"))
import comfy_audio as CA  # noqa: E402

GAME_AUDIO = os.path.join(PROJECT, "game", "assets", "audio")
SOUNDS_RON = os.path.join(PROJECT, "game", "assets", "data", "sounds.ron")
SR = 48000

# id -> (candidate sets, variations, reference, target dB relative to the reference's in-game level, max length s,
#        note)
PLAN = {
    "weapons/hornet_shot": (["hornet_shot_snap", "hornet_shot_punch"], 3, "mako", -1.5, 0.45,
                            "9 mm SMG, ~1100 RPM: short and snappy"),
    "weapons/bison_shot": (["bison_shot_boom", "bison_shot_crack"], 3, "mako", +4.0, 1.4, "12 gauge pump"),
    "weapons/heron_shot": (["heron_shot_crack", "heron_shot_heavy"], 3, "mako", +2.5, 1.3, "semi-auto DMR"),
    "weapons/mastiff_shot": (["mastiff_shot_boom", "mastiff_shot_out"], 3, "mako", +3.0, 1.1, "hand cannon"),
    "weapons/wren_shot": (["wren_shot_snap", "wren_shot_pop"], 3, "mako", -2.5, 0.5, "light fast pistol"),
    "weapons/supp_556_shot": (["supp_556_shot"], 2, "mako", -12.0, 0.6, "suppressed 556 (Mako, Heron)"),
    "weapons/supp_9mm_shot": (["supp_9mm_shot"], 2, "mako", -13.5, 0.4, "suppressed 9mm (Hornet)"),
    "weapons/supp_12g_shot": (["supp_12g_shot"], 2, "mako", -8.0, 0.8, "suppressed 12g (Bison)"),
    "weapons/supp_338_shot": (["supp_338_shot"], 2, "warden", -12.0, 1.0, "suppressed 338 (Warden)"),
    "weapons/supp_50_shot": (["supp_50_shot"], 2, "mako", -9.0, 0.6, "suppressed 50 (Mastiff)"),
    "weapons/supp_57_shot": (["supp_57_shot"], 2, "mako", -14.5, 0.4, "suppressed 57 (Wren)"),
    "weapons/bison_pump": (["bison_pump"], 2, "bolt", 0.0, 0.9, "pump back and forward"),
    "weapons/bison_shell_insert": (["bison_shell_insert"], 2, "mag_in", -3.0, 0.6, "one shell into the tube"),
    "weapons/hornet_charge": (["hornet_charge"], 2, "bolt", -1.0, 0.8, "charging handle back + bolt home"),
    "weapons/hornet_bolt_release": (["hornet_bolt_release"], 2, "bolt", -2.0, 0.35, "bolt release on a reload"),
    "weapons/heron_charge": (["heron_charge"], 2, "bolt", 0.0, 0.9, "charging handle back + bolt home"),
    "weapons/heron_bolt_release": (["heron_bolt_release"], 2, "bolt", -1.0, 0.4, "bolt release on a reload"),
    "weapons/knife_throw": (["knife_throw"], 2, "mag_out", -3.0, 0.5, "throwing-knife whoosh (extra)"),
    "weapons/knife_hit": (["knife_hit"], 2, "mag_in", 0.0, 0.45, "throwing-knife impact (extra)"),
}
MIN_LEN = {"weapons/bison_pump": 0.30, "weapons/hornet_charge": 0.25, "weapons/heron_charge": 0.25,
           "weapons/bison_shell_insert": 0.12, "weapons/hornet_bolt_release": 0.06,
           "weapons/heron_bolt_release": 0.06, "weapons/knife_throw": 0.20, "weapons/knife_hit": 0.10,
           "weapons/hornet_shot": 0.12, "weapons/wren_shot": 0.12, "weapons/supp_9mm_shot": 0.10,
           "weapons/supp_57_shot": 0.10}
REFS = {"mako": "weapons/mako_shot", "warden": "weapons/warden_shot", "skink": "weapons/skink_shot",
        "bolt": "weapons/bolt_cycle", "mag_in": "weapons/mag_in", "mag_out": "weapons/mag_out",
        "dry": "weapons/dry_fire"}
# the unsuppressed counterpart of each suppressed sound, for the "x dB under" column
PAIR = {"weapons/supp_556_shot": "weapons/mako_shot", "weapons/supp_9mm_shot": "weapons/hornet_shot",
        "weapons/supp_12g_shot": "weapons/bison_shot", "weapons/supp_338_shot": "weapons/warden_shot",
        "weapons/supp_50_shot": "weapons/mastiff_shot", "weapons/supp_57_shot": "weapons/wren_shot"}


def a_filter(fs):
    f1, f2, f3, f4 = 20.598997, 107.65265, 737.86223, 12194.217
    num = [(2 * math.pi * f4) ** 2 * (10 ** (1.9997 / 20)), 0, 0, 0, 0]
    den = np.polymul([1, 4 * math.pi * f4, (2 * math.pi * f4) ** 2], [1, 4 * math.pi * f1, (2 * math.pi * f1) ** 2])
    den = np.polymul(np.polymul(den, [1, 2 * math.pi * f3]), [1, 2 * math.pi * f2])
    return bilinear(num, den, fs)


B_A, A_A = a_filter(SR)


def measure(path):
    x = CA.load_audio(path, SR).mean(0).astype(np.float64)
    if len(x) < 64:
        return None
    y = lfilter(B_A, A_A, x)
    n = int(0.1 * SR)
    c = np.concatenate([[0.0], np.cumsum(y * y)])
    if len(y) <= n:
        st = 10 * math.log10(max(c[-1] / len(y), 1e-18))
    else:
        w = (c[n:] - c[:-n]) / n
        st = 10 * math.log10(max(w.max(), 1e-18))
    pk = 20 * math.log10(max(np.abs(x).max(), 1e-9))
    spec = np.abs(np.fft.rfft(x * np.hanning(len(x)))) ** 2
    f = np.fft.rfftfreq(len(x), 1 / SR)
    cen = float((spec * f).sum() / max(spec.sum(), 1e-18))
    env, _ = CA.envelope_db(x, SR, 0.005, 0.001)
    k = int(np.argmax(env))
    a = k
    while a > 0 and env[a] > env[k] - 20:
        a -= 1
    return dict(dur_s=round(len(x) / SR, 3), loud_dba=round(st, 1), peak_dbfs=round(pk, 1), centroid_hz=round(cen),
                attack_ms=k - a)


COMPOUND = {"bison_pump": (0.85, 2), "hornet_charge": (0.75, 2), "heron_charge": (0.85, 2)}


def cut_compound(set_name, max_len, min_events):
    """Cut a WHOLE handling action (pump back + forward, charging handle back + bolt home) from each raw H3 clip:
    the strongest group of >= min_events clacks inside max_len, from the first onset to the last clack's tail.
    (comfy_audio's oneshot cut stops before the next loud event, which splits these into single clacks.)
    Writes weapons/<set>_c<i>.ogg, _spec/weapons/<set>_c<i>.png and _metrics/weapons/<set>_compound.json."""
    from scipy.signal import find_peaks
    raw_dir = os.path.join(HERE, "_raw", "weapons", set_name)
    man = json.load(open(os.path.join(raw_dir, "manifest.json")))
    sr = CA.SR_MODEL
    outs = []
    for i, f in enumerate(man["files"], 1):
        x = CA.highpass(CA.load_audio(os.path.join(raw_dir, f), sr), sr)
        mono, corr = CA.to_mono(x)
        env, hop = CA.envelope_db(mono, sr, 0.005, 0.001)
        floor = float(np.percentile(env[50:-50], 10))
        peaks, _ = find_peaks(env, height=floor + 15, prominence=8, distance=40)
        span = int((max_len - 0.15) / 0.001)
        best = None
        for k0 in peaks:
            grp = [k for k in peaks if k0 <= k <= k0 + span]
            if len(grp) < min_events:
                continue
            e = sum(10 ** (env[k] / 10) for k in grp)
            if best is None or e > best[0]:
                best = (e, grp)
        if not best:
            continue
        grp = best[1]
        top = max(env[k] for k in grp)
        on = grp[0]
        lim = max(0, on - 80)
        while on > lim and env[on] > env[grp[0]] - 25:
            on -= 1
        end = grp[-1]
        stop = min(len(env) - 1, on + int(max_len / 0.001))
        while end < stop and env[end] > top - 40:
            end += 1
        a, b = max(0, on * hop - int(0.01 * sr)), min(len(mono), end * hop + int(0.03 * sr))
        y = mono[a:b].astype(np.float64).copy()
        n = len(y)
        fi, fo = max(16, int(0.004 * sr)), int(min(0.25 * n, 0.08 * sr))
        y[:fi] *= np.linspace(0, 1, fi)
        y[n - fo:] *= 0.5 + 0.5 * np.cos(np.linspace(0, np.pi, fo))
        y = CA.resample_out(y)
        y = y * (10 ** (-1 / 20) / (np.abs(y).max() + 1e-12))
        name = f"weapons/{set_name}_c{i}.ogg"
        CA.write_ogg(os.path.join(HERE, name), y.astype(np.float32))
        info = dict(out=name, src=f, n_events=len(grp), dur_s=round(len(y) / SR, 3), snr_db=round(top - floor, 1),
                    **CA.tonal_metrics(mono[a:b], sr, floor))
        info["clip_samples"] = CA.clip_runs(mono[a:b])
        info["score"] = round(min(info["snr_db"], 60) + 4 * min(len(grp), 3) - (8 if info["voiced"] > 0.4 else 0), 1)
        CA.plot(os.path.join(HERE, "_spec", name.replace(".ogg", ".png")), mono, sr, [(a, b, "#e33")], y, SR,
                f"{name} <- {f} (compound cut)", f"events={len(grp)} dur={info['dur_s']} snr={info['snr_db']}")
        outs.append(info)
    with open(os.path.join(HERE, "_metrics", "weapons", set_name + "_compound.json"), "w") as fh:
        json.dump(dict(name=set_name, outputs=outs), fh, indent=1)
    print("compound cut", set_name, [o["out"] for o in outs])


def trim_tail(src, dst):
    """A one-shot cut can end on the first milliseconds of the NEXT event in the raw clip (an action clack, the
    next shot). Cut before any late transient (a jump of 9 dB over the last 30 ms minimum, 0.1 s after the main
    peak, still within 45 dB of it) with a 20 ms fade, and write dst. Returns the seconds removed."""
    x = CA.load_audio(src, SR).mean(0).astype(np.float64)
    env, _ = CA.envelope_db(x, SR, 0.005, 0.001)
    k = int(np.argmax(env))
    top = env[k]
    cut = None
    for j in range(k + 200, len(env)):
        if env[j] > env[j - 30:j].min() + 12 and env[j] > top - 35:
            cut = j - 5
            break
    if cut is None:
        CA.write_ogg(dst, x.astype(np.float32))
        return 0.0
    n = cut * int(0.001 * SR)
    y = x[:n].copy()
    fo = min(len(y) // 4, int(0.02 * SR))
    y[len(y) - fo:] *= 0.5 + 0.5 * np.cos(np.linspace(0, np.pi, fo))
    CA.write_ogg(dst, y.astype(np.float32))
    return round((len(x) - len(y)) / SR, 3)


def ron_volumes():
    txt = open(SOUNDS_RON, encoding="utf-8").read()
    out = {}
    for m in re.finditer(r'"(weapons/[a-z0-9_]+)":\s*\((.*?)\n\s*\),', txt, re.S):
        body = m.group(2)
        files = re.findall(r'"(weapons/[a-z0-9_]+\.ogg)"', body)
        v = re.search(r"volume:\s*([0-9.]+)", body)
        out[m.group(1)] = (files, float(v.group(1)) if v else 1.0)
    return out


def main():
    for s, (ml, ne) in COMPOUND.items():
        cut_compound(s, ml, ne)
    vols = ron_volumes()
    refs = {}
    for k, sid in REFS.items():
        files, vol = vols[sid]
        ms = [measure(os.path.join(GAME_AUDIO, f)) for f in files]
        ms = [m for m in ms if m]
        lvl = float(np.mean([m["loud_dba"] for m in ms]))
        refs[k] = dict(id=sid, files=files, volume=vol, file_dba=round(lvl, 1),
                       ingame_dba=round(lvl + 20 * math.log10(vol), 1))
    print("REFERENCES", json.dumps(refs, indent=1))
    picks, rows = {}, []
    for sid, (sets, nvar, ref, rel, max_len, note) in PLAN.items():
        cands = []
        for s in sets:
            tool = {}
            for suffix in ("", "_compound"):
                mj = os.path.join(HERE, "_metrics", "weapons", s + suffix + ".json")
                if os.path.exists(mj):
                    tool.update({o["out"]: o for o in json.load(open(mj))["outputs"]})
            for p in sorted(glob.glob(os.path.join(HERE, "weapons", s + "_*.ogg"))):
                rel_out = "weapons/" + os.path.basename(p)
                me = measure(p)
                if not me:
                    continue
                t = tool.get(rel_out, {})
                rej = None
                if t.get("voiced", 0) > 0.4:
                    rej = "voice-like"
                elif t.get("tonal_run_s", 0) > 0.6:
                    rej = "tonal (music / hum)"
                elif t.get("clip_samples", 0) > 0:
                    rej = "clipped"
                elif me["dur_s"] > max_len + 0.05:
                    rej = "too long"
                elif me["dur_s"] < MIN_LEN.get(sid, 0.1):
                    rej = "too short (a fragment)"
                score = (t.get("score", 50) - 0.15 * max(0.0, me["attack_ms"] - 12)
                         - (25 if rej else 0))
                cands.append(dict(set=s, path=p, rel=os.path.relpath(p, HERE).replace("\\", "/"), tool=t, me=me,
                                  score=round(score, 1), reject=rej))
        if not cands:
            print("NO CANDIDATES", sid)
            continue
        # variations from ONE prompt set (they sound alike), the set with the best top-n mean
        best_set = max(sets, key=lambda s: np.mean(sorted([c["score"] for c in cands if c["set"] == s and
                                                          not c["reject"]], reverse=True)[:nvar] or [-99]))
        chosen = sorted([c for c in cands if c["set"] == best_set and not c["reject"]], key=lambda c: -c["score"])
        chosen = chosen[:nvar]
        if len(chosen) < nvar:
            extra = sorted([c for c in cands if c not in chosen and not c["reject"]], key=lambda c: -c["score"])
            chosen += extra[:nvar - len(chosen)]
        target = refs[ref]["ingame_dba"] + rel
        lvl = float(np.mean([c["me"]["loud_dba"] for c in chosen]))
        vol = 10 ** ((target - lvl) / 20)
        name = sid.split("/")[1]
        for old in glob.glob(os.path.join(GAME_AUDIO, "weapons", f"{name}_[0-9].ogg")):
            os.remove(old)                     # new ids only (none of them is shipped yet): no stale variations
        files = []
        for i, c in enumerate(chosen, 1):
            dst = os.path.join(GAME_AUDIO, "weapons", f"{name}_{i}.ogg")
            if name in ("bison_pump", "hornet_charge", "heron_charge", "knife_throw"):
                shutil.copy2(c["path"], dst)            # multi-part actions keep every clack
            else:
                c["trimmed_s"] = trim_tail(c["path"], dst)
            c["picked_as"] = f"weapons/{name}_{i}.ogg"
            files.append(c["picked_as"])
        picks[sid] = dict(files=files, note=note, reference=refs[ref]["id"], target_rel_db=rel,
                          target_ingame_dba=round(target, 1), files_dba=round(lvl, 1),
                          volume=round(min(vol, 1.0), 2), volume_uncapped=round(vol, 2),
                          from_set=best_set, candidates=cands)
        rows.append((sid, files, round(min(vol, 1.0), 2), rel, refs[ref]["id"], note))
    # suppressed vs unsuppressed, as set
    for s, u in PAIR.items():
        if s in picks:
            base = picks[u]["target_ingame_dba"] if u in picks else refs["mako" if "mako" in u else
                                                                         "warden"]["ingame_dba"]
            picks[s]["under_unsuppressed_db"] = round(base - picks[s]["target_ingame_dba"], 1)
    with open(os.path.join(HERE, "picks.json"), "w") as f:
        json.dump(dict(references=refs, picks={k: {kk: vv for kk, vv in v.items() if kk != "candidates"} |
                                               {"candidates": [{kk: vv for kk, vv in c.items() if kk != "path"}
                                                               for c in v["candidates"]]}
                                               for k, v in picks.items()}), f, indent=1)
    write_html(refs, picks)
    print("\nPICKS (sounds.ron rows to add; volume = the in-game level target)")
    for sid, files, vol, rel, ref, note in rows:
        print(f"  {sid:30s} volume {vol:4.2f}  {rel:+5.1f} dB vs {ref:22s} {files}")


def write_html(refs, picks):
    def esc(s):
        return html.escape(str(s))
    # every player's volume = its in-game gain relative to the loudest, so the page plays at in-game balance
    gains = {}
    for sid, p in picks.items():
        gains[sid] = p["volume"]
    for k, r in refs.items():
        gains["ref:" + k] = r["volume"]
    lv = {}
    for sid, p in picks.items():
        lv[sid] = p["files_dba"] + 20 * math.log10(max(p["volume"], 1e-3))
    for k, r in refs.items():
        lv["ref:" + k] = r["ingame_dba"]
    top = max(lv.values())

    def rel_vol(key, file_dba):
        g = gains[key]
        v = 10 ** ((file_dba + 20 * math.log10(max(g, 1e-3)) - top) / 20)
        return max(0.02, min(1.0, v))
    out = ["""<!doctype html><html lang="en"><head><meta charset="utf-8"><title>H3 Sound Round 5</title>
<meta name="viewport" content="width=device-width,initial-scale=1">
<style>
:root{--bg:#f6f5f1;--fg:#1d1f23;--mut:#666a72;--card:#fff;--line:#dcdad3;--acc:#0f7b6c;--pick:#e3f4ef;--bad:#b4442c}
@media (prefers-color-scheme: dark){:root:not([data-theme="light"]){--bg:#14161a;--fg:#e8e6e1;--mut:#8a8f98;--card:#1d2026;--line:#2e323a;--acc:#5fd3c0;--pick:#16302b;--bad:#e2725b}}
:root[data-theme="dark"]{--bg:#14161a;--fg:#e8e6e1;--mut:#8a8f98;--card:#1d2026;--line:#2e323a;--acc:#5fd3c0;--pick:#16302b;--bad:#e2725b}
*{box-sizing:border-box}body{background:var(--bg);color:var(--fg);font:14px/1.45 system-ui,sans-serif;margin:0 auto;padding:0 16px 80px;max-width:1100px}
h1{font-size:22px;margin:22px 0 4px}h2{margin:28px 0 6px;font-size:17px}p{color:var(--mut);margin:4px 0 10px}
.ship{background:var(--pick);border:1px solid var(--acc);border-radius:10px;padding:10px 12px;margin:8px 0}
.grid{display:grid;grid-template-columns:repeat(auto-fill,minmax(280px,1fr));gap:10px}
.c{background:var(--card);border:1px solid var(--line);border-radius:10px;padding:10px;min-width:0}
.c.picked{border-color:var(--acc);box-shadow:0 0 0 1px var(--acc) inset}.c.rej{opacity:.55}
.m{color:var(--mut);font-size:12px;overflow-wrap:anywhere}audio{width:100%;margin:6px 0 2px}
img{max-width:100%}details summary{cursor:pointer;color:var(--mut);font-size:12px}
table{border-collapse:collapse;font-size:13px;width:100%}td,th{border-bottom:1px solid var(--line);padding:4px 6px;text-align:left}
.tag{font-size:11px;padding:1px 7px;border-radius:9px;background:var(--acc);color:var(--card)}.tag.rej{background:var(--bad)}
</style></head><body>
<h1>Sound round 5: new guns, suppressors, sidearms</h1>
<p>MiniMax H3 (turbo 4-step LoRA) candidates for the Hornet, Bison, Heron, Mastiff and Wren shots, a suppressed shot per
calibre, the Bison's pump and shell insert, the Hornet's and Heron's charging handle and bolt release, plus the
throwing knife. Every player on this page plays at its <b>in-game balance</b> (file level times the proposed
sounds.ron volume, the loudest at 100 %), so you can compare them with the Mako and Warden references by ear.
The picks came from the numbers (loudest 100 ms A-weighted, attack, length, noise, no voice or music): trust your
ears over them, and name any candidate you prefer.</p>
<h2>References (shipped)</h2><div class="grid">"""]
    for k, r in refs.items():
        for f in r["files"][:2]:
            src = os.path.relpath(os.path.join(GAME_AUDIO, f), HERE).replace("\\", "/")
            out.append(f'<div class="c"><b>{esc(r["id"])}</b><div class="m">{esc(f)} · volume {r["volume"]} · '
                       f'{r["file_dba"]} dB(A) file, {r["ingame_dba"]} in game</div>'
                       f'<audio controls preload="none" data-vol="{rel_vol("ref:" + k, r["file_dba"]):.3f}" '
                       f'src="{esc(src)}"></audio></div>')
    out.append("</div>")
    out.append("<h2>Proposed sounds.ron rows</h2><table><tr><th>id</th><th>files</th><th>volume</th>"
               "<th>target</th><th>note</th></tr>")
    for sid, p in picks.items():
        extra = f" ({p['under_unsuppressed_db']} dB under its unsuppressed shot)" if "under_unsuppressed_db" in p \
            else ""
        out.append(f"<tr><td>{esc(sid)}</td><td>{esc(', '.join(p['files']))}</td><td>{p['volume']}</td>"
                   f"<td>{p['target_rel_db']:+.1f} dB vs {esc(p['reference'])}{esc(extra)}</td>"
                   f"<td>{esc(p['note'])}</td></tr>")
    out.append("</table>")
    for sid, p in picks.items():
        out.append(f'<h2 id="{esc(sid)}">{esc(sid)}</h2><p>{esc(p["note"])} · picked from the '
                   f'<b>{esc(p["from_set"])}</b> prompt · proposed volume {p["volume"]}</p>')
        out.append('<div class="ship"><b>Picked (now in game/assets/audio/weapons/)</b><div class="grid">')
        for c in p["candidates"]:
            if c.get("picked_as"):
                src = os.path.relpath(os.path.join(GAME_AUDIO, c["picked_as"]), HERE).replace("\\", "/")
                out.append(f'<div><div class="m">{esc(c["picked_as"])} &larr; {esc(c["rel"])}</div>'
                           f'<audio controls preload="none" data-vol="{rel_vol(sid, c["me"]["loud_dba"]):.3f}" '
                           f'src="{esc(src)}"></audio></div>')
        out.append("</div></div><div class='grid'>")
        for c in sorted(p["candidates"], key=lambda c: -c["score"]):
            cls = "c picked" if c.get("picked_as") else ("c rej" if c["reject"] else "c")
            tag = '<span class="tag">picked</span>' if c.get("picked_as") else \
                (f'<span class="tag rej">{esc(c["reject"])}</span>' if c["reject"] else "")
            me, t = c["me"], c["tool"]
            spec = "_spec/" + c["rel"].replace(".ogg", ".png")
            out.append(f'<div class="{cls}"><div><b>{esc(os.path.basename(c["rel"]))}</b> {tag}</div>'
                       f'<audio controls preload="none" data-vol="{rel_vol(sid, me["loud_dba"]):.3f}" '
                       f'src="{esc(c["rel"])}"></audio><div class="m">score {c["score"]} · {me["dur_s"]} s · '
                       f'{me["loud_dba"]} dB(A) · attack {me["attack_ms"]} ms · centroid {me["centroid_hz"]} Hz · '
                       f'snr {t.get("snr_db", "?")} dB</div><details><summary>waveform</summary>'
                       f'<img loading="lazy" alt="waveform and spectrogram" src="{esc(spec)}"></details></div>')
        out.append("</div>")
    out.append("""<script>
document.querySelectorAll('audio[data-vol]').forEach(a=>{const v=parseFloat(a.dataset.vol);
a.addEventListener('play',()=>{a.volume=isFinite(v)?v:1;document.querySelectorAll('audio').forEach(o=>{if(o!==a)o.pause();});});});
</script></body></html>""")
    with open(os.path.join(HERE, "listen.html"), "w", encoding="utf-8") as f:
        f.write("\n".join(out))
    print("wrote", os.path.join(HERE, "listen.html"))


if __name__ == "__main__":
    main()
