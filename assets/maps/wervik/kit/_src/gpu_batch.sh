#!/usr/bin/env bash
# Run one Krea2 raw batch (about ten images) while holding the shared GPU busy flag.
#   bash assets/maps/wervik/kit/_src/gpu_batch.sh roads|facades|roofs [extra generate_raws.py args]
# The flag is claimed atomically (noclobber) and removed afterwards only if it is still ours.
set -u
HERE="$(cd "$(dirname "$0")" && pwd)"
FLAG="${GPU_FLAG:-C:/Users/alexw/AppData/Local/Temp/claude/F--git-val-etf/2097aa01-5216-40bf-b3f2-abfa2a86e2fa/scratchpad/slots/gpu_busy}"
JOB="$1"; shift
until ( set -o noclobber; echo "wervik-mat $JOB $$ $(date)" > "$FLAG" ) 2>/dev/null; do sleep 10; done
echo "gpu flag claimed: $(cat "$FLAG")"
python "$HERE/generate_raws.py" --batch "$JOB" "$@"
STATUS=$?
if [ -f "$FLAG" ] && grep -q "wervik-mat $JOB $$ " "$FLAG"; then rm -f "$FLAG"; echo "gpu flag released"; fi
exit $STATUS
