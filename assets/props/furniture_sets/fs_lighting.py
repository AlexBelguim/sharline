"""Light fixtures (shared, with cheap per-set colour variants): two ceiling pendants, a flush ceiling light, a wall sconce,
floor, table and desk lamps, an outdoor wall lantern and a garage LED panel.

How they light the game: each fixture carries a KHR_lights_punctual point light named LIGHT_0 at its bulb (Bevy's glTF
loader spawns it as a PointLight with the glTF range and no shadows). Watts are Blender watts with the exporter's
standard photometric conversion, the same as the basement work lamps (120 W) and the house room lights (60 / 40 W):
ceiling lights 50-60 W, sconce 25 W, floor lamp 40 W, table lamp 25 W, desk lamp 15 W, lantern 40 W, LED panel 120 W. Every fixture also has an emissive bulb, diffuser or shade, so it reads lit even with lights off.

Mounts: ceiling fixtures have their pivot at the ceiling mount point (Z = 0) and hang below; wall fixtures have
their back face on y = 0 and their lowest point at Z = 0 (`mount_z_m` suggests the height); lamps stand on Z = 0.
"""
import math

from mathutils import Matrix, Vector

import fs_lib as F

BL = F.BL

VARIANTS = {
    # shade outer, shade inner glow, metal / stem, base
    "sage": dict(shade=(.24, .30, .22), glow=(1, .86, .66), stem="metal", base=(.24, .30, .22), fabric=(.60, .56, .47)),
    "oak": dict(shade=(.46, .17, .075), glow=(1, .82, .6), stem="wood_thick", base=(.46, .17, .075), fabric=(.62, .52, .38)),
    "slate": dict(shade=(.025, .027, .03), glow=(1, .8, .58), stem="metal", base=(.025, .027, .03), fabric=(.08, .085, .09)),
}


def lamp_mats(v):
    V = VARIANTS[v]
    F.mat("bulb", "BulbLit", "glass", albedo=(.9, .85, .7), rough=.2, emission=(1, .78, .5), strength=8)
    F.mat("diffuser", "OpalDiffuser", "glass", albedo=(.85, .82, .76), rough=.4, emission=(1, .86, .68), strength=3.5)
    F.mat("shade", "ShadePaint", "sheet_metal", "fibercement_panel", V["shade"], .45)
    F.mat("reflector", "ShadeInside", "sheet_metal", albedo=(.8, .76, .68), rough=.5, emission=V["glow"], strength=1.2)
    F.mat("lamp_base", "LampGlaze", "plastic", "fibercement_panel", V["base"], .3)
    # a lit fabric shade glows warm through its weave: faint on the charcoal loft shade, more on the linen ones
    F.mat("lamp_fabric", "LampShadeFabric", "fabric", detail="fabric_soft.png", albedo=V["fabric"], rough=.9,
          emission=(1, .82, .6), strength=.12 if v == "slate" else .3)
    F.mat("brass", "Brass", "sheet_metal", albedo=(.45, .3, .1), rough=.35, metal=.9)
    F.mat("cord", "Cord", "plastic", albedo=(.02, .02, .02), rough=.6)
    F.mat("led_frame", "LedFrame", "sheet_metal", "truck_paint_white", (.7, .7, .68), .5)
    F.mat("frost", "FrostedGlass", "glass", albedo=(.8, .8, .76), rough=.5, emission=(1, .84, .64), strength=2.5)
    F.mat("lantern", "LanternBlack", "sheet_metal", albedo=(.02, .022, .024), rough=.5, metal=.5)
    return V


def bulb(x, y, z, scale=1.0, down=True):
    """A pear bulb in a socket, the socket at (x, y, z), hanging down (or standing up)."""
    s = scale
    prof = [(0, 0), (.011 * s, 0), (.013 * s, -.02 * s), (.03 * s, -.048 * s), (.032 * s, -.07 * s), (.02 * s, -.092 * s), (0, -.098 * s)]
    if not down:
        prof = [(r, -z_) for r, z_ in prof]
    F.lathe("Bulb", prof, "bulb", 14, mtx=F.at((x, y, z)))
    F.cyl("Socket", .016 * s, .035 * s, (x, y, z + (.0175 if down else -.0175) * s), "brass", "Z", 12, .003)
    return (x, y, z - .06 * s if down else z + .06 * s)


