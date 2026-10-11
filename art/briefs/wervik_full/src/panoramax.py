"""Panoramax helper.
  python -I panoramax.py list <search.json>                     -> items: id, local xy, heading, date, licence, producer
  python -I panoramax.py get <search.json> <out_dir> id [id ...] -> download the 'sd' (or 'thumb') asset of each item + log
"""
import datetime
import json
import os
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.stdout.reconfigure(encoding='utf-8')
import requests  # noqa: E402

import geo  # noqa: E402

H = {'User-Agent': 'ValEtfMapResearch/0.1 (one-off reference board for a hobby game prototype; low volume)'}
cmd, src = sys.argv[1], sys.argv[2]
if cmd == 'near':
    # python -I panoramax.py near <out.json> x y r  -> search a small bbox around a local point
    x, y, r = map(float, sys.argv[3:6])
    la0, lo0 = geo.xy_to_ll(x - r, y - r)
    la1, lo1 = geo.xy_to_ll(x + r, y + r)
    url = f'https://api.panoramax.xyz/api/search?bbox={float(lo0):.6f},{float(la0):.6f},{float(lo1):.6f},{float(la1):.6f}&limit=60'
    rr = requests.get(url, headers=H, timeout=60)
    open(src, 'wb').write(rr.content)
    log = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(src))), 'downloads.tsv')
    with open(log, 'a', encoding='utf-8') as fo:
        fo.write(f"{datetime.datetime.now(datetime.UTC).isoformat(timespec='seconds')}\t{url}\t{src}\t{len(rr.content)}\t"
                 f"{rr.status_code}\t{rr.headers.get('content-type', '')}\n")
    cmd = 'list'
fc = json.load(open(src, encoding='utf-8'))
items = {f['id']: f for f in fc['features']}


def info(f):
    lon, lat = f['geometry']['coordinates'][:2]
    x, y = geo.ll_to_xy(lat, lon)
    p = f.get('properties', {})
    lic = next((l.get('title', '') for l in f.get('links', []) if l.get('rel') == 'license'), p.get('license'))
    prov = f.get('providers') or p.get('providers') or []
    who = ', '.join(pr.get('name', '') for pr in prov) if isinstance(prov, list) else str(prov)
    return dict(x=float(x), y=float(y), heading=p.get('view:azimuth'), date=p.get('datetime'), licence=lic,
                producer=who, assets={k: v.get('href') for k, v in f.get('assets', {}).items()},
                type=p.get('pers:interior_orientation', {}).get('field_of_view'))


if cmd == 'list':
    for i, f in items.items():
        d = info(f)
        print(f"{i} ({d['x']:7.1f},{d['y']:7.1f}) az {d['heading']} {str(d['date'])[:10]} fov {d['type']} | {d['licence']} | {d['producer']} | {list(d['assets'])}")
elif cmd == 'get':
    out = sys.argv[3]
    os.makedirs(out, exist_ok=True)
    log = os.path.join(os.path.dirname(os.path.abspath(out)), 'downloads.tsv')
    for i in sys.argv[4:]:
        d = info(items[i])
        url = d['assets'].get('sd') or d['assets'].get('thumb')
        r = requests.get(url, headers=H, timeout=120)
        path = os.path.join(out, f'panoramax_{i}.jpg')
        open(path, 'wb').write(r.content)
        with open(log, 'a', encoding='utf-8') as fo:
            fo.write(f"{datetime.datetime.now(datetime.UTC).isoformat(timespec='seconds')}\t{url}\t{path}\t{len(r.content)}\t"
                     f"{r.status_code}\t{r.headers.get('content-type', '')}\t{d['licence']}\t{d['producer']}\t"
                     f"https://api.panoramax.xyz/#focus=pic&pic={i}\n")
        print('got', i, r.status_code, len(r.content), d['licence'], d['producer'])
        time.sleep(0.5)
