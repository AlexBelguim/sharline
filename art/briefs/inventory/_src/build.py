"""Build the inventory mockups (design/systems/INVENTORY.md) in the B Night hangar style with the picked frame's accent,
and render them with headless Chrome/Edge.

  python build.py <repo_root> [--html-only]

Writes _src/out/<screen>.html (fonts inlined, pictures from _src/img/ by relative path), renders each to
../<screen>.jpg at 1920x1080, then ../_overview.jpg. Run render_items.py (Blender) and prep.py first.

Content is the game's own data: weapons.ron, attachments.ron (names, fits, stats), armor.ron (halo presets and tiers),
items.ron, throwables, loot.ron (where parts turn up), recoil_patterns.ron (the Mako's T) and rules.ron (points). The
stash contents, presets and kits are made up for the picture.
"""
import base64
import math
import os
import re
import subprocess
import sys

from PIL import Image, ImageDraw, ImageFont

ROOT = sys.argv[1]
HERE = os.path.dirname(os.path.abspath(__file__))
BRIEF = os.path.dirname(HERE)
IMG = os.path.join(HERE, "img")
OUT_HTML = os.path.join(HERE, "out")
FONTS = os.path.join(ROOT, "game", "assets", "fonts")
DATA = os.path.join(ROOT, "game", "assets", "data")
os.makedirs(OUT_HTML, exist_ok=True)


def font_face(family, file, weight):
    data = base64.b64encode(open(os.path.join(FONTS, file), "rb").read()).decode()
    return (f"@font-face{{font-family:'{family}';src:url(data:font/ttf;base64,{data}) format('truetype');"
            f"font-weight:{weight};}}")


FONT_CSS = "".join([
    font_face("Barlow", "Barlow-Regular.ttf", 400),
    font_face("Barlow", "Barlow-Medium.ttf", 500),
    font_face("Barlow", "Barlow-SemiBold.ttf", 600),
    font_face("Barlow", "Barlow-Bold.ttf", 700),
    font_face("BarlowC", "BarlowCondensed-Medium.ttf", 500),
    font_face("BarlowC", "BarlowCondensed-SemiBold.ttf", 600),
    font_face("BarlowC", "BarlowCondensed-Bold.ttf", 700),
])

PITCH, CELL = 56, 52


def img_size(name):
    return Image.open(os.path.join(IMG, name)).size


# ---------------------------------------------------------------------------------------------- the game's data

def mako_kicks():
    text = open(os.path.join(DATA, "recoil_patterns.ron"), encoding="utf-8").read()
    start = text.index("kicks: [", text.index('"mako_recoil_pattern"'))
    block = text[start:text.index("]", start)]
    kicks = re.findall(r"after_shot: (\d+), pitch: ([-\d.]+), yaw: ([-\d.]+)", block)
    return [(float(p), float(y)) for _, p, y in kicks][:29]


ATT_TEXT = open(os.path.join(DATA, "attachments.ron"), encoding="utf-8").read()


def att(id_):
    """name, blurb and the stat multipliers of an attachments.ron part."""
    m = re.search(r'\(id: "' + re.escape(id_) + r'",(.*?)\n        \(id:|\(id: "' + re.escape(id_) + r'",(.*?)\n    \],',
                  ATT_TEXT, re.S)
    body = (m.group(1) or m.group(2)) if m else ""
    name = re.search(r'name: "([^"]+)"', body)
    blurb = re.search(r'blurb: "([^"]+)"', body)
    stats = {k: float(v) for k, v in re.findall(r"(recoil_v|recoil_h|ads_time|sway|move|hip_spread|reload|"
                                                 r"sprint_to_fire): Some\(([\d.]+)\)", body)}
    return (name.group(1) if name else id_.upper()), (blurb.group(1) if blurb else ""), stats


# ---------------------------------------------------------------------------------------------- items

# id -> (name, short, w, h, cat, art); art: a picture in img/ or an svg icon key ("svg:...")
CAT = {"gun": "#E9E4D8", "part": "#8FB3C9", "mag": "#C9B07A", "ammo": "#E8B04E", "med": "#FF6B6B",
       "throw": "#FF9F43", "gear": "#38F0D8", "key": "#F2B630"}
ITEMS = {
    # guns (sizes: INVENTORY.md section 6)
    "mako": ("AR-7 MAKO", "MAKO", 5, 2, "gun", "gun_mako.png"),
    "mako_cqb": ("AR-7 MAKO", "MAKO", 5, 2, "gun", "gun_mako_cqb.png"),
    "mako_long": ("AR-7 MAKO", "MAKO", 6, 3, "gun", "gun_mako_long.png"),
    "warden": ("VK-50 WARDEN", "WARDEN", 6, 2, "gun", "gun_warden.png"),
    "heron": ("DM-4 HERON", "HERON", 5, 2, "gun", "gun_heron.png"),
    "bison": ("BK-12 BISON", "BISON", 5, 2, "gun", "gun_bison.png"),
    "hornet": ("HX-9 HORNET", "HORNET", 3, 2, "gun", "gun_hornet.png"),
    "mastiff": ("HC-50 MASTIFF", "MASTIFF", 2, 2, "gun", "gun_mastiff.png"),
    "wren": ("FP-57 WREN", "WREN", 2, 1, "gun", "gun_wren.png"),
    # parts
    "optic_holo": ("HOLO", "HOLO", 1, 1, "part", "part_optic_holo.png"),
    "optic_reddot": ("RED DOT", "RED DOT", 1, 1, "part", "part_optic_reddot.png"),
    "optic_projector": ("PROJECTOR", "PROJ", 1, 1, "part", "part_optic_projector.png"),
    "optic_3x": ("3× SCOPE", "3×", 2, 1, "part", "part_optic_3x.png"),
    "optic_4x": ("4× DMR SCOPE", "4×", 2, 1, "part", "part_optic_4x.png"),
    "optic_thermal": ("THERMAL", "THERMAL", 2, 1, "part", "part_optic_thermal.png"),
    "optic_sniper": ("6–12× SCOPE", "6–12×", 3, 1, "part", "part_optic_sniper.png"),
    "stock_tube_t1": ("T1 TUBE STOCK", "T1 TUBE", 2, 1, "part", "part_stock_tube_t1.png"),
    "stock_tube_t2": ("T2 TUBE STOCK", "T2 TUBE", 2, 1, "part", "part_stock_tube_t2.png"),
    "stock_tube_t3": ("T3 TUBE STOCK", "T3 TUBE", 2, 1, "part", "part_stock_tube_t3.png"),
    "mako_stock_light": ("LIGHT STOCK", "LIGHT", 2, 1, "part", "part_mako_stock_light.png"),
    "grip_t1": ("T1 RAIL GRIP", "T1 GRIP", 1, 1, "part", "part_grip_t1.png"),
    "grip_t2": ("T2 RAIL GRIP", "T2 GRIP", 1, 1, "part", "part_grip_t2.png"),
    "grip_t3": ("T3 RAIL GRIP", "T3 GRIP", 1, 1, "part", "part_grip_t3.png"),
    "ugl_launcher": ("UGL-40 LAUNCHER", "UGL-40", 2, 1, "part", "part_ugl_launcher.png"),
    "laser": ("LASER", "LASER", 1, 1, "part", "part_laser.png"),
    "flashlight": ("FLASHLIGHT", "LIGHT", 1, 1, "part", "part_flashlight.png"),
    "supp_556": ("SUPPRESSOR 5.56", "SUPP", 2, 1, "part", "part_supp_556.png"),
    "supp_9mm": ("SUPPRESSOR 9MM", "SUPP 9", 2, 1, "part", "part_supp_9mm.png"),
    "comp_556_t1": ("T1 COMPENSATOR 5.56", "T1 COMP", 1, 1, "part", "part_comp_556_t1.png"),
    "comp_556_t2": ("T2 COMPENSATOR 5.56", "T2 COMP", 1, 1, "part", "part_comp_556_t2.png"),
    "comp_556_t3": ("T3 COMPENSATOR 5.56", "T3 COMP", 1, 1, "part", "part_comp_556_t3.png"),
    # magazines
    "mag_30": ("30-RND STANAG", "30-RND", 1, 2, "mag", "part_mag_30.png"),
    "mag_45": ("45-RND", "45-RND", 1, 2, "mag", "part_mag_45.png"),
    "mag_drum60": ("60-RND DRUM", "DRUM", 2, 2, "mag", "part_mag_drum60.png"),
    "mag_5": ("5-RND", "5-RND", 1, 1, "mag", "part_mag_5.png"),
    "hornet_mag_30": ("HORNET 30-RND", "30-RND", 1, 2, "mag", "part_hornet_mag_30.png"),
    "wren_mag_20": ("WREN 20-RND", "20-RND", 1, 1, "mag", "part_wren_mag_20.png"),
    "mastiff_mag_7": ("MASTIFF 7-RND", "7-RND", 1, 1, "mag", "part_mastiff_mag_7.png"),
    # rounds: one stack per class, type and tier
    "r_556_std": ("5.56 ROUNDS · STD", "5.56", 1, 1, "ammo", "svg:rounds"),
    "r_556_ap1": ("5.56 ROUNDS · AP I", "5.56", 1, 1, "ammo", "svg:rounds"),
    "r_556_ap2": ("5.56 ROUNDS · AP II", "5.56", 1, 1, "ammo", "svg:rounds"),
    "r_dmr_ap2": ("5.56 DMR · AP II", "DMR", 1, 1, "ammo", "svg:rounds"),
    "r_9_std": ("9MM ROUNDS · STD", "9MM", 1, 1, "ammo", "svg:rounds"),
    "r_57_std": ("5.7 ROUNDS · STD", "5.7", 1, 1, "ammo", "svg:rounds"),
    "r_12g_std": ("12G SHELLS · STD", "12G", 1, 1, "ammo", "svg:shells"),
    "r_338_ap2": (".338 ROUNDS · AP II", ".338", 1, 1, "ammo", "svg:rounds"),
    "r_50_std": (".50 ROUNDS · STD", ".50", 1, 1, "ammo", "svg:rounds"),
    # healing (items.ron)
    "gauze": ("GAUZE", "GAUZE", 1, 1, "med", "svg:gauze"),
    "field_dressing": ("FIELD DRESSING", "DRESSING", 1, 1, "med", "svg:dressing"),
    "arc_patch": ("ARC PATCH", "ARC PATCH", 1, 1, "med", "svg:arcpatch"),
    "trauma_kit": ("TRAUMA KIT", "TRAUMA KIT", 2, 1, "med", "svg:trauma"),
    "halo_cell": ("HALO CELL", "HALO CELL", 1, 2, "med", "svg:halocell"),
    # throwables
    "smoke": ("SMOKE GRENADE", "SMOKE", 1, 1, "throw", "svg:smoke"),
    "molotov": ("MOLOTOV", "MOLOTOV", 1, 2, "throw", "svg:molotov"),
    "frag": ("FRAG GRENADE", "FRAG", 1, 1, "throw", "svg:frag"),
    "emp": ("EMP GRENADE", "EMP", 1, 1, "throw", "svg:emp"),
    "gas": ("GAS GRENADE", "GAS", 1, 1, "throw", "svg:gas"),
    "knife": ("THROWING KNIFE", "KNIFE", 1, 1, "throw", "knife.png"),
    # gear: halos (armor.ron presets), rigs and backpacks (new)
    "arm_mender_scout": ("MENDER SCOUT", "MENDER SCOUT", 2, 2, "gear", "svg:halo:mender:2200"),
    "arm_volt_line": ("VOLT LINE", "VOLT LINE", 2, 2, "gear", "svg:halo:volt:0330"),
    "arm_phase_runner": ("PHASE RUNNER", "PHASE RUNNER", 2, 2, "gear", "svg:halo:phase:0100"),
    "arm_bulwark_assault": ("BULWARK ASSAULT", "BULWARK", 2, 2, "gear", "svg:halo:bulwark:3330"),
    "arm_mender_medic": ("MENDER MEDIC", "MENDER MEDIC", 2, 2, "gear", "svg:halo:mender:1311"),
    "rig_sling": ("SLING RIG", "SLING RIG", 2, 2, "gear", "svg:rig:1"),
    "rig_patrol": ("PATROL RIG", "PATROL RIG", 3, 2, "gear", "svg:rig:2"),
    "bag_satchel": ("SATCHEL", "SATCHEL", 2, 3, "gear", "prop_backpack.png"),
    "bag_daypack": ("DAYPACK", "DAYPACK", 3, 3, "gear", "prop_backpack.png"),
    # keys (loot.ron)
    "key_r1e10": ("UNIT R1-E10 KEY", "R1-E10", 1, 1, "key", "svg:key"),
    "key_r3e05": ("UNIT R3-E05 KEY", "R3-E05", 1, 1, "key", "svg:key"),
}
WEIGHT = {"arm_mender_scout": "L", "arm_volt_line": "M", "arm_phase_runner": "L", "arm_bulwark_assault": "H",
          "arm_mender_medic": "M"}
TIER_COL = ["#3A434C", "#D9E0EA", "#2F7BFF", "#9B4DFF", "#FFA51F"]

# ---------------------------------------------------------------------------------------------- flat stand-in icons

BONE = "#E9E4D8"