def canopy(mat="brass"):
    F.lathe("Canopy", [(0, 0), (.06, 0), (.062, -.006), (.05, -.026), (0, -.03)], mat, 18)


def pendant_dome(v):
    """A dome pendant: ceiling canopy, a cord, a spun metal dome (paint outside, a warm glowing inside) over a bulb."""
    V = lamp_mats(v)
    canopy("brass" if v != "sage" else "metal")
    zt = -.45                       # the shade's bottom hangs 0.64 m below the ceiling (1.96 m under a 2.6 m ceiling)
    F.cyl("Cord", .004, -zt - .03, (0, 0, (zt - .03) / 2), "cord", "Z", 6)
    prof = [(0, 0), (.028, 0), (.034, -.03), (.12, -.06), (.19, -.13), (.212, -.19), (.204, -.19), (.183, -.13), (.115, -.065),
            (.03, -.038), (0, -.038)]
    F.lathe("Shade", prof, "shade", 28, mtx=F.at((0, 0, zt)))
    ref = [(.032, -.041), (.113, -.068), (.18, -.133), (.2, -.188), (.196, -.188), (.176, -.135), (.11, -.072), (.03, -.045)]
    F.ring_lathe("Reflector", ref, "reflector", 28, mtx=F.at((0, 0, zt)))
    b = bulb(0, 0, zt - .04, 1.0)
    F.light(0, b, 60, 7.0)
    F.C.col_mesh("Shade", [(-.21, -.21, zt - .19), (.21, -.21, zt - .19), (.21, .21, zt - .19), (-.21, .21, zt - .19),
                            (-.05, -.05, zt), (.05, -.05, zt), (.05, .05, zt), (-.05, .05, zt)], F.RB.BOX_FACES,
                 "sheet_metal").parent = F.R()
    F.colbox("Cord", (-.03, -.03, zt), (.03, .03, 0), "plastic")
    del V


def pendant_cage():
    """An industrial cage pendant: a black wire cage round an exposed globe bulb on a cord."""
    lamp_mats("slate")
    canopy("lantern")
    zt = -.36
    F.cyl("Cord", .004, -zt - .03, (0, 0, (zt - .03) / 2), "cord", "Z", 6)
    F.cyl("Socket", .022, .06, (0, 0, zt - .03), "brass", "Z", 12, .004)
    F.lathe("Globe", [(0, 0), (.02, 0), (.04, -.02), (.06, -.07), (.058, -.12), (.03, -.16), (0, -.17)], "bulb", 16,
            mtx=F.at((0, 0, zt - .06)))
    F.mat("filament", "Filament", "sheet_metal", albedo=(1, .7, .3), rough=.3, emission=(1, .6, .25), strength=12)
    F.tube("Filament", [(0, 0, zt - .07), (.012, 0, zt - .12), (-.012, 0, zt - .14), (0, 0, zt - .07)], .0025, "filament", 4)
    zc = zt - .06
    F.cyl("Cage_Cap", .05, .008, (0, 0, zc + .002), "lantern", "Z", 16, .002)      # hangs the cage from the socket
    for z, r in ((0, .045), (-.07, .085), (-.15, .07)):
        F.ring_lathe("Cage_Ring", [(r - .003, -.003), (r + .003, -.003), (r + .003, .003), (r - .003, .003)], "lantern", 20,
                     mtx=F.at((0, 0, zc + z)))
    for k in range(6):
        a = 2 * math.pi * k / 6
        c, s = math.cos(a), math.sin(a)
        F.tube("Cage_Wire", [(.045 * c, .045 * s, zc), (.085 * c, .085 * s, zc - .07), (.07 * c, .07 * s, zc - .15), (0, 0, zc - .19)],
               .0028, "lantern", 4)
    F.light(0, (0, 0, zc - .08), 50, 6.0)
    F.colbox("Cage", (-.09, -.09, zc - .19), (.09, .09, zt), "sheet_metal")
    F.colbox("Cord", (-.03, -.03, zt), (.03, .03, 0), "plastic")


