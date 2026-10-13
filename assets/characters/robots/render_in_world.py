"""In-world review of the robot player frames: R6 (REARVIEW) and C3 (WORKFRAME), each holding the Mako the way the
game seats it (robot_hold.py), and SC2 (SCRAP CLAW) with the Mastiff in its right hand and its claw hanging, standing
in three of the game's maps, lit, fogged and tonemapped like the game, with measurements of how their materials sit
next to the world's.

    B="C:/Program Files/Blender Foundation/Blender 5.2/blender.exe"      (PowerShell: & $B ...)
    $B -b --factory-startup --python-exit-code 1 -P assets/characters/robots/render_in_world.py -- pose r6
    $B -b --factory-startup --python-exit-code 1 -P assets/characters/robots/render_in_world.py -- pose c3
    $B -b --factory-startup --python-exit-code 1 -P assets/characters/robots/render_in_world.py -- pose sc2
    $B -b --factory-startup --python-exit-code 1 -P assets/characters/robots/render_in_world.py -- scene showhome
    $B -b --factory-startup --python-exit-code 1 -P assets/characters/robots/render_in_world.py -- scene extraction
    $B -b --factory-startup --python-exit-code 1 -P assets/characters/robots/render_in_world.py -- scene wervik
    $B -b --factory-startup --python-exit-code 1 -P assets/characters/robots/render_in_world.py -- sheet
    $B -b --factory-startup --python-exit-code 1 -P assets/characters/robots/render_in_world.py -- all
    $B -b --factory-startup --python-exit-code 1 -P assets/characters/robots/render_in_world.py -- remeasure
  scene options: [--shots street,close] [--samples 48] [--res 1600x900] [--preview] (--preview: 640x360, 8 samples,
  written to the work folder only) [--tweak JSON] (a what-if: material tweaks on the robot bodies in memory, written
  to the work folder with a _tweak suffix; see --help) [--variant NAME] (written to the work folder with a _NAME
  suffix, e.g. `before` for the robots as they were) [--lighting vibrant|original] [--textures vibrant|original]
  (the LIGHTING STYLE and TEXTURE STYLE settings; both default to VIBRANT, the game's default). The work folder is
  $VALETF_IN_WORLD_WORK, else <temp>/valetf_in_world.

- pose <id>: opens the frame's built .blend, poses it (Rain's Idle with the gun lock), seats the Mako with its
  default magazine and stock at the frame's frames.ron `gun_offset`, puts the hands on it, and saves the posed robot
  (collection POSED_<P>) to the work folder; also writes `robot_<id>_maps.json` (its baked maps' area-weighted
  numbers: base colour saturation and value, roughness, metallic, AO, emissive, texel density).
- scene <name>: opens or assembles the map read-only (it is never saved), appends both posed robots, lights it like
  the game and renders `art/briefs/player_robots/models/in_world_<scene>_<shot>.jpg`, plus `<scene>_<shot>.json`
  (measurements) in the work folder. Scenes: showhome (Showhome v3, the drive mouth off the front street),
  extraction (the container park's gate), wervik (WERVIK (TEST)'s main street, west end).
- remeasure: the measurements again from the saved EXRs, without rendering.
- sheet: `_in_world.jpg`, every shot in a grid with a label, and `_measure.json` (all numbers) in the work folder;
  with --tweak renders in the work folder also `_in_world_tweak.jpg` (each shot as built beside its what-if); with
  `--compare NAME`, `_in_world_<NAME>.jpg`: each shot's `--variant NAME` render beside the one as built now, with
  the robots' and the ground's lightness (CIE L*) under each.

The game's look, reproduced (sources in the game):
- Light: `lighting.ron` (src/lighting.rs, DIRECTION_LOG 32), the map's entry (Showhome v3 `showhome_v3`, the
  extraction map `extraction`, WERVIK (TEST) `wervik`) in the chosen LIGHTING STYLE: the sun (linear colour, lux,
  azimuth, elevation), the sky light (ambient, below), the fog (sRGB colour x intensity in linear), the sky box (its
  brightness; VIBRANT's own sky strip, turned into an equirectangular image the way `sky_equirect.png` was made from
  the original strip) and the grade (post saturation after the tonemapper). ORIGINAL is the look before the pass:
- Sun (ORIGINAL): Showhome v3 and Wervik `showhome_v3::preview_sun` (linear (1, 0.84, 0.66), 9000 lux) at
  `showhome_kit::sun_transform` (azimuth 188, elevation 54); the extraction map its manifest's `sun` (azimuth 188,
  elevation 48, linear (1, 0.86, 0.7), 9500 lux, `extraction::spawn_world`).
- Textures: with TEXTURE STYLE VIBRANT, every image under a `look.ron` family's original folder is swapped for its
  vibrant copy when one exists (WERVIK's kit and ground arrays, the extraction map's), and the listed materials take
  their vibrant base colour factor (the extraction kit's).
- Camera exposure: Bevy's default `Exposure` (EV100 9.7: x 1/(1.2 * 2^9.7) = 0.001002), no colour grading
  (BRIGHTNESS 0). Lights are multiplied by it, emissive is not (StandardMaterial emissive_exposure_weight 0), so the
  sun here is illuminance x exposure W/m2 and emission strengths stay as the GLB has them.
- Ambient (ORIGINAL): `GlobalAmbientLight` sRGB (0.9, 0.92, 1.0) x 900. Bevy lights every surface with it alike,
  unoccluded and without bounces (`pbr_ambient.wgsl`: diffuse x F_AB(1, NdotV).x = 0.4524, plus the split-sum
  specular, times the material's occlusion texture). Cycles cannot do that with a world light, so every material
  here gets that term as an added emission (the same formula, F_AB's polynomial: the game builds without `dfg_lut`)
  and Cycles traces no diffuse or glossy bounces; the world lights nothing and only shows the sky to the camera.
- Sky: the Showhome sky (`maps/showhome_v3/sky`) at Skybox brightness 650 x exposure (showhome_kit.rs), unfogged.
- Fog: linear distance fog, sRGB (0.66, 0.76, 0.86) from 80 to 420 m (showhome_kit `attach_sky`); the extraction
  map's view_distance.ron fog (sRGB (0.70, 0.78, 0.86), 200 to 1400 m). Applied per pixel from the depth pass.
- Bloom LOW (settings.ron default; video.rs BLOOM_LOW 0.05, energy conserving), then Tony McMapface (Bevy's default
  tonemapper; its LUT is read from the local Cargo registry's bevy_core_pipeline), then sRGB.
- View: eye 1.6 m above the ground (movement.ron eye_height.stand), vertical FOV 70.5 deg (settings.ron fov_h 103
  at 16:9, `settings::vertical_fov`) for the player view; the close-ups use a 50 deg lens.
- Bodies: `rain::rain_ready` gives each body a `friend_foe::BodyMaterial`, a clone of the GLB's own material plus
  the ally rim, which is off (strength 0) for everyone but a teammate in a team mode. So enemies and FFA players
  look exactly like the GLB material, which is what these renders show; no outline, no tint (video.rs: the game
  has no stylised outlines). The halo above the head (armour) is not drawn here.
"""
import argparse
import glob
import importlib
import json
import math
import os
import re
import struct
import sys
import tempfile
import time
from pathlib import Path

import bpy
import numpy as np
from mathutils import Matrix, Vector

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[2]
GAME = REPO / "game" / "assets"
OUT = REPO / "art" / "briefs" / "player_robots" / "models"
# Posed robots, EXRs, previews and the measurement JSONs (env VALETF_IN_WORLD_WORK, else the system temp folder).
WORK = Path(os.environ.get("VALETF_IN_WORLD_WORK", str(Path(tempfile.gettempdir()) / "valetf_in_world")))
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(REPO / "assets" / "characters" / "rain"))
os.environ["VALETF_RENDER_CPU"] = "1"
import ron_lite  # noqa: E402

ARGV = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
AP = argparse.ArgumentParser()
AP.add_argument("mode", choices=["pose", "scene", "remeasure", "sheet", "all"])
AP.add_argument("name", nargs="?", default="")
AP.add_argument("--shots", default="street,close")
AP.add_argument("--samples", type=int, default=48)
AP.add_argument("--res", default="1600x900")
AP.add_argument("--preview", action="store_true")
AP.add_argument("--tweak", default="", help="try material tweaks on the robot bodies in memory (never saved), "
                "e.g. value=1.6,sat=0.9,rough_min=0.55,metal_max=0.45,occ=0.5:0.5,emit=2.5 (or the same as JSON); "
                "outputs go to the work folder with a _tweak suffix")
AP.add_argument("--variant", default="", help="write the shots to the work folder with this suffix (e.g. before)")
AP.add_argument("--compare", default="", help="sheet: pair each shot's --variant render with the current one")
AP.add_argument("--lighting", default="vibrant", choices=["vibrant", "original"], help="LIGHTING STYLE")
AP.add_argument("--textures", default="vibrant", choices=["vibrant", "original"], help="TEXTURE STYLE")
A = AP.parse_args(ARGV)


def parse_tweak(s):
    """JSON, or the shell-safe `value=1.6,metal_max=0.45,occ=0.5:0.5,emit=2.5` (PowerShell 5 strips the quotes of a
    JSON argument)."""
    s = s.strip()
    if not s:
        return {}
    if s.startswith("{"):
        return json.loads(s)
    out = {}
    for part in s.split(","):
        k, v = part.split("=")
        out[k.strip()] = [float(x) for x in v.split(":")] if ":" in v else float(v)
    return out


TWEAK = parse_tweak(A.tweak)

# ------------------------------------------------------------------------------------------------ the game's numbers
EXPOSURE = 2.0 ** -9.7 / 1.2                       # Bevy Exposure::default() (EV100 9.7; both styles keep it)
SKY = GAME / "maps" / "showhome_v3" / "sky" / "sky_equirect.png"   # the original sky strip as an equirect
LIGHTING = ron_lite.load(GAME / "data" / "lighting.ron")
LOOK = ron_lite.load(GAME / "data" / "look.ron")
BLOOM = 0.05                                        # video.rs BLOOM_LOW (settings.ron default bloom: Low)
EYE = 1.6                                           # movement.ron eye_height.stand
VFOV = 2.0 * math.degrees(math.atan(math.tan(math.radians(103.0) / 2) * 9.0 / 16.0))   # fov_h 103 at 16:9
CLOSE_FOV = 50.0
F_AB_DIFFUSE = 0.4524                                # pbr_lighting.wgsl F_AB(1.0, NdotV).x without the DFG LUT
INDEX = {"R6": 1, "C3": 2, "R6_gun": 3, "C3_gun": 4, "SC2": 5, "SC2_gun": 6}
ROBOTS = (("r6", "R6"), ("c3", "C3"), ("sc2", "SC2"))


