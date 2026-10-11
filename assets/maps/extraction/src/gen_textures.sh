#!/bin/bash
# Generates the extraction map's terrain textures with the local Krea2 model (tools/comfy_gen.py, --tileable, no
# LoRA). Waits for the shared GPU flag, holds it while generating and removes it afterwards.
#   bash gen_textures.sh <flag dir> [name ...]
# Raw images go to assets/maps/extraction/textures/_src/raw/<name>.png; make_textures.py turns them into game
# textures (normal maps, sizes).
set -u
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../../.." && pwd)"
FLAGS="$1"; shift
OUT="$HERE/../textures/_src/raw"
mkdir -p "$OUT"
STYLE="stylized hand-painted game texture, painterly brush strokes, soft muted natural colours, evenly lit, flat diffuse lighting, no cast shadows, no borders, no frame, no objects, no text"
declare -A P
P[meadow]="Top-down view of a rough country meadow, short wild grass with clover and tiny weeds, $STYLE"
P[wheat_rows]="Top-down view straight down onto a ripe wheat field, dense golden wheat stalks and ears in straight parallel rows running vertically, $STYLE"
P[maize_rows]="Top-down view straight down onto a maize field, straight parallel rows of green maize leaves running vertically with brown soil strips between the rows, $STYLE"
P[ploughed]="Top-down view straight down onto a freshly ploughed field, straight parallel furrows running vertically, brown clay soil clods, $STYLE"
P[forest_floor]="Top-down view of a forest floor, fallen brown leaves, pine needles, small moss patches and twigs, $STYLE"
P[riprap]="Top-down view of a riverbank revetment made of large grey angular rocks packed together with dark gaps and a little moss, $STYLE"
NAMES=("$@")
[ ${#NAMES[@]} -eq 0 ] && NAMES=(meadow wheat_rows maize_rows ploughed forest_floor riprap)
while [ -e "$FLAGS/gpu_busy" ]; do sleep 10; done
touch "$FLAGS/gpu_busy"
trap 'rm -f "$FLAGS/gpu_busy"' EXIT INT TERM
seed=4100
for n in "${NAMES[@]}"; do
  seed=$((seed + 17))
  [ -s "$OUT/$n.png" ] && { echo "have $n"; continue; }
  echo "generating $n"
  python "$ROOT/tools/comfy_gen.py" --prompt "${P[$n]}" --out "$OUT/$n.png" --w 1024 --h 1024 --seed $seed --tileable \
    || echo "FAILED $n"
done
echo done