def svg_icon(key):
    parts = key.split(":")
    k = parts[1]
    s = f'stroke="{BONE}" stroke-width="2.6" stroke-linejoin="round" stroke-linecap="round"'
    if k == "rounds":
        out = ""
        for i, x in enumerate((18, 32, 46)):
            out += (f'<rect x="{x - 5}" y="22" width="10" height="28" rx="1.5" fill="#C99A3E" {s}/>'
                    f'<path d="M{x - 5} 22 L{x - 5} 17 Q{x} 6 {x + 5} 17 L{x + 5} 22 Z" fill="#E8C27A" {s}/>')
        return f'<svg viewBox="0 0 64 64">{out}<rect x="10" y="50" width="44" height="5" fill="{BONE}" opacity=".5"/></svg>'
    if k == "shells":
        out = ""
        for x in (20, 44):
            out += (f'<rect x="{x - 8}" y="14" width="16" height="30" rx="2" fill="#C2413A" {s}/>'
                    f'<rect x="{x - 8}" y="40" width="16" height="10" fill="#C99A3E" {s}/>')
        return f'<svg viewBox="0 0 64 64">{out}</svg>'
    if k == "gauze":
        return (f'<svg viewBox="0 0 64 64"><rect x="28" y="18" width="28" height="16" fill="#ECE7DB" {s}/>'
                f'<circle cx="26" cy="34" r="16" fill="#ECE7DB" {s}/><circle cx="26" cy="34" r="6" fill="#B8B2A6" {s}/>'
                f'<path d="M36 22 h16 M36 28 h16" stroke="#B8B2A6" stroke-width="1.6"/></svg>')
    if k == "dressing":
        return (f'<svg viewBox="0 0 64 64"><rect x="10" y="14" width="44" height="36" rx="5" fill="#38505C" {s}/>'
                f'<path d="M32 22 v20 M22 32 h20" stroke="#FF6B6B" stroke-width="6" stroke-linecap="butt"/></svg>')
    if k == "arcpatch":
        return (f'<svg viewBox="0 0 64 64"><path d="M32 6 L54 19 L54 45 L32 58 L10 45 L10 19 Z" fill="#163A40" '
                f'stroke="#38F0D8" stroke-width="2.6"/><path d="M35 14 L23 35 L32 35 L28 50 L42 27 L33 27 Z" '
                f'fill="#38F0D8"/></svg>')
    if k == "trauma":
        return (f'<svg viewBox="0 0 128 64"><rect x="10" y="16" width="108" height="40" rx="6" fill="#E9E4D8" {s}/>'
                f'<path d="M48 16 v-6 h32 v6" fill="none" {s}/><rect x="10" y="30" width="108" height="5" fill="#C8C1B3"/>'
                f'<path d="M64 24 v24 M52 36 h24" stroke="#E5484D" stroke-width="7"/></svg>')
    if k == "halocell":
        return (f'<svg viewBox="0 0 64 128"><ellipse cx="32" cy="18" rx="22" ry="7" fill="none" stroke="#38F0D8" '
                f'stroke-width="3"/><rect x="18" y="30" width="28" height="84" rx="5" fill="#25323A" {s}/>'
                f'<rect x="26" y="25" width="12" height="6" fill="{BONE}"/>'
                + "".join(f'<rect x="23" y="{40 + i * 17}" width="18" height="11" fill="#38F0D8" opacity="{1 - i * .18}"/>'
                          for i in range(4)) + '</svg>')
    if k == "smoke":
        return (f'<svg viewBox="0 0 64 64"><rect x="20" y="16" width="24" height="40" rx="4" fill="#8A949C" {s}/>'
                f'<rect x="20" y="26" width="24" height="7" fill="#38F0D8"/><path d="M26 16 v-6 h12 v6" fill="none" {s}/>'
                f'<path d="M38 12 l10 8 v16" fill="none" {s}/></svg>')
    if k == "molotov":
        return (f'<svg viewBox="0 0 64 128"><path d="M24 40 L24 30 L40 30 L40 40 Q52 52 50 70 L50 114 Q50 120 44 120 '
                f'L20 120 Q14 120 14 114 L14 70 Q12 52 24 40 Z" fill="#5E7A3A" {s}/><rect x="25" y="16" width="14" '
                f'height="16" fill="#D9C7A0" {s}/><path d="M32 16 Q24 6 32 0 Q40 6 32 16" fill="#FF9F43"/>'
                f'<rect x="14" y="82" width="36" height="16" fill="#C9B07A" opacity=".8"/></svg>')
    if k == "frag":
        return (f'<svg viewBox="0 0 64 64"><ellipse cx="30" cy="38" rx="16" ry="19" fill="#4C5A3A" {s}/>'
                f'<path d="M14 38 h32 M30 19 v38" stroke="#2E3624" stroke-width="2"/><rect x="25" y="12" width="12" '
                f'height="8" fill="#8A949C" {s}/><path d="M37 14 Q52 16 48 34" fill="none" {s}/></svg>')
    if k == "emp":
        return (f'<svg viewBox="0 0 64 64"><ellipse cx="32" cy="24" rx="22" ry="8" fill="#3E4A55" {s}/>'
                f'<path d="M10 24 v14 Q32 54 54 38 v-14" fill="#2A333B" {s}/><path d="M35 26 L26 40 L33 40 L29 52 '
                f'L41 35 L34 35 Z" fill="#6FB6FF" transform="translate(0,-8)"/></svg>')
    if k == "gas":
        return (f'<svg viewBox="0 0 64 64"><rect x="18" y="14" width="28" height="42" rx="5" fill="#59624A" {s}/>'
                f'<rect x="18" y="28" width="28" height="12" fill="#A7D84B"/><circle cx="26" cy="34" r="2.5" fill="#2A2F22"/>'
                f'<circle cx="32" cy="34" r="2.5" fill="#2A2F22"/><circle cx="38" cy="34" r="2.5" fill="#2A2F22"/>'
                f'<path d="M26 14 v-5 h12 v5" fill="none" {s}/></svg>')
    if k == "key":
        return (f'<svg viewBox="0 0 64 64"><rect x="8" y="22" width="24" height="22" rx="5" fill="#F2B630" {s}/>'
                f'<circle cx="20" cy="33" r="4" fill="#1B1F24"/><path d="M32 33 h22 M46 33 v8 M52 33 v6" fill="none" {s}/>'
                f'</svg>')
    if k == "rig":
        n = int(parts[2])
        pouches = "".join(f'<rect x="{20 + i * 15}" y="40" width="12" height="18" rx="2" fill="#5D6A44" {s}/>'
                          for i in range(2 + n))
        w = 40 + (2 + n) * 15
        return (f'<svg viewBox="0 0 {w + 10} 70"><path d="M14 8 L30 8 L36 22 L{w - 26} 22 L{w - 20} 8 L{w - 4} 8 '
                f'L{w} 62 L10 62 Z" fill="#3B4530" {s}/>{pouches}</svg>')
    if k == "halo":
        core, tiers = parts[2], [int(c) for c in parts[3]]
        best = max(tiers)
        col = TIER_COL[best]
        if core == "mender":
            ring = (f'<ellipse cx="32" cy="26" rx="26" ry="10" fill="none" stroke="{col}" stroke-width="3"/>'
                    f'<ellipse cx="32" cy="26" rx="19" ry="7" fill="none" stroke="{col}" stroke-width="2" opacity=".8"/>')
        elif core == "volt":
            teeth = "".join(f'<path d="M{8 + i * 8} {24 - (2 if i % 2 else 0)} l3 -7 l3 7" fill="{col}"/>' for i in range(7))
            ring = f'<ellipse cx="32" cy="26" rx="25" ry="9" fill="none" stroke="{col}" stroke-width="4"/>{teeth}'
        elif core == "phase":
            ring = (f'<path d="M14 33 A26 10 0 1 1 50 33" fill="none" stroke="{col}" stroke-width="3.5" '
                    f'stroke-linecap="round"/>')
        else:  # bulwark: a faceted hexagonal ring
            ring = (f'<path d="M8 26 L18 17 L46 17 L56 26 L46 35 L18 35 Z" fill="none" stroke="{col}" '
                    f'stroke-width="5"/>')
        pips = "".join(f'<rect x="{9 + i * 12}" y="46" width="10" height="7" fill="{TIER_COL[t]}"/>'
                       for i, t in enumerate(tiers))
        labels = "".join(f'<text x="{14 + i * 12}" y="61" font-size="6.5" fill="{BONE}" text-anchor="middle" '
                         f'font-family="BarlowC">{z}</text>' for i, z in enumerate("HTAL"))
        return f'<svg viewBox="0 0 64 64">{ring}{pips}{labels}</svg>'
    return '<svg viewBox="0 0 64 64"></svg>'


def art_html(item_id, cls="art", rot=False):
    art = ITEMS[item_id][5]
    style = ""
    if rot:
        style = ' style="transform:rotate(90deg)"'
    if art.startswith("svg:"):
        return f'<div class="{cls} svgart"{style}>{svg_icon(art)}</div>'
    return f'<img class="{cls}" src="../img/{art}"{style}>'


# ---------------------------------------------------------------------------------------------- pieces

def esc(t):
    return t.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;")


EST_LEVEL = {"FULL": 1.0, "NEAR FULL": .92, ">HALF": .72, "~HALF": .5, "<HALF": .28, "LOW": .1, "EMPTY": 0}


def tile(t, ox=0, oy=0):
    """One item in a grid: t = dict(id, x, y, rot, count, est, ammo, state, name)."""
    iid = t["id"]
    name, short, w, h, cat, _ = ITEMS[iid]
    if t.get("rot"):
        w, h = h, w
    x, y = t["x"] * PITCH + ox, t["y"] * PITCH + oy
    st = t.get("state", "")
    inner = art_html(iid, rot=t.get("rot", False) and w != h and ITEMS[iid][2] != ITEMS[iid][3])
    label = t.get("name", short)
    inner += f'<span class="tn">{label}</span>'
    if "count" in t:
        inner += f'<span class="tc">{t["count"]}</span>'
    if "est" in t:
        lvl = EST_LEVEL[t["est"]]
        inner += (f'<span class="te">{esc(t["est"])}</span><span class="tlvl"><i style="height:{lvl * 100:.0f}%"></i></span>')
    if "ammo" in t:
        inner += f'<span class="ta">{t["ammo"]}</span>'
    if iid in WEIGHT:
        inner += f'<span class="tw">{WEIGHT[iid]}</span>'
    if "badge" in t:
        inner += f'<span class="tb">{t["badge"]}</span>'
        st += " hasb"
    if w == 1 and h == 1:
        st += " s1"
    return (f'<div class="tile {st}" style="--cat:{CAT[cat]};left:{x}px;top:{y}px;width:{w * PITCH - 4}px;'
            f'height:{h * PITCH - 4}px">{inner}</div>')


def grid(cols, rows, items, extra="", cls="", hl=None):
    cells = "".join(f'<div class="cell" style="left:{c * PITCH}px;top:{r * PITCH}px"></div>'
                    for r in range(rows) for c in range(cols))
    hls = ""
    for (c, r, kind) in (hl or []):
        hls += f'<div class="cell hl {kind}" style="left:{c * PITCH}px;top:{r * PITCH}px"></div>'
    tiles = "".join(tile(t) for t in items)
    return (f'<div class="grid {cls}" style="width:{cols * PITCH - 4}px;height:{rows * PITCH - 4}px">'
            f'{cells}{hls}{tiles}{extra}</div>')


def pack(cols, items, start_rows=80):
    """First-fit packer (the TIDY idea): items in order, each at the first free spot, row by row."""
    occ = [[False] * cols for _ in range(start_rows)]
    out = []
    for t in items:
        _, _, w, h, _, _ = ITEMS[t["id"]]
        if t.get("rot"):
            w, h = h, w
        placed = False
        for r in range(start_rows - h + 1):
            for c in range(cols - w + 1):
                if all(not occ[r + j][c + i] for j in range(h) for i in range(w)):
                    for j in range(h):
                        for i in range(w):
                            occ[r + j][c + i] = True
                    out.append(dict(t, x=c, y=r))
                    placed = True
                    break
            if placed:
                break
    used = sum(v for row in occ for v in row)
    return out, used


def chip(text, kind=""):
    return f'<span class="chip {kind}">{text}</span>'


def key(k):
    return f'<span class="key">{k}</span>'


PART_ABBR = [("OPTIC", "OPT"), ("STOCK", "STK"), ("MAG", "MAG"), ("UNDER", "UND"), ("SIDE", "SID"), ("MUZZLE", "MZL")]


def part_chips(filled):
    return "".join(f'<span class="pc{" on" if f else ""}">{a}</span>' for (_, a), f in zip(PART_ABBR, filled))


def weapon_port(x, y, w, h, slot, num, gun_img, name, preset, filled, est, ammo, extra="", state="", pts=None):
    if state in ("empty", "target"):
        body = extra if state == "target" else f'<div class="emptytxt">{name}</div>'
        return (f'<div class="port empty {state}" style="left:{x}px;top:{y}px;width:{w}px;height:{h}px">'
                f'<div class="pl">{slot} {key(num)}</div>{body}</div>')
    ptsh = f'<span class="chip pts" style="position:absolute;left:150px;top:6px">{pts}</span>' if pts else ""
    return f"""<div class="port {state}" style="left:{x}px;top:{y}px;width:{w}px;height:{h}px">
  <div class="pl">{slot} {key(num)}</div>
  <img class="pgun" src="../img/{gun_img}">
  <div class="pinfo">
    <div class="pname">{name}</div>
    <div class="row" style="gap:6px;margin-top:3px"><span class="preset">PRESET {preset} ▾</span></div>
    <div class="row" style="gap:3px;margin-top:7px">{part_chips(filled)}</div>
  </div>
  <div class="pmag"><span class="tlvl big"><i style="height:{EST_LEVEL[est] * 100:.0f}%"></i></span>
    <div><div class="pmagw">{esc(est)}</div><div class="pmaga">{ammo}</div></div></div>
  <span class="btn edit">EDIT ▸</span>{ptsh}{extra}
</div>"""


def small_port(x, y, w, h, label, item_id, name, sub, state="", art=None, extra=""):
    pic = art if art is not None else (art_html(item_id, "sart") if item_id else "")
    return f"""<div class="port small {state}" style="left:{x}px;top:{y}px;width:{w}px;height:{h}px">
  <div class="pl">{label}</div>{pic}
  <div class="sname">{name}</div><div class="ssub">{sub}</div>{extra}</div>"""


