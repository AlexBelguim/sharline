"""Krea2 Turbo painted colour sources for the Wervik town material families (no LoRA, plain text-to-image).

  bash assets/maps/wervik/kit/_src/gpu_batch.sh <batch>        # claims the shared gpu_busy flag, then runs:
  python assets/maps/wervik/kit/_src/generate_raws.py --batch roads|facades|roofs [--only a,b] [--force]

ComfyUI must be running on 127.0.0.1:8188 (never 8199). Only missing raws are generated unless --force.
Each batch is about ten images, because other agents share the GPU.

The raws give painted colour and broad paint character only, exactly as in the Showhome v3 families
(assets/maps/showhome/textures/v2/_src/build_v3_families.py): every joint, sett, brick, tile, slat, board, crack and
every height channel is procedural in build_materials.py. Prompts describe generic Flemish / Belgian town materials;
no photographs, no real products, no brands. Seeds and prompts are logged to raw/KREA_PROVENANCE.json.
"""
import argparse
import json
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[4]
RAW = HERE / 'raw'

# The exact style clause of the Showhome v3 families, so the town sits next to Showhome without a style jump.
STYLE = ('hand-painted stylized game texture in the style of Overwatch and Valorant, broad confident painterly '
         'brush strokes, clean simple shapes, soft hand-painted colour variation, flat even lighting, no shadows, '
         'top-down orthographic view filling the whole frame, no borders, no objects, no text')
ONE = 'one continuous surface with no joints, no gaps and no lines, '
WOOD = 'one continuous wide wooden surface with no gaps and no planks edges, '

