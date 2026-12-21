#!/bin/sh
# The repository's social preview, docs/assets/social-preview.png (the picture GitHub's settings
# take for links to the repository), from docs/img/hero.png: take that first (browser.sh
# hero.png). Seconds. In 256 colours.
set -eu
. "$(dirname "$0")/lib.sh"
RAW="$WORK/raw/social"
rm -rf "$RAW" && mkdir -p "$RAW/assets"
"$NODE" "$HERE/social.mjs" "$RAW/assets/social-preview.png"
put "$RAW"
