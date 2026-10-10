"""Shared data for Rain's game build (build_rain.py, build_rain_anims.py).

Rain (c) Blender Foundation, CC BY 4.0 (studio.blender.org/characters/rain/v2). Her looks are unedited: the same
meshes, outfit and hair, frozen at rest, on a game skeleton with UE5 mannequin bone names.

Axes (art/STYLE_GUIDE.md): metres, Blender Z up, she faces -Y, her RIGHT is -X. Rain's own rig is a T-pose.
"""
import argparse
import os
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[2]

# ------------------------------------------------------------------------------------------------ paths


def main_checkout():
    """The main checkout when this runs in a git worktree (its untracked `_source` downloads live there)."""
    dotgit = REPO / ".git"
    if dotgit.is_file():
        line = dotgit.read_text(encoding="utf-8").strip()
        if line.startswith("gitdir:"):
            gitdir = line.split(":", 1)[1].strip().replace("\\", "/")
            if "/.git/worktrees/" in gitdir:
                return Path(gitdir.split("/.git/worktrees/")[0])
    return REPO


def source(rel):
    """`assets/characters/_shared/_source/<rel>`, in this checkout or else the main one."""
    for root in (REPO, main_checkout()):
        p = root / "assets" / "characters" / "_shared" / "_source" / rel
        if p.exists():
            return p
    raise FileNotFoundError(f"assets/characters/_shared/_source/{rel} (see its SOURCE.md for the download)")


RAIN_BLEND = "rain/bundle/rain_rig.blend"
UAL_GLB = "quaternius_ual/extracted/Universal Animation Library[Standard]/Unreal-Godot/UAL1_Standard.glb"
WORK = HERE / "_work"  # gitignored: intermediate .blend and baked maps
GAME_GLB = REPO / "game" / "assets" / "characters" / "rain" / "rain.glb"
RENDERS = HERE / "renders"


def args():
    argv = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
    p = argparse.ArgumentParser()
    p.add_argument("--tex", type=int, default=2048, help="baked atlas size")
    p.add_argument("--samples", type=int, default=24, help="AO bake samples")
    p.add_argument("--skip-bake", action="store_true")
    p.add_argument("--no-render", action="store_true")
    return p.parse_args(argv)


# ------------------------------------------------------------------------------------------------ scale

# Rain's skin top (DEF-Head tail) is 1.624 m in her file; the game build stands her scalp at 1.70 m (1.73 m with
# her hair), like Kestrel and Solace (STYLE_GUIDE heights).
SCALP_SRC = 1.6241
SCALP = 1.70
SCALE = SCALP / SCALP_SRC
HALO_CLEARANCE = 0.22  # STYLE_GUIDE: the halo socket sits 0.22 m above the top of the head

# The meshes kept, unedited. Not kept: the cornea shells (a clear refractive layer glTF cannot draw as Cycles
# does), the viewport-only eyes, the eye dots and the body copy without the clothing mask (all hidden at render).
PARTS = [
    "GEO-rain_body", "GEO-rain_head", "GEO-rain_eyes", "GEO-rain_eyebrows", "GEO-rain_eyelashes",
    "GEO-rain_gums_lower", "GEO-rain_gums_upper", "GEO-rain_tongue", "GEO-rain_hair_main",
    "GEO-rain_hair_ponytail", "GEO-rain_hair_strand", "GEO-rain_hairband", "GEO-rain_top", "GEO-rain_jeans",
    "GEO-rain_scarf", "GEO-rain_shoes",
]
# LOD0 decimation per part (1 = untouched). Only hidden or dense small parts: the mouth interior, the shoes'
# laces and eyelets, the eyeballs.
LOD0_RATIO = {
    "GEO-rain_gums_lower": 0.25, "GEO-rain_gums_upper": 0.25, "GEO-rain_tongue": 0.5, "GEO-rain_shoes": 0.55,
    "GEO-rain_eyes": 0.6, "GEO-rain_hairband": 0.5,
}
# LOD1 drops the mouth interior, then decimates the rest to about this many triangles.
LOD1_DROP = ["GEO-rain_gums_lower", "GEO-rain_gums_upper", "GEO-rain_tongue"]
LOD1_TRIS = 17000
# Atlas texel weight: the face gets more of the map than the clothes.
UV_WEIGHT = {"GEO-rain_head": 1.7, "GEO-rain_eyes": 1.7, "GEO-rain_eyebrows": 1.5, "GEO-rain_eyelashes": 1.2,
             "GEO-rain_gums_lower": 0.3, "GEO-rain_gums_upper": 0.3, "GEO-rain_tongue": 0.3,
             "GEO-rain_shoes": 0.8}

# ------------------------------------------------------------------------------------------------ skeleton

