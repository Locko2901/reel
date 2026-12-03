#!/usr/bin/env bash
# After obs-e2e.sh, in the image with the real OBS: the replay buffer only while a game runs, so
# reel's OBS runs only while something needs it. It does not start with the app, starts with a
# game (its replay buffer from its start), closes as Quit closes it once the game's grace period
# is over, starts for a session recording and closes after it; a change made while it is closed
# reaches its next start. What idle reel costs is measured with its OBS running and without.
set -euo pipefail
APP="${REEL_E2E_APP:-/target/debug/reel-desktop}"
E="${REEL_E2E_DIR:-/tmp/reel-obs-e2e}-on-demand"
D="$E/dir"
LOG="$D/data/logs"
OBSCONF="$D/data/obs/obs-studio"
SETTINGS="$D/config/settings.json"
HERE=$(cd "$(dirname "$0")" && pwd)
GRACE=5
IDLE="${REEL_IDLE_SECONDS:-20}"
rm -rf "$E"
mkdir -p "$D/config" "$D/data" "$D/clips" "$E/games/ember"
say() { printf '\n== %s\n' "$*"; }
ok() { printf 'ok   %s\n' "$*"; }
fail() { printf '\nFAILED: %s\n' "$*"; cat "$LOG"/reel-desktop.log* 2>/dev/null | tail -40; exit 1; }
wait_for() { # wait_for <seconds> <description> <command...>
  local secs=$1 what=$2; shift 2
  for _ in $(seq 1 "$secs"); do
    if "$@" >/dev/null 2>&1; then return 0; fi
    sleep 1
  done
  fail "timed out waiting for $what"
}
log_has() { cat "$LOG"/reel-desktop.log* 2>/dev/null | grep -q -- "$1"; }
log_n() { cat "$LOG"/reel-desktop.log* 2>/dev/null | grep -c -- "$1" || true; }
more_than() { [ "$(log_n "$1")" -gt "$2" ]; }
ms_after() { python3 "$HERE/ms-after.py" "$1" "$2" "$LOG"; }
since() { python3 -c 'import sys, time; print(round((time.time() - float(sys.argv[1])) * 1000))' "$1"; }
obs_pid() { local p; for p in $(pgrep -x reel-capture; pgrep -x obs); do tr '\0' '\n' < "/proc/$p/environ" 2>/dev/null | grep -qx "XDG_CONFIG_HOME=$D/data/obs" && { echo "$p"; return; }; done; true; }
no_reel_obs() { [ -z "$(obs_pid)" ]; }
password() { python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))["obs"]["setup"]["password"])' "$SETTINGS"; }
ws() { python3 "$HERE/obs-ws.py" 4466 "$(password)" "$@"; }
buffer_is() { [ "$(ws GetReplayBufferStatus '{}' 2>/dev/null | sed -n 's/.*"outputActive": \([a-z]*\).*/\1/p')" = "$1" ]; }
rec_active() { ws GetRecordStatus '{}' 2>/dev/null | grep -q '"outputActive": true'; }
notified() { grep -qF "string \"$1\"" "$E/notifications.txt"; }
replay_buffer() { python3 -c 'import json,sys; s=json.load(open(sys.argv[1])); s["obs"]["replay_buffer"]=sys.argv[2]; json.dump(s, open(sys.argv[1], "w"))' "$SETTINGS" "$1"; }
start_app() { rm -rf "$LOG"; "$APP" --hidden >>"$E/app.out" 2>&1 & APP_PID=$!; wait_for 30 "the app to start" log_has "reel desktop starts"; }
quit_app() { # as the tray's Quit
  kill -TERM "$APP_PID"
  wait_for 30 "the app to exit" sh -c "! kill -0 $APP_PID"
  wait_for 20 "OBS to exit with the app" no_reel_obs
}
game() { "$E/games/ember/emberpass" -c 'import time; time.sleep(600)' & GAME=$!; }
seconds_of() { ffprobe -v error -show_entries format=duration -of csv=p=0 "$1"; }
own_frames() { xdotool mousemove $((RANDOM % 1200 + 20)) $((RANDOM % 700 + 20)); sleep 2; }
main_shown() { xdotool search --all --onlyvisible --pid "$1" --name '^OBS (Studio )?[0-9]' >/dev/null 2>&1; }
tray_icon() { # OBS's own tray icon: its visible window of a few pixels
  local w g
  for w in $(xdotool search --all --onlyvisible --pid "$1" --name "" 2>/dev/null || true); do
    g=$(xdotool getwindowgeometry "$w" 2>/dev/null | sed -n 's/.*Geometry: \([0-9]*\)x\([0-9]*\).*/\1 \2/p')
    set -- $g
    if [ "${1:-99}" -le 64 ] && [ "${2:-99}" -le 64 ]; then echo "$w"; return; fi
  done
}
# an empty pid is no 0: kill 0 would end the whole session
trap 'for p in ${APP_PID:-} ${GAME:-} ${MON:-} $(obs_pid); do kill -9 "$p" 2>/dev/null || true; done' EXIT

