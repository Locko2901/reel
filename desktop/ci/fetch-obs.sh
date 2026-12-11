#!/usr/bin/env bash
# Usage: fetch-obs.sh windows|sources|linux|zip <folder>; zip prints the cached zip's path.
set -euo pipefail
WHAT="${1:?windows, sources, linux or zip}"
INTO="${2:?a folder}"
HERE=$(cd "$(dirname "$0")/.." && pwd)
case "$WHAT" in
  windows|zip) FIELD=url ;;
  sources) FIELD=sources_url ;;
  linux) FIELD=linux_url ;;
  *) echo "windows, sources, linux or zip"; exit 2 ;;
esac
FILE=$("$HERE/ci/fetch-pinned.sh" "$HERE/obs/pinned.json" "$FIELD" "${OBS_CACHE:-$HERE/../.obs-cache}")
case "$WHAT" in
  zip) echo "$FILE" ;;
  windows)
    rm -rf "$INTO" && mkdir -p "$INTO"
    unzip -q "$FILE" -d "$INTO"
    [ -f "$INTO/bin/64bit/obs64.exe" ] || { echo "obs: the zip has no bin/64bit/obs64.exe"; exit 1; }
    mv "$INTO/bin/64bit/obs64.exe" "$INTO/bin/64bit/reel-capture.exe"
    printf 'reel keeps this OBS portable: its settings live in the config folder beside this file.\n' > "$INTO/portable_mode.txt"
    echo "obs: $(basename "$FILE") for Windows, checksum ok, $(find "$INTO" -type f | wc -l) files"
    ;;
  *)
    mkdir -p "$INTO"
    cp "$FILE" "$INTO/"
    echo "obs: $(basename "$FILE"), checksum ok"
    ;;
esac