def log(*a):
    print("[in_world]", *a, flush=True)


def srgb_to_lin(c):
    c = np.asarray(c, dtype=np.float64)
    return np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)


def lin_to_srgb(c):
    c = np.clip(c, 0.0, None)
    return np.where(c <= 0.0031308, c * 12.92, 1.055 * np.power(c, 1 / 2.4) - 0.055)


def map_light(key):
    """`lighting.ron`'s entry for map `key` (else its default) in the chosen LIGHTING STYLE, in this renderer's
    terms: the sun, the ambient (linear, times the exposure), the fog, the sky and the grade."""
    m = LIGHTING["maps"].get(key, LIGHTING["default"])[A.lighting]
    sun, amb, fog, sky, grade = m["sun"], m["ambient"], m["fog"], m["sky"], m["grade"]
    return dict(
        style=A.lighting, map=key,
        sun=dict(azimuth_deg=sun["azimuth_deg"], elevation_deg=sun["elevation_deg"], linear_rgb=tuple(sun["color"]),
                 illuminance=sun["illuminance"]),
        ambient=tuple(float(v) for v in srgb_to_lin(amb["color"]) * amb["brightness"] * EXPOSURE),
        ambient_srgb=tuple(amb["color"]), ambient_brightness=amb["brightness"],
        fog=dict(srgb=tuple(fog["color"]), intensity=fog.get("intensity", 1.0), start_m=fog["start_m"],
                 end_m=fog["end_m"]),
        sky=dict(brightness=sky["brightness"], image=sky.get("image")),
        grade=dict(post_saturation=grade.get("post_saturation", 1.0), bloom=grade.get("bloom", 1.0)),
    )


# The sky light every game material gets (set per scene from its map's lighting).
AMBIENT = map_light("showhome_v3")["ambient"]


def sky_equirect(image):
    """The sky box image as an equirectangular image for Blender's world: the original (None) is `sky_equirect.png`;
    a style's own cube strip (`lighting.ron` sky.image: six square faces stacked top to bottom, +X -X +Y -Y +Z -Z)
    is turned into one (cached in the work folder) the same way: the mapping below reproduces `sky_equirect.png` from
    `sky_cube_strip.png` (correlation 0.998 of the cloud detail)."""
    if not image:
        return SKY
    src = GAME / image
    out = WORK / f"sky_{src.stem}_equirect.png"
    if out.exists() and out.stat().st_mtime >= src.stat().st_mtime:
        return out
    strip = read_image(src)[..., :3]
    S = strip.shape[1]
    faces = strip.reshape(6, S, S, 3)
    W, H = 4096, 2048
    r, c = np.mgrid[0:H, 0:W]
    u = (c + 0.5) / W
    v = 1 - (r + 0.5) / H
    phi = (0.75 - u) * 2 * np.pi
    lat = (v - 0.5) * np.pi
    bx, by, bz = np.cos(lat) * np.cos(phi), np.cos(lat) * np.sin(phi), np.sin(lat)
    x, y, z = bx, bz, -by                      # Blender (x, y, z) -> the game's (x, y up, z)
    ax, ay, az = np.abs(x), np.abs(y), np.abs(z)
    face = np.where((ax >= ay) & (ax >= az), np.where(x > 0, 0, 1),
                    np.where(ay >= az, np.where(y > 0, 2, 3), np.where(z > 0, 4, 5)))
    ma = np.choose(face, [ax, ax, ay, ay, az, az])
    sc = np.choose(face, [-z, z, x, x, x, -x])
    tc = np.choose(face, [-y, -y, z, -z, -y, -y])
    uu = np.clip(((sc / ma + 1) / 2 * S).astype(np.int32), 0, S - 1)
    vv = np.clip(((tc / ma + 1) / 2 * S).astype(np.int32), 0, S - 1)
    WORK.mkdir(parents=True, exist_ok=True)
    write_png(faces[face, vv, uu], out)
    log("sky", src.name, "->", out)
    return out


# ------------------------------------------------------------------------------------------------ image IO (OIIO)
def read_exr(path):
    import OpenImageIO as oiio
    inp = oiio.ImageInput.open(str(path))
    names, parts, i = [], [], 0
    while inp.seek_subimage(i, 0):          # Blender 5 writes one EXR part per pass
        spec = inp.spec()
        data = inp.read_image(i, 0, 0, spec.nchannels, "float")
        parts.append(np.asarray(data, dtype=np.float32).reshape(spec.height, spec.width, spec.nchannels))
        names += list(spec.channelnames)
        i += 1
    inp.close()
    return names, np.concatenate(parts, -1)


def channels(names, data, layer, comps):
    out = []
    for c in comps:
        idx = [i for i, n in enumerate(names) if n.endswith(f".{layer}.{c}") or n == f"{layer}.{c}"]
        if not idx:
            return None
        out.append(data[..., idx[0]])
    return np.stack(out, -1) if len(out) > 1 else out[0]


def write_png(px, path):
    """`px`: rows top-down, RGB 0..1 (as stored, no transform)."""
    import OpenImageIO as oiio
    h, w = px.shape[:2]
    a = (np.clip(px[..., :3], 0, 1) * 255 + 0.5).astype(np.uint8)
    out = oiio.ImageOutput.create(str(path))
    out.open(str(path), oiio.ImageSpec(w, h, 3, "uint8"))
    out.write_image(a)
    out.close()
    return path


def write_jpeg(px, path, quality=92):
    """`px`: rows top-down, RGB 0..1."""
    import OpenImageIO as oiio
    h, w = px.shape[:2]
    a = (np.clip(px[..., :3], 0, 1) * 255 + 0.5).astype(np.uint8)
    spec = oiio.ImageSpec(w, h, 3, "uint8")
    spec.attribute("Compression", f"jpeg:{quality}")
    out = oiio.ImageOutput.create(str(path))
    out.open(str(path), spec)
    out.write_image(a)
    out.close()
    return path


def read_image(path):
    import OpenImageIO as oiio
    inp = oiio.ImageInput.open(str(path))
    spec = inp.spec()
    data = np.asarray(inp.read_image(0, 0, 0, spec.nchannels, "float"), dtype=np.float32)
    inp.close()
    return data.reshape(spec.height, spec.width, spec.nchannels)


# ------------------------------------------------------------------------------------------------ Tony McMapface
def tony_lut():
    """Bevy's tony_mc_mapface.ktx2 (48^3, RGB9E5, zstd supercompressed) as a float array [b][g][r][3]."""
    import zstandard
    hits = sorted(glob.glob(os.path.expanduser(
        "~/.cargo/registry/src/*/bevy_core_pipeline-0.19*/src/tonemapping/luts/tony_mc_mapface.ktx2")))
    if not hits:
        raise SystemExit("tony_mc_mapface.ktx2 not found in the Cargo registry (build the game once)")
    raw = open(hits[-1], "rb").read()
    vk, _, w, h, d = struct.unpack_from("<5I", raw, 12)
    assert vk == 123, vk                                    # VK_FORMAT_E5B9G9R9_UFLOAT_PACK32
    off, ln, ulen = struct.unpack_from("<3Q", raw, 80)
    data = zstandard.ZstdDecompressor().decompress(raw[off:off + ln], max_output_size=ulen)
    u = np.frombuffer(data, "<u4")
    s = np.ldexp(1.0, (u >> 27).astype(np.int32) - 24)
    lut = np.stack([(u & 0x1FF) * s, ((u >> 9) & 0x1FF) * s, ((u >> 18) & 0x1FF) * s], -1)
    return lut.reshape(d, h, w, 3).astype(np.float32)


def tonemap(hdr, lut):
    """tonemapping_shared.wgsl sample_tony_mc_mapface_lut (trilinear), linear out."""
    n = lut.shape[0]
    x = np.maximum(hdr, 0.0)
    c = (x / (x + 1.0) * ((n - 1.0) / n) + 0.5 / n) * n - 0.5
    f0 = np.floor(c)
    f = np.clip(c - f0, 0, 1)
    i0 = np.clip(f0.astype(np.int32), 0, n - 1)
    i1 = np.clip(i0 + 1, 0, n - 1)
    out = np.zeros_like(x)
    for dz in (0, 1):
        for dy in (0, 1):
            for dx in (0, 1):
                ix = (i1 if dx else i0)[..., 0]
                iy = (i1 if dy else i0)[..., 1]
                iz = (i1 if dz else i0)[..., 2]
                w = ((f[..., 0] if dx else 1 - f[..., 0]) * (f[..., 1] if dy else 1 - f[..., 1])
                     * (f[..., 2] if dz else 1 - f[..., 2]))
                out += lut[iz, iy, ix] * w[..., None]
    return out


def box_blur(img, r, axis):
    if r < 1:
        return img
    pad = [(0, 0)] * img.ndim
    pad[axis] = (r + 1, r)
    p = np.pad(img, pad, mode="edge")
    c = np.cumsum(p, axis=axis, dtype=np.float64)
    n = img.shape[axis]
    a = np.take(c, np.arange(2 * r + 1, 2 * r + 1 + n), axis=axis)
    b = np.take(c, np.arange(0, n), axis=axis)
    return ((a - b) / (2 * r + 1)).astype(np.float32)


def gauss(img, sigma):
    """Three box passes per axis (close to a Gaussian of `sigma` px)."""
    r = max(1, int(round(math.sqrt(12 * sigma * sigma / 3 + 1) / 2)))
    for axis in (0, 1):
        for _ in range(3):
            img = box_blur(img, r, axis)
    return img


def bloom(hdr, factor=1.0):
    """Bevy's energy-conserving bloom at LOW (times the style's factor), approximated: a blend toward a wide
    multi-scale blur."""
    h = hdr.shape[0]
    k = BLOOM * factor
    blur = sum(gauss(hdr, s * h) for s in (0.006, 0.02, 0.06, 0.15)) / 4.0
    return hdr * (1 - k) + blur * k


