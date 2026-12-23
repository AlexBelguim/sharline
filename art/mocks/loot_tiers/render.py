"""Renders the drawings with headless Chrome: python render.py"""
import pathlib
import subprocess
here = pathlib.Path(__file__).resolve().parent
chrome = next(p for p in (pathlib.Path(r"C:/Program Files/Google/Chrome/Application/chrome.exe"), pathlib.Path(r"C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe")) if p.exists())
for page, out, size, scale in (("tiers", "01_tiers", "1600,900", 1), ("loot", "02_loot_in_raid", "1920,1080", 1), ("places", "03_places", "1617,1037", 1), ("catalog", "04_item_list", "1900,1500", 1)):
    subprocess.run([str(chrome), "--headless=new", "--hide-scrollbars", "--allow-file-access-from-files", f"--window-size={size}", f"--force-device-scale-factor={scale}", "--virtual-time-budget=4000", f"--screenshot={here / (out + '.png')}", (here / (page + '.html')).as_uri()], check=True, capture_output=True, timeout=60)
    print(out)
