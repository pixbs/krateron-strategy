#!/usr/bin/env bash
# Starts the app in a new simulator and keeps a picture of one scene in build/look.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")"
mkdir -p build/look
phone="$(xcrun simctl create look "iPhone 18 Pro")"
xcrun simctl bootstatus "$phone" -b
xcrun simctl install "$phone" build/Build/Products/Release-iphonesimulator/Krateron.app
xcrun simctl launch "$phone" co.dimm.krateron -scene turn
sleep 5
xcrun simctl io "$phone" screenshot build/look/turn.png
xcrun simctl spawn "$phone" log show --last 2m --style compact --predicate 'subsystem == "co.dimm.krateron"' | grep "made in" # how long the song took
xcrun simctl terminate "$phone" co.dimm.krateron # fails if the app ended by itself
