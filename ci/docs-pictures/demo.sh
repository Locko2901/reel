#!/bin/sh
# The demo the pictures are taken from: the server build.sh built, with the sample library in it,
# under the name clips.example.com.
#   demo.sh seed       a new demo: the library (all but the clips the loops and Upload send),
#                      then the collections, stars, links, cuts and the montage (about 12 min)
#   demo.sh up [http]  start it; with http its public URL is its own http address, for the
#                      browsers that keep the session cookie of an https name over https alone
#                      (WebKit: the phone, and the app's window)
#   demo.sh tidy       put it back as seeded after a run that changed it
#   demo.sh down
# DOCS_PICTURES_CLIPS: the sample library's clips (library/SOURCES.md says how to make them).
set -eu
. "$(dirname "$0")/lib.sh"
STATE="$WORK/demo.json"
# the clip the save loop uploads and the one Upload sends
HOLD="xon-afterslime-five xon-solarium-triple"
seed() { password demo > /dev/null; python3 -u "$HERE/seed.py" "$DEMO" "$WORK/demo.pw" "$STATE" "$@"; }
up() {
  url=$PUBLIC
  [ "${1:-}" = http ] && url=$DEMO
  server_down demo
  server_admin demo > /dev/null
  # The installers a server offers its paired apps, as stand-ins: Status reads the release list
  # and names them, and nothing is downloaded (each is about 200 MB).
  v=$(sed -n 's/^version = "\(.*\)"/\1/p' "$REPO/Cargo.toml" | head -1)
  mkdir -p "$WORK/demo/data/app-updates"
  for f in "reel-light_${v}_x64-setup.exe" "reel_${v}_x64-setup.exe" "reel_${v}_amd64.AppImage" "reel_${v}_amd64.deb"; do
    : > "$WORK/demo/data/app-updates/$f"
    echo stand-in > "$WORK/demo/data/app-updates/$f.sig"
  done
  server_up demo "$DEMO_PORT" "$url" -e REEL_APP_UPDATES=true
  # a new start's password ends the browsers' sessions
  rm -f "$WORK/session.json"
}
case "${1:-}" in
  seed)
    CLIPS="${DOCS_PICTURES_CLIPS:?the sample library clips folder}"
    server_down demo
    rm -rf "$WORK/demo" "$STATE"
    up
    # shellcheck disable=SC2086
    seed library "$HERE/library/clips.tsv" "$CLIPS" $HOLD
    seed extras
    seed tidy
    ;;
  up) up "${2:-}" ;;
  tidy) seed tidy ;;
  down) server_down demo ;;
  *) echo "usage: $0 seed | up [http] | tidy | down"; exit 2 ;;
esac
