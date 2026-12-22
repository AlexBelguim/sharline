"""Builds design/progress/index.html: one self-contained page (pictures embedded) with every workstream's status,
its newest pictures and the decisions so far. Run: python design/progress/make_report.py
Edit decisions.json beside it to add decisions and notes."""
import base64, datetime, html, io, json, os, re
from pathlib import Path
from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
HERE = Path(__file__).resolve().parent

# (title, kind, files that mean "done", folders whose pictures belong to it)
STREAMS = [
    ("White frame (ANDROID) and the rebuilt HOUND and SKITTER", "art", ["game/assets/models/machines/hound.glb"], ["art/mocks/capture/robot_hitboxes", "art/mocks/capture/frames_uplink", "art/mocks/capture/frames_cast"]),
    ("Dev workflow: map viewer, map data, checks, catalog", "code", ["AGENTS.md"], ["art/mocks/devflow"]),
    ("HARBOUR FRONT V2", "map", ["design/maps/harbour_front/V2.md"], ["art/mocks/capture/harbour_front"]),
    ("Map kit: pieces as data, placement rules, comment pins", "code", ["design/systems/MAP_KIT.md"], ["art/mocks/kit"]),
    ("Campaign mission 1-1: NIGHT SHIFT (playable)", "code", ["design/systems/CAMPAIGN_PLAYTEST_1.md"], []),
    ("Kit requests: pieces the user approves from pictures", "design", ["design/maps/KIT_REQUESTS.md"], ['art/mocks/kit/requests']),
    ("HULLFALL story rebuild", "code", ["design/maps/colony_wreck/PLAYTEST_STORY.md"], ["art/mocks/capture/hullfall/hullfall-story"]),
    ("SKYFOOT story rebuild", "code", [], ["art/mocks/capture/plumb_line"]),
    ("Story layouts for every map", "design", ['design/maps/ice_station/STORY_LAYOUT.md', 'design/maps/harbour_front/STORY_LAYOUT.md', 'design/maps/canyon_reactor/STORY_LAYOUT.md', 'design/maps/colony_wreck/STORY_LAYOUT.md', 'design/maps/tether_base/STORY_LAYOUT.md', 'design/maps/deep_city/STORY_LAYOUT.md', 'design/maps/cruise_liner/STORY_LAYOUT.md'], ['design/maps/ice_station', 'design/maps/harbour_front', 'design/maps/canyon_reactor', 'design/maps/colony_wreck', 'design/maps/tether_base', 'design/maps/deep_city', 'design/maps/cruise_liner']),
    ("Breakable glass and bullet holes", "code", ["game/DESIGN_DELTAS.md"], ["art/mocks/impacts"]),
    ("RIMEWELL story rebuild", "code", [], ["art/mocks/capture/rimewell"]),
    ("Build: HOLLOW SUN", "code", ["design/maps/canyon_reactor/BUILD_NOTES.md"], ["art/mocks/maps/hollow_sun"]),
    ("Build: PLUMB LINE", "code", ["design/maps/tether_base/BUILD_NOTES.md"], ["art/mocks/maps/plumb_line"]),
    ("Build: HULLFALL", "code", ["design/maps/colony_wreck/BUILD_NOTES.md"], ["art/mocks/maps/hullfall"]),
    ("Build: RIMEWELL", "code", ["design/maps/ice_station/BUILD_NOTES.md"], ["art/mocks/maps/rimewell"]),
    ("Build: OPALINE", "code", ["design/maps/cruise_liner/BUILD_NOTES.md"], ["art/mocks/maps/opaline"]),
    ("Build: LANTERN REEF", "code", ["design/maps/deep_city/BUILD_NOTES.md"], ["art/mocks/maps/lantern_reef"]),
    ("Builder mode (every map)", "code", ["design/systems/BUILDER_MODE.md"], ["art/mocks/builder"]),
    ("Capture mode (in-game pictures)", "code", ["design/systems/CAPTURE_MODE.md"], ["art/mocks/capture"]),
    ("AI rework (bots and machines)", "code", ["design/systems/AI_REWORK.md"], []),
    ("Map: capital city (design)", "map", ["design/maps/capital_city/MAP.md"], ["design/maps/capital_city", "art/mocks/maps/capital_city"]),
    ("Trading, crafting and contracts (design)", "design", ["design/systems/ECONOMY.md"], ["design/systems/economy"]),
    ("Map: canyon reactor", "map", ["design/maps/canyon_reactor/MAP.md"], ["design/maps/canyon_reactor"]),
    ("Map: tether base (space elevator)", "map", ["design/maps/tether_base/MAP.md"], ["design/maps/tether_base"]),
    ("Map: crashed ship wreck", "map", ["design/maps/colony_wreck/MAP.md"], ["design/maps/colony_wreck"]),
    ("Map: ice research station", "map", ["design/maps/ice_station/MAP.md"], ["design/maps/ice_station"]),
    ("Map: cruise liner", "map", ["design/maps/cruise_liner/MAP.md"], ["design/maps/cruise_liner"]),
    ("Map: underwater city", "map", ["design/maps/deep_city/MAP.md"], ["design/maps/deep_city"]),
    ("Campaign and lore", "design", ["design/systems/CAMPAIGN.md", "design/systems/CAMPAIGN_LORE_BIBLE.md"], []),
    ("Enemies, bosses and bot AI", "design", ["design/systems/ENEMIES.md", "design/systems/AI_TECH.md"], ["art/mocks/enemies"]),
    ("UI in the ink-and-cel style", "design", ["design/ui/ink_cel/UI_STYLE.md", "design/ui/ink_cel/IMPLEMENTATION_PLAN.md"], ["design/ui/ink_cel"]),
    ("Lootable containers (models)", "code", ["design/systems/CONTAINERS.md", "game/crates/val_etf/src/harbour/containers.rs"], ["art/mocks/containers"]),
    ("Harbour props and trees (done)", "code", ["game/crates/val_etf/src/harbour/props.rs"], ["art/mocks/props"]),
    ("Harbour map views (done)", "map", ["art/mocks/harbour_views/bird_views.png"], ["art/mocks/harbour_views"]),
    ("New guns: Lanternfish beam rifle, Walrus pump shotgun", "code", [], ["art/mocks/new_guns"]),
    ("Machines: HOUND and SKITTER", "code", [], ["art/mocks/machines"]),
    ("Player frames in flat cel", "code", [], ["art/mocks/frames_flat"]),
    ("Map concept art (batch, later)", "art", [], ["art/concepts/new_maps"]),
]