cat > "$SETTINGS" <<JSON
{
  "server_url": "",
  "device_name": "xvfb on demand",
  "obs": { "bundled": true, "start_replay": true, "replay_buffer": "always",
           "setup": { "done": true, "clip_seconds": 20, "quality": "light", "encoder": "obs_x264", "game": false,
                      "screen": { "width": 1280, "height": 800, "hz": 30 }, "format": "mkv" } },
  "clips_dir": "$D/clips",
  "stable_seconds": 2,
  "hotkeys": { "share_last": "", "save_share": "", "upload_last": "", "save": "Alt+F10", "record": "Alt+F9" },
  "session": { "grace_seconds": $GRACE },
  "startup": { "autostart": false, "elevated": false },
  "log_level": "debug"
}
JSON
# a stand-in game: a copy of python3, as uutils' coreutils runs nothing under another name
cp "$(readlink -f "$(command -v python3)")" "$E/games/ember/emberpass"
cat > "$D/config/programs.json" <<JSON
{ "entries": [
  { "id": "p-ember", "path": "$E/games/ember/emberpass", "name": "Ember Pass", "class": "game",
    "came": "hand", "came_at": "2026-11-01T10:00:00Z" }
] }
JSON
dbus-monitor --session "type=method_call,interface=org.freedesktop.Notifications,member=Notify" >"$E/notifications.txt" 2>&1 &
MON=$!
export REEL_DESKTOP_DIR="$D"

say "always: reel's OBS runs as long as the app, as before; what idle reel costs with it"
start_app
wait_for 60 "the app to connect to its OBS" log_has "obs connected"
log_has "reel's OBS is needed: the replay buffer runs at any time" || fail "the app did not say why its OBS runs"
wait_for 30 "the replay buffer to run" buffer_is true
sleep 10
WITH=$(python3 "$HERE/idle-cost.py" "$APP_PID" "$IDLE")
ok "idle with its OBS: $(echo "$WITH" | sed -n 1p)"
quit_app

say "while a game runs, and none runs: the app starts no OBS; Save clip saves nothing and says why"
replay_buffer games
start_app
wait_for 20 "the app to say nothing needs its OBS" log_has "nothing needs reel's OBS now: it is closed until a game starts"
wait_for 20 "its line to say closed" log_has 'the bundled OBS state="closed" line=closed until a game starts'
sleep 8
no_reel_obs || fail "reel's OBS runs with no game"
! log_has "the bundled OBS started" || fail "the app started its OBS with no game"
WITHOUT=$(python3 "$HERE/idle-cost.py" "$APP_PID" "$IDLE")
ok "idle without it: $(echo "$WITHOUT" | sed -n 1p)"
n=$(log_n "obs saved a replay")
xdotool key --clearmodifiers alt+F10
wait_for 10 "the Save hotkey to be refused" log_has "save refused: the replay buffer runs only while a game runs"
wait_for 10 "the No clip notification" notified "No clip saved"
grep -A1 'string "No clip saved"' "$E/notifications.txt" | grep -q "no game runs now: OBS is closed until one starts" || fail "the notification's words: $(grep -A1 'string "No clip saved"' "$E/notifications.txt" | tail -1)"
sleep 3
no_reel_obs || fail "the Save hotkey started OBS"
[ "$(log_n "obs saved a replay")" -eq "$n" ] || fail "a replay was saved with OBS closed"
ok "no OBS of reel's: the Save hotkey saved nothing, its notification says OBS is closed until a game starts"

