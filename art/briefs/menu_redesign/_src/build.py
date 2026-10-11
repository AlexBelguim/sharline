"""Build the menu-redesign mockups (three directions x four screens) and render them with headless Chrome/Edge.

  python build.py <repo_root> [--html-only]

Writes _src/out/<dir>_<screen>.html (fonts inlined, pictures from _src/img/ by relative path) and renders each to
../<dir>/<screen>.jpg at 1920x1080, then ../_overview.jpg. Run prep.py first (it fills _src/img/).
"""
import base64
import os
import subprocess
import sys

from PIL import Image, ImageDraw, ImageFont

ROOT = sys.argv[1]
HERE = os.path.dirname(os.path.abspath(__file__))
BRIEF = os.path.dirname(HERE)
OUT_HTML = os.path.join(HERE, "out")
FONTS = os.path.join(ROOT, "game", "assets", "fonts")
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

# ---------------------------------------------------------------------------------------------- content

MAPS = [
    # id, name, body, modes, players, tag, available
    ("showhome_v3", "Showhome v3", "Ocean moon", ["TDM", "FFA", "SKYSHOT", "LAUNCHERS"], "2-10", None, True),
    ("showhome", "Showhome", "Ocean moon", ["TDM", "FFA", "SKYSHOT", "LAUNCHERS"], "2-10", None, True),
    ("showhome_full", "Showhome v3 full", "Ocean moon", ["TDM", "FFA", "SKYSHOT", "LAUNCHERS"], "2-10", None, True),
    ("wervik", "Wervik (test)", "The big planet", ["TDM", "FFA"], "2-10", "TEST", True),
    ("extraction", "Extraction", "The big planet", ["TDM", "FFA"], "2-16", "WIP", True),
    ("range", "Gun range", "Range moon", ["RANGE"], "1-10", None, True),
    ("ice", "Next map", "Ice moon", ["TDM"], "-", None, False),
]
PICKED_MAP = "showhome_v3"

MODES = [
    ("tdm", "Team deathmatch", "Two teams. First to 50 kills, or most kills at the horn."),
    ("ffa", "Free-for-all", "Everyone for themselves. First to 25 kills."),
    ("skyshot", "Skyshot", "Low gravity, the Warden only, one shot kills."),
    ("launchers", "Launchers", "Grenade launchers only, no jetpack, faster on foot."),
]
PICKED_MODE = "tdm"

FRAMES = [
    # key, name, body, state, image
    ("standard", "Standard", "A · android", "", "frame_A_full.jpg"),
    ("rearview", "Rearview", "R6 · V-frame", "IN-GAME MODEL", "r6_turn_0.png"),
    ("hover", "Hover", "H2 · hover", "SOON", "frame_H2_full.jpg"),
    ("workframe", "Workframe", "C3 · caged lamps", "IN THE WORKS", "frame_C3_full.jpg"),
    ("screenface", "Screenface", "F1 · screen face", "LOCKED", "frame_F1_full.jpg"),
    ("lantern", "Lantern", "F2a · stocky", "LOCKED", "frame_F2a_full.jpg"),
]

TEAM_A = [("WERVIK", "rearview", "M", True, False, "HOST"), ("KESSLER", "standard", "L", True, False, ""),
          ("NOVA-7", "workframe", "H", False, False, ""), ("BOT 1", "standard", "M", True, True, "")]
TEAM_B = [("ODIN", "lantern", "H", True, False, ""), ("SPARROW", "hover", "L", False, False, ""),
          ("BOT 2", "standard", "M", True, True, ""), ("BOT 3", "rearview", "M", True, True, "")]
HEADS = {"standard": "frame_A_head.jpg", "rearview": "frame_R6_head.jpg", "hover": "frame_H2_head.jpg",
         "workframe": "frame_C3_head.jpg", "screenface": "frame_F1_head.jpg", "lantern": "frame_F2a_head.jpg"}
FRAME_NAMES = {k: n for k, n, *_ in FRAMES}

ICONS = {
    "tdm": '<svg viewBox="0 0 40 40"><path d="M6 8l9-3 9 3v9c0 8-5 12-9 14-4-2-9-6-9-14z" fill="none" '
           'stroke="currentColor" stroke-width="2.4"/><path d="M18 12l9-3 9 3v9c0 8-5 12-9 14" fill="none" '
           'stroke="currentColor" stroke-width="2.4" opacity=".55"/></svg>',
    "ffa": '<svg viewBox="0 0 40 40"><circle cx="20" cy="20" r="11" fill="none" stroke="currentColor" '
           'stroke-width="2.4"/><path d="M20 3v10M20 27v10M3 20h10M27 20h10" stroke="currentColor" '
           'stroke-width="2.4"/></svg>',
    "skyshot": '<svg viewBox="0 0 40 40"><path d="M20 4l4 10 10 1-8 7 3 11-9-6-9 6 3-11-8-7 10-1z" fill="none" '
               'stroke="currentColor" stroke-width="2.4" stroke-linejoin="round"/></svg>',
    "launchers": '<svg viewBox="0 0 40 40"><ellipse cx="20" cy="23" rx="9" ry="11" fill="none" '
                 'stroke="currentColor" stroke-width="2.4"/><path d="M15 9h10M20 9v3M26 6l5-3" fill="none" '
                 'stroke="currentColor" stroke-width="2.4"/></svg>',
    "range": '<svg viewBox="0 0 40 40"><circle cx="20" cy="20" r="14" fill="none" stroke="currentColor" '
             'stroke-width="2.4"/><circle cx="20" cy="20" r="7" fill="none" stroke="currentColor" '
             'stroke-width="2.4"/><circle cx="20" cy="20" r="2" fill="currentColor"/></svg>',
}

