#!/bin/sh
# Runs a gun build in headless Blender through the PC's GPU queue: blender_run.sh <script.py> [args...]
s="$1"; shift
exec node F:/git/host-agent/tools/with-slot.mjs --gpu-light --label "gun bake $(basename "$s")" -- \
  "C:/Program Files/Blender Foundation/Blender 5.2/blender.exe" -b --factory-startup --python-exit-code 1 -P "$s" -- "$@"
