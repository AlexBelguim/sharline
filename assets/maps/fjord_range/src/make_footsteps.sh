#!/bin/bash
# The fjord range's footsteps on snow and ice (DIRECTION_LOG 36), processed from the game's own steps with ffmpeg
# (no new recordings): snow = the gravel steps a little lower, softer and duller (a packed crunch); ice = the concrete
# steps a little higher and thinner, with a short glassy flutter.
#
# Run from the repository root:  bash assets/maps/fjord_range/src/make_footsteps.sh
set -e
FFMPEG="${FFMPEG:-/c/ffmpeg/ffmpeg}"
DIR="game/assets/audio/movement"
for i in 1 2 3; do
  rate=$("${FFMPEG%ffmpeg}ffprobe" -v error -select_streams a:0 -show_entries stream=sample_rate -of csv=p=0 "$DIR/step_gravel_$i.ogg")
  "$FFMPEG" -hide_banner -loglevel error -y -i "$DIR/step_gravel_$i.ogg" \
    -af "asetrate=$((rate * 88 / 100)),aresample=$rate,highpass=f=110,lowpass=f=3000,acompressor=threshold=-18dB:ratio=3:attack=2:release=60,volume=1.15" \
    -c:a libvorbis -q:a 5 "$DIR/step_snow_$i.ogg"
  rate=$("${FFMPEG%ffmpeg}ffprobe" -v error -select_streams a:0 -show_entries stream=sample_rate -of csv=p=0 "$DIR/step_concrete_$i.ogg")
  "$FFMPEG" -hide_banner -loglevel error -y -i "$DIR/step_concrete_$i.ogg" \
    -af "asetrate=$((rate * 114 / 100)),aresample=$rate,highpass=f=380,aecho=0.7:0.45:14|23:0.28|0.16,volume=0.9" \
    -c:a libvorbis -q:a 5 "$DIR/step_ice_$i.ogg"
done
ls -la "$DIR"/step_snow_*.ogg "$DIR"/step_ice_*.ogg