# Game bones: (name, parent, geometry). Geometry: a Rain bone ("DEF-Spine1") copied as is, or (head_bone,
# tail_bone) spanning the head of one and the tail of another (roll from the first). UE5 mannequin names; Rain
# has three spine bones (spine_01..03; no 04/05) and twist bones that the mannequin also has.
def _side(s):
    S = "L" if s == "l" else "R"
    out = [
        (f"clavicle_{s}", "spine_03", f"DEF-Clavicle.{S}"),
        (f"upperarm_{s}", f"clavicle_{s}", (f"DEF-Upperarm1.{S}", f"DEF-Upperarm2.{S}")),
        (f"upperarm_twist_01_{s}", f"upperarm_{s}", f"DEF-Upperarm2.{S}"),
        (f"lowerarm_{s}", f"upperarm_{s}", (f"DEF-Forearm1.{S}", f"DEF-Forearm2.{S}")),
        (f"lowerarm_twist_01_{s}", f"lowerarm_{s}", f"DEF-Forearm2.{S}"),
        (f"hand_{s}", f"lowerarm_{s}", f"DEF-Hand.{S}"),
    ]
    for f in ("index", "middle", "ring", "pinky"):
        F = f.capitalize()
        out += [
            (f"{f}_metacarpal_{s}", f"hand_{s}", f"DEF-{F}1.{S}"),
            (f"{f}_01_{s}", f"{f}_metacarpal_{s}", f"DEF-{F}2.{S}"),
            (f"{f}_02_{s}", f"{f}_01_{s}", f"DEF-{F}3.{S}"),
            (f"{f}_03_{s}", f"{f}_02_{s}", f"DEF-{F}4.{S}"),
        ]
    out += [
        (f"thumb_01_{s}", f"hand_{s}", f"DEF-Thumb1.{S}"),
        (f"thumb_02_{s}", f"thumb_01_{s}", f"DEF-Thumb2.{S}"),
        (f"thumb_03_{s}", f"thumb_02_{s}", f"DEF-Thumb3.{S}"),
        (f"thigh_{s}", "pelvis", (f"DEF-Thigh1.{S}", f"DEF-Thigh2.{S}")),
        (f"thigh_twist_01_{s}", f"thigh_{s}", f"DEF-Thigh2.{S}"),
        (f"calf_{s}", f"thigh_{s}", (f"DEF-Shin1.{S}", f"DEF-Shin2.{S}")),
        (f"calf_twist_01_{s}", f"calf_{s}", f"DEF-Shin2.{S}"),
        (f"foot_{s}", f"calf_{s}", f"DEF-Foot.{S}"),
        (f"ball_{s}", f"foot_{s}", f"DEF-Toe.{S}"),
    ]
    return out


BONES = [
    ("root", None, None),
    ("pelvis", "root", "DEF-Pelvis"),
    ("spine_01", "pelvis", "DEF-Spine1"),
    ("spine_02", "spine_01", "DEF-Spine2"),
    ("spine_03", "spine_02", "DEF-Spine3"),
    ("neck_01", "spine_03", "DEF-Neck"),
    ("head", "neck_01", "DEF-Head"),
    ("scarf_01", "spine_03", "DEF-Scarf1"),
    ("scarf_02", "scarf_01", "DEF-Scarf2"),
    ("scarf_03", "scarf_02", "DEF-Scarf3"),
    ("hair_ponytail_01", "head", "DEF-Hair_Ponytail1"),
    ("hair_ponytail_02", "hair_ponytail_01", "DEF-Hair_Ponytail2"),
    ("hair_ponytail_03", "hair_ponytail_02", "DEF-Hair_Ponytail3"),
    ("hair_ponytail_04", "hair_ponytail_03", "DEF-Hair_Ponytail4"),
    ("hair_strand_01", "head", "DEF-Hair_Strand1"),
    ("hair_strand_02", "hair_strand_01", "DEF-Hair_Strand2"),
] + _side("l") + _side("r")


def weight_map():
    """Rain bone -> game bone for her skin weights. Bones not listed resolve through their parents (every face,
    eye, teeth, tongue and ear bone ends at DEF-Head: the face is frozen, no facial animation)."""
    m = {}
    for name, _, geo in BONES:
        if isinstance(geo, str):
            m[geo] = name
        elif isinstance(geo, tuple):
            m[geo[0]] = name
    for S, s in (("L", "l"), ("R", "r")):
        m.update({
            f"DEF-COR-Clavicle_Front.{S}": f"clavicle_{s}",
            f"DEF-COR-Upperarm_Bot.{S}": f"upperarm_{s}",
            f"DEF-COR-Upperarm_Top.{S}": f"upperarm_{s}",
            f"DEF-COR-Upperarm_Front.{S}": f"upperarm_{s}",
            f"DEF-COR-Thumb_1.{S}": f"thumb_01_{s}",
            f"DEF-COR-HLP-Thumb1.{S}": f"thumb_01_{s}",
            f"DEF-COR-Thumb_2.{S}": f"thumb_02_{s}",
            f"DEF-COR-Thumb_3.{S}": f"thumb_02_{s}",
            f"DEF-COR-HLP-Thumb2.{S}": f"thumb_02_{s}",
            f"CTR-COR-Thumb_2.{S}": f"thumb_02_{s}",
            f"DEF-COR-Thigh_Back.{S}": f"thigh_{s}",
            f"DEF-COR-Shin_Top.{S}": f"thigh_twist_01_{s}",
            f"DEF-COR-Shin_Bot.{S}": f"calf_{s}",
            f"DEF-COR-ShinCap.{S}": f"calf_{s}",
            f"Root_Ear.{S}": "head",
        })
    m["DEF-Head"] = "head"
    return m


# ------------------------------------------------------------------------------------------------ sockets
# RAIN_SOCKET_Halo: above the head, world-aligned, on `head`.
# RAIN_SOCKET_HandR / HandL: the gun grip point of the right hand (the web of the hand on the pistol grip) and the
# support hand's palm on the handguard. Their axes follow the weapon convention (muzzle -Y, up +Z, the gun's left
# +X), so a gun parented to HandR with an identity transform sits in the grip; see build_rain.py `hand_frames`.
SOCKETS = ("RAIN_SOCKET_Halo", "RAIN_SOCKET_HandR", "RAIN_SOCKET_HandL")