# ------------------------------------------------------------------------------------------------ pose
def loadout(H, prefix):
    g = next(r for r in H.MODELS["guns"] if r["prefix"] == prefix)
    parts = [p for p in (H.default_part("mag", g["weapon"]), H.default_part("stock", g["weapon"])) if p]
    return g, parts


POSES = {"r6": ("Idle", 0.0, 0.0), "c3": ("Idle", 0.5, 4.0), "sc2": ("Idle", 0.25, 0.0)}  # clip, share, pitch (deg)


def stage_pose(fid):
    bpy.ops.wm.open_mainfile(filepath=str(HERE / fid / f"{fid}.blend"))
    import robot_hold as H
    mod = importlib.import_module(f"frame_{fid}")
    P = mod.PREFIX
    sc = bpy.context.scene
    rig = bpy.data.objects[f"{P}_Rig"]
    lod0 = bpy.data.objects[f"{P}_LOD0"]
    place = bpy.data.objects.new(f"PLACE_{P}", None)
    sc.collection.objects.link(place)
    bpy.context.view_layer.update()
    mw = rig.matrix_world.copy()
    rig.parent = place
    rig.matrix_parent_inverse = Matrix.Identity(4)
    rig.matrix_world = mw
    hold = H.Hold(rig, P)
    clip, t, pitch = POSES[fid]
    hold.pose_clip(clip, t, pitch)
    # a one-handed frame (SCRAP CLAW) holds a hand cannon in its right hand; its left arm is the claw, hanging
    one = H.one_handed(fid)
    g, parts = loadout(H, "MASTIFF" if one else "MAKO")
    hold.assemble(g, parts)
    n = hold.hold(H.gun_offset(fid), pitch, one_handed=one)
    log(P, "hold", n, "gun_offset", H.gun_offset(fid))
    root = hold.gun["root"]
    gm = root.matrix_world.copy()
    root.parent = place
    root.matrix_parent_inverse = Matrix.Identity(4)
    root.matrix_world = gm
    coll = bpy.data.collections.new(f"POSED_{P}")
    sc.collection.children.link(coll)
    keep = [place, rig, lod0] + [o for o in bpy.data.objects if o.name.startswith(f"{P}_SOCKET_")]
    for o in hold.gun["objs"]:
        if o.name in bpy.data.objects:
            o.name = f"{P}_GUN_{o.name}"
            keep.append(o)
    for o in keep:
        if o.name not in coll.objects:
            coll.objects.link(o)
    lod0.pass_index = INDEX[P]
    for o in hold.gun["objs"]:
        if o.name in bpy.data.objects and o.type == "MESH":
            o.pass_index = INDEX[f"{P}_gun"]
    WORK.mkdir(parents=True, exist_ok=True)
    stats = robot_map_stats(lod0)
    stats["hold"] = n
    (WORK / f"robot_{fid}_maps.json").write_text(json.dumps(stats, indent=1), encoding="utf-8")
    bpy.context.view_layer.update()
    path = WORK / f"posed_{fid}.blend"
    bpy.ops.wm.save_as_mainfile(filepath=str(path), copy=True)
    log("posed", P, "->", path)


def image_array(img):
    w, h = img.size
    px = np.empty(w * h * 4, dtype=np.float32)
    img.pixels.foreach_get(px)
    return px.reshape(h, w, 4)


def robot_map_stats(ob):
    """Area-weighted numbers of the body's baked maps, sampled at each triangle's UV centroid (the values as stored:
    base colour sRGB-encoded, ORM linear)."""
    mat = ob.data.materials[0]
    nt = mat.node_tree
    P = next(n for n in nt.nodes if n.type == "BSDF_PRINCIPLED")

    def tex_of(sock):
        stack = [sock]
        while stack:
            s = stack.pop()
            for l in s.links:
                if l.from_node.type == "TEX_IMAGE":
                    return l.from_node.image
                stack.extend(l.from_node.inputs)
        return None

    base_i, orm_i, emit_i = tex_of(P.inputs["Base Color"]), tex_of(P.inputs["Roughness"]), tex_of(
        P.inputs["Emission Color"])
    strength = P.inputs["Emission Strength"].default_value
    me = ob.data
    me.calc_loop_triangles()
    uvl = me.uv_layers.active.data
    nt_ = len(me.loop_triangles)
    uv = np.empty((nt_, 3, 2))
    co = np.empty((nt_, 3, 3))
    vs = np.array([v.co for v in me.vertices])
    for i, tr in enumerate(me.loop_triangles):
        for k in range(3):
            uv[i, k] = uvl[tr.loops[k]].uv
        co[i] = vs[list(tr.vertices)]
    area3 = 0.5 * np.linalg.norm(np.cross(co[:, 1] - co[:, 0], co[:, 2] - co[:, 0]), axis=1)
    e1, e2 = uv[:, 1] - uv[:, 0], uv[:, 2] - uv[:, 0]
    area_uv = 0.5 * np.abs(e1[:, 0] * e2[:, 1] - e1[:, 1] * e2[:, 0])
    cuv = uv.mean(1)

    def sample(img):
        a = image_array(img)
        h, w = a.shape[:2]
        x = np.clip((cuv[:, 0] % 1.0) * w, 0, w - 1).astype(int)
        y = np.clip((cuv[:, 1] % 1.0) * h, 0, h - 1).astype(int)
        return a[y, x, :3]

    wts = area3 / area3.sum()
    base = sample(base_i)
    mx, mn = base.max(1), base.min(1)
    sat = np.where(mx > 1e-6, (mx - mn) / np.maximum(mx, 1e-6), 0)
    orm = sample(orm_i)
    emit = sample(emit_i) * strength
    emit_l = emit @ np.array([0.2126, 0.7152, 0.0722])
    lin_lum = srgb_to_lin(base) @ np.array([0.2126, 0.7152, 0.0722])

    def wq(v, q):
        o = np.argsort(v)
        c = np.cumsum(wts[o])
        return float(v[o][np.searchsorted(c, q)])

    tex = base_i.size[0]
    return dict(
        object=ob.name, triangles=int(nt_), area_m2=float(area3.sum()), atlas_px=int(tex),
        texel_density_px_per_m=float(math.sqrt(area_uv.sum() * tex * tex / area3.sum())),
        base_srgb_mean=[float(v) for v in (base * wts[:, None]).sum(0)],
        base_saturation_mean=float((sat * wts).sum()), base_saturation_p90=wq(sat, 0.9),
        base_value_mean=float((mx * wts).sum()), base_value_p10=wq(mx, 0.1), base_value_p90=wq(mx, 0.9),
        base_linear_luminance_mean=float((lin_lum * wts).sum()),
        ao_mean=float((orm[:, 0] * wts).sum()),
        roughness_mean=float((orm[:, 1] * wts).sum()), roughness_p10=wq(orm[:, 1], 0.1),
        roughness_p50=wq(orm[:, 1], 0.5),
        metallic_mean=float((orm[:, 2] * wts).sum()), metallic_area_over_0_5=float(wts[orm[:, 2] > 0.5].sum()),
        emissive_strength=float(strength), emissive_area_share=float(wts[emit_l > 0.05].sum()),
        emissive_peak_luminance=float(emit_l.max()),
    )


# ------------------------------------------------------------------------------------------------ scenes
def ground_z(x, y, top=60.0, skip=()):
    dg = bpy.context.evaluated_depsgraph_get()
    hit, loc, *_rest, ob, _m = bpy.context.scene.ray_cast(dg, Vector((x, y, top)), Vector((0, 0, -1)), distance=200)
    while hit and ob is not None and (ob.name.startswith("COL_") or ob in skip):
        hit, loc, *_rest, ob, _m = bpy.context.scene.ray_cast(dg, loc - Vector((0, 0, 1e-3)), Vector((0, 0, -1)),
                                                              distance=200)
    return loc.z if hit else 0.0


def hide_collision():
    for o in bpy.data.objects:
        if o.name.startswith("COL_"):
            o.hide_render = True
            o.hide_viewport = True


def import_glb(path):
    before = set(bpy.data.objects)
    bpy.ops.import_scene.gltf(filepath=str(path))
    return [o for o in bpy.data.objects if o not in before]


def place_props(rows, center, radius, tag):
    """Catalog props (game/assets/props/catalog.json) as the game places them (`preview_prop_transform`: position, yaw
    about up, tilt (x, y), scale), as collection instances; only those within `radius` of `center`."""
    cat = {p["id"]: p for p in json.loads((GAME / "props" / "catalog.json").read_text(encoding="utf-8"))["props"]}
    lib = bpy.data.collections.new(f"_PROPLIB_{tag}")
    bpy.context.scene.collection.children.link(lib)
    out = bpy.data.collections.new(f"PROPS_{tag}")
    bpy.context.scene.collection.children.link(out)
    kits, n = {}, 0
    for r in rows:
        x, y, z = r["position"]
        if math.hypot(x - center[0], y - center[1]) > radius or r["prop_id"] not in cat:
            continue
        pid = r["prop_id"]
        if pid not in kits:
            try:
                objs = import_glb(GAME / cat[pid]["glb"])
            except Exception as e:  # noqa: BLE001
                log("prop failed", pid, e)
                kits[pid] = None
                continue
            c = bpy.data.collections.new("P_" + pid)
            lib.children.link(c)
            for o in objs:
                for uc in list(o.users_collection):
                    uc.objects.unlink(o)
                c.objects.link(o)
            kits[pid] = c
        if kits[pid] is None:
            continue
        e = bpy.data.objects.new("p_" + r.get("id", pid), None)
        e.instance_type = "COLLECTION"
        e.instance_collection = kits[pid]
        e.location = (x, y, z)
        tilt = r.get("tilt_deg") or (0.0, 0.0)
        e.rotation_euler = (math.radians(tilt[0]), math.radians(tilt[1]), math.radians(r.get("yaw_deg", 0.0)))
        s = r.get("scale", 1.0) or 1.0
        e.scale = (s, s, s)
        out.objects.link(e)
        n += 1
    bpy.context.view_layer.layer_collection.children[lib.name].exclude = True
    log(f"props {tag}: {n} placed, {len([k for k in kits.values() if k])} kinds")


def open_showhome():
    """Showhome v3: the saved assembled scene, as render_review.py opens it (read-only; COL_ volumes hidden)."""
    bpy.ops.wm.open_mainfile(filepath=str(REPO / "assets" / "maps" / "showhome_v3" / "showhome_v3.blend"),
                             load_ui=False, use_scripts=False)
    hide_collision()
    relink_missing()


