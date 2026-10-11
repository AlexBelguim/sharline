"""Split the core ground's far-field soil off its own mesh (estate V2, DIRECTION_LOG 26), in place.

    python assets/maps/showhome_v3/split_far_field.py kit/ground.glb [game/assets/maps/showhome_v3/ground.glb ...]

`SH3_Ground_soil` holds two kinds of soil: the strips at the hedge bases and under the decks inside the core
(x 330..410, y 620..671), and the far-field pad round it (x 290..450, y 600..671 outside the core). The pad becomes
its own node and mesh, `SH3_FarField_soil`, with the same material and transform, so the extraction map can hide
it the way it hides the extension's `EXT_FarField_*` backdrop (the terrain is the ground there). The TDM and
standalone maps draw both. build_core.py writes the same split on a rebuild; this patches an existing GLB without
rebuilding the core. Running it twice changes nothing. Collision is untouched.
"""
import struct
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from gltf_shared import read, save  # noqa: E402

CORE = (330.0, 620.0, 410.0, 671.0)          # design x0, y0, x1, y1
SOURCE, FAR = 'SH3_Ground_soil', 'SH3_FarField_soil'
FMT = {5121: 'B', 5123: 'H', 5125: 'I'}
SIZE = {5121: 1, 5123: 2, 5125: 4}


def accessor_data(j, buf, index):
    a = j['accessors'][index]
    v = j['bufferViews'][a['bufferView']]
    off = v.get('byteOffset', 0) + a.get('byteOffset', 0)
    return a, v, off


def split(path):
    j, buf = read(path)
    names = [n.get('name') for n in j['nodes']]
    if FAR in names:
        print('already split', path)
        return
    node_i = names.index(SOURCE)
    node = j['nodes'][node_i]
    mesh = j['meshes'][node['mesh']]
    assert len(mesh['primitives']) == 1, 'one primitive expected'
    prim = mesh['primitives'][0]
    pa, pv, poff = accessor_data(j, buf, prim['attributes']['POSITION'])
    stride = pv.get('byteStride', 12)
    pos = [struct.unpack_from('<3f', buf, poff + i * stride) for i in range(pa['count'])]
    ia, iv, ioff = accessor_data(j, buf, prim['indices'])
    ct = ia['componentType']
    idx = list(struct.unpack_from('<%d%s' % (ia['count'], FMT[ct]), buf, ioff))
    # The vertices are in the design frame as glTF (x, z, -y); the node's translation is the TDM offset under
    # SH3_MapOrigin, which cancels it.
    assert 'rotation' not in node and 'scale' not in node and 'matrix' not in node, 'translation-only node expected'
    keep, far = [], []
    for k in range(0, len(idx), 3):
        tri = idx[k:k + 3]
        x = sum(pos[i][0] for i in tri) / 3
        y = -sum(pos[i][2] for i in tri) / 3
        inside = CORE[0] <= x <= CORE[2] and CORE[1] <= y <= CORE[3]
        (keep if inside else far).extend(tri)
    assert keep and far, (len(keep), len(far))

    def add_indices(values):
        nonlocal buf
        data = struct.pack('<%d%s' % (len(values), FMT[ct]), *values)
        buf = bytes(buf) + b'\0' * ((-len(buf)) % 4)
        view = dict(buffer=0, byteOffset=len(buf), byteLength=len(data), target=34963)
        buf += data
        j['bufferViews'].append(view)
        acc = dict(bufferView=len(j['bufferViews']) - 1, componentType=ct, count=len(values), type='SCALAR')
        j['accessors'].append(acc)
        return len(j['accessors']) - 1
    prim['indices'] = add_indices(keep)
    far_prim = dict(prim, indices=add_indices(far))
    j['meshes'].append(dict(name=FAR, primitives=[far_prim]))
    far_node = dict(name=FAR, mesh=len(j['meshes']) - 1)
    if 'translation' in node:
        far_node['translation'] = list(node['translation'])
    if 'extras' in node:
        far_node['extras'] = dict(node['extras'], far_field='hidden by the extraction map (terrain is the ground there)')
    j['nodes'].append(far_node)
    new_i = len(j['nodes']) - 1
    parent = next((n for n in j['nodes'] if node_i in n.get('children', [])), None)
    if parent is not None:
        parent['children'].append(new_i)
    else:
        for scene in j['scenes']:
            if node_i in scene['nodes']:
                scene['nodes'].append(new_i)
    j['buffers'][0]['byteLength'] = len(buf)
    save(path, j, buf)
    print('split', path, 'core', len(keep) // 3, 'far field', len(far) // 3, 'triangles')


if __name__ == '__main__':
    for p in sys.argv[1:]:
        split(Path(p))
