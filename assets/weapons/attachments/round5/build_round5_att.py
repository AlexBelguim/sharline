"""Round-5 shared attachments (design/systems/ROUND5_GUNS.md "Attachment families" + "Sidearms").

Run:
  "C:/Program Files/Blender Foundation/Blender 5.2/blender.exe" -b --factory-startup --python-exit-code 1 \
      -P build_round5_att.py -- [--no-export] [--render] [--only id,id]
Outputs: <group>/ATT_<id>.glb/.fbx, round5_att.blend, catalog.json, tri_counts.json, textures/; game copies in
game/assets/models/weapons/<group>/ (muzzle, stocks, tactical, optics).

Every part is modelled in mount space (art/WEAPON_MODULAR_SPEC.md): origin = its mount, forward -Y, up +Z.
  muzzle devices: origin = the barrel's end face on the bore axis (the gun's _SOCKET_Muzzle); the device runs -Y;
                  child ATT_<id>_SOCKET_Muzzle = the new exit (flash / tracer origin), extras length_m.
  tube stocks:    origin = the receiver-extension tube's rear end (the gun's _SOCKET_Stock); the stock's channel
                  takes R.TUBE_R and reaches TUBE_FRONT forward of the origin.
  rail grips:     origin = the clamp's contact on the rail's bottom face; hangs -Z; child _SOCKET_LeftHand.
  optics:         origin = the clamp's contact on the rail top face (pistol dot: the slide's optic plate);
                  child _SOCKET_ADS (extras eye_relief_m), lens / glass / reticle nodes.
Tiers read at a glance: T1 = stamped dark parkerised steel, plain shapes, pressed ribs; T2 = clean cerakote / bone
polymer, generous chamfers; T3 = chunky machined bright metal with pockets and one violet anodised accent (the
halo's T3 colour).
"""
import json
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "..", "round5"))
import r5lib as R  # noqa: E402
from r5lib import L, bc, bpy  # noqa: E402

TEXOUT = os.path.join(HERE, "textures")
bc.reset_scene()
M = R.Mats("ATT", TEXOUT)
ONLY = set(R.FLAG["--only"].split(",")) if isinstance(R.FLAG.get("--only"), str) else None
PARTS = {}      # id -> (group, main object, meta)


def log(*a):
    print("[r5att]", *a, flush=True)


def part(pid, group, meta=None):
    col = bc.collection("ATT_" + pid)
    return col


def register(pid, group, main, meta):
    main["attachment_id"] = pid
    PARTS[pid] = (group, main, meta)


def socket(name, loc, par, col, extras=None):
    e = R.empty(name, loc, col, 0.01)
    for k, v in (extras or {}).items():
        e[k] = v
    R.parent(e, par)
    return e


# ================================================================================================= muzzle
def ring_band(name, r, y0, y1, mat, steps=24):
    return R.lathe(name, [(0, 0), (r, 0), (r, abs(y1 - y0)), (0, abs(y1 - y0))], y0, -1, steps=steps, mat=mat)


def suppressor(pid, r, length, shape="round", cal_r=0.005, hw=None, zr=None):
    """Graphite can with a gunmetal mount collar and front cap; round = 16-gon with flats, flat = rounded box."""
    col = part(pid, "muzzle")
    collar_r = min(r * 0.70, 0.0140)
    coll = R.lathe("_coll", [(0, 0), (collar_r - 0.0008, 0), (collar_r, 0.0008), (collar_r, 0.012),
                             (r * 0.92, 0.016), (0, 0.016)], 0.0, -1, steps=24, mat=M("gunmetal"))
    y0, y1 = -0.014, -(length - 0.014)
    if shape == "round":
        sec = R.poly_n(r, 12)
        body = R.S(f"ATT_{pid}", sec, y1, y0, M("graphite"), col)
    else:
        body = R.S(f"ATT_{pid}", R.rrect(hw, (zr[1] - zr[0]) / 2, 0.008, cy=(zr[1] + zr[0]) / 2, segs=4),
                   y1, y0, M("graphite"), col)
    # two recessed bands + a long flat on each side
    cuts = []
    for yb in (y0 - 0.020, y1 + 0.020):
        cuts.append(R.ring_y("_band", r * 1.3 if shape == "round" else hw * 1.6, (r if shape == "round" else
                                                                                    min(hw, abs(zr[0]))) - 0.0011,
                             yb - 0.0025, yb + 0.0025, segs=24, mat=M("dark")))
    L.boolean(body, cuts)
    cap_r = r * 0.96 if shape == "round" else min(hw, abs(zr[0])) * 0.96
    cap = R.lathe("_cap", [(0, 0), (cap_r, 0), (cap_r, 0.009), (cap_r - 0.003, 0.014), (0, 0.014)], y1 + 0.001, -1,
                  steps=24, mat=M("gunmetal"))
    if shape != "round":
        cap = R.S("_cap", R.rrect(hw - 0.0004, (zr[1] - zr[0]) / 2 - 0.0004, 0.0075, cy=(zr[1] + zr[0]) / 2,
                                  segs=4), y1 - 0.013, y1 + 0.001, M("gunmetal"))
        L.boolean(cap, R.S("_ch", [(-0.05, zr[1] - 0.003), (0.05, zr[1] - 0.003), (0.05, 0.05), (-0.05, 0.05)],
                           y1 - 0.02, y1 - 0.009, M("gunmetal")))
    body = R.union([body, coll, cap], f"ATT_{pid}")
    L.boolean(body, R.cyl_y("_exit", cal_r, -length - 0.01, -length + 0.008, segs=16, mat=M("dark")))
    L.boolean(body, R.cyl_y("_entry", collar_r - 0.004, -0.004, 0.004, segs=16, mat=M("dark")))
    R.finish(body, bevel=0.0010, segs=1, angle=30, smooth_angle=34)
    R.to_col(body, col)
    s = socket(f"ATT_{pid}_SOCKET_Muzzle", (0, -length, 0), body, col)
    body["length_m"] = round(length, 4)
    body["kind"] = "suppressor"
    register(pid, "muzzle", body, dict(category="muzzle", length_m=length, radius_m=r if shape == "round" else hw))
    return body


