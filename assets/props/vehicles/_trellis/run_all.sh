#!/bin/bash
# TRELLIS-first vehicles (2026-10-10 prop audit): the exact steps, from the repo root.
# Take the shared gpu_busy flag around every GPU step (Krea2, TRELLIS, the Cycles bake); one TRELLIS job at a time.
# Work files (candidates, 40-50 MB TRELLIS GLBs, bake textures) go to $WORK, outside the repo.
set -e
WORK=${WORK:-/tmp/veh}
BLENDER="C:/Program Files/Blender Foundation/Blender 5.2/blender.exe"
mkdir -p "$WORK/inputs"
# 1. Krea2 Turbo, no LoRA, 1024x1024, the trellis2 test's style suffix, front three-quarter view (two seeds each).
python assets/props/vehicles/_trellis/gen_inputs.py --only city_car,moving_truck,kerb_pod --seeds 11,23 \
  --out-dir "$WORK/inputs"
# 2. TRELLIS.2 full template quality except the upsample stage: 1024 instead of 1536 (1536 ran ComfyUI out of
#    VRAM while the game and another TRELLIS user shared the GPU), 2048 texture atlas, 700k faces, seed 42.
for pick in city_car_s11:city_car moving_truck_s11:moving_truck kerb_pod_s23:kerb_pod; do
  python tools/trellis_gen.py --image "$WORK/inputs/${pick%%:*}.png" --out "$WORK/${pick##*:}_full.glb" \
    --seed 42 --faces 700000 --tex 2048 --upsample 1024
done
# 3. Game budget and catalog export (same ids, front -Y): exterior cull, collapse, Smart UV, rebake, convex hulls.
#    The yaw is 0: these were run with 180, which process_vehicle.py ignored until 2026-10-11 (quaternion mode), and
#    the TRELLIS outputs already faced -Y. The yaw works now, so 0 reproduces the catalog assets.
export VEH_WORK="$WORK/work"
"$BLENDER" -b --factory-startup -P assets/props/vehicles/_trellis/process_vehicle.py -- \
  city_car "$WORK/city_car_full.glb" 0 x1.9 12000 --catalog
# (moving_truck was processed here in the first, 6.4 m pass: 180 x2.5 15000 with BAKE_RES=4096; step 5 replaced it.)
"$BLENDER" -b --factory-startup -P assets/props/vehicles/_trellis/process_vehicle.py -- \
  kerb_pod "$WORK/kerb_pod_full.glb" 0 x1.9 12000 --catalog
# 4. Stage into the game and refresh the assembled collision QA the map test compares against.
python assets/maps/showhome_v3/deploy_props.py --ids city_car,moving_truck,kerb_pod
"$BLENDER" -b --factory-startup -P assets/maps/showhome_v3/refresh_assembled_collision.py

# 5. 2026-10-11, the long truck. The first truck came out 6.4 m long (a front three-quarter view foreshortens it), and
#    the user wants the old mover's 10.5 m of cover back. TRELLIS.2's conditioning node takes one image (a batch is
#    encoded as separate conditionings, not fused views), so multi-view input is not available; the fix is a better
#    single reference. Four prompt rounds (truck_long_a..f, 45 images) at wide frames. Krea2 keeps real truck
#    proportions, so no image reached the asked 3.3-3.6:1 length:height (best 2.7:1); the picks were judged by the 3D
#    result instead. A high side three-quarter view that shows the roof gave TRELLIS the width (truck_long_f s11).
python assets/props/vehicles/_trellis/gen_inputs.py --only truck_long_f --seeds 11,23,37,51,67,79 --size 1536x640 \
  --out-dir "$WORK/inputs_long"
#    TRELLIS.2 at full template quality when the game is not running and VRAM is free (upsample 1536, 4096 atlas);
#    otherwise --upsample 1024 --tex 2048 as in step 2.
python tools/trellis_gen.py --image "$WORK/inputs_long/truck_long_f_s11_1536x640.png" --out "$WORK/truck_f11_full.glb" \
  --seed 42 --faces 700000 --tex 4096 --upsample 1536
#    Uniform fit to the old mover's 10.52 m on its footprint (AABB y -4.0 .. 6.52, so every placement keeps its spot),
#    cab at -Y (yaw 0 for this output), 15k triangles, 4096 base colour, four hulls along the length.
#    VEH_CPU_BAKE=1 bakes on the CPU (about 20 s), so the bake needs no gpu_busy flag.
BAKE_RES=4096 VEH_CPU_BAKE=1 "$BLENDER" -b --factory-startup -P assets/props/vehicles/_trellis/process_vehicle.py -- \
  moving_truck "$WORK/truck_f11_full.glb" 0 y10.52 15000 --offset-y=1.258 --catalog
