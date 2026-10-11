"""Krea2 colour raws for the extension's own material families (no LoRA, tileable, 1024 x 1024).

  python assets/maps/showhome_v3/extension/textures/_src/generate_raws.py --out <raw dir> [--only a,b] [--seed-offset 0]

ComfyUI must be running on 127.0.0.1:8188. Take the shared gpu_busy flag around this script (see gpu_job.sh).
The raws give painted colour and mid-scale breakup only; joints, tie holes, cracks, boards, weave and every height
channel are procedural in build_textures.py. Prompts and seeds are logged to <raw dir>/_prompts.json and copied to
PROVENANCE.json next to the built maps.

comfy_gen's --tileable mirror-quilts the image (2 x 2 flips), which reads as a kaleidoscope on stains, cracks and
tarps. Pass --mirror-tile to get that anyway; by default the raw is generated plain and build_textures.py makes it
wrap with a minimum-error quilting cut (texlib.quilt_cut), which keeps every stain and crack unmirrored.
"""
import argparse
import json
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[6]
sys.path.insert(0, str(ROOT / 'tools'))
import comfy_gen as cg  # noqa: E402

STYLE = ('hand-painted stylized game texture, painterly broad brush strokes, Valorant and Overwatch environment art '
         'style, flat even diffuse lighting, no cast shadows, no objects, no borders, no text, no logos')
RAWS = {
    'concrete_fresh': ('uniform top-down close-up surface of a freshly poured smooth concrete slab, pale warm grey, '
                       'soft curved trowel swirl marks, faint float lines, gentle tonal blotches'),
    'concrete_stained': ('uniform top-down close-up surface of an old weathered concrete slab, mid grey, dark water '
                         'stains, faded orange rust drips, dark oil spots, dusty pale patches'),
    'concrete_cracked': ('uniform top-down close-up surface of an old concrete slab with patched repair areas in a '
                         'slightly different grey, chipped spots, grime collected in low areas'),
    'concrete_wall': ('uniform flat front view of a cast concrete wall surface, light cool grey, soft blotchy curing '
                      'stains, faint vertical water streaks, a few small air pockets'),
    'concrete_soffit': ('uniform close-up of a rough dark grey concrete ceiling surface, soot and dust, faint mottled '
                        'cement blotches'),
    'epoxy_floor': ('uniform top-down close-up of a worn underground parking garage floor, grey green epoxy coating '
                    'worn through to bare grey concrete in patches, dark rubber tyre scuffs, small oil drips, dust'),
    'board_formed': ('uniform flat front view of board-formed concrete, imprint of horizontal timber planks with soft '
                     'wood grain, light grey with warm stains'),
    'tarp_blue': ('uniform close-up of crumpled bright cobalt blue woven plastic tarpaulin, fine crosshatch weave, soft '
                  'creases and folds, faded sun-bleached patches, dusty dirt marks'),
    'mud_wet': ('uniform top-down close-up of wet dark brown construction site mud, shallow tyre ruts, glossy wet '
                'patches, small stones pressed in'),
    'dirt_gravel': ('uniform top-down close-up of dry dusty construction site ground, packed light brown dirt mixed '
                    'with scattered grey gravel and small stones'),
    'dirt_dry': ('uniform top-down close-up of dry cracked pale sandy dirt, fine sun cracks, a few small pebbles, '
                 'dusty light ochre'),
    'bark': ('uniform close-up of stylized tree bark, deep vertical furrows and ridges, warm grey brown with a few '
             'lichen spots'),
    'paint_worn': ('uniform top-down close-up of chipped worn white road marking paint on grey concrete, scuffed and '
                   'flaking, small chips showing the concrete underneath'),
    'rubber_black': ('uniform top-down close-up of black recycled rubber surface with fine speckled grain and dust'),
    'brick_wall': ('uniform flat front view of an old red brown brick wall in stretcher bond, bricks in varied warm '
                   'reds, browns and a few dark burnt ones, light grey mortar joints, slightly chipped edges'),
    'paver_stone': ('uniform top-down close-up of a smooth precast concrete paving stone surface, light grey with fine '
                    'speckled aggregate and soft weathered blotches'),
    'stone_cladding': ('uniform flat front view of split-face natural slate stone wall cladding, thin stacked '
                       'horizontal stone strips of varied length and depth, cool grey with beige and rust tones'),
    'soil_rich': ('uniform top-down close-up of dark rich garden soil with small bark mulch chips, a few dry leaves '
                  'and small pebbles'),
    'wood_weathered': ('uniform close-up of weathered warm brown hardwood planks, pronounced wood grain and knots, '
                       'sun-faded silver grey ends, long boards running vertically'),
}
SEEDS = {name: 7101 + 37 * i for i, name in enumerate(RAWS)}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--out', required=True)
    ap.add_argument('--only', default='')
    ap.add_argument('--seed-offset', type=int, default=0)
    ap.add_argument('--mirror-tile', action='store_true')
    a = ap.parse_args()
    out = Path(a.out)
    out.mkdir(parents=True, exist_ok=True)
    only = set(filter(None, a.only.split(',')))
    log_path = out / '_prompts.json'
    log = json.loads(log_path.read_text()) if log_path.exists() else {}
    for name, subject in RAWS.items():
        if only and name not in only:
            continue
        seed = SEEDS[name] + a.seed_offset
        prompt = subject + ', ' + STYLE
        t0 = time.time()
        cg.generate(prompt, str(out / f'{name}.png'), 1024, 1024, seed, 8, tileable=a.mirror_tile)
        log[name] = dict(prompt=prompt, seed=seed, steps=8, size=[1024, 1024], mirror_tile=a.mirror_tile,
                         seamless='texlib.quilt_cut in build_textures.py', lora=None,
                         model='krea2_turbo_fp8_scaled', secs=round(time.time() - t0, 1))
        log_path.write_text(json.dumps(log, indent=2))
        print('RAW', name, seed, log[name]['secs'], flush=True)


if __name__ == '__main__':
    main()
