#!/bin/sh
# AppStream metadata for the AppImage, made from the Flatpak's metainfo so the description,
# screenshots and links live in one file. The AppImage catalog (appimage.github.io) reads it
# from usr/share/metainfo/<desktop file name>.appdata.xml; without it the catalog shows only the
# desktop entry's one-line comment. Tauri runs this as beforeBundleCommand (from app/).
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
version=$(grep -m1 -E '^version *= *"' "$root/Cargo.toml" | cut -d'"' -f2)
date=$(date -u -d "@${SOURCE_DATE_EPOCH:-$(date +%s)}" +%F)
out="$root/target/appimage/pd200x-control.appdata.xml"
mkdir -p "$(dirname "$out")"
# Tauri names the AppImage's desktop entry after productName, not after the Flatpak id.
sed -E \
  -e 's|<launchable type="desktop-id">[^<]*</launchable>|<launchable type="desktop-id">pd200x-control.desktop</launchable>|' \
  -e "s|<release version=\"[^\"]*\" date=\"[^\"]*\"/>|<release version=\"$version\" date=\"$date\"/>|" \
  "$root/flatpak/io.github.firsttris.pd200x-control.metainfo.xml" > "$out"
grep -q '<launchable type="desktop-id">pd200x-control.desktop</launchable>' "$out"
grep -q "<release version=\"$version\"" "$out"
