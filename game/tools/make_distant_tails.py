#!/usr/bin/env python3
"""Make each gun's distant tail from its own shot: game/assets/audio/weapons/<gun>_tail_<n>.ogg.

A gunshot heard from far away (sounds.ron `far`: past ~45 m the tail fades in as the shot fades out) is the same
shot with the highs gone, echoes off far walls and a low roll. Made from each gun's own shot file, a far SMG still
sounds lighter than a far bolt rifle. Each tail is as loud as its shot (the loudest 30 ms match), so the
crossfade keeps the level.

Every file sounds.ron lists as `weapons/<gun>_tail_<n>.ogg` is made from `weapons/<gun>_shot_<n>.ogg`. Re-run this
when a shot file changes (a real sound dropped in):

    python game/tools/make_distant_tails.py            # every tail
    python game/tools/make_distant_tails.py warden     # the guns whose name starts with this

It needs numpy and ffmpeg (libvorbis) on PATH, like make_placeholder_sounds.py, whose helpers it uses. The output
is deterministic (fixed seeds, bit-exact encoding).
"""

import os
import re
import subprocess
import sys
import tempfile
import zlib

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from make_placeholder_sounds import OUT, SR, at, encoder, env, fade, highpass, lowpass, n_of, write_ogg  # noqa: E402


def load(path, sr=SR):
    """A sound file as mono float samples at `sr`."""
    cmd = ["ffmpeg", "-v", "error", "-i", path, "-f", "f32le", "-ac", "1", "-ar", str(sr), "-"]
    raw = subprocess.run(cmd, capture_output=True, check=True).stdout
    return np.frombuffer(raw, dtype=np.float32).astype(np.float64)


def loud30(x, sr=SR):
    """The loudest 30 ms (RMS)."""
    w = n_of(0.03, sr)
    if len(x) <= w:
        return float(np.sqrt(np.mean(x**2)))
    c = np.concatenate([[0.0], np.cumsum(x**2)])
    return float(np.sqrt(np.max(c[w:] - c[:-w]) / w))


def convolve(a, b):
    n = len(a) + len(b) - 1
    size = 1 << (n - 1).bit_length()
    return np.fft.irfft(np.fft.rfft(a, size) * np.fft.rfft(b, size), size)[:n]


def tail(x, seed, sr=SR):
    """The shot `x` as heard from far away."""
    r = np.random.default_rng(seed)
    # 1. The shot from far: air took its highs, its crack is rounded off.
    d = highpass(lowpass(x, 1700, sr), 70, sr)
    total = len(x) / sr + 1.4
    out = at(total, 0.0, d, sr)
    # 2. Echoes off far walls: later and darker copies.
    for delay, gain, hi in ((0.13, 0.55, 1200), (0.31, 0.38, 950), (0.58, 0.24, 750)):
        out += gain * at(total, delay * r.uniform(0.9, 1.1), lowpass(d, hi, sr), sr)
    # 3. A low roll: the shot smeared over a second.
    ir = lowpass(r.standard_normal(n_of(1.1, sr)), 900, sr) * env(n_of(1.1, sr), 0.02, 0.32, sr)
    roll = convolve(d, ir)[: len(out)]
    roll = np.pad(roll, (0, len(out) - len(roll)))
    roll *= 0.5 * np.sqrt(np.mean(d**2)) / (np.sqrt(np.mean(roll**2)) + 1e-12)
    out = fade(out + roll, 0.0, 0.3, sr)
    # 4. As loud as the shot.
    out *= loud30(x, sr) / (loud30(out, sr) + 1e-12)
    peak = np.max(np.abs(out))
    if peak > 0.98:
        out *= 0.98 / peak
    return out


def main():
    only = sys.argv[1] if len(sys.argv) > 1 else ""
    listed = open(os.path.join(OUT, "..", "data", "sounds.ron"), encoding="utf-8").read()
    names = sorted(set(re.findall(r'"weapons/(\w+)_tail_(\d+)\.ogg"', listed)))
    how = encoder()
    with tempfile.TemporaryDirectory() as tmp:
        for gun, n in names:
            if not gun.startswith(only):
                continue
            src = os.path.join(OUT, "weapons", f"{gun}_shot_{n}.ogg")
            dst = os.path.join(OUT, "weapons", f"{gun}_tail_{n}.ogg")
            x = load(src)
            y = tail(x, zlib.crc32(f"{gun}_{n}".encode()))
            write_ogg(dst, y, SR, 3, how, tmp)
            print(f"weapons/{gun}_tail_{n}.ogg  {len(y) / SR:5.2f} s  {os.path.getsize(dst) / 1024:6.1f} KiB "
                  f"(loudest 30 ms {20 * np.log10(loud30(y)):.1f} dBFS, the shot's {20 * np.log10(loud30(x)):.1f})")


if __name__ == "__main__":
    main()