def ring(cx, cy, r_out, n, active, items, label, keycap, title, locked_label=""):
    """A quick ring: n sockets clockwise from the top, the first `active` usable; items = list of (id, count)."""
    S = 2 * r_out + 52
    r = r_out
    socks = ""
    for i in range(n):
        a = -math.pi / 2 + 2 * math.pi * i / n
        sx, sy = S / 2 + r * math.cos(a) - 26, S / 2 + r * math.sin(a) - 26
        if i < active:
            it = items[i] if i < len(items) else None
            if it:
                iid, cnt = it[0], it[1]
                st = it[2] if len(it) > 2 else ""
                socks += (f'<div class="sock {st}" style="left:{sx:.0f}px;top:{sy:.0f}px;--cat:{CAT[ITEMS[iid][4]]}">'
                          f'{art_html(iid, "sockart")}<span class="sc">{cnt}</span><span class="sn">{i + 1}</span></div>')
            else:
                socks += f'<div class="sock emptys" style="left:{sx:.0f}px;top:{sy:.0f}px"><span class="sn">{i + 1}</span></div>'
        else:
            socks += f'<div class="sock off" style="left:{sx:.0f}px;top:{sy:.0f}px"><span class="lk">✕</span></div>'
    return f"""<div class="ringwrap" style="left:{cx - S / 2:.0f}px;top:{cy - S / 2:.0f}px;width:{S:.0f}px;height:{S:.0f}px">
  <svg class="ringsvg" viewBox="0 0 {S:.0f} {S:.0f}"><circle cx="{S / 2:.0f}" cy="{S / 2:.0f}" r="{r}" fill="none"
   stroke="rgba(255,255,255,.14)" stroke-width="2"/><circle cx="{S / 2:.0f}" cy="{S / 2:.0f}" r="{r - 34}" fill="rgba(0,0,0,.25)"
   stroke="rgba(56,240,216,.25)" stroke-width="1"/></svg>
  {socks}
  <div class="rc"><div>{key(keycap)}</div><div class="rct">{title}</div><div class="rcs">{label}</div></div>
</div>"""


def pouch(x, y, num, item_id=None, est=None, ammo=None, state="", note=""):
    if state == "off":
        return (f'<div class="pouch off" style="left:{x}px;top:{y}px"><span class="pn">{num}</span>'
                f'<span class="lk">✕</span><span class="pnote">{note}</span></div>')
    if item_id is None:
        return f'<div class="pouch" style="left:{x}px;top:{y}px"><span class="pn">{num}</span><span class="pnote">EMPTY</span></div>'
    lvl = EST_LEVEL[est]
    return f"""<div class="pouch {state}" style="left:{x}px;top:{y}px;--cat:{CAT['mag']}"><span class="pn">{num}</span>
  {art_html(item_id, "pouchart")}<span class="tlvl"><i style="height:{lvl * 100:.0f}%"></i></span>
  <span class="pest">{esc(est)}</span><span class="ta">{ammo}</span>{note}</div>"""


def section(x, y, w, title, sub="", right=""):
    return (f'<div class="sec" style="left:{x}px;top:{y}px;width:{w}px"><span class="label">{title}</span>'
            f'<span class="secsub">{sub}</span><span class="grow"></span>{right}</div>')


def hints(items):
    return ('<div class="hints">' + "".join(f'<span class="hint">{k}<b>{t}</b></span>' for k, t in items) + '</div>')


HINTS = [(key("LMB"), "drag"), (key("R"), "rotate"), (key("SHIFT") + "+click", "quick move"),
         (key("ALT") + "+drag", "split"), (key("CTRL") + "+click", "select"), ("double-click", "equip · open · edit"),
         (key("RMB"), "more")]

# ---------------------------------------------------------------------------------------------- css

CSS = """
*{box-sizing:border-box;margin:0;padding:0}
html,body{width:1920px;height:1080px;overflow:hidden}
body{font-family:'Barlow',sans-serif;font-size:16px;color:var(--ink);background:#0B0F13;-webkit-font-smoothing:antialiased}
:root{--ink:#EEEAE2;--ink2:#9AA4AD;--ink3:#69747E;--line:rgba(255,255,255,.10);--teal:#38F0D8;--teal2:#9FFFF0;
      --warn:#FF5A5F;--amber:#FFC062;--ok:#7BE38A}
.screen{position:relative;width:1920px;height:1080px;overflow:hidden}
.bg{position:absolute;inset:-20px;background-size:cover;background-position:center}
.veil{position:absolute;inset:0;background:rgba(5,8,10,.66)}
.row{display:flex;align-items:center}.grow{flex:1}
.disp{font-family:'BarlowC';text-transform:uppercase;letter-spacing:.04em}
.label{font-family:'BarlowC';font-weight:700;font-size:16px;letter-spacing:.16em;text-transform:uppercase;color:var(--ink2)}
.help{font-size:14px;color:var(--ink2);line-height:1.35}
.panel{position:absolute;background:rgba(13,18,23,.88);border:1px solid var(--line);
  clip-path:polygon(0 0,calc(100% - 22px) 0,100% 22px,100% 100%,22px 100%,0 calc(100% - 22px))}
.topbar{position:absolute;left:64px;right:64px;top:36px;height:64px;display:flex;align-items:center;gap:22px}
.title{font-family:'BarlowC';font-weight:700;font-size:50px;text-transform:uppercase;letter-spacing:.03em;
  text-shadow:0 0 24px rgba(56,240,216,.25)}
.seg{display:inline-flex;border:1px solid rgba(255,255,255,.18)}
.seg span{font-family:'BarlowC';font-weight:700;font-size:17px;letter-spacing:.06em;text-transform:uppercase;
  padding:0 16px;height:40px;display:flex;align-items:center;color:var(--ink2)}
.seg span.on{background:rgba(56,240,216,.16);color:var(--teal2);box-shadow:inset 0 -3px 0 var(--teal)}
.btn{font-family:'BarlowC';font-weight:700;text-transform:uppercase;letter-spacing:.08em;font-size:19px;
  display:inline-flex;align-items:center;gap:10px;padding:0 20px;height:44px;background:rgba(255,255,255,.06);
  color:var(--ink);border:1px solid rgba(255,255,255,.22);
  clip-path:polygon(0 0,calc(100% - 10px) 0,100% 10px,100% 100%,10px 100%,0 calc(100% - 10px))}
.btn.primary{background:var(--teal);color:#062421;border:0;box-shadow:0 0 30px rgba(56,240,216,.45)}
.btn.sm{height:34px;font-size:16px;padding:0 14px}
.key{font-family:'BarlowC';font-weight:700;font-size:13px;padding:1px 6px;border:1px solid rgba(255,255,255,.35);
  border-radius:3px;letter-spacing:.06em;color:var(--ink)}
.btn.primary .key{border-color:#062421;color:#062421}
.chip{font-family:'BarlowC';font-weight:700;font-size:13px;letter-spacing:.1em;text-transform:uppercase;padding:3px 8px;
  display:inline-block;background:rgba(255,255,255,.08);color:var(--ink);border:1px solid rgba(255,255,255,.16);white-space:nowrap}
.chip.teal{background:rgba(56,240,216,.16);color:var(--teal2);border-color:rgba(56,240,216,.6)}
.chip.acc{background:var(--accsoft);color:var(--acc);border-color:var(--acc)}
.chip.warn{background:rgba(255,90,95,.14);color:#FF9A9D;border-color:rgba(255,90,95,.6)}
.chip.amber{background:rgba(255,181,71,.12);color:var(--amber);border-color:rgba(255,181,71,.55)}
.chip.miss{background:repeating-linear-gradient(-45deg,rgba(255,90,95,.22) 0 6px,rgba(255,90,95,.06) 6px 12px);
  color:#FFB3B5;border-color:rgba(255,90,95,.65)}
.chip.pts{background:rgba(255,255,255,.04);color:var(--amber);border-color:rgba(255,181,71,.4)}
.modetag{font-family:'BarlowC';font-weight:700;font-size:17px;letter-spacing:.14em;text-transform:uppercase;color:var(--acc);
  padding:8px 14px;border:1px solid var(--acc);background:var(--accsoft)}
.kitpick{display:flex;align-items:center;gap:10px;padding:0 14px;height:44px;border:1px solid rgba(255,255,255,.2);
  background:rgba(0,0,0,.3);font-family:'BarlowC';font-weight:700;font-size:19px;letter-spacing:.06em}
.kitpick small{font-size:13px;color:var(--ink2);letter-spacing:.14em}
/* the frame column */
.stage{position:absolute;overflow:hidden;
  background:radial-gradient(ellipse at 50% 58%,var(--accglow),transparent 55%),
             radial-gradient(ellipse at 50% 40%,#1A2630,#0B0F13 75%);
  border:1px solid var(--line);
  clip-path:polygon(0 0,calc(100% - 22px) 0,100% 22px,100% 100%,22px 100%,0 calc(100% - 22px))}
.stand{position:absolute;border-radius:50%;background:radial-gradient(ellipse,var(--accglow2),transparent 70%)}
.robot{position:absolute;filter:drop-shadow(0 14px 18px rgba(0,0,0,.55))}
.leaders{position:absolute;left:0;top:0;pointer-events:none}
.port{position:absolute;background:rgba(9,13,17,.84);border:1px solid rgba(255,255,255,.16);
  clip-path:polygon(0 0,calc(100% - 14px) 0,100% 14px,100% 100%,14px 100%,0 calc(100% - 14px))}
.port .pl{position:absolute;left:12px;top:8px;font-family:'BarlowC';font-weight:700;font-size:13px;letter-spacing:.18em;
  color:var(--ink2)}
.port .pgun{position:absolute;left:12px;top:28px;width:230px;height:76px;object-fit:contain}
.port .pinfo{position:absolute;left:256px;top:22px}
.port .pname{font-family:'BarlowC';font-weight:700;font-size:25px;letter-spacing:.03em}
.preset{font-family:'BarlowC';font-weight:700;font-size:14px;letter-spacing:.08em;color:var(--acc);padding:2px 7px;
  border:1px solid var(--acc);background:var(--accsoft)}
.pc{font-family:'BarlowC';font-weight:700;font-size:11px;letter-spacing:.06em;width:34px;text-align:center;padding:3px 0;
  color:var(--ink3);border:1px solid rgba(255,255,255,.12)}
.pc.on{color:var(--teal2);border-color:rgba(56,240,216,.55);background:rgba(56,240,216,.10)}
.port .pmag{position:absolute;right:104px;top:30px;display:flex;gap:8px;align-items:center}
.pmagw{font-family:'BarlowC';font-weight:700;font-size:17px;letter-spacing:.06em}
.pmaga{font-family:'BarlowC';font-weight:700;font-size:13px;color:var(--amber);letter-spacing:.08em}
.port .edit{position:absolute;right:12px;top:32px;height:40px;font-size:17px;padding:0 14px;
  background:rgba(56,240,216,.14);color:var(--teal2);border-color:rgba(56,240,216,.6)}
.port.small .sart{position:absolute;left:10px;top:28px;width:58px;height:50px;object-fit:contain}
.port.small .svgart.sart svg{width:100%;height:100%}
.port.small .sname{position:absolute;left:76px;top:30px;font-family:'BarlowC';font-weight:700;font-size:20px;letter-spacing:.03em}
.port.small .ssub{position:absolute;left:76px;top:56px;font-size:12.5px;color:var(--ink2);line-height:1.25;right:8px}
.port.empty{background:rgba(9,13,17,.55);border:1px dashed rgba(255,255,255,.28)}
.port .emptytxt{position:absolute;left:12px;top:36px;font-family:'BarlowC';font-weight:600;font-size:18px;color:var(--ink3);
  letter-spacing:.06em}
.port.target{border:2px solid var(--teal);box-shadow:0 0 0 3px rgba(56,240,216,.25),0 0 34px rgba(56,240,216,.45);
  background:rgba(56,240,216,.10)}
.port.locked{opacity:.55}
.port.sel{border-color:var(--teal);box-shadow:inset 0 0 0 1px var(--teal)}
.fplate{position:absolute}
.fname{font-family:'BarlowC';font-weight:700;font-size:44px;line-height:.95;letter-spacing:.02em}
.swatch{display:inline-block;width:24px;height:24px;border:1px solid rgba(255,255,255,.3)}
.swatch.on{box-shadow:0 0 0 2px #0B0F13,0 0 0 4px var(--acc)}
/* grids and tiles */
.art{display:block;width:100%;height:100%;object-fit:contain}
.svgart svg{width:100%;height:100%;display:block}
.grid{position:absolute}
.cell{position:absolute;width:52px;height:52px;background:rgba(255,255,255,.035);border:1px solid rgba(255,255,255,.05)}
.cell.hl.fit{background:rgba(56,240,216,.22);border-color:rgba(56,240,216,.8)}
.cell.hl.no{background:rgba(255,90,95,.2);border-color:rgba(255,90,95,.7)}
.cell.hl.origin{background:transparent;border:1px dashed rgba(255,255,255,.35)}
.tile{position:absolute;background:linear-gradient(160deg,#202B33,#141B21);border:1px solid rgba(255,255,255,.15);overflow:hidden}
.tile::before{content:'';position:absolute;left:0;top:0;right:0;height:2px;background:var(--cat);opacity:.85}
.tile .art{position:absolute;left:4px;top:12px;width:calc(100% - 8px);height:calc(100% - 16px);object-fit:contain}
.tile .svgart.art svg{width:100%;height:100%}
.tile .tn{position:absolute;left:4px;top:4px;font-family:'BarlowC';font-weight:600;font-size:10.5px;line-height:1;
  letter-spacing:.06em;color:#C9D1D8;white-space:nowrap}
.tile .tc{position:absolute;right:4px;bottom:3px;font-family:'BarlowC';font-weight:700;font-size:14px;line-height:1;color:#fff;
  text-shadow:0 1px 2px #000}
.tile .te{position:absolute;right:10px;bottom:4px;font-family:'BarlowC';font-weight:700;font-size:10.5px;line-height:1;
  color:var(--ink);text-shadow:0 1px 2px #000}
.tile .ta,.pouch .ta{position:absolute;left:3px;bottom:3px;font-family:'BarlowC';font-weight:700;font-size:10px;line-height:1;
  padding:2px 3px;background:rgba(0,0,0,.6);color:var(--amber)}
.tile .tw{position:absolute;right:4px;top:3px;font-family:'BarlowC';font-weight:700;font-size:11px;padding:1px 4px;
  background:rgba(255,255,255,.12);color:var(--ink)}
.tile .tb{position:absolute;right:3px;top:3px;font-family:'BarlowC';font-weight:700;font-size:11px;padding:1px 5px;
  color:var(--amber);background:rgba(0,0,0,.6);border:1px solid rgba(255,181,71,.5)}
.tlvl{position:absolute;right:3px;top:14px;bottom:3px;width:4px;background:rgba(255,255,255,.12);display:flex;
  flex-direction:column;justify-content:flex-end}
.tlvl i{display:block;width:100%;background:var(--amber)}
.tlvl.big{position:relative;right:auto;top:auto;bottom:auto;width:7px;height:46px}
.tile.s1 .te{display:none}
.tile.s1.hasb .tn{display:none}
.tile.sel{border:2px solid var(--teal);box-shadow:0 0 18px rgba(56,240,216,.55);z-index:3}
.tile.multi{background:linear-gradient(160deg,rgba(56,240,216,.30),rgba(56,240,216,.08));border-color:rgba(56,240,216,.7)}
.tile.dim{opacity:.22}
.tile.new{border-color:var(--amber);box-shadow:inset 0 0 0 1px var(--amber)}
.tile.ghost{opacity:.82;border:2px solid var(--teal);box-shadow:0 18px 40px rgba(0,0,0,.6),0 0 30px rgba(56,240,216,.45);z-index:9}
.tile.miss{background:repeating-linear-gradient(-45deg,rgba(255,90,95,.16) 0 7px,rgba(255,90,95,.04) 7px 14px);
  border:1px dashed rgba(255,90,95,.7)}
.tile.scan{background:repeating-linear-gradient(0deg,rgba(56,240,216,.10) 0 2px,transparent 2px 6px),#11181D;
  border:1px solid rgba(56,240,216,.35)}
.tile.scan .art,.tile.scan .tn{visibility:hidden}
.tile.unknown{background:repeating-linear-gradient(0deg,rgba(255,255,255,.04) 0 2px,transparent 2px 7px),#0F1418;
  border:1px solid rgba(255,255,255,.06)}
.tile.unknown .art,.tile.unknown .tn,.tile.unknown .tc{visibility:hidden}
.sec{position:absolute;display:flex;align-items:baseline;gap:10px}
.secsub{font-size:13px;color:var(--ink3)}
.subpanel{position:absolute;background:rgba(255,255,255,.025);border:1px solid rgba(255,255,255,.07)}
/* rig */
.pouch{position:absolute;width:70px;height:124px;background:rgba(255,255,255,.035);border:1px solid rgba(255,255,255,.12)}
.pouch::before{content:'';position:absolute;left:0;top:0;right:0;height:2px;background:var(--cat,transparent)}
.pouch .pn{position:absolute;left:5px;top:4px;font-family:'BarlowC';font-weight:700;font-size:15px;color:var(--ink2)}
.pouch .pouchart{position:absolute;left:8px;top:22px;width:46px;height:70px;object-fit:contain}
.pouch .tlvl{top:22px;bottom:30px}
.pouch .pest{position:absolute;right:4px;bottom:5px;font-family:'BarlowC';font-weight:700;font-size:11.5px}
.pouch .ta{bottom:22px}
.pouch.off{background:repeating-linear-gradient(-45deg,rgba(255,255,255,.03) 0 6px,transparent 6px 12px);
  border:1px dashed rgba(255,255,255,.14)}
.pouch .lk,.sock .lk{position:absolute;left:0;right:0;top:44%;text-align:center;color:var(--ink3);font-size:14px}
.pouch .pnote{position:absolute;left:0;right:0;bottom:8px;text-align:center;font-family:'BarlowC';font-weight:600;
  font-size:10.5px;letter-spacing:.06em;color:var(--ink3)}
.pouch.sel{border:2px solid var(--teal);box-shadow:0 0 16px rgba(56,240,216,.45)}
.ringwrap{position:absolute}
.ringsvg{position:absolute;inset:0;width:100%;height:100%}
.sock{position:absolute;width:52px;height:52px;border-radius:50%;background:#18222A;border:1px solid rgba(255,255,255,.2)}
.sock::after{content:'';position:absolute;inset:-1px;border-radius:50%;border-top:2px solid var(--cat,transparent)}
.sock .sockart{position:absolute;left:9px;top:9px;width:34px;height:34px;object-fit:contain}
.sock .svgart.sockart svg{width:100%;height:100%}
.sock .sc{position:absolute;right:-4px;bottom:-4px;font-family:'BarlowC';font-weight:700;font-size:13px;padding:0 4px;
  background:#0B0F13;border:1px solid rgba(255,255,255,.25);border-radius:8px}
.sock .sn{position:absolute;left:-6px;top:-6px;font-family:'BarlowC';font-weight:700;font-size:11px;color:var(--ink3)}
.sock.off{background:transparent;border:1px dashed rgba(255,255,255,.16)}
.sock.emptys{background:rgba(255,255,255,.03);border:1px dashed rgba(255,255,255,.3)}
.sock.sel{border:2px solid var(--teal);box-shadow:0 0 14px rgba(56,240,216,.5)}
.rc{position:absolute;left:50%;top:50%;transform:translate(-50%,-50%);text-align:center}
.rct{font-family:'BarlowC';font-weight:700;font-size:15px;letter-spacing:.12em;margin-top:4px}
.rcs{font-size:11px;color:var(--ink3);margin-top:1px}
.linkp{border:1px solid rgba(56,240,216,.55);box-shadow:0 0 26px rgba(56,240,216,.22),inset 0 0 18px rgba(56,240,216,.08)}
/* source column */
.filters{position:absolute;display:flex;gap:6px;flex-wrap:wrap}
.f{font-family:'BarlowC';font-weight:700;font-size:12.5px;letter-spacing:.07em;padding:3px 6px;color:var(--ink2);
  border:1px solid rgba(255,255,255,.14)}
.f b{color:var(--ink3);font-weight:600;margin-left:4px}
.f.on{color:var(--teal2);border-color:rgba(56,240,216,.6);background:rgba(56,240,216,.12)}
.search{position:absolute;height:34px;border:1px solid rgba(255,255,255,.2);background:rgba(0,0,0,.35);display:flex;
  align-items:center;padding:0 10px;font-size:14px;color:var(--ink3);gap:8px}
.scroll{position:absolute;width:6px;background:rgba(255,255,255,.06)}
.scroll i{position:absolute;left:0;right:0;background:rgba(255,255,255,.3)}
.hints{position:absolute;left:64px;bottom:26px;display:flex;gap:22px;align-items:center}
.hint{font-size:14px;color:var(--ink2);display:flex;gap:7px;align-items:center}
.hint b{font-weight:600;color:var(--ink)}
.pop{position:absolute;background:#0E1419;border:1px solid rgba(56,240,216,.6);box-shadow:0 16px 40px rgba(0,0,0,.6),
  0 0 24px rgba(56,240,216,.2);z-index:20;padding:12px 14px}
.callout{position:absolute;font-family:'BarlowC';font-weight:700;font-size:14px;letter-spacing:.1em;padding:4px 9px;
  background:rgba(9,13,17,.9);border:1px solid rgba(255,255,255,.25);white-space:nowrap}
.callout b{color:var(--ink2);font-weight:700;margin-right:6px}
.callout.on{border-color:var(--teal);color:var(--teal2);box-shadow:0 0 18px rgba(56,240,216,.45)}
.bar{position:relative;height:10px;background:rgba(255,255,255,.08)}
.bar i{position:absolute;left:0;top:0;bottom:0;background:var(--teal);box-shadow:0 0 10px rgba(56,240,216,.6)}
.bar u{position:absolute;top:-3px;bottom:-3px;width:2px;background:rgba(255,255,255,.55)}
.good{color:var(--ok)}.bad{color:#FF8C8F}
"""