def compensator(pid, tier, s=1.0, bore_r=0.0042):
    col = part(pid, "muzzle")
    if tier == 1:
        r, Lg = 0.0115 * s, 0.046 * s
        body = R.lathe(f"ATT_{pid}", [(0, 0), (r * 0.82, 0), (r * 0.82, 0.006 * s), (r, 0.007 * s), (r, Lg - 0.001),
                                      (r - 0.0008, Lg), (0, Lg)], 0.0, -1, steps=20, mat=M("stamped"), col=col)
        cuts = []
        for sx in (1, -1):
            cuts.append(L.box("_port", min(sx * 0.03, 0), max(sx * 0.03, 0), -Lg + 0.008 * s, -Lg + 0.020 * s,
                              -0.0042 * s, 0.0042 * s, mat=M("dark")))
        for k in range(2):
            yy = -Lg + 0.026 * s + k * 0.008 * s
            cuts.append(L.box("_top", -0.0022 * s, 0.0022 * s, yy - 0.0022 * s, yy + 0.0022 * s, 0.0, 0.03,
                              mat=M("dark")))
        band = R.ring_y("_crimp", r + 0.0006, r - 0.002, -0.014 * s, -0.011 * s, segs=20, mat=M("stamped"))
        body = R.union([body, band], f"ATT_{pid}")
        L.boolean(body, cuts)
        L.boolean(body, R.cyl_y("_bore", bore_r, -Lg - 0.01, 0.01, segs=16, mat=M("dark")))
        R.finish(body, bevel=0.0004, segs=1, angle=40)
        length = Lg
    elif tier == 2:
        r, Lg = 0.0128 * s, 0.054 * s
        sec = R.poly_n(r, 8)
        body = R.S(f"ATT_{pid}", sec, -Lg, -0.006 * s, M("cerakote"), col)
        nose = R.S("_nose", R.poly_n(r * 0.80, 8), -Lg - 0.0001, -Lg + 0.004 * s, M("cerakote"))
        L.boolean(body, R.S("_cham", [(-0.05, -0.05), (0.05, -0.05), (0.05, 0.05), (-0.05, 0.05)], -Lg - 0.01,
                            -Lg + 0.0035 * s, M("cerakote")))
        coll = R.lathe("_coll", [(0, 0), (r * 0.78, 0), (r * 0.78, 0.0065 * s), (0, 0.0065 * s)], 0.0, -1,
                       steps=20, mat=M("cerakote"))
        body = R.union([body, nose, coll], f"ATT_{pid}")
        cuts = []
        for k in range(3):
            yc = -Lg + 0.012 * s + k * 0.0115 * s
            for sx in (1, -1):
                p = [(yc - 0.0030 * s, -0.0050 * s), (yc + 0.0030 * s, -0.0050 * s), (yc + 0.0048 * s, 0.0050 * s),
                     (yc - 0.0012 * s, 0.0050 * s)]
                cuts.append(R.P("_port", p, min(sx * 0.03, sx * 0.005), max(sx * 0.03, sx * 0.005), M("dark")))
            cuts.append(L.box("_top", -0.0024 * s, 0.0024 * s, yc - 0.0028 * s, yc + 0.0028 * s, 0.004 * s, 0.03,
                              mat=M("dark")))
        L.boolean(body, cuts)
        L.boolean(body, R.cyl_y("_bore", bore_r, -Lg - 0.01, 0.01, segs=16, mat=M("dark")))
        R.finish(body, bevel=0.0008, segs=1, angle=30)
        length = Lg
    else:
        hw, Lg = 0.0158 * s, 0.068 * s
        sec = L.round_poly([(-hw, -hw), (hw, -hw), (hw, hw), (-hw, hw)], 0.005 * s, 2)
        body = R.S(f"ATT_{pid}", sec, -Lg, -0.012 * s, M("machined"), col)
        coll = R.lathe("_coll", [(0, 0), (0.0125 * s, 0), (0.0125 * s, 0.013 * s), (0, 0.013 * s)], 0.0, -1,
                       steps=24, mat=M("machined"))
        acc = ring_band("_violet", 0.0136 * s, -0.003 * s, -0.0105 * s, M("violet"))
        body = R.union([body, coll, acc], f"ATT_{pid}")
        cuts = []
        # three big baffle windows per side + top port pairs
        for k in range(3):
            yc = -Lg + 0.011 * s + k * 0.0150 * s
            cuts.append(L.box("_win", -0.04, 0.04, yc - 0.0048 * s, yc + 0.0048 * s, -0.0085 * s, 0.0085 * s,
                              mat=M("dark")))
            for sx in (1, -1):
                cuts.append(R.cyl_z("_tp", 0.0021 * s, 0.004 * s, 0.03, cx=sx * 0.0062 * s, cy=yc, segs=12,
                                    mat=M("dark")))
        # crenellated crown
        for k in range(4):
            a = k * 90 + 45
            c = L.box("_cren", -0.0035 * s, 0.0035 * s, -Lg - 0.01, -Lg + 0.0035 * s, 0.009 * s, 0.03,
                      mat=M("machined"))
            L.rotate(c, "Y", a)
            cuts.append(c)
        # machined side pockets (same metal)
        for sx in (1, -1):
            cuts.append(L.box("_pk", min(sx * (hw - 0.0012), sx * 0.03), max(sx * (hw - 0.0012), sx * 0.03),
                              -Lg + 0.006 * s, -0.016 * s, 0.0105 * s, 0.0125 * s, mat=M("machined")))
        L.boolean(body, cuts)
        L.boolean(body, R.cyl_y("_bore", bore_r, -Lg - 0.02, 0.01, segs=16, mat=M("dark")))
        R.finish(body, bevel=0.0010, segs=1, angle=30)
        length = Lg
    R.to_col(body, col)
    socket(f"ATT_{pid}_SOCKET_Muzzle", (0, -length, 0), body, col)
    body["length_m"] = round(length, 4)
    body["kind"] = "compensator"
    body["tier"] = tier
    register(pid, "muzzle", body, dict(category="muzzle", tier=tier, length_m=round(length, 4)))
    return body