# ---------------------------------------------------------------------------------------------- shared css

BASE_CSS = """
*{box-sizing:border-box;margin:0;padding:0}
html,body{width:1920px;height:1080px;overflow:hidden}
body{font-family:'Barlow',sans-serif;font-size:18px;-webkit-font-smoothing:antialiased}
.screen{position:relative;width:1920px;height:1080px;overflow:hidden}
.disp{font-family:'BarlowC',sans-serif;text-transform:uppercase;letter-spacing:.04em}
.bg{position:absolute;inset:0;background-size:cover;background-position:center}
.row{display:flex;align-items:center}
.col{display:flex;flex-direction:column}
.grow{flex:1}
img{display:block}
.topbar{position:absolute;left:64px;right:64px;top:40px;height:64px;display:flex;align-items:center;gap:24px}
.topbar .title{font-family:'BarlowC';font-weight:700;font-size:52px;text-transform:uppercase;letter-spacing:.03em}
.crumb{font-family:'BarlowC';font-weight:600;font-size:20px;text-transform:uppercase;letter-spacing:.12em}
.btn{font-family:'BarlowC';font-weight:700;text-transform:uppercase;letter-spacing:.08em;font-size:22px;
     display:inline-flex;align-items:center;gap:12px;padding:0 26px;height:52px}
.btn.big{font-size:30px;height:72px;padding:0 44px}
.key{font-family:'BarlowC';font-weight:700;font-size:15px;padding:2px 7px;border-radius:3px;letter-spacing:.06em}
.chip{font-family:'BarlowC';font-weight:700;font-size:14px;letter-spacing:.1em;text-transform:uppercase;
      padding:3px 8px;display:inline-block}
.label{font-family:'BarlowC';font-weight:700;font-size:17px;letter-spacing:.16em;text-transform:uppercase}
.help{font-size:15px;line-height:1.35}
.seg{display:inline-flex}
.seg span{font-family:'BarlowC';font-weight:700;font-size:17px;letter-spacing:.06em;text-transform:uppercase;
          padding:0 16px;height:40px;display:flex;align-items:center}
.input{height:46px;display:flex;align-items:center;padding:0 16px;font-size:19px;font-weight:600}
.stepper{display:flex;align-items:center;height:46px}
.stepper b{width:46px;height:46px;display:flex;align-items:center;justify-content:center;font-size:24px}
.stepper i{font-style:normal;width:70px;text-align:center;font-family:'BarlowC';font-weight:700;font-size:26px}
.icon{width:38px;height:38px}
.icon svg{width:100%;height:100%}
.card .num{display:none}
.card .foot .chip{background:rgba(255,255,255,.16);color:inherit;border:0;font-size:12px;padding:2px 6px}
.veil{position:absolute;inset:0}
"""

# ---------------------------------------------------------------------------------------------- themes

