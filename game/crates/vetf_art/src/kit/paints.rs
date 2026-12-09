//! The kit pieces' own paints (not in Harbour's `Paint` enum: a kit piece names its colours here). Trim never
//! shares a plane with another paint: backs are sunk, ends inset (design/maps/KIT_LIFT_SOURCES.md).

use crate::harbour::{Paint, PaintDef};

macro_rules! paint {
    ($id:ident, $name:literal, $rgb:expr) => {
        pub const $id: Paint = Paint::Own(&PaintDef { name: $name, srgb: $rgb, ..PaintDef::BASE });
    };
    ($id:ident, $name:literal, $rgb:expr, $($field:ident: $value:expr),+) => {
        pub const $id: Paint = Paint::Own(&PaintDef { name: $name, srgb: $rgb, $($field: $value,)+ ..PaintDef::BASE });
    };
}

paint!(STEEL, "kit.steel", [112, 120, 132]);
paint!(ROCK_SAND, "kit.rock_sand", [186, 150, 112]);
paint!(ROCK_SAND_DARK, "kit.rock_sand_dark", [150, 114, 84]);
paint!(SAND, "kit.sand", [214, 190, 140]);
paint!(SAND_SHADE, "kit.sand_shade", [190, 164, 116]);
paint!(BRICK, "kit.brick", [164, 88, 62]);
paint!(BRICK_DARK, "kit.brick_dark", [124, 66, 50]);
paint!(RENDER, "kit.render", [216, 206, 186]);
paint!(STEEL_DARK, "kit.steel_dark", [70, 76, 88]);
paint!(GALV, "kit.galv", [168, 176, 184]);
paint!(CAB, "kit.cab", [205, 122, 58]);
paint!(CAB_TRIM, "kit.cab_trim", [236, 232, 220]);
paint!(SHUTTER, "kit.shutter", [150, 92, 50]);
paint!(GLASS, "kit.glass", [150, 200, 220], alpha: 0.42, roughness: 0.2);
paint!(LAMP, "kit.lamp", [255, 240, 200], glow: 3.0);
paint!(WOOD, "kit.wood", [176, 132, 86]);
paint!(WOOD_DARK, "kit.wood_dark", [128, 92, 60]);
paint!(RUBBER, "kit.rubber", [52, 54, 62]);
paint!(RUBBER_SHEEN, "kit.rubber_sheen", [78, 82, 94]);
paint!(GROUND_SHEET, "kit.ground_sheet", [92, 104, 96]);
paint!(HOSE, "kit.hose", [200, 96, 40]);
paint!(PUMP, "kit.pump", [220, 180, 50]);
paint!(SOCK_ORANGE, "kit.sock_orange", [240, 120, 40]);
paint!(SOCK_WHITE, "kit.sock_white", [240, 240, 236]);
paint!(SNOW, "kit.snow", [232, 238, 246]);
paint!(SNOW_SHADE, "kit.snow_shade", [196, 210, 230]);
paint!(PIT, "kit.pit", [150, 172, 204]);
paint!(TARP, "kit.tarp", [70, 110, 160]);
paint!(TARP_DARK, "kit.tarp_dark", [52, 84, 128]);
paint!(ICE, "kit.ice", [190, 220, 236]);
paint!(BRINE, "kit.brine", [176, 160, 152]);
paint!(BRINE_DARK, "kit.brine_dark", [142, 120, 112]);
paint!(HULL_GREY, "kit.hull_grey", [150, 156, 150]);
paint!(HULL_DARK, "kit.hull_dark", [88, 92, 96]);
paint!(EYE_DEAD, "kit.eye_dead", [64, 96, 104]);
paint!(SCORCH, "kit.scorch", [58, 52, 54], alpha: 0.85);
paint!(SCORCH_SOFT, "kit.scorch_soft", [70, 64, 64], alpha: 0.4);
paint!(GOUGE, "kit.gouge", [74, 72, 80]);
paint!(GOUGE_WALL, "kit.gouge_wall", [108, 110, 124]);
paint!(PACK, "kit.pack", [120, 124, 84]);
paint!(DIRT, "kit.dirt", [120, 104, 88]);
paint!(BARK, "kit.bark", [118, 92, 70]);
paint!(BARK_DARK, "kit.bark_dark", [88, 68, 54]);
paint!(SOIL, "kit.soil", [112, 88, 66]);
paint!(SOIL_DARK, "kit.soil_dark", [82, 64, 52]);
paint!(PINE, "kit.pine", [72, 122, 88]);
paint!(PINE_DARK, "kit.pine_dark", [54, 98, 76]);
paint!(PINE_PALE, "kit.pine_pale", [98, 142, 96]);
paint!(NEEDLE_DEAD, "kit.needle_dead", [156, 122, 78]);
paint!(CONCRETE, "kit.concrete", [176, 174, 166]);
paint!(PIPE, "kit.pipe", [86, 150, 150]);
paint!(VALVE, "kit.valve", [214, 86, 70]);
paint!(WIRE, "kit.wire", [70, 74, 84]);
paint!(PACKED, "kit.packed", [196, 204, 218]);
paint!(PACKED_DARK, "kit.packed_dark", [150, 162, 186]);
paint!(PACKED_TRACK, "kit.packed_track", [104, 116, 142]);
paint!(GRAVEL, "kit.gravel", [128, 118, 104]);
paint!(GRAVEL_DARK, "kit.gravel_dark", [98, 90, 80]);
paint!(GRAVEL_TRACK, "kit.gravel_track", [70, 64, 58]);
paint!(ASPHALT, "kit.asphalt", [50, 52, 58]);
paint!(ASPHALT_DARK, "kit.asphalt_dark", [38, 40, 45]);
paint!(ASPHALT_TRACK, "kit.asphalt_track", [26, 27, 31]);
paint!(REFLECTOR, "kit.reflector", [250, 250, 240], glow: 1.2);
paint!(TYRE, "kit.tyre", [38, 40, 46]);
paint!(SACK, "kit.sack", [206, 188, 150]);
paint!(SACK_DARK, "kit.sack_dark", [172, 150, 116]);
paint!(TARP_OLIVE, "kit.tarp_olive", [110, 120, 78]);
paint!(TENT_SHADE, "kit.tent_shade", [176, 100, 46]);
paint!(TENT_DOOR, "kit.tent_door", [60, 56, 58]);
paint!(HULL_TOP, "kit.hull_top", [226, 110, 40]);
paint!(HULL_LOW, "kit.hull_low", [176, 80, 34]);
paint!(HULL_IN, "kit.hull_in", [222, 216, 200]);
paint!(RUST, "kit.rust", [148, 86, 58]);
paint!(RUST_DARK, "kit.rust_dark", [98, 62, 48]);
paint!(FADED_RED, "kit.faded_red", [170, 96, 88]);
paint!(BEACON, "kit.beacon", [255, 176, 40], glow: 2.5);
paint!(BEACON_OFF, "kit.beacon_off", [150, 104, 40]);
paint!(BELL, "kit.bell", [186, 160, 96]);
paint!(CRATE_GREEN, "kit.crate_green", [96, 118, 86]);
paint!(LUG_A, "kit.lug_a", [58, 70, 96]);
paint!(LUG_B, "kit.lug_b", [150, 60, 56]);
paint!(LUG_C, "kit.lug_c", [70, 110, 100]);
paint!(LUG_D, "kit.lug_d", [200, 170, 90]);
paint!(LUG_E, "kit.lug_e", [62, 62, 68]);
paint!(LUG_F, "kit.lug_f", [168, 150, 136]);
pub const LUGGAGE: [Paint; 6] = [LUG_A, LUG_B, LUG_C, LUG_D, LUG_E, LUG_F];
paint!(WINDOW, "kit.window", [70, 96, 120], alpha: 0.8);
paint!(RIB, "kit.rib", [150, 84, 60]);
paint!(ROPE, "kit.rope", [236, 200, 90]);
paint!(FLAG, "kit.flag", [255, 96, 28], glow: 0.5);
paint!(TAPE_WHITE, "kit.tape_white", [250, 250, 244], glow: 0.3);
paint!(CAP_BLUE, "kit.cap_blue", [40, 130, 240], glow: 0.5);
paint!(MESH_WIRE, "kit.mesh_wire", [132, 144, 150]);
paint!(MESH_SHEET, "kit.mesh_sheet", [170, 182, 188], alpha: 0.12);
paint!(BOOTH, "kit.booth", [226, 224, 214]);
paint!(BOOTH_BAND, "kit.booth_band", [64, 110, 160]);
paint!(BOOM_RED, "kit.boom_red", [210, 64, 56]);
paint!(DIRT_DARK, "kit.dirt_dark", [96, 82, 70]);
paint!(PACK_DARK, "kit.pack_dark", [92, 96, 66]);
paint!(PIT_FLOOR, "kit.pit_floor", [128, 150, 186]);
paint!(WOOD_PALE, "kit.wood_pale", [198, 160, 112]);
paint!(BLD_CREAM, "kit.bld_cream", [226, 210, 178]);
paint!(BLD_TEAL, "kit.bld_teal", [98, 168, 164]);
paint!(BLD_CORAL, "kit.bld_coral", [220, 130, 106]);
paint!(BLD_SAND, "kit.bld_sand", [212, 182, 138]);
paint!(BLD_GREY, "kit.bld_grey", [162, 166, 170]);
paint!(BLD_WHITE, "kit.bld_white", [232, 230, 222]);
paint!(BLD_BRICK, "kit.bld_brick", [170, 94, 74]);
paint!(BLD_GREEN, "kit.bld_green", [130, 160, 118]);
paint!(BLD_BLUE, "kit.bld_blue", [118, 148, 186]);
paint!(BLD_LINE, "kit.bld_line", [98, 100, 108]);
paint!(BLD_TILE, "kit.bld_tile", [178, 88, 64]);
paint!(BLD_SLATE, "kit.bld_slate", [86, 96, 114]);
paint!(BLD_SHEET, "kit.bld_sheet", [146, 156, 158]);
paint!(BLD_ROOF_GREEN, "kit.bld_roof_green", [92, 128, 108]);
paint!(BLD_DECK, "kit.bld_deck", [132, 130, 124]);
paint!(BLD_BOARDS, "kit.bld_boards", [176, 136, 92]);
paint!(BLD_SCREED, "kit.bld_screed", [150, 150, 146]);
paint!(BLD_DOOR_RED, "kit.bld_door_red", [176, 62, 54]);
paint!(BLD_DOOR_BLUE, "kit.bld_door_blue", [58, 98, 148]);
paint!(BLD_DOOR_GREEN, "kit.bld_door_green", [62, 118, 92]);
paint!(BLD_DOOR_WOOD, "kit.bld_door_wood", [142, 96, 58]);
paint!(SCREEN_TEAL, "kit.screen_teal", [70, 214, 196], glow: 1.4);
paint!(SCREEN_INK, "kit.screen_ink", [30, 84, 92]);
paint!(BEAM_CORE, "kit.beam_core", [170, 240, 255], glow: 2.2);
paint!(ESTOP, "kit.estop", [214, 52, 46]);
paint!(POD_HULL, "kit.pod_hull", [184, 188, 190]);
paint!(POD_DARK, "kit.pod_dark", [52, 54, 66]);
paint!(SOOT, "kit.soot", [74, 70, 72]);

