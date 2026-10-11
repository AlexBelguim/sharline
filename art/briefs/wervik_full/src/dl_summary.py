"""Summarise downloads.tsv logs (paths shown relative to wervik_raw). usage: python -I dl_summary.py <raw_dir>"""
import glob
import os
import sys

sys.stdout.reconfigure(encoding='utf-8')
raw = os.path.abspath(sys.argv[1])
rows = []
for log in glob.glob(os.path.join(raw, '**', 'downloads.tsv'), recursive=True):
    for line in open(log, encoding='utf-8'):
        f = line.rstrip('\n').split('\t')
        if len(f) < 5:
            continue
        p = os.path.abspath(f[2]).replace('\\', '/')
        rel = p.split('wervik_raw/')[-1]
        rows.append((f[0], f[1], rel, int(f[3]), f[4], f[6] if len(f) > 6 else '', f[7] if len(f) > 7 else '',
                     f[8] if len(f) > 8 else ''))
tot = 0
groups = {}
for r in rows:
    tot += r[3]
    g = r[2].split('/')[0]
    groups.setdefault(g, [0, 0])
    groups[g][0] += 1
    groups[g][1] += r[3]
for g, (n, b) in sorted(groups.items()):
    print(f'{g:12s} {n:4d} files {b / 1e6:8.2f} MB')
print(f'TOTAL {len(rows)} requests {tot / 1e6:.2f} MB')
if len(sys.argv) > 2:
    for r in rows:
        print('\t'.join(map(str, r)))
