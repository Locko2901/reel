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
CACHE="${FFMPEG_CACHE:-$HERE/../.ffmpeg-cache}"
mkdir -p "$BIN" "$CACHE"
field() { sed -n "s/.*\"$1\": *\"\([^\"]*\)\".*/\1/p" "$PIN" | head -1; }
URL=$(field url); SHA=$(field sha256); VERSION=$(field version)
ARCHIVE="$CACHE/$(basename "$URL")"
if [ ! -f "$ARCHIVE" ]; then
  echo "sidecars: downloading ffmpeg $VERSION for $TARGET"
  curl -fsSL --retry 5 --retry-all-errors --retry-delay 5 -o "$ARCHIVE.part" "$URL" && mv "$ARCHIVE.part" "$ARCHIVE"
fi
echo "$SHA  $ARCHIVE" | sha256sum -c - >/dev/null || { echo "sidecars: $ARCHIVE does not match the pinned SHA-256"; rm -f "$ARCHIVE"; exit 1; }
TMP=$(mktemp -d)
WANT=("*/bin/ffmpeg$EXE" "*/bin/ffprobe$EXE" '*/LICENSE.txt')
case "$ARCHIVE" in
  *.zip) unzip -q -j -o "$ARCHIVE" "${WANT[@]}" -d "$TMP" ;;
  *) tar -xJf "$ARCHIVE" -C "$TMP" --wildcards --transform='s,.*/,,' "${WANT[@]}" ;;
esac
install -m 755 "$TMP/ffmpeg$EXE" "$BIN/ffmpeg-$TRIPLE$EXE"
install -m 755 "$TMP/ffprobe$EXE" "$BIN/ffprobe-$TRIPLE$EXE"
mv "$TMP/LICENSE.txt" "$BIN/ffmpeg-LICENSE.txt"
rm -rf "$TMP"
echo "sidecars: ffmpeg $VERSION for $TARGET, checksum ok"
