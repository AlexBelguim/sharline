"""Krea2 input images for the extension's TRELLIS placeholder vehicles (no LoRA, 1024 x 1024, 8 steps).

  python assets/maps/showhome_v3/extension/_trellis/gen_inputs.py --out-dir <dir> [--only a,b] [--seeds 11,23]

Placeholders only (DIRECTION_LOG 11 and 19): an abandoned hatchback with its boot open, and working plant for the
worksite. Same style suffix as assets/props/vehicles/_trellis/gen_inputs.py. Take the gpu_busy flag around it.
"""
import argparse
import json
import os
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, '..', '..', '..', '..', '..'))
sys.path.insert(0, os.path.join(ROOT, 'tools'))
import comfy_gen as cg  # noqa: E402

STYLE = ('stylized 3D game prop render, single isolated object centered, three-quarter view from slightly above, the '
         'whole object fully in frame with empty margin around it, plain flat light grey studio background, soft even '
         'diffuse lighting, shadowless, hand-painted stylized texture, chunky simplified readable shapes, soft bevelled '
         'edges, clean color blocks, Valorant and Fortnite prop style, clean game asset')
SUBJECTS = {
    'car_boot_open': ('a compact near-future electric city hatchback car seen from the rear three-quarter view, its rear '
                      'tailgate lifted wide open showing a boot packed with bags and cardboard boxes, faded muted clay '
                      'red body paint with dust, dark tinted windows, chunky dark tyres with light grey wheel covers, no '
                      'logos, no text, no number plate.'),
    'excavator': ('a mid-size tracked hydraulic excavator seen from the front three-quarter view, the boom lowered with '
                  'the bucket resting on the ground in front, muted mustard yellow paint, graphite tracks and '
                  'counterweight, dusty mud-streaked lower body, glass cab, no logos, no text.'),
    'site_dumper': ('a small front-tip site dumper seen from the front three-quarter view, an open empty tipping skip at '
                    'the front, muted mustard yellow paint, graphite chassis, four chunky tyres, a folding roll bar, '
                    'dusty, no logos, no text.'),
    'mixer_truck': ('a near-future concrete mixer truck seen from the front three-quarter view, flat-fronted cream cab, '
                    'a large mixing drum painted in muted orange and cream bands, graphite chassis, three axles with '
                    'chunky tyres, a chute folded at the rear, dusty, no logos, no text, no number plate.'),
    'telehandler': ('a compact telescopic handler seen from the front three-quarter view, the telescopic boom lowered with '
                    'pallet forks at the front, muted orange paint, graphite chassis, four large tyres, a small glass '
                    'cab on the left side, dusty, no logos, no text.'),
}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--only', default='')
    ap.add_argument('--seeds', default='11,23')
    ap.add_argument('--out-dir', required=True)
    a = ap.parse_args()
    only = set(filter(None, a.only.split(',')))
    os.makedirs(a.out_dir, exist_ok=True)
    log_path = os.path.join(a.out_dir, '_prompts.json')
    log = json.load(open(log_path)) if os.path.exists(log_path) else {}
    for pid, subject in SUBJECTS.items():
        if only and pid not in only:
            continue
        for seed in [int(s) for s in a.seeds.split(',')]:
            name = f'{pid}_s{seed}'
            prompt = subject + ' ' + STYLE
            t0 = time.time()
            cg.generate(prompt, os.path.join(a.out_dir, name + '.png'), 1024, 1024, seed, 8)
            log[name] = {'prompt': prompt, 'seed': seed, 'secs': round(time.time() - t0, 1), 'lora': None}
            json.dump(log, open(log_path, 'w'), indent=2)
            print('INPUT', name, flush=True)


if __name__ == '__main__':
    main()
