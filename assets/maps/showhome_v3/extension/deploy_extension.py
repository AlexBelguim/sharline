"""Stage the extension (ShowhomeFull) and the props it places into game/assets, leaving the TDM core untouched.

  python assets/maps/showhome_v3/extension/deploy_extension.py

The core's deploy.py stages the core and the extension together; while another session owns the core, this stages
only extension/ files and the extension's props, with the same helpers (deduplicated textures, height maps, ground
contract), and never overwrites a user-owned placements.ron.
"""
import json
import shutil
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
import deploy as D  # noqa: E402

DEST = D.DEST / 'extension'
# Props this extension builds (build_ext_props.py, build_extension.py worksite kit, the cabin stairs, the planter,
# the TRELLIS placeholders): always restaged, so a rebuild reaches the game.
OWN_PROPS = ['site_fence_bay', 'site_fence_bay_rubber', 'site_fence_bay_tarp', 'site_fence_bay_tarp_torn',
             'site_fence_foot', 'site_fence_panel_down', 'brick_pallet', 'brick_pallet_used', 'mortar_tub', 'wheelbarrow',
             'wheelbarrow_tipped', 'cement_mixer', 'formwork_stack', 'site_generator', 'light_tower', 'debris_pile',
             'bbq_kettle_grill', 'patio_set_parasol', 'patio_chair_slatted', 'patio_chair_slatted_tipped', 'washing_line', 'paddling_pool_ring',
             'trampoline_round', 'wheelie_bin_lidded', 'wheelie_bin_lidded_tipped', 'suitcase_roller', 'suitcase_roller_open', 'compost_bin_cone',
             'loose_construction_pipes', 'loose_timber_boards', 'printed_block_offcuts', 'scaffold_bay_netted',
             'scaffold_bay_low', 'site_office', 'site_office_stairs', 'portable_toilet', 'organic_planter_bench',
             'car_boot_open', 'excavator', 'site_dumper', 'mixer_truck', 'telehandler', 'ticket_machine',
             'extinguisher_cabinet', 'site_container', 'site_container_rust',
             'rebar_rack', 'rebar_cage', 'scaffold_bundle', 'rock_cluster', 'rubble_cluster', 'pit_ladder',
             'dewatering_pump', 'kit_tree_oak_b', 'kit_tree_apple', 'kit_tree_birch_b', 'kit_tree_hawthorn',
             'kit_tree_hazel', 'kit_tree_beech', 'closed_home_sage', 'closed_home_clay', 'closed_home_cedar']


def main():
    qa = json.loads((HERE / 'QA.json').read_text(encoding='utf8'))
    assert qa['passed'], 'Extension QA must pass before deploy'
    D.stage_glb(HERE / 'extension.glb', DEST / 'extension.glb')
    D.stage_extension_ground(HERE, DEST)
    for name in ('collision.json', 'foliage.json', 'report.json', 'QA.json', 'serialized_QA.json', 'parking_report.json',
                 'stairs_route.json', 'NOTES.md', 'manifest.json'):
        if (HERE / name).exists():
            shutil.copy2(HERE / name, DEST / name)
    shutil.copy2(HERE / 'placements.generated.json', DEST / 'placements.reference.json')
    shutil.copy2(HERE / 'placements.proposed.ron', DEST / 'placements.proposed.ron')
    if not (DEST / 'placements.ron').exists():
        shutil.copy2(HERE / 'placements.proposed.ron', DEST / 'placements.ron')
    # Props the extension places that the game lacks, plus the ones this extension builds or rebuilt, staged with
    # their LOD, collision and metadata; the game catalog is merged by id. Other sessions' props are left alone.
    ids = sorted({r['prop_id'] for r in json.loads((HERE / 'placements.generated.json').read_text())['instances']})
    source = {r['id']: r for r in json.loads((D.ROOT / 'assets/props/catalog.json').read_text())['props']}
    game = {r['id'] for r in json.loads((D.ASSETS / 'props/catalog.json').read_text())['props']}
    sys.path.insert(0, str(HERE))
    own = set(OWN_PROPS)
    # Every prop this extension builds is staged even when nothing places it yet, so the two catalogs match.
    chosen = [source[i] for i in sorted(set(ids) | own) if i in source and (i not in game or i in own)]
    for r in chosen:
        for key in ('glb', 'lod1'):
            D.stage_glb(D.ROOT / 'assets' / r[key], D.ASSETS / r[key])
        p = D.ROOT / 'assets' / r['collision']
        target = D.ASSETS / r['collision']
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(p, target)
        shutil.copy2(p.parent / 'metadata.json', target.parent / 'metadata.json')
    catpath = D.ASSETS / 'props/catalog.json'
    current = json.loads(catpath.read_text())
    order = [r['id'] for r in current['props']]
    byid = {r['id']: r for r in current['props']}
    byid.update({r['id']: r for r in chosen})
    current['props'] = [byid[i] for i in order] + [r for r in chosen if r['id'] not in order]
    catpath.write_text(json.dumps(current, indent=2) + '\n', encoding='utf8')
    # Derived albedo variants (the even basement lanes) take their TEXTURE STYLE VIBRANT copy from their parent's.
    sys.path.insert(0, str(HERE / 'textures/_src'))
    import derive_variants
    print('VIBRANT COPIES', derive_variants.stage_vibrant(D.ASSETS / 'maps'))
    print('STAGED extension and', len(chosen), 'props; user placements preserved')


if __name__ == '__main__':
    main()
