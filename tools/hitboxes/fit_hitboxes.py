"""Fit hitboxes to a character model, from the model itself.

    python tools/hitboxes/fit_hitboxes.py game/assets/characters/a1/a1.glb [more.glb ...] [--out boxes.ron]

Works on any .glb on the shared skeleton (UE5 mannequin bone names): the player robots, the dockers, the boss.
Plain Python and numpy, no Blender. For every model it prints a hitbox profile for
`game/assets/data/hitboxes.ron` (name it in the frame's `hitbox`, frames.ron):

- `bones`: one to three boxes per body part (more where one would hold a lot of air: a wide sensor bar on a narrow
  head, a neck), in the space of the bone that carries them (glTF axes, metres). A box moves and turns
  with its bone, so it sits on the drawn body in every pose. The shooter's own game tests its shots against these.

The profile's upright boxes (`boxes`, `crouch`, `slide` for bots and knives, `reach` for the host's check of a claimed
hit) depend on how the game poses the body after the clip: the spine turned onto the look, the arms onto the gun. The
game prints them itself, once the model has a frame in frames.ron (in game/, frame ids separated by commas):

    VETF_FIT=winchman,rigger cargo test -p val_etf print_the_stance_boxes -- --ignored --nocapture

Then add the frame to the test `the_bone_boxes_hold_the_robots_in_every_pose` (render/rain.rs), which checks both.

A part is fitted to the surface area its bones carry, less a sliver at each end (TRIM), so one thin antenna or cable
does not blow up a box. `cover` is the share of the part's surface that ends up inside its box.
"""
import argparse
import json
import struct
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import numpy as np

# Share of a part's surface left out at each end of each axis.
TRIM = 0.004
# A part is cut in two where that leaves out at least this share of its box, up to BOXES boxes a part.
SAVES = 0.2
BOXES = 3
# Surface points per model.
POINTS = 60_000

# part: (zone, the bone that carries the box, the bones whose surface it covers). A bone not named here goes with its
# nearest named ancestor (fingers with the hand, the face with the head, twist bones with their limb).
PARTS = {
    "head": ("head", "head", ["head", "neck_01"]),
    "chest": ("torso", "spine_03", ["spine_03", "clavicle_l", "clavicle_r"]),
    "belly": ("torso", "spine_01", ["spine_01", "spine_02"]),
    "hips": ("torso", "pelvis", ["pelvis", "root"]),
}
for _s in "lr":
    PARTS[f"upperarm_{_s}"] = ("arms", f"upperarm_{_s}", [f"upperarm_{_s}"])
    PARTS[f"lowerarm_{_s}"] = ("arms", f"lowerarm_{_s}", [f"lowerarm_{_s}"])
    PARTS[f"hand_{_s}"] = ("arms", f"hand_{_s}", [f"hand_{_s}"])
    PARTS[f"thigh_{_s}"] = ("legs", f"thigh_{_s}", [f"thigh_{_s}"])
    PARTS[f"calf_{_s}"] = ("legs", f"calf_{_s}", [f"calf_{_s}"])
    PARTS[f"foot_{_s}"] = ("legs", f"foot_{_s}", [f"foot_{_s}", f"ball_{_s}"])

DTYPE = {5120: np.int8, 5121: np.uint8, 5122: np.int16, 5123: np.uint16, 5125: np.uint32, 5126: np.float32}
WIDTH = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4, "MAT4": 16}


class Glb:
    def __init__(self, path):
        raw = Path(path).read_bytes()
        if raw[:4] != b"glTF":
            raise SystemExit(f"{path}: not a .glb (a Git LFS pointer? run git lfs pull)")
        at, self.bin = 12, b""
        while at < len(raw):
            size, kind = struct.unpack_from("<II", raw, at)
            body = raw[at + 8 : at + 8 + size]
            if kind == 0x4E4F534A:
                self.json = json.loads(body)
            elif kind == 0x004E4942:
                self.bin = body
            at += 8 + size
        self.nodes = self.json["nodes"]
        self.parent = {c: i for i, n in enumerate(self.nodes) for c in n.get("children", [])}
        self.name = [n.get("name", "") for n in self.nodes]

    def read(self, index):
        a = self.json["accessors"][index]
        if "bufferView" not in a or "sparse" in a:
            raise SystemExit("compressed or sparse mesh data is not supported")
        v = self.json["bufferViews"][a["bufferView"]]
        t, w = np.dtype(DTYPE[a["componentType"]]), WIDTH[a["type"]]
        start = v.get("byteOffset", 0) + a.get("byteOffset", 0)
        stride = v.get("byteStride", t.itemsize * w)
        rows = np.ndarray((a["count"], w), t, self.bin, start, (stride, t.itemsize))
        if a.get("normalized"):
            return np.maximum(rows.astype(np.float64) / np.iinfo(t).max, -1.0)
        return rows.copy()