ACCENTS = {
    # R6 REARVIEW: olive with the teal optics
    "r6": "--acc:#B5C46A;--accsoft:rgba(157,176,90,.14);--accglow:rgba(122,140,58,.42);--accglow2:rgba(157,176,90,.5)",
    # C3 WORKFRAME: safety yellow on slate
    "c3": "--acc:#F2B630;--accsoft:rgba(242,182,48,.13);--accglow:rgba(196,140,24,.36);--accglow2:rgba(242,182,48,.45)",
}

# ---------------------------------------------------------------------------------------------- the frame column


def frame_column(fr, ports_html, plate_html, halo_tiers, halo_core, weight_cells, x0=64, y0=132, w=640, h=868,
                 robot_h=372, robot_top=136, lines=None):
    img = f"frame_{fr}.png"
    iw, ih = img_size(img)
    rw = iw * robot_h / ih
    cx = w / 2 + 10
    rx, ry = cx - rw / 2, robot_top
    # halo ring above the head
    hy = ry - 10
    twin = (f'<ellipse cx="{cx}" cy="{hy}" rx="46" ry="9" fill="none" stroke="{TIER_COL[max(halo_tiers)]}" '
            f'stroke-width="2" opacity=".7"/>' if halo_core == "mender" else "")
    cells = "".join(f'<circle cx="{cx + 70 * math.cos(a)}" cy="{hy + 14 * math.sin(a)}" r="4" fill="#38F0D8"/>'
                    for a in [0.6 + k * 2.1 for k in range(weight_cells)])
    halo_svg = (f'<ellipse cx="{cx}" cy="{hy}" rx="62" ry="13" fill="none" stroke="{TIER_COL[max(halo_tiers)]}" '
                f'stroke-width="3.5" opacity=".9" style="filter:drop-shadow(0 0 6px {TIER_COL[max(halo_tiers)]})"/>'
                f'{twin}{cells}')
    pts = {"head": (cx, hy), "chest": (cx, ry + robot_h * .33), "rshoulder": (cx - rw * .32, ry + robot_h * .26),
           "lshoulder": (cx + rw * .30, ry + robot_h * .24), "rhip": (cx - rw * .20, ry + robot_h * .55),
           "lthigh": (cx + rw * .16, ry + robot_h * .66), "back": (cx + rw * .22, ry + robot_h * .2)}
    leader = ""
    for (px, py, target) in (lines or []):
        tx, ty = pts[target]
        mx = px
        leader += (f'<path d="M{px} {py} L{mx} {ty} L{tx} {ty}" fill="none" stroke="rgba(56,240,216,.55)" '
                   f'stroke-width="1.4" stroke-dasharray="4 3"/><circle cx="{tx}" cy="{ty}" r="4.5" fill="#0B0F13" '
                   f'stroke="#38F0D8" stroke-width="2"/>')
    return f"""<div class="stage" style="left:{x0}px;top:{y0}px;width:{w}px;height:{h}px">
  <div class="stand" style="left:{cx - 170}px;top:{ry + robot_h - 40}px;width:340px;height:80px"></div>
  <img class="robot" src="../img/{img}" style="left:{rx:.0f}px;top:{ry}px;height:{robot_h}px">
  <svg class="leaders" width="{w}" height="{h}" viewBox="0 0 {w} {h}">{halo_svg}{leader}</svg>
  {plate_html}{ports_html}
</div>"""


def frame_plate(name, body, passive, swatches, x=22, y=22):
    sw = "".join(f'<span class="swatch{" on" if i == 0 else ""}" style="background:{c}"></span>' for i, c in enumerate(swatches))
    return f"""<div class="fplate" style="left:{x}px;top:{y}px;width:240px">
  <div class="label" style="color:var(--acc)">Frame</div>
  <div class="fname">{name}</div>
  <div class="help" style="margin-top:2px">{body}</div>
  <div class="help" style="margin-top:6px;color:var(--ink)">{passive}</div>
  <div class="row" style="gap:7px;margin-top:10px">{sw}</div>
  <span class="btn sm" style="margin-top:12px">Change frame ▸</span>
</div>"""


def topbar(tab, mode, right_btn="Back", kit="A · RIFLE", extra=""):
    tabs = "".join(f'<span class="{"on" if t == tab else ""}">{t}</span>' for t in ("Inventory", "Presets", "Frame"))
    kp = (f'<div class="kitpick"><small>KIT</small>{kit} ▾</div><span class="btn sm">Save kit</span>' if kit else "")
    return f"""<div class="topbar"><div class="title">{tab if tab != "Inventory" else "Inventory"}</div>
  <div class="seg">{tabs}</div>{kp}<div class="grow"></div>{extra}<span class="modetag">{mode}</span>
  <span class="btn">{right_btn}</span></div>"""


# ---------------------------------------------------------------------------------------------- screen 1: stash


STASH_ITEMS = [
    dict(id="mako_long", est="~HALF", ammo="AP I"), dict(id="hornet", est="EMPTY", ammo="—"),
    dict(id="heron", est="FULL", ammo="STD"), dict(id="mako", est="FULL", ammo="STD"),
    dict(id="bison", est="NEAR FULL", ammo="STD"), dict(id="mastiff", est="LOW", ammo="STD"),
    dict(id="arm_volt_line", state="sel"), dict(id="arm_phase_runner"), dict(id="arm_bulwark_assault"),
    dict(id="rig_sling"), dict(id="bag_satchel"),
    dict(id="optic_3x"), dict(id="optic_thermal"), dict(id="optic_reddot"), dict(id="optic_projector"),
    dict(id="stock_tube_t1"), dict(id="stock_tube_t3"), dict(id="mako_stock_light"), dict(id="ugl_launcher"),
    dict(id="supp_9mm"), dict(id="grip_t1"), dict(id="grip_t1"), dict(id="flashlight"), dict(id="comp_556_t1"),
    dict(id="comp_556_t3"),
    dict(id="mag_30", est="FULL", ammo="STD", state="multi"), dict(id="mag_30", est="FULL", ammo="STD", state="multi"),
    dict(id="mag_45", est="~HALF", ammo="AP I"), dict(id="hornet_mag_30", est="EMPTY", ammo="—"),
    dict(id="hornet_mag_30", est="EMPTY", ammo="—"), dict(id="mag_drum60", est="EMPTY", ammo="—"),
    dict(id="wren_mag_20", est="FULL", ammo="STD"),
    dict(id="r_556_std", count="60", state="sel"), dict(id="r_556_std", count="60"), dict(id="r_556_std", count="35"),
    dict(id="r_556_ap1", count="45", ammo="AP I"), dict(id="r_9_std", count="60"), dict(id="r_57_std", count="50"),
    dict(id="r_12g_std", count="24"), dict(id="r_338_ap2", count="12", ammo="AP II"), dict(id="r_50_std", count="18"),
    dict(id="gauze", count="4"), dict(id="gauze", count="2"), dict(id="field_dressing", count="2"),
    dict(id="arc_patch", count="3"), dict(id="trauma_kit", count="1"), dict(id="halo_cell", count="1"),
    dict(id="smoke", count="2"), dict(id="frag", count="1"), dict(id="gas", count="2"), dict(id="molotov", count="1"),
    dict(id="key_r1e10"),
]


