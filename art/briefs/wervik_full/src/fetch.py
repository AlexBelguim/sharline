"""Download one URL to a file and log it. usage: python -I fetch.py <url> <out_path> [log.tsv]

Appends "utc_time  url  out_path  bytes  http_status  content_type" to the log (default: <out dir>/../downloads.tsv).
"""
import datetime
import os
import sys
import time

import requests

url, out = sys.argv[1], sys.argv[2]
log = sys.argv[3] if len(sys.argv) > 3 else os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(out))),
                                                         'downloads.tsv')
os.makedirs(os.path.dirname(os.path.abspath(out)), exist_ok=True)
headers = {'User-Agent': 'valetf-map-research/0.1 (game prototype; one-off reference download)'}
t = time.time()
r = requests.get(url, headers=headers, timeout=300)
with open(out, 'wb') as f:
    f.write(r.content)
ct = r.headers.get('content-type', '')
with open(log, 'a', encoding='utf-8') as f:
    f.write(f"{datetime.datetime.utcnow().isoformat(timespec='seconds')}Z\t{url}\t{out}\t{len(r.content)}\t"
            f"{r.status_code}\t{ct}\n")
print(r.status_code, ct, len(r.content), 'bytes', round(time.time() - t, 1), 's')
if 'xml' in ct or 'json' in ct or 'text' in ct:
    print(r.content[:600].decode('utf-8', 'replace'))