def surface(glb, rng):
    """Points spread evenly over the full-detail mesh: position, joints, weights (bind space)."""
    found = [(i, n) for i, n in enumerate(glb.nodes) if "mesh" in n and "skin" in n]
    full = [(i, n) for i, n in found if n.get("name", "").endswith("_LOD0")] or found
    if not full:
        raise SystemExit("no skinned mesh in this model")
    if len({n["skin"] for _, n in full}) != 1:
        raise SystemExit("more than one skin in the full-detail mesh")
    tris = []
    for _, n in full:
        for p in glb.json["meshes"][n["mesh"]]["primitives"]:
            at = p["attributes"]
            if p.get("mode", 4) != 4 or "JOINTS_1" in at:
                raise SystemExit("only triangle meshes with up to four bones per vertex are supported")
            pos, joints = glb.read(at["POSITION"]).astype(float), glb.read(at["JOINTS_0"]).astype(int)
            weights = glb.read(at["WEIGHTS_0"]).astype(float)
            idx = glb.read(p["indices"])[:, 0].astype(int) if "indices" in p else np.arange(len(pos))
            idx = idx.reshape(-1, 3)
            tris.append((pos[idx], joints[idx], weights[idx]))
    pos, joints, weights = (np.concatenate([t[k] for t in tris]) for k in range(3))
    area = np.linalg.norm(np.cross(pos[:, 1] - pos[:, 0], pos[:, 2] - pos[:, 0]), axis=1)
    pick = rng.choice(len(area), POINTS, p=area / area.sum())
    bary = rng.dirichlet((1, 1, 1), POINTS)
    # A point takes the bones of the corner it is nearest to: the robots are rigid parts, so all three agree.
    near = bary.argmax(1)
    row = np.arange(POINTS)
    w = weights[pick][row, near]
    return (pos[pick] * bary[:, :, None]).sum(1), joints[pick][row, near], w / w.sum(1, keepdims=True), full[0][1]["skin"]


def fit(points):
    lo, hi = np.quantile(points, TRIM, axis=0), np.quantile(points, 1 - TRIM, axis=0)
    inside = ((points >= lo) & (points <= hi)).all(1).mean()
    return (lo + hi) / 2, (hi - lo) / 2, inside


def volume(points):
    return float(np.prod(fit(points)[1] * 2))


def split(points):
    """The part's points in up to BOXES groups, each cut the one that leaves out the most air."""
    groups = [points]
    while len(groups) < BOXES:
        best = None
        for g, mine in enumerate(groups):
            whole = volume(mine)
            for axis in range(3):
                for at in np.quantile(mine[:, axis], np.linspace(0.08, 0.92, 29)):
                    low = mine[:, axis] <= at
                    if min(low.sum(), (~low).sum()) < 60:
                        continue
                    saved = whole - volume(mine[low]) - volume(mine[~low])
                    if saved > SAVES * whole and (best is None or saved > best[0]):
                        best = (saved, g, low)
        if best is None:
            break
        _, g, low = best
        groups[g : g + 1] = [groups[g][low], groups[g][~low]]
    return groups


def vec(v):
    return "(" + ", ".join(f"{x + 0.0:.3f}" for x in np.round(v, 3)) + ")"


def fit_model(path):
    glb, rng = Glb(path), np.random.default_rng(1)
    pos, joints, weights, skin = surface(glb, rng)
    skin = glb.json["skins"][skin]
    ids = skin["joints"]
    bind = glb.read(skin["inverseBindMatrices"]).astype(float).reshape(-1, 4, 4).transpose(0, 2, 1)
    slot = {glb.name[n]: k for k, n in enumerate(ids)}

    owner = {bone: part for part, (_, _, bones) in PARTS.items() for bone in bones}

    def part_of(node):
        while node is not None and glb.name[node] not in owner:
            node = glb.parent.get(node)
        return owner[glb.name[node]] if node is not None else None

    parts = np.array([part_of(n) or "" for n in ids])[joints[np.arange(len(pos)), weights.argmax(1)]]
    home = np.c_[pos, np.ones(len(pos))]
    lines = [f"    // {Path(path).as_posix()}", "    bones: ["]
    for part, (zone, bone, _) in PARTS.items():
        mine = home[parts == part]
        if bone not in slot or len(mine) < 30:
            print(f"{Path(path).name}: nothing to fit for {part}")
            continue
        for piece in split((mine @ bind[slot[bone]].T)[:, :3]):
            center, half, cover = fit(piece)
            lines.append(
                f'        (zone: {zone}, bone: "{bone}", center: {vec(center)}, half: {vec(half)}), // cover {cover:.0%}'
            )
    lines += ["    ],"]
    return "\n".join(lines)


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("models", nargs="+")
    ap.add_argument("--out", help="write the boxes here instead of printing them")
    args = ap.parse_args()
    with ThreadPoolExecutor(4) as pool:
        fitted = list(pool.map(fit_model, args.models))
    names = [Path(m).stem for m in args.models]
    text = "".join(f'(id: "{n}", scale: (1.0, 1.0, 1.0),\n{f}\n),\n' for n, f in zip(names, fitted))
    if args.out:
        Path(args.out).write_text(text, encoding="utf-8", newline="\n")
    else:
        print(text)


if __name__ == "__main__":
    main()