def relink_missing():
    """Images whose saved path is gone (e.g. a build cache), found again by file name under the repo's texture
    folders (shown magenta by Cycles otherwise)."""
    roots = [REPO / "assets" / "maps" / "showhome" / "kit" / "textures", REPO / "assets" / "maps" / "showhome_v3",
             GAME / "maps", GAME / "textures"]
    for im in bpy.data.images:
        if im.source != "FILE" or im.packed_file or os.path.exists(bpy.path.abspath(im.filepath)):
            continue
        name = Path(bpy.path.abspath(im.filepath)).name
        hit = next((p for r in roots if r.exists() for p in r.rglob(name)), None)
        if hit:
            im.filepath = str(hit)
            im.reload()
            log("relinked", name, "->", hit)


def open_extraction():
    """The extraction map as blender_build.py --render assembles it: the static kit (extraction_static.blend), the
    terrain (2 m grid, the land-cover materials), the tree kit (LOD0 near the robots), and the catalog props near
    the shot from the game's placements.ron. The Showhome v3 slot is far away and left out."""
    src = REPO / "assets" / "maps" / "extraction" / "src"
    sys.path.insert(0, str(src))
    bpy.ops.wm.open_mainfile(filepath=str(REPO / "assets" / "maps" / "extraction" / "extraction_static.blend"),
                             load_ui=False, use_scripts=False)
    hide_collision()
    relink_missing()
    import blender_build as BB
    BB.terrain_object(2)
    colls = BB.tree_collections()
    inst = BB.tree_instances(colls)
    spec = SCENES["extraction"]
    c = spec["center"]
    BB.set_lod(inst, colls, np.array([c[0], c[1], 2.0]), near=140.0)
    rows = ron_lite.load(GAME / "maps" / "extraction" / "placements.ron").get("instances", [])
    place_props(rows, c, 160.0, "extraction")
    # far static chunks off (behind the gate's fence and the trees; fog 200-1400 m)
    for o in bpy.data.objects:
        if o.type == "MESH" and o.users_collection and o.users_collection[0].name == "STATIC":
            bb = [o.matrix_world @ Vector(v) for v in o.bound_box]
            cx = sum(v.x for v in bb) / 8
            cy = sum(v.y for v in bb) / 8
            if math.hypot(cx - c[0], cy - c[1]) > 700:
                o.hide_render = True


def texture_style():
    """TEXTURE STYLE VIBRANT (look.ron): every image under a Vibrant family's original folder takes its vibrant copy
    when one exists; the family's `material_colours` become the listed materials' base colour factor."""
    if A.textures != "vibrant":
        return
    swapped, coloured = 0, 0
    fams = [f for f in LOOK["families"] if str(f.get("texture_style", "")).lower() == "vibrant"]
    for im in list(bpy.data.images):
        if im.source != "FILE" or not im.filepath:
            continue
        p = Path(bpy.path.abspath(im.filepath)).resolve()
        for f in fams:
            for orig, vib in f["folders"]:
                o = (GAME / orig).resolve()
                try:
                    rel = p.relative_to(o)
                except ValueError:
                    continue
                cand = GAME / vib / rel
                if cand.exists():
                    # a new image in its place (the glTF importer packs a GLB's external images)
                    new = bpy.data.images.load(str(cand), check_existing=True)
                    new.colorspace_settings.name = im.colorspace_settings.name
                    new.alpha_mode = im.alpha_mode
                    im.user_remap(new)
                    swapped += 1
    colours = {}
    for f in fams:
        colours.update(f.get("material_colours") or {})
    for m in bpy.data.materials:
        want = colours.get(re.sub(r"\.\d{3}$", "", m.name))
        if want is None or not m.use_nodes or not m.node_tree:
            continue
        nt = m.node_tree
        Pn = next((n for n in nt.nodes if n.type == "BSDF_PRINCIPLED"), None)
        if Pn is None:
            continue
        sock = Pn.inputs["Base Color"]
        col = (*want, 1.0)
        if not sock.links:
            sock.default_value = col
        else:
            fn = sock.links[0].from_node
            if fn.type == "MIX" and getattr(fn, "blend_type", "") == "MULTIPLY" and not fn.inputs[7].links:
                fn.inputs[7].default_value = col
            elif fn.type == "MIX_RGB" and fn.blend_type == "MULTIPLY" and not fn.inputs[2].links:
                fn.inputs[2].default_value = col
            else:
                mix = nt.nodes.new("ShaderNodeMix")
                mix.data_type, mix.blend_type = "RGBA", "MULTIPLY"
                mix.inputs[0].default_value = 1.0
                nt.links.new(sock.links[0].from_socket, mix.inputs[6])
                mix.inputs[7].default_value = col
                nt.links.new(mix.outputs[2], sock)
        coloured += 1
    log(f"texture style VIBRANT: {swapped} images swapped, {coloured} materials coloured")


def open_wervik():
    """WERVIK (TEST) as the game loads it: game/assets/maps/wervik houses.glb and ground.glb (images from its
    textures/), and the catalog props of its placements.json."""
    bpy.ops.wm.read_factory_settings(use_empty=True)
    d = GAME / "maps" / "wervik"
    for glb in ("houses.glb", "ground.glb"):
        import_glb(d / glb)
    relink_missing()
    ground_blend_materials(d / "textures")
    rows = json.loads((d / "placements.json").read_text(encoding="utf-8"))["instances"]
    place_props(rows, SCENES["wervik"]["center"], 80.0, "wervik")


def gltf_output_group():
    g = bpy.data.node_groups.get("glTF Material Output")
    if g is None:
        g = bpy.data.node_groups.new("glTF Material Output", "ShaderNodeTree")
        g.interface.new_socket("Occlusion", in_out="INPUT", socket_type="NodeSocketFloat")
        g.interface.new_socket("Thickness", in_out="INPUT", socket_type="NodeSocketFloat")
    return g


_ARRAYS = {}


def array_layer(arr_dir, name, suffix):
    """One surface out of the game's packed ground arrays (`ground_arrays/<kind>_array.png`, layers stacked top to
    bottom, `arrays.json` gives each surface's index), written to the work folder as its own PNG."""
    import OpenImageIO as oiio
    kind = {"": "albedo", "_orm": "orm", "_normal": "normal"}[suffix]
    meta_p = arr_dir / "arrays.json"
    src = arr_dir / f"{kind}_array.png"
    if not meta_p.exists() or not src.exists():
        return None
    meta = json.loads(meta_p.read_text(encoding="utf-8"))
    row = meta["materials"].get(name)
    if row is None:
        return None
    out = WORK / f"ground_{arr_dir.name}" / f"{name}{suffix}.png"
    if not out.exists():
        if (arr_dir, kind) not in _ARRAYS:
            inp = oiio.ImageInput.open(str(src))
            spec = inp.spec()
            _ARRAYS[(arr_dir, kind)] = np.asarray(inp.read_image(0, 0, 0, spec.nchannels, "uint8")).reshape(
                spec.height, spec.width, spec.nchannels)
            inp.close()
        a = _ARRAYS[(arr_dir, kind)]
        w = meta["width"]
        hh = meta["height"]
        crop = np.ascontiguousarray(a[row["index"] * hh:(row["index"] + 1) * hh, :w, :3])
        out.parent.mkdir(parents=True, exist_ok=True)
        o = oiio.ImageOutput.create(str(out))
        o.open(str(out), oiio.ImageSpec(w, hh, 3, "uint8"))
        o.write_image(crop)
        o.close()
    return out


def ground_blend_materials(tex_dir):
    """The game draws a ground material that carries a `showhome_ground_blend` contract with its own shader
    (showhome_ground.rs / showhome_ground.wgsl): the contract's base texture from the packed arrays on the mesh UV,
    tinted, with its ORM and normal; the glTF material itself is plain white. Its RGBA blend masks come from COLOR_0,
    which Wervik's ground does not have. Here: the same base layer from the family's PNGs."""
    n = 0
    for m in bpy.data.materials:
        raw = m.get("showhome_ground_blend")
        if not raw or not m.node_tree:
            continue
        c = json.loads(raw) if isinstance(raw, str) else dict(raw)
        nt = m.node_tree
        P = next((x for x in nt.nodes if x.type == "BSDF_PRINCIPLED"), None)
        if P is None:
            continue

        def img(suffix, cs, _name=c["base_texture"]):
            # TEXTURE STYLE VIBRANT: the family's vibrant copies first (look.ron), else the originals
            td = Path(tex_dir)
            vib = A.textures == "vibrant"
            p = None
            for t in ([td.parent / f"{td.name}_vibrant"] if vib else []) + [td]:
                if (t / f"{_name}{suffix}.png").exists():
                    p = t / f"{_name}{suffix}.png"
                    break
            if p is None:
                for arr in (["ground_arrays_vibrant"] if vib else []) + ["ground_arrays"]:
                    p = array_layer(td.parent / arr, _name, suffix)
                    if p is not None:
                        break
            if p is None:
                return None
            t = nt.nodes.new("ShaderNodeTexImage")
            t.image = bpy.data.images.load(str(p), check_existing=True)
            t.image.colorspace_settings.name = cs
            return t

        b = img("", "sRGB")
        if b is None:
            log("ground texture missing:", c["base_texture"])
            continue
        tint = c.get("base_tint_linear")
        if tint:
            mix = nt.nodes.new("ShaderNodeMix")
            mix.data_type, mix.blend_type = "RGBA", "MULTIPLY"
            mix.inputs[0].default_value = 1.0
            nt.links.new(b.outputs["Color"], mix.inputs[6])
            mix.inputs[7].default_value = (*tint, 1.0)
            nt.links.new(mix.outputs[2], P.inputs["Base Color"])
        else:
            nt.links.new(b.outputs["Color"], P.inputs["Base Color"])
        o = img("_orm", "Non-Color")
        if o is not None:
            sep = nt.nodes.new("ShaderNodeSeparateColor")
            nt.links.new(o.outputs["Color"], sep.inputs[0])
            nt.links.new(sep.outputs[1], P.inputs["Roughness"])
            nt.links.new(sep.outputs[2], P.inputs["Metallic"])
            grp = next((x for x in nt.nodes if x.type == "GROUP" and x.node_tree and
                        x.node_tree.name.startswith("glTF Material Output")), None)
            if grp is None:
                grp = nt.nodes.new("ShaderNodeGroup")
                grp.node_tree = gltf_output_group()
            nt.links.new(sep.outputs[0], grp.inputs["Occlusion"])
        nm = img("_normal", "Non-Color")
        if nm is not None:
            nmap = nt.nodes.new("ShaderNodeNormalMap")
            nt.links.new(nm.outputs["Color"], nmap.inputs["Color"])
            nt.links.new(nmap.outputs["Normal"], P.inputs["Normal"])
        n += 1
    log("ground blend materials:", n)


