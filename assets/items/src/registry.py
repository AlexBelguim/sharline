"""The item visuals registry (DIRECTION_LOG 41): which model and icon every item has. Plain Python 3, no bpy.

  python assets/items/src/registry.py jobs <jobs.json> [--only group,group] [--review] [--raw-dir DIR]
  python assets/items/src/registry.py ron [--only heals,ammo]   # writes game/assets/data/item_visuals.ron

`jobs` writes the render jobs for render_icons.py (Blender) and post_icons.py (downsampling). `ron` writes the
manifest the inventory and loot code read: every item whose model and icon exist on disk gets an entry, and every
other id from the game's item lists goes to `pending` (a test in val_etf holds that every id is in one or the other
and that every file named exists).

Item ids come from the game's data (items.ron heals, throwables, ammo.ron, weapons.ron, attachments.ron, loot.ron
keys) and, for the rigs and bags and the grid sizes, from inventory.ron as the inventory branch has it (2026-10-14);
`cells` below copies its sizes. Icons are rendered at PX_PER_CELL pixels per cell (a 5 x 2 rifle is 320 x 128).
"""
import json
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
GAME = os.path.join(ROOT, "game", "assets")
DATA = os.path.join(GAME, "data")
RAW_DEFAULT = os.path.join(os.environ.get("TEMP", "/tmp"), "item_icons_raw")
PX_PER_CELL = 64
SUPERSAMPLE = 4

# ------------------------------------------------------------------------------------------ the game's ids


def _read(name):
    with open(os.path.join(DATA, name), encoding="utf-8") as f:
        return f.read()


def _strip_comments(text):
    return "\n".join(line.split("//", 1)[0] for line in text.splitlines())


def heal_ids():
    return re.findall(r'\(id: "([a-z0-9_]+)", label:', _strip_comments(_read("items.ron")))


THROW_KINDS = ["Smoke", "Molotov", "Grenade", "Knife", "Emp", "Gas"]  # vetf_sim ThrowKind::ALL


def weapon_ids():
    return re.findall(r'^\s{12}id: "([a-z0-9_]+)",', _strip_comments(_read("weapons.ron")), re.M)


def attachments():
    """[(id, cat, default_for)] from attachments.ron."""
    text = _strip_comments(_read("attachments.ron"))
    out = []
    starts = [m.start() for m in re.finditer(r'\(id: "', text)]
    for i, s in enumerate(starts):
        chunk = text[s:starts[i + 1] if i + 1 < len(starts) else len(text)]
        m = re.match(r'\(id: "([a-z0-9_]+)", cat: (\w+)', chunk)
        if not m:
            continue
        d = re.search(r"default_for: \[([^\]]*)\]", chunk)
        dflt = re.findall(r'"([a-z0-9_]+)"', d.group(1)) if d else []
        out.append((m.group(1), m.group(2), dflt))
    return out


def key_ids():
    return re.findall(r'\(id: "(key_[a-z0-9_]+)", label:', _strip_comments(_read("loot.ron")))


AMMO_CLASSES = ["smg", "light_assault", "assault_rifle", "heavy_assault", "shotgun", "dmr", "bolt_sniper",
                "launcher", "pistol", "hand_cannon"]
AMMO_KIND_FILE = {"Standard": "standard", "ArmorPiercing": "armor_piercing", "Shrapnel": "shrapnel", "Rip": "rip",
                  "Slug": "slug"}


