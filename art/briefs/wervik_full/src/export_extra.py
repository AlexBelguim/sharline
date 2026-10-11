"""Write the landmark points, the study-area outline and the cut bands as GeoJSON (local frame + WGS84 in properties).

usage: python -I export_extra.py <data_dir> <game_dir>
"""
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np  # noqa: E402

import compress as CP  # noqa: E402
import geo  # noqa: E402
import layout_real as LR  # noqa: E402

data, game = sys.argv[1:3]
NAMES = {
    'town_hall': 'Stadhuis (town hall), Sint-Maartensplein 16',
    'town_hall_facade_mid': 'Town hall front on the square (middle)',
    'sint_maartensplein': 'Sint-Maartensplein (the town-hall square)',
    'church': 'Sint-Medarduskerk (nave centroid)', 'church_tower': 'Sint-Medarduskerk west tower',
    'bridge_north': 'Road bridge, north end', 'bridge_south': 'Road bridge, south end (France)',
    'bridge_mid': 'Road bridge (Brug van Wervik), mid-span', 'station': 'Wervik station building',
    'platforms': 'Station platforms', 'steenakker': 'Steenakker (the big square)',
    'tobacco_museum': 'Nationaal Tabaksmuseum', 'windmill': 'Briekenmolen (tower mill)',
    'museum_footbridge': 'Footbridge from the museum quay to De Balokken',
    'balokkenbrug': 'Balokkenbrug (high footbridge, west)', 'old_arm_footbridge': 'Footbridge over the old Leie arm',
    'marina': 'Passantenhaven De Balokken (marina, old-arm mouth)', 'bird_hide': 'Bird hide (Kijkhut)',
    'park_cemetery': 'Parkbegraafplaats (west cemetery)', 'old_cemetery': 'Oude Stedelijke Begraafplaats',
    'lege_kruise': 'Lege Kruise roundabout', 'building_site_field': 'Bare building plot by the river (2025)',
    'vrijdagmarkt': 'Vrijdagmarkt (church bridgehead)', 'wervicq_sud_church': 'Wervicq-Sud church tower (France)',
    'wervicq_chimney': 'Tall chimney in Wervicq-Sud (France), 86 m in the DSM',
}
st = json.load(open(os.path.join(game, 'stats.json')))
feats = []
for k, (x, y) in LR.LANDMARKS.items():
    lat, lon = geo.xy_to_ll(x, y)
    feats.append(dict(type='Feature', geometry=dict(type='Point', coordinates=[x, y]),
                      properties=dict(id=k, name=NAMES.get(k, k), lat=round(float(lat), 6), lon=round(float(lon), 6),
                                      game_xy=st['landmarks_game'][k])))
fr = dict(desc='local metres: x east, y north, origin = Wervik town hall centroid', origin_lat=geo.LAT0,
          origin_lon=geo.LON0)
json.dump(dict(type='FeatureCollection', name='landmarks', frame=fr, features=feats),
          open(os.path.join(data, 'landmarks.geojson'), 'w', encoding='utf-8'), indent=1, ensure_ascii=False)
study = LR.STUDY.tolist() + [LR.STUDY[0].tolist()]
bands = []
for b in st['bands']:
    a, n, c = np.array(st['axis']['a']), np.array(st['axis']['n']), np.array(st['axis']['c'])
    poly = [c + a * b['u1'] + n * -800, c + a * b['u2'] + n * -800, c + a * b['u2'] + n * 800, c + a * b['u1'] + n * 800]
    poly = [list(np.round(p, 1)) for p in poly] + [list(np.round(poly[0], 1))]
    bands.append(dict(type='Feature', geometry=dict(type='Polygon', coordinates=[poly]),
                      properties=dict(kind='cut_band', u1=b['u1'], u2=b['u2'], width_m=b['width'], what=b['what'])))
json.dump(dict(type='FeatureCollection', name='areas', frame=fr, axis=st['axis'], features=[
    dict(type='Feature', geometry=dict(type='Polygon', coordinates=[study]),
         properties=dict(kind='study_area', note='the area outlined by the user, as read from the description'))] + bands),
    open(os.path.join(data, 'areas.geojson'), 'w', encoding='utf-8'), indent=1)
print('ok', len(feats), 'landmarks', len(bands), 'bands')
