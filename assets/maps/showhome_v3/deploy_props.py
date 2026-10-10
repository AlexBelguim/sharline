"""Stage selected library props into game/assets and merge their catalog entries by id.

  python assets/maps/showhome_v3/deploy_props.py --ids kitchen_base,hot_tub,...

For each id: the GLB and LOD1 (their images go to the shared game/assets/maps/showhome_v3/textures, deduplicated by
pixels, exactly as deploy.py does), collision.json and metadata.json. The game catalog keeps its order; changed
entries are replaced in place and new ones appended. No map, kit or placement file is touched.
"""
import argparse
import json
import shutil
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import deploy as D  # noqa: E402


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--ids", required=True)
    a = ap.parse_args()
    ids = [i for i in a.ids.split(",") if i]
    source = {r["id"]: r for r in json.loads((D.ROOT / "assets/props/catalog.json").read_text())["props"]}
    missing = [i for i in ids if i not in source]
    assert not missing, ("not in assets/props/catalog.json", missing)
    chosen = [source[i] for i in ids]
    for r in chosen:
        for key in ("glb", "lod1"):
            D.stage_glb(D.ROOT / "assets" / r[key], D.ASSETS / r[key])
        p = D.ROOT / "assets" / r["collision"]
        target = D.ASSETS / r["collision"]
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(p, target)
        shutil.copy2(p.parent / "metadata.json", target.parent / "metadata.json")
    catpath = D.ASSETS / "props/catalog.json"
    current = json.loads(catpath.read_text())
    order = [r["id"] for r in current["props"]]
    byid = {r["id"]: r for r in current["props"]}
    byid.update({r["id"]: r for r in chosen})
    current["props"] = [byid[i] for i in order] + [r for r in chosen if r["id"] not in order]
    catpath.write_text(json.dumps(current, indent=2) + "\n", encoding="utf8")
    print("STAGED", len(chosen), "props:", ", ".join(ids))


if __name__ == "__main__":
    main()
