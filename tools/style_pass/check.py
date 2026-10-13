"""Sanity check of the vibrant set: every copy has its original (same name, same size, same alpha), and no copy lost
its picture (a copy much darker than its original, or flat, means the grade went wrong).

  python tools/style_pass/check.py
"""
import sys
from pathlib import Path

import numpy as np
from PIL import Image

sys.path.insert(0, str(Path(__file__).resolve().parent))
import sets  # noqa: E402


def main():
    bad = 0
    n = 0
    for orig_dir, vib_dir in sets.VIBRANT_DIRS.items():
        vd = sets.ASSETS / vib_dir
        if not vd.is_dir():
            continue
        for v in sorted(vd.iterdir()):
            if v.suffix not in ('.png', '.jpg'):
                continue
            n += 1
            o = sets.ASSETS / orig_dir / v.name
            if not o.is_file():
                print('NO ORIGINAL', v)
                bad += 1
                continue
            a, b = Image.open(o), Image.open(v)
            if a.size != b.size or ('A' in a.getbands()) != ('A' in b.getbands()):
                print('SIZE/ALPHA', v.name, a.size, b.size, a.mode, b.mode)
                bad += 1
                continue
            x = np.asarray(a.convert('RGB').resize((128, 128 * a.size[1] // a.size[0] or 1)), np.float32)
            y = np.asarray(b.convert('RGB').resize((128, 128 * b.size[1] // b.size[0] or 1)), np.float32)
            if y.mean() < 0.6 * x.mean() - 5 or (y.std() < 1.0 and x.std() > 4.0):
                print('LOST', v.name, round(float(x.mean()), 1), round(float(y.mean()), 1))
                bad += 1
    print(f'{n} vibrant files, {bad} problems')
    return bad


if __name__ == '__main__':
    sys.exit(1 if main() else 0)