def choke(pid, wide):
    col = part(pid, "muzzle")
    if not wide:
        prof = [(0, 0), (0.0128, 0), (0.0128, 0.016), (0.0124, 0.040), (0.0118, 0.044), (0, 0.044)]
        length = 0.044
        body = R.lathe(f"ATT_{pid}", prof, 0.0, -1, steps=24, mat=M("gunmetal"), col=col)
        cuts = []
        for row, yy in enumerate((-0.026, -0.035)):
            for k in range(4):
                a = math.radians(k * 90 + row * 45)
                c = R.cyl_z("_port", 0.0021, 0.008, 0.02, cx=0.0, cy=yy, segs=10, mat=M("dark"))
                L.rotate(c, "Y", math.degrees(a))
                cuts.append(c)
        L.boolean(body, cuts)
        L.boolean(body, R.cyl_y("_exit", 0.0078, -length - 0.01, -length + 0.02, segs=20, mat=M("dark")))
    else:
        prof = [(0, 0), (0.0128, 0), (0.0128, 0.016), (0.0150, 0.028), (0.0178, 0.040), (0.0178, 0.044),
                (0, 0.044)]
        length = 0.044
        body = R.lathe(f"ATT_{pid}", prof, 0.0, -1, steps=24, mat=M("gunmetal"), col=col)
        cuts = [R.S("_mouth", R.rrect(0.0145, 0.0062, 0.005, segs=4), -length - 0.01, -0.024, M("dark"))]
        for sx in (1, -1):
            cuts.append(L.box("_slot", min(sx * 0.0125, sx * 0.03), max(sx * 0.0125, sx * 0.03), -0.040, -0.030,
                              -0.0028, 0.0028, mat=M("dark")))
        L.boolean(body, cuts)
    knurl = R.S("_knurl", R.poly_n(0.0140, 12), -0.014, -0.004, M("graphite"))
    for k in range(12):
        c = L.box("_kn", -0.0009, 0.0009, -0.015, -0.003, 0.0128, 0.02, mat=M("graphite"))
        L.rotate(c, "Y", k * 30 + 15)
        L.boolean(knurl, c)
    body = R.union([body, knurl], f"ATT_{pid}")
    L.boolean(body, R.cyl_y("_bore", 0.0092, -0.026, 0.01, segs=20, mat=M("dark")))
    R.finish(body, bevel=0.0005, segs=1, angle=35)
    R.to_col(body, col)
    socket(f"ATT_{pid}_SOCKET_Muzzle", (0, -length, 0), body, col)
    body["length_m"] = length
    body["kind"] = "choke"
    body["pattern"] = "wide (horizontal spread)" if wide else "tight"
    register(pid, "muzzle", body, dict(category="muzzle", length_m=length))
    return body


# ================================================================================================= tube stocks
F = R.TUBE_FRONT


def channel():
    """The tube channel (0.5 mm clearance) plus a key slot underneath for the Mako's tube key ridge."""
    ch = R.cyl_y("_chan", R.TUBE_R + 0.0005, -F - 0.02, 0.0008, segs=24, mat=M("dark"))
    key = L.box("_key", -0.0040, 0.0040, -F - 0.02, 0.0008, -(R.TUBE_R + 0.0062), -0.008, mat=M("dark"))
    return L.join([ch, key], "_chan")


