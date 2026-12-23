"""The orb burst shotgun: the shape. build_orb_shotgun.py runs this file and bakes it. No name yet, so ORBSHOT.

After version 2 of the painted shotguns, which Alex picked (art/briefs/scifi_guns/orb_shotgun_sheet.jpg, 2026-12-23): the orb
rifle's stock, grip and ring (../orb_rifle/orb_rifle_shape.py), a bigger orb, and a deep front that ends in a flat plate full of
holes which all fire at once. The pump under it is a part of its own that slides. No standing sight: Alex may want a hologram.
"""
import os

HERE = os.path.dirname(os.path.abspath(__file__))
_RF = os.path.join(HERE, "..", "orb_rifle", "orb_rifle_shape.py")
_r = open(_RF, encoding="utf-8").read()
exec(compile(_r[:_r.rindex("\ndef main()")].replace("ORBRIFLE", "ORBSHOT"), _RF, "exec"), globals())
GAME_SUB = "orb_shotgun"
ORB_R = 0.0310
TOE = "frame"
BODY_X, BLOCK_X, PUMP_X = 0.0255, 0.0290, 0.0275


def front():
    out = []
    # the body: a deep bar over the tubes that turns down at the front
    pts = [(700, 224), (1198, 224), (1198, 528), (1102, 528), (1098, 421), (1114, 416), (1124, 404), (1128, 388), (1128, 340), (1124, 322), (1112, 309), (1096, 304), (800, 304), (772, 299), (742, 299), (716, 262)]
    b = R.two_view("ORBSHOT_Body", qs(pts), R.crect(BODY_X, q(0, 528)[1], q(0, 224)[1], c_top=0.0120, c_bot=0.0080), M("shell"), BASE)
    L.boolean(b, slot(764, 288, 800, 288, 7, BODY_X, 0.003) + slot(1150, 264, 1184, 264, 7, BODY_X, 0.003) + slot(1150, 480, 1184, 480, 7, BODY_X, 0.003))
    R.finish(b, bevel=0.0024, segs=2, angle=28, smooth_angle=38)
    W.add(b, screws(BODY_X, [(748, 258), (748, 286)], 0.0031) + screws(BODY_X, [(1184, 288), (1184, 455)], 0.0016, 0.0006))
    out.append(b)
    # the block with the plate
    zt, zb = q(0, 224)[1], q(0, 528)[1]
    k = R.two_view("ORBSHOT_Block", qs([(1202, 222), (1284, 224), (1299, 240), (1299, 512), (1284, 530), (1202, 530)]),
                   R.crect(BLOCK_X, zb - 0.0012, zt + 0.0012, c_top=0.0130, c_bot=0.0130), M("shell"), BASE)
    yf, cz = q(1299, 376)
    face = lambda hw, hh, c: [(sx * a, cz + z) for sx, a, z in ((1, hw - c, hh), (1, hw, hh - c), (1, hw, -hh + c), (1, hw - c, -hh), (-1, hw - c, -hh), (-1, hw, -hh + c), (-1, hw, hh - c), (-1, hw - c, hh))]
    L.boolean(k, R.S("_pocket", face(0.0205, 0.0740, 0.0085), yf - 0.02, yf + 0.010, M("dark")))
    R.finish(k, bevel=0.0026, segs=2, angle=28, smooth_angle=38)
    out.append(k)
    p = R.S("ORBSHOT_Plate", face(0.0196, 0.0731, 0.0082), yf + 0.0022, yf + 0.0095, M("frame"), BASE)
    holes = [(sx * 0.0093, cz + (i - 2) * 0.0270) for i in range(5) for sx in (1, -1)]
    for hx, hz in holes:
        L.boolean(p, R.cyl_y("_h", 0.0067, yf - 0.01, yf + 0.0088, cx=hx, cz=hz, segs=20, mat=M("dark")))
    R.finish(p, bevel=0.0007, segs=1, angle=35, smooth_angle=40)
    out.append(p)
    rims = []
    for hx, hz in holes:
        rims.append(R.lathe("_rim", [(0.0058, 0.0060), (0.0058, 0.0012), (0.0064, 0.0003), (0.0070, -0.0002), (0.0071, 0.0004), (0.0064, 0.0060)], yf + 0.0022, 1, cx=hx, cz=hz, steps=20, mat=M("steel")))
    for i, o in enumerate(rims):
        o.name = f"ORBSHOT_Rim{i}"
        R.finish(o, bevel=0, smooth_angle=40)
        out.append(o)
    out.append(solid("ORBSHOT_Post", [(1196, 224), (1202, 212), (1246, 212), (1254, 224)], 0.0090, "frame", bevel=0.0012))
    # the frame that carries it, mostly hidden
    j = pre("Joint", [(660, 440), (720, 440), (720, 299), (774, 299), (774, 440), (1130, 440), (1130, 530), (1196, 530), (1216, 540), (1208, 550), (1172, 550), (1156, 538), (1110, 538), (1110, 505),
                      (700, 505), (664, 492)], 0.0165, bevel=0.0022, cuts=slot(748, 350, 748, 372, 9, 0.0165, 0.003))
    W.add(j, screws(0.0165, [(748, 322), (748, 400), (690, 490)], 0.0028))
    out.append(j)
    return out