python assets/maps/showhome_v3/deploy_props.py --ids moving_truck
"$BLENDER" -b --factory-startup -P assets/maps/showhome_v3/refresh_assembled_collision.py

# 6. 2026-10-11, the abandoned cars (DIRECTION_LOG 19: "cars left with open boots and doors"; TRELLIS placeholders
#    per DIRECTION_LOG 11). New ids, appended to the catalog with the "abandoned" tag. Krea2 as in step 1 but from a
#    REAR three-quarter view, so the open boot reads. Picks: city_car_open s11, estate_car_open s11,
#    city_car_open_b s11, burnt_car s5. burnt_car took three prompt rounds (seeds 11,23 / 31,47 / 5,61): Krea2 always
#    draws tyres, so process_vehicle presses them onto the rims instead (VEH_DEFLATE below).
python assets/props/vehicles/_trellis/gen_inputs.py --only city_car_open,estate_car_open,city_car_open_b --seeds 11,23 \
  --out-dir "$WORK/inputs_open"
python assets/props/vehicles/_trellis/gen_inputs.py --only burnt_car --seeds 5,61 --out-dir "$WORK/inputs_open"
#    TRELLIS.2 at upsample 1536 (the game was not running; one job at a time under the gpu_busy flag), 2048 atlas.
#    TRELLIS mirrors an open door to both sides: the hatchback, the estate and the microcar have both doors open.
for pick in city_car_open_s11:city_car_open estate_car_open_s11:estate_car_open burnt_car_s5:burnt_car \
            city_car_open_b_s11:city_car_open_b; do
  python tools/trellis_gen.py --image "$WORK/inputs_open/${pick%%:*}.png" --out "$WORK/${pick##*:}_full.glb" \
    --seed 42 --faces 700000 --tex 2048 --upsample 1536
done
#    All four come out front -Y (yaw 0), 12k triangles. Explicit hulls (hulls/<id>.json, prop metres after placing)
#    keep the open boot, the raised hatch / tailgate and the open doors out of the body hulls: the boot gets a floor,
#    side walls (and a roof on the estate), the lid and each door a thin hull of its own. The burnt shell's empty
#    window band has no hull, so it can be seen and shot through.
P=assets/props/vehicles/_trellis/process_vehicle.py
H=assets/props/vehicles/_trellis/hulls
export VEH_TAGS=abandoned
export VEH_NOTE="TRELLIS.2 image-to-3D from an original Krea2 concept (rear three-quarter view), 2026-10-11 abandoned cars (DIRECTION_LOG 19); a placeholder per DIRECTION_LOG 11"
VEH_HULLS=$H/city_car_open.json "$BLENDER" -b --factory-startup -P $P -- \
  city_car_open "$WORK/city_car_open_full.glb" 0 y3.9 12000 --catalog
VEH_HULLS=$H/estate_car_open.json "$BLENDER" -b --factory-startup -P $P -- \
  estate_car_open "$WORK/estate_car_open_full.glb" 0 y4.5 12000 --catalog
#    burnt_car: fit by width (4.0 m long); the tyre band around each axle (y -1.26 / 1.122, radius 0.30, |x| > 0.62)
#    is pressed from the 0.20 m rim outward to 30 %, and the shell drops 7 cm onto the rims.
VEH_HULLS=$H/burnt_car.json VEH_DEFLATE="-1.26,1.122,0.30,0.62,0.20,0.3" "$BLENDER" -b --factory-startup -P $P -- \
  burnt_car "$WORK/burnt_car_full.glb" 0 x1.8 12000 --catalog
#    city_car_open_b: its +X door opens wider than the mirrored -X one, so the body is re-centred on X (+0.171 m).
VEH_HULLS=$H/city_car_open_b.json VEH_XSHIFT=0.171 "$BLENDER" -b --factory-startup -P $P -- \
  city_car_open_b "$WORK/city_car_open_b_full.glb" 0 y3.0 12000 --catalog
unset VEH_TAGS VEH_NOTE
#    Review sheet: assets/props/vehicles/_trellis/abandoned_cars_sheet.png. Not staged into the game here: deploy with
#    deploy_props.py --ids city_car_open,estate_car_open,burnt_car,city_car_open_b when they are placed.

