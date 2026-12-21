"""python assets/maps/extraction/sites/gas_station/strip_greybox.py

Takes the gas station's greybox triangles out of game/assets/maps/extraction/kit/static.glb, in place, and lists
kit/gas_station.glb in the manifest. A stop-gap for a checkout that has not re-run build_map_data.py since the gas
station got its own kit scene (GAS_ART there): a full rebuild gives the same picture and makes this unnecessary.
Collision is untouched. Running it twice changes nothing.
"""
import json
import struct
from pathlib import Path
import numpy as np

ROOT = Path(__file__).resolve().parents[5]
MAP = ROOT / 'game/assets/maps/extraction'
# design-frame boxes (x0, y0, z0, x1, y1, z1) that hold only the greybox: build_map_data.py's own numbers
BOXES = [
    (1209, 586, 2.0, 1241, 606, 7.95),      # canopy roof and posts, islands and their pump boxes
    (1247, 590, 2.0, 1273, 610, 7.6),       # shop and its roof cap
    (1209, 622, 2.0, 1261, 632, 7.6),       # car wash: block, walls, roof
    (1197.4, 591.6, 2.0, 1200.6, 592.4, 14.95),   # price pylon and its sign
]
MATERIALS = {'M_X_Wall', 'M_X_Roof', 'M_X_Metal', 'M_X_Concrete', 'M_X_Accent'}
CTYPE = {5121: 'u1', 5123: '<u2', 5125: '<u4', 5126: '<f4'}


def main():
    path = MAP / 'kit/static.glb'
    raw = path.read_bytes()
    n = struct.unpack_from('<I', raw, 12)[0]
    doc = json.loads(raw[20:20 + n])
    m = struct.unpack_from('<I', raw, 20 + n)[0]
    blob = bytearray(raw[28 + n:28 + n + m])
    assert not doc.get('extensionsRequired'), doc.get('extensionsRequired')
    acc, views = doc['accessors'], doc['bufferViews']

    def read(i, width):
        a = acc[i]
        v = views[a['bufferView']]
        off = v.get('byteOffset', 0) + a.get('byteOffset', 0)
        assert not v.get('byteStride') or v['byteStride'] == np.dtype(CTYPE[a['componentType']]).itemsize * width
        return np.frombuffer(blob, CTYPE[a['componentType']], a['count'] * width, off).reshape(-1, width)

    mats = {i for i, mm in enumerate(doc['materials']) if mm['name'] in MATERIALS}
    world = {}
    for node in doc['nodes']:
        if 'mesh' in node:
            assert not any(k in node for k in ('rotation', 'scale', 'matrix')), node.get('name')
            world[node['mesh']] = np.array(node.get('translation', (0, 0, 0)), 'f')
    removed = 0
    for mi, mesh in enumerate(doc['meshes']):
        gone = []
        for prim in mesh['primitives']:
            if prim.get('material') not in mats or 'indices' not in prim or mi not in world:
                continue
            pos = read(prim['attributes']['POSITION'], 3) + world[mi]
            d = np.stack((pos[:, 0], -pos[:, 2], pos[:, 1]), 1)            # Bevy (x, z, -y) back to design
            inside = np.zeros(len(d), bool)
            for b in BOXES:
                lo, hi = np.array(b[:3]) - .02, np.array(b[3:]) + .02
                inside |= np.all((d >= lo) & (d <= hi), 1)
            if not inside.any():
                continue
            idx = read(prim['indices'], 1).reshape(-1, 3)
            keep = ~np.all(inside[idx], 1)
            if keep.all():
                continue
            removed += int((~keep).sum())
            if not keep.any():
                gone.append(prim)                       # an accessor may not be empty: the primitive goes
                continue
            new = np.ascontiguousarray(idx[keep]).astype(CTYPE[acc[prim['indices']]['componentType']])
            while len(blob) % 4:
                blob.append(0)
            views.append(dict(buffer=0, byteOffset=len(blob), byteLength=new.nbytes, target=34963))
            blob.extend(new.tobytes())
            acc.append(dict(bufferView=len(views) - 1, componentType=acc[prim['indices']]['componentType'],
                            count=int(new.size), type='SCALAR'))
            prim['indices'] = len(acc) - 1
        if gone and len(gone) == len(mesh['primitives']):
            for node in doc['nodes']:                   # a mesh may not be empty either: its node lets go of it
                if node.get('mesh') == mi:
                    del node['mesh']
        elif gone:
            mesh['primitives'] = [q for q in mesh['primitives'] if not any(q is g for g in gone)]
    print('greybox triangles removed:', removed)
    if removed:
        while len(blob) % 4:
            blob.append(0)
        doc['buffers'][0]['byteLength'] = len(blob)
        body = json.dumps(doc, separators=(',', ':')).encode()
        body += b' ' * (-len(body) % 4)
        path.write_bytes(b'glTF' + struct.pack('<II', 2, 28 + len(body) + len(blob)) + struct.pack('<I', len(body)) + b'JSON'
                         + body + struct.pack('<I', len(blob)) + b'BIN\0' + bytes(blob))
    mf = MAP / 'map_manifest.json'
    man = json.loads(mf.read_text())
    if 'kit/gas_station.glb' not in man['kit_scenes']:
        man['kit_scenes'].append('kit/gas_station.glb')
        mf.write_text(json.dumps(man, indent=1) + '\n')
        print('manifest: kit/gas_station.glb listed')


if __name__ == '__main__':
    main()
