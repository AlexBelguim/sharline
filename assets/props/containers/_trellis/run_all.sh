#!/bin/bash
# TRELLIS-based soft bags (2026-10-11 prop rebuild): the exact steps, from the repo root.
# Take the shared gpu_busy flag around the GPU steps (Krea2 and TRELLIS); one TRELLIS job at a time. The bake runs on
# the CPU. Work files (candidates, ~50 MB TRELLIS GLBs, bake textures) go to $WORK, outside the repo.
set -e
WORK=${WORK:-/tmp/bags}
BLENDER="C:/Program Files/Blender Foundation/Blender 5.2/blender.exe"
mkdir -p "$WORK/inputs"
# 1. Krea2 Turbo, no LoRA, 1024 x 1024, 8 steps, the trellis2 test's style suffix; three seeds each. Picks (copied to
#    assets/props/containers/_trellis/inputs/PICK_<id>.png): backpack_s23, duffel_bag_s23.
python assets/props/containers/_trellis/gen_inputs.py --seeds 11,23,37 --out-dir "$WORK/inputs"
# 2. TRELLIS.2 at template quality (1536 upsample; use --upsample 1024 when the game is running), 700k faces, seed 42.
for id in backpack duffel_bag; do
  python tools/trellis_gen.py --image "assets/props/containers/_trellis/inputs/PICK_$id.png" --out "$WORK/${id}_full.glb" \
    --seed 42 --faces 700000 --tex 2048
done
# 3. Game prop: voxel remesh, exterior cull, collapse, Smart UV, CPU rebake, lid cut and hinged, lined cavity, collision.
"$BLENDER" -b --factory-startup -P assets/props/containers/backpack/build_backpack.py -- "$WORK/backpack_full.glb" "$WORK"
"$BLENDER" -b --factory-startup -P assets/props/containers/duffel_bag/build_duffel_bag.py -- "$WORK/duffel_bag_full.glb" "$WORK"
# 4. Stage into the game.
python assets/maps/showhome_v3/deploy_props.py --ids backpack,duffel_bag