def ammo_kinds():
    """{kind: (tiers, only_classes)} from ammo.ron."""
    text = _strip_comments(_read("ammo.ron"))
    types = text[text.index("types:"):]
    out = {}
    names = list(re.finditer(r"^\s{8}(\w+): \(", types, re.M))
    for i, m in enumerate(names):
        chunk = types[m.end():names[i + 1].start() if i + 1 < len(names) else len(types)]
        tiers_text = chunk[chunk.index("tiers:"):]
        # count the top-level tuples inside the tiers list
        inner = tiers_text[tiers_text.index("[") + 1:]
        lvl, n = 0, 0
        for ch in inner:
            if ch == "(":
                if lvl == 0:
                    n += 1
                lvl += 1
            elif ch == ")":
                lvl -= 1
            elif ch == "]" and lvl == 0:
                break
        only = re.search(r"only: \[([^\]]*)\]", chunk)
        out[m.group(1)] = (n, re.findall(r"(\w+)", only.group(1)) if only else [])
    return out


def rounds_variants():
    kinds = ammo_kinds()
    for cls in AMMO_CLASSES:
        for kind, (tiers, only) in kinds.items():
            if only and cls not in only:
                continue
            for tier in range(1, tiers + 1):
                yield cls, kind, tier


def weapon_models():
    """(guns {weapon: (prefix, base)}, parts {id: (file, socket)}) from weapon_models.ron."""
    text = _strip_comments(_read("weapon_models.ron"))
    guns = {m.group(1): (m.group(2), m.group(3)) for m in re.finditer(
        r'weapon: "([a-z0-9_]+)",\s*prefix: "([A-Z]+)",\s*base: "([^"]+)"', text)}
    parts = {m.group(1): (m.group(2), m.group(3)) for m in re.finditer(
        r'\(id: "([a-z0-9_]+)", file: "([^"]+)", socket: "([A-Za-z_]+)"', text)}
    return guns, parts


# ------------------------------------------------------------------------------- sizes (inventory.ron, 2026-10-14)
GUN_CELLS = {"ar7_mako": (5, 2), "vk50_warden": (6, 2), "dm4_heron": (5, 2), "bk12_bison": (5, 2),
             "hx9_hornet": (3, 2), "hc50_mastiff": (2, 2), "fp57_wren": (2, 1), "sk9_skink": (3, 2),
             "gl6_bullfrog": (4, 2), "lf3_lanternfish": (5, 2), "wr8_walrus": (4, 2), "mg60_pelican": (6, 2)}
# Packing (folded guns and guns with parts off; Alex said yes 2026-12-23). `stock`: the stock the folded icon shows (None:
# the gun doesn't fold). `tube`: the base's own nodes behind the receiver, which fold and come off with the stock.
# `back`: where the receiver ends (mm, Blender Y), so where the hinge sits. `tall`: 2 squares high even without a magazine,
# because its magazine tube is part of the gun (it stays on the bare gun).
PACKED = {
    "ar7_mako": dict(stock="mako_stock_standard", tube=["MAKO_BufferTube"], back=36),
    "dm4_heron": dict(stock="heron_stock_std", tube=[], back=64),
    "vk50_warden": dict(stock="warden_stock_folding", tube=[], back=36),
    "hx9_hornet": dict(stock="hornet_stock_folded", tube=["HORNET_Tube", "HORNET_TubeNut"], back=105),
    "bk12_bison": dict(stock="stock_tube_t1", tube=["BISON_Tube", "BISON_TubeNut"], back=118, tall=True),
    "wr8_walrus": dict(stock="stock_tube_t1", tube=[], back=58, tall=True),
    "lf3_lanternfish": dict(stock=None, tube=[]),
    "mg60_pelican": dict(stock=None, tube=[]),
    "hc50_mastiff": dict(stock=None),
    "fp57_wren": dict(stock=None),
}
PART_CAT_CELLS = {"optic": (1, 1), "stock": (2, 1), "mag": (1, 2), "under": (1, 1), "side": (1, 1),
                  "muzzle": (1, 1)}
