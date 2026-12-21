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
export HOME=/home/sam
L="$HOME/.local/share/reel/logs"
mkdir -p "$HOME/.local/bin" "$HOME/.config/reel" "$HOME/Videos/reel"
cp "$APP_BIN" "$HOME/.local/bin/reel-desktop"
APP="$HOME/.local/bin/reel-desktop"
W=$(mktemp -d)
PIDS=""
fail() { echo "FAIL $*"; tail -n 30 "$L"/reel-desktop.log* 2>/dev/null; exit 1; }
cleanup() { for p in $PIDS; do kill "$p" 2>/dev/null || true; done; rm -rf "$W"; }
trap cleanup EXIT
logged() { cat "$L"/reel-desktop.log* 2>/dev/null | grep -c -- "$1" || true; }
waitlog() { # waitlog <words> <seconds> <what> [count before]
  for _ in $(seq 1 $(($2 * 2))); do [ "$(logged "$1")" -gt "${4:-0}" ] && return 0; sleep 0.5; done
  fail "$3"
}
window() { xdotool search --onlyvisible --name '^reel$' 2>/dev/null | head -1; }
shot() { # shot <path under docs>: the window at 1280x800, the pointer off it
  win=$(window)
  [ -n "$win" ] || fail "no window for $1"
  xdotool windowmove "$win" 0 0 windowsize "$win" 1280 800
  sleep 3
  xdotool mousemove 1900 1000
  sleep 1
  mkdir -p "$(dirname "$OUT/$1")"
  import -display "$DISPLAY" -window "$win" "$OUT/$1"
  echo "shot $1"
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
    HOST=$(echo "$SERVER" | sed -E 's#https?://([^:/]+).*#\1#')
    J="$W/jar"
    curl -fsS -c "$J" -o /dev/null "$SERVER/signin"
    curl -fsS -b "$J" -c "$J" -o /dev/null -H 'Sec-Fetch-Site: same-origin' \
      --data-urlencode name=sam --data-urlencode "password@$W/pw" --data-urlencode remember=on "$SERVER/signin"
    CODE=$(curl -fsS -b "$J" -H 'Sec-Fetch-Site: same-origin' -X POST "$SERVER/api/devices/pair-code" | sed -n 's/.*"code":"\([^"]*\)".*/\1/p')
    TOKEN=$(curl -fsS -X POST -H 'content-type: application/json' -d "{\"code\":\"$CODE\",\"name\":\"GAMING-PC\"}" "$SERVER/api/device/pair" | sed -n 's/.*"token":"\([^"]*\)".*/\1/p')
    [ ${#TOKEN} -eq 43 ] || fail "no token"
    printf '%s' "$TOKEN" > "$HOME/.config/reel/token"
    chmod 600 "$HOME/.config/reel/token"
    cat > "$HOME/.config/reel/settings.json" <<JSON
{ "mode": "connected", "server_url": "$SERVER", "device_name": "GAMING-PC",
  "obs": { "enabled": true, "host": "127.0.0.1", "port": 4466, "password": "", "start_replay": true },
  "clips_dir": "$HOME/Videos/reel", "stable_seconds": 2, $hotkeys,
  "startup": { "autostart": true, "elevated": false }, "log_level": "info" }
JSON
    "$APP" > "$W/app.out" 2>&1 &
    PIDS="$PIDS $!"
    waitlog "library loaded at=$HOST/signin" 60 "the sign-in page in the window"
    waitlog "obs connected" 30 "the app did not connect to the stand-in OBS"
    sleep 2
    xdotool windowmove "$(window)" 0 0 windowsize "$(window)" 1280 800
    sleep 2
    xdotool mousemove 640 328 click 1
    xdotool type --delay 30 sam
    xdotool key Tab
    xdotool type --delay 30 --file "$W/pw"
    b=$(logged "library loaded at=$HOST/$")
    xdotool key Return
    waitlog "library loaded at=$HOST/$" 30 "the library after the sign-in" "$b"
    shot setup/img/app-library.png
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
    shot setup/img/app-standalone-library.png
    ;;
  *) fail "paired <server> | standalone" ;;
esac
