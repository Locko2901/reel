#!/usr/bin/env bash
# Named with the target triple, as Tauri expects of a sidecar.
set -euo pipefail
TARGET="${1:?linux or windows}"
HERE=$(cd "$(dirname "$0")/.." && pwd)
case "$TARGET" in
  linux) PIN="$HERE/ffmpeg/pinned-linux.json" TRIPLE=x86_64-unknown-linux-gnu EXE="" ;;
  windows) PIN="$HERE/ffmpeg/pinned.json" TRIPLE=x86_64-pc-windows-msvc EXE=.exe ;;
  *) echo "linux or windows"; exit 2 ;;
esac
BIN="$HERE/app/binaries"
ARCHIVE=$("$HERE/ci/fetch-pinned.sh" "$PIN" url "${FFMPEG_CACHE:-$HERE/../.ffmpeg-cache}")
TMP=$(mktemp -d)
WANT=("*/bin/ffmpeg$EXE" "*/bin/ffprobe$EXE" '*/LICENSE.txt')
case "$ARCHIVE" in
  *.zip) unzip -q -j -o "$ARCHIVE" "${WANT[@]}" -d "$TMP" ;;
  *) tar -xJf "$ARCHIVE" -C "$TMP" --wildcards --transform='s,.*/,,' "${WANT[@]}" ;;
esac
mkdir -p "$BIN"
install -m 755 "$TMP/ffmpeg$EXE" "$BIN/ffmpeg-$TRIPLE$EXE"
install -m 755 "$TMP/ffprobe$EXE" "$BIN/ffprobe-$TRIPLE$EXE"
mv "$TMP/LICENSE.txt" "$BIN/ffmpeg-LICENSE.txt"
rm -rf "$TMP"
echo "sidecars: $(basename "$ARCHIVE") for $TARGET, checksum ok"
