#!/bin/bash
# usage: bash run.sh <style folder> <command> [variant] [fast]
# commands: capital town field forest land sea | near-<kind> | map | set | compare | blend.   At most 6 Blenders run at once.
cd "$(dirname "$0")" || exit 1
id="$1"; [ -f "$id/style.py" ] || { echo "no $id/style.py"; exit 1; }
mkdir -p locks "$id/out"; slot=""; slots="6 5 4 3 2 1"; case "$id" in 17|15|09|03|20) slots="1 2";; esac      # the chosen styles go first
for try in $(seq 1 900); do
  for i in $slots; do
    if mkdir "locks/$i" 2>/dev/null; then slot="locks/$i"; break; fi
    if [ -n "$(find "locks/$i" -maxdepth 0 -mmin +6 2>/dev/null)" ]; then rmdir "locks/$i" 2>/dev/null; fi
  done
  [ -n "$slot" ] && break; sleep 0.$((RANDOM % 8 + 2))
done
[ -n "$slot" ] || { echo "no free slot"; exit 1; }
trap 'rmdir "$slot" 2>/dev/null' EXIT INT TERM
log="$id/out/log-$2-$$.txt"
env -u PYTHONHOME -u PYTHONPATH timeout 280 "/c/Program Files/Blender Foundation/Blender 5.3/blender.exe" --background --factory-startup --python-exit-code 3 --python lab.py -- "$id" "$2" "$3" "$4" > "$log" 2>&1
code=$?
grep -A60 -E "^(REPORT|FAILED|PRINT)" "$log" | grep -v -E "^(Blender |Info:|Fra:|$)" | head -80
[ $code -eq 124 ] && echo "stopped after 280 s: too slow"
rm -f "$log"; exit $code
