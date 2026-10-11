#!/bin/bash
# TRELLIS-first vehicles (2026-10-10 prop audit): the exact steps, from the repo root.
# Take the shared gpu_busy flag around every GPU step (Krea2, TRELLIS, the Cycles bake); one TRELLIS job at a time.
# Work files (candidates, 40-50 MB TRELLIS GLBs, bake textures) go to $WORK, outside the repo.
set -e
WORK=${WORK:-/tmp/veh}
BLENDER="C:/Program Files/Blender Foundation/Blender 5.2/blender.exe"
mkdir -p "$WORK/inputs"
# 1. Krea2 Turbo, no LoRA, 1024x1024, the trellis2 test's style suffix, front three-quarter view (two seeds each).
python assets/props/vehicles/_trellis/gen_inputs.py --seeds 11,23 --out-dir "$WORK/inputs"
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
