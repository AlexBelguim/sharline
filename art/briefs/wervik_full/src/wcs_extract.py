"""Extract the GeoTIFF part from a WCS multipart response and print raster info.

usage: python -I wcs_extract.py <multipart_in> <tif_out>
"""
import sys

import numpy as np
import tifffile

data = open(sys.argv[1], 'rb').read()
i = data.find(b'II*\x00')
if i < 0:
    i = data.find(b'II+\x00')
assert i >= 0, 'no tiff part'
end = data.rfind(b'\r\n--wcs')
if end < i:
    end = len(data)
open(sys.argv[2], 'wb').write(data[i:end])
with tifffile.TiffFile(sys.argv[2]) as t:
    p = t.pages[0]
    a = p.asarray()
    tags = {tg.name: tg.value for tg in p.tags.values() if tg.name in ('ModelPixelScaleTag', 'ModelTiepointTag', 'GDAL_NODATA')}
print(a.shape, a.dtype, tags)
v = a[a > -1000]
print('min %.2f max %.2f mean %.2f' % (v.min(), v.max(), v.mean()), 'nodata px', int((a <= -1000).sum()))