def inventory_frame_ports(kind):
    """The left column's ports for the stash (R6, extraction kit), the raid (C3) and team deathmatch (R6)."""
    if kind == "stash":
        ports = small_port(400, 22, 218, 92, "HALO", "arm_mender_scout", "MENDER SCOUT",
                           "H T2 · T T2 · LIGHT · others see a light halo")
        ports += small_port(448, 214, 170, 86, "RIG", "rig_patrol", "PATROL RIG", "4 mags · 4 med · 3 throw")
        ports += small_port(448, 310, 170, 86, "BACKPACK", "bag_daypack", "DAYPACK", "5 × 4 · at risk")
        ports += small_port(22, 330, 150, 80, "KNIFE", "knife", "KNIFE", "× 2")
        ports += weapon_port(22, 500, 596, 108, "PRIMARY", "1", "gun_mako_cqb.png", "AR-7 MAKO", "MAKO · CQB",
                             [1, 1, 1, 1, 1, 1], "FULL", "STD")
        ports += weapon_port(22, 616, 596, 108, "PRIMARY 2", "2", "gun_warden.png", "VK-50 WARDEN", "WARDEN · PICK",
                             [1, 1, 1, 0, 0, 0], "FULL", "AP II")
        ports += weapon_port(22, 732, 596, 108, "SIDEARM", "3", "gun_wren.png", "FP-57 WREN", "WREN · DOT",
                             [1, 0, 1, 0, 0, 0], "FULL", "STD")
        lines = [(400, 68, "head"), (448, 257, "chest"), (448, 353, "back"), (172, 370, "lthigh")]
        return ports, lines
    if kind == "raid":
        ports = small_port(400, 22, 218, 92, "HALO", "arm_phase_runner", "PHASE RUNNER",
                           "T T1 · LIGHT · torso arc cracked")
        ports += small_port(448, 214, 170, 86, "RIG", "rig_sling", "SLING RIG", "3 mags · 3 med · 2 throw")
        ports += small_port(448, 310, 170, 86, "BACKPACK", "bag_satchel", "SATCHEL", "4 × 3 · 7 of 12 cells")
        ports += small_port(22, 330, 150, 80, "KNIFE", "knife", "KNIFE", "× 1")
        ports += weapon_port(22, 500, 596, 108, "PRIMARY", "1", "gun_hornet.png", "HX-9 HORNET", "HORNET · LAST",
                             [1, 1, 1, 0, 0, 0], "<HALF", "STD")
        ports += weapon_port(22, 616, 596, 108, "PRIMARY 2", "2", "", "Drop a main gun here to carry it",
                             "", [], "FULL", "", state="target",
                             extra='<img src="../img/gun_heron.png" class="pgun" style="opacity:.35">'
                                   '<div class="pinfo"><div class="pname" style="color:var(--teal2)">DM-4 HERON</div>'
                                   '<div class="help" style="color:var(--teal2)">Release to equip</div></div>')
        ports += weapon_port(22, 732, 596, 108, "SIDEARM", "3", "gun_wren.png", "FP-57 WREN", "WREN · DOT",
                             [1, 0, 1, 0, 0, 0], "~HALF", "STD")
        lines = [(400, 68, "head"), (448, 257, "chest"), (448, 353, "back"), (172, 370, "lthigh")]
        return ports, lines
    # team deathmatch: the armory
    ports = small_port(400, 22, 218, 92, "HALO", "arm_mender_scout", "TIER 2 · MEDIUM", "2/2/2/2 on the mode's Mender core",
                       extra='<span class="chip pts" style="position:absolute;right:10px;top:6px">2 PTS</span>')
    ports += small_port(448, 214, 170, 86, "RIG", None, "MODE KIT", "6 mags, its heals and throws",
                        state="locked", art='<div class="sart" style="display:flex;align-items:center;justify-content:center;'
                                            'font-size:28px;color:var(--ink3)">⚿</div>')
    ports += small_port(448, 310, 170, 86, "BACKPACK", None, "—", "Not in team deathmatch", state="locked", art="")
    ports += small_port(22, 330, 150, 80, "KNIFE", "knife", "KNIFE", "× 2")
    ports += weapon_port(22, 500, 596, 108, "PRIMARY", "1", "gun_mako_cqb.png", "AR-7 MAKO", "MAKO · CQB",
                         [1, 1, 1, 1, 1, 1], "FULL", "AP I", pts="3 PTS")
    ports += weapon_port(22, 616, 596, 108, "PRIMARY 2", "2", "", "Not in team deathmatch (rules.ron weapon_slots)", "", [],
                         "FULL", "", state="empty")
    ports += weapon_port(22, 732, 596, 108, "SIDEARM", "3", "gun_wren.png", "FP-57 WREN", "WREN · 30",
                         [1, 0, 1, 0, 0, 0], "FULL", "AP I", pts="1 PT")
    lines = [(400, 68, "head"), (448, 257, "chest"), (172, 370, "lthigh")]
    return ports, lines


def carried_column(kind, x0=724, y0=132, w=508, h=868):
    """The middle column: the rig's pouches and rings, the rig pouch grid, the bay, the link pocket and the backpack."""
    ox, oy = x0 + 20, y0 + 16
    if kind == "stash":
        rig = section(ox, oy, w - 40, "Rig · Patrol rig", "reload · heal · throw wheels",
                      chip("4 · 4 · 3 · 2×2"))
        pouches = (pouch(ox, oy + 30, 1, "mag_30", "FULL", "STD") + pouch(ox + 78, oy + 30, 2, "mag_30", "FULL", "STD") +
                   pouch(ox + 156, oy + 30, 3, "mag_30", "FULL", "AP I") + pouch(ox + 234, oy + 30, 4, "mag_5", "FULL", "AP II") +
                   pouch(ox + 312, oy + 30, 5, state="off", note="ASSAULT RIG") + pouch(ox + 390, oy + 30, 6, state="off", note="ASSAULT RIG"))
        rings = ring(ox + 92, oy + 268, 70, 6, 4, [("field_dressing", 2), ("gauze", 4), ("arc_patch", 3), ("trauma_kit", 1)],
                     "heal ring", "B", "MED")
        rings += ring(ox + 272, oy + 268, 70, 4, 3, [("smoke", 2), ("molotov", 1), ("emp", 1)], "throwable wheel", "4", "THROW")
        rp = (f'<div class="label" style="position:absolute;left:{ox + 372}px;top:{oy + 178}px;font-size:13px">Rig pouch</div>'
              f'<div style="position:absolute;left:{ox + 372}px;top:{oy + 200}px">'
              + grid(2, 2, [dict(id="wren_mag_20", x=0, y=0, est="FULL", ammo="STD"), dict(id="wren_mag_20", x=1, y=0, est="FULL", ammo="STD"),
                            dict(id="gauze", x=0, y=1, count="2")]) + '</div>')
        lower = oy + 392
        bay = (section(ox, lower, 240, "Bay", "inside the chassis · 4 × 1") +
               f'<div style="position:absolute;left:{ox}px;top:{lower + 26}px">' +
               grid(4, 1, [dict(id="r_556_std", x=0, y=0, count="60"), dict(id="halo_cell", x=1, y=0, rot=True, count="1"),
                           dict(id="frag", x=3, y=0, count="1")]) + '</div>')
        link = (section(ox + 262, lower, 200, "Link pocket", "", chip("LINK 2", "teal")) +
                f'<div class="linkp" style="position:absolute;left:{ox + 262}px;top:{lower + 26}px;width:108px;height:108px">' +
                grid(2, 2, [dict(id="key_r3e05", x=0, y=0), dict(id="r_556_ap2", x=1, y=0, count="30", ammo="AP II")]) + '</div>'
                f'<div class="help" style="position:absolute;left:{ox + 380}px;top:{lower + 28}px;width:96px;font-size:12.5px">'
                f'Comes home if you die. 5 more extracts to LINK 3.</div>')
        bag = (section(ox, lower + 156, w - 40, "Backpack · Daypack", "5 × 4 · empty space for loot") +
               f'<div style="position:absolute;left:{ox}px;top:{lower + 182}px">' +
               grid(5, 4, [dict(id="r_556_std", x=0, y=0, count="60"), dict(id="field_dressing", x=1, y=0, count="2"),
                           dict(id="smoke", x=2, y=0, count="1")]) + '</div>')
        risk = (f'<div class="subpanel" style="left:{ox + 298}px;top:{lower + 182}px;width:170px;height:220px;padding:12px 12px">'
                f'<div class="label" style="font-size:13px;color:var(--warn)">At risk</div>'
                f'<div class="help" style="margin-top:6px;font-size:13px">Everything on the frame goes into the raid. '
                f'Death keeps only the link pocket.</div>'
                f'<div class="label" style="font-size:13px;margin-top:12px">Others see</div>'
                f'<div class="help" style="margin-top:4px;font-size:13px">A <b style="color:var(--ink)">light</b> halo '
                f'(1 cell) and a medium bag.</div>'
                f'</div>')
        return f'<div class="panel" style="left:{x0}px;top:{y0}px;width:{w}px;height:{h}px"></div>' + rig + pouches + rings + rp + bay + link + bag + risk
    if kind == "raid":
        rig = section(ox, oy, w - 40, "Rig · Sling rig", "all the wheels can reach", chip("3 · 3 · 2"))
        pouches = (pouch(ox, oy + 30, 1, "hornet_mag_30", "LOW", "STD") +
                   pouch(ox + 78, oy + 30, 2, "hornet_mag_30", "~HALF", "STD", state="sel",
                         note='<span class="pnote" style="bottom:auto;top:5px;left:auto;right:4px;color:var(--teal2)">LOAD</span>') +
                   pouch(ox + 156, oy + 30, 3, "wren_mag_20", "FULL", "STD") +
                   pouch(ox + 234, oy + 30, 4, state="off", note="PATROL RIG") + pouch(ox + 312, oy + 30, 5, state="off", note="ASSAULT RIG") +
                   pouch(ox + 390, oy + 30, 6, state="off", note="ASSAULT RIG"))
        rings = ring(ox + 92, oy + 268, 70, 6, 3, [("gauze", 1), ("arc_patch", 2), ("field_dressing", 1)], "heal ring", "B", "MED")
        rings += ring(ox + 272, oy + 268, 70, 4, 2, [("smoke", 1)], "throwable wheel", "4", "THROW")
        load = (f'<div class="pop" style="left:{ox + 368}px;top:{oy + 190}px;width:112px;padding:10px">'
                f'<div class="label" style="font-size:12px;color:var(--teal2)">Loading</div>'
                f'<div class="help" style="font-size:12.5px;margin-top:3px">9MM STD into pouch 2 · 0.3 s a round</div>'
                f'<div class="bar" style="margin-top:8px;height:6px"><i style="width:55%"></i></div></div>')
        lower = oy + 392
        bay = (section(ox, lower, 240, "Bay", "4 × 1") + f'<div style="position:absolute;left:{ox}px;top:{lower + 26}px">' +
               grid(4, 1, [dict(id="r_9_std", x=0, y=0, count="~40"), dict(id="key_r1e10", x=1, y=0),
                           dict(id="gauze", x=2, y=0, count="2")]) + '</div>')
        link = (section(ox + 262, lower, 200, "Link pocket", "", chip("LINK 1", "teal")) +
                f'<div class="linkp" style="position:absolute;left:{ox + 262}px;top:{lower + 26}px;width:52px;height:108px">' +
                grid(1, 2, [dict(id="r_556_ap2", x=0, y=0, count="~20", ammo="AP II")]) + '</div>'
                f'<div class="help" style="position:absolute;left:{ox + 326}px;top:{lower + 28}px;width:150px;font-size:12.5px">'
                f'Beams up with you if the frame is destroyed. Small things only.</div>')
        bag = (section(ox, lower + 156, w - 40, "Backpack · Satchel", "4 × 3") +
               f'<div style="position:absolute;left:{ox}px;top:{lower + 182}px">' +
               grid(4, 3, [dict(id="optic_projector", x=0, y=0, state="new"), dict(id="r_9_std", x=1, y=0, count="~30"),
                           dict(id="field_dressing", x=2, y=0, count="1"), dict(id="gas", x=3, y=0, count="1"),
                           dict(id="supp_9mm", x=0, y=1, state="new"), dict(id="hornet_mag_30", x=2, y=1, est="EMPTY", ammo="—")]) + '</div>')
        split = (f'<div class="pop" style="left:{ox + 236}px;top:{lower + 210}px;width:228px">'
                 f'<div class="row"><span class="label" style="font-size:13px;color:var(--teal2)">Split · 9mm STD</span>'
                 f'<span class="grow"></span>{key("ALT")}</div>'
                 f'<div class="row" style="gap:10px;margin-top:9px"><div class="stepper" style="display:flex;border:1px solid '
                 f'rgba(255,255,255,.25)"><b style="width:30px;text-align:center">−</b><i style="font-style:normal;width:96px;'
                 f'text-align:center;font-family:BarlowC;font-weight:700">ABOUT HALF</i><b style="width:30px;text-align:center">+'
                 f'</b></div></div><div class="help" style="font-size:12px;margin-top:6px">In a raid a loose stack is a rough '
                 f'count: ~30 → about 15 and 15.</div><span class="btn sm primary" style="margin-top:8px">Take {key("ENTER")}</span></div>')
        return (f'<div class="panel" style="left:{x0}px;top:{y0}px;width:{w}px;height:{h}px"></div>' + rig + pouches + rings
                + load + bay + link + bag + split)
    # team deathmatch: the mode's kit, locked, and the ammo pick
    rig = section(ox, oy, w - 40, "The mode's kit", "team deathmatch hands these out every life", chip("LOCKED"))
    amm = "".join(f'<span class="{"on" if a == "AP I" else ""}">{a} <small style="color:var(--amber);margin-left:6px">{p}</small></span>'
                  for a, p in (("STD", "0"), ("AP I", "1"), ("AP II", "2"), ("AP III", "4")))
    ammo = (f'<div style="position:absolute;left:{ox}px;top:{oy + 30}px"><div class="label" style="font-size:13px">One ammo type · all six magazines</div>'
            f'<div class="seg" style="margin-top:6px">{amm}</div></div>')
    pouches = "".join(pouch(ox + i * 78, oy + 104, i + 1, "mag_30", "FULL", "AP I") for i in range(6))
    rings = ring(ox + 92, oy + 342, 70, 6, 5, [("trauma_kit", 1), ("trauma_kit", 1), ("halo_cell", 1), ("halo_cell", 1),
                                               ("halo_cell", 1)], "heal ring", "B", "MED")
    rings += ring(ox + 272, oy + 342, 70, 4, 4, [("smoke", 10), ("molotov", 10), ("emp", 5), ("gas", 5)], "throwable wheel", "4", "THROW")
    pts_rows = [("Halo · tier 2", "2"), ("Ammo · AP I", "1"), ("Mako · T2 tube stock", "1"), ("Mako · T2 rail grip", "1"),
                ("Mako · T2 compensator", "1"), ("Wren · 30-rnd magazine", "1")]
    ptsh = "".join(f'<div class="row" style="padding:4px 0;border-bottom:1px solid rgba(255,255,255,.06)"><span class="help" '
                   f'style="color:var(--ink)">{a}</span><span class="grow"></span><span class="disp" style="font-weight:700;'
                   f'color:var(--amber)">{b}</span></div>' for a, b in pts_rows)
    points = (f'<div class="subpanel" style="left:{ox}px;top:{oy + 470}px;width:{w - 40}px;height:360px;padding:16px 18px">'
              f'<div class="row"><span class="label">Points</span><span class="grow"></span><span class="disp" '
              f'style="font-weight:700;font-size:40px;line-height:1">7 <span style="color:var(--ink3)">/ 8</span></span></div>'
              f'<div class="bar" style="margin-top:10px;height:12px"><i style="width:87.5%;background:var(--amber);'
              f'box-shadow:0 0 12px rgba(255,181,71,.6)"></i></div><div style="margin-top:12px">{ptsh}</div>'
              f'<div class="help" style="margin-top:10px">Every pick shows its cost (DIRECTION_LOG 18). T4 armour and the best '
              f'ammo never fit together. Nothing is at risk: respawn keeps the kit.</div></div>')
    return f'<div class="panel" style="left:{x0}px;top:{y0}px;width:{w}px;height:{h}px"></div>' + rig + ammo + pouches + rings + points


