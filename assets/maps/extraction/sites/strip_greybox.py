"""python assets/maps/extraction/sites/strip_greybox.py

Takes the greybox triangles of the sites that have their own kit scene (the gas station, the substation) out of
game/assets/maps/extraction/kit/static.glb, in place, and lists their scenes in the manifest. A stop-gap for a
checkout that has not re-run build_map_data.py since those sites got their art (ART_SITES there): a full rebuild
gives the same picture and makes this unnecessary. Collision is untouched. Running it twice changes nothing.
"""
import json
import struct
from pathlib import Path
import numpy as np

ROOT = Path(__file__).resolve().parents[4]
MAP = ROOT / 'game/assets/maps/extraction'
# design-frame boxes (x0, y0, z0, x1, y1, z1) that hold only the greybox: build_map_data.py's own numbers
BOXES = [
    (1209, 586, 2.0, 1241, 606, 7.95),      # canopy roof and posts, islands and their pump boxes
    (1247, 590, 2.0, 1273, 610, 7.6),       # shop and its roof cap
    (1209, 622, 2.0, 1261, 632, 7.6),       # car wash: block, walls, roof
    (1197.4, 591.6, 2.0, 1200.6, 592.4, 14.95),   # price pylon and its sign
    (1173, 155, 2.5, 1187, 167, 6.75),      # substation: the control building and its roof cap
] + [(1125 + 16 * i, 175 + 22 * j, 2.5, 1135 + 16 * i, 185 + 22 * j, 6.35) for i in range(4) for j in range(3)]   # its cells
BOXES += [
    (190, 320, -1.9, 242, 332, 5.75),       # farm: the south range and its roof cap
    (190, 332, -1.9, 202, 388, 5.75),       # the west range
    (202, 376, -1.9, 254, 388, 7.75),       # the barn
    (258, 320, -1.9, 270, 370, 5.75),       # the east range
    (277.4, 365.4, -2.0, 286.6, 374.6, 16.7),   # the silo and its cone
    (255, 970, 0.9, 265, 978, 5.6),         # the Forester's Hut
    (276.7, 965.7, 1.0, 279.3, 968.3, 6.6), # its high seat
    (744, 26, -1.1, 764, 42, 6.6),          # the sluice house
    (732, 28, -5.6, 744, 31, 0.9),          # its quay block
    (276, 522, 0.3, 282, 528, 6.7),         # the chapel: its block, walls and roof
    (268, 228, -2.5, 271, 231, 3.2),        # field structures: the south hide
    (512, 300, -0.2, 520, 306, 5.45),       # the pump shed
    (1000, 790, 4.3, 1016, 800, 10.25),     # the machine shed
    (1222, 214, 3.2, 1232, 222, 8.9),       # the pumping station
    (80, 240, 0.3, 96, 252, 4.2),           # the sheepfold
    (200, 292, -2.45, 236, 308, 2.1),       # the hay barn
    (694, -25, -5.8, 757.2, 18.2, 9.2),     # the sluice: wing walls, piers, gates, bridge, rails, gatehouse
]
SCENES = ['kit/gas_station.glb', 'kit/substation.glb', 'kit/farm.glb', 'kit/hut.glb', 'kit/sluice_house.glb',
          'kit/chapel.glb', 'kit/field.glb', 'kit/sluice.glb']
MATERIALS = {'M_X_Wall', 'M_X_Roof', 'M_X_Metal', 'M_X_Concrete', 'M_X_Accent', 'M_X_Brick', 'M_X_Tank', 'M_X_Wood'}
CTYPE = {5121: 'u1', 5123: '<u2', 5125: '<u4', 5126: '<f4'}


def main():
    path = MAP / 'kit/static.glb'
    raw = path.read_bytes()
    n = struct.unpack_from('<I', raw, 12)[0]
    doc = json.loads(raw[20:20 + n])
    m = struct.unpack_from('<I', raw, 20 + n)[0]
    blob = raw[28 + n:28 + n + m]
    blob += b'\0' * (-len(blob) % 4)
    extra = bytearray()                              # new index buffers, appended after the old binary chunk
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
            extra += b'\0' * (-len(extra) % 4)
            views.append(dict(buffer=0, byteOffset=len(blob) + len(extra), byteLength=new.nbytes, target=34963))
            extra += new.tobytes()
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
        extra += b'\0' * (-len(extra) % 4)
        blob = blob + bytes(extra)
        doc['buffers'][0]['byteLength'] = len(blob)
        body = json.dumps(doc, separators=(',', ':')).encode()
        body += b' ' * (-len(body) % 4)
        path.write_bytes(b'glTF' + struct.pack('<II', 2, 28 + len(body) + len(blob)) + struct.pack('<I', len(body)) + b'JSON'
                         + body + struct.pack('<I', len(blob)) + b'BIN\0' + bytes(blob))
    mf = MAP / 'map_manifest.json'
    man = json.loads(mf.read_text())
    new = [sc for sc in SCENES if sc not in man['kit_scenes']]
    if new:
        man['kit_scenes'] += new
        mf.write_text(json.dumps(man, indent=1) + '\n')
        print('manifest: listed', new)


if __name__ == '__main__':
    main()