PART_CELLS = {"optic_3x": (2, 1), "optic_1_3x": (2, 1), "optic_4x": (2, 1), "optic_thermal": (2, 1),
              "optic_sniper": (3, 1), "ugl_launcher": (2, 1), "bipod": (2, 1), "supp_556": (2, 1),
              "supp_338": (2, 1), "supp_9mm": (2, 1), "supp_12g": (2, 1), "supp_50": (2, 1), "supp_57": (2, 1),
              "mag_drum60": (2, 2), "mag_5": (1, 1), "mag_8": (1, 1), "heron_mag_10": (1, 1),
              "mastiff_mag_7": (1, 1), "mastiff_mag_9": (1, 1), "wren_mag_20": (1, 1), "bison_tube_6": (2, 1),
              "bison_tube_8": (2, 1), "gl6_cylinder": (2, 1)}
VIAL_POSE = (0, -42, 0)  # leaning, its cap up
HEAL_CELLS = {"gauze": (1, 1), "field_dressing": (1, 1), "trauma_kit": (2, 1),
              **{f"vial_{g}": (1, 1) for g in (1, 2, 3, 4)}}
THROW_CELLS = {"Smoke": (1, 1), "Molotov": (1, 2), "Grenade": (1, 1), "Knife": (1, 1), "Emp": (1, 1),
               "Gas": (1, 1)}
RIG_CELLS = {"rig_sling": (2, 2), "rig_patrol": (3, 2), "rig_medic": (2, 2), "rig_breach": (2, 2),
             "rig_courier": (3, 2), "rig_assault": (3, 3)}
BAG_CELLS = {"bag_satchel": (2, 3), "bag_daypack": (3, 3), "bag_field": (4, 4), "bag_hauler": (4, 5)}
ROUNDS_CELLS = (1, 1)
KEY_CELLS = (1, 1)
TANK_CELLS = (1, 1)
MATERIAL_CELLS = {"scrap": (1, 1), "machine_part": (2, 1), "control_core": (2, 2), "beam_coil": (3, 2)}

# ------------------------------------------------------------------------------------------ our models
# Each: model (path under game/assets), icon pose (degrees XYZ, turns the item to face the icon camera), and the
# node suffixes to hide on the ground and in the icon (`ground_hide`).
HEALS = {
    "field_dressing": dict(model="models/items/heals/field_dressing.glb", pose=(0, -62, 8)),
    "trauma_kit": dict(model="models/items/heals/trauma_kit.glb", pose=None),
    **{f"vial_{g}": dict(model=f"models/items/shield/vial_{n}.glb", pose=VIAL_POSE)
       for g, n in enumerate(("i", "ii", "iii", "iv"), 1)},
    "gauze": dict(model="models/items/heals/gauze.glb", pose=(-38, 0, 0)),
}
THROWS = {
    "Smoke": dict(model="models/items/throwables/smoke.glb", pose=(0, 0, 0)),
    "Molotov": dict(model="models/items/throwables/molotov.glb", pose=None, ground_hide=["_Flame"]),
    "Grenade": dict(model="models/items/throwables/grenade.glb", pose=None),
    "Knife": dict(model="models/weapons/link_spike/link_spike_ground.glb", pose=None, icon_model=
                  "models/weapons/link_spike/link_spike.glb", icon_pose=(-35, 0, 0)),
    "Emp": dict(model="models/items/throwables/emp.glb", pose=None),
    "Gas": dict(model="models/items/throwables/gas.glb", pose=None),
}
ROUNDS_MODEL = "models/items/ammo/ammo_{cls}.glb"
ROUNDS_ICON_DIR = "ui/items/rounds"
ROUNDS_BAND_MATERIAL = "M_Item_AmmoBand"
ROUNDS_PIP_SUFFIX = "_Pip_"
# The band's colour per ammo type: the UI's own ammo chips (val_etf ui_kit/tokens.rs AMMO_STD bone, AMMO_AP ice,
# AMMO_SHR warn, AMMO_RIP coral, AMMO_SLUG sand), as linear RGB. The tier shows as that many pips (I-III).
def _hex_linear(h):
    def ch(v):
        c = v / 255.0
        return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4
    return tuple(round(ch((h >> s) & 0xFF), 3) for s in (16, 8, 0))