def stash_column(x0=1256, y0=132, w=600, h=868):
    items, used = pack(10, STASH_ITEMS)
    rows_vis = 12
    vis = [t for t in items if t["y"] + ITEMS[t["id"]][3] <= rows_vis]
    total_rows = max(t["y"] + ITEMS[t["id"]][3] for t in items)
    # hover card on the selected halo and the split popover on the selected round stack
    sel_h = next(t for t in items if t["id"] == "arm_volt_line")
    sel_r = next(t for t in items if t["id"] == "r_556_std")
    gx, gy = x0 + 22, y0 + 136
    filt = "".join(f'<span class="f{" on" if n == "ALL" else ""}">{n}<b>{c}</b></span>' for n, c in
                   (("ALL", "53"), ("GUNS", "6"), ("PARTS", "14"), ("MAGS", "7"), ("ROUNDS", "9"), ("MEDS", "6"),
                    ("THROW", "4"), ("GEAR", "5"), ("KEYS", "1")))
    hx, hy = gx + sel_h["x"] * PITCH, gy + sel_h["y"] * PITCH
    hover = f"""<div class="pop" style="left:{hx - 312}px;top:{hy - 40}px;width:300px">
  <div class="row"><span class="disp" style="font-weight:700;font-size:22px">Volt Line</span><span class="grow"></span>{chip("MEDIUM", "amber")}</div>
  <div class="help">Halo · Volt core · break = shock pulse</div>
  <div class="row" style="gap:6px;margin-top:10px">{"".join(f'<span class="chip" style="border-color:{TIER_COL[t]};color:{TIER_COL[t] if t else "var(--ink3)"}">{z} T{t}</span>' for z, t in zip(("HEAD", "TORSO", "ARMS", "LEGS"), (0, 3, 3, 0)))}</div>
  <div class="help" style="margin-top:8px">Protection 6 · 2 power cells · everyone reads <b style="color:var(--ink)">medium</b> from it.</div>
  <div class="help" style="margin-top:6px;color:var(--teal2)">Double-click to wear it (swaps with MENDER SCOUT).</div></div>"""
    rx, ry = gx + sel_r["x"] * PITCH - 246, gy + sel_r["y"] * PITCH
    split = f"""<div class="pop" style="left:{rx}px;top:{ry - 40}px;width:236px">
  <div class="row"><span class="label" style="font-size:13px;color:var(--teal2)">Split · 5.56 STD</span><span class="grow"></span>{key("ALT")}</div>
  <div class="row" style="gap:10px;margin-top:9px"><div style="display:flex;border:1px solid rgba(255,255,255,.25)">
   <b style="width:30px;text-align:center">−</b><i style="font-style:normal;width:56px;text-align:center;font-family:BarlowC;
   font-weight:700;font-size:20px">30</i><b style="width:30px;text-align:center">+</b></div><span class="help">of 60</span></div>
  <span class="btn sm primary" style="margin-top:10px">Take {key("ENTER")}</span></div>"""
    sb_h = 680 * rows_vis / max(total_rows + 6, 40)
    return f"""<div class="panel" style="left:{x0}px;top:{y0}px;width:{w}px;height:{h}px"></div>
  <div class="sec" style="left:{gx}px;top:{y0 + 18}px;width:{w - 44}px"><span class="disp" style="font-weight:700;font-size:30px;color:var(--ink)">Stash</span>
   <span class="secsub">the ship's hold · 10 × 40</span><span class="grow"></span><span class="disp" style="font-weight:700;font-size:17px">{used} / 400 <span style="color:var(--ink3)">cells</span></span></div>
  <div class="search" style="left:{gx}px;top:{y0 + 58}px;width:300px">⌕ Search the stash</div>
  <span class="btn sm" style="position:absolute;left:{gx + 312}px;top:{y0 + 58}px">Tidy</span>
  <span class="btn sm" style="position:absolute;left:{gx + 398}px;top:{y0 + 58}px">Fill mags</span>
  <div class="filters" style="left:{gx}px;top:{y0 + 100}px;width:{w - 40}px">{filt}</div>
  <div style="position:absolute;left:{gx}px;top:{gy}px">{grid(10, rows_vis, vis)}</div>
  <div class="scroll" style="left:{x0 + w - 16}px;top:{gy}px;height:{rows_vis * PITCH - 4}px"><i style="top:0;height:{sb_h:.0f}px"></i></div>
  <div class="help" style="position:absolute;left:{gx}px;top:{gy + rows_vis * PITCH + 4}px">Rows 1–12 of 40 · scroll for more · CTRL+click picked two magazines</div>
  {hover}{split}"""


def screen_stash():
    ports, lines = inventory_frame_ports("stash")
    plate = frame_plate("Rearview", "R6 · V-frame", "Rear-view mirror at the top of the HUD.",
                        ["#5E6B3A", "#B9A77A", "#4E5A63", "#2A2D30"])
    left = frame_column("r6", ports, plate, [2, 2, 0, 0], "mender", 1, lines=lines)
    return f"""<div class="screen" style="{ACCENTS['r6']}">
<div class="bg" style="background-image:url(../img/bg_hangar.jpg);filter:blur(9px)"></div><div class="veil"></div>
{topbar("Inventory", "Extraction · stash")}
{left}{carried_column("stash")}{stash_column()}
{hints(HINTS)}
<div class="help" style="position:absolute;right:64px;bottom:28px">Lobby · Extraction · READY locks the kit</div>
</div>"""


# ---------------------------------------------------------------------------------------------- screen 2: in a raid


def container_column(x0=1256, y0=132, w=600, h=868):
    gx, gy = x0 + 24, y0 + 120
    items = [dict(id="heron", x=0, y=0, state="ghost-origin"), dict(id="r_dmr_ap2", x=5, y=0, count="~20", ammo="AP II"),
             dict(id="halo_cell", x=5, y=1, state="scan"), dict(id="optic_4x", x=0, y=2, state="unknown"),
             dict(id="supp_556", x=2, y=2, state="unknown")]
    hl = [(c, r, "origin") for c in range(5) for r in range(2)]
    shown = [t for t in items if t.get("state") != "ghost-origin"]
    scan_line = (f'<div style="position:absolute;left:{5 * PITCH - 6}px;top:{1 * PITCH + 70}px;width:62px;height:3px;'
                 f'background:var(--teal);box-shadow:0 0 14px var(--teal)"></div>')
    near = [("WRECK · KESSLER", "a destroyed frame · 4 m", "svg"), ("SMOKE GRENADE", "on the ground · 2 m", "smoke"),
            ("5.56 ROUNDS · STD", "on the ground · ~30 · 3 m", "r_556_std")]
    nearh = ""
    for i, (n, s, ic) in enumerate(near):
        pic = (f'<img src="../img/frame_A_head.jpg" style="width:44px;height:44px;object-fit:cover;filter:grayscale(.7) '
               f'brightness(.7)">' if ic == "svg" else f'<div style="width:44px;height:44px">{art_html(ic, "art")}</div>')
        nearh += (f'<div class="row" style="gap:12px;padding:8px 10px;margin-top:8px;background:rgba(255,255,255,.035);'
                  f'border:1px solid rgba(255,255,255,.08)">{pic}<div><div class="disp" style="font-weight:700;font-size:18px">{n}</div>'
                  f'<div class="help" style="font-size:13px">{s}</div></div><span class="grow"></span>'
                  f'<span class="btn sm">{"Open" if i == 0 else "Take"}</span></div>')
    ghost = tile(dict(id="heron", x=0, y=0, state="ghost"), 0, 0)
    return f"""<div class="panel" style="left:{x0}px;top:{y0}px;width:{w}px;height:{h}px"></div>
  <img src="../img/prop_weapon_case.png" style="position:absolute;left:{gx}px;top:{y0 + 18}px;width:92px;height:56px;object-fit:contain">
  <div style="position:absolute;left:{gx + 106}px;top:{y0 + 16}px"><div class="disp" style="font-weight:700;font-size:30px;line-height:1">Weapon case</div>
   <div class="help">Unit R3-E05 · self-storage · a locked unit</div></div>
  <span class="chip amber" style="position:absolute;right:{1920 - x0 - w + 26}px;top:{y0 + 20}px">L4</span>
  <div class="row" style="position:absolute;left:{gx}px;top:{y0 + 86}px;gap:10px;width:{w - 48}px"><span class="label" style="font-size:13px;color:var(--teal2)">Searching</span>
   <div class="bar grow" style="height:5px"><i style="width:58%"></i></div><span class="help">3 of 5</span></div>
  <div style="position:absolute;left:{gx}px;top:{gy}px">{grid(6, 3, shown, extra=scan_line, hl=hl)}</div>
  <div class="help" style="position:absolute;left:{gx + 6 * PITCH + 10}px;top:{gy + 4}px;width:180px;font-size:13px">Items show one by one under
   the scan: 0.5 s + 0.1 s a cell. The dashed cells are the Heron you are holding.</div>
  <div class="sec" style="left:{gx}px;top:{gy + 3 * PITCH + 26}px;width:{w - 48}px"><span class="label">Nearby</span><span class="secsub">within reach · F to open</span></div>
  <div style="position:absolute;left:{gx}px;top:{gy + 3 * PITCH + 46}px;width:{w - 48}px">{nearh}</div>
  <div class="help" style="position:absolute;left:{gx}px;bottom:{1080 - y0 - h + 22}px;width:{w - 48}px">Others can open this case too:
   the host serves moves in order, and an item someone else takes vanishes with a TAKEN flash.</div>
  <div style="position:absolute;left:486px;top:772px;transform:rotate(-3deg) scale(.8);transform-origin:0 0">{ghost}</div>"""


def screen_raid():
    ports, lines = inventory_frame_ports("raid")
    plate = frame_plate("Workframe", "C3 · caged lamps", "No passive yet.", ["#4E5A63", "#F2B630", "#2A2D30", "#B9A77A"])
    left = frame_column("c3", ports, plate, [0, 1, 0, 0], "phase", 1, lines=lines)
    status = (f'<div class="row" style="gap:10px">{chip("HP 82%")} {chip("HALO · TORSO CRACKED", "warn")} '
              f'<span class="disp" style="font-weight:700;font-size:20px;letter-spacing:.1em">18:42</span></div>')
    return f"""<div class="screen" style="{ACCENTS['c3']}">
<div class="bg" style="background-image:url(../img/bg_raid.jpg);filter:blur(6px) saturate(.8)"></div>
<div class="veil" style="background:rgba(5,8,10,.58)"></div>
{topbar("Inventory", "In raid · self-storage", right_btn=f"Close {key('TAB')}", kit="", extra=status)}
{left}{carried_column("raid")}{container_column()}
{hints([(key("LMB"), "drag"), (key("R"), "rotate"), (key("SHIFT") + "+click", "quick move"), (key("ALT") + "+drag", "split"),
        (key("F"), "open nearby"), (key("DEL"), "drop"), ("walk", "0.6× while open")])}
<div class="help" style="position:absolute;right:64px;bottom:28px">The world keeps going · firing is off while it is open</div>
</div>"""


# ---------------------------------------------------------------------------------------------- screen 3: gun edit


def stat_rows(rows):
    out = ""
    for name, base, cur, txt, delta, good in rows:
        cls = "good" if good is True else ("bad" if good is False else "")
        out += f"""<div class="row" style="gap:12px;margin-top:9px"><div class="label" style="width:118px;font-size:13.5px">{name}</div>
  <div class="bar grow"><i style="width:{cur}%"></i><u style="left:{base}%"></u></div>
  <div class="disp" style="width:70px;text-align:right;font-weight:700;font-size:17px">{txt}</div>
  <div class="disp {cls}" style="width:58px;text-align:right;font-weight:700;font-size:15px">{delta}</div></div>"""
    return out


