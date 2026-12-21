#!/bin/sh
# The server's pages in Chromium: the library, a clip's editor and links, collections, Shares,
# Status, Upload from the seeded demo (demo.sh seed first), and a fresh server's first run.
# About 3 minutes. Into docs/ in 256 colours.
#   browser.sh [name ...]      e.g. browser.sh select-bar.png server-status.png
set -eu
. "$(dirname "$0")/lib.sh"
CLIPS="${DOCS_PICTURES_CLIPS:?the sample library clips folder}"
RAW="$WORK/raw/browser"
rm -rf "$RAW" && mkdir -p "$RAW"
export REEL_DEMO_PASSWORD
REEL_DEMO_PASSWORD=$(password demo)
export REEL_DEMO_SESSION_FILE="$WORK/session.json"
sh "$HERE/demo.sh" up
sh "$HERE/demo.sh" tidy
FRESH_ARGS=""
if wanted setup/img/server-first-admin.png "$@" || wanted setup/img/server-setup-1-welcome.png "$@" \
  || wanted setup/img/server-setup-2-folders.png "$@" || wanted setup/img/server-setup-3-hardware.png "$@" \
  || wanted setup/img/server-setup-6-done.png "$@"; then
  rm -rf "$WORK/fresh"
  server_up fresh "$FRESH_PORT" "$PUBLIC"
  CODE=$(docker logs reel-docs-fresh 2>&1 | sed -n 's/.*with the setup code \([A-Za-z0-9-]*\).*/\1/p' | tail -1)
  [ -n "$CODE" ] || die "the fresh server's log names no setup code"
  FRESH_ARGS="--fresh $FRESH --code $CODE"
fi
# the clip Upload sends, under the name an OBS replay has
mkdir -p "$WORK/upload"
cp "$CLIPS/xon-solarium-triple.mp4" "$WORK/upload/Replay 2026-11-01 20-38-40.mp4"
# shellcheck disable=SC2086
"$NODE" "$HERE/web.mjs" "$DEMO" "$WORK/demo.json" "$RAW" $FRESH_ARGS --upload "$WORK/upload/Replay 2026-11-01 20-38-40.mp4" "$@"
server_down fresh
sh "$HERE/demo.sh" tidy
put "$RAW"