def thumb(p: Path, w=900):
    im = Image.open(p).convert("RGB")
    if im.width > w:
        im = im.resize((w, round(im.height * w / im.width)), Image.LANCZOS)
    b = io.BytesIO()
    im.save(b, "JPEG", quality=82)
    return "data:image/jpeg;base64," + base64.b64encode(b.getvalue()).decode()


def ago(t):
    s = datetime.datetime.now().timestamp() - t
    return f"{int(s // 60)} min ago" if s < 3600 else (f"{s / 3600:.1f} h ago" if s < 86400 else datetime.datetime.fromtimestamp(t).strftime("%d %b"))


def decisions_from(md: Path):
    """The lines under a heading about decisions or open questions, if the doc has one."""
    out, on = [], False
    for line in md.read_text(encoding="utf-8", errors="replace").splitlines():
        if re.match(r"^#{1,4} ", line):
            on = bool(re.search(r"(?i)decision|open question|for the user|to decide", line))
            continue
        if on and re.match(r"^\s*(\d+\.|[-*])\s+", line):
            out.append(re.sub(r"^\s*(\d+\.|[-*])\s+", "", line).strip())
    return out[:8]


def main():
    notes = json.loads((HERE / "decisions.json").read_text(encoding="utf-8"))
    cards = []
    for title, kind, done, folders in STREAMS:
        have = [ROOT / f for f in done if (ROOT / f).exists()]
        pics = []
        for f in folders:
            d = ROOT / f
            if d.is_dir():
                pics += [p for p in d.rglob("*.png") if "_src" not in p.parts and "src" not in p.parts]
        pics.sort(key=lambda p: p.stat().st_mtime, reverse=True)
        if done and len(have) == len(done):
            status, cls = "done", "done"
        elif have or pics:
            status, cls = "in progress", "wip"
        else:
            status, cls = "waiting" if kind != "art" else "not started", "wait"
        times = [p.stat().st_mtime for p in have + pics]
        when = ago(max(times)) if times else ""
        qs = []
        for f in have:
            if f.suffix == ".md":
                qs += decisions_from(f)
        docs = "".join(f'<li><code>{html.escape(str(f.relative_to(ROOT)))}</code></li>' for f in have)
        imgs = "".join(
            f'<figure><img src="{thumb(p)}"><figcaption>{html.escape(str(p.relative_to(ROOT)))} · {ago(p.stat().st_mtime)}</figcaption></figure>'
            for p in pics[:6])
        qhtml = ("<h4>Decisions it asks of you</h4><ul>" + "".join(f"<li>{html.escape(q)}</li>" for q in qs[:8]) + "</ul>") if qs else ""
        cards.append(f'''<section class="card {cls}"><header><h3>{html.escape(title)}</h3><span class="pill {cls}">{status}</span>
<span class="when">{when}</span></header>{('<ul class="docs">' + docs + '</ul>') if docs else ''}{qhtml}<div class="pics">{imgs}</div></section>''')
    made = "".join(f"<li><b>{html.escape(d['when'])}</b> {html.escape(d['text'])}</li>" for d in notes["decided"])
    open_ = "".join(f"<li>{html.escape(d)}</li>" for d in notes["open"])
    log = "".join(f"<li><b>{html.escape(d['when'])}</b> {html.escape(d['text'])}</li>" for d in reversed(notes["log"]))
    sess = "".join(f"<li><b>{html.escape(s['name'])}</b>: {html.escape(s['state'])}</li>" for s in notes["sessions"])
    page = f'''<!doctype html><html><head><meta charset="utf-8"><title>val etf progress</title><style>
body{{margin:0;font:15px/1.45 "Segoe UI",system-ui,sans-serif;background:#eef2f7;color:#15161c}}
.top{{background:#15161c;color:#fff;padding:18px 28px}}.top h1{{margin:0;font-size:24px}}.top p{{margin:4px 0 0;color:#b9c2d6}}
main{{padding:20px 28px;display:grid;gap:18px}}.row{{display:grid;grid-template-columns:1fr 1fr;gap:18px}}
.box{{background:#fff;border:3px solid #15161c;border-radius:10px;padding:12px 18px}}.box h2{{margin:4px 0 8px;font-size:18px}}
.card{{background:#fff;border:3px solid #15161c;border-radius:10px;padding:12px 18px}}
.card header{{display:flex;gap:12px;align-items:center}}.card h3{{margin:0;font-size:18px}}.when{{margin-left:auto;color:#667}}
.pill{{border:2px solid #15161c;border-radius:20px;padding:1px 10px;font-weight:700;font-size:13px}}
.pill.done{{background:#8fd694}}.pill.wip{{background:#ffd166}}.pill.wait{{background:#dde3ee}}
.card.wait{{opacity:.75}}.docs{{margin:6px 0;color:#334}}h4{{margin:10px 0 2px}}
.pics{{display:grid;grid-template-columns:repeat(auto-fill,minmax(330px,1fr));gap:10px;margin-top:8px}}
figure{{margin:0}}img{{width:100%;border:2px solid #15161c;border-radius:6px;display:block}}figcaption{{font-size:12px;color:#556}}
</style></head><body><div class="top"><h1>val etf: progress report</h1><p>Updated {datetime.datetime.now().strftime("%d %b %Y, %H:%M")} · nothing here is committed unless it says so</p></div>
<main><div class="row"><div class="box"><h2>Decisions made</h2><ul>{made}</ul></div><div class="box"><h2>Waiting on you</h2><ul>{open_}</ul>
<h2>Sessions</h2><ul>{sess}</ul></div></div><div class="box"><h2>Latest updates</h2><ul>{log}</ul></div>{"".join(cards)}</main></body></html>'''
    out = Path(__import__("sys").argv[1]) if len(__import__("sys").argv) > 1 else HERE / "index.html"
    out.write_text(page, encoding="utf-8")
    print("ok", out, f"{len(page) // 1024} KB")


main()