def stock_t1():
    pid = "stock_tube_t1"
    col = part(pid, "stocks")
    sleeve = R.two_view(f"ATT_{pid}", [(-F, -0.024), (-F, 0.019), (-0.050, 0.019), (-0.044, 0.012),
                                        (-0.044, -0.024)], R.crect(0.0195, -0.1, 0.1, c_top=0.004, c_bot=0.004),
                        M("stamped"), col)
    top = R.two_view("_top", [(-0.052, 0.010), (0.058, 0.014), (0.058, 0.024), (-0.052, 0.020)],
                     R.crect(0.0095, -0.1, 0.1, c_top=0.0015, c_bot=0.0015), M("stamped"))
    strut = R.two_view("_strut", [(-0.070, -0.016), (-0.058, -0.026), (0.058, -0.094), (0.058, -0.080)],
                       R.crect(0.0095, -0.2, 0.1, c_top=0.0015, c_bot=0.0015), M("stamped"))
    plate = R.two_view("_plate", [(0.054, -0.104), (0.066, -0.104), (0.068, 0.028), (0.054, 0.028)],
                       R.crect(0.0190, -0.2, 0.1, c_top=0.003, c_bot=0.003), M("stamped"))
    body = R.union([sleeve, top, strut, plate], f"ATT_{pid}")
    cuts = [channel()]
    # pressed ribs and spot-weld dimples (stamped look)
    for sx in (1, -1):
        cuts.append(R.P("_rib", [(-0.040, 0.0158), (0.050, 0.0188), (0.050, 0.0172), (-0.040, 0.0142)],
                        min(sx * 0.0085, sx * 0.03), max(sx * 0.0085, sx * 0.03), M("dark")))
        cuts.append(R.P("_rib", [(-0.046, -0.023), (0.050, -0.0855), (0.050, -0.0880), (-0.046, -0.0255)],
                        min(sx * 0.0085, sx * 0.03), max(sx * 0.0085, sx * 0.03), M("dark")))
        for (yy, zz) in ((-0.095, -0.004), (-0.060, -0.004), (-0.075, 0.010)):
            cuts.append(R.cyl_x("_dim", 0.0018, min(sx * 0.0188, sx * 0.03), max(sx * 0.0188, sx * 0.03), cy=yy,
                                cz=zz, segs=8, mat=M("stamped")))
    L.boolean(body, cuts)
    R.finish(body, bevel=0.0007, segs=1, angle=35)
    pad = R.two_view(f"ATT_{pid}_Pad", [(0.066, -0.102), (0.073, -0.102), (0.074, 0.026), (0.066, 0.026)],
                     R.crect(0.0180, -0.2, 0.1, c_top=0.003, c_bot=0.003), M("rubber"), col)
    R.finish(pad, bevel=0.0012, segs=1)
    lever = L.box(f"ATT_{pid}_Latch", -0.0060, 0.0060, -0.090, -0.064, -0.0300, -0.0235, mat=M("stamped"),
                  col=col)
    R.finish(lever, bevel=0.0006, segs=1)
    for k in (pad, lever):
        R.parent(k, body)
    register(pid, "stocks", body, dict(category="stock", tier=1))
    return body


def stock_t2():
    pid = "stock_tube_t2"
    col = part(pid, "stocks")
    side = [(-F, -0.024), (-F, 0.020), (-0.086, 0.023), (0.060, 0.030), (0.060, -0.100), (0.040, -0.098),
            (-0.020, -0.050), (-0.060, -0.030), (-0.080, -0.026)]
    body = R.two_view(f"ATT_{pid}", side, R.crect(0.0185, -0.2, 0.1, c_top=0.0055, c_bot=0.0045), M("bone"), col)
    win = L.round_poly([(-0.040, 0.000), (0.042, 0.004), (0.042, -0.072)], 0.008, 3)
    cuts = [channel(), R.P("_win", win, -0.03, 0.03, M("bone"))]
    for sx in (1, -1):
        cuts.append(R.P("_pl", [(-0.098, 0.014), (-0.060, 0.016), (-0.060, 0.0145), (-0.098, 0.0125)],
                        min(sx * 0.0175, sx * 0.03), max(sx * 0.0175, sx * 0.03), M("dark")))
    L.boolean(body, cuts)
    R.finish(body, bevel=0.0024, segs=2, angle=30, smooth_angle=34)
    pad = R.two_view(f"ATT_{pid}_Pad", [(0.058, -0.103), (0.074, -0.104), (0.075, 0.031), (0.058, 0.033)],
                     R.crect(0.0190, -0.2, 0.1, c_top=0.004, c_bot=0.004), M("rubber"), col)
    for k in range(4):
        zz = -0.088 + k * 0.032
        L.boolean(pad, L.box("_pg", -0.03, 0.03, 0.071, 0.08, zz - 0.0011, zz + 0.0011, mat=M("rubber")))
    R.finish(pad, bevel=0.0020, segs=2, angle=30)
    lever = R.two_view(f"ATT_{pid}_Lever", [(-0.098, -0.022), (-0.068, -0.022), (-0.062, -0.030), (-0.094, -0.033)],
                       R.crect(0.0060, -0.2, 0.1), M("graphite"), col)
    R.finish(lever, bevel=0.0008, segs=1)
    for k in (pad, lever):
        R.parent(k, body)
    register(pid, "stocks", body, dict(category="stock", tier=2))
    return body


