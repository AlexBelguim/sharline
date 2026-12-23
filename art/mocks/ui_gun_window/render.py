"""Renders the drawings with headless Chrome: python render.py"""
import pathlib
import subprocess
here = pathlib.Path(__file__).resolve().parent
chrome = next(p for p in (pathlib.Path(r"C:/Program Files/Google/Chrome/Application/chrome.exe"), pathlib.Path(r"C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe")) if p.exists())
for part, out in (("", "01_gun_window"), ("#2", "02_gun_window_moved")):
    subprocess.run([str(chrome), "--headless=new", "--hide-scrollbars", "--allow-file-access-from-files", "--window-size=1920,1080", "--virtual-time-budget=4000", f"--screenshot={here / (out + '.png')}", (here / "window.html").as_uri() + part], check=True, capture_output=True, timeout=60)
    print(out)