BATCHES = {
    'roads': {
        'asphalt_town': (410101, 'Uniform close-up of old town street asphalt, worn warm grey with a faint blue violet '
                         'cast, visible stylized rounded aggregate chips in pale grey and dark charcoal, soft darker '
                         'oil blotches, slightly polished worn smooth areas, ' + STYLE),
        'asphalt_patch': (410111, 'Uniform close-up of a newer dark charcoal asphalt repair, dense dark tar surface with '
                          'fine dark aggregate and a few lighter grey chips, faint dusty patches, ' + STYLE),
        'sett_stone': (410123, 'Extreme close-up of the flat face of one large porphyry stone, the stone surface fills '
                       'the entire frame edge to edge, ' + ONE + 'cool blue grey with purple brown and rusty ochre '
                       'tints, soft crystalline speckles, a few darker worn polished areas, ' + STYLE),
        'clay_paver': (410133, 'Extreme close-up of the flat face of one fired clay brick, the clay surface fills the '
                       'entire frame edge to edge, ' + ONE + 'warm red brown and dark purple brown tones with orange '
                       'and dusty patches, slightly sandy texture, ' + STYLE),
        'concrete_paver': (410141, 'Uniform close-up of a smooth grey precast concrete surface, ' + ONE + 'cool light '
                           'grey with soft darker blotches, faint fine speckles and pale dusty areas, ' + STYLE),
        'granite': (410151, 'Uniform close-up of flamed grey granite stone, ' + ONE + 'salt and pepper speckles in light '
                    'grey, charcoal and faint pink, soft worn patches, ' + STYLE),
        'bluestone': (410161, 'Uniform close-up of dark blue grey limestone, ' + ONE + 'fine pale fossil flecks, faint '
                      'parallel chisel marks, soft lighter weathered blotches, ' + STYLE),
        'market_stone': (410173, 'Extreme close-up of the flat face of one large worn sandstone slab, the stone surface '
                         'fills the entire frame edge to edge, ' + ONE + 'warm beige grey and soft ochre tones, smooth '
                         'foot-worn surface with soft darker blotches and faint pale dust, ' + STYLE),
        'moss': (410181, 'Uniform close-up of a dense mat of soft green moss with tiny clover and small weed leaves, '
                 'fresh green and olive tones with a few yellow green highlights, ' + STYLE),
        'road_paint': (410191, 'Uniform close-up of thick white road marking paint, ' + ONE + 'creamy white with soft '
                       'grey grime blotches, tiny chips and faint tyre smudges, ' + STYLE),
    },
    'facades': {
        'brick_red': (420103, 'Extreme close-up of the flat face of one fired clay brick, the clay surface fills the '
                      'entire frame edge to edge, ' + ONE + 'warm red brown with orange, deep purple brown and soft '
                      'sooty patches, sandy rough texture, ' + STYLE),
        'brick_yellow': (420113, 'Extreme close-up of the flat face of one pale yellow fired clay brick, the clay '
                         'surface fills the entire frame edge to edge, ' + ONE + 'buff sandy yellow ochre with soft '
                         'cream, light grey and faint orange patches, sandy rough texture, ' + STYLE),
        'limewash': (420121, 'Uniform close-up of old white lime wash paint on a rough wall, ' + ONE + 'chalky off-white '
                     'with soft cream and pale grey patches, thin worn areas, ' + STYLE),
        'render': (420131, 'Uniform close-up of a smooth old cement render wall, ' + ONE + 'soft warm cream off-white, '
                   'faint trowel marks, gentle blotches and faint grey dirt, ' + STYLE),
        'plaster_weathered': (420141, 'Uniform close-up of a weathered old plaster wall, ' + ONE + 'cream and pale ochre '
                              'with grey rain stains and darker damp patches, ' + STYLE),
        'paint_green': (420151, 'Uniform close-up of old painted timber, ' + WOOD + 'deep bottle green paint, faded and '
                        'chalky in places, worn to grey wood at a few spots, wood grain running vertically from top to '
                        'bottom, ' + STYLE),
        'paint_oxblood': (420161, 'Uniform close-up of old painted timber, ' + WOOD + 'deep oxblood red paint, faded and '
                          'chalky in places, worn to grey wood at a few spots, wood grain running vertically from top '
                          'to bottom, ' + STYLE),
        'paint_cream': (420171, 'Uniform close-up of old painted timber, ' + WOOD + 'cream white paint, faded and slightly '
                        'dirty, cracked along the grain in places, wood grain running vertically from top to bottom, '
                        + STYLE),
        'boards_weathered': (420181, 'Uniform close-up of weathered rough sawn timber, ' + WOOD + 'sun-bleached silver '
                             'grey and warm brown, rough grain running vertically from top to bottom, dark rain stains, '
                             + STYLE),
        'plinth_stone': (420193, 'Extreme close-up of the flat dressed face of one grey sandstone block, the stone '
                         'surface fills the entire frame edge to edge, ' + ONE + 'warm grey with ochre and faint '
                         'greenish tints, soft chisel marks, ' + STYLE),
    },
    'roofs': {
        'pantile_clay': (430103, 'Extreme close-up of the face of one weathered red clay roof tile, the clay surface '
                         'fills the entire frame edge to edge, ' + ONE + 'warm orange red and brown terracotta with '
                         'darker burnt patches and faint pale lime bloom, ' + STYLE),
        'slate_dark': (430111, 'Uniform close-up of natural roof slate, ' + ONE + 'dark blue grey black slate with faint '
                       'cleft ridges and subtle purple and grey tones, ' + STYLE),
        'zinc': (430121, 'Uniform close-up of weathered grey zinc sheet metal, ' + ONE + 'matte blue grey patina with soft '
                 'white oxidation streaks and blotches, ' + STYLE),
        'shutter_paint': (430131, 'Uniform close-up of old painted steel sheet, ' + ONE + 'faded grey green paint with '
                          'orange brown rust patches and runs, chipped paint, ' + STYLE),
        'rust': (430141, 'Uniform close-up of rusted steel, ' + ONE + 'rich orange brown and dark brown rust with soft '
                 'flaking paint remnants, ' + STYLE),
        'roof_moss': (430151, 'Uniform close-up of thick cushions of green roof moss, rounded soft clumps, olive and '
                      'bright yellow green with darker gaps, ' + STYLE),
        'soot': (430161, 'Uniform close-up of soot and dirt stains on an old pale wall, ' + ONE + 'soft grey black '
                 'streaks running from top to bottom and smudges, ' + STYLE),
        'algae': (430171, 'Uniform close-up of green algae and damp stains on an old pale wall, ' + ONE + 'soft green, '
                  'olive and dark grey blotches, ' + STYLE),
        'awning_canvas': (430181, 'Uniform close-up of faded striped canvas awning fabric, wide vertical stripes in '
                          'faded dark green and cream, fine woven texture, sun-bleached and stained, ' + STYLE),
    },
}
ALL = {k: v for b in BATCHES.values() for k, v in b.items()}
# Re-prompted after the first pass drew their own joints (kept as one small batch so the GPU is shared fairly).
BATCHES['fix'] = {k: ALL[k] for k in ('sett_stone', 'clay_paver', 'market_stone', 'brick_red', 'brick_yellow',
                                      'plinth_stone', 'pantile_clay')}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--batch', choices=list(BATCHES))
    ap.add_argument('--only', default='')
    ap.add_argument('--force', action='store_true')
    a = ap.parse_args()
    sys.path.insert(0, str(ROOT / 'tools'))
    import comfy_gen
    RAW.mkdir(parents=True, exist_ok=True)
    jobs = dict(BATCHES[a.batch]) if a.batch else dict(ALL)
    only = set(filter(None, a.only.split(',')))
    if only:
        jobs = {k: v for k, v in jobs.items() if k in only}
    prov_path = RAW / 'KREA_PROVENANCE.json'
    prov = json.loads(prov_path.read_text(encoding='utf-8')) if prov_path.exists() else {}
    for name, (seed, prompt) in jobs.items():
        out = RAW / f'{name}.png'
        if out.exists() and not a.force:
            continue
        t0 = time.time()
        comfy_gen.generate(prompt, str(out), 1024, 1024, seed, 8, tileable=False)
        prov[name] = dict(seed=seed, prompt=prompt, model='krea2_turbo_fp8_scaled.safetensors', steps=8, cfg=1.0,
                          sampler='euler/simple', loras=[], workflow='tools/comfy_gen.py text-to-image',
                          seamless='made periodic in build_materials.py (variance-preserving cross-fade)',
                          output=f'raw/{name}.png', secs=round(time.time() - t0, 1))
        prov_path.write_text(json.dumps(prov, indent=2) + '\n', encoding='utf-8')
        print('RAW', name, seed, prov[name]['secs'], flush=True)


if __name__ == '__main__':
    main()
