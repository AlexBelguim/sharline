"""Fetch several GRB WFS layers. usage: python -I fetch_grb_all.py <raw_dir> <x0,y0,x1,y1> LAYER [LAYER ...]"""
import os
import subprocess
import sys

raw, bbox, layers = sys.argv[1], sys.argv[2], sys.argv[3:]
here = os.path.dirname(os.path.abspath(__file__))
for lay in layers:
    out = os.path.join(raw, 'grb', lay.split(':')[-1] + '.geojson')
    subprocess.run([sys.executable, '-I', os.path.join(here, 'fetch_wfs.py'), 'https://geo.api.vlaanderen.be/GRB/wfs',
                    lay, bbox, out, os.path.join(raw, 'downloads.tsv')], check=False)