AMMO_BAND = {
    "Standard": _hex_linear(0xC4BFB5),
    "ArmorPiercing": _hex_linear(0xB3EDFF),
    "Shrapnel": _hex_linear(0xFFA23A),
    "Rip": _hex_linear(0xFF8C7A),
    "Slug": _hex_linear(0xA29076),
}
# The shield by grade (DIRECTION_LOG 83): its infill port, out of the arm.
TANKS = {g: dict(model=f"models/items/shield/port_{n}_item.glb", pose=(0, 0, 0))
         for g, n in enumerate(("i", "ii", "iii", "iv"), 1)}
KEY = dict(model="models/items/keys/key_fob.glb", pose=(-40, -58, 0))
MATERIALS = {i: dict(model=f"models/items/materials/{i}.glb", pose=(0, 0, 0)) for i in MATERIAL_CELLS}
# Bags stand: turned so their front faces the icon camera. The quick access caches (rigs) stand facing it already.
RIGS = {i: dict(model=f"models/items/gear/{i}.glb", pose=(0, 0, 0)) for i in RIG_CELLS}
BAGS = {i: dict(model=f"models/items/gear/{i}.glb", pose=(0, 0, -55)) for i in BAG_CELLS}


def glb_centre(rel):
    """The height (glTF Y, metres) of a GLB's bounding-box centre above its lowest point, from its accessors (item
    exports carry no node transforms below the root)."""
    import struct
    path = os.path.join(GAME, rel)
    with open(path, "rb") as f:
        data = f.read()
    if data[:4] != b"glTF":
        return None
    n = struct.unpack_from("<I", data, 12)[0]
    js = json.loads(data[20:20 + n])
    lo, hi = float("inf"), float("-inf")
    for mesh in js.get("meshes", []):
        for prim in mesh.get("primitives", []):
            acc = js["accessors"][prim["attributes"]["POSITION"]]
            lo, hi = min(lo, acc["min"][1]), max(hi, acc["max"][1])
    return round((hi - lo) / 2 + lo, 4)


LAUNCHED_ROUND = "models/items/throwables/grenade_40mm.glb"


def icon_path(item_id):
    return f"ui/items/{item_id}.png"


def rounds_icon(cls, kind, tier):
    return f"{ROUNDS_ICON_DIR}/{cls}_{AMMO_KIND_FILE[kind]}_{tier}.png"


GROUPS = ("heals", "ammo", "throws", "shield", "keys", "materials", "gear", "guns", "packed", "parts")
_ONLY = set(GROUPS)  # `ron --only`: the groups the manifest may list (the rest stay pending), for per-group commits


def exists(rel, group=None):
    if group is not None and group not in _ONLY:
        return False
    return rel is not None and os.path.isfile(os.path.join(GAME, rel))


def part_tints():
    """{part id: (rgb, mix)} for the parts weapon_models.ron tints (a part that borrows another's model)."""
    text = _strip_comments(_read("weapon_models.ron"))
    out = {}
    chunks = text.split('(id: "')[1:]
    for chunk in chunks:
        pid = chunk.split('"', 1)[0]
        m = re.search(r"tint: Some\(\(rgb: \(([^)]*)\), mix: ([0-9.]+)\)\)", chunk)
        if m:
            out[pid] = (tuple(float(v) for v in m.group(1).split(",")), float(m.group(2)))
    return out


def gun_builds():
    """{weapon: (base, prefix, [(part, file, socket)])} for the guns with a model, on their default parts."""
    guns, parts = weapon_models()
    out = {}
    for weapon, (prefix, base) in guns.items():
        plist = []
        for pid, _cat, dflt in attachments():
            if weapon in dflt and pid in parts:
                plist.append((pid, parts[pid][0], parts[pid][1]))
        out[weapon] = (base, prefix, plist)
    return out


