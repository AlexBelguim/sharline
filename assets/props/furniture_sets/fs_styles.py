"""The three furniture-set styles. Each set registers the same material keys, so one builder makes every set.

- A "sage modern" (the existing v3 look, plain ids): sage slab doors with brushed-steel bars, cream end panels, a pale
  stone worktop, pale ash wood, a dark recessed plinth, sage / cream / clay textiles.
- B "warm oak family home" (ids `<item>_oak`): cream shaker doors with bronze knobs and cup pulls, a thick oak worktop,
  honey oak furniture, clay / cream / oatmeal textiles, a clay retro fridge.
- C "slate loft" (ids `<item>_slate`): dark slate slab doors with long black bars, black-framed glass wall units, a
  concrete worktop, walnut, black steel, cognac leather, charcoal textiles, stainless appliances.

Albedos are linear RGB; `fs_lib.mat` solves each texture tint so the painted v2 detail lands on that colour.
"""
import fs_lib as F

SETS = {
    "A": dict(key="sage", suffix="", label="sage modern", door="slab", worktop_t=.03, hob="ceramic", wall_glass=False,
              handle="bar", sink="steel"),
    "B": dict(key="oak", suffix="_oak", label="warm oak family home", door="shaker", worktop_t=.04, hob="gas_range",
              wall_glass=False, handle="knob", sink="ceramic"),
    "C": dict(key="slate", suffix="_slate", label="slate loft", door="slab", worktop_t=.05, hob="gas_pro", wall_glass=True,
              handle="long_bar", sink="steel_black"),
}


def pid(item, s):
    return item + SETS[s]["suffix"]