say "a game starts: reel's OBS starts with its replay buffer running from its start"
T0=$(date +%s.%N)
game
wait_for 20 "the running check to see the game" log_has "game: Ember Pass started"
wait_for 30 "reel's OBS to start" log_has "the bundled OBS started"
log_has "reel's OBS is needed: a game runs" || fail "the app did not say why its OBS starts"
P=$(obs_pid)
[ -n "$P" ] || fail "no OBS of reel's after the game started"
tr '\0' ' ' <"/proc/$P/cmdline" | grep -q -- --startreplaybuffer || fail "OBS started without its replay buffer: $(tr '\0' ' ' <"/proc/$P/cmdline")"
# OBS starts its buffer as it loads, before it answers anyone: asked of OBS every 0.2 s
for _ in $(seq 1 150); do buffer_is true && break; sleep 0.2; done
RUNS=$(since "$T0")
buffer_is true || fail "the replay buffer did not run within 30 s of OBS's start"
wait_for 60 "the app to connect" log_has "obs connected"
SEEN=$(ms_after "$T0" "game: Ember Pass started")
STARTED=$(ms_after "$T0" "the bundled OBS started")
ANSWERED=$(ms_after "$T0" "obs connected")
ok "from the game's start: the running check saw it at $SEEN ms, OBS started at $STARTED ms (--startreplaybuffer), its replay buffer ran by $RUNS ms, the app connected at $ANSWERED ms"
sleep 8
own_frames
xdotool key --clearmodifiers alt+F10
wait_for 30 "OBS to save the replay" log_has "obs saved a replay"
SAVED=$(cat "$LOG"/reel-desktop.log* | grep "obs saved a replay" | tail -1 | sed -n 's/.*obs saved a replay path=\(.*\)$/\1/p')
LEN=$(seconds_of "$SAVED")
python3 -c 'import sys; assert 5 <= float(sys.argv[1]) <= 21, sys.argv[1]' "$LEN" || fail "the replay is $LEN s long"
ok "saved with the Save hotkey: $(basename "$SAVED"), $LEN s, which the buffer held since its start"

say "the game closes: once its grace period is over, reel's OBS closes as Quit closes it, and stays closed"
T1=$(date +%s.%N)
kill "$GAME"
wait "$GAME" 2>/dev/null || true
GAME=""
wait_for 30 "the app to close its OBS" log_has "the bundled OBS closes: nothing needs it now"
wait_for 20 "OBS to exit" no_reel_obs
wait_for 10 "its line to say closed again" sh -c "[ \$(cat $LOG/reel-desktop.log* | grep -c 'the bundled OBS state=\"closed\"') -ge 2 ]"
CLOSING=$(ms_after "$T1" "the bundled OBS closes: nothing needs it now")
EXITED=$(ms_after "$T1" "the bundled OBS exited, after it was asked to close")
[ "$CLOSING" -ge $((GRACE * 1000)) ] || fail "OBS closed $CLOSING ms after the game, inside its grace period of $GRACE s"
log_has "the bundled OBS exited, after it was asked to close pid=[0-9]* code=0 " || fail "OBS did not exit cleanly: $(cat "$LOG"/reel-desktop.log* | grep 'the bundled OBS exited' | tail -1)"
! log_has "the bundled OBS exited by itself" || fail "the close was taken for a crash"
! log_has "starting it again in" || fail "OBS was started again as after a crash"
sleep 5
no_reel_obs || fail "OBS started again by itself"
ok "closed $CLOSING ms after the game (its grace period: $GRACE s), out at $EXITED ms: asked to close (SIGTERM), exit code 0, no crash said, not started again"

