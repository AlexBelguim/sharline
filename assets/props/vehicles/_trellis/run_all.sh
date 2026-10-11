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
export VEH_WORK="$WORK/work"
"$BLENDER" -b --factory-startup -P assets/props/vehicles/_trellis/process_vehicle.py -- \
  city_car "$WORK/city_car_full.glb" 180 x1.9 12000 --catalog
BAKE_RES=4096 "$BLENDER" -b --factory-startup -P assets/props/vehicles/_trellis/process_vehicle.py -- \
  moving_truck "$WORK/moving_truck_full.glb" 180 x2.5 15000 --catalog
"$BLENDER" -b --factory-startup -P assets/props/vehicles/_trellis/process_vehicle.py -- \
  kerb_pod "$WORK/kerb_pod_full.glb" 180 x1.9 12000 --catalog
# 4. Stage into the game and refresh the assembled collision QA the map test compares against.
python assets/maps/showhome_v3/deploy_props.py --ids city_car,moving_truck,kerb_pod
"$BLENDER" -b --factory-startup -P assets/maps/showhome_v3/refresh_assembled_collision.py