def stock_t3():
    pid = "stock_tube_t3"
    col = part(pid, "stocks")
    side = [(-F, -0.026), (-F, 0.021), (-0.080, 0.024), (0.056, 0.026), (0.056, -0.106), (0.030, -0.106),
            (-0.010, -0.060), (-0.060, -0.034), (-0.086, -0.030)]
    body = R.two_view(f"ATT_{pid}", side, R.crect(0.0215, -0.2, 0.1, c_top=0.0045, c_bot=0.0045), M("machined"),
                      col)
    cuts = [channel()]
    # machined pockets (same metal) both sides, a through window in the web
    for sx in (1, -1):
        for pk in ([(-0.036, -0.006), (0.044, -0.006), (0.044, -0.034), (-0.010, -0.034)],
                   [(0.010, -0.044), (0.044, -0.044), (0.044, -0.094), (0.036, -0.094)]):
            cuts.append(R.P("_pk", L.round_poly(pk, 0.004, 2), min(sx * 0.0165, sx * 0.03),
                            max(sx * 0.0165, sx * 0.03), M("machined")))
    L.boolean(body, cuts)
    R.finish(body, bevel=0.0016, segs=1, angle=30, smooth_angle=32)
    cheek = R.two_view(f"ATT_{pid}_Cheek", [(-0.060, 0.024), (-0.040, 0.040), (0.050, 0.042), (0.056, 0.036),
                                            (0.056, 0.024)], R.crect(0.0175, -0.2, 0.1, c_top=0.006,
                                                                     c_bot=0.001), M("graphite"), col)
    R.finish(cheek, bevel=0.0018, segs=2, angle=30)
    knob = R.lathe(f"ATT_{pid}_Knob", [(0, 0), (0.0070, 0), (0.0075, 0.0015), (0.0075, 0.0055), (0.0060, 0.0070),
                                       (0, 0.0070)], 0.0, -1, steps=16, mat=M("violet"))
    L.rotate(knob, "Z", 90)
    L.move(knob, (0.0215 - 0.0015 - 0.0, -0.010, 0.032))
    L.move(knob, (0.0070 * 0, 0, 0))
    R.to_col(knob, col)
    R.finish(knob, bevel=0.0005, segs=1, angle=35)
    spacer = R.two_view(f"ATT_{pid}_Spacer", [(0.055, -0.106), (0.060, -0.106), (0.060, 0.040), (0.055, 0.040)],
                        R.crect(0.0205, -0.2, 0.1, c_top=0.003, c_bot=0.003), M("violet"), col)
    R.finish(spacer, bevel=0.0006, segs=1)
    pad = R.two_view(f"ATT_{pid}_Pad", [(0.059, -0.108), (0.081, -0.110), (0.083, 0.040), (0.059, 0.043)],
                     R.crect(0.0215, -0.2, 0.1, c_top=0.005, c_bot=0.005), M("rubber"), col)
    for k in range(5):
        zz = -0.094 + k * 0.030
        L.boolean(pad, L.box("_pg", -0.03, 0.03, 0.079, 0.09, zz - 0.0012, zz + 0.0012, mat=M("rubber")))
    R.finish(pad, bevel=0.0024, segs=2, angle=30)
    qd = R.cyl_x(f"ATT_{pid}_QD", 0.0062, -0.0230, -0.0200, cy=0.040, cz=-0.096, segs=16, mat=M("machined"),
                 col=col)
    L.boolean(qd, R.cyl_x("_h", 0.0035, -0.03, -0.021, cy=0.040, cz=-0.096, segs=12, mat=M("dark")))
    R.flat(qd)
    for k in (cheek, knob, spacer, pad, qd):
        R.parent(k, body)
    register(pid, "stocks", body, dict(category="stock", tier=3))
    return body


# ================================================================================================= rail grips
def grip_t1():
    pid = "grip_t1"
    col = part(pid, "tactical")
    cl = R.clamp(f"ATT_{pid}", -0.020, 0.020, "under", M("stamped"), col)
    col_sec = R.crect(0.0118, -0.2, 0.0, c_top=0.0, c_bot=0.0)
    column = R.two_view("_col", [(-0.016, -0.007), (0.016, -0.007), (0.019, -0.084), (-0.010, -0.084)],
                        col_sec, M("stamped"))
    foot = R.two_view("_foot", [(-0.012, -0.082), (0.021, -0.082), (0.022, -0.090), (-0.013, -0.090)],
                      R.crect(0.0135, -0.2, 0.0, c_bot=0.002), M("stamped"))
    body = R.union([cl, column, foot], f"ATT_{pid}")
    cuts = []
    for k in range(3):
        zz = -0.030 - k * 0.016
        cuts.append(L.box("_rib", -0.03, 0.03, -0.0185 - 0.01, -0.0150 + 0.0003 * k, zz - 0.0012, zz + 0.0012,
                          mat=M("dark")))
    for sx in (1, -1):
        cuts.append(R.P("_press", [(-0.010, -0.020), (0.010, -0.020), (0.012, -0.072), (-0.006, -0.072)],
                        min(sx * 0.0108, sx * 0.03), max(sx * 0.0108, sx * 0.03), M("stamped")))
    L.boolean(body, cuts)
    R.finish(body, bevel=0.0006, segs=1, angle=35, weight_fn=R.convex_sharp(35))
    screw = R.cyl_x(f"ATT_{pid}_Screw", 0.0055, -0.0215, -0.0155, cy=0.0, cz=-0.003, segs=12, mat=M("stamped"),
                    col=col)
    R.flat(screw)
    R.parent(screw, body)
    socket(f"ATT_{pid}_SOCKET_LeftHand", (0, 0.0, -0.046), body, col)
    register(pid, "tactical", body, dict(category="under", tier=1))
    return body


def grip_t2():
    pid = "grip_t2"
    col = part(pid, "tactical")
    cl = R.clamp(f"ATT_{pid}", -0.022, 0.022, "under", M("graphite"), col)
    R.finish(cl, bevel=0.0007, segs=1, angle=35, weight_fn=R.convex_sharp(35))
    side = [(-0.019, -0.006), (0.019, -0.006), (0.020, -0.020), (0.016, -0.034), (0.020, -0.046), (0.016, -0.058),
            (0.021, -0.070), (0.024, -0.090), (-0.008, -0.094), (-0.014, -0.040)]
    body = R.two_view(f"ATT_{pid}_Body", side, R.crect(0.0128, -0.2, 0.0), M("bone"), col)
    R.finish(body, bevel=0.0032, segs=2, angle=28, smooth_angle=35)
    cap = R.two_view(f"ATT_{pid}_Cap", [(-0.010, -0.091), (0.026, -0.087), (0.027, -0.097), (-0.010, -0.101)],
                     R.crect(0.0136, -0.2, 0.0, c_bot=0.003), M("graphite"), col)
    R.finish(cap, bevel=0.0012, segs=1)
    for k in (body, cap):
        R.parent(k, cl)
    socket(f"ATT_{pid}_SOCKET_LeftHand", (0, 0.003, -0.050), cl, col)
    register(pid, "tactical", cl, dict(category="under", tier=2))
    return cl