def recoil_svg(w, h, v_mult, h_mult):
    kicks = mako_kicks()
    sc = 13.0

    def path(vm, hm):
        x, y, pts = 0.0, 0.0, [(0.0, 0.0)]
        for p, yw in kicks:
            x += yw * hm
            y += p * vm
            pts.append((x, y))
        return pts

    def draw(pts, col, r, op):
        cx0, cy0 = w / 2, h - 18
        d = " ".join(f"{'M' if i == 0 else 'L'}{cx0 + px * sc:.1f} {cy0 - py * sc:.1f}" for i, (px, py) in enumerate(pts))
        dots = "".join(f'<circle cx="{cx0 + px * sc:.1f}" cy="{cy0 - py * sc:.1f}" r="{r}" fill="{col}" opacity="{op}"/>'
                       for px, py in pts)
        return f'<path d="{d}" fill="none" stroke="{col}" stroke-width="1.2" opacity="{op * .6}"/>{dots}'

    return (f'<svg width="{w}" height="{h}" viewBox="0 0 {w} {h}"><line x1="{w / 2}" y1="8" x2="{w / 2}" y2="{h - 10}" '
            f'stroke="rgba(255,255,255,.08)"/>{draw(path(1, 1), "#9AA4AD", 2.4, .45)}{draw(path(v_mult, h_mult), "#38F0D8", 3, 1)}</svg>')


def screen_gun_edit():
    # the Mako CQB build against the Mako's default (holo, standard stock, 30-rnd)
    parts = ["optic_holo", "stock_tube_t2", "mag_30", "grip_t2", "laser", "comp_556_t2"]
    mult = {"recoil_v": 1.0, "recoil_h": 1.0, "ads_time": 1.0, "sway": 1.0, "move": 1.0, "hip_spread": 1.0}
    for p in parts:
        for k, v in att(p)[2].items():
            if k in mult:
                mult[k] *= v
    ads = 0.13 * mult["ads_time"]
    rows = [
        ("ADS time", 40, 40 * mult["ads_time"], f"{ads:.3f} s", f"+{(mult['ads_time'] - 1) * 100:.0f} %", False),
        ("Climb", 70, 70 * mult["recoil_v"], f"{mult['recoil_v'] * 100:.0f} %", f"−{(1 - mult['recoil_v']) * 100:.0f} %", True),
        ("Sweep", 70, 70 * mult["recoil_h"], f"{mult['recoil_h'] * 100:.0f} %", f"−{(1 - mult['recoil_h']) * 100:.0f} %", True),
        ("Hip spread", 60, 60 * mult["hip_spread"], f"{mult['hip_spread'] * 100:.0f} %", "−20 %", True),
        ("Sway", 50, 50 * mult["sway"], f"{mult['sway'] * 100:.0f} %", f"−{(1 - mult['sway']) * 100:.0f} %", True),
        ("Move speed", 90, 90 * mult["move"], f"{mult['move'] * 100:.0f} %", f"−{(1 - mult['move']) * 100:.0f} %", False),
        ("Reload", 55, 55, "2.1 s", "", None),
        ("Mag size", 50, 50, "30", "", None),
    ]
    # label (x, y) and the socket point on the picture (stage coordinates)
    callouts = [("OPTIC", "HOLO", 560, 92, 498, 150, False), ("STOCK", "T2 TUBE", 120, 360, 200, 300, False),
                ("MAG", "30-RND STANAG", 610, 470, 556, 420, False), ("UNDER", "T2 RAIL GRIP", 760, 440, 792, 380, True),
                ("SIDE", "LASER (R)", 860, 120, 920, 246, False), ("MUZZLE", "T2 COMP 5.56", 1010, 330, 1090, 244, False)]
    callh = "".join(f'<div class="callout{" on" if on else ""}" style="left:{x}px;top:{y}px"><b>{a}</b>{b}</div>'
                    for a, b, x, y, _, _, on in callouts)
    callsvg = "".join(
        f'<path d="M{x + 40} {y + (26 if py > y else 0)} L{px} {py}" stroke="{"#38F0D8" if on else "rgba(255,255,255,.45)"}" '
        f'stroke-width="1.4" fill="none"/><circle cx="{px}" cy="{py}" r="5" fill="#0B0F13" stroke="{"#38F0D8" if on else "#EEEAE2"}" '
        f'stroke-width="2"/>' for _, _, x, y, px, py, on in callouts)
    callh = f'<svg style="position:absolute;left:0;top:0" width="1226" height="508">{callsvg}</svg>' + callh
    slot_cards = ""
    for i, (cat, pid, name) in enumerate([("OPTIC", "optic_holo", "HOLO"), ("STOCK", "stock_tube_t2", "T2 TUBE STOCK"),
                                          ("MAG", "mag_30", "30-RND STANAG"), ("UNDER", "grip_t2", "T2 RAIL GRIP"),
                                          ("SIDE", "laser", "LASER"), ("MUZZLE", "comp_556_t2", "T2 COMPENSATOR")]):
        on = cat == "UNDER"
        slot_cards += (f'<div class="port{" sel" if on else ""}" style="left:{64 + i * 205}px;top:652px;width:195px;height:96px">'
                       f'<div class="pl">{cat}</div><div style="position:absolute;left:10px;top:28px;width:52px;height:56px">'
                       f'{art_html(pid, "art")}</div><div class="sname" style="position:absolute;left:70px;top:36px;font-family:BarlowC;'
                       f'font-weight:700;font-size:17px;line-height:1.05;right:8px">{name}</div></div>')
    plist = [
        ("NONE", None, "Empty rail: the plain sweep.", chip("FREE")),
        ("T1 RAIL GRIP", "grip_t1", att("grip_t1")[1], chip("×2 IN STASH", "teal") + " " + chip("sweep −10 %")),
        ("T2 RAIL GRIP", "grip_t2", att("grip_t2")[1], chip("FITTED", "acc") + " " + chip("sweep −24 %")),
        ("T3 RAIL GRIP", "grip_t3", att("grip_t3")[1], chip("NOT OWNED", "warn") + " " + chip("sweep −50 %")),
        ("UGL-40 LAUNCHER", "ugl_launcher", "G fires 40 mm grenades that blast on impact.",
         chip("ON MAKO #2", "amber") + " " + chip("ADS +15 %")),
    ]
    plh = ""
    for i, (n, pid, blurb, tags) in enumerate(plist):
        cls = " sel" if n == "T2 RAIL GRIP" else (" dimrow" if n == "T3 RAIL GRIP" else "")
        pic = (f'<div style="width:64px;height:64px;flex:none">{art_html(pid, "art")}</div>' if pid else
               '<div style="width:64px;height:64px;flex:none;border:1px dashed rgba(255,255,255,.25)"></div>')
        extra = ""
        if n == "T3 RAIL GRIP":
            extra = '<div class="help" style="font-size:12.5px;margin-top:3px;color:#FF9A9D">No loot table rolls it yet (loot.ron)</div>'
        if n == "UGL-40 LAUNCHER":
            extra = '<span class="btn sm" style="position:absolute;right:12px;top:14px">Take</span>'
        plh += (f'<div class="prow{cls}" style="position:relative;display:flex;gap:14px;align-items:center;padding:10px 12px;margin-top:8px;'
                f'background:rgba(255,255,255,.035);border:1px solid {"var(--teal)" if cls == " sel" else "rgba(255,255,255,.09)"};'
                f'{"opacity:.6;" if "dim" in cls else ""}{"box-shadow:0 0 18px rgba(56,240,216,.3);" if cls == " sel" else ""}">{pic}'
                f'<div style="flex:1"><div class="disp" style="font-weight:700;font-size:20px">{n}</div>'
                f'<div class="help" style="font-size:13px">{blurb}</div><div style="margin-top:6px">{tags}</div>{extra}</div></div>')
    preset = (f'<div class="kitpick"><small>PRESET</small>MAKO · CQB ▾</div><span class="btn sm">Save</span>'
              f'<span class="btn sm">Save as…</span><span class="help">3 presets for the Mako</span>')
    return f"""<div class="screen" style="{ACCENTS['r6']}">
<div class="bg" style="background-image:url(../img/bg_hangar.jpg);filter:blur(10px)"></div><div class="veil"></div>
<div class="topbar"><div class="title">Gun edit</div><div class="label" style="color:var(--teal)">Inventory / Primary / AR-7 Mako</div>
 {preset}<div class="grow"></div><span class="modetag">Extraction · stash</span><span class="btn">Back {key("ESC")}</span></div>
<div class="stage" style="left:64px;top:132px;width:1226px;height:508px">
  <img src="../img/gun_mako_cqb_hero.png" style="position:absolute;left:96px;top:96px;width:1040px">
  <div class="disp" style="position:absolute;left:24px;top:18px;font-weight:700;font-size:40px">AR-7 Mako</div>
  <div class="help" style="position:absolute;left:24px;top:64px">Assault rifle · 46 damage · 720 rpm · auto / semi</div>
  <div class="disp" style="position:absolute;right:30px;top:24px;font-weight:700;letter-spacing:.3em;opacity:.6">◀ Drag to turn ▶</div>
</div>
<div style="position:absolute;left:64px;top:132px">{callh}</div>
{slot_cards}
<div class="panel" style="left:64px;top:764px;width:800px;height:236px;padding:18px 22px">
  <div class="row"><span class="label">Stats</span><span class="grow"></span><span class="help">white mark: the Mako's default build · teal: this build</span></div>
  {stat_rows(rows[:4])}
  <div class="row" style="gap:18px;margin-top:12px">{chip("ZOOM 1.25×")}{chip("LASER: BEAM SEEN WITHIN 25 M")}{chip("V TOGGLES IT")}{chip("3 PTS IN TEAM DEATHMATCH", "amber")}</div>
</div>
<div class="panel" style="left:880px;top:764px;width:410px;height:236px;padding:18px 22px">
  <div class="row"><span class="label">Recoil shape</span><span class="grow"></span><span class="help">30 rounds · grey: default</span></div>
  <div style="position:absolute;left:24px;top:46px">{recoil_svg(360, 180, mult["recoil_v"], mult["recoil_h"])}</div>
  <div class="help" style="position:absolute;left:250px;top:60px;width:140px;font-size:13px">Stocks shorten the stem (climb), grips narrow the bar (sweep).</div>
</div>
<div class="panel" style="left:1314px;top:132px;width:542px;height:868px;padding:22px 22px">
  <div class="row"><span class="disp" style="font-weight:700;font-size:28px">Under rail</span><span class="grow"></span><span class="help">fits the Mako · from your stash</span></div>
  {plh}
  <div class="label" style="margin-top:22px">More stats</div>
  {stat_rows(rows[4:])}
  <div class="help" style="margin-top:14px">Hover a part to preview it on the gun. TAKE moves a part off another gun in the stash
   (never off a gun on your frame without asking).</div>
</div>
{hints([(key("LMB"), "pick a slot or a part"), ("drag", "turn the gun"), (key("CTRL") + key("S"), "save preset"), (key("ESC"), "back to the inventory")])}
</div>"""


# ---------------------------------------------------------------------------------------------- screen 4: presets


GUN_PRESETS = [
    # name, picture, parts by slot, status, status text, the missing parts (as in `parts`), where to find them
    ("MAKO · CQB", "gun_mako_cqb.png", ["HOLO", "T2 TUBE", "30-RND", "T2 GRIP", "LASER", "T2 COMP"], "in", "In use · PRIMARY", [], ""),
    ("MAKO · LONG", "gun_mako_long.png", ["3×", "T3 TUBE", "45-RND", "T3 GRIP", "—", "SUPP"], "miss", "Missing 1", ["T3 GRIP"],
     "T3 rail grip"),
    ("MAKO · QUIET", "gun_mako_quiet.png", ["RED DOT", "LIGHT", "30-RND", "T1 GRIP", "LASER", "SUPP"], "ready",
     "Ready · 1 from another gun", [], ""),
    ("WARDEN · PICK", "gun_warden.png", ["6–12×", "STANDARD", "5-RND", "—", "—", "—"], "in", "In use · PRIMARY 2", [], ""),
    ("HERON · DMR", "gun_heron_dmr.png", ["4×", "CHEEK", "20-RND", "T2 GRIP", "—", "SUPP"], "miss", "Missing 2",
     ["CHEEK", "20-RND"], "cheek riser, 20-rnd"),
    ("HORNET · RUSH", "gun_hornet_rush.png", ["RED DOT", "T1 TUBE", "45-RND", "T1 GRIP", "LASER", "T2 COMP"], "miss",
     "Missing 2", ["45-RND", "T2 COMP"], "45-rnd, T2 comp 9mm"),
    ("BISON · DOOR", "gun_bison_door.png", ["RED DOT", "T2 TUBE", "8-SHELL", "—", "—", "WIDE"], "miss", "Missing 2",
     ["8-SHELL", "WIDE"], "8-shell tube, wide choke"),
    ("MAKO · LAST", "gun_mako.png", ["HOLO", "STANDARD", "30-RND", "—", "—", "—"], "ready", "Ready · from loadouts.ron", [], ""),
    ("WREN · DOT", "gun_wren.png", ["DOT", "—", "20-RND", "—", "—", "—"], "in", "In use · SIDEARM", [], ""),
]


def preset_card(x, y, w, h, p, sel=False):
    name, img, parts, status, stxt, missing, find = p
    st = {"in": chip(stxt, "acc"), "ready": chip(stxt, "teal"), "miss": chip(stxt, "warn")}[status]
    pcs = ""
    for (cat, _), part in zip(PART_ABBR, parts):
        miss = part in missing
        pcs += (f'<span class="chip{" miss" if miss else ""}" style="font-size:11px;padding:2px 6px;'
                f'{"opacity:.4;" if part == "—" else ""}">{part}</span>')
    btns = ('<span class="btn sm">Load</span><span class="btn sm">Edit</span>' if status != "miss" else
            '<span class="btn sm">Load what I have</span><span class="btn sm">Edit</span>')
    return f"""<div class="port{" sel" if sel else ""}" style="left:{x}px;top:{y}px;width:{w}px;height:{h}px">
  <div class="row" style="position:absolute;left:14px;right:14px;top:12px"><span class="disp" style="font-weight:700;font-size:22px">{name}</span>
   <span class="grow"></span>{st}</div>
  <img src="../img/{img}" style="position:absolute;left:18px;top:46px;width:{w - 36}px;height:{h - 150}px;object-fit:contain">
  <div style="position:absolute;left:14px;right:14px;bottom:50px;display:flex;flex-wrap:wrap;gap:4px">{pcs}</div>
  <div class="row" style="position:absolute;left:14px;bottom:10px;gap:8px">{btns}</div>
  {f'<div class="help" style="position:absolute;right:14px;top:42px;font-size:12.5px;color:#FF9A9D">find: {find}</div>' if missing else ""}
</div>"""