def flush_light():
    """A round flush ceiling light: a white base, an opal glass dome that glows."""
    lamp_mats("sage")
    F.lathe("Base", [(0, 0), (.17, 0), (.172, -.01), (.165, -.028), (0, -.028)], "led_frame", 28)
    F.lathe("Diffuser", [(0, -.028), (.158, -.028), (.155, -.045), (.13, -.075), (.07, -.092), (0, -.096)], "diffuser", 28)
    F.light(0, (0, 0, -.12), 60, 7.0)
    F.colbox("Light", (-.17, -.17, -.096), (.17, .17, 0), "glass")


def wall_sconce(v):
    """An up-and-down wall sconce: a back plate, a short arm and an open cylinder shade glowing at both ends."""
    lamp_mats(v)
    met = "brass" if v == "oak" else ("lantern" if v == "slate" else "metal")
    F.bx("Back_Plate", (-.045, -.018, .03), (.045, 0, .19), met, .004)
    F.tube("Arm", [(0, -.018, .11), (0, -.1, .11)], .009, met, 8)
    ring = [(.058, 0), (.062, 0), (.062, .13), (.058, .13)]
    F.ring_lathe("Shade", ring, "shade", 24, mtx=F.at((0, -.16, 0)))
    F.ring_lathe("Shade_Inside", [(.054, .004), (.0575, .004), (.0575, .126), (.054, .126)], "reflector", 24, mtx=F.at((0, -.16, 0)))
    F.cyl("Shade_Mount", .02, .02, (0, -.11, .11), met, "Y", 10)
    F.tube("Shade_Arm", [(0, -.1, .11), (0, -.16, .11)], .006, met, 6)
    bulb(0, -.16, .095, .7, down=False)
    F.light(0, (0, -.16, .12), 25, 5.0)
    F.colbox("Sconce", (-.065, -.225, 0), (.065, 0, .19), "sheet_metal")


def floor_lamp(v):
    """A floor lamp: a weighted base, a stem, a fabric drum shade (glowing faintly) over a bulb on a spider frame."""
    V = lamp_mats(v)
    stem = V["stem"]
    if v == "oak":
        # a tripod of oak legs instead of a weighted disc; the stem rises from their hub
        for k in range(3):
            a = 2 * math.pi * k / 3 + .3
            F.tube("Tripod_Leg", [(.26 * math.cos(a), .26 * math.sin(a), 0), (0, 0, .64)], [.016, .012], "wood_thick", 6)
        F.cyl("Hub", .022, .06, (0, 0, .63), "brass", "Z", 12, .004)
        F.cyl("Stem", .012, .8, (0, 0, .66 + .4), stem, "Z", 10)
    else:
        F.lathe("Base", [(0, 0), (.15, 0), (.152, .012), (.13, .028), (.03, .035), (0, .035)], "lamp_base" if v != "slate" else "lantern", 24)
        F.cyl("Stem", .012, 1.38, (0, 0, .035 + .69), stem, "Z", 10)
    zs0, zs1 = 1.22, 1.52
    F.ring_lathe("Shade", [(.215, zs0), (.22, zs0), (.19, zs1), (.185, zs1)], "lamp_fabric", 28)
    F.ring_lathe("Shade_Rim", [(.218, zs0 - .004), (.226, zs0 - .004), (.226, zs0 + .008), (.218, zs0 + .008)], "brass", 28)
    for k in range(3):
        a = 2 * math.pi * k / 3
        F.tube("Spider", [(0, 0, 1.46), (.185 * math.cos(a), .185 * math.sin(a), zs1 - .004)], .003, "brass", 4)
    b = bulb(0, 0, 1.42, 1.0, down=False)
    F.light(0, (0, 0, 1.46), 40, 6.0)
    if v == "oak":
        for k in range(3):
            a = 2 * math.pi * k / 3 + .3
            d = Vector((-.26 * math.cos(a), -.26 * math.sin(a), .64))
            m = Matrix.Translation(Vector((.13 * math.cos(a), .13 * math.sin(a), .32))) @ d.to_track_quat("Z", "Y").to_matrix().to_4x4()
            F.col_obox("Lamp_Leg", (.04, .04, d.length), m, "wood_thin")
        F.colbox("Lamp_Stem", (-.02, -.02, .64), (.02, .02, zs0), "wood_thin")
    else:
        F.colbox("Lamp_Base", (-.15, -.15, 0), (.15, .15, .04), "sheet_metal")
        F.colbox("Lamp_Stem", (-.02, -.02, .04), (.02, .02, zs0), "sheet_metal")
    F.colbox("Lamp_Shade", (-.22, -.22, zs0), (.22, .22, zs1), "fabric")
    del b


