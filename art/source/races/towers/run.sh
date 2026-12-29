#!/bin/bash
# bash run.sh [export] eye-pillars ...   draws tower and high tower of each from six sides into out/<name>.png; "export" writes page/towers.json too. BLENDER: the program, if `blender` is not on the path
cd "$(dirname "$0")" || exit 1
env -u PYTHONHOME -u PYTHONPATH "${BLENDER:-blender}" --background --factory-startup --python lab.py -- "$@" 2>&1 | grep -A12 -E "^(REPORT|FAILED|Error|Traceback)" | grep -v -E "^(Blender |Info:|--|$)"