def kit_card(x, y, w, h, letter, name, head, halo_id, guns, rig, bag, summary, status, stxt, missing=""):
    st = {"ready": chip(stxt, "teal"), "miss": chip(stxt, "warn"), "in": chip(stxt, "acc")}[status]
    gunh = "".join(f'<div style="width:100px;height:44px;background:rgba(255,255,255,.03);border:1px solid rgba(255,255,255,.08);'
                   f'display:flex;align-items:center;justify-content:center"><img src="../img/{g}" style="max-width:92px;max-height:38px">'
                   f'</div>' if g else '<div style="width:100px;height:44px;border:1px dashed rgba(255,255,255,.15)"></div>' for g in guns)
    return f"""<div class="port" style="left:{x}px;top:{y}px;width:{w}px;height:{h}px">
  <div class="row" style="position:absolute;left:14px;right:14px;top:12px;gap:10px"><span class="key" style="font-size:16px">{letter}</span>
   <span class="disp" style="font-weight:700;font-size:26px">{name}</span><span class="grow"></span>{st}</div>
  <img src="../img/{head}" style="position:absolute;left:14px;top:52px;width:76px;height:76px;object-fit:cover;border:1px solid rgba(255,255,255,.15)">
  <div style="position:absolute;left:98px;top:52px;width:56px;height:56px">{art_html(halo_id, "art")}</div>
  <div style="position:absolute;left:160px;top:56px;display:flex;flex-wrap:wrap;gap:6px;width:{w - 174}px">{gunh}</div>
  <div class="row" style="position:absolute;left:14px;top:140px;gap:8px">{chip(rig)}{chip(bag)}<span class="help">{summary}</span></div>
  {f'<div class="help" style="position:absolute;left:14px;top:168px;color:#FF9A9D;font-size:13px">{missing}</div>' if missing else ""}
  <div class="row" style="position:absolute;left:14px;bottom:12px;gap:8px"><span class="btn sm">{"Equip what I have" if status == "miss" else "Equip"}</span>
   <span class="btn sm">Rename</span></div>
</div>"""


def screen_presets():
    cards = ""
    cw, ch = 384, 248
    for i, p in enumerate(GUN_PRESETS):
        cards += preset_card(86 + (i % 3) * (cw + 14), 236 + (i // 3) * (ch + 14), cw, ch, p, sel=(i == 1))
    gf = "".join(f'<span class="f{" on" if n == "ALL" else ""}">{n}<b>{c}</b></span>' for n, c in
                 (("ALL", "9"), ("MAKO", "4"), ("WARDEN", "1"), ("HERON", "1"), ("HORNET", "1"), ("BISON", "1"), ("WREN", "1"),
                  ("MASTIFF", "0")))
    kits = kit_card(1336, 230, 498, 238, "A", "Rifle", "frame_R6_head.jpg", "arm_mender_scout",
                    ["gun_mako_cqb.png", "gun_warden.png", "gun_wren.png"], "PATROL RIG", "DAYPACK", "4 mags · 4 med · 3 throw",
                    "in", "On the frame")
    kits += kit_card(1336, 482, 498, 238, "B", "Long", "frame_R6_head.jpg", "arm_volt_line",
                     ["gun_heron_dmr.png", "", "gun_mastiff.png"], "SLING RIG", "SATCHEL", "3 mags · 2 med · 2 throw",
                     "miss", "Missing 2", "Missing: CHEEK RISER, 20-RND (from HERON · DMR)")
    kits += kit_card(1336, 734, 498, 238, "C", "Medic", "frame_C3_head.jpg", "arm_mender_medic",
                     ["gun_mako.png", "", "gun_wren.png"], "SLING RIG", "SATCHEL", "6 heals on the ring",
                     "miss", "Missing 2", "Missing: MENDER MEDIC halo, 1 × TRAUMA KIT")
    return f"""<div class="screen" style="{ACCENTS['r6']}">
<div class="bg" style="background-image:url(../img/bg_hangar.jpg);filter:blur(9px)"></div><div class="veil"></div>
{topbar("Presets", "Extraction · stash")}
<div class="panel" style="left:64px;top:132px;width:1226px;height:868px"></div>
<div class="sec" style="left:86px;top:150px;width:1180px"><span class="disp" style="font-weight:700;font-size:30px">Gun presets</span>
 <span class="secsub">one gun's build · gun_presets.ron · loading fills it from the stash</span><span class="grow"></span>
 <span class="btn sm">Save current gun as…</span></div>
<div class="filters" style="left:86px;top:194px">{gf}</div>
{cards}
<div class="panel" style="left:1314px;top:132px;width:542px;height:868px"></div>
<div class="sec" style="left:1336px;top:150px;width:498px"><span class="disp" style="font-weight:700;font-size:30px">Kits</span>
 <span class="secsub">whole loadouts · kits.ron</span><span class="grow"></span><span class="btn sm">Save kit</span></div>
<div class="help" style="position:absolute;left:1336px;top:196px;width:498px">A kit names gun presets; each mode takes what it uses.
 Keys 1–3 load A–C.</div>
{kits}
<div class="pop" style="left:690px;top:404px;width:300px">
  <div class="label" style="font-size:13px;color:#FF9A9D">Mako · Long · missing 1</div>
  <div class="help" style="margin-top:6px;color:var(--ink)">T3 RAIL GRIP is not in your stash.</div>
  <div class="help" style="margin-top:4px;font-size:13px">LOAD WHAT I HAVE fits the other four parts and leaves the
   under rail as it is. The preset stays marked until you own one.</div>
</div>
{hints([(key("LMB"), "pick"), ("double-click", "load"), (key("F2"), "rename"), (key("DEL"), "delete"), (key("1") + key("2") + key("3"), "kits A–C")])}
</div>"""


# ---------------------------------------------------------------------------------------------- screen 5: team deathmatch


def armory_column(x0=1256, y0=132, w=600, h=868):
    gx = x0 + 22
    guns = [dict(id="mako", x=0, y=0, badge="FREE", state="sel"), dict(id="warden", x=0, y=2, badge="FREE"),
            dict(id="heron", x=0, y=4, badge="FREE"), dict(id="bison", x=5, y=0, badge="FREE"),
            dict(id="hornet", x=6, y=2, badge="FREE"), dict(id="mastiff", x=5, y=4, badge="FREE"), dict(id="wren", x=7, y=4, badge="FREE")]
    halos = ""
    for i, (n, t, p, on, over) in enumerate([("NO HALO", 0, "0", False, False), ("T1 · LIGHT", 1, "1", False, False),
                                            ("T2 · MEDIUM", 2, "2", True, False), ("T3 · MEDIUM", 3, "3", False, False),
                                            ("T4 · HEAVY", 4, "5", False, True)]):
        tiers = {0: "0000", 1: "1111", 2: "2222", 3: "3311", 4: "4432"}[t]
        icon = svg_icon(f"svg:halo:mender:{tiers}") if t else ""
        halos += (f'<div class="port{" sel" if on else ""}" style="left:{gx - x0 + i * 112}px;top:0;width:104px;height:124px;'
                  f'position:absolute">{f"<div style=position:absolute;left:20px;top:8px;width:64px;height:64px>{icon}</div>" if icon else ""}'
                  f'<div class="disp" style="position:absolute;left:8px;bottom:26px;font-weight:700;font-size:15px">{n}</div>'
                  f'<span class="chip {"warn" if over else "pts"}" style="position:absolute;left:8px;bottom:6px;font-size:11px">'
                  f'{"+2 OVER" if over else p + " PTS"}</span></div>')
    parts = [dict(id="optic_holo", x=0, y=0, badge="0"), dict(id="optic_reddot", x=1, y=0, badge="0"),
             dict(id="optic_3x", x=2, y=0, badge="0"), dict(id="optic_thermal", x=4, y=0, badge="0"),
             dict(id="stock_tube_t1", x=6, y=0, badge="0"), dict(id="stock_tube_t3", x=8, y=0, badge="2"),
             dict(id="grip_t1", x=0, y=1, badge="0"), dict(id="grip_t2", x=1, y=1, badge="1", state="sel"),
             dict(id="grip_t3", x=2, y=1, badge="2"), dict(id="ugl_launcher", x=3, y=1, badge="0"),
             dict(id="laser", x=5, y=1, badge="0"), dict(id="flashlight", x=6, y=1, badge="0"),
             dict(id="supp_556", x=7, y=1, badge="1"), dict(id="comp_556_t3", x=9, y=1, badge="2"),
             dict(id="mag_30", x=0, y=2, badge="0"), dict(id="mag_45", x=1, y=2, badge="1"), dict(id="mag_drum60", x=2, y=2, badge="2")]
    filt = "".join(f'<span class="f{" on" if n == "ALL" else ""}">{n}</span>' for n in ("ALL", "GUNS", "HALO", "PARTS", "MAGS"))
    return f"""<div class="panel" style="left:{x0}px;top:{y0}px;width:{w}px;height:{h}px"></div>
  <div class="sec" style="left:{gx}px;top:{y0 + 18}px;width:{w - 44}px"><span class="disp" style="font-weight:700;font-size:30px">Armory</span>
   <span class="secsub">everything the mode offers · no counts · nothing at risk</span></div>
  <div class="filters" style="left:{gx}px;top:{y0 + 62}px">{filt}</div>
  <div class="label" style="position:absolute;left:{gx}px;top:{y0 + 102}px;font-size:13px">Guns · drag onto a port</div>
  <div style="position:absolute;left:{gx}px;top:{y0 + 124}px">{grid(10, 6, guns)}</div>
  <div class="label" style="position:absolute;left:{gx}px;top:{y0 + 470}px;font-size:13px">Halo · one tier on the mode's Mender core</div>
  <div style="position:absolute;left:{x0}px;top:{y0 + 492}px;width:{w}px;height:124px">{halos}</div>
  <div class="label" style="position:absolute;left:{gx}px;top:{y0 + 630}px;font-size:13px">Parts for the Mako · points</div>
  <div style="position:absolute;left:{gx}px;top:{y0 + 652}px">{grid(10, 3, parts)}</div>"""


def screen_armory():
    ports, lines = inventory_frame_ports("tdm")
    plate = frame_plate("Rearview", "R6 · V-frame", "Rear-view mirror at the top of the HUD.",
                        ["#5E6B3A", "#B9A77A", "#4E5A63", "#2A2D30"])
    left = frame_column("r6", ports, plate, [2, 2, 2, 2], "mender", 2, lines=lines)
    return f"""<div class="screen" style="{ACCENTS['r6']}">
<div class="bg" style="background-image:url(../img/bg_hangar.jpg);filter:blur(9px)"></div><div class="veil"></div>
{topbar("Inventory", "Team deathmatch · armory", right_btn=f"Confirm {key('ENTER')}")}
{left}{carried_column("tdm")}{armory_column()}
{hints([(key("LMB"), "drag onto a port"), ("double-click", "equip"), (key("1") + key("2") + key("3"), "kits"),
        (key("ESC"), "apply within the points")])}
<div class="help" style="position:absolute;right:64px;bottom:28px">In a match: changes apply on your next spawn</div>
</div>"""


SCREENS = [("01_inventory_stash", screen_stash), ("02_inventory_raid", screen_raid), ("03_gun_edit", screen_gun_edit),
           ("04_presets", screen_presets), ("05_inventory_armory_tdm", screen_armory)]


def find_browser():
    for c in [r"C:\Program Files\Google\Chrome\Application\chrome.exe",
              r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
              r"C:\Program Files\Microsoft\Edge\Application\msedge.exe"]:
        if os.path.exists(c):
            return c
    return None


def main():
    only = next((a.split("=", 1)[1] for a in sys.argv if a.startswith("--only=")), None)
    pages = []
    for name, fn in SCREENS:
        if only and only not in name:
            continue
        html = (f"<!doctype html><html><head><meta charset='utf-8'><style>{FONT_CSS}{CSS}</style></head>"
                f"<body>{fn()}</body></html>")
        path = os.path.join(OUT_HTML, f"{name}.html")
        open(path, "w", encoding="utf-8").write(html)
        pages.append((name, path))
    if "--html-only" in sys.argv:
        return
    exe = find_browser()
    for name, path in pages:
        png = path[:-5] + ".png"
        url = "file:///" + path.replace("\\", "/")
        subprocess.run([exe, "--headless=new", "--disable-gpu", "--hide-scrollbars", "--force-device-scale-factor=1",
                        "--window-size=1920,1080", "--virtual-time-budget=4000", "--allow-file-access-from-files",
                        f"--screenshot={png}", url], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, timeout=120)
        Image.open(png).convert("RGB").save(os.path.join(BRIEF, f"{name}.jpg"), quality=88, optimize=True)
        print("rendered", name)
    if only:
        return
    tw, th, pad, head = 900, 506, 16, 54
    cols = 2
    rows = (len(SCREENS) + cols - 1) // cols
    sheet = Image.new("RGB", (pad + cols * (tw + pad), head + rows * (th + pad + 34)), (20, 24, 28))
    d = ImageDraw.Draw(sheet)
    try:
        f = ImageFont.truetype(os.path.join(FONTS, "BarlowCondensed-Bold.ttf"), 34)
        g = ImageFont.truetype(os.path.join(FONTS, "BarlowCondensed-SemiBold.ttf"), 24)
    except OSError:
        f = g = ImageFont.load_default()
    d.text((pad, 10), "Inventory, gun edit and presets (DIRECTION_LOG 29) · B Night hangar with the frame's accent",
           fill=(240, 236, 228), font=f)
    for i, (name, _) in enumerate(SCREENS):
        x, y = pad + (i % cols) * (tw + pad), head + (i // cols) * (th + pad + 34)
        d.text((x, y), name.replace("_", " "), fill=(63, 217, 200), font=g)
        im = Image.open(os.path.join(BRIEF, f"{name}.jpg")).resize((tw, th), Image.LANCZOS)
        sheet.paste(im, (x, y + 30))
    sheet.save(os.path.join(BRIEF, "_overview.jpg"), quality=86, optimize=True)
    print("overview ok")


main()