say "a session recording with no game: OBS starts for it, records, and closes after it"
n=$(log_n "the bundled OBS started")
c=$(log_n "the bundled OBS closes: nothing needs it now")
T2=$(date +%s.%N)
"$APP" --start-session >>"$E/app.out" 2>&1 || true
wait_for 45 "the session recording to start" log_has "session recording started from the command line"
more_than "the bundled OBS started" "$n" || fail "OBS was not started for the recording"
log_has "reel's OBS is needed: a session recording" || fail "the app did not say why its OBS starts"
REC_AT=$(ms_after "$T2" "session recording started from the command line")
rec_active || fail "OBS does not record"
buffer_is false || fail "the replay buffer runs with no game"
SESSION=$(cat "$LOG"/reel-desktop.log* | grep "session recording started from the command line" | tail -1 | sed -n 's/.*session recording started from the command line: \(.*\)$/\1/p')
sleep 5
# OBS's window opened from OBS's own tray icon meanwhile, which reel is not told of
P=$(obs_pid)
ICON=$(tray_icon "$P")
[ -n "$ICON" ] || fail "OBS's own tray icon is not there"
xdotool click --window "$ICON" 1
wait_for 10 "OBS's window to open from its tray icon" main_shown "$P"
"$APP" --stop-session >>"$E/app.out" 2>&1 || true
wait_for 20 "the recording to stop" log_has "session recording stopped from the command line"
wait_for 20 "the recording to go into the ledger" python3 -c "import json,sys; sys.exit(not any(c.get('recording') and c['path'] == '$SESSION' for c in json.load(open('$D/data/ledger.json'))['clips']))"
wait_for 20 "OBS to stay for its window" log_has "the bundled OBS stays while its window is open"
sleep 6
[ "$(obs_pid)" = "$P" ] || fail "OBS closed with its window open"
REC_LEN=$(seconds_of "$SESSION")
ok "Record from the command line started OBS and recorded $REC_AT ms after it was asked ($(basename "$SESSION"), $REC_LEN s, the replay buffer off); once it stopped and its file was taken, OBS stayed while its window was open"
xdotool click --window "$ICON" 1
wait_for 10 "OBS's window to go back into its tray icon" sh -c "! xdotool search --all --onlyvisible --pid $P --name '^OBS (Studio )?[0-9]'"
wait_for 20 "OBS to close once its window is gone" more_than "the bundled OBS closes: nothing needs it now" "$c"
wait_for 20 "OBS to exit" no_reel_obs
ok "its window hidden, OBS closed"

say "a change made while OBS is closed reaches its next start"
n=$(log_n "the bundled OBS started")
"$APP" --clip-length=25 >>"$E/app.out" 2>&1 || true
wait_for 10 "the change to be saved" python3 -c "import json,sys; sys.exit(json.load(open('$SETTINGS'))['obs']['setup']['clip_seconds'] != 25)"
sleep 4
[ "$(log_n "the bundled OBS started")" -eq "$n" ] || fail "OBS was started for a change of reel's"
no_reel_obs || fail "OBS runs after a change of reel's"
game
wait_for 30 "OBS to start with the game again" more_than "the bundled OBS started" "$n"
wait_for 60 "the app to connect" sh -c "[ \$(cat $LOG/reel-desktop.log* | grep -c 'obs connected') -ge 3 ]"
RB=$(ws GetProfileParameter '{"parameterCategory":"AdvOut","parameterName":"RecRBTime"}' | sed -n 's/.*"parameterValue": "\([0-9]*\)".*/\1/p')
[ "$RB" = 25 ] || fail "OBS's replay length after the change: '$RB'"
ok "the clip length changed to 25 s while OBS was closed, without starting it; OBS's next start, with the game, has it"
kill "$GAME"
wait "$GAME" 2>/dev/null || true
GAME=""
wait_for 30 "OBS to close again" no_reel_obs

say "Quit while OBS is closed: nothing to stop, OBS not started"
n=$(log_n "the bundled OBS started")
T3=$(date +%s.%N)
quit_app
QUIT=$(since "$T3")
[ "$QUIT" -lt 10000 ] || fail "the app took $QUIT ms to quit"
[ "$(log_n "the bundled OBS started")" -eq "$n" ] || fail "Quit started OBS"
ok "quit in $QUIT ms, no OBS started"
if [ -n "${REEL_E2E_MAIN_PID:-}" ]; then
  kill -0 "$REEL_E2E_MAIN_PID" || fail "the user's own OBS stopped"
  ok "the user's own OBS, pid $REEL_E2E_MAIN_PID, ran on beside all this"
fi
kill "$MON" 2>/dev/null || true
trap - EXIT
printf '\nidle with its OBS: %s\nidle without it: %s\n' "$(echo "$WITH" | sed -n 2p)" "$(echo "$WITHOUT" | sed -n 2p)"