THEMES = {
    # A: light painted panels, like the robots' own shells: off-white, charcoal trim, bolts, teal optics.
    "A_workshop": {
        "title": "A · Workshop panels",
        "bg": "bg_workshop.jpg",
        "css": """
:root{--ink:#22262B;--ink2:#5B636C;--panel:#ECE7DB;--panel2:#DCD5C6;--trim:#2B3036;--teal:#1FB7AC;--teal2:#7FE6DC;
      --warn:#E0503A;--shade:linear-gradient(90deg,rgba(236,231,219,.0) 0,rgba(20,24,28,.0) 100%)}
body{color:var(--ink);background:#C9C3B6}
.panel{background:var(--panel);border:3px solid var(--trim);border-radius:10px;position:relative;
       box-shadow:0 10px 0 rgba(0,0,0,.18),inset 0 0 0 2px rgba(255,255,255,.55)}
.veil{background:rgba(222,216,204,.62)}
.panel::before,.panel::after{content:'';position:absolute;width:8px;height:8px;border-radius:50%;
       background:#9C968A;box-shadow:inset 0 1px 0 rgba(0,0,0,.35);top:9px;left:9px}
.panel::after{left:auto;right:9px}
.panel .seam{border-top:2px solid rgba(43,48,54,.14)}
.topbar .title{color:var(--trim)}
.crumb{color:var(--ink2)}
.btn{background:var(--panel);color:var(--trim);border:3px solid var(--trim);border-radius:8px}
.btn.primary{background:var(--teal);color:#0F1E1F;border-color:var(--trim);box-shadow:0 6px 0 var(--trim)}
.key{background:var(--trim);color:var(--panel)}
.chip{background:var(--trim);color:var(--panel);border-radius:4px}
.chip.teal{background:var(--teal);color:#0F1E1F}
.chip.ghost{background:transparent;color:var(--ink2);border:2px solid var(--ink2)}
.label{color:var(--ink2)}
.help{color:var(--ink2)}
.seg{border:3px solid var(--trim);border-radius:8px;overflow:hidden;background:var(--panel2)}
.seg span{color:var(--ink2);border-right:2px solid rgba(43,48,54,.25)}
.seg span:last-child{border-right:0}
.seg span.on{background:var(--trim);color:var(--teal2)}
.input{background:#fff;border:3px solid var(--trim);border-radius:8px}
.stepper{border:3px solid var(--trim);border-radius:8px;background:#fff}
.stepper b{background:var(--panel2)}
.card{background:var(--panel);border:3px solid var(--trim);border-radius:10px;overflow:hidden;position:relative;
      box-shadow:0 6px 0 rgba(0,0,0,.22)}
.card .foot{background:var(--trim);color:var(--panel)}
.card.on{border-color:var(--teal);box-shadow:0 0 0 4px var(--teal),0 8px 0 rgba(0,0,0,.25)}
.card.on .foot{background:var(--teal);color:#0F1E1F}
.card.off{filter:grayscale(1) contrast(.85);opacity:.75}
.nav-item{color:var(--trim)}
.nav-item.active{background:var(--trim);color:var(--panel)}
.nav-item.active .k{color:var(--teal2)}
.nav-item .k{color:var(--teal)}
.nav-item small{color:var(--ink2)}
.nav-item.active small{color:#B9B2A3}
.wordmark{color:#F6F2E8;text-shadow:0 4px 0 var(--trim),0 0 2px var(--trim)}
.wordmark span{color:var(--teal)}
.optic{color:var(--teal)}
.team-a{--team:#1FB7AC}.team-b{--team:#E0503A}
.ready{color:#15867E}.notready{color:var(--ink2)}
.bar{background:var(--panel2);border:2px solid var(--trim);border-radius:4px}
.bar i{background:var(--teal)}
.stage{background:radial-gradient(ellipse at 50% 88%,rgba(31,183,172,.28),transparent 45%),
       linear-gradient(#F3EFE6,#D9D2C3)}
.swatch{border:3px solid var(--trim)}
.swatch.on{box-shadow:0 0 0 3px var(--panel),0 0 0 6px var(--teal)}
.portrait{background:linear-gradient(#E9E5DC,#CFC8B9)}
.thumbtag{background:var(--trim);color:var(--panel)}
.incoming{background:rgba(43,48,54,.86);color:var(--panel)}
""",
    },
    # B: the dark night hangar, closest to a Valorant-like menu: slate glass, cut corners, teal optic glow.
    "B_hangar": {
        "title": "B · Night hangar",
        "bg": "bg_hangar.jpg",
        "css": """
:root{--ink:#EEEAE2;--ink2:#9AA4AD;--panel:rgba(14,19,24,.86);--panel2:rgba(255,255,255,.05);--line:rgba(255,255,255,.10);
      --teal:#38F0D8;--teal2:#9FFFF0;--warn:#FF5A5F}
body{color:var(--ink);background:#0B0F13}
.panel{background:var(--panel);border:1px solid var(--line);
       clip-path:polygon(0 0,calc(100% - 22px) 0,100% 22px,100% 100%,22px 100%,0 calc(100% - 22px));
       backdrop-filter:blur(6px)}
.panel .seam{border-top:1px solid var(--line)}
.veil{background:rgba(5,8,10,.62)}
.topbar .title{color:var(--ink);text-shadow:0 0 24px rgba(56,240,216,.25)}
.crumb{color:var(--teal)}
.btn{background:rgba(255,255,255,.06);color:var(--ink);border:1px solid rgba(255,255,255,.22);
     clip-path:polygon(0 0,calc(100% - 12px) 0,100% 12px,100% 100%,12px 100%,0 calc(100% - 12px))}
.btn.primary{background:var(--teal);color:#062421;border:0;box-shadow:0 0 30px rgba(56,240,216,.45)}
.key{border:1px solid rgba(255,255,255,.35);color:var(--ink)}
.btn.primary .key{border-color:#062421;color:#062421}
.chip{background:rgba(255,255,255,.08);color:var(--ink);border:1px solid rgba(255,255,255,.16)}
.chip.teal{background:rgba(56,240,216,.16);color:var(--teal2);border-color:rgba(56,240,216,.6)}
.chip.ghost{background:transparent;color:var(--ink2)}
.label{color:var(--ink2)}
.help{color:var(--ink2)}
.seg{border:1px solid rgba(255,255,255,.18)}
.seg span{color:var(--ink2)}
.seg span.on{background:rgba(56,240,216,.16);color:var(--teal2);box-shadow:inset 0 -3px 0 var(--teal)}
.input{background:rgba(0,0,0,.35);border:1px solid rgba(255,255,255,.22)}
.stepper{border:1px solid rgba(255,255,255,.22);background:rgba(0,0,0,.35)}
.stepper b{background:rgba(255,255,255,.06)}
.card{background:#10161B;border:1px solid rgba(255,255,255,.12);overflow:hidden;position:relative;
      clip-path:polygon(0 0,calc(100% - 18px) 0,100% 18px,100% 100%,18px 100%,0 calc(100% - 18px))}
.card .foot{background:linear-gradient(transparent,rgba(5,8,10,.92) 40%);color:var(--ink)}
.card.on{border-color:var(--teal);box-shadow:inset 0 0 0 2px var(--teal),0 0 34px rgba(56,240,216,.35)}
.card.on::after{content:'';position:absolute;left:0;top:0;width:44px;height:6px;background:var(--teal)}
.card.off{filter:grayscale(1) brightness(.6)}
.nav-item{color:var(--ink)}
.nav-item.active{color:var(--teal2);text-shadow:0 0 22px rgba(56,240,216,.55)}
.nav-item.active::before{content:'';position:absolute;left:-26px;top:16px;width:6px;height:44px;background:var(--teal);
       box-shadow:0 0 16px var(--teal)}
.nav-item .k{color:var(--ink2)}
.nav-item small{color:var(--ink2)}
.wordmark{color:var(--ink)}
.wordmark span{color:var(--teal);text-shadow:0 0 18px var(--teal)}
.optic{color:var(--teal)}
.team-a{--team:#38F0D8}.team-b{--team:#FF5A5F}
.ready{color:var(--teal)}.notready{color:var(--ink2)}
.bar{background:rgba(255,255,255,.08)}
.bar i{background:var(--teal);box-shadow:0 0 12px var(--teal)}
.stage{background:radial-gradient(ellipse at 50% 90%,rgba(56,240,216,.30),transparent 42%),
       radial-gradient(ellipse at 50% 40%,#1A2630,#0B0F13 70%)}
.swatch{border:1px solid rgba(255,255,255,.3)}
.swatch.on{box-shadow:0 0 0 2px #0B0F13,0 0 0 4px var(--teal),0 0 18px var(--teal)}
.portrait{background:linear-gradient(#C8CDD2,#8F969D)}
.thumbtag{background:rgba(56,240,216,.9);color:#062421}
.incoming{background:rgba(5,8,10,.8);color:var(--ink2);border:1px solid rgba(255,255,255,.2)}
""",
    },
    # C: bold industrial colourways: slate plates, safety-yellow hazard trims, stencil numbers; the accent follows the
    # picked frame's signature colours (R6: olive and teal).
    "C_colourway": {
        "title": "C · Colourway stencil",
        "bg": "bg_yard.jpg",
        "css": """
:root{--ink:#F1EBDD;--ink2:#B7B3A6;--panel:#2F3A42;--panel2:#26303A;--trim:#F2B630;--olive:#6E7D3C;--teal:#3FD9C8;
      --warn:#E5533D}
body{color:var(--ink);background:#1D2328}
.panel{background:var(--panel);border:3px solid #10161B;position:relative;
       box-shadow:6px 6px 0 rgba(0,0,0,.45)}
.panel::before{content:'';position:absolute;left:0;right:0;top:0;height:10px;
       background:repeating-linear-gradient(-45deg,var(--trim) 0 14px,#10161B 14px 28px)}
.panel .seam{border-top:2px dashed rgba(241,235,221,.15)}
.veil{background:rgba(16,22,27,.55)}
.card .num{display:block}
.topbar .title{color:var(--ink);font-size:60px}
.crumb{color:var(--trim)}
.btn{background:var(--panel2);color:var(--ink);border:3px solid #10161B;box-shadow:4px 4px 0 rgba(0,0,0,.5)}
.btn.primary{background:var(--trim);color:#10161B}
.key{background:#10161B;color:var(--trim)}
.chip{background:#10161B;color:var(--ink)}
.chip.teal{background:var(--olive);color:#F1EBDD}
.chip.ghost{background:transparent;color:var(--ink2);border:2px solid var(--ink2)}
.label{color:var(--trim)}
.help{color:var(--ink2)}
.seg{border:3px solid #10161B;background:var(--panel2)}
.seg span{color:var(--ink2);border-right:2px solid #10161B}
.seg span:last-child{border-right:0}
.seg span.on{background:var(--trim);color:#10161B}
.input{background:#1A2127;border:3px solid #10161B;color:var(--ink)}
.stepper{border:3px solid #10161B;background:#1A2127}
.stepper b{background:var(--panel2)}
.card{background:var(--panel);border:3px solid #10161B;overflow:hidden;position:relative;box-shadow:5px 5px 0 rgba(0,0,0,.5)}
.card .num{position:absolute;left:10px;top:6px;font-family:'BarlowC';font-weight:700;font-size:40px;color:rgba(241,235,221,.9);
       text-shadow:2px 2px 0 #10161B;z-index:2}
.card .foot{background:#10161B;color:var(--ink)}
.card.on{border-color:var(--trim);box-shadow:5px 5px 0 rgba(0,0,0,.5),0 0 0 3px var(--trim)}
.card.on .foot{background:var(--trim);color:#10161B}
.card.off{filter:grayscale(1) brightness(.7)}
.nav-item{color:var(--ink)}
.nav-item.active{background:var(--trim);color:#10161B}
.nav-item .k{color:var(--trim)}
.nav-item.active .k{color:#10161B}
.nav-item small{color:var(--ink2)}
.nav-item.active small{color:#3A3423}
.wordmark{color:var(--ink)}
.wordmark span{color:var(--trim)}
.optic{color:var(--teal)}
.team-a{--team:#F2B630}.team-b{--team:#E5533D}
.ready{color:#A9D86E}.notready{color:var(--ink2)}
.bar{background:#1A2127;border:2px solid #10161B}
.bar i{background:repeating-linear-gradient(90deg,var(--olive) 0 10px,#7F9047 10px 20px)}
.stage{background:radial-gradient(ellipse at 50% 90%,rgba(110,125,60,.55),transparent 45%),
       linear-gradient(#3A4650,#1D2328)}
.swatch{border:3px solid #10161B}
.swatch.on{box-shadow:0 0 0 3px var(--trim)}
.portrait{background:linear-gradient(#C9C6BE,#9F9B90)}
.thumbtag{background:var(--trim);color:#10161B}
.incoming{background:repeating-linear-gradient(-45deg,rgba(242,182,48,.92) 0 16px,rgba(16,22,27,.92) 16px 32px);
          color:#10161B}
.incoming b{background:var(--trim);padding:4px 10px}
""",
    },
}