def tubes():
    """Behind the window: a steel breech and four tubes to the block."""
    k, out = SCALE, []
    y0, z = q(766, 362)
    prof = [(0, 0), (0.0225, 0), (0.0225, 14 * k), (0.0210, 16 * k), (0.0210, 20 * k), (0.0225, 22 * k), (0.0225, 52 * k), (0.0210, 55 * k), (0.0210, 74 * k), (0.0180, 82 * k), (0, 82 * k)]
    a = R.lathe("ORBSHOT_Breech", prof, y0, -1, cz=z, steps=32, mat=M("bright"), col=BASE)
    R.finish(a, bevel=0.0006, segs=1, angle=35, smooth_angle=40)
    out.append(a)
    for i, (sx, py) in enumerate(((1, 345), (-1, 345), (1, 383), (-1, 383))):
        y, tz = q(840, py)
        pr = [(0, 0), (0.0092, 0), (0.0092, 26 * k), (0.0070, 32 * k), (0.0070, 246 * k), (0.0086, 248 * k), (0.0086, 266 * k), (0.0070, 268 * k), (0.0070, 292 * k), (0, 292 * k)]
        t = R.lathe(f"ORBSHOT_Tube{i}", pr, y, -1, cx=sx * 0.0104, cz=tz, steps=20, mat=M("steel"), col=BASE)
        R.finish(t, bevel=0.0004, segs=1, angle=35, smooth_angle=40)
        out.append(t)
    out.append(solid("ORBSHOT_Spine", [(774, 300), (1130, 300), (1130, 440), (774, 440)], 0.0024, "dark", bevel=0))
    out.append(solid("ORBSHOT_TubeBed", [(774, 408), (1130, 408), (1130, 442), (774, 442)], 0.0200, "frame", bevel=0.0012))
    return out


def pump():
    pts = [(735, 440), (752, 423), (1086, 423), (1098, 436), (1098, 546), (1084, 561), (752, 561), (735, 546)]
    o = R.two_view("ORBSHOT_Pump", qs(pts), R.crect(PUMP_X, q(0, 561)[1], q(0, 423)[1], c_top=0.0050, c_bot=0.0125), M("shell"), BASE)
    zt, zb = q(0, 468)[1], q(0, 580)[1]
    for i in range(8):                                  # finger grooves, down the sides and round the bottom
        y = q(806 + 32 * i, 0)[0]
        for sx in (1, -1):
            L.boolean(o, R.P("_g", [(y + 0.0030, zb), (y + 0.0030, zt - 0.003), (y, zt), (y - 0.0030, zt - 0.003), (y - 0.0030, zb)],
                             *((PUMP_X - 0.0030, 0.09) if sx > 0 else (-0.09, -PUMP_X + 0.0030)), M("shell")))
    L.boolean(o, R.P("_ch", qs([(700, 405), (1140, 405), (1140, 538), (700, 538)]), -0.0168, 0.0168, M("dark")))    # hollow: it runs on the frame
    R.finish(o, bevel=0.0018, segs=2, angle=28, smooth_angle=38)
    W.add(o, screws(PUMP_X, [(762, 456)], 0.0042))
    L.set_origin(o, (0, *q(916, 490)))
    return [o]


def main():
    root = L.empty("ORBSHOT_Root", (0, 0, 0), BASE, 0.05, "ARROWS")
    base = frame() + ring_liner() + shells() + front() + tubes() + pump() + grip() + light() + cables()
    for o in base:
        R.to_col(o, BASE)
        R.parent(o, root)
    y, z = q(*RC)
    sockets = {"ORBSHOT_SOCKET_Optic": (0.0, q(470, 0)[0], q(0, 157)[1]), "ORBSHOT_SOCKET_Mag": (0.0, y, z),
               "ORBSHOT_SOCKET_Muzzle": (0.0, *q(1300, 376)), "ORBSHOT_SOCKET_LeftHand": (0.0, *q(916, 545))}
    socks = []
    for nm, loc in sockets.items():
        e = R.empty(nm, loc, BASE)
        R.parent(e, root)
        socks.append(e)
    R.write_sockets(os.path.join(OUT, "sockets.json"), sockets)
    ob = orb()
    R.finalize(M.reps)
    print("[orb_shotgun] issues:", R.mesh_report(R.meshes(base) + [ob]) or "none", flush=True)
    R.export_set(os.path.join(OUT, "orb_shotgun_base"), [root] + base + socks)
    R.copy_to_game(os.path.join(OUT, "orb_shotgun_base.glb"), GAME_SUB)
    R.copy_to_game(R.export_part(os.path.join(OUT, "ORBSHOT_orb"), ob), GAME_SUB)
    R.save_blend(os.path.join(OUT, "orb_shotgun.blend"), OUT)


main()