# Each scene: where the robots stand (x, y; z from the ground), the point each faces, and the shots
# (eye x, y, height above the ground; target x, y, height above the ground; vertical FOV).
SCENES = {
    "showhome": dict(
        title="SHOWHOME v3", open=open_showhome, map="showhome_v3", clip_end=1600.0,
        where="the drive mouth off the front street, just north of the cone and tape line (against the sun)",
        center=(369.9, 672.4),
        robots={"R6": ((371.3, 672.8), (370.6, 679.0)), "C3": ((368.5, 672.1), (369.6, 679.0)),
                "SC2": ((369.9, 671.3), (369.9, 679.0))},
        shots={"street": ((369.8, 678.6, EYE), (369.9, 672.2, 1.15), VFOV),
               "close": ((372.9, 675.6, 1.45), (369.9, 672.1, 0.95), CLOSE_FOV)}),
    "extraction": dict(
        title="EXTRACTION, container park gate", open=open_extraction, map="extraction",
        clip_end=2600.0, where="the approach road outside the container park's gate (cones, boom barrier, guard hut)",
        center=(857.2, 585.0),
        robots={"R6": ((855.8, 584.4), (856.8, 578.0)), "C3": ((858.7, 585.1), (857.6, 578.0)),
                "SC2": ((857.25, 586.2), (857.3, 578.0))},
        shots={"street": ((857.3, 578.3, EYE), (857.3, 585.0, 1.15), VFOV),
               "close": ((853.4, 581.9, 1.45), (857.4, 585.2, 0.95), CLOSE_FOV)}),
    "wervik": dict(
        title="WERVIK (TEST)", open=open_wervik, map="wervik", clip_end=1600.0,
        where="the main street's west end, past the concrete barriers",
        center=(15.6, 40.6),
        robots={"R6": ((16.1, 41.8), (9.0, 41.0)), "C3": ((15.2, 39.6), (9.0, 40.0)),
                "SC2": ((16.8, 40.7), (9.0, 40.7))},
        shots={"street": ((9.2, 40.5, EYE), (15.6, 40.7, 1.15), VFOV),
               "close": ((12.7, 43.1, 1.45), (15.6, 40.7, 0.95), CLOSE_FOV)}),
}


def append_robot(fid, P):
    path = WORK / f"posed_{fid}.blend"
    if not path.exists():
        raise SystemExit(f"{path} missing: run `-- pose {fid}` first")
    with bpy.data.libraries.load(str(path), link=False) as (src, dst):
        dst.collections = [f"POSED_{P}"]
    coll = dst.collections[0]
    bpy.context.scene.collection.children.link(coll)
    place = next(o for o in coll.objects if o.name.startswith(f"PLACE_{P}"))
    return coll, place


# ------------------------------------------------------------------------------------------------ the game's light
def game_light(spec):
    global AMBIENT
    sc = bpy.context.scene
    for o in list(bpy.data.objects):
        if o.type == "LIGHT" and o.data.type == "SUN":
            bpy.data.objects.remove(o, do_unlink=True)
    lit = map_light(spec["map"])
    AMBIENT = lit["ambient"]
    sun = lit["sun"]
    az, el = math.radians(sun["azimuth_deg"]), math.radians(sun["elevation_deg"])
    d = Vector((math.sin(az) * math.cos(el), math.cos(az) * math.cos(el), math.sin(el)))
    ld = bpy.data.lights.new("GameSun", "SUN")
    ld.energy = sun["illuminance"] * EXPOSURE
    ld.color = tuple(sun["linear_rgb"])
    ld.angle = math.radians(0.6)
    so = bpy.data.objects.new("GameSun", ld)
    sc.collection.objects.link(so)
    so.rotation_euler = (-d).to_track_quat("-Z", "Y").to_euler()
    # the world shows the sky to the camera only; it lights nothing (the ambient is in the materials)
    w = bpy.data.worlds.new("GameSky")
    w.use_nodes = True
    nt = w.node_tree
    for n in list(nt.nodes):
        nt.nodes.remove(n)
    out = nt.nodes.new("ShaderNodeOutputWorld")
    lp = nt.nodes.new("ShaderNodeLightPath")
    bg = nt.nodes.new("ShaderNodeBackground")
    bg.inputs["Strength"].default_value = lit["sky"]["brightness"] * EXPOSURE
    te = nt.nodes.new("ShaderNodeTexEnvironment")
    te.image = bpy.data.images.load(str(sky_equirect(lit["sky"]["image"])), check_existing=True)
    nt.links.new(te.outputs["Color"], bg.inputs["Color"])
    black = nt.nodes.new("ShaderNodeBackground")
    black.inputs["Color"].default_value = (0, 0, 0, 1)
    mix = nt.nodes.new("ShaderNodeMixShader")
    nt.links.new(lp.outputs["Is Camera Ray"], mix.inputs[0])
    nt.links.new(black.outputs[0], mix.inputs[1])
    nt.links.new(bg.outputs[0], mix.inputs[2])
    nt.links.new(mix.outputs[0], out.inputs["Surface"])
    try:
        w.cycles.sampling_method = "NONE"
    except Exception:  # noqa: BLE001
        pass
    sc.world = w
    c = sc.cycles
    sc.render.engine = "CYCLES"
    c.device = "CPU"
    c.max_bounces = 1
    c.diffuse_bounces = 0
    c.glossy_bounces = 0
    c.transmission_bounces = 1
    c.volume_bounces = 0
    c.transparent_max_bounces = 24
    c.caustics_reflective = False
    c.caustics_refractive = False
    c.use_denoising = True
    try:
        c.denoiser = "OPENIMAGEDENOISE"
    except Exception:  # noqa: BLE001
        pass
    sc.view_settings.view_transform = "Standard"
    sc.view_settings.look = "None"
    sc.view_settings.exposure = 0.0
    sc.view_settings.gamma = 1.0
    sc.render.film_transparent = False
    return dict(style=lit["style"], map=lit["map"], sun=sun, sun_strength_w_m2=ld.energy, sun_dir_to_sun=list(d),
                ambient_linear=AMBIENT, ambient_srgb=lit["ambient_srgb"], ambient_brightness=lit["ambient_brightness"],
                sky=lit["sky"], sky_strength=lit["sky"]["brightness"] * EXPOSURE, fog=lit["fog"], grade=lit["grade"],
                textures=A.textures)


class NB:
    """Shader node helpers (sockets or constants in)."""

    def __init__(self, nt):
        self.nt = nt

    def new(self, kind, **kw):
        n = self.nt.nodes.new(kind)
        n.location = (-2400, -1200)
        for k, v in kw.items():
            setattr(n, k, v)
        return n

    def put(self, sock, v):
        if isinstance(v, bpy.types.NodeSocket):
            self.nt.links.new(v, sock)
        elif hasattr(sock.default_value, "__len__"):
            v = tuple(v) if hasattr(v, "__len__") else (float(v),) * 3
            n = len(sock.default_value)
            sock.default_value = (v + (1.0,) * n)[:n]
        elif hasattr(v, "__len__"):
            sock.default_value = float(v[0])
        else:
            sock.default_value = v

    def m(self, op, a, b=0.0, c=0.0):
        n = self.new("ShaderNodeMath", operation=op)
        self.put(n.inputs[0], a)
        self.put(n.inputs[1], b)
        self.put(n.inputs[2], c)
        return n.outputs[0]

    def v(self, op, a, b=(0.0, 0.0, 0.0), scale=1.0, value=False):
        n = self.new("ShaderNodeVectorMath", operation=op)
        self.put(n.inputs[0], a)
        self.put(n.inputs[1], b)
        self.put(n.inputs[3], scale)
        return n.outputs[1] if value else n.outputs[0]


GAME_MAT = "_game_ambient"


