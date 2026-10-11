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
    'park_cemetery': 'Parkbegraafplaats (the NEW cemetery; its top is the play edge)',
    'old_cemetery': 'Oude Stedelijke Begraafplaats (the OLD cemetery; outside the play area)',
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
play = np.round(LR.PLAY, 1).tolist() + [np.round(LR.PLAY[0], 1).tolist()]
edges = [dict(type='Feature', geometry=dict(type='LineString', coordinates=[list(map(float, p)) for p in pts]),
              properties=dict(kind='edge_road_centreline', name=name, boundary_offset_m=d)) for name, d, pts in LR.EDGE]
json.dump(dict(type='FeatureCollection', name='areas', frame=fr, axis=st['axis'], features=[
    dict(type='Feature', geometry=dict(type='Polygon', coordinates=[study]),
         properties=dict(kind='study_area', note='phase A: the area outlined by the user, as read from the description')),
    dict(type='Feature', geometry=dict(type='Polygon', coordinates=[play]),
         properties=dict(kind='play_boundary', note='DIRECTION_LOG 26: the top cropped; the old cemetery out; the edge '
                         'along the top of the new cemetery and the edge roads to the station; 1:1, no cut bands'))]
    + edges), open(os.path.join(data, 'areas.geojson'), 'w', encoding='utf-8'), indent=1)
print('ok', len(feats), 'landmarks', len(edges), 'edge roads')