# ----------------------------------------------------------------------------------------------- jobs
def _job(item_id, model, cells, out_rel, raw_dir, pose=None, review=False, **extra):
    w, h = cells
    job = {
        "id": item_id,
        "model": os.path.join(ROOT, model) if model.startswith("assets/") else os.path.join(GAME, model),
        "mode": "review" if review else "icon",
        "w": 512 if review else w * PX_PER_CELL * SUPERSAMPLE,
        "h": 512 if review else h * PX_PER_CELL * SUPERSAMPLE,
        "final_w": w * PX_PER_CELL,
        "final_h": h * PX_PER_CELL,
        "out": os.path.join(raw_dir, ("review_" if review else "") + out_rel.replace("/", "__")),
        "final": None if review else os.path.join(GAME, out_rel),
    }
    if pose and not review:
        job["pose"] = list(pose)
    job.update({k: v for k, v in extra.items() if v})
    return job


def packed_jobs(raw_dir):
    """`<gun>_folded`, `_folded_nomag` (stock folded, no magazine), `_nostock`, `_nomag_flat` and `_bare`
    (no stock, sight or magazine)."""
    files, builds, cats, out = weapon_models()[1], gun_builds(), {p: c for p, c, _d in attachments()}, []
    for weapon, spec in PACKED.items():
        base, prefix, plist = builds[weapon]
        part = lambda pid: {"file": os.path.join(GAME, files[pid][0]), "socket": f"{prefix}_SOCKET_{files[pid][1]}"}
        on = {cats[pid]: part(pid) for pid, _f, _s in plist}
        w, h = GUN_CELLS[weapon]
        low = h if spec.get("tall") else 1
        has_stock = "stock" in on

        def add(name, cells, cut, **extra):
            out.append(_job(f"gun:{weapon}:{name}", base, cells, icon_path(f"{weapon}_{name}"), raw_dir,
                            parts=[p for c, p in on.items() if c not in cut], **extra))
        if spec["stock"]:
            fold = {"stock": part(spec["stock"]), "tube": spec["tube"], "back": spec["back"] / 1000}
            add("folded", (w - 1, h), ("stock",), fold=fold)
            add("folded_nomag", (w - 1, low), ("stock", "mag"), fold=fold)
        if has_stock:
            add("nostock", (w - 1, h), ("stock",), hide=spec["tube"])
        if low < h:  # stock and sight on, no magazine: today's width, 1 square high (the older `_nomag` picture is 2 high)
            add("nomag_flat", (w, 1), ("mag",))
        add("bare", (w - has_stock, low), ("stock", "optic") + (() if spec.get("tall") else ("mag",)),
            hide=spec.get("tube"))
    return out


