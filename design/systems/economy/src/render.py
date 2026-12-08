"""Renders the economy mockups (design/systems/ECONOMY.md 9) to ../png/<page>.png at 1920x1080 with headless Chrome.

    python render.py               # all pages
    python render.py 05_big_map    # one page (stem)
"""
import subprocess
import sys
from pathlib import Path

CHROME = r"C:/Program Files/Google/Chrome/Application/chrome.exe"
HERE = Path(__file__).resolve().parent
OUT = HERE.parent / "png"
OUT.mkdir(exist_ok=True)

pages = sorted(HERE.glob("[0-9][0-9]_*.html"))
if len(sys.argv) > 1:
    pages = [p for p in pages if p.stem in sys.argv[1:]]
for page in pages:
    png = OUT / f"{page.stem}.png"
    subprocess.run(
        [
            CHROME, "--headless=new", "--disable-gpu", "--hide-scrollbars", "--force-device-scale-factor=1",
            "--allow-file-access-from-files", "--virtual-time-budget=3000",
            f"--screenshot={png}", "--window-size=1920,1080", page.as_uri(),
        ],
        check=True, capture_output=True,
    )
    print(png.name)