# ---------------------------------------------------------------------------------------------- pieces


def chips(modes, picked=None):
    return "".join(f'<span class="chip{" teal" if m == picked else ""}">{m}</span>' for m in modes)


def map_card(m, n, w=278, h=236, picked=PICKED_MAP):
    mid, name, body, modes, players, tag, available = m
    on = " on" if mid == picked else ""
    off = "" if available else " off"
    thumb = f'../img/map_{mid}.jpg' if available else '../img/map_range.jpg'
    tagh = f'<span class="chip thumbtag" style="position:absolute;right:10px;top:10px">{tag}</span>' if tag else ""
    inc = ('<div class="incoming disp" style="position:absolute;inset:0;display:flex;align-items:center;'
           'justify-content:center;font-weight:700;font-size:26px;letter-spacing:.2em"><b>Incoming</b></div>'
           if not available else "")
    th = round(w * 9 / 16)
    return f"""<div class="card{on}{off}" style="width:{w}px;height:{h}px">
  <div class="num">{n:02d}</div>
  <div style="position:relative;height:{th}px;background:url({thumb}) center/cover">{tagh}{inc}</div>
  <div class="foot" style="padding:10px 14px 12px;height:{h - th}px">
    <div class="row"><div class="disp" style="font-weight:700;font-size:25px;white-space:nowrap">{name}</div><div class="grow"></div>
      <div class="disp" style="font-weight:600;font-size:16px;opacity:.85;white-space:nowrap">{players}</div></div>
    <div class="row" style="gap:5px;margin-top:5px;white-space:nowrap">{chips(modes)}<div class="grow"></div><span class="disp"
      style="font-size:13px;font-weight:600;opacity:.7;letter-spacing:.1em">{body}</span></div>
  </div></div>"""


