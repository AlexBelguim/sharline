"""Fetch OSM data (ODbL) for a bounding box from the Overpass API.

usage: python -I fetch_osm.py <out.json> <south> <west> <north> <east>
"""
import json
import sys
import time

import requests

out, s, w, n, e = sys.argv[1], *map(float, sys.argv[2:6])
bbox = f'{s},{w},{n},{e}'
q = f"""
[out:json][timeout:180];
(
  way({bbox});
  relation["type"="multipolygon"]({bbox});
  relation["boundary"="administrative"]["admin_level"="2"]({bbox});
  node["amenity"]({bbox});
  node["railway"]({bbox});
  node["historic"]({bbox});
  node["tourism"]({bbox});
  node["natural"]({bbox});
  node["man_made"]({bbox});
  node["place"]({bbox});
  node["bridge"]({bbox});
);
out body;
>;
out skel qt;
"""
headers = {'User-Agent': 'valetf-map-research/0.1 (game prototype; one-off extract)'}
for url in ['https://overpass-api.de/api/interpreter', 'https://overpass.kumi.systems/api/interpreter']:
    try:
        t = time.time()
        r = requests.post(url, data={'data': q}, headers=headers, timeout=240)
        r.raise_for_status()
        data = r.json()
        with open(out, 'w', encoding='utf-8') as f:
            json.dump(data, f)
        print(url, 'elements', len(data.get('elements', [])), 'bytes', len(r.content), 'secs', round(time.time() - t, 1))
        print('osm3s', data.get('osm3s'))
        break
    except Exception as ex:  # noqa: BLE001
        print('fail', url, ex)