def game_material(m, aovs):
    """Bevy's ambient term (pbr_ambient.wgsl), added to the material as emission, and the review AOVs."""
    if not m.use_nodes or not m.node_tree or m.get(GAME_MAT):
        return "skip"
    nt = m.node_tree
    try:
        m.cycles.emission_sampling = "NONE"
    except Exception:  # noqa: BLE001
        pass
    outs = [n for n in nt.nodes if n.type == "OUTPUT_MATERIAL" and n.is_active_output] or \
        [n for n in nt.nodes if n.type == "OUTPUT_MATERIAL"]
    if not outs or not outs[0].inputs["Surface"].links:
        return "no output"
    out = outs[0]
    P = out.inputs["Surface"].links[0].from_node
    if P.type != "BSDF_PRINCIPLED":
        return f"surface {P.type}"
    B = NB(nt)

    def src(name):
        i = P.inputs[name]
        return i.links[0].from_socket if i.links else (
            tuple(i.default_value)[:3] if hasattr(i.default_value, "__len__") else float(i.default_value))

    base, metal, rough, alpha = src("Base Color"), src("Metallic"), src("Roughness"), src("Alpha")
    occ = 1.0
    for n in nt.nodes:
        if n.type == "GROUP" and n.node_tree and n.node_tree.name.startswith(("glTF Material Output", "glTF Settings")):
            s = n.inputs.get("Occlusion")
            if s is not None and s.links:
                occ = s.links[0].from_socket
    tw = TWEAK if re.match(r"M_(R6|C3|SC2)$", re.sub(r"\.\d{3}$", "", m.name)) else {}
    if tw:
        # a what-if on the robot body only: value / saturation on the base colour (HSV), a roughness floor, a
        # metallic cap, the occlusion remapped a + b * ao, the emissive strength
        hsv = B.new("ShaderNodeHueSaturation")
        hsv.inputs["Hue"].default_value = 0.5
        hsv.inputs["Saturation"].default_value = tw.get("sat", 1.0)
        hsv.inputs["Value"].default_value = tw.get("value", 1.0)
        hsv.inputs["Fac"].default_value = 1.0
        B.put(hsv.inputs["Color"], base)
        base = hsv.outputs[0]
        nt.links.new(base, P.inputs["Base Color"])
        if "rough_min" in tw:
            rough = B.m("MAXIMUM", rough, tw["rough_min"])
            nt.links.new(rough, P.inputs["Roughness"])
        if "metal_max" in tw:
            metal = B.m("MINIMUM", metal, tw["metal_max"])
            nt.links.new(metal, P.inputs["Metallic"])
        if "occ" in tw:
            occ = B.m("MULTIPLY_ADD", occ, tw["occ"][1], tw["occ"][0])
        if "emit" in tw:
            P.inputs["Emission Strength"].default_value = tw["emit"]
    geo = B.new("ShaderNodeNewGeometry")
    ndv = B.m("MAXIMUM", B.v("DOT_PRODUCT", geo.outputs["Normal"], geo.outputs["Incoming"], value=True), 1e-4)
    rx = B.m("SUBTRACT", 1.0, rough)
    ry = B.m("MULTIPLY_ADD", rough, -0.0275, 0.0425)
    rz = B.m("MULTIPLY_ADD", rough, -0.572, 1.04)
    rw = B.m("MULTIPLY_ADD", rough, 0.022, -0.04)
    e = B.m("POWER", 2.0, B.m("MULTIPLY", ndv, -9.28))
    a004 = B.m("MULTIPLY_ADD", B.m("MINIMUM", B.m("MULTIPLY", rx, rx), e), rx, ry)
    fa = B.m("MAXIMUM", B.m("MULTIPLY_ADD", a004, -1.04, rz), 5e-5)
    fb = B.m("MAXIMUM", B.m("MULTIPLY_ADD", a004, 1.04, rw), 5e-5)
    f0 = B.v("ADD", (0.04, 0.04, 0.04), B.v("SCALE", B.v("SUBTRACT", base, (0.04, 0.04, 0.04)), scale=metal))
    spec = B.v("ADD", B.v("SCALE", f0, scale=fa), fb)
    so = B.m("MINIMUM", B.v("DOT_PRODUCT", f0, (16.5, 16.5, 16.5), value=True), 1.0)
    spec = B.v("SCALE", spec, scale=so)
    diff = B.v("SCALE", base, scale=B.m("MULTIPLY", B.m("SUBTRACT", 1.0, metal), F_AB_DIFFUSE))
    amb = B.v("ADD", B.v("ADD", diff, spec), (5e-5, 5e-5, 5e-5))
    amb = B.v("MULTIPLY", amb, AMBIENT)
    amb = B.v("SCALE", amb, scale=B.m("MULTIPLY", occ, alpha))
    em = B.new("ShaderNodeEmission")
    em.inputs["Strength"].default_value = 1.0
    B.put(em.inputs["Color"], amb)
    add = B.new("ShaderNodeAddShader")
    nt.links.new(P.outputs[0], add.inputs[0])
    nt.links.new(em.outputs[0], add.inputs[1])
    nt.links.new(add.outputs[0], out.inputs["Surface"])
    # review AOVs
    def aov(name, sock_or_val, color):
        n = B.new("ShaderNodeOutputAOV")
        n.aov_name = name
        B.put(n.inputs["Color" if color else "Value"], sock_or_val)

    aov("base", base, True)
    aov("occ", occ, False)
    aov("rough", rough, False)
    aov("metal", metal, False)
    ec, es = src("Emission Color"), src("Emission Strength")
    aov("emit", B.m("MULTIPLY", B.v("DOT_PRODUCT", ec, (0.2126, 0.7152, 0.0722), value=True), es), False)
    aov("pos", geo.outputs["Position"], True)
    tex = None
    stack = [P.inputs["Base Color"]]
    seen = set()
    while stack and tex is None:
        s = stack.pop(0)
        for l in s.links:
            fn = l.from_node
            if fn.name in seen:
                continue
            seen.add(fn.name)
            if fn.type == "TEX_IMAGE" and fn.image is not None and fn.image.size[0] > 0:
                tex = fn
                break
            stack.extend(fn.inputs)
    if tex is not None:
        w, h = tex.image.size
        vec = tex.inputs["Vector"].links[0].from_socket if tex.inputs["Vector"].links else \
            B.new("ShaderNodeUVMap").outputs[0]
        uvt = B.v("ADD", B.v("MULTIPLY", vec, (float(w), float(h), 0.0)), (0.0, 0.0, 1.0))
        aov("uvt", uvt, True)
    m[GAME_MAT] = 1
    return "ok"


def game_materials():
    sc = bpy.context.scene
    vl = bpy.context.view_layer
    names = {a.name for a in vl.aovs}
    for name, kind in (("base", "COLOR"), ("occ", "VALUE"), ("rough", "VALUE"), ("metal", "VALUE"), ("emit", "VALUE"),
                       ("pos", "COLOR"), ("uvt", "COLOR")):
        if name not in names:
            a = vl.aovs.add()
            a.name = name
            a.type = kind
    vl.use_pass_z = True
    vl.use_pass_object_index = True
    vl.use_pass_diffuse_color = True
    vl.use_pass_diffuse_direct = True
    used = set()
    for o in sc.objects:
        if o.type == "MESH":
            for s in o.material_slots:
                if s.material:
                    used.add(s.material)
    for c in bpy.data.collections:     # instanced (excluded) libraries
        for o in c.all_objects:
            if o.type == "MESH":
                for s in o.material_slots:
                    if s.material:
                        used.add(s.material)
    tally = {}
    for m in used:
        r = game_material(m, None)
        tally[r] = tally.get(r, 0) + 1
        if r not in ("ok", "skip"):
            log("material left as is:", m.name, r)
    log("materials:", tally)
    missing = [im.name for im in bpy.data.images if im.source == "FILE" and not im.packed_file
               and not os.path.exists(bpy.path.abspath(im.filepath))]
    if missing:
        log("images missing:", missing[:10])
    return tally


# ------------------------------------------------------------------------------------------------ render + finish
def set_output(sc, path, res):
    sc.render.resolution_x, sc.render.resolution_y = res
    sc.render.resolution_percentage = 100
    st = sc.render.image_settings
    try:
        st.media_type = "MULTI_LAYER_IMAGE"
    except Exception:  # noqa: BLE001
        pass
    try:
        st.file_format = "OPEN_EXR_MULTILAYER"
    except Exception:  # noqa: BLE001
        st.file_format = "OPEN_EXR"
    st.color_depth = "32"
    st.exr_codec = "ZIP"
    sc.render.filepath = str(path)


def camera(spec, eye, target, fov):
    sc = bpy.context.scene
    cd = bpy.data.cameras.get("_GameView") or bpy.data.cameras.new("_GameView")
    cam = bpy.data.objects.get("_GameView") or bpy.data.objects.new("_GameView", cd)
    if not cam.users_collection:
        sc.collection.objects.link(cam)
    cd.sensor_fit = "VERTICAL"
    cd.angle_y = math.radians(fov)
    cd.clip_start = 0.05
    cd.clip_end = spec["clip_end"]
    cam.location = eye
    cam.rotation_euler = (Vector(target) - Vector(eye)).to_track_quat("-Z", "Y").to_euler()
    sc.camera = cam
    return cam


def finish(exr, fog, lut, fov, grade=None):
    names, data = read_exr(exr)
    hdr = channels(names, data, "Combined", "RGB").astype(np.float32)
    z = channels(names, data, "Depth", "Z")
    if z is None:
        z = channels(names, data, "Depth", "V")
    sky = z > 1e7
    # Bevy's linear distance fog on geometry (the skybox is not fogged); the depth pass is planar: to the ray length
    h, w = z.shape
    ty = math.tan(math.radians(fov) / 2)
    tx = ty * w / h
    xs = (np.arange(w) + 0.5) / w * 2 - 1
    ys = (np.arange(h) + 0.5) / h * 2 - 1
    ray = np.sqrt(1 + (xs[None, :] * tx) ** 2 + (ys[:, None] * ty) ** 2)
    dist = np.where(sky, 0.0, z * ray)
    f = np.clip((dist - fog["start_m"]) / (fog["end_m"] - fog["start_m"]), 0, 1)[..., None] * (~sky)[..., None]
    fog_lin = (srgb_to_lin(fog["srgb"]) * fog.get("intensity", 1.0)).astype(np.float32)
    hdr = hdr * (1 - f) + fog_lin * f
    hdr = bloom(hdr, (grade or {}).get("bloom", 1.0))
    mapped = tonemap(hdr, lut)
    # the grade's post saturation (Bevy: after the tonemapper, about the luminance, in linear)
    ps = (grade or {}).get("post_saturation", 1.0)
    if ps != 1.0:
        lum = luminance(mapped)[..., None]
        mapped = np.clip(lum + (mapped - lum) * ps, 0.0, None)
    disp = lin_to_srgb(mapped)
    return disp, hdr, names, data, sky, dist


# ------------------------------------------------------------------------------------------------ measuring
def luminance(lin):
    return lin @ np.array([0.2126, 0.7152, 0.0722], dtype=np.float32)


def lab(disp):
    lin = srgb_to_lin(disp)
    M = np.array([[0.4124, 0.3576, 0.1805], [0.2126, 0.7152, 0.0722], [0.0193, 0.1192, 0.9505]])
    xyz = lin @ M.T / np.array([0.95047, 1.0, 1.08883])
    fx = np.where(xyz > 0.008856, np.cbrt(xyz), 7.787 * xyz + 16 / 116)
    L = 116 * fx[..., 1] - 16
    a = 500 * (fx[..., 0] - fx[..., 1])
    b = 200 * (fx[..., 1] - fx[..., 2])
    return L, np.hypot(a, b)


def erode(mask, r):
    m = mask.copy()
    for _ in range(r):
        m[1:, :] &= m[:-1, :]
        m[:-1, :] &= m[1:, :]
        m[:, 1:] &= m[:, :-1]
        m[:, :-1] &= m[:, 1:]
    return m


