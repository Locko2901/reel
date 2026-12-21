#!/bin/sh
# The phone's pictures from the seeded demo, on its http address: WebKit keeps the Secure session
# cookie of an https name over https alone. The demo goes back on its https name afterwards.
# About a minute. Into docs/ in 256 colours.
#   phone.sh [name ...]
set -eu
. "$(dirname "$0")/lib.sh"
CLIPS="${DOCS_PICTURES_CLIPS:?the sample library clips folder}"
RAW="$WORK/raw/phone"
rm -rf "$RAW" && mkdir -p "$RAW"
export REEL_DEMO_PASSWORD
REEL_DEMO_PASSWORD=$(password demo)
export REEL_DEMO_SESSION_FILE="$WORK/session.json"
sh "$HERE/demo.sh" up http
sh "$HERE/demo.sh" tidy
# the clip the share sheet sends, under the name a phone's camera gives it
mkdir -p "$WORK/upload"
cp "$CLIPS/stk-bf-finish.mp4" "$WORK/upload/VID_20261102_201620.mp4"
"$NODE" "$HERE/phone.mjs" "$DEMO" "$WORK/upload/VID_20261102_201620.mp4" "$RAW" "$@"
sh "$HERE/demo.sh" up
sh "$HERE/demo.sh" tidy
put "$RAW"
