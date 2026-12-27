#!/bin/bash
# usage: bash page/export.sh [capital|town|field]   all six races, one after the other, into page/<kind>s.json; without a word all three kinds. patch: the joined fields, page/patches.json
cd "$(dirname "$0")/.." || exit 1
if [ "$1" = patch ]; then for d in base white-shell saucer-monument stealth-keep desert-fortress tether; do bash patch.sh $d export-patch || exit 1; done; exit; fi
for k in ${1:-capital town field}; do for d in base white-shell saucer-monument stealth-keep desert-fortress tether; do bash run.sh $d export-$k || exit 1; done; done
