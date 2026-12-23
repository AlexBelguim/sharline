"""The LONG PATIENCE's horn: five detuned reeds, a hull that rings after them, and the land answering. python horn.py out.ogg"""
import subprocess
import sys

import numpy as np

R, LONG = 44100, 8.5
t = np.arange(int(R*LONG))/R
rng = np.random.default_rng(7)
air = np.interp(t, (0, .5, 1.1, 4.4, 5.2), (0, .55, 1, 1, 0))                    # how hard it is blown: it rises into its note, and falls out of it
out = np.zeros_like(t)
for f, a in ((55., 1.), (55.4, .8), (82.6, .7), (110.3, .5), (138.8, .32)):
    fr = f*(.94+.06*np.minimum(1, air*1.15))*(1+.0022*np.sin(2*np.pi*(4.1+f*.004)*t))
    ph = 2*np.pi*np.cumsum(fr)/R
    for k in range(1, 15):                                                       # brighter the harder it is blown
        out += a*np.sin(k*ph+k*f)/k**1.15*air**(1+.22*k)
out += rng.standard_normal(len(t))*.05*air                                       # breath
out = np.tanh(out*.55)
wet = np.zeros_like(out)
for d, g in ((.031, .5), (.047, .42), (.083, .36), (.127, .3), (.61, .26), (.93, .17), (1.42, .11), (2.1, .06)):   # hull, then hills
    n = int(d*R)
    e = np.convolve(out, np.ones(24 if d > .5 else 6)/(24 if d > .5 else 6), 'same')
    wet[n:] += g*e[:-n]
out = out+wet
out *= np.interp(t, (0, LONG-1.2, LONG), (1, 1, 0))
out = (out/np.abs(out).max()*.89*32767).astype('<i2')
subprocess.run(['ffmpeg', '-y', '-loglevel', 'error', '-f', 's16le', '-ar', str(R), '-ac', '1', '-i', '-', '-c:a', 'libvorbis', '-q:a', '5', sys.argv[1]], input=out.tobytes(), check=True)
