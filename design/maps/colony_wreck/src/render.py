"""Renders plan.svg and section.svg to PNG with headless Chrome (cairosvg is not installed here)."""
import os
import re
import subprocess
import sys

CHROME = r"C:/Program Files/Google/Chrome/Application/chrome.exe"
HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.abspath(os.path.join(HERE, ".."))

for name in sys.argv[1:] or ["plan", "section"]:
    svg = os.path.join(OUT, name + ".svg")
    head = open(svg, encoding="utf-8").read(400)
    w, h = (int(v) for v in re.search(r'width="(\d+)" height="(\d+)"', head).groups())
    png = os.path.join(OUT, name + ".png")
    url = "file:///" + svg.replace("\\", "/")
    subprocess.run([CHROME, "--headless=new", "--disable-gpu", "--hide-scrollbars", "--force-device-scale-factor=1",
                    f"--screenshot={png}", f"--window-size={w},{h}", url], check=True, capture_output=True)
    print("wrote", png, w, "x", h)
