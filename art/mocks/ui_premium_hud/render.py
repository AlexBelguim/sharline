"""Renders the HUD's states and the shield's sheet with headless Chrome: python render.py"""
import pathlib, subprocess
here = pathlib.Path(__file__).resolve().parent
chrome = next(p for p in (pathlib.Path(r"C:/Program Files/Google/Chrome/Application/chrome.exe"), pathlib.Path(r"C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe")) if p.exists())
for page, state, name in (("hud", "calm", "01_hud"), ("hud", "refuel", "02_hud_refuel"), ("hud", "empty", "03_hud_empty"), ("shield", "", "04_shield_states")):
    subprocess.run([str(chrome), "--headless=new", "--hide-scrollbars", "--allow-file-access-from-files", "--window-size=1920,1080", "--virtual-time-budget=4000", f"--screenshot={here / (name + '.png')}", f"{(here / (page + '.html')).as_uri()}#{state}"], check=True, capture_output=True, timeout=60)
