"""Renders the inventory pages with headless Chrome: python render.py"""
import subprocess, pathlib
here = pathlib.Path(__file__).resolve().parent
chrome = next(p for p in (pathlib.Path(r"C:/Program Files/Google/Chrome/Application/chrome.exe"), pathlib.Path(r"C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe")) if p.exists())
for page, state, name in (("grids", "stash", "11_stash"), ("grids", "loot", "12_loot_drawer"), ("grids", "wreck", "13_loot_robot"), ("gun_parts", "", "14_gun_parts")):
    subprocess.run([str(chrome), "--headless=new", "--hide-scrollbars", "--allow-file-access-from-files", "--window-size=1920,1080", "--virtual-time-budget=4000", f"--screenshot={here / (name + '.png')}", f"{(here / (page + '.html')).as_uri()}#{state}"], check=True, capture_output=True, timeout=60)
    print(name)
