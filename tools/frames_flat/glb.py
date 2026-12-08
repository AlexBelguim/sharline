"""Minimal GLB reading (JSON, accessors, embedded images) for the frame tools."""
import io, json, struct
import numpy as np

CT = {5120: np.int8, 5121: np.uint8, 5122: np.int16, 5123: np.uint16, 5125: np.uint32, 5126: np.float32}
NC = {'SCALAR': 1, 'VEC2': 2, 'VEC3': 3, 'VEC4': 4, 'MAT4': 16}


def load(path):
    b = open(path, 'rb').read()
    assert b[:4] == b'glTF', path
    off, js, bin_ = 12, None, None
    while off < len(b):
        ln, ty = struct.unpack_from('<II', b, off)
        off += 8
        chunk = b[off:off + ln]
        off += ln
        if ty == 0x4E4F534A:
            js = json.loads(chunk)
        else:
            bin_ = chunk
    return js, bin_


def accessor(js, bin_, i):
    a = js['accessors'][i]
    bv = js['bufferViews'][a['bufferView']]
    dt = np.dtype(CT[a['componentType']])
    n = NC[a['type']]
    start = bv.get('byteOffset', 0) + a.get('byteOffset', 0)
    stride = bv.get('byteStride', 0) or dt.itemsize * n
    raw = np.frombuffer(bin_, np.uint8, count=stride * (a['count'] - 1) + dt.itemsize * n, offset=start)
    rows = np.lib.stride_tricks.as_strided(raw, shape=(a['count'], dt.itemsize * n), strides=(stride, 1))
    out = np.ascontiguousarray(rows).view(dt).reshape(a['count'], n)
    return out[:, 0] if n == 1 else out


def image(js, bin_, i):
    from PIL import Image
    bv = js['bufferViews'][js['images'][i]['bufferView']]
    s = bv.get('byteOffset', 0)
    return Image.open(io.BytesIO(bin_[s:s + bv['byteLength']])).convert('RGB')


def material_images(js, bin_):
    """The (only) material's base colour and emissive images (emissive None when it has none)."""
    m = js['materials'][0]
    tex = lambda t: image(js, bin_, js['textures'][t['index']]['source'])
    base = tex(m['pbrMetallicRoughness']['baseColorTexture'])
    em = tex(m['emissiveTexture']) if 'emissiveTexture' in m else None
    return base, em


def mesh(js, bin_, name):
    """POSITION, TEXCOORD_0 and triangle indices of the mesh called `name` (all its primitives together)."""
    m = next(m for m in js['meshes'] if m.get('name') == name)
    P, U, I, off = [], [], [], 0
    for pr in m['primitives']:
        p = accessor(js, bin_, pr['attributes']['POSITION'])
        P.append(p)
        U.append(accessor(js, bin_, pr['attributes']['TEXCOORD_0']))
        I.append(accessor(js, bin_, pr['indices']).astype(np.int64).reshape(-1, 3) + off)
        off += len(p)
    return np.concatenate(P), np.concatenate(U), np.concatenate(I)