def grip_t3():
    pid = "grip_t3"
    col = part(pid, "tactical")
    cl = R.clamp(f"ATT_{pid}", -0.024, 0.024, "under", M("machined"), col, W=0.0170, H=0.010)
    side = [(-0.030, -0.008), (0.026, -0.008), (0.026, -0.014), (0.014, -0.024), (-0.012, -0.074),
            (-0.026, -0.078), (-0.032, -0.068), (-0.032, -0.020)]
    wedge = R.two_view("_wedge", side, R.crect(0.0160, -0.2, 0.0, c_top=0.0, c_bot=0.004), M("machined"))
    body = R.union([cl, wedge], f"ATT_{pid}")
    cuts = []
    for sx in (1, -1):
        cuts.append(R.P("_pk", L.round_poly([(-0.024, -0.016), (0.016, -0.016), (0.008, -0.026), (-0.024, -0.026)],
                                            0.002, 2), min(sx * 0.0146, sx * 0.03), max(sx * 0.0146, sx * 0.03),
                        M("machined")))
    L.boolean(body, cuts)
    R.finish(body, bevel=0.0014, segs=1, angle=30, weight_fn=R.convex_sharp(30))
    panel = R.two_view(f"ATT_{pid}_Panel", [(-0.028, -0.030), (0.000, -0.030), (-0.013, -0.066), (-0.024, -0.070),
                                            (-0.028, -0.062)], R.crect(0.0168, -0.2, 0.0), M("dark_stipple"), col)
    R.finish(panel, bevel=0.0012, segs=1)
    stop = R.two_view(f"ATT_{pid}_Stop", [(-0.036, -0.020), (-0.030, -0.020), (-0.030, -0.084), (-0.038, -0.086),
                                          (-0.042, -0.078)], R.crect(0.0150, -0.2, 0.0, c_bot=0.003), M("machined"),
                      col)
    R.finish(stop, bevel=0.0012, segs=1)
    lever = R.two_view(f"ATT_{pid}_Lever", [(-0.018, -0.002), (0.020, -0.002), (0.020, -0.010), (-0.014, -0.011)],
                       [(0.0170, -0.2), (0.0215, -0.2), (0.0215, 0.1), (0.0170, 0.1)], M("violet"), col)
    R.finish(lever, bevel=0.0008, segs=1)
    for k in (panel, stop, lever):
        R.parent(k, body)
    socket(f"ATT_{pid}_SOCKET_LeftHand", (0, -0.006, -0.040), body, col)
    register(pid, "tactical", body, dict(category="under", tier=3))
    return body


# ================================================================================================= optics
def optic_4x():
    pid = "optic_4x"
    col = part(pid, "optics")
    AX = 0.042                                        # optical axis above the rail top
    cl = R.clamp(f"ATT_{pid}", -0.034, 0.034, "top", M("graphite"), col, W=0.0150, H=0.008)
    risers = []
    for yy in (-0.026, 0.024):
        risers.append(R.two_view("_riser", [(yy - 0.008, 0.004), (yy + 0.008, 0.004), (yy + 0.008, AX - 0.010),
                                            (yy - 0.008, AX - 0.010)], R.crect(0.0100, -0.1, 0.2, c_top=0.003),
                                 M("graphite")))
        risers.append(R.ring_y("_ring", 0.0200, 0.0163, yy - 0.0075, yy + 0.0075, cz=AX, segs=24,
                               mat=M("graphite")))
    mount = R.union([cl] + risers, f"ATT_{pid}")
    R.finish(mount, bevel=0.0008, segs=1, angle=35, weight_fn=R.convex_sharp(35))
    tube = R.lathe(f"ATT_{pid}_Body", [(0, 0), (0.0220, 0), (0.0240, 0.004), (0.0240, 0.028), (0.0165, 0.050),
                                       (0.0165, 0.090), (0.0186, 0.094), (0.0186, 0.100), (0.0165, 0.104),
                                       (0.0165, 0.150), (0.0192, 0.152), (0.0192, 0.170), (0.0200, 0.172),
                                       (0.0215, 0.178), (0.0215, 0.206), (0.0200, 0.212), (0, 0.212)], -0.112, 1, cz=AX, steps=28,
                   mat=M("graphite"), col=col)
    # octagonal sunshade on the objective
    shade = R.S("_shade", R.poly_n(0.0262, 8, cy=AX), -0.116, -0.092, M("graphite"))
    L.boolean(shade, R.cyl_y("_in", 0.0212, -0.13, -0.096, cz=AX, segs=24, mat=M("dark")))
    turret = R.cyl_z("_elev", 0.0095, AX + 0.010, AX + 0.0290, cx=0.0, cy=-0.010, segs=18, mat=M("graphite"))
    wind = R.cyl_x("_wind", 0.0090, -0.0315, -0.012, cy=-0.010, cz=AX, segs=18, mat=M("graphite"))
    saddle = R.two_view("_saddle", [(-0.0175, AX - 0.012), (0.0045, AX - 0.012), (0.0045, AX + 0.016),
                                    (-0.0175, AX + 0.016)], R.crect(0.0190, AX - 0.03, AX + 0.0175, c_top=0.006),
                        M("graphite"))
    tube = R.union([tube, shade, turret, wind, saddle], f"ATT_{pid}_Body")
    # magnification ring ribs (ocular)
    for k in range(10):
        c = L.box("_mr", -0.0012, 0.0012, 0.042, 0.056, AX + 0.0182, AX + 0.03, mat=M("graphite"))
        L.rotate(c, "Y", k * 36, pivot=(0, 0, AX))
        L.boolean(tube, c)
    L.boolean(tube, R.cyl_y("_eye", 0.0175, 0.090, 0.110, cz=AX, segs=24, mat=M("dark")))
    L.boolean(tube, R.cyl_y("_obj", 0.0200, -0.120, -0.104, cz=AX, segs=24, mat=M("dark")))
    R.finish(tube, bevel=0.0008, segs=1, angle=35, smooth_angle=40)
    caps = R.cyl_z(f"ATT_{pid}_TurretCaps", 0.0097, AX + 0.0285, AX + 0.0315, cx=0.0, cy=-0.010, segs=18,
                   mat=M("bone"), col=col)
    R.flat(caps)
    obj = R.cyl_y(f"ATT_{pid}_Objective", 0.0201, -0.1052, -0.1044, cz=AX, segs=24, mat=M("glass"), col=col)
    ocu = R.cyl_y(f"ATT_{pid}_Ocular", 0.0176, 0.0905, 0.0925, cz=AX, segs=24, mat=M("glass"), col=col)
    for o in (obj, ocu):
        R.flat(o)
    for k in (tube, caps, obj, ocu):
        R.parent(k, mount)
    socket(f"ATT_{pid}_SOCKET_ADS", (0, 0.100, AX), mount, col, {"eye_relief_m": 0.075})
    mount["magnification"] = 4.0
    register(pid, "optics", mount, dict(category="optic", ads_location_m=[0, 0.100, AX], eye_relief_m=0.075,
                                        magnification=4.0, scope="rifle"))
    return mount