def table_lamp(v):
    """A table lamp: a glazed gourd base (black metal for the loft), a drum shade, a bulb."""
    V = lamp_mats(v)
    if v == "slate":
        F.lathe("Base", [(0, 0), (.07, 0), (.07, .012), (.014, .02), (.012, .34), (0, .34)], "lantern", 16)
    else:
        F.lathe("Base", [(0, 0), (.06, 0), (.075, .03), (.1, .1), (.095, .18), (.06, .25), (.03, .3), (.02, .33), (0, .33)],
                "lamp_base", 20)
    zb = .34 if v == "slate" else .33
    F.cyl("Neck", .012, .06, (0, 0, zb + .03), "brass", "Z", 10)
    zs0, zs1 = .36, .58
    F.ring_lathe("Shade", [(.17, zs0), (.174, zs0), (.14, zs1), (.136, zs1)], "lamp_fabric", 24)
    bulb(0, 0, zb + .06, .8, down=False)
    # a harp from the neck to the shade's top ring holds the shade
    F.ring_lathe("Harp_Ring", [(.03, zs1 - .012), (.036, zs1 - .012), (.036, zs1 - .006), (.03, zs1 - .006)], "brass", 12)
    for k in range(3):
        a = 2 * math.pi * k / 3
        F.tube("Harp", [(.012 * math.cos(a), .012 * math.sin(a), zb + .05), (.033 * math.cos(a), .033 * math.sin(a), zs1 - .009)],
               .003, "brass", 4)
        F.tube("Spider", [(.033 * math.cos(a), .033 * math.sin(a), zs1 - .009), (.137 * math.cos(a), .137 * math.sin(a), zs1 - .002)],
               .0025, "brass", 4)
    F.light(0, (0, 0, .44), 25, 4.5)
    F.colbox("Lamp_Base", (-.1, -.1, 0), (.1, .1, zs0), "plastic")
    F.colbox("Lamp_Shade", (-.17, -.17, zs0), (.17, .17, zs1), "fabric")
    del V


def desk_lamp():
    """An articulated desk lamp: a weighted base, two arms with springs, a conical head over a bulb (clay paint)."""
    lamp_mats("sage")
    F.mat("lamp_paint", "DeskLampClay", "sheet_metal", "fibercement_panel", (.46, .18, .08), .4)
    F.lathe("Base", [(0, 0), (.085, 0), (.085, .02), (.06, .03), (0, .03)], "lantern", 20)
    p0, p1, p2 = (0, .02, .03), (0, -.08, .36), (0, -.34, .42)
    F.tube("Arm_Lower", [p0, p1], .009, "lamp_paint", 8)
    F.tube("Arm_Upper", [p1, p2], .009, "lamp_paint", 8)
    for a, b in ((p0, p1), (p1, p2)):
        F.tube("Spring", [(.02 + a[0], a[1], a[2] + .02), (.02 + b[0], b[1], b[2])], .004, "metal", 5)
    F.cyl("Elbow", .018, .05, (0, 0, 0), "lantern", "X", 10, mtx=F.at(p1))
    # the head points down and forward
    hm = F.at((p2[0], p2[1] - .01, p2[2]), 0, -30)
    F.lathe("Head", [(0, .0), (.03, 0), (.035, -.02), (.085, -.13), (.081, -.13), (.031, -.024), (0, -.006)], "lamp_paint", 20, mtx=hm)
    F.ring_lathe("Head_Inside", [(.033, -.024), (.08, -.126), (.077, -.126), (.03, -.028)], "reflector", 20, mtx=hm)
    b = hm @ Matrix.Translation((0, 0, -.03))
    F.cyl("Socket", .016, .03, (0, 0, 0), "brass", "Z", 10, mtx=hm @ Matrix.Translation((0, 0, -.018)))
    F.lathe("Bulb", [(0, 0), (.022, -.005), (.025, -.04), (0, -.055)], "bulb", 12, mtx=b)
    F.light(0, tuple((hm @ Matrix.Translation((0, 0, -.1))).translation), 15, 3.5)
    F.colbox("Lamp_Base", (-.085, -.085, 0), (.085, .085, .03), "sheet_metal")
    F.colbox("Lamp_Head", (-.09, -.46, .27), (.09, -.26, .45), "sheet_metal")
    for a, b in ((p0, p1), (p1, p2)):
        d = Vector(b) - Vector(a)
        m = Matrix.Translation((Vector(a) + Vector(b)) / 2) @ d.to_track_quat("Z", "Y").to_matrix().to_4x4()
        F.col_obox("Lamp_Arm", (.03, .03, d.length), m, "sheet_metal")


