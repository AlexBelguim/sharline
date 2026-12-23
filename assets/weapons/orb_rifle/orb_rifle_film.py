"""Adds the light's bloom to the frames of orb_rifle_shot.py and makes the film (system Python): orb_rifle_film.py <out.mp4>"""
import glob
import os
import subprocess
import sys

from PIL import Image, ImageChops, ImageFilter

SRC = "C:/vetf-target/guns/shot"
os.makedirs(SRC + "/b", exist_ok=True)
for p in sorted(glob.glob(SRC + "/f_*.png")):
    im = Image.open(p).convert("RGB")
    r, g, b = im.split()
    mask = ImageChops.subtract(b, r).point(lambda v: max(0, v - 45) * 2)          # only the blue light blooms, not the white shells
    lit = Image.composite(im, Image.new("RGB", im.size), mask)
    for rad, k in ((5, 0.8), (18, 0.8), (50, 0.6)):
        im = ImageChops.screen(im, lit.filter(ImageFilter.GaussianBlur(rad)).point(lambda v, k=k: min(255, int(v * k * 1.3))))
    im.save(os.path.join(SRC, "b", os.path.basename(p)))
if len(sys.argv) > 1:
    slow = list(range(84))
    quick = [30, 42, 47] + list(range(48, 57))          # as it would feel in the game: an eighth of a second to gather, then the shot
    with open(SRC + "/list.txt", "w") as f:
        for i in slow * 2 + quick * 4 + list(range(57, 84)):
            f.write(f"file 'b/f_{i:03d}.png'\nduration {1 / 24:.6f}\n")
    subprocess.run(["ffmpeg", "-y", "-loglevel", "error", "-f", "concat", "-safe", "0", "-i", SRC + "/list.txt", "-r", "24", "-c:v", "libx264", "-crf", "17", "-pix_fmt", "yuv420p",
                    "-movflags", "+faststart", sys.argv[1]], check=True)