def mode_card(md, picked=PICKED_MODE, w=278):
    mid, name, blurb = md
    on = " on" if mid == picked else ""
    return f"""<div class="card{on}" style="width:{w}px;height:150px;padding:16px 18px">
  <div class="row" style="gap:12px"><div class="icon optic">{ICONS[mid]}</div>
  <div class="disp" style="font-weight:700;font-size:25px;white-space:nowrap">{name}</div></div>
  <div class="help" style="margin-top:12px">{blurb}</div></div>"""


def frame_card(f, picked="rearview", w=186, h=356):
    key, name, body, state, img = f
    on = " on" if key == picked else ""
    off = " off" if state in ("LOCKED",) else ""
    concept = "concept" if img.endswith(".jpg") else ""
    fit = "object-fit:cover;object-position:50% 0"
    solid = "" if state == "IN-GAME MODEL" else "background:rgba(12,16,20,.82);color:#EEE;border:0;"
    badge = (f'<span class="chip {"teal" if state == "IN-GAME MODEL" else ""}" '
             f'style="position:absolute;left:8px;top:8px;font-size:12px;{solid}">{state}</span>' if state else "")
    return f"""<div class="card{on}{off}" style="width:{w}px;height:{h}px">
  <div class="portrait" style="height:{h - 62}px;position:relative">
    <img class="{concept}" src="../img/{img}" style="width:100%;height:100%;{fit}">{badge}</div>
  <div class="foot" style="height:62px;padding:8px 12px"><div class="disp" style="font-weight:700;font-size:24px">{name}</div>
  <div style="font-size:13px;opacity:.8;margin-top:-2px">{body}</div></div></div>"""


def nav(items, start=0):
    out = []
    for i, (label, small, active) in enumerate(items, start):
        k = f'<span class="k disp" style="font-size:20px;font-weight:700;margin-right:16px">{i + 1:02d}</span>' if label != "Quit" else ""
        sm = f'<small style="font-family:Barlow;font-size:15px;text-transform:none;letter-spacing:0;margin-left:14px;font-weight:500">{small}</small>' if small else ""
        out.append(f'<div class="nav-item disp{" active" if active else ""}" style="position:relative;font-weight:700;'
                   f'font-size:{44 if active else 36}px;padding:6px 22px;display:flex;align-items:baseline">{k}{label}{sm}</div>')
    return "".join(out)


# ---------------------------------------------------------------------------------------------- screens


def screen_main(t):
    return f"""<div class="screen">
<div class="bg" style="background-image:url(../img/{t['bg']})"></div>
<div style="position:absolute;inset:0;background:linear-gradient(90deg,rgba(0,0,0,.55),rgba(0,0,0,0) 45%)"></div>
<div class="stage-floor" style="position:absolute;left:980px;bottom:60px;width:620px;height:90px;border-radius:50%;
  background:radial-gradient(ellipse,rgba(0,0,0,.45),transparent 70%)"></div>
<img src="../img/r6_hero.png" style="position:absolute;left:1000px;bottom:96px;height:820px">
<div style="position:absolute;left:72px;top:64px">
  <div class="wordmark disp" style="font-weight:700;font-size:92px;line-height:.9">Shard<span>/</span>Line</div>
  <div class="disp" style="font-size:20px;font-weight:600;letter-spacing:.3em;color:#fff;opacity:.8;margin-top:6px">Prototype 0.1</div>
</div>
<div class="panel" style="position:absolute;left:56px;top:250px;width:560px;padding:30px 30px 30px 30px">
  {nav([("Play", "", True)])}
  <div style="margin:2px 0 10px 76px;display:flex;gap:10px">
    <span class="btn primary" style="height:48px;font-size:22px">Host game</span><span class="btn" style="height:48px;font-size:22px">Join game</span></div>
  {nav([("Gun range", "friends can join", False), ("Loadout", "frame · guns · halo", False),
        ("Friends", "3 online · 1 request", False), ("History", "", False), ("Settings", "", False), ("Quit", "", False)], 1)}
</div>
<div class="panel" style="position:absolute;right:64px;top:84px;width:400px;padding:24px 26px">
  <div class="label">Your frame</div>
  <div class="disp" style="font-weight:700;font-size:54px;line-height:1">Rearview</div>
  <div class="help" style="margin-top:2px">R6 · V-frame · hammerhead optics</div>
  <div class="seam" style="margin:16px 0 14px"></div>
  <div class="label">Passive</div><div style="font-weight:600;margin-top:4px">Rear-view mirror</div>
  <div class="help">A camera facing back: a small mirror at the top of the HUD. Not while aiming.</div>
  <div class="row" style="gap:10px;margin-top:16px">
    <div class="swatch on" style="width:34px;height:34px;background:#5E6B3A"></div>
    <div class="swatch" style="width:34px;height:34px;background:#B9A77A"></div>
    <div class="swatch" style="width:34px;height:34px;background:#4E5A63"></div>
    <div class="swatch" style="width:34px;height:34px;background:#2A2D30"></div>
    <div class="grow"></div><span class="btn" style="height:42px;font-size:18px">Loadout <span class="key">L</span></span></div>
</div>
<div class="panel" style="position:absolute;left:56px;bottom:52px;width:560px;padding:18px 22px">
  <div class="row" style="gap:16px">
    <div class="portrait" style="width:72px;height:72px;overflow:hidden;border-radius:6px"><img src="../img/frame_R6_head.jpg" style="width:100%"></div>
    <div><div class="disp" style="font-weight:700;font-size:32px">Wervik</div><div class="help">Edit name · 3 friends online</div></div>
    <div class="grow"></div><span class="chip teal">Online</span></div>
</div>
<div class="disp" style="position:absolute;right:64px;bottom:40px;font-size:16px;letter-spacing:.14em;color:#fff;opacity:.75">
  v0.1.0-proto · UDP 47820 · LAN 192.168.1.23</div>
</div>"""


