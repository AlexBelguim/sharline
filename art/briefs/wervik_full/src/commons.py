"""Wikimedia Commons helper.

  python -I commons.py cats <query>                         -> category titles matching a search
  python -I commons.py list <Category:Title> <out.json>     -> files in a category with author/licence metadata
  python -I commons.py get <list.json> <out_dir> <width> <name substrings...|ALL>  -> download thumbnails + log
"""
import datetime
import json
import os
import re
import sys
import time

import requests

API = 'https://commons.wikimedia.org/w/api.php'
H = {'User-Agent': 'ValEtfMapResearch/0.1 (one-off reference board for a hobby game prototype; low volume) '
                   'python-requests/2.32'}


def api(**p):
    p.update(format='json', formatversion=2)
    for _ in range(4):
        r = requests.get(API, params=p, headers=H, timeout=60)
        if r.status_code == 429:
            time.sleep(5)
            continue
        r.raise_for_status()
        return r.json()
    raise RuntimeError('rate limited')


def strip(s):
    return re.sub(r'<[^>]+>', '', s or '').strip()


cmd = sys.argv[1]
if cmd == 'subcats':
    j = api(action='query', list='categorymembers', cmtitle=sys.argv[2], cmtype='subcat', cmlimit=500)
    for s in j['query']['categorymembers']:
        print(s['title'])
elif cmd == 'cats':
    q = ' '.join(sys.argv[2:])
    j = api(action='query', list='search', srnamespace=14, srsearch=q, srlimit=50)
    for s in j['query']['search']:
        print(s['title'])
elif cmd in ('list', 'fsearch'):
    cat, out = sys.argv[2], sys.argv[3]
    files, cont = [], {}
    while True:
        if cmd == 'list':
            gen = dict(generator='categorymembers', gcmtitle=cat, gcmtype='file', gcmlimit=200)
        else:
            gen = dict(generator='search', gsrsearch=cat, gsrnamespace=6, gsrlimit=100)
        j = api(action='query', prop='imageinfo', iiprop='url|extmetadata|size|mime', iiurlwidth=1280, **gen, **cont)
        time.sleep(1.0)
        for p in (j.get('query', {}).get('pages') or []):
            if not p.get('imageinfo'):
                continue
            ii = p['imageinfo'][0]
            em = ii.get('extmetadata', {})
            files.append(dict(title=p['title'], page=ii.get('descriptionurl'), thumb=ii.get('thumburl'),
                              w=ii.get('width'), h=ii.get('height'), mime=ii.get('mime'),
                              author=strip(em.get('Artist', {}).get('value')),
                              licence=strip(em.get('LicenseShortName', {}).get('value')),
                              licence_url=strip(em.get('LicenseUrl', {}).get('value')),
                              date=strip(em.get('DateTimeOriginal', {}).get('value')),
                              desc=strip(em.get('ImageDescription', {}).get('value'))[:200],
                              credit=strip(em.get('Credit', {}).get('value'))[:120],
                              gps=(em.get('GPSLatitude', {}).get('value'), em.get('GPSLongitude', {}).get('value'))))
        if 'continue' in j:
            cont = {k: v for k, v in j['continue'].items()}
        else:
            break
    seen = {}
    for f in files:
        seen.setdefault(f['title'], f)
    files = list(seen.values())
    json.dump(dict(category=cat, files=files), open(out, 'w', encoding='utf-8'), indent=1, ensure_ascii=False)
    for f in files:
        print(f['title'][:90], '|', f['licence'], '|', f['author'][:40], '|', f['date'][:10], '|', f['w'], 'x', f['h'])
elif cmd == 'get':
    lst, out_dir, width = sys.argv[2], sys.argv[3], int(sys.argv[4])
    subs = sys.argv[5:]
    os.makedirs(out_dir, exist_ok=True)
    files = json.load(open(lst, encoding='utf-8'))['files']
    log = os.path.join(os.path.dirname(os.path.abspath(out_dir)), 'downloads.tsv')
    for f in files:
        if 'ALL' not in subs and not any(s.lower() in f['title'].lower() for s in subs):
            continue
        if f['mime'] not in ('image/jpeg', 'image/png'):
            continue
        # upload.wikimedia.org rate-limits this host; the same thumbnails come through thumb.php on commons.
        fname = f['title'].replace('File:', '').replace(' ', '_')
        w = min(width, f['w'] or width)
        thumb = 'https://commons.wikimedia.org/w/thumb.php?' + requests.compat.urlencode(dict(f=fname, w=w))
        name = re.sub(r'[^A-Za-z0-9._-]+', '_', f['title'].replace('File:', ''))[:120]
        if not name.lower().endswith(('.jpg', '.jpeg', '.png')):
            name += '.jpg'
        path = os.path.join(out_dir, name)
        if os.path.exists(path):
            continue
        for wait in (0, 20, 60, 120):
            time.sleep(wait)
            r = requests.get(thumb, headers=H, timeout=120)
            if r.status_code != 429:
                break
            print('429, retry after', r.headers.get('retry-after'), flush=True)
        if r.status_code != 200:
            print('FAILED', r.status_code, name)
            continue
        open(path, 'wb').write(r.content)
        with open(log, 'a', encoding='utf-8') as fo:
            fo.write(f"{datetime.datetime.now(datetime.UTC).isoformat(timespec='seconds')}\t{thumb}\t{path}\t"
                     f"{len(r.content)}\t{r.status_code}\t{r.headers.get('content-type', '')}\t{f['licence']}\t"
                     f"{f['author']}\t{f['page']}\n")
        print('got', name, len(r.content))
        time.sleep(2.0)