def texel_density(uvt, pos, idx, region):
    """Texels per metre as rendered: |d(uv x texture size)| / |d(world position)| between neighbouring pixels of the
    same object (median)."""
    out = []
    flag = uvt[..., 2] > 0.5
    for ax in (0, 1):
        n = uvt.shape[ax]
        a, b = np.take(uvt, np.arange(n - 1), ax), np.take(uvt, np.arange(1, n), ax)
        pa, pb = np.take(pos, np.arange(n - 1), ax), np.take(pos, np.arange(1, n), ax)
        duv = np.linalg.norm(b[..., :2] - a[..., :2], axis=-1)
        dp = np.linalg.norm(pb - pa, axis=-1)
        ia, ib = np.take(idx, np.arange(n - 1), ax), np.take(idx, np.arange(1, n), ax)
        ra, rb = np.take(region & flag, np.arange(n - 1), ax), np.take(region & flag, np.arange(1, n), ax)
        ok = ra & rb & (ia == ib) & (dp > 1e-5)
        r = np.where(ok, duv / np.maximum(dp, 1e-9), np.nan)
        # a UV seam or a depth step is an isolated jump: keep a step only when the next step agrees within 25 %
        r0, r1 = np.take(r, np.arange(n - 2), ax), np.take(r, np.arange(1, n - 1), ax)
        good = np.isfinite(r0) & np.isfinite(r1) & (np.abs(r0 - r1) < 0.25 * np.maximum(r0, 1e-9)) & (r0 > 1)
        out.append(r0[good])
    r = np.concatenate(out) if out else np.array([])
    return float(np.median(r)) if r.size > 50 else None


def stats(mask, disp, hdr, L, C, ch):
    n = int(mask.sum())
    if n < 30:
        return dict(pixels=n)
    rgb = disp[mask]
    mx, mn = rgb.max(1), rgb.min(1)
    sat = np.where(mx > 1e-4, (mx - mn) / np.maximum(mx, 1e-4), 0)
    Lm = L[mask]
    # the AOV numbers (albedo, roughness, metallic, occlusion, emissive) only where the ray met one surface
    single = ch.get("single")
    am = mask & single if single is not None else mask
    base = ch["base"][am] if ch.get("base") is not None and am.sum() > 30 else None
    hp = np.abs(L - gauss(L[..., None].astype(np.float32), 1.5)[..., 0])
    gy, gx = np.gradient(L)
    grad = np.hypot(gx, gy)
    inner = erode(mask, 3)
    d = dict(
        pixels=n,
        display_saturation_mean=float(sat.mean()), display_value_mean=float(mx.mean()),
        L_mean=float(Lm.mean()), L_std=float(Lm.std()), L_p5=float(np.percentile(Lm, 5)),
        L_p95=float(np.percentile(Lm, 95)), chroma_mean=float(C[mask].mean()),
        highlight_share=float((mx > 0.95).mean()),
        detail_highpass_L=float(hp[inner].mean()) if inner.sum() > 30 else None,
        detail_gradient_L=float(grad[inner].mean()) if inner.sum() > 30 else None,
        hdr_luminance_mean=float(luminance(hdr[mask]).mean()),
    )
    inner6 = erode(mask, 6) & (single if single is not None else True)
    if base is not None and inner6.sum() > 30:
        # painted edge highlights and other thin light lines in the albedo: the positive part of a 2 px high-pass of
        # the albedo's luminance, over its mean (dimensionless; 6 px inside the silhouette)
        al = luminance(np.clip(ch["base"][..., :3], 0, 1)).astype(np.float32)
        lift = np.maximum(al - gauss(al[..., None], 2.0)[..., 0], 0)
        d["albedo_edge_contrast"] = float(lift[inner6].mean() / max(al[inner6].mean(), 1e-4))
    if base is not None:
        b = lin_to_srgb(np.clip(base[:, :3], 0, 1))
        bm, bn = b.max(1), b.min(1)
        d["albedo_saturation_mean"] = float(np.where(bm > 1e-4, (bm - bn) / np.maximum(bm, 1e-4), 0).mean())
        d["albedo_value_mean"] = float(bm.mean())
        d["albedo_linear_luminance_mean"] = float(luminance(np.clip(base[:, :3], 0, 1)).mean())
    for k in ("rough", "metal"):
        if ch.get(k) is not None:
            v = np.clip(ch[k][am], 0.0, 1.0)      # as the renderers clamp them
            d[f"{k}_mean"] = float(v.mean())
            d[f"{k}_p10"] = float(np.percentile(v, 10))
            d[f"{k}_p50"] = float(np.percentile(v, 50))
    if ch.get("occ") is not None:
        d["occlusion_mean"] = float(ch["occ"][am].mean())
        d["aov_layered_share"] = float(1.0 - am.sum() / max(mask.sum(), 1))
    if ch.get("sunlit") is not None:
        lit = ch["sunlit"] & mask
        d["sunlit_share"] = float(lit.sum() / max(mask.sum(), 1))
        for tag, mm in (("sun", lit), ("shade", ~ch["sunlit"] & mask)):
            if mm.sum() > 30:
                rgb2 = disp[mm]
                mx2, mn2 = rgb2.max(1), rgb2.min(1)
                d[f"L_mean_{tag}"] = float(L[mm].mean())
                d[f"display_saturation_{tag}"] = float(
                    np.where(mx2 > 1e-4, (mx2 - mn2) / np.maximum(mx2, 1e-4), 0).mean())
    if ch.get("emit") is not None:
        e = ch["emit"][am]
        lit = e > 0.05
        d["emissive_share"] = float(lit.mean())
        if lit.sum() > 3:
            d["emissive_strength_luminance_p95"] = float(np.percentile(e[lit], 95))
            d["emissive_hdr_luminance_p95"] = float(np.percentile(luminance(hdr[am][lit]), 95))
    return d


def measure(disp, hdr, names, data, sky, dist):
    idx = np.rint(channels(names, data, "Object Index", "X")).astype(np.int32)
    ch = {k: channels(names, data, k, "RGB") for k in ("base", "pos", "uvt")}
    for k in ("rough", "metal", "emit", "occ"):
        ch[k] = channels(names, data, k, "X")
        if ch[k] is None:
            ch[k] = channels(names, data, k, "V")
    L, C = lab(disp)
    # Cycles adds up the AOVs of every surface a camera ray passes (alpha-clipped cards, fences, glass): an occlusion
    # over 1 marks such a layered pixel (an unoccluded opaque surface writes exactly 1)
    if ch["occ"] is not None:
        ch["single"] = ch["occ"] <= 1.01
    # sunlit: the sun's direct diffuse over the albedo (irradiance / pi; full sun on a level face is ~2.3)
    dcol = channels(names, data, "Diffuse Color", "RGB")
    ddir = channels(names, data, "Diffuse Direct", "RGB")
    if dcol is not None and ddir is not None:
        sun = luminance(ddir) / np.maximum(luminance(dcol), 1e-4)
        ch["sunlit"] = (sun > 0.5) & (luminance(dcol) > 1e-3)
    robots = {P: erode(idx == INDEX[P], 1) for _, P in ROBOTS}
    guns = erode(np.isin(idx, [INDEX[f"{P}_gun"] for _, P in ROBOTS]), 1)
    anyr = (idx >= 1) & (idx <= 6)
    ys, xs = np.nonzero(anyr)
    h, w = idx.shape
    world = (idx == 0) & ~sky
    near = np.zeros_like(world)
    if len(xs):
        x0, x1, y0, y1 = xs.min(), xs.max(), ys.min(), ys.max()
        bw, bh = x1 - x0, y1 - y0
        near[max(0, int(y0 - 0.3 * bh)):min(h, int(y1 + 0.3 * bh)),
             max(0, int(x0 - 0.6 * bw)):min(w, int(x1 + 0.6 * bw))] = True
    near &= world
    res = {}
    # the ground: the world below 0.3 m above the robots' feet, near them (the road or yard they stand on)
    pos = ch.get("pos")
    ground = near & (pos[..., 2] < GROUND_Z + 0.3) if pos is not None and GROUND_Z is not None else near
    for name, mask in ([(P, robots[P]) for _, P in ROBOTS] + [("gun", guns), ("world_near", erode(near, 1)),
                       ("ground_near", erode(ground, 1)), ("world_all", erode(world, 1))]):
        s = stats(mask, disp, hdr, L, C, ch)
        if ch["uvt"] is not None and ch["pos"] is not None:
            s["texel_density_px_per_m"] = texel_density(ch["uvt"], ch["pos"], idx,
                                                        mask & ch["single"] if "single" in ch else mask)
        if name.startswith("world"):
            s["distance_median_m"] = float(np.median(dist[mask])) if mask.sum() else None
        res[name] = s
    if len(xs):
        res["robot_screen_height_share"] = float((ys.max() - ys.min()) / h)
    res["sky_share"] = float(sky.mean())
    return res


GROUND_Z = None


def stage_scene(name):
    global GROUND_Z
    spec = SCENES[name]
    t0 = time.time()
    spec["open"]()
    texture_style()
    log(name, "scene open in", round(time.time() - t0), "s;", len(bpy.context.scene.objects), "objects")
    sc = bpy.context.scene
    for o in sc.objects:
        o.pass_index = 0
    placed = {}
    zs = []
    for fid, P in ROBOTS:
        (x, y), face = spec["robots"][P]
        z = ground_z(x, y)
        zs.append(z)
        coll, place = append_robot(fid, P)
        d = Vector((face[0] - x, face[1] - y, 0)).normalized()
        yaw = math.atan2(d.x, -d.y)
        place.matrix_world = Matrix.Translation((x, y, z)) @ Matrix.Rotation(yaw, 4, "Z")
        for o in coll.objects:
            if o.type == "MESH":
                o.pass_index = INDEX[f"{P}_gun"] if "_GUN_" in o.name else INDEX[P]
        placed[P] = dict(x=x, y=y, z=round(z, 3), yaw_deg=round(math.degrees(yaw), 1), faces=list(face))
        log("placed", P, placed[P])
    GROUND_Z = float(np.median(zs))
    light = game_light(spec)
    tally = game_materials()
    fog = light["fog"]
    lut = tony_lut()
    res = (640, 360) if A.preview else tuple(int(v) for v in A.res.split("x"))
    sc.cycles.samples = 8 if A.preview else A.samples
    sc.cycles.use_adaptive_sampling = True
    WORK.mkdir(parents=True, exist_ok=True)
    for shot in A.shots.split(","):
        eye, tgt, fov = spec["shots"][shot]
        ez = ground_z(eye[0], eye[1]) + eye[2]
        tz = ground_z(tgt[0], tgt[1]) + tgt[2]
        camera(spec, (eye[0], eye[1], ez), (tgt[0], tgt[1], tz), fov)
        tag = ("_preview" if A.preview else "") + ("_tweak" if TWEAK else "") + (f"_{A.variant}" if A.variant else "")
        exr = WORK / f"{name}_{shot}{tag}.exr"
        set_output(sc, exr, res)
        t = time.time()
        bpy.ops.render.render(write_still=True)
        took = time.time() - t
        log(name, shot, "rendered in", round(took), "s")
        disp, hdr, names, data, sky, dist = finish(exr, fog, lut, fov, light["grade"])
        if A.preview:
            write_jpeg(disp, WORK / f"{name}_{shot}{tag}.jpg")
            continue
        out = write_jpeg(disp, (WORK / f"{name}_{shot}{tag}.jpg") if TWEAK or A.variant else
                         (OUT / f"in_world_{name}_{shot}.jpg"))
        m = measure(disp, hdr, names, data, sky, dist)
        m.update(scene=name, shot=shot, title=spec["title"], where=spec["where"], robots=placed, variant=A.variant,
                 eye=[eye[0], eye[1], round(ez, 3)], target=[tgt[0], tgt[1], round(tz, 3)], vfov_deg=round(fov, 2),
                 light=light, fog=fog, materials=tally, render_s=round(took), samples=sc.cycles.samples,
                 resolution=list(res), tweak=TWEAK or None, exr=exr.name,
                 channels=names if shot == A.shots.split(",")[0] else None)
        (WORK / f"{name}_{shot}{tag}.json").write_text(json.dumps(m, indent=1), encoding="utf-8")
        log("wrote", out)


