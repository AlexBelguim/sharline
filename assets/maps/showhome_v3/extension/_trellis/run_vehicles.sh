#!/bin/bash
# TRELLIS placeholders for the extension (DIRECTION_LOG 11/19: placeholders only, never architecture).
#   bash assets/maps/showhome_v3/extension/_trellis/run_vehicles.sh <work dir> [id ...]
# Inputs: <work>/inputs/<pick>.png from gen_inputs.py. Each vehicle runs TRELLIS.2 (upsample 1024: the game and other
# agents share the GPU) and the shared game-budget pass (assets/props/vehicles/_trellis/process_vehicle.py), then its
# catalog row is appended (process_vehicle only replaces existing rows). Wrap every GPU step in the gpu_busy flag.
set -e
WORK=${1:?work dir}; shift
BLENDER="C:/Program Files/Blender Foundation/Blender 5.2/blender.exe"
GPU=${GPU_JOB:-}
# id : input pick : yaw : fit : triangle budget
SPECS="car_boot_open:car_boot_open_s11:0:x1.9:12000
excavator:excavator_s11:180:x2.5:16000
site_dumper:site_dumper_s11:180:x1.7:9000
mixer_truck:mixer_truck_s11:180:x2.5:15000
telehandler:telehandler_s11:180:x2.3:12000"
export VEH_WORK="$WORK/work"
mkdir -p "$VEH_WORK"
for spec in $SPECS; do
  IFS=: read -r id pick yaw fit tris <<< "$spec"
  if [ $# -gt 0 ] && [[ " $* " != *" $id "* ]]; then continue; fi
  [ -f "$WORK/inputs/$pick.png" ] || { echo "missing input $pick"; continue; }
  $GPU python tools/trellis_gen.py --image "$WORK/inputs/$pick.png" --out "$WORK/${id}_full.glb" \
    --seed 42 --faces 700000 --tex 2048 --upsample 1024
  $GPU "$BLENDER" -b --factory-startup -P assets/props/vehicles/_trellis/process_vehicle.py -- \
    "$id" "$WORK/${id}_full.glb" "$yaw" "$fit" "$tris" --catalog
  python - "$id" <<'EOF'
import json, sys
from pathlib import Path
pid = sys.argv[1]
cat = Path('assets/props/catalog.json')
data = json.loads(cat.read_text())
entry = json.loads((Path('assets/props/vehicles') / pid / 'metadata.json').read_text())
entry['tags'] = ['vehicles', 'showhome_v3', 'trellis_placeholder']
entry['source'] = 'TRELLIS.2 placeholder from an original Krea2 concept (extension/_trellis); remake properly later'
data['props'] = [r for r in data['props'] if r['id'] != pid] + [entry]
cat.write_text(json.dumps(data, indent=2) + '\n', encoding='utf8')
(Path('assets/props/vehicles') / pid / 'metadata.json').write_text(json.dumps(entry, indent=2) + '\n', encoding='utf8')
print('CATALOG', pid)
EOF
done
