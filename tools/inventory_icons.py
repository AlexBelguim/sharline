"""Make the INVENTORY screen's item pictures (design/systems/INVENTORY.md) under game/assets/ui/inventory/.

  python tools/inventory_icons.py <repo_root> <render_dir>

- <render_dir> holds art/briefs/inventory/_src/render_items.py's Blender renders of the game's own models (guns on
  their default parts, parts, the frames, the knife and the backpack prop). They are trimmed to their visible
  pixels and scaled down into guns/<weapon id>.png, parts/<attachment id>.png, frames/<frame id>.png and
  gear/backpack.png.
- The healing items, the throwables and the rig have no model yet: flat stand-in icons (the mockups' SVGs) are
  drawn with headless Chrome/Edge into items/<item id>.png, throws/<kind>.png and gear/rig.png.

The game shows a stand-in (an icon or a name) for any picture that is missing, so this can be re-run any time.
"""
import os
import subprocess
import sys
import tempfile

from PIL import Image

ROOT, RENDERS = sys.argv[1], sys.argv[2]
OUT = os.path.join(ROOT, "game", "assets", "ui", "inventory")

# render name -> (folder, game id, max size)
GUNS = {"gun_mako": "ar7_mako", "gun_warden": "vk50_warden", "gun_hornet": "hx9_hornet", "gun_heron": "dm4_heron",
        "gun_bison": "bk12_bison", "gun_mastiff": "hc50_mastiff", "gun_wren": "fp57_wren"}
FRAMES = {"frame_r6": "rearview", "frame_c3": "workframe", "frame_rain": "standard", "frame_sc2": "scrap_claw",
          "frame_a1": "android"}


def trim(src, dst, max_w, max_h):
    im = Image.open(src).convert("RGBA")
    box = im.getchannel("A").point(lambda a: 255 if a > 8 else 0).getbbox()
    if box:
        im = im.crop(box)
    im.thumbnail((max_w, max_h), Image.LANCZOS)
    os.makedirs(os.path.dirname(dst), exist_ok=True)
    im.save(dst, optimize=True)
    print("wrote", os.path.relpath(dst, ROOT))


for name, gid in GUNS.items():
    p = os.path.join(RENDERS, name + ".png")
    if os.path.exists(p):
        trim(p, os.path.join(OUT, "guns", gid + ".png"), 480, 200)
for name, fid in FRAMES.items():
    p = os.path.join(RENDERS, name + ".png")
    if os.path.exists(p):
        trim(p, os.path.join(OUT, "frames", fid + ".png"), 360, 600)
for f in sorted(os.listdir(RENDERS)):
    if f.startswith("part_") and f.endswith(".png"):
        trim(os.path.join(RENDERS, f), os.path.join(OUT, "parts", f[5:]), 128, 128)
if os.path.exists(os.path.join(RENDERS, "prop_backpack.png")):
    trim(os.path.join(RENDERS, "prop_backpack.png"), os.path.join(OUT, "gear", "backpack.png"), 128, 128)
if os.path.exists(os.path.join(RENDERS, "knife.png")):
    trim(os.path.join(RENDERS, "knife.png"), os.path.join(OUT, "throws", "knife.png"), 160, 64)

# ---------------------------------------------------------------------------------------------- flat icons