def optic_pistol_dot():
    pid = "optic_pistol_dot"
    col = part(pid, "optics")
    # low open reflex on the slide's optic plate: base 0.040 x 0.024, hood round a 22 x 15 mm window
    base = R.two_view(f"ATT_{pid}", [(-0.017, 0.0), (0.017, 0.0), (0.017, 0.008), (0.010, 0.010),
                                     (-0.013, 0.010), (-0.017, 0.006)], R.crect(0.0105, -0.1, 0.1, c_top=0.002),
                      M("graphite"), col)
    hood_out = L.round_poly([(-0.0130, 0.006), (0.0130, 0.006), (0.0130, 0.024), (0.0085, 0.030),
                             (-0.0085, 0.030), (-0.0130, 0.024)], 0.002, 2)
    hood = R.S("_hood", hood_out, -0.017, -0.008, M("graphite"))
    L.boolean(hood, R.S("_win", L.round_poly([(-0.0108, 0.009), (0.0108, 0.009), (0.0108, 0.0228),
                                               (0.0072, 0.0272), (-0.0072, 0.0272), (-0.0108, 0.0228)], 0.0015, 2),
                        -0.03, 0.0, M("dark")))
    emit = L.box("_emit", -0.0035, 0.0035, 0.006, 0.013, 0.0095, 0.0135, mat=M("graphite"))
    body = R.union([base, hood, emit], f"ATT_{pid}")
    for sx in (1, -1):
        L.boolean(body, R.cyl_x("_btn", 0.0022, min(sx * 0.0100, sx * 0.0120), max(sx * 0.0100, sx * 0.0120),
                                cy=0.003, cz=0.006, segs=10, mat=M("rubber")))
    R.finish(body, bevel=0.0006, segs=1, angle=35)
    glass = R.S(f"ATT_{pid}_Glass", L.round_poly([(-0.0108, 0.009), (0.0108, 0.009), (0.0108, 0.0228),
                                                   (0.0072, 0.0272), (-0.0072, 0.0272), (-0.0108, 0.0228)], 0.0015,
                                                  2), -0.0127, -0.0119, M("glass"), col)
    gm = bpy.data.materials.get("M_ATT_DotGlass") or L.gl_material("M_ATT_DotGlass", (0.35, 0.55, 0.62), rough=0.05)
    p = next(n for n in gm.node_tree.nodes if n.type == "BSDF_PRINCIPLED")
    p.inputs["Alpha"].default_value = 0.30
    try:
        gm.surface_render_method = "BLENDED"
    except Exception:
        pass
    glass.data.materials.clear()
    glass.data.materials.append(gm)
    R.flat(glass)
    rm = L.gl_material("M_ATT_DotReticle", (0.45, 0.85, 1.0), rough=0.4, emission=(0.45, 0.85, 1.0),
                       emission_strength=4.0)
    ret = R.cyl_y(f"ATT_{pid}_Reticle", 0.0007, -0.0118, -0.0116, cz=0.0175, segs=12, mat=rm, col=col)
    ret["emissive_ok"] = True
    R.flat(ret)
    for k in (glass, ret):
        R.parent(k, body)
    socket(f"ATT_{pid}_SOCKET_ADS", (0, 0.014, 0.0175), body, col, {"eye_relief_m": 0.30})
    body["kind"] = "pistol reflex (slide plate mount)"
    register(pid, "optics", body, dict(category="optic", ads_location_m=[0, 0.014, 0.0175], eye_relief_m=0.30,
                                       magnification=1.0))
    return body


