#!/bin/sh
# A pinned download, refused unless its SHA-256 is the pin's, wherever it came from.
#   fetch-pinned.sh <pin> <url field> <cache folder>
#     prints the file's path in the cache folder: the file kept there, else a download from the
#     pinned URL, else, for a pin in COPIES, a download of our copy
#   fetch-pinned.sh copies
#     every download that has our copy: <pin> <url field> <file name> <sha256>
#   fetch-pinned.sh file <file> <sha256> <url> [url ...]
#     the same for a SHA-256 given, not read from a pin: prints the file's path, the file kept
#     when it has that SHA-256, else a download from the first URL that gives it (the docs
#     pictures' sample library, ci/docs-pictures/library/fetch.sh)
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
pinned() { echo "$1  $2" | sha256sum -c - >/dev/null 2>&1; }

# get <file> <sha256> <url> [url ...]: the file kept when its SHA-256 is the one given, else
# downloaded from the first URL that gives a file with it; prints its path
get() {
  file=$1 sha=$2
  shift 2
  name=$(basename "$file")
  mkdir -p "$(dirname "$file")"
  if [ -f "$file" ]; then
    if pinned "$sha" "$file"; then
      echo "$file"
      return 0
    fi
    say "refused $file: its SHA-256 is not the pin's"
    rm -f "$file"
  fi
  for from in "$@"; do
    say "downloading $name from $from"
    if curl -fsSL --retry 5 --retry-all-errors --retry-delay 5 -o "$file.part" "$from"; then
      if pinned "$sha" "$file.part"; then
        mv "$file.part" "$file"
        echo "$file"
        return 0
      fi
      say "refused $name from $from: its SHA-256 is not the pin's"
    fi
    rm -f "$file.part"
  done
  say "no address gave $name with the pinned SHA-256"
  return 1
}

if [ "${1:-}" = copies ]; then
  for pin in $COPIES; do
    for f in $(sed -n 's/^ *"\([a-z_]*url\)": *".*/\1/p' "$ROOT/$pin"); do
      echo "$pin $f $(basename "$(field "$ROOT/$pin" "$f")") $(field "$ROOT/$pin" "${f%url}sha256")"
    done
  done
  exit 0
fi
if [ "${1:-}" = file ]; then
  [ $# -ge 4 ] || { say "file <file> <sha256> <url> [url ...]"; exit 2; }
  shift
  get "$@"
  exit 0
fi

PIN="${1:?a pin}" FIELD="${2:?its url field}" CACHE="${3:?a cache folder}"
URL=$(field "$PIN" "$FIELD")
SHA=$(field "$PIN" "${FIELD%url}sha256")
[ -n "$URL" ] && [ -n "$SHA" ] || { say "$PIN has no $FIELD with its ${FIELD%url}sha256"; exit 2; }
NAME=$(basename "$URL")
REL=$(cd "$(dirname "$PIN")" && pwd)/$(basename "$PIN")
REL=${REL#"$ROOT"/}
COPY=""
for c in $COPIES; do
  [ "$c" != "$REL" ] || COPY="$COPY_URL/$NAME"
done
# shellcheck disable=SC2086
get "$CACHE/$NAME" "$SHA" "$URL" $COPY
