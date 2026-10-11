"""Page a WFS 2.0 GetFeature (GeoJSON, EPSG:31370) into one FeatureCollection file.

usage: python -I fetch_wfs.py <base_url> <typeName> <x0,y0,x1,y1 (L72)> <out.geojson> <log.tsv>
"""
import datetime
import json
import sys
import time

import requests

base, typ, bbox, out, log = sys.argv[1:6]
headers = {'User-Agent': 'valetf-map-research/0.1 (game prototype; one-off reference download)'}
feats, start, total_bytes, page = [], 0, 0, 1000
t0 = time.time()
while True:
    params = dict(service='WFS', version='2.0.0', request='GetFeature', typeNames=typ, outputFormat='application/json',
                  srsName='EPSG:31370', bbox=f'{bbox},urn:ogc:def:crs:EPSG::31370', count=page, startIndex=start)
    r = requests.get(base, params=params, headers=headers, timeout=300)
    r.raise_for_status()
    total_bytes += len(r.content)
    fc = r.json()
    got = fc.get('features', [])
    feats += got
    if len(got) < page:
        break
    start += page
with open(out, 'w', encoding='utf-8') as f:
    json.dump(dict(type='FeatureCollection', name=typ, features=feats), f)
with open(log, 'a', encoding='utf-8') as f:
    f.write(f"{datetime.datetime.now(datetime.UTC).isoformat(timespec='seconds')}\t{base}?typeNames={typ}&bbox={bbox}"
            f"&outputFormat=application/json&srsName=EPSG:31370 (paged)\t{out}\t{total_bytes}\t200\tapplication/json\n")
print(typ, len(feats), 'features', total_bytes, 'bytes', round(time.time() - t0, 1), 's')
if feats:
    print('props:', list(feats[0].get('properties', {}).items())[:30])
