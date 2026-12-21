#!/bin/sh
# The sample library from this repository's pre-release sample-library: the 17 clips into
# DOCS_PICTURES_CLIPS, the three Xonotic demos and the logs of their recordings into
# XONOTIC_DEMOS, each checked against the release's SHA256SUMS (desktop/ci/fetch-pinned.sh). A
# file already there with its SHA-256 is kept, one with another is downloaded again. 1.8 GB the
# first time.
#   fetch.sh
# SAMPLE_LIBRARY_URL: another address with the release's files, for a test.
set -eu
HERE=$(cd "$(dirname "$0")" && pwd)
REPO=$(cd "$HERE/../../.." && pwd)
URL="${SAMPLE_LIBRARY_URL:-https://github.com/Locko2901/reel/releases/download/sample-library}"
CLIPS="${DOCS_PICTURES_CLIPS:?the folder for the clips}"
DEMOS="${XONOTIC_DEMOS:?the folder for the Xonotic demos}"
die() { echo "fetch: $*" >&2; exit 1; }
SUMS=$(curl -fsSL --retry 5 --retry-all-errors --retry-delay 5 "$URL/SHA256SUMS") || die "no SHA256SUMS at $URL"
# the folder a file of the release goes into
folder() { case $1 in *.mp4) echo "$CLIPS" ;; *.dem|*.log) echo "$DEMOS" ;; *) return 1 ;; esac; }
# before any download: every line a SHA-256 and a file name of the release, every clip clips.tsv
# names among them
printf '%s\n' "$SUMS" | while read -r sha name; do
  case $sha in *[!0-9a-f]*) die "SHA256SUMS: no SHA-256 for $name" ;; esac
  [ ${#sha} -eq 64 ] || die "SHA256SUMS: no SHA-256 for $name"
  case $name in *[!a-z0-9._-]*|.*|"") die "SHA256SUMS: not a file name of the release: $name" ;; esac
  folder "$name" > /dev/null || die "SHA256SUMS: $name is not a clip, a demo or a log"
done
grep -v '^#' "$HERE/clips.tsv" | cut -f4 | while read -r clip; do
  printf '%s\n' "$SUMS" | grep -q " $clip\.mp4\$" || die "the release has no $clip.mp4, which clips.tsv names"
done
n=0
while read -r sha name; do
  "$REPO/desktop/ci/fetch-pinned.sh" file "$(folder "$name")/$name" "$sha" "$URL/$name" > /dev/null
  n=$((n + 1))
done <<SUMS
$SUMS
SUMS
echo "fetch: the sample library's $n files are in $CLIPS and $DEMOS"