def wall_lantern():
    """An outdoor wall lantern: a black metal box lantern with frosted glass panes and a pyramid cap on a wall bracket,
    a candle bulb inside."""
    lamp_mats("slate")
    F.bx("Back_Plate", (-.05, -.015, .04), (.05, 0, .3), "lantern", .004)
    F.bx("Bracket", (-.012, -.13, .23), (.012, -.015, .25), "lantern", .002)
    cx, cy = 0, -.13
    hw = .08
    z0, z1 = .02, .26
    F.bx("Tray", (cx - hw - .01, cy - hw - .01, 0), (cx + hw + .01, cy + hw + .01, z0), "lantern", .003)
    for sx in (-1, 1):
        for sy in (-1, 1):
            F.bx("Post", (cx + sx * hw - .008, cy + sy * hw - .008, z0), (cx + sx * hw + .008, cy + sy * hw + .008, z1), "lantern", .002)
    for (lo, hi) in (((cx - hw + .006, cy - hw - .002, z0), (cx + hw - .006, cy - hw + .002, z1)),
                     ((cx - hw + .006, cy + hw - .002, z0), (cx + hw - .006, cy + hw + .002, z1)),
                     ((cx - hw - .002, cy - hw + .006, z0), (cx - hw + .002, cy + hw - .006, z1)),
                     ((cx + hw - .002, cy - hw + .006, z0), (cx + hw + .002, cy + hw - .006, z1))):
        F.bx("Pane", lo, hi, "frost", .001)
    F.frustum("Cap", (cx - hw - .02, cy - hw - .02, cx + hw + .02, cy + hw + .02), (cx - .02, cy - .02, cx + .02, cy + .02),
              z1, z1 + .09, "lantern", bevel=.003)
    F.bx("Cap_Band", (cx - hw - .012, cy - hw - .012, z1 - .012), (cx + hw + .012, cy + hw + .012, z1 + .004), "lantern", .002)
    F.lathe("Candle_Bulb", [(0, 0), (.012, 0), (.016, .03), (.01, .06), (0, .07)], "bulb", 12, mtx=F.at((cx, cy, z0 + .05)))
    F.cyl("Candle_Sleeve", .013, .05, (cx, cy, z0 + .025), "paper", "Z", 10)
    F.light(0, (cx, cy, z0 + .1), 40, 8.0, F.WARM_OUT)
    F.colbox("Lantern", (cx - hw - .02, cy - hw - .02, 0), (cx + hw + .02, cy + hw + .02, z1 + .09), "sheet_metal")
    F.colbox("Plate", (-.05, -.13, .04), (.05, 0, .3), "sheet_metal")


def led_panel():
    """A surface-mounted LED panel for the garage ceiling: a white frame round a glowing diffuser, four fixing clips."""
    lamp_mats("sage")
    L, W, t = 1.2, .3, .045
    F.bx("Frame", (-L / 2, -W / 2, -t), (L / 2, W / 2, 0), "led_frame", .006, col="sheet_metal")
    F.bx("Diffuser", (-L / 2 + .025, -W / 2 + .025, -t - .003), (L / 2 - .025, W / 2 - .025, -t + .002), "diffuser", .002)
    for sx in (-1, 1):
        for sy in (-1, 1):
            F.bx("Clip", (sx * (L / 2 - .1) - .015, sy * W / 2 - .006 * (sy < 0), -.02), (sx * (L / 2 - .1) + .015, sy * W / 2 + .006 * (sy > 0), 0),
                 "lantern", .001)
    F.light(0, (0, 0, -.12), 120, 10.0, F.NEUTRAL)
