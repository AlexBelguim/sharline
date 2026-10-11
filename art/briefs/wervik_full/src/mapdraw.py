"""Shared drawing of the vector layers (real or game frame) onto a matplotlib axis."""
import json
import os

import numpy as np
from matplotlib.patches import Polygon

LU_COL = {'cemetery': '#b7d3a3', 'grave_yard': '#b7d3a3', 'park': '#c3dfa0', 'grass': '#cfe6b8', 'forest': '#94bf84',
          'wood': '#94bf84', 'meadow': '#d3e9b9', 'wetland': '#b8dccf', 'scrub': '#acd093', 'recreation_ground': '#c3dfa0',
          'allotments': '#d0e2ac', 'garden': '#cfe6b8', 'village_green': '#cfe6b8', 'pitch': '#bfe0a8',
          'playground': '#d6ebc0', 'farmland': '#ece3c4', 'orchard': '#cfe2ae', 'marina': '#a9cfe9',
          'flowerbed': '#cfe6b8'}
HW = {'trunk': 9, 'primary': 8, 'secondary': 7.5, 'tertiary': 6.5, 'residential': 5, 'unclassified': 5,
      'living_street': 4.5, 'pedestrian': 4, 'service': 2.6, 'track': 2, 'footway': 1.4, 'path': 1.4, 'cycleway': 1.6,
      'steps': 1.2}


def load(d, name):
    return json.load(open(os.path.join(d, f'{name}.geojson'), encoding='utf-8'))


def draw(ax, d, scale=1.0, bld_col='#a08d7c', road_col='#f7f4ee', alpha_bld=1.0, roof_colours=False,
         highlight_study=False):
    for f in load(d, 'landuse')['features']:
        col = LU_COL.get(f['properties']['kind'])
        if col and f['geometry']['type'] == 'Polygon':
            ax.add_patch(Polygon(np.array(f['geometry']['coordinates'][0]), fc=col, ec='none', zorder=1))
    for f in load(d, 'water')['features']:
        if f['geometry']['type'] == 'Polygon':
            ax.add_patch(Polygon(np.array(f['geometry']['coordinates'][0]), fc='#86b9e2', ec='none', zorder=2))
    for f in load(d, 'water')['features']:
        if f['geometry']['type'] == 'LineString' and f['properties'].get('waterway') in ('stream', 'ditch', 'drain'):
            ax.plot(*np.array(f['geometry']['coordinates']).T, color='#86b9e2', lw=1.0 * scale, zorder=2)
    st = load(d, 'streets')['features']
    for f in st:
        if f['geometry']['type'] == 'Polygon':
            ax.add_patch(Polygon(np.array(f['geometry']['coordinates'][0]), fc='#ebe6dc', ec='none', zorder=2.5))
    for lay, col, extra in (('casing', '#9b948a', 1.2), ('fill', road_col, 0)):
        for f in st:
            if f['geometry']['type'] != 'LineString':
                continue
            hw = f['properties']['highway']
            w = HW.get(hw)
            if not w:
                continue
            p = np.array(f['geometry']['coordinates'])
            if hw in ('footway', 'path', 'cycleway', 'steps', 'track'):
                if lay == 'fill':
                    ax.plot(*p.T, color='#c9a27a', lw=w * scale * 0.7, zorder=3, solid_capstyle='round',
                            dashes=(3, 1.5))
                continue
            ax.plot(*p.T, color=col, lw=(w + extra) * scale, zorder=3.2 if lay == 'casing' else 3.3,
                    solid_capstyle='round', solid_joinstyle='round')
    for f in load(d, 'rail')['features']:
        g = f['geometry']
        if g['type'] == 'LineString' and f['properties'].get('railway') == 'rail':
            p = np.array(g['coordinates'])
            ax.plot(*p.T, color='#4a4a4a', lw=3.2 * scale, zorder=3.6)
            ax.plot(*p.T, color='#f0f0f0', lw=1.4 * scale, zorder=3.7, dashes=(4, 4))
        elif g['type'] == 'Polygon':
            ax.add_patch(Polygon(np.array(g['coordinates'][0]), fc='#d9d2c8', ec='#8a8278', lw=0.4, zorder=3.5))
    for f in load(d, 'buildings')['features']:
        pr = f['properties']
        col = bld_col
        if roof_colours:
            col = tuple(np.clip(np.array(pr['roof_rgb']) / 255 * 0.85 + 0.1, 0, 1))
        a = alpha_bld if (not highlight_study or pr.get('in_play', pr.get('in_study'))) else 0.45
        ax.add_patch(Polygon(np.array(f['geometry']['coordinates'][0]), fc=col, ec='#6e6052', lw=0.15 * scale,
                             alpha=a, zorder=4))