# ================================================================================================= main
BUILDERS = [
    ("supp_556", lambda: suppressor("supp_556", 0.0185, 0.175, cal_r=0.0040)),
    ("supp_9mm", lambda: suppressor("supp_9mm", 0.0165, 0.150, cal_r=0.0052)),
    ("supp_12g", lambda: suppressor("supp_12g", 0.0, 0.200, shape="flat", cal_r=0.0100, hw=0.0235,
                                    zr=(-0.0215, 0.0235))),
    ("supp_338", lambda: suppressor("supp_338", 0.0225, 0.235, cal_r=0.0050)),
    ("supp_50", lambda: suppressor("supp_50", 0.0185, 0.140, cal_r=0.0070)),
    ("supp_57", lambda: suppressor("supp_57", 0.0145, 0.125, cal_r=0.0035)),
    ("comp_556_t1", lambda: compensator("comp_556_t1", 1)),
    ("comp_556_t2", lambda: compensator("comp_556_t2", 2)),
    ("comp_556_t3", lambda: compensator("comp_556_t3", 3)),
    ("comp_9mm_t1", lambda: compensator("comp_9mm_t1", 1, s=0.86, bore_r=0.0052)),
    ("comp_9mm_t2", lambda: compensator("comp_9mm_t2", 2, s=0.86, bore_r=0.0052)),
    ("comp_9mm_t3", lambda: compensator("comp_9mm_t3", 3, s=0.86, bore_r=0.0052)),
    ("choke_tight", lambda: choke("choke_tight", False)),
    ("choke_wide", lambda: choke("choke_wide", True)),
    ("stock_tube_t1", stock_t1),
    ("stock_tube_t2", stock_t2),
    ("stock_tube_t3", stock_t3),
    ("grip_t1", grip_t1),
    ("grip_t2", grip_t2),
    ("grip_t3", grip_t3),
    ("optic_4x", optic_4x),
    ("optic_pistol_dot", optic_pistol_dot),
]
FITS = {
    "supp_556": ["ar7_mako", "dm4_heron"], "supp_9mm": ["hx9_hornet"], "supp_12g": ["bk12_bison"],
    "supp_338": ["vk50_warden"], "supp_50": ["hc50_mastiff"], "supp_57": ["fp57_wren"],
    "comp_556_t1": ["ar7_mako", "dm4_heron"], "comp_556_t2": ["ar7_mako", "dm4_heron"],
    "comp_556_t3": ["ar7_mako", "dm4_heron"], "comp_9mm_t1": ["hx9_hornet"], "comp_9mm_t2": ["hx9_hornet"],
    "comp_9mm_t3": ["hx9_hornet"], "choke_tight": ["bk12_bison"], "choke_wide": ["bk12_bison"],
    "stock_tube_t1": ["ar7_mako", "hx9_hornet", "bk12_bison"], "stock_tube_t2": ["ar7_mako", "hx9_hornet", "bk12_bison"],
    "stock_tube_t3": ["ar7_mako", "hx9_hornet", "bk12_bison"],
    "grip_t1": ["ar7_mako", "hx9_hornet", "bk12_bison", "dm4_heron"],
    "grip_t2": ["ar7_mako", "hx9_hornet", "bk12_bison", "dm4_heron"],
    "grip_t3": ["ar7_mako", "hx9_hornet", "bk12_bison", "dm4_heron"],
    "optic_4x": ["dm4_heron"], "optic_pistol_dot": ["hc50_mastiff", "fp57_wren"],
}
SOCKET_OF = {"muzzle": "Muzzle", "stock": "Stock", "under": "Under", "optic": "Optic"}


def main():
    for pid, fn in BUILDERS:
        if ONLY and pid not in ONLY:
            continue
        fn()
        log("built", pid)
    R.finalize(M.reps)
    stats, bad = {}, {}
    for pid, (group, main_o, meta) in PARTS.items():
        objs = R.descendants(main_o)
        stats[pid] = R.tri_count(objs)
        b = R.mesh_report(objs)
        if b:
            bad[pid] = b
        mn, mx = bc.world_bounds(R.meshes(objs))
        meta["size_m"] = [round(v, 4) for v in (mx - mn)]
    log("TRIS", stats)
    log("issues:", bad or "none")
    if R.FLAG.get("--render"):
        import r5render as RR
        RR.studio(24)
        rd = os.path.join(HERE, "_work", "iter")
        for pid, (group, main_o, meta) in PARTS.items():
            RR.shoot(R.meshes(R.descendants(main_o)), os.path.join(rd, f"{pid}.png"), "three_quarter",
                     res=(700, 500), margin=1.15)
    if R.FLAG.get("--no-export"):
        return
    cat = []
    for pid, (group, main_o, meta) in PARTS.items():
        p = R.export_part(os.path.join(HERE, group, f"ATT_{pid}"), main_o)
        R.copy_to_game(p, group)
        kids = {o.name: o.type for o in R.descendants(main_o)[1:]}
        cat.append(dict(id=pid, category=meta["category"], tier=meta.get("tier"),
                        file=f"assets/weapons/attachments/round5/{group}/ATT_{pid}.glb",
                        game_file=f"models/weapons/{group}/ATT_{pid}.glb", root_node=f"ATT_{pid}",
                        socket=SOCKET_OF[meta["category"]], compatible_weapon_ids=FITS[pid], tris=stats[pid],
                        nodes=sorted(kids), **{k: v for k, v in meta.items() if k not in ("category", "tier")}))
    with open(os.path.join(HERE, "catalog.json"), "w") as f:
        json.dump({"schema_version": 1, "prefix": "ATT", "source": "assets/weapons/attachments/round5/"
                   "build_round5_att.py", "units": "metres; Blender Z up, muzzle -Y, shooter's right -X",
                   "attachments": cat}, f, indent=2)
    with open(os.path.join(HERE, "tri_counts.json"), "w") as f:
        json.dump(stats, f, indent=2)
    R.save_blend(os.path.join(HERE, "round5_att.blend"), TEXOUT)
    if bad:
        raise SystemExit(1)


main()