BONE = "#E9E4D8"
S = f'stroke="{BONE}" stroke-width="2.6" stroke-linejoin="round" stroke-linecap="round"'
ICONS = {
    "items/gauze": '<svg viewBox="0 0 64 64"><rect x="28" y="18" width="28" height="16" fill="#ECE7DB" {s}/>'
                   '<circle cx="26" cy="34" r="16" fill="#ECE7DB" {s}/><circle cx="26" cy="34" r="6" fill="#B8B2A6" {s}/>'
                   '<path d="M36 22 h16 M36 28 h16" stroke="#B8B2A6" stroke-width="1.6"/></svg>',
    "items/field_dressing": '<svg viewBox="0 0 64 64"><rect x="10" y="14" width="44" height="36" rx="5" fill="#38505C" {s}/>'
                            '<path d="M32 22 v20 M22 32 h20" stroke="#FF6B6B" stroke-width="6"/></svg>',
    "items/arc_patch": '<svg viewBox="0 0 64 64"><path d="M32 6 L54 19 L54 45 L32 58 L10 45 L10 19 Z" fill="#163A40" '
                       'stroke="#38F0D8" stroke-width="2.6"/><path d="M35 14 L23 35 L32 35 L28 50 L42 27 L33 27 Z" '
                       'fill="#38F0D8"/></svg>',
    "items/trauma_kit": '<svg viewBox="0 0 64 64"><rect x="6" y="18" width="52" height="34" rx="5" fill="#E9E4D8" {s}/>'
                        '<path d="M24 18 v-6 h16 v6" fill="none" {s}/><path d="M32 25 v20 M22 35 h20" stroke="#E5484D" '
                        'stroke-width="6"/></svg>',
    "items/halo_cell": '<svg viewBox="0 0 64 64"><ellipse cx="32" cy="12" rx="16" ry="5" fill="none" stroke="#38F0D8" '
                       'stroke-width="3"/><rect x="21" y="20" width="22" height="40" rx="4" fill="#25323A" {s}/>'
                       '<rect x="27" y="16" width="10" height="5" fill="#E9E4D8"/><rect x="25" y="26" width="14" height="7" '
                       'fill="#38F0D8"/><rect x="25" y="36" width="14" height="7" fill="#38F0D8" opacity=".8"/>'
                       '<rect x="25" y="46" width="14" height="7" fill="#38F0D8" opacity=".6"/></svg>',
    "throws/smoke": '<svg viewBox="0 0 64 64"><rect x="20" y="16" width="24" height="40" rx="4" fill="#8A949C" {s}/>'
                    '<rect x="20" y="26" width="24" height="7" fill="#38F0D8"/><path d="M26 16 v-6 h12 v6" fill="none" {s}/>'
                    '<path d="M38 12 l10 8 v16" fill="none" {s}/></svg>',
    "throws/molotov": '<svg viewBox="0 0 64 64"><path d="M26 24 L26 18 L38 18 L38 24 Q46 30 45 40 L45 56 Q45 60 41 60 '
                      'L23 60 Q19 60 19 56 L19 40 Q18 30 26 24 Z" fill="#5E7A3A" {s}/><rect x="27" y="8" width="10" '
                      'height="11" fill="#D9C7A0" {s}/><path d="M32 8 Q26 2 32 -2 Q38 2 32 8" fill="#FF9F43"/>'
                      '<rect x="19" y="42" width="26" height="9" fill="#C9B07A" opacity=".8"/></svg>',
    "throws/grenade": '<svg viewBox="0 0 64 64"><ellipse cx="30" cy="38" rx="16" ry="19" fill="#4C5A3A" {s}/>'
                      '<path d="M14 38 h32 M30 19 v38" stroke="#2E3624" stroke-width="2"/><rect x="25" y="12" width="12" '
                      'height="8" fill="#8A949C" {s}/><path d="M37 14 Q52 16 48 34" fill="none" {s}/></svg>',
    "throws/emp": '<svg viewBox="0 0 64 64"><ellipse cx="32" cy="24" rx="22" ry="8" fill="#3E4A55" {s}/>'
                  '<path d="M10 24 v14 Q32 54 54 38 v-14" fill="#2A333B" {s}/><path d="M35 18 L26 32 L33 32 L29 44 '
                  'L41 27 L34 27 Z" fill="#6FB6FF"/></svg>',
    "throws/gas": '<svg viewBox="0 0 64 64"><rect x="18" y="14" width="28" height="42" rx="5" fill="#59624A" {s}/>'
                  '<rect x="18" y="28" width="28" height="12" fill="#A7D84B"/><circle cx="26" cy="34" r="2.5" fill="#2A2F22"/>'
                  '<circle cx="32" cy="34" r="2.5" fill="#2A2F22"/><circle cx="38" cy="34" r="2.5" fill="#2A2F22"/>'
                  '<path d="M26 14 v-5 h12 v5" fill="none" {s}/></svg>',
    "gear/rig": '<svg viewBox="0 0 64 64"><path d="M8 10 L20 10 L25 20 L39 20 L44 10 L56 10 L58 56 L6 56 Z" '
                'fill="#3B4530" {s}/><rect x="14" y="34" width="10" height="16" rx="2" fill="#5D6A44" {s}/>'
                '<rect x="27" y="34" width="10" height="16" rx="2" fill="#5D6A44" {s}/>'
                '<rect x="40" y="34" width="10" height="16" rx="2" fill="#5D6A44" {s}/></svg>',
}


def browser():
    for c in [r"C:\Program Files\Google\Chrome\Application\chrome.exe",
              r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
              r"C:\Program Files\Microsoft\Edge\Application\msedge.exe"]:
        if os.path.exists(c):
            return c
    return None


exe = browser()
tmp = tempfile.mkdtemp(prefix="inv_icons_")
for key, svg in ICONS.items():
    svg = svg.replace("{s}", S).replace("<svg ", '<svg width="128" height="128" ', 1)
    html = os.path.join(tmp, "icon.html")
    open(html, "w", encoding="utf-8").write(
        "<!doctype html><html><body style='margin:0;background:transparent;overflow:hidden'>" + svg + "</body></html>")
    png = os.path.join(tmp, "icon.png")
    subprocess.run([exe, "--headless=new", "--disable-gpu", "--hide-scrollbars", "--force-device-scale-factor=1",
                    "--default-background-color=00000000", "--window-size=128,128",
                    f"--screenshot={png}", "file:///" + html.replace("\\", "/")],
                   stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, timeout=60)
    dst = os.path.join(OUT, key + ".png")
    os.makedirs(os.path.dirname(dst), exist_ok=True)
    Image.open(png).convert("RGBA").crop((0, 0, 128, 128)).save(dst, optimize=True)
    print("wrote", os.path.relpath(dst, ROOT))