def stage_remeasure():
    """The measurements again from the saved EXRs (no render): `remeasure` after changing `measure`."""
    lut = tony_lut()
    for jp in sorted(WORK.glob("*_*.json")):
        if jp.name.startswith(("robot_", "_")):
            continue
        meta = json.loads(jp.read_text(encoding="utf-8"))
        exr = WORK / meta.get("exr", f"{meta['scene']}_{meta['shot']}.exr")
        if not exr.exists():
            continue
        disp, hdr, names, data, sky, dist = finish(exr, meta["fog"], lut, meta["vfov_deg"],
                                                   (meta.get("light") or {}).get("grade"))
        m = measure(disp, hdr, names, data, sky, dist)
        meta.update(m)
        jp.write_text(json.dumps(meta, indent=1), encoding="utf-8")
        log("remeasured", jp.name)


# ------------------------------------------------------------------------------------------------ the sheet
BG = (0.13, 0.135, 0.15)


def label(text, w, h, size=0.5):
    """White text on the sheet's ground, `w` x `h` px (rows top-down)."""
    sc = bpy.data.scenes.get("_Label") or bpy.data.scenes.new("_Label")
    for o in list(sc.collection.objects):
        bpy.data.objects.remove(o, do_unlink=True)
    cu = bpy.data.curves.new("_lbl", "FONT")
    cu.body = text
    cu.align_x, cu.align_y = "LEFT", "CENTER"
    width = 10.0
    height = width * h / w
    cu.size = height * size
    ob = bpy.data.objects.new("_lbl", cu)
    ob.location = (-width / 2 + height * 0.3, 0, 0)
    sc.collection.objects.link(ob)
    m = bpy.data.materials.get("_LabelMat") or bpy.data.materials.new("_LabelMat")
    m.use_nodes = True
    nt = m.node_tree
    for n in list(nt.nodes):
        nt.nodes.remove(n)
    em = nt.nodes.new("ShaderNodeEmission")
    em.inputs[0].default_value = (1, 1, 1, 1)
    out = nt.nodes.new("ShaderNodeOutputMaterial")
    nt.links.new(em.outputs[0], out.inputs[0])
    cu.materials.append(m)
    cd = bpy.data.cameras.get("_LblCam") or bpy.data.cameras.new("_LblCam")
    cd.type = "ORTHO"
    cd.ortho_scale = width
    cam = bpy.data.objects.get("_LblCam") or bpy.data.objects.new("_LblCam", cd)
    if cam.name not in sc.collection.objects:
        sc.collection.objects.link(cam)
    cam.location = (0, 0, 5)
    sc.camera = cam
    sc.render.engine = "CYCLES"
    sc.cycles.samples = 4
    sc.cycles.device = "CPU"
    sc.render.resolution_x, sc.render.resolution_y = w, h
    sc.render.resolution_percentage = 100
    sc.render.film_transparent = True
    sc.render.image_settings.file_format = "PNG"
    sc.render.image_settings.color_mode = "RGBA"
    sc.view_settings.view_transform = "Standard"
    path = WORK / "_label.png"
    sc.render.filepath = str(path)
    bpy.ops.render.render(write_still=True, scene=sc.name)
    px = read_image(path)
    a = px[..., 3:4]
    return px[..., :3] * a + np.array(BG, dtype=np.float32) * (1 - a)


def shrink(px, k):
    h, w = px.shape[0] // k * k, px.shape[1] // k * k
    return px[:h, :w].reshape(h // k, k, w // k, k, -1).mean((1, 3))


def stage_sheet():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    rows = []
    tw = 800
    summary = {}
    for name in ("showhome", "extraction", "wervik"):
        tiles = []
        for shot in ("street", "close"):
            p = OUT / f"in_world_{name}_{shot}.jpg"
            jp = WORK / f"{name}_{shot}.json"
            if not p.exists():
                continue
            px = read_image(p)[..., :3]
            px = shrink(px, max(1, px.shape[1] // tw))
            meta = json.loads(jp.read_text(encoding="utf-8")) if jp.exists() else {}
            summary[f"{name}_{shot}"] = meta
            what = ("player view, eye 1.6 m, vFOV 70.5" if shot == "street" else "close-up, 50 deg lens")
            cap = f"{SCENES[name]['title']}  |  {what}  |  R6, SC2 behind between, C3"
            tiles.append(np.concatenate([label(cap, px.shape[1], 34, 0.42), px], 0))
        if tiles:
            rows.append(np.concatenate(tiles, 1))
    width = max(r.shape[1] for r in rows)
    style = f"LIGHTING {A.lighting.upper()}, TEXTURES {A.textures.upper()}"
    head = label(f"R6 (REARVIEW) and C3 (WORKFRAME) with the Mako, SC2 (SCRAP CLAW) with the Mastiff, in the game's "
                 f"maps: {style} (lighting.ron sun, sky light, fog, grade), Tony McMapface", width, 44, 0.42)
    sheet = np.concatenate([head] + rows, 0)
    write_jpeg(sheet, OUT / "_in_world.jpg", 90)
    for fid, _ in ROBOTS:
        p = WORK / f"robot_{fid}_maps.json"
        if p.exists():
            summary[f"robot_{fid}_maps"] = json.loads(p.read_text(encoding="utf-8"))
    # the --tweak what-ifs, each beside the shot as built
    pairs = []
    for name in ("showhome", "extraction", "wervik"):
        for shot in ("street", "close"):
            a, b = OUT / f"in_world_{name}_{shot}.jpg", WORK / f"{name}_{shot}_tweak.jpg"
            jp = WORK / f"{name}_{shot}_tweak.json"
            if not (a.exists() and b.exists()):
                continue
            meta = json.loads(jp.read_text(encoding="utf-8")) if jp.exists() else {}
            summary[f"{name}_{shot}_tweak"] = meta
            tw_txt = ", ".join(f"{k} {v}" for k, v in (meta.get("tweak") or {}).items())
            tiles = []
            for p, cap in ((a, f"{SCENES[name]['title']} {shot}: as built"),
                           (b, f"what-if on the robot bodies: {tw_txt}")):
                px = read_image(p)[..., :3]
                px = shrink(px, max(1, px.shape[1] // tw))
                tiles.append(np.concatenate([label(cap, px.shape[1], 34, 0.42), px], 0))
            pairs.append(np.concatenate(tiles, 1))
    if pairs:
        write_jpeg(np.concatenate(pairs, 0), OUT / "_in_world_tweak.jpg", 90)
        log("tweak sheet", OUT / "_in_world_tweak.jpg")
    if A.compare:
        compare_sheet(A.compare, tw, summary)
    (WORK / "_measure.json").write_text(json.dumps(summary, indent=1), encoding="utf-8")
    log("sheet", OUT / "_in_world.jpg")


def lightness_line(meta):
    """The robots' and the ground's mean lightness (CIE L*, display) in a shot: a robot must stay readable, and darker
    than the ground it stands on."""
    if not meta:
        return ""
    parts = []
    for k in [P for _, P in ROBOTS] + ["ground_near"]:
        v = (meta.get(k) or {}).get("L_mean")
        if v is not None:
            parts.append(f"{'ground' if k == 'ground_near' else k} L* {v:.0f}")
    return "   ".join(parts)


def compare_sheet(variant, tw, summary):
    """`_in_world_<variant>.jpg`: each shot's `--variant` render (left) beside the one as built now (right), with the
    lightness of the robots and the ground under each."""
    pairs = []
    for name in ("showhome", "extraction", "wervik"):
        for shot in ("street", "close"):
            a, b = WORK / f"{name}_{shot}_{variant}.jpg", OUT / f"in_world_{name}_{shot}.jpg"
            ja, jb = WORK / f"{name}_{shot}_{variant}.json", WORK / f"{name}_{shot}.json"
            if not (a.exists() and b.exists()):
                continue
            tiles = []
            for p, jp, cap in ((a, ja, f"{SCENES[name]['title']} {shot}: {variant}"), (b, jb, "now")):
                meta = json.loads(jp.read_text(encoding="utf-8")) if jp.exists() else {}
                summary[jp.stem] = meta
                px = read_image(p)[..., :3]
                px = shrink(px, max(1, px.shape[1] // tw))
                tiles.append(np.concatenate([label(cap, px.shape[1], 34, 0.42), px,
                                             label(lightness_line(meta), px.shape[1], 30, 0.38)], 0))
            pairs.append(np.concatenate(tiles, 1))
    if pairs:
        out = OUT / f"_in_world_{variant}.jpg"
        write_jpeg(np.concatenate(pairs, 0), out, 90)
        log("compare sheet", out)


if A.mode == "pose":
    stage_pose(A.name.lower())
elif A.mode == "scene":
    stage_scene(A.name.lower())
elif A.mode == "remeasure":
    stage_remeasure()
elif A.mode == "sheet":
    stage_sheet()
elif A.mode == "all":
    for fid, _ in ROBOTS:
        stage_pose(fid)
    for name in SCENES:
        stage_scene(name)
    stage_sheet()