def setup(s):
    """Register the set's material keys in BL.M (call after fs_lib.begin)."""
    if s == "A":
        F.mat("carcass", "SageCarcass", "wood_thin", "fibercement_panel", (.23, .29, .21), .62)
        F.mat("front", "SageFront", "wood_thin", "fibercement_panel", (.23, .29, .21), .6)
        F.mat("end", "CreamPanel", "wood_thin", "truck_paint_white", (.62, .58, .49), .6)
        F.mat("worktop", "StoneWorktop", "concrete", "concrete_smooth", (.40, .36, .32), .45)
        F.mat("plinth", "DarkPlinth", "wood_thin", albedo=(.03, .035, .04), rough=.6)
        F.mat("handle", "BrushedSteel", "sheet_metal", detail="brushed_metal.png", albedo=(.55, .55, .56), rough=.35, metal=.85)
        F.mat("wood", "PaleAsh", "wood_thin", "picket_wood_white", (.45, .34, .22), .6, grain=True)
        F.mat("wood_thick", "PaleAshSolid", "wood_thick", "picket_wood_white", (.45, .34, .22), .6, grain=True)
        F.mat("wood_dark", "AshDark", "wood_thin", "picket_wood_white", (.20, .13, .08), .6, grain=True)
        F.mat("metal", "SteelFrame", "sheet_metal", albedo=(.50, .50, .51), rough=.4, metal=.8)
        F.mat("appliance", "ApplianceWhite", "sheet_metal", "truck_paint_white", (.70, .68, .64), .35)
        F.mat("black_glass", "BlackGlass", "glass", albedo=(.012, .013, .015), rough=.12)
        F.mat("oven_glass", "OvenGlass", "glass", albedo=(.02, .022, .025), rough=.1, alpha=.85)
        F.mat("sink", "SinkSteel", "sheet_metal", detail="brushed_metal.png", albedo=(.52, .52, .53), rough=.3, metal=.9)
        F.mat("fab1", "SageGreyFabric", "fabric", detail="fabric_soft.png", albedo=(.17, .21, .18), rough=.88)
        F.mat("fab2", "CreamFabric", "fabric", detail="fabric_soft.png", albedo=(.55, .52, .45), rough=.88)
        F.mat("fab3", "ClayFabric", "fabric", detail="fabric_soft.png", albedo=(.45, .17, .08), rough=.88)
        F.mat("duvet", "DuvetSage", "fabric", detail="fabric_soft.png", albedo=(.27, .32, .27), rough=.9)
        F.mat("sheet", "SheetCream", "fabric", detail="fabric_soft.png", albedo=(.62, .60, .53), rough=.9)
        F.mat("pillow", "PillowWhite", "fabric", detail="fabric_soft.png", albedo=(.66, .65, .60), rough=.9)
        F.mat("throw", "ThrowClay", "fabric", detail="fabric_soft.png", albedo=(.42, .16, .08), rough=.9)
        F.mat("mattress", "MattressTicking", "fabric", detail="fabric_ripstop.png", albedo=(.58, .57, .53), rough=.9)
        F.mat("accent", "ClayAccent", "wood_thin", "fibercement_panel", (.50, .19, .09), .6)
        F.mat("leather", "SageLeather", "fabric", detail="leather_soft.png", albedo=(.20, .24, .19), rough=.55)
    elif s == "B":
        F.mat("carcass", "CreamCarcass", "wood_thin", "truck_paint_white", (.60, .55, .43), .6)
        F.mat("front", "CreamShaker", "wood_thin", "truck_paint_white", (.60, .55, .43), .55)
        F.mat("end", "CreamEndPanel", "wood_thin", "truck_paint_white", (.60, .55, .43), .6)
        F.mat("worktop", "OakWorktop", "wood_thick", "picket_wood_white", (.40, .23, .10), .55, grain=True)
        F.mat("plinth", "CreamPlinth", "wood_thin", "truck_paint_white", (.52, .47, .36), .6)
        F.mat("handle", "AntiqueBronze", "sheet_metal", detail="brushed_metal.png", albedo=(.22, .14, .07), rough=.4, metal=.8)
        F.mat("wood", "HoneyOak", "wood_thin", "picket_wood_white", (.42, .25, .11), .6, grain=True)
        F.mat("wood_thick", "HoneyOakSolid", "wood_thick", "picket_wood_white", (.42, .25, .11), .6, grain=True)
        F.mat("wood_dark", "OakDark", "wood_thin", "picket_wood_white", (.24, .13, .055), .6, grain=True)
        F.mat("metal", "BlackIron", "sheet_metal", albedo=(.035, .033, .03), rough=.5, metal=.6)
        F.mat("appliance", "RetroClay", "sheet_metal", "fibercement_panel", (.48, .17, .075), .35)
        F.mat("black_glass", "RangeBlack", "sheet_metal", albedo=(.02, .02, .022), rough=.3)
        F.mat("oven_glass", "OvenGlass", "glass", albedo=(.02, .022, .025), rough=.1, alpha=.85)
        F.mat("sink", "SinkCeramic", "plastic", "truck_paint_white", (.74, .72, .67), .22)
        F.mat("fab1", "ClaySofa", "fabric", detail="fabric_soft.png", albedo=(.40, .14, .065), rough=.88)
        F.mat("fab2", "OatmealFabric", "fabric", detail="fabric_soft.png", albedo=(.40, .34, .25), rough=.88)
        F.mat("fab3", "MustardFabric", "fabric", detail="fabric_soft.png", albedo=(.46, .30, .06), rough=.88)
        F.mat("duvet", "DuvetCream", "fabric", detail="fabric_soft.png", albedo=(.58, .53, .42), rough=.9)
        F.mat("sheet", "SheetOat", "fabric", detail="fabric_soft.png", albedo=(.52, .47, .38), rough=.9)
        F.mat("pillow", "PillowCream", "fabric", detail="fabric_soft.png", albedo=(.64, .60, .50), rough=.9)
        F.mat("throw", "KnitClay", "fabric", detail="fabric_ripstop.png", albedo=(.38, .13, .06), rough=.9)
        F.mat("mattress", "MattressTicking", "fabric", detail="fabric_ripstop.png", albedo=(.58, .56, .50), rough=.9)
        F.mat("accent", "ClayPaint", "wood_thin", "fibercement_panel", (.48, .17, .075), .6)
        F.mat("leather", "TanLeather", "fabric", detail="leather_soft.png", albedo=(.30, .15, .06), rough=.55)
    else:
        F.mat("carcass", "SlateCarcass", "wood_thin", "fibercement_panel", (.05, .06, .07), .6)
        F.mat("front", "SlateFront", "wood_thin", "fibercement_panel", (.05, .06, .07), .55)
        F.mat("end", "SlateEndPanel", "wood_thin", "fibercement_panel", (.05, .06, .07), .6)
        F.mat("worktop", "ConcreteWorktop", "concrete", "concrete_smooth", (.25, .25, .25), .7)
        F.mat("plinth", "BlackPlinth", "sheet_metal", albedo=(.02, .022, .025), rough=.5)
        F.mat("handle", "BlackSteel", "sheet_metal", detail="brushed_metal.png", albedo=(.02, .02, .022), rough=.45, metal=.6)
        F.mat("wood", "Walnut", "wood_thin", "picket_wood_white", (.13, .07, .038), .55, grain=True)
        F.mat("wood_thick", "WalnutSolid", "wood_thick", "picket_wood_white", (.13, .07, .038), .55, grain=True)
        F.mat("wood_dark", "WalnutDark", "wood_thin", "picket_wood_white", (.07, .04, .022), .55, grain=True)
        F.mat("metal", "BlackSteelFrame", "sheet_metal", albedo=(.025, .027, .03), rough=.45, metal=.6)
        F.mat("appliance", "Stainless", "sheet_metal", albedo=(.45, .45, .46), rough=.32, metal=.85)
        F.mat("black_glass", "BlackGlass", "glass", albedo=(.012, .013, .015), rough=.12)
        F.mat("oven_glass", "OvenGlass", "glass", albedo=(.02, .022, .025), rough=.1, alpha=.85)
        F.mat("sink", "SinkGraphite", "plastic", albedo=(.03, .032, .035), rough=.4)
        F.mat("fab1", "CharcoalFabric", "fabric", detail="fabric_soft.png", albedo=(.045, .05, .055), rough=.88)
        F.mat("fab2", "GreyFabric", "fabric", detail="fabric_soft.png", albedo=(.16, .16, .17), rough=.88)
        F.mat("fab3", "RustFabric", "fabric", detail="fabric_soft.png", albedo=(.32, .09, .04), rough=.88)
        F.mat("duvet", "DuvetCharcoal", "fabric", detail="fabric_soft.png", albedo=(.09, .095, .10), rough=.9)
        F.mat("sheet", "SheetGrey", "fabric", detail="fabric_soft.png", albedo=(.30, .30, .30), rough=.9)
        F.mat("pillow", "PillowGrey", "fabric", detail="fabric_soft.png", albedo=(.42, .42, .41), rough=.9)
        F.mat("throw", "ThrowRust", "fabric", detail="fabric_ripstop.png", albedo=(.30, .085, .035), rough=.9)
        F.mat("mattress", "MattressTicking", "fabric", detail="fabric_ripstop.png", albedo=(.55, .55, .53), rough=.9)
        F.mat("accent", "RustPaint", "wood_thin", "fibercement_panel", (.30, .09, .04), .6)
        F.mat("leather", "CognacLeather", "fabric", detail="leather_soft.png", albedo=(.25, .10, .04), rough=.5)
    F.mat("enamel", "OvenEnamel", "sheet_metal", albedo=(.03, .035, .045), rough=.4)
    F.mat("liner_white", "ApplianceLiner", "plastic", "truck_paint_white", (.66, .66, .64), .4)
    F.mat("grate", "CastIron", "metal_heavy", albedo=(.02, .02, .02), rough=.55, metal=.4)
    F.mat("rubber", "Rubber", "plastic", albedo=(.02, .02, .02), rough=.8)