def screen_host(t):
    cards = "".join(map_card(m, i + 1) for i, m in enumerate(MAPS))
    modes = "".join(mode_card(m) for m in MODES)
    return f"""<div class="screen">
<div class="bg" style="background-image:url(../img/{t['bg']});filter:blur(7px)"></div><div class="veil"></div>
<div class="topbar"><div class="title">Host game</div><div class="crumb">Play / host game</div><div class="grow"></div>
  <span class="btn">Back <span class="key">Esc</span></span></div>
<div class="panel" style="position:absolute;left:64px;top:132px;width:1236px;height:864px;padding:26px 28px">
  <div class="row"><div class="label">Map</div><div class="grow"></div><div class="help">7 maps from maps.ron · 1 incoming</div></div>
  <div style="display:flex;flex-wrap:wrap;gap:16px;margin-top:12px">{cards}</div>
  <div class="row" style="margin-top:20px"><div class="label">Mode · Showhome v3</div><div class="grow"></div>
    <div class="help">The map's own modes</div></div>
  <div class="row" style="gap:16px;margin-top:12px">{modes}</div>
</div>
<div class="panel" style="position:absolute;right:64px;top:132px;width:520px;height:864px;padding:26px 28px">
  <div class="label">Lobby name</div><div class="input" style="margin-top:8px">WERVIK'S GAME</div>
  <div class="label" style="margin-top:20px">Who can join</div>
  <div class="seg" style="margin-top:8px"><span class="on">Join code</span><span>Friends</span><span>LAN</span><span>Direct IP</span></div>
  <div class="help" style="margin-top:6px">Friends paste the invite code; it works over the internet.</div>
  <div class="label" style="margin-top:20px">Max players</div>
  <div class="row" style="gap:14px;margin-top:8px"><div class="stepper"><b>-</b><i>10</i><b>+</b></div>
    <div class="help">2-10 · this map seats 10 · 5 v 5</div></div>
  <div class="label" style="margin-top:20px">Tick rate</div>
  <div class="seg" style="margin-top:8px"><span>60 Hz</span><span class="on">120 Hz</span></div>
  <div class="label" style="margin-top:20px">Snapshots</div>
  <div class="seg" style="margin-top:8px"><span>30</span><span class="on">60</span><span>120</span></div>
  <div class="help" style="margin-top:6px">About 5.5 Mbit/s up with 10 players.</div>
  <div class="label" style="margin-top:20px">Port</div>
  <div class="row" style="gap:14px;margin-top:8px"><div class="input" style="width:140px">47820</div><div class="help">UDP · forwarded for internet joins</div></div>
  <div class="seam" style="margin:26px 0 18px"></div>
  <div class="disp" style="font-weight:700;font-size:24px">Showhome v3 · Team deathmatch</div>
  <div class="help">First to 50 kills · 10 players · the lobby opens next</div>
  <div style="margin-top:18px"><span class="btn primary big">Create lobby <span class="key">Enter</span></span></div>
</div>
</div>"""


def player_row(p, i):
    name, frame, weight, ready, bot, role = p
    rd = '<span class="ready disp" style="font-weight:700;font-size:20px">Ready</span>' if ready else \
        '<span class="notready disp" style="font-weight:700;font-size:20px">Not ready</span>'
    tag = '<span class="chip ghost" style="margin-left:8px">Bot</span>' if bot else (
        f'<span class="chip teal" style="margin-left:8px">{role}</span>' if role else "")
    return f"""<div class="row" style="gap:14px;padding:10px 12px;border-left:6px solid var(--team);margin-top:10px;
   background:rgba(127,127,127,.10)">
  <div class="portrait" style="width:58px;height:58px;overflow:hidden;border-radius:4px"><img src="../img/{HEADS[frame]}" style="width:100%"></div>
  <div><div class="row"><span class="disp" style="font-weight:700;font-size:28px">{name}</span>{tag}</div>
  <div class="help">{FRAME_NAMES[frame]} · weight {dict(L='light', M='medium', H='heavy')[weight]}</div></div>
  <div class="grow"></div><span class="chip">{weight}</span>{rd}</div>"""