def jobs(only=None, review=False, raw_dir=RAW_DEFAULT):
    want = (lambda g: True) if not only else (lambda g: g in only)
    out = []
    if want("heals"):
        for hid, spec in HEALS.items():
            out.append(_job(hid, spec["model"], HEAL_CELLS[hid], icon_path(hid), raw_dir, spec["pose"], review))
    if want("ammo"):
        for cls, kind, tier in rounds_variants():
            if review and (kind != "ArmorPiercing" or tier != 2):
                continue
            out.append(_job(f"rounds:{cls}:{kind}:{tier}", ROUNDS_MODEL.format(cls=cls), ROUNDS_CELLS,
                            rounds_icon(cls, kind, tier), raw_dir, (0, 0, 0), review,
                            tint={ROUNDS_BAND_MATERIAL: AMMO_BAND[kind]},
                            hide=[f"{ROUNDS_PIP_SUFFIX}{t}" for t in range(tier + 1, 4)]))
    if want("throws"):
        for kind, spec in THROWS.items():
            model = spec.get("icon_model", spec["model"]) if not review else spec["model"]
            pose = spec.get("icon_pose", spec["pose"])
            out.append(_job(f"throw:{kind}", model, THROW_CELLS[kind], icon_path("throw_" + kind.lower()), raw_dir,
                            pose, review, hide=spec.get("ground_hide")))
        if review:
            out.append(_job("launched:40mm round", LAUNCHED_ROUND, (1, 1), "ui/items/_40mm.png", raw_dir, None, True))
    if want("shield"):
        for g, spec in TANKS.items():
            out.append(_job(f"tank:{g}", spec["model"], TANK_CELLS, icon_path(f"port_{g}"), raw_dir, spec["pose"], review))
    if want("keys"):
        out.append(_job("key", KEY["model"], KEY_CELLS, icon_path("key_fob"), raw_dir, KEY["pose"], review))
    if want("materials"):
        for mid, spec in MATERIALS.items():
            out.append(_job(mid, spec["model"], MATERIAL_CELLS[mid], icon_path("material_" + mid), raw_dir,
                            spec["pose"], review))
    if want("gear"):
        for gid, spec in {**RIGS, **BAGS}.items():
            cells = RIG_CELLS.get(gid) or BAG_CELLS[gid]
            out.append(_job(gid, spec["model"], cells, icon_path(gid), raw_dir, spec["pose"], review))
    if want("guns"):
        for weapon, (base, prefix, plist) in gun_builds().items():
            parts = [{"file": os.path.join(GAME, f), "socket": f"{prefix}_SOCKET_{s}"} for (_p, f, s) in plist]
            cells = GUN_CELLS[weapon]
            out.append(_job(f"gun:{weapon}", base, cells, icon_path(weapon), raw_dir, None, review, parts=parts))
            if not review:
                nomag = [p for p, (pid, _f, _s) in zip(parts, plist) if not pid.startswith(("mag", ))
                         and "_mag_" not in pid and "tube_" not in pid and "cylinder" not in pid]
                out.append(_job(f"gun:{weapon}:nomag", base, cells, icon_path(weapon + "_nomag"), raw_dir, None,
                                review, parts=nomag))
    if want("packed") and not review:
        out += packed_jobs(raw_dir)
    if want("parts"):
        _guns, parts = weapon_models()
        for pid, cat, _d in attachments():
            if pid not in parts or (review and pid not in ("optic_holo", "mag_30", "supp_556")):
                continue
            cells = PART_CELLS.get(pid, PART_CAT_CELLS[cat])
            tint = part_tints().get(pid)
            out.append(_job(f"part:{pid}", parts[pid][0], cells, icon_path(pid), raw_dir, None, review,
                            body_tint={"rgb": list(tint[0]), "mix": tint[1]} if tint else None))
    return out


# ------------------------------------------------------------------------------------------------ RON
def _cells(c):
    return f"({c[0]}, {c[1]})"


def _rgb(c):
    return "(" + ", ".join(f"{v:.2f}" for v in c) + ")"


def _visual(model, icon, cells, hide=None):
    m = f'Some("{model}")' if model else "None"
    s = f'(model: {m}, icon: "{icon}", cells: {_cells(cells)}'
    if model and model.startswith("models/items/"):
        c = glb_centre(model)
        if c:
            s += f", centre: {c}"
    if hide:
        s += ", ground_hide: [" + ", ".join(f'"{h}"' for h in hide) + "]"
    return s + ")"


