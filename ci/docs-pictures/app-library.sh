#!/bin/sh
# The app's window on a library, in the real Linux app: paired with the seeded demo
# (setup/img/app-library.png), or standalone on the library app.sh filled
# (setup/img/app-standalone-library.png). The stand-in OBS keeps a replay buffer, Save a clip is
# on Alt+F10 and Record on Alt+F9. app.sh runs it in the desktop image under Xvfb, with the
# made-up user's home at /home/sam; each shot lands under REEL_DOCS_OUT at its path under docs/.
#   app-library.sh paired <server> | standalone      (the password in REEL_E2E_PASSWORD)
set -eu
OUT="${REEL_DOCS_OUT:?where the shots go}"
APP_BIN="${REEL_E2E_APP:?the app}"
FAKE_OBS="${REEL_FAKE_OBS:?the stand-in OBS}"
# shellcheck source=app-common.sh
. /work/ci/docs-pictures/app-common.sh
export HOME=/home/sam
L="$HOME/.local/share/reel/logs"
W=$(mktemp -d)
PIDS=""
trap cleanup EXIT
mkdir -p "$HOME/.local/bin" "$HOME/.config/reel" "$HOME/Videos/reel"
cp "$APP_BIN" "$HOME/.local/bin/reel-desktop"
APP="$HOME/.local/bin/reel-desktop"
library() { # library <path under docs>: the window at 1280x800, its posters drawn
  xdotool windowmove "$(window)" 0 0 windowsize "$(window)" 1280 800
  sleep 4
  shot "$1"
}
hotkeys='"hotkeys": { "share_last": "Ctrl+Alt+S", "save_share": "Ctrl+Alt+Shift+S", "upload_last": "Ctrl+Alt+U", "save": "Alt+F10", "record": "Alt+F9" }'
"$FAKE_OBS" --port 4466 --dir "$HOME/Videos/reel" --clip /clips/xon-afterslime-five.mp4 > "$W/fake-obs.out" 2>&1 &
PIDS="$PIDS $!"
python3 /work/desktop/ci/fake-notifications.py > "$W/notifications.txt" 2>&1 &
PIDS="$PIDS $!"

case "${1:-}" in
  paired)
    SERVER=$2
    printf %s "${REEL_E2E_PASSWORD:?the password}" > "$W/pw"
    pair "$SERVER" "$HOME/.config/reel/token"
    cat > "$HOME/.config/reel/settings.json" <<JSON
{ "mode": "connected", "server_url": "$SERVER", "device_name": "GAMING-PC",
  "obs": { "enabled": true, "host": "127.0.0.1", "port": 4466, "password": "", "start_replay": true },
  "clips_dir": "$HOME/Videos/reel", "stable_seconds": 2, $hotkeys,
  "startup": { "autostart": true, "elevated": false }, "log_level": "info" }
JSON
    "$APP" > "$W/app.out" 2>&1 &
    PIDS="$PIDS $!"
    sign_in "$SERVER" 1280 800
    library setup/img/app-library.png
    ;;
  standalone)
    cat > "$HOME/.config/reel/settings.json" <<JSON
{ "mode": "standalone", "device_name": "GAMING-PC",
  "standalone": { "hwaccel": "none", "cap_gb": 100, "cap_keeps_unsent": true, "copies_on_hardware": false },
  "obs": { "enabled": true, "host": "127.0.0.1", "port": 4466, "password": "", "start_replay": true },
  "clips_dir": "$HOME/Videos/reel", "clips_follow_obs": true, "stable_seconds": 2, $hotkeys,
  "startup": { "autostart": true, "elevated": false }, "log_level": "info" }
JSON
    "$APP" > "$W/app.out" 2>&1 &
    PIDS="$PIDS $!"
    waitlog "standalone: reel serves on the loopback" 90 "reel on this PC did not start"
    waitlog "obs connected" 30 "the app did not connect to the stand-in OBS"
    waitlog "library loaded at=127.0.0.1/" 60 "the library in the window"
    library setup/img/app-standalone-library.png
    ;;
  *) fail "paired <server> | standalone" ;;
esac
