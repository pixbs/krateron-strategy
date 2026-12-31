#!/usr/bin/env bash
# Game Center and iCloud live in the signature. The archive has none, and the export drops them without a word.
#   entitlements.sh sign <app> <file of entitlements> <team>   a signature without a certificate that holds them
#   entitlements.sh check <app> <team>                         fails if the signature lacks one of them
set -euo pipefail

app="$2"
team="${!#}"
id="$(/usr/libexec/PlistBuddy -c 'Print :CFBundleIdentifier' "$app/Info.plist")"
held="$(mktemp)"
trap 'rm -f "$held"' EXIT

wants() {
  local found
  found="$(/usr/libexec/PlistBuddy -c "Print :$1" "$held" 2> /dev/null)" || found=nothing
  [ "$found" = "$2" ] || { echo "::error::$1 is $found in $app, wanted $2"; exit 1; }
  echo "$1 $found"
}

case "$1" in
  sign)
    # Only a real signature fills in the team.
    sed -e "s/\$(TeamIdentifierPrefix)/$team./" -e "s/\$(CFBundleIdentifier)/$id/" "$3" > "$held"
    codesign --force --sign - --entitlements "$held" "$app"
    ;;
  check)
    codesign --verify --strict "$app"
    codesign -d --entitlements - --xml "$app" > "$held" 2> /dev/null
    wants com.apple.developer.game-center true
    wants com.apple.developer.ubiquity-kvstore-identifier "$team.$id"
    ;;
  *)
    echo "sign or check, not $1" >&2
    exit 1
    ;;
esac
