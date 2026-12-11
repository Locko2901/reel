#!/bin/sh
# A pinned download, refused unless its SHA-256 is the pin's, wherever it came from.
#   fetch-pinned.sh <pin> <url field> <cache folder>
#     prints the file's path in the cache folder: the file kept there, else a download from the
#     pinned URL, else, for a pin in COPIES, a download of our copy
#   fetch-pinned.sh copies
#     every download that has our copy: <pin> <url field> <file name> <sha256>
set -eu
ROOT=$(cd "$(dirname "$0")/../.." && pwd)
# The pins whose downloads have our copy, as assets of the release pinned-copies of this
# repository; .github/workflows/copies.yml uploads each one the release lacks.
COPIES='
desktop/ffmpeg/pinned.json
desktop/ffmpeg/pinned-linux.json
desktop/obs/pinned.json
'
COPY_URL="${PINNED_COPIES_URL:-https://github.com/Locko2901/reel/releases/download/pinned-copies}"

field() { sed -n "s/.*\"$2\": *\"\([^\"]*\)\".*/\1/p" "$1" | sed -n 1p; }
say() { echo "fetch: $*" >&2; }

if [ "${1:-}" = copies ]; then
  for pin in $COPIES; do
    for f in $(sed -n 's/^ *"\([a-z_]*url\)": *".*/\1/p' "$ROOT/$pin"); do
      echo "$pin $f $(basename "$(field "$ROOT/$pin" "$f")") $(field "$ROOT/$pin" "${f%url}sha256")"
    done
  done
  exit 0
fi

PIN="${1:?a pin}" FIELD="${2:?its url field}" CACHE="${3:?a cache folder}"
URL=$(field "$PIN" "$FIELD")
SHA=$(field "$PIN" "${FIELD%url}sha256")
[ -n "$URL" ] && [ -n "$SHA" ] || { say "$PIN has no $FIELD with its ${FIELD%url}sha256"; exit 2; }
NAME=$(basename "$URL")
FILE="$CACHE/$NAME"
REL=$(cd "$(dirname "$PIN")" && pwd)/$(basename "$PIN")
REL=${REL#"$ROOT"/}
COPY=""
for c in $COPIES; do
  [ "$c" != "$REL" ] || COPY="$COPY_URL/$NAME"
done
pinned() { echo "$SHA  $1" | sha256sum -c - >/dev/null 2>&1; }

mkdir -p "$CACHE"
if [ -f "$FILE" ]; then
  if pinned "$FILE"; then
    echo "$FILE"
    exit 0
  fi
  say "refused $FILE: its SHA-256 is not the pin's"
  rm -f "$FILE"
fi
for from in "$URL" $COPY; do
  say "downloading $NAME from $from"
  if curl -fsSL --retry 5 --retry-all-errors --retry-delay 5 -o "$FILE.part" "$from"; then
    if pinned "$FILE.part"; then
      mv "$FILE.part" "$FILE"
      echo "$FILE"
      exit 0
    fi
    say "refused $NAME from $from: its SHA-256 is not the pin's"
  fi
  rm -f "$FILE.part"
done
say "no address gave $NAME with the pinned SHA-256"
exit 1