/// A colour per physical material, for the kit sheet's material key (`penetration.ron`'s ids).
pub fn material_key(phys: &str) -> Paint {
    paint!(K_GLASS, "key.glass", [90, 200, 240]);
    paint!(K_WOOD_THIN, "key.wood_thin", [214, 170, 110]);
    paint!(K_WOOD_THICK, "key.wood_thick", [150, 100, 56]);
    paint!(K_SHEET, "key.sheet_metal", [160, 170, 190]);
    paint!(K_HEAVY, "key.metal_heavy", [84, 92, 112]);
    paint!(K_CONCRETE, "key.concrete", [190, 186, 176]);
    paint!(K_PLASTIC, "key.plastic", [236, 120, 60]);
    paint!(K_FABRIC, "key.fabric", [200, 110, 190]);
    paint!(K_SNOW, "key.snow", [240, 244, 250]);
    paint!(K_ICE, "key.ice", [150, 226, 230]);
    paint!(K_FOLIAGE, "key.foliage", [110, 180, 90]);
    paint!(K_SOIL, "key.soil", [140, 110, 80]);
    paint!(K_OTHER, "key.other", [236, 80, 90]);
    match phys {
        "glass" | "glass_tough" => K_GLASS,
        "wood_thin" => K_WOOD_THIN,
        "wood_thick" => K_WOOD_THICK,
        "sheet_metal" | "cladding" => K_SHEET,
        "metal_heavy" => K_HEAVY,
        "concrete" | "brick" | "drywall" | "asphalt" | "paving" => K_CONCRETE,
        "plastic" => K_PLASTIC,
        "fabric" => K_FABRIC,
        "snow" => K_SNOW,
        "ice" | "water" => K_ICE,
        "foliage_thin" | "foliage_dense" | "grass" => K_FOLIAGE,
        "soil" | "gravel" | "sand" => K_SOIL,
        _ => K_OTHER,
    }
}
