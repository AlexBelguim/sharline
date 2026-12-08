#!/usr/bin/env python3
"""Sounds for the new guns (design/systems/NEW_GUNS.md) into game/assets/audio/weapons/.

- LF-3 Lanternfish (energy beam), synthesised placeholders until MiniMax H3 picks replace them:
  `lanternfish_shot_<n>` one beam pulse (20 a second: the pulses run together into the beam's buzz),
  `lanternfish_tail_<n>` its distant layer, `lanternfish_overheat` the overheat (a falling whine over a hiss, the vents
  opening) and `lanternfish_vent` the vent ending (a rising two-note chime: the beam is ready).
- WR-8 Walrus (heavy pump): its shot and tail are the Bison's H3 recordings played 12 % lower and a little louder
  (`walrus_shot_<n>`, `walrus_tail_<n>`); it shares the Bison's pump and shell sounds.

Needs numpy and ffmpeg (libvorbis) on PATH. Only missing files are written; --force rewrites them.

    python game/tools/make_new_gun_sounds.py [--force]
"""

import os
import subprocess
import sys
import tempfile

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import make_placeholder_sounds as P  # noqa: E402

OUT = os.path.join(P.OUT, "weapons")


def saw(freq, seconds, sr=P.SR):
    t = np.arange(P.n_of(seconds, sr)) / sr
    return 2.0 * ((t * freq) % 1.0) - 1.0


def beam_pulse(i):
    """One 0.07 s pulse: a buzzy saw an octave stack with a glassy crackle on top; the next pulse comes 0.05 s later,
    so the tails overlap into a steady beam."""
    total = 0.07
    n = P.n_of(total)
    r = P.rng(900 + i)
    f = 176.0 * r.uniform(0.98, 1.02)
    x = 0.6 * saw(f, total) + 0.35 * saw(f * 2.01, total) + 0.2 * P.sine(f * 4.0, total)
    x = P.band(x, 120, 5200)
    x += 0.35 * P.band(P.noise(total, 910 + i), 3500, 11000) * P.periodic_lfo(n, 9, 0.8)
    x *= P.env(n, 0.002, 0.045, hold=0.012)
    return P.norm(P.fade(x, 0.001, 0.008), -6)


def beam_tail(i):
    """Far off: the buzz low-passed, a soft electric snap."""
    total = 0.5
    x = P.lowpass(np.concatenate([beam_pulse(i), np.zeros(P.n_of(total - 0.07) + 1)])[: P.n_of(total)], 900)
    x += 0.4 * P.burst(total, 920 + i, 60, 600, 0.01, 0.18)
    return P.norm(P.fade(x, 0.0, 0.1), -10)


def overheat():
    total = 0.9
    n = P.n_of(total)
    whine = P.chirp(2400, 700, total) * P.env(n, 0.005, 0.5)
    hiss = P.band(P.noise(total, 930), 2500, 12000) * P.env(n, 0.04, 0.55, hold=0.1)
    clunk = P.thump(110, total, 0.05)
    return P.norm(P.fade(0.6 * whine + 0.7 * hiss + 0.6 * clunk), -5)


def vented():
    total = 0.35
    a = P.sine(990, 0.16) * P.env(P.n_of(0.16), 0.002, 0.08)
    b = P.sine(1480, 0.2) * P.env(P.n_of(0.2), 0.002, 0.1)
    x = P.at(total, 0.0, a) + P.at(total, 0.11, b)
    return P.norm(P.fade(x), -9)


def write_synth(name, x, how, tmp, force):
    path = os.path.join(OUT, name + ".ogg")
    if os.path.exists(path) and not force:
        return
    P.write_ogg(path, x.astype(np.float64), P.SR, 3, how, tmp)
    print(f"{name}.ogg  {len(x) / P.SR:5.2f} s")


def pitched(src, dst, force, rate=0.88, gain=1.12):
    """The Walrus: a Bison recording lower (slower) and a touch louder."""
    if os.path.exists(dst) and not force:
        return
    cmd = ["ffmpeg", "-y", "-loglevel", "error", "-i", src, "-map_metadata", "-1", "-fflags", "+bitexact",
           "-flags:a", "+bitexact", "-af", f"asetrate=44100*{rate},aresample=44100,volume={gain}", "-ac", "1",
           "-c:a", "libvorbis", "-q:a", "4", dst]
    subprocess.run(cmd, check=True)
    print(os.path.basename(dst))


def main():
    force = "--force" in sys.argv[1:]
    how = P.encoder()
    with tempfile.TemporaryDirectory() as tmp:
        for i in range(1, 4):
            write_synth(f"lanternfish_shot_{i}", beam_pulse(i), how, tmp, force)
            write_synth(f"lanternfish_tail_{i}", beam_tail(i), how, tmp, force)
        write_synth("lanternfish_overheat", overheat(), how, tmp, force)
        write_synth("lanternfish_vent", vented(), how, tmp, force)
    for i in range(1, 4):
        pitched(os.path.join(OUT, f"bison_shot_{i}.ogg"), os.path.join(OUT, f"walrus_shot_{i}.ogg"), force)
        pitched(os.path.join(OUT, f"bison_tail_{i}.ogg"), os.path.join(OUT, f"walrus_tail_{i}.ogg"), force)


if __name__ == "__main__":
    main()
