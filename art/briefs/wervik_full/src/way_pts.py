"""Print the local points of OSM ways (by id) or of named streets. usage: python -I way_pts.py <osm.json> <id|name> ..."""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.stdout.reconfigure(encoding='utf-8')
import numpy as np  # noqa: E402

import osm_load  # noqa: E402

ways, rels, nodes, _ = osm_load.load(sys.argv[1])
for key in sys.argv[2:]:
    for w in ways:
        if str(w['id']) == key or (w['tags'].get('name') == key and 'highway' in w['tags']):
            p = np.round(w['pts']).astype(int)
            print(key, w['id'], w['tags'].get('highway', w['tags'].get('landuse')), [tuple(q) for q in p])