def write_ron():
    pending = []
    lines = [
        "// Item visuals (DIRECTION_LOG 41; game/DESIGN_DELTAS.md 96): the model every item shows lying in the world and",
        "// the icon the inventory draws, rendered from that model (same camera, light and transparent background for all).",
        "// GENERATED by assets/items/src/registry.py (`python assets/items/src/registry.py ron`): edit there, not here.",
        "//",
        "// - Paths are under game/assets/. A model stands on the ground: its lowest point at y = 0, centred on x = z = 0,",
        "//   in metres (glTF, Y up). Spawn its scene at the spot where it lies (any yaw).",
        "// - An icon is `cells` x px_per_cell pixels (a 5 x 2 rifle: 320 x 128), the item's footprint in inventory.ron.",
        "//   A rotated item turns its icon a quarter turn. Grown guns (a suppressor, a tall magazine) keep their icon,",
        "//   centred in the bigger box.",
        "// - `ground_hide`: node-name suffixes to hide while the item lies in the world (the molotov's lit rag shows in",
        "//   the hand and in flight only). `centre`: the height of the model's middle above its base, to turn it about",
        "//   its middle in the hand and in flight (offset the scene by -centre under a parent).",
        "// - `launched_round`: the launcher's 40 mm round in flight (not an item), nose along +Y.",
        "// - Rounds: one box model per weapon class; the ammo type tints the material `band_material` with `kinds` and",
        "//   the tier shows that many pips (nodes ending `<pip_suffix>1..3`: hide the ones above the tier). Icons are",
        "//   `<icon_dir>/<class>_<kind>_<tier>.png` (kind in snake case: standard, armor_piercing, shrapnel, rip, slug).",
        "// - Guns: `model` is the base GLB; the gun is drawn on its parts as weapon_models.ron says. `icon` shows the",
        "//   default parts with the default magazine in, `icon_no_mag` without a magazine.",
        "// - Parts and magazines: the part's own GLB (weapon_models.ron), lying as it sits on the gun.",
        "// - Keys: every key (loot.ron `keys`) is the same fob.",
        "// - Tanks: the shield by grade: its infill port out of the arm (the one worn on the arm is port_<grade>.glb).",
        "// - `pending`: ids with no visual yet (`gun:`, `part:`, `heal:`, `throw:`, `rig:`, `bag:`, `key:`, `material:` or `tank:`).",
        "(",
        f"    px_per_cell: {PX_PER_CELL},",
    ]
    # heals
    lines.append("    heals: {")
    for hid in heal_ids():
        spec = HEALS.get(hid)
        if spec and exists(spec["model"], "heals") and exists(icon_path(hid)):
            lines.append(f'        "{hid}": {_visual(spec["model"], icon_path(hid), HEAL_CELLS[hid])},')
        else:
            pending.append(f"heal:{hid}")
    lines.append("    },")
    # throws
    lines.append("    throws: {")
    for kind in THROW_KINDS:
        spec = THROWS[kind]
        icon = icon_path("throw_" + kind.lower())
        if exists(spec["model"], "throws") and exists(icon):
            lines.append(f"        {kind}: {_visual(spec['model'], icon, THROW_CELLS[kind], spec.get('ground_hide'))},")
        else:
            pending.append(f"throw:{kind}")
    lines.append("    },")
    if exists(LAUNCHED_ROUND, "throws"):
        lines.append(f'    launched_round: Some((model: "{LAUNCHED_ROUND}", centre: {glb_centre(LAUNCHED_ROUND)})),')
    else:
        lines.append("    launched_round: None,")
    # rounds
    have_rounds = all(exists(ROUNDS_MODEL.format(cls=c), "ammo") for c in AMMO_CLASSES) and all(
        exists(rounds_icon(c, k, t)) for (c, k, t) in rounds_variants())
    if have_rounds:
        lines.append("    rounds: Some((")
        lines.append("        classes: {")
        for c in AMMO_CLASSES:
            lines.append(f'            {c}: (model: "{ROUNDS_MODEL.format(cls=c)}", cells: {_cells(ROUNDS_CELLS)}),')
        lines.append("        },")
        lines.append(f'        band_material: "{ROUNDS_BAND_MATERIAL}",')
        lines.append(f'        pip_suffix: "{ROUNDS_PIP_SUFFIX}",')
        lines.append("        kinds: {")
        for k, rgb in AMMO_BAND.items():
            lines.append(f"            {k}: {_rgb(rgb)},")
        lines.append("        },")
        lines.append(f'        icon_dir: "{ROUNDS_ICON_DIR}",')
        lines.append("    )),")
    else:
        lines.append("    rounds: None,")
        pending.append("rounds")
    # shield tanks
    lines.append("    tanks: {")
    for g, spec in TANKS.items():
        if exists(spec["model"], "shield") and exists(icon_path(f"port_{g}")):
            lines.append(f"        {g}: {_visual(spec['model'], icon_path(f'port_{g}'), TANK_CELLS)},")
        else:
            pending.append(f"tank:{g}")
    lines.append("    },")
    # keys
    if exists(KEY["model"], "keys") and exists(icon_path("key_fob")):
        lines.append(f"    key: Some({_visual(KEY['model'], icon_path('key_fob'), KEY_CELLS)}),")
    else:
        lines.append("    key: None,")
        pending.extend(f"key:{k}" for k in key_ids())
    # the ship materials
    lines.append("    materials: {")
    for mid, spec in MATERIALS.items():
        icon = icon_path("material_" + mid)
        if exists(spec["model"], "materials") and exists(icon):
            lines.append(f'        "{mid}": {_visual(spec["model"], icon, MATERIAL_CELLS[mid])},')
        else:
            pending.append(f"material:{mid}")
    lines.append("    },")
    # rigs and bags
    for field, table, cells in (("rigs", RIGS, RIG_CELLS), ("bags", BAGS, BAG_CELLS)):
        lines.append(f"    {field}: {{")
        for gid, spec in table.items():
            if exists(spec["model"], "gear") and exists(icon_path(gid)):
                lines.append(f'        "{gid}": {_visual(spec["model"], icon_path(gid), cells[gid])},')
            else:
                pending.append(f"{field[:-1]}:{gid}")
        lines.append("    },")
    # guns
    builds = gun_builds()
    lines.append("    guns: {")
    for weapon in weapon_ids():
        icon, nomag = icon_path(weapon), icon_path(weapon + "_nomag")
        if weapon in builds and exists(builds[weapon][0], "guns") and exists(icon) and exists(nomag):
            lines.append(f'        "{weapon}": (model: "{builds[weapon][0]}", icon: "{icon}", icon_no_mag: "{nomag}", '
                         f"cells: {_cells(GUN_CELLS[weapon])}),")
        else:
            pending.append(f"gun:{weapon}")
    lines.append("    },")
    # parts and magazines
    _g, parts = weapon_models()
    lines.append("    parts: {")
    for pid, cat, _d in attachments():
        icon = icon_path(pid)
        if pid in parts and exists(parts[pid][0], "parts") and exists(icon):
            cells = PART_CELLS.get(pid, PART_CAT_CELLS[cat])
            lines.append(f'        "{pid}": {_visual(parts[pid][0], icon, cells)},')
        else:
            pending.append(f"part:{pid}")
    lines.append("    },")
    lines.append("    pending: [")
    for p in pending:
        lines.append(f'        "{p}",')
    lines.append("    ],")
    lines.append(")")
    path = os.path.join(DATA, "item_visuals.ron")
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        f.write("\n".join(lines) + "\n")
    print("wrote", path, f"({len(pending)} pending)")


def main():
    args = sys.argv[1:]
    if not args:
        print(__doc__)
        return
    if args[0] == "ron":
        if "--only" in args:
            _ONLY.intersection_update(args[args.index("--only") + 1].split(","))
        write_ron()
        return
    if args[0] == "jobs":
        out = args[1]
        only = None
        raw = RAW_DEFAULT
        if "--only" in args:
            only = set(args[args.index("--only") + 1].split(","))
        if "--raw-dir" in args:
            raw = args[args.index("--raw-dir") + 1]
        js = jobs(only, "--review" in args, raw)
        with open(out, "w", encoding="utf-8") as f:
            json.dump({"jobs": js}, f, indent=1)
        print(f"wrote {len(js)} jobs to {out}")


if __name__ == "__main__":
    main()
