#!/usr/bin/env bash
# Starts the app in the running emulator and keeps a picture of one scene in build/look.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")"
app=co.dimm.krateron
mkdir -p build/look
adb install -r build/outputs/apk/debug/krateron-debug.apk
adb shell am start -W -n "$app/.Main" --es scene palette
sleep 3
adb exec-out screencap -p > build/look/palette.png
adb shell pidof "$app" || { adb logcat -d -b crash; exit 1; }
adb logcat -d -s Krateron | grep "made in" # how long the song took