def screen_lobby(t):
    a = "".join(player_row(p, i) for i, p in enumerate(TEAM_A))
    b = "".join(player_row(p, i) for i, p in enumerate(TEAM_B))
    open_slot = ('<div class="row" style="gap:14px;padding:10px 12px;margin-top:10px;border:2px dashed rgba(127,127,127,.5);'
                 'height:78px"><span class="disp help" style="font-size:22px;font-weight:700">Open slot</span><div class="grow"></div>'
                 '<span class="btn" style="height:42px;font-size:18px">Invite</span></div>')
    return f"""<div class="screen">
<div class="bg" style="background-image:url(../img/{t['bg']});filter:blur(7px)"></div><div class="veil"></div>
<div class="topbar"><div class="title">Lobby</div><div class="crumb">Wervik's game · 8 / 10</div><div class="grow"></div>
  <span class="chip teal" style="font-size:18px;padding:8px 14px">Join code SL1-7Q4K-M2XD</span><span class="btn">Copy</span>
  <span class="btn">Leave</span></div>
<div class="card" style="position:absolute;left:64px;top:132px;width:520px;height:300px">
  <div style="height:230px;background:url(../img/map_showhome_v3.jpg) center/cover"></div>
  <div class="foot" style="padding:10px 16px;height:70px"><div class="row"><div class="disp" style="font-weight:700;font-size:30px">Showhome v3</div>
  <div class="grow"></div>{chips(["TDM"], "TDM")}</div></div></div>
<div class="panel" style="position:absolute;left:64px;top:456px;width:520px;height:540px;padding:24px 26px">
  <div class="label">Match settings · host</div>
  <div class="label" style="margin-top:16px;font-size:14px">Mode</div>
  <div class="seg" style="margin-top:6px"><span class="on">Team deathmatch</span><span>Free-for-all</span></div>
  <div class="label" style="margin-top:14px;font-size:14px">Variant</div>
  <div class="seg" style="margin-top:6px"><span class="on">Standard</span><span>Skyshot</span><span>Launchers</span></div>
  <div class="label" style="margin-top:14px;font-size:14px">Mag check</div>
  <div class="seg" style="margin-top:6px"><span class="on">Estimate</span><span>Exact · round counter</span></div>
  <div class="row" style="gap:24px;margin-top:14px">
    <div><div class="label" style="font-size:14px">Score limit</div><div class="stepper" style="margin-top:6px"><b>-</b><i>50</i><b>+</b></div></div>
    <div><div class="label" style="font-size:14px">Snapshots</div><div class="seg" style="margin-top:6px"><span>30</span><span class="on">60</span><span>120</span></div></div></div>
  <div class="help" style="margin-top:8px">120 Hz · about 5.5 Mbit/s up</div>
  <div class="row" style="gap:12px;margin-top:18px"><span class="btn">Add bot</span><span class="btn">Remove bot</span></div>
</div>
<div class="panel team-a" style="position:absolute;left:612px;top:132px;width:600px;height:740px;padding:24px 26px">
  <div class="row"><div class="disp" style="font-weight:700;font-size:38px;color:var(--team)">Team A</div><div class="grow"></div>
  <div class="disp" style="font-size:24px;font-weight:700">4 / 5</div></div>{a}{open_slot}</div>
<div class="panel team-b" style="position:absolute;left:1240px;top:132px;width:616px;height:740px;padding:24px 26px">
  <div class="row"><div class="disp" style="font-weight:700;font-size:38px;color:var(--team)">Team B</div><div class="grow"></div>
  <div class="disp" style="font-size:24px;font-weight:700">4 / 5</div></div>{b}{open_slot}</div>
<div style="position:absolute;left:612px;right:64px;bottom:84px;display:flex;gap:16px;align-items:center">
  <span class="btn">Loadout <span class="key">L</span></span><span class="btn">Switch team</span><span class="btn">Friends</span>
  <div class="grow"></div><span class="help" style="color:#fff">6 of 8 ready</span>
  <span class="btn">Ready</span><span class="btn primary big">Start match</span></div>
</div>"""


