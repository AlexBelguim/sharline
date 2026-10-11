"""DTM/DSM profile along a line. usage: python -I profile.py <work> x0 y0 x1 y1 step"""
import json
import os
import sys

import numpy as np

work = sys.argv[1]
x0, y0, x1, y1, st = map(float, sys.argv[2:7])
G = json.load(open(os.path.join(work, 'grid.json')))
dtm = np.load(os.path.join(work, 'local_dtm.npy'))
dsm = np.load(os.path.join(work, 'local_dsm.npy'))
L = np.hypot(x1 - x0, y1 - y0)
for t in np.arange(0, L + 0.01, st):
    x, y = x0 + (x1 - x0) * t / L, y0 + (y1 - y0) * t / L
    j, i = int(x - G['x0']), int(G['y1'] - y)
    print(f'{t:6.0f} ({x:7.1f},{y:7.1f})  dtm {dtm[i, j]:6.2f}  dsm {dsm[i, j]:6.2f}')