# 7. 2026-10-11, the 2060s EV vehicle set (reference first: the user picks from a sheet before TRELLIS).
#    Krea2 references (no LoRA, the EV/TOY/DARK wording in gen_inputs.py), 1344x768, a few seeds per prompt; the sheets
#    and the picks are in art/props_audit/vehicles/*_refs.jpg and inputs/PICK_*.png.
python assets/props/vehicles/_trellis/gen_inputs.py --only suv_car_d,suv_car_e --seeds 11,23,37 --size 1344x768 --out-dir "$WORK/refs"
python assets/props/vehicles/_trellis/gen_inputs.py --only suv_car_open,sedan_car_a,sedan_car_b,pickup_truck_a,pickup_truck_b,panel_van_a,panel_van_b,bulldozer_a,bulldozer_b \
  --seeds 11,23,37 --size 1344x768 --out-dir "$WORK/refs"
#    TRELLIS.2 seed 42 on each pick: upsample 1536 when the game is not running (suv_car, suv_car_open, sedan_car,
#    pickup_truck); 1024 for panel_van and bulldozer (ComfyUI crashed in the remesh step at 1536).
for pick in suv_car_e_s11:suv suv_car_open_s23:suvopen sedan_car_b_s37:sedan pickup_truck_b_s37:pickup; do
  python tools/trellis_gen.py --image "$WORK/refs/${pick%%:*}_1344x768.png" --out "$WORK/${pick##*:}_full.glb" \
    --seed 42 --faces 700000 --tex 4096 --upsample 1536
done
for pick in panel_van_b_s37:van bulldozer_b_s37:dozer; do
  python tools/trellis_gen.py --image "$WORK/refs/${pick%%:*}_1344x768.png" --out "$WORK/${pick##*:}_full.glb" \
    --seed 42 --faces 700000 --tex 4096 --upsample 1024
done
#    Game budget (CPU bake), collision mode from MODES in process_vehicle.py (car, car_door, pickup, dozer), tyres at 0.
export BAKE_RES=4096 VEH_CPU_BAKE=1
"$BLENDER" -b --factory-startup -P $P -- suv_car "$WORK/suv_full.glb" 0 y4.4 12000 --catalog
VEH_HULLS=$H/suv_car_open.json "$BLENDER" -b --factory-startup -P $P -- suv_car_open "$WORK/suvopen_full.glb" 0 y4.4 12000 --catalog
"$BLENDER" -b --factory-startup -P $P -- sedan_car "$WORK/sedan_full.glb" 0 y4.6 12000 --catalog
"$BLENDER" -b --factory-startup -P $P -- pickup_truck "$WORK/pickup_full.glb" 0 y5.3 13000 --catalog
"$BLENDER" -b --factory-startup -P $P -- panel_van "$WORK/van_full.glb" 0 y4.8 13000 --catalog --belt-zone=0.02,0.08
"$BLENDER" -b --factory-startup -P $P -- bulldozer "$WORK/dozer_full.glb" 0 y6.2 15000 --catalog
#    Colours: recolour.py masks the body paint in UV space (variants/<id>.json) and build_variant.py exports each colour
#    as its own catalog id sharing the mesh (the game has no per-instance texture swap). A variant whose id equals the
#    base repaints it in place (suv_car_open to suv_car's sage, panel_van to the palette slate, bulldozer to mustard).
for base in suv_car suv_car_open sedan_car pickup_truck panel_van bulldozer; do
  python assets/props/vehicles/_trellis/recolour.py "$VEH_WORK/tex/${base}_trellis_basecolor.jpg" "$WORK/var_$base" \
    assets/props/vehicles/_trellis/variants/$base.json
  for v in $(python -c "import json; print(' '.join(json.load(open('assets/props/vehicles/_trellis/variants/$base.json'))['variants']))"); do
    "$BLENDER" -b --factory-startup -P assets/props/vehicles/_trellis/build_variant.py -- $base $v "$WORK/var_$base/$v.jpg"
  done
done
python assets/maps/showhome_v3/deploy_props.py --ids suv_car,suv_car_clay,suv_car_slate,suv_car_cream,suv_car_red,suv_car_open,sedan_car,sedan_car_slate,sedan_car_sage,sedan_car_graphite,pickup_truck,pickup_truck_sage,pickup_truck_slate,pickup_truck_cream,panel_van,panel_van_sage,panel_van_clay,panel_van_cream,bulldozer
#    Check: blender ... check_tyres.py -- game/assets/props/vehicles/*/<id>.glb (tyre or track contact at Z = 0).
