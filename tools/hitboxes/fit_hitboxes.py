"""Fit hitboxes to a character model, from the model itself.

    python tools/hitboxes/fit_hitboxes.py game/assets/characters/a1/a1.glb [more.glb ...] [--out boxes.ron]

Works on any .glb on the shared skeleton (UE5 mannequin bone names): the player robots, the dockers, the boss.
Plain Python and numpy, no Blender. For every model it prints a hitbox profile for
`game/assets/data/hitboxes.ron` (name it in the frame's `hitbox`, frames.ron):

- `bones`: one box per body part, in the space of the bone that carries it (glTF axes, metres). A box moves and turns
  with its bone, so it sits on the drawn body in every pose. The shooter's own game tests its shots against these.
- `boxes`, `crouch`, `slide`: one upright box per zone in player space (feet at the origin, -Z is ahead) for the body
  standing, crouched and sliding without moving its legs. Bots, knives and the shield's flash use these.
- `reach`: the same for every pose of walking, jogging and sprinting. Only the host's check of a claimed hit uses it,
  on top of the stance's boxes; crouched, it is lowered with the body.

What the clips do not show: the arms brought to a gun, the bend of the look's pitch and the turn of the legs all happen
in the game after the clip. Add an arm box to `reach` by hand for the room the arms take on a gun.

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
# Surface points per model, and poses sampled per clip.
POINTS = 60_000
POSED = 10_000  # of them, the ones moved through the clips
STEPS = 12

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

STANCES = {
    "boxes": ["Idle"],
    "crouch": ["Crouch_Idle"],
    "slide": ["Slide"],
    "reach": ["Walk_F", "Walk_B", "Jog_F", "Jog_B", "Sprint_F"],
}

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

    def rest(self):
        out = []
        for n in self.nodes:
            if "matrix" in n:
                raise SystemExit("a node with a matrix is not supported")
            out.append([
                np.array(n.get("translation", (0, 0, 0)), float),
                np.array(n.get("rotation", (0, 0, 0, 1)), float),
                np.array(n.get("scale", (1, 1, 1)), float),
            ])
        return out

    def clip(self, name):
        """The clip's channels: (node, 0/1/2 for move/turn/scale, times, values, steps)."""
        a = next((a for a in self.json.get("animations", []) if a["name"] == name), None)
        if a is None:
            return None
        out = []
        for c in a["channels"]:
            path = c["target"]["path"]
            if path not in ("translation", "rotation", "scale"):
                continue
            s = a["samplers"][c["sampler"]]
            values, mode = self.read(s["output"]).astype(float), s.get("interpolation", "LINEAR")
            if mode == "CUBICSPLINE":
                values = values[1::3]
            which = ("translation", "rotation", "scale").index(path)
            out.append((c["target"]["node"], which, self.read(s["input"])[:, 0].astype(float), values, mode == "STEP"))
        return out

    def globals(self, local):
        done = {}

        def of(i):
            if i not in done:
                move, turn, scale = local[i]
                m = np.eye(4)
                m[:3, :3] = matrix(turn) * scale
                m[:3, 3] = move
                done[i] = of(self.parent[i]) @ m if i in self.parent else m
            return done[i]

        return [of(i) for i in range(len(self.nodes))]


def matrix(q):
    x, y, z, w = q / np.linalg.norm(q)
    return np.array([
        [1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w)],
        [2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w)],
        [2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)],
    ])


def posed(glb, channels, t):
    local = glb.rest()
    for node, which, times, values, step in channels:
        k = int(np.clip(np.searchsorted(times, t, "right") - 1, 0, len(times) - 1))
        n = min(k + 1, len(times) - 1)
        f = 0.0 if step or n == k else float(np.clip((t - times[k]) / (times[n] - times[k]), 0, 1))
        a, b = values[k], values[n]
        if which == 1 and a @ b < 0:
            b = -b
        local[node][which] = a + (b - a) * f
    return glb.globals(local)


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
        center, half, cover = fit((mine @ bind[slot[bone]].T)[:, :3])
        lines.append(
            f'        (zone: {zone}, bone: "{bone}", center: {vec(center)}, half: {vec(half)}), // cover {cover:.0%}'
        )
    lines += ["    ],"]

    zones = np.array([PARTS[p][0] if p else "" for p in parts])
    side = np.array([p[-2:] if p.endswith(("_l", "_r")) else "" for p in parts])
    home, joints, weights = home[:POSED], joints[:POSED], weights[:POSED]
    zones, side = zones[:POSED], side[:POSED]
    for stance, clips in STANCES.items():
        cloud = []
        for name in clips:
            channels = glb.clip(name)
            if not channels:
                print(f"{Path(path).name}: no clip {name}")
                continue
            end = max(c[2][-1] for c in channels)
            for t in np.linspace(0, end, STEPS):
                world = np.array(posed(glb, channels, t))[ids] @ bind
                moved = np.einsum("pjab,pb->pja", world[joints], home)[:, :, :3]
                cloud.append((moved * weights[:, :, None]).sum(1))
        if not cloud:
            continue
        lines.append(f"    {stance}: [")
        for zone, s in [("head", ""), ("torso", ""), ("arms", "_l"), ("arms", "_r"), ("legs", "_l"), ("legs", "_r")]:
            mine = (zones == zone) & (side == s)
            if not mine.any():
                continue
            # Every pose counts in full: the box holds the widest of them, not the average.
            fits = [fit(c[mine]) for c in cloud]
            lo = np.min([c - h for c, h, _ in fits], axis=0)
            hi = np.max([c + h for c, h, _ in fits], axis=0)
            # A glTF character looks along +Z; the game's player space looks along -Z: half a turn about the vertical.
            lo, hi = np.array([-hi[0], lo[1], -hi[2]]), np.array([-lo[0], hi[1], -lo[2]])
            lines.append(f"        (zone: {zone}, center: {vec((lo + hi) / 2)}, half: {vec((hi - lo) / 2)}),")
        lines.append("    ],")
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
