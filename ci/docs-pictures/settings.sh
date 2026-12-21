#!/bin/sh
# The app's Settings and setup pages: the real Linux app under Xvfb paired with a fresh server
# (app-settings.sh: the first page, Hotkeys, Capture, Connection, Status and its Log, Settings
# beside the library), then the pages in Windows' words in Chromium with a stand-in shell
# (app-pages.mjs: the first page, Hotkeys and Updates, every step of both setups) and the
# server's Pair a device. About a minute after a build. Into docs/ in 256 colours, not dithered.
#   settings.sh [--without-status] [name ...]
# --without-status leaves out the two that show the Status page (status.sh takes them).
set -eu
. "$(dirname "$0")/lib.sh"
RAW="$WORK/raw/settings"
rm -rf "$RAW" "$WORK/settings" "$WORK/home-sam" && mkdir -p "$RAW" "$WORK/home-sam"
LATER=""
if [ "${1:-}" = --without-status ]; then
  LATER="$STATUS_PICTURES"
  shift
fi
REAL=""
for p in img/app-log.png img/app-status.png setup/img/app-settings.png setup/img/app-hotkeys-linux.png \
  setup/img/app-settings-capture.png setup/img/app-settings-connection.png img/app-settings-beside.png; do
  case " $LATER " in *" $p "*) continue ;; esac
  wanted "$p" "$@" && REAL="$REAL $p"
done
server_admin settings > /dev/null
REEL_E2E_PASSWORD=$(password settings)
export REEL_E2E_PASSWORD
if [ -n "$REAL" ]; then
  # the app's window keeps the session cookie of an https name over https alone
  server_up settings "$FRESH_PORT" "$FRESH"
  J="$WORK/settings/jar"
  curl -fsS -c "$J" -o /dev/null "$FRESH/signin"
  curl -fsS -b "$J" -c "$J" -o /dev/null -H 'Sec-Fetch-Site: same-origin' --data-urlencode name=sam --data-urlencode "password@$WORK/settings.pw" "$FRESH/signin"
  curl -fsS -b "$J" -o /dev/null -H 'Sec-Fetch-Site: same-origin' -X POST "$FRESH/api/setup/done"
  # the name the app shows for the server it sends to
  curl -fsS -b "$J" -o /dev/null -H 'Sec-Fetch-Site: same-origin' -H 'content-type: application/json' -X PATCH \
    -d "{\"site_name\": \"Sam's clips\"}" "$FRESH/api/settings"
  rm -f "$J"
  say "the app's own pages, under Xvfb"
  # shellcheck disable=SC2086
  docker run --rm --network "container:$NET" --user "$USER_ID" -v "$REPO":/work:ro -v "$WORK/bin":/bin-docs:ro \
    -v "$RAW":/raw -v "$WORK/home-sam":/home/sam -v /etc/passwd:/etc/passwd:ro -v /etc/group:/etc/group:ro \
    -e HOME=/tmp/home -e XVFB_SCREEN=1920x1080 -e REEL_E2E_SERVER="$FRESH" -e REEL_E2E_PASSWORD \
    -e REEL_E2E_APP=/bin-docs/reel-desktop -e REEL_FAKE_OBS=/bin-docs/fake_obs -e REEL_DOCS_OUT=/raw -w /work \
    "$DESKTOP_IMAGE" /work/desktop/ci/xvfb.sh run sh /work/ci/docs-pictures/app-settings.sh $REAL
fi
say "the pages in Windows' words, and Pair a device"
# Pair a device names the server's public URL for the app to pair with
server_up settings "$FRESH_PORT" "$PUBLIC"
REEL_E2E_SERVER="$FRESH" "$NODE" "$HERE/app-pages.mjs" "$RAW" "$@"
server_down settings
put "$RAW" none