def screen_loadout(t):
    cards = "".join(frame_card(f) for f in FRAMES)
    turns = "".join(f'<div class="card{" on" if i == 0 else ""}" style="width:96px;height:120px">'
                    f'<div class="portrait" style="height:120px"><img src="../img/r6_turn_{i}.png" '
                    f'style="width:100%;height:100%;object-fit:contain"></div></div>' for i in range(4))
    sw = "".join(f'<div class="swatch{" on" if i == 0 else ""}" style="width:44px;height:44px;background:{c}"></div>'
                 for i, c in enumerate(["#5E6B3A", "#B9A77A", "#4E5A63", "#2A2D30"]))

    def stat(label, v, txt):
        return (f'<div class="row" style="gap:12px;margin-top:10px"><div class="label" style="width:110px;font-size:15px">{label}</div>'
                f'<div class="bar grow" style="height:14px;position:relative"><i style="position:absolute;left:0;top:0;bottom:0;width:{v}%"></i></div>'
                f'<div class="disp" style="width:70px;text-align:right;font-weight:700">{txt}</div></div>')

    def kit(label, name, sub, img=None):
        pic = (f'<div style="width:120px;height:68px;background:url(../img/{img}) center/cover;border-radius:4px"></div>'
               if img else "")
        return (f'<div class="card" style="height:92px;padding:12px 14px;display:flex;align-items:center;gap:14px;margin-top:10px">'
                f'{pic}<div><div class="label" style="font-size:13px">{label}</div><div class="disp" style="font-weight:700;font-size:24px">{name}</div>'
                f'<div class="help" style="font-size:13px">{sub}</div></div></div>')

    return f"""<div class="screen">
<div class="bg" style="background-image:url(../img/{t['bg']});filter:blur(9px)"></div><div class="veil"></div>
<div class="topbar"><div class="title">Loadout</div>
  <div class="seg" style="margin-left:20px"><span class="on">Frame</span><span>Guns</span><span>Halo</span><span>Grenades</span></div>
  <div class="grow"></div><div class="seg"><span class="on">A</span><span>B</span><span>C</span></div><span class="btn">Back <span class="key">Esc</span></span></div>
<div class="panel" style="position:absolute;left:64px;top:132px;width:660px;height:864px;padding:24px 26px">
  <div class="row"><div class="label">Frames</div><div class="grow"></div><div class="help">The body you play · its passive and ultimate</div></div>
  <div style="display:flex;flex-wrap:wrap;gap:16px;margin-top:14px">{cards}</div>
  <div class="help" style="margin-top:14px">Concept portraits until each frame is modelled; REARVIEW is R6 from the game's own model.</div>
</div>
<div class="stage" style="position:absolute;left:752px;top:132px;width:600px;height:864px;overflow:hidden;
   clip-path:polygon(0 0,100% 0,100% 100%,0 100%)">
  <img src="../img/r6_hero.png" style="position:absolute;left:50%;bottom:196px;height:600px;transform:translateX(-50%)">
  <div class="disp" style="position:absolute;left:0;right:0;bottom:152px;text-align:center;font-weight:700;letter-spacing:.3em;opacity:.7">
    &#9664; Drag to turn &#9654;</div>
  <div style="position:absolute;left:24px;right:24px;bottom:16px;display:flex;gap:12px;justify-content:center">{turns}</div>
  <div style="position:absolute;left:24px;top:22px"><div class="label">Colourway</div><div class="row" style="gap:12px;margin-top:8px">{sw}</div></div>
</div>
<div class="panel" style="position:absolute;right:64px;top:132px;width:476px;height:864px;padding:24px 26px">
  <div class="disp" style="font-weight:700;font-size:60px;line-height:1">Rearview</div>
  <div class="help">R6 · V-frame · hammerhead optics</div>
  {stat("Health", 100, "100%")}{stat("Speed", 100, "100%")}{stat("Hitbox", 100, "Std")}
  <div class="card" style="padding:14px 16px;margin-top:18px"><div class="label" style="font-size:14px">Passive</div>
    <div class="disp" style="font-weight:700;font-size:26px">Rear-view mirror</div>
    <div class="help">A camera facing back: a small mirror at the top of the HUD. Not while aiming.</div></div>
  <div class="card" style="padding:14px 16px;margin-top:12px"><div class="label" style="font-size:14px">Ultimate · X</div>
    <div class="disp" style="font-weight:700;font-size:26px">Not yet</div>
    <div class="help">It charges and fires; its effect comes later.</div></div>
  <div class="seam" style="margin:18px 0 6px"></div>
  {kit("Primary", "AR-7 Mako", "Assault rifle · red dot", "mako.jpg")}
  {kit("Sidearm", "FP-57 Wren", "Pistol")}
  {kit("Grenades", "Smoke · EMP · Gas", "The wheel: G, hold for the rest")}
</div>
</div>"""


SCREENS = [("main", screen_main), ("host", screen_host), ("lobby", screen_lobby), ("loadout", screen_loadout)]


def find_browser():
    for c in [r"C:\Program Files\Google\Chrome\Application\chrome.exe",
              r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
              r"C:\Program Files\Microsoft\Edge\Application\msedge.exe"]:
        if os.path.exists(c):
            return c
    return None


def main():
    pages = []
    for key, t in THEMES.items():
        for name, fn in SCREENS:
            html = (f"<!doctype html><html><head><meta charset='utf-8'><style>{FONT_CSS}{BASE_CSS}{t['css']}</style>"
                    f"</head><body>{fn(t)}</body></html>")
            path = os.path.join(OUT_HTML, f"{key}_{name}.html")
            open(path, "w", encoding="utf-8").write(html)
            pages.append((key, name, path))
    if "--html-only" in sys.argv:
        return
    exe = find_browser()
    for key, name, path in pages:
        os.makedirs(os.path.join(BRIEF, key), exist_ok=True)
        png = path[:-5] + ".png"
        url = "file:///" + path.replace("\\", "/")
        subprocess.run([exe, "--headless=new", "--disable-gpu", "--hide-scrollbars", "--force-device-scale-factor=1",
                        "--window-size=1920,1080", "--virtual-time-budget=4000", "--allow-file-access-from-files",
                        f"--screenshot={png}", url], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
                       timeout=120)
        Image.open(png).convert("RGB").save(os.path.join(BRIEF, key, f"{name}.jpg"), quality=88, optimize=True)
        print("rendered", key, name)
    # The overview: a row per direction, four screens each.
    tw, th, pad, head = 640, 360, 16, 54
    sheet = Image.new("RGB", (pad + 4 * (tw + pad), head + 3 * (th + pad + 40)), (24, 27, 31))
    d = ImageDraw.Draw(sheet)
    try:
        f = ImageFont.truetype(os.path.join(FONTS, "BarlowCondensed-Bold.ttf"), 34)
        g = ImageFont.truetype(os.path.join(FONTS, "BarlowCondensed-SemiBold.ttf"), 24)
    except OSError:
        f = g = ImageFont.load_default()
    d.text((pad, 10), "Menu redesign: three directions (main menu, host game, lobby, loadout)", fill=(240, 236, 228), font=f)
    for r, (key, t) in enumerate(THEMES.items()):
        y = head + r * (th + pad + 40)
        d.text((pad, y), t["title"], fill=(63, 217, 200), font=g)
        for c, (name, _) in enumerate(SCREENS):
            im = Image.open(os.path.join(BRIEF, key, f"{name}.jpg")).resize((tw, th), Image.LANCZOS)
            sheet.paste(im, (pad + c * (tw + pad), y + 36))
    sheet.save(os.path.join(BRIEF, "_overview.jpg"), quality=86, optimize=True)
    print("overview ok")


main()
