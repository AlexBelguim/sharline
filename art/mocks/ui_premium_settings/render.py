"""Renders the settings pages with headless Chrome: python render.py"""
import subprocess, pathlib
here = pathlib.Path(__file__).resolve().parent
chrome = next(p for p in (pathlib.Path(r"C:/Program Files/Google/Chrome/Application/chrome.exe"), pathlib.Path(r"C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe")) if p.exists())
for page, state, name in (("settings", "crosshair", "01_crosshair"), ("settings", "mouse", "02_mouse"), ("settings", "picture", "03_picture"), ("settings", "keys", "04_keys")):
    subprocess.run([str(chrome), "--headless=new", "--hide-scrollbars", "--allow-file-access-from-files", "--window-size=1920,1080", "--virtual-time-budget=4000", f"--screenshot={here / (name + '.png')}", f"{(here / (page + '.html')).as_uri()}#{state}"], check=True, capture_output=True, timeout=60)
    print(name)
