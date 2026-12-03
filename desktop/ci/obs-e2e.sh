#!/usr/bin/env bash
# With REEL_E2E_PASSWORD the clip goes to REEL_E2E_SERVER; without, it is checked here.
set -euo pipefail
SERVER="${REEL_E2E_SERVER:-http://127.0.0.1:8746}"
USER_NAME="${REEL_E2E_USER:-sam}"
PASSWORD="${REEL_E2E_PASSWORD:-}"
APP="${REEL_E2E_APP:-/target/debug/reel-desktop}"
SHOTS="${REEL_E2E_SHOTS:-}"
ROOT="${REEL_E2E_DIR:-/tmp/reel-obs-e2e}"
HERE=$(cd "$(dirname "$0")" && pwd)
rm -rf "$ROOT"
mkdir -p "$ROOT/config" "$ROOT/data" "$ROOT/clips"
[ -n "$SHOTS" ] && mkdir -p "$SHOTS"
LOG="$ROOT/data/logs"
OBSCONF="$ROOT/data/obs/obs-studio"
say() { printf '\n== %s\n' "$*"; }
ok() { printf 'ok   %s\n' "$*"; }
fail() { printf '\nFAILED: %s\n' "$*"; cat "$LOG"/reel-desktop.log* 2>/dev/null | tail -40; grep -i -A5 panicked "$ROOT/app.out" 2>/dev/null | head -20; ls -t "$OBSCONF"/logs/*.txt 2>/dev/null | head -1 | xargs -r -d '\n' tail -n 30; exit 1; }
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
ms_after() { python3 "$HERE/ms-after.py" "$1" "$2" "$LOG"; }
# An app that exited by itself is a failure of its own, not a kill that fails under set -e.
quit_app() { local c=0; kill -TERM "$APP_PID" 2>/dev/null && return; wait "$APP_PID" || c=$?; fail "the app had exited by itself (exit code $c) before it was asked to quit"; }
# reel's OBS is the one whose XDG_CONFIG_HOME is reel's; the user's own runs beside it.
obs_pid() { local p; for p in $(pgrep -x reel-capture; pgrep -x obs); do tr '\0' '\n' < "/proc/$p/environ" 2>/dev/null | grep -qx "XDG_CONFIG_HOME=$ROOT/data/obs" && { echo "$p"; return; }; done; true; }
no_reel_obs() { [ -z "$(obs_pid)" ]; }
reel_obs_not() { local p; p=$(obs_pid); [ -n "$p" ] && [ "$p" != "$1" ]; }
MAIN_CONF="$HOME/.config/obs-studio"
# updates/ holds the news OBS downloads for itself at any time, --disable-updater or not.
main_sum() { (cd "$MAIN_CONF" && find . -type f ! -path './logs/*' ! -path './profiler_data/*' ! -path './crashes/*' ! -path './.sentinel/*' ! -path './updates/*' -print0 | sort -z | xargs -0 sha256sum); }
main_alive() { kill -0 "$MAIN_PID" 2>/dev/null; }
ROOT_WINDOW=$(xwininfo -root -int | sed -n 's/.*Window id: \([0-9]*\).*/\1/p')
# OBS's windows on the screen but its tray icon, a window of a few pixels.
visible_obs_windows() {
  local p w n=0 g
  p=$(obs_pid); [ -n "$p" ] || { echo 0; return; }
  for w in $({ xdotool search --all --onlyvisible --pid "$p" --name "" 2>/dev/null || true; } | grep -vx "$ROOT_WINDOW"); do
    g=$(xdotool getwindowgeometry "$w" 2>/dev/null | sed -n 's/.*Geometry: \([0-9]*\)x\([0-9]*\).*/\1 \2/p')
    set -- $g
    [ "${1:-0}" -le 64 ] && [ "${2:-0}" -le 64 ] && continue
    n=$((n + 1))
  done
  echo "$n"
}
# A still screen would give a replay of an earlier run's bytes, which the server takes for that clip.
own_frames() { xdotool mousemove $((RANDOM % 1200 + 20)) $((RANDOM % 700 + 20)); sleep 2; }
shot() { [ -n "$SHOTS" ] && import -display "$DISPLAY" -window root "$SHOTS/$1.png" || true; }
obs_window_names() { local p; p=$(obs_pid); for w in $(xdotool search --all --onlyvisible --pid "$p" --name "" 2>/dev/null | grep -vx "$ROOT_WINDOW"); do printf '  window %s "%s" %s\n' "$w" "$(xdotool getwindowname "$w" 2>/dev/null)" "$(xdotool getwindowgeometry "$w" 2>/dev/null | sed -n 's/.*Geometry: //p')"; done; }

TOKEN=""
if [ -n "$PASSWORD" ]; then
  say "pair with $SERVER as $USER_NAME"
  JAR="$ROOT/cookies"
  curl -fsS -c "$JAR" -o /dev/null "$SERVER/signin"
  curl -fsS -b "$JAR" -c "$JAR" -o /dev/null -H 'Sec-Fetch-Site: same-origin' \
    --data-urlencode "name=$USER_NAME" --data-urlencode "password=$PASSWORD" --data-urlencode "remember=on" "$SERVER/signin"
  CODE=$(curl -fsS -b "$JAR" -H 'Sec-Fetch-Site: same-origin' -X POST "$SERVER/api/devices/pair-code" | sed -n 's/.*"code":"\([^"]*\)".*/\1/p')
  [ -n "$CODE" ] || fail "no pairing code from the server"
  PAIRED=$(curl -fsS -X POST -H 'content-type: application/json' -d "{\"code\":\"$CODE\",\"name\":\"xvfb obs\"}" "$SERVER/api/device/pair")
  TOKEN=$(echo "$PAIRED" | sed -n 's/.*"token":"\([^"]*\)".*/\1/p')
  [ ${#TOKEN} -eq 43 ] || fail "no token: $PAIRED"
  printf '%s' "$TOKEN" > "$ROOT/config/token"
  chmod 600 "$ROOT/config/token"
  SERVER_URL="$SERVER"
else
  SERVER_URL=""
fi

say "the app's settings: the OBS that came with it, a 20 s clip at Light, the Save and Record hotkeys, a reminder every minute"
cat > "$ROOT/config/settings.json" <<JSON
{
  "server_url": "$SERVER_URL",
  "device_name": "xvfb obs",
  "obs": { "bundled": true, "start_replay": true,
           "setup": { "done": true, "clip_seconds": 20, "quality": "light", "encoder": "obs_x264", "game": false,
                      "screen": { "width": 1280, "height": 800, "hz": 30 }, "format": "mkv",
                      "mic": "micsink.monitor", "noise": "rnnoise", "gate": true, "own_tracks": true } },
  "clips_dir": "$ROOT/clips",
  "stable_seconds": 2,
  "cache": { "gb": 5, "days": 14 },
  "hotkeys": { "share_last": "", "save_share": "", "upload_last": "", "save": "Alt+F10", "record": "Alt+F9" },
  "session": { "remind_minutes": 1, "grace_seconds": 5 },
  "startup": { "autostart": false, "elevated": false },
  "log_level": "debug"
}
JSON
# Two games of Games and apps, stand-ins started only where the rules for games are tried: a heavy
# one with its replay buffer off, and one that records by itself.
mkdir -p "$ROOT/games/heavy" "$ROOT/games/ember"
# copies of python3: a coreutils of one binary for all (uutils) runs nothing under another name
cp "$(readlink -f "$(command -v python3)")" "$ROOT/games/heavy/heavygame"
cp "$(readlink -f "$(command -v python3)")" "$ROOT/games/ember/emberpass"
cat > "$ROOT/config/programs.json" <<JSON
{ "entries": [
  { "id": "p-heavy", "path": "$ROOT/games/heavy/heavygame", "name": "Heavy Game", "class": "game",
    "own": { "buffer": "off" }, "came": "hand", "came_at": "2026-11-01T10:00:00Z" },
  { "id": "p-ember", "path": "$ROOT/games/ember/emberpass", "name": "Ember Pass", "class": "game",
    "own": { "record": "on" }, "came": "hand", "came_at": "2026-11-01T10:00:00Z" }
] }
JSON

# SVT-AV1 as the setup's test would leave it: one this OBS lists, so it may be chosen.
printf '{"tested":[{"id":"ffmpeg_svt_av1","ok":true,"why":""}]}' > "$ROOT/data/encoders.json"

# A silent microphone of its own: the null sink's monitor would bring every sound in twice.
pactl load-module module-null-sink sink_name=micsink >/dev/null
pactl set-default-sink null

say "the user's own OBS, with its settings where OBS keeps them"
rm -rf "$MAIN_CONF"
mkdir -p "$MAIN_CONF"
printf '[General]\nEnableAutoUpdates=false\nInfoIncrement=-1\n' > "$MAIN_CONF/global.ini"
printf '[General]\nFirstRun=true\nConfirmOnExit=false\n' > "$MAIN_CONF/user.ini"
env -u XDG_CONFIG_HOME obs --minimize-to-tray --disable-updater >"$ROOT/main-obs.out" 2>&1 &
MAIN_PID=$!
wait_for 60 "the user's OBS to write its profile" sh -c "ls $MAIN_CONF/basic/profiles/*/basic.ini"
sleep 8
MAIN_BEFORE=$(main_sum)
ok "the user's OBS runs, pid $MAIN_PID, its settings in $MAIN_CONF ($(echo "$MAIN_BEFORE" | wc -l) files)"

say "start the app hidden: it finds the OBS installed here"
# No notification server runs here: the calls reel makes are read off the session bus.
dbus-monitor --session "type=method_call,interface=org.freedesktop.Notifications,member=Notify" >"$ROOT/notifications.txt" 2>&1 &
notified() { grep -qF "string \"$1\"" "$ROOT/notifications.txt"; }
export REEL_DESKTOP_DIR="$ROOT"
"$APP" --hidden >"$ROOT/app.out" 2>&1 &
APP_PID=$!
trap 'kill -9 $APP_PID 2>/dev/null || true; pkill -9 -x obs 2>/dev/null || true; pkill -9 -x reel-capture 2>/dev/null || true' EXIT
wait_for 30 "the app to start" log_has "reel desktop starts"
log_has "reel's own OBS is the one installed here" || fail "the app did not find the OBS installed here"
wait_for 30 "the app to start OBS" log_has "the bundled OBS started"
wait_for 10 "reel's OBS, run as reel-capture" sh -c "pgrep -x reel-capture"
FIRST=$(obs_pid)
[ -n "$FIRST" ] || fail "no OBS process of reel's"
main_alive || fail "the user's OBS stopped"
! log_has "your own OBS is running" || fail "reel's OBS waited for the user's"
ok "two OBS side by side: the user's, pid $MAIN_PID, and reel's, pid $FIRST, with --multi and its own settings ($(log_has 'the OBS installed on this PC (/usr/local/bin/obs)' && echo '/usr/local/bin/obs' || echo 'which?'))"

say "what the app wrote for OBS"
[ -f "$OBSCONF/basic/profiles/reel/basic.ini" ] || fail "no profile"
grep -q '^RecRB=true$' "$OBSCONF/basic/profiles/reel/basic.ini" || fail "the profile has no replay buffer"
grep -q '^RecRBTime=20$' "$OBSCONF/basic/profiles/reel/basic.ini" || fail "the replay buffer is not 20 s"
grep -q "^RecFilePath=$ROOT/clips$" "$OBSCONF/basic/profiles/reel/basic.ini" || fail "OBS records elsewhere than the clips folder"
grep -q '^FPSType=1$' "$OBSCONF/basic/profiles/reel/basic.ini" && grep -q '^FPSInt=30$' "$OBSCONF/basic/profiles/reel/basic.ini" || fail "the profile's frame rate is not Light's 30: $(grep '^FPS' "$OBSCONF/basic/profiles/reel/basic.ini" | tr '\n' ' ')"
python3 -c 'import json,sys; c=json.load(open(sys.argv[1])); ids={s["id"] for s in c["sources"]} | {c.get("DesktopAudioDevice1", {}).get("id")}; assert {"scene","xshm_input","pulse_output_capture"} <= ids, ids' "$OBSCONF/basic/scenes/reel.json" || fail "the scene collection"
python3 -c 'import json,sys; w=json.load(open(sys.argv[1])); assert w["server_port"]==4466 and w["auth_required"] and len(w["server_password"])==43' "$OBSCONF/plugin_config/obs-websocket/config.json" || fail "the WebSocket settings"
ok "the profile (a 20 s replay buffer into the clips folder at 30 frames a second), the scene (the screen), the WebSocket (port 4466, a 43-character password)"

say "OBS connects, hidden"
wait_for 60 "the app to connect to OBS" log_has "obs connected"
ok "connected: $(cat "$LOG"/reel-desktop.log* | grep -o 'obs_version=[^ ]*' | tail -1)"
PW=$(python3 -c 'import json, sys; print(json.load(open(sys.argv[1]))["obs"]["setup"]["password"])' "$ROOT/config/settings.json")
ws() { python3 "$HERE/obs-ws.py" 4466 "$PW" "$@"; }
buffer() { ws GetReplayBufferStatus '{}' 2>/dev/null | sed -n 's/.*"outputActive": \([a-z]*\).*/\1/p'; }
buffer_is() { [ "$(buffer)" = "$1" ]; }
newest_obs_log() { ls -t "$OBSCONF"/logs/*.txt | head -1; }
sh "$HERE/check-obs-requests.sh" 4466 "$PW" || fail "the protocol"
VIDEO=$(ws GetVideoSettings '{}' | cut -d' ' -f2-) || fail "OBS did not answer GetVideoSettings"
echo "$VIDEO" | python3 -c 'import json, sys; v = json.load(sys.stdin); assert (v["outputWidth"], v["outputHeight"], v["fpsNumerator"], v["fpsDenominator"]) == (1280, 800, 30, 1), v' || fail "OBS's video is not Light's: $VIDEO"
ok "OBS reports Light's video: 1280x800, the 800 lines of the screen, at 30/1 frames a second"
wait_for 20 "the app to read the microphone's filters" log_has "the microphone's filters in OBS"
FILTERS=$(cat "$LOG"/reel-desktop.log* | grep "the microphone's filters in OBS" | tail -1)
echo "$FILTERS" | grep -q "Noise suppression (noise_suppress_filter_v2)" && echo "$FILTERS" | grep -q "Noise gate (noise_gate_filter)" || fail "the microphone's filters: $FILTERS"
ok "the microphone in OBS has the noise suppression (RNNoise) and the gate, as OBS reports them"
sleep 4
[ "$(visible_obs_windows)" = "0" ] || { shot obs-visible; obs_window_names; fail "OBS shows $(visible_obs_windows) window(s)"; }
ok "no OBS window shows (no main window, no wizard, no dialog)"
shot obs-hidden
grep -q -i "replay buffer" "$OBSCONF"/logs/*.txt 2>/dev/null && ok "OBS's own log: $(grep -h -i -m1 'replay buffer' "$OBSCONF"/logs/*.txt | sed 's/^[0-9:. ]*//')" || true

say "the replay buffer fills, the Save hotkey saves a clip"
ffmpeg -nostdin -loglevel error -re -f lavfi -i "sine=frequency=440:sample_rate=48000:duration=40" -af volume=-12dB -f pulse -device null "a tone" &
TONE=$!
sleep 22
n=$(log_n "obs saved a replay")
own_frames
cues=$(log_n "cue captured played")
KEY=$(date +%s.%N)
xdotool key --clearmodifiers alt+F10
wait_for 30 "OBS to save the replay" log_has "obs saved a replay"
wait_for 10 "the save's sound" ms_after "$KEY" "cue captured played"
SOUND=$(ms_after "$KEY" "cue captured played")
WRITTEN=$(ms_after "$KEY" "obs saved a replay")
sleep 4
[ "$(log_n "cue captured played")" -eq $((cues + 1)) ] || fail "the save's sound played $(( $(log_n "cue captured played") - cues )) times"
[ "$SOUND" -lt 1000 ] && [ "$SOUND" -lt "$WRITTEN" ] || fail "the save's sound came $SOUND ms after the key, OBS's replay at $WRITTEN ms"
ok "the key to the save's sound: $SOUND ms, once, as OBS took the save; OBS had written the replay at $WRITTEN ms"
SAVED=$(cat "$LOG"/reel-desktop.log* | grep "obs saved a replay" | tail -1 | sed -n 's/.*path=\(.*\) obs saved a replay$/\1/p; s/.*obs saved a replay path=\(.*\)$/\1/p')
[ -n "$SAVED" ] || fail "no path in the log"
RATE=$(ffprobe -v error -select_streams v:0 -show_entries stream=r_frame_rate -of csv=p=0 "$SAVED") || fail "ffprobe did not read the replay"
python3 -c 'import sys; n, d = map(int, sys.argv[1].split("/")); assert abs(n / d - 30) < 0.5' "$RATE" || fail "the replay's frame rate is $RATE, not Light's 30"
ok "saved: $SAVED, its video at $RATE frames a second"
TITLES=$(ffprobe -v error -select_streams a -show_entries stream_tags=title -of csv=p=0 "$SAVED" | paste -sd '|')
[ "$TITLES" = "Full mix|Microphone|Desktop" ] || fail "the replay's audio tracks: '$TITLES'"
ok "the replay carries each source on a track of its own, named: $TITLES"
kill "$TONE" 2>/dev/null || true
level() { ffmpeg -nostdin -i "$SAVED" -map "0:a:$1" -af volumedetect -f null - 2>&1 | sed -n 's/.*mean_volume: \([^ ]*\) dB.*/\1/p'; }
FULL_DB=$(level 0); MIC_DB=$(level 1); DESK_DB=$(level 2)
python3 -c 'import sys; f, m, d = map(float, sys.argv[1:]); assert -40 < d < -6 and abs(f - d) < 1.0 and m < -60, (f, m, d)' "$FULL_DB" "$MIC_DB" "$DESK_DB" || fail "a tone into desktop audio: full mix $FULL_DB dB, microphone $MIC_DB dB, desktop $DESK_DB dB"
ok "a tone played into desktop audio is in the full mix once, at its own level: full mix $FULL_DB dB, desktop $DESK_DB dB (doubled it would be 6 dB more), the microphone silent ($MIC_DB dB)"
if [ -n "$TOKEN" ]; then
  wait_for 180 "the upload to be confirmed" grep -qE '"state": "(confirmed|deleted)"' "$ROOT/data/ledger.json"
  CLIP_ID=$(sed -n 's/.*"clip_id": "\([^"]*\)".*/\1/p' "$ROOT/data/ledger.json" | head -1)
  ok "uploaded to $SERVER as clip $CLIP_ID"
  ready() { curl -fsS -H "Authorization: Bearer $TOKEN" "$SERVER/api/device/clips/$CLIP_ID" | grep -q '"ready":true'; }
  wait_for 120 "the server to publish the clip" ready
  ok "the server published it"
  curl -fsS -b "$JAR" "$SERVER/clips/$CLIP_ID" | grep -q '"tracks":\["Full mix","Microphone","Desktop"\]' || fail "the clip's tracks on the server"
  ok "the server keeps them by name: the editor's rows Full mix, Microphone, Desktop"
else
  wait_for 20 "the app to find the clip" log_has "clip found"
  python3 - "$ROOT/clips" <<'PY' || fail "the saved clip is not a 15 to 25 s video"
import json, subprocess, sys, glob, os
f = sorted(glob.glob(os.path.join(sys.argv[1], "Replay*")))[-1]
d = float(json.loads(subprocess.check_output(["ffprobe", "-v", "error", "-show_entries", "format=duration", "-of", "json", f]))["format"]["duration"])
print("ok   the clip is %s, %.1f s" % (os.path.basename(f), d))
assert 15 <= d <= 25
PY
fi

say "a session recording while the replay buffer runs: started from the command line, a replay saved during it, a reminder at the minute the setting asks for, stopped by the hotkey"
rec_active() { ws GetRecordStatus '{}' 2>/dev/null | grep -q '"outputActive": true'; }
session_file() { cat "$LOG"/reel-desktop.log* | grep "session recording started $1" | tail -1 | sed -n "s/.*session recording started $1: \(.*\)$/\1/p"; }
in_ledger_as_recording() { python3 -c 'import json,sys; l=json.load(open(sys.argv[1])); c=[c for c in l["clips"] if c["path"]==sys.argv[2]]; sys.exit(not (c and c[0].get("recording")))' "$ROOT/data/ledger.json" "$1"; }
seconds_of() { ffprobe -v error -show_entries format=duration -of csv=p=0 "$1"; }
cues=$(log_n "cue session played")
replays=$(log_n "obs saved a replay")
OLOG=$(newest_obs_log)
OL=$(wc -l < "$OLOG")
T0=$(date +%s)
"$APP" --record-session >>"$ROOT/app.out" 2>&1 || true
wait_for 20 "the session recording to start" log_has "session recording started from the command line"
rec_active || fail "OBS does not record"
wait_for 10 "OBS's own log to have the recording's start" sh -c "tail -n +$OL '$OLOG' | grep -q 'Recording Start'"
! tail -n +"$OL" "$OLOG" | grep -q "x264 encoder" || fail "OBS started an encoder for the recording: $(tail -n +"$OL" "$OLOG" | grep -m3 'x264 encoder')"
buffer_is true || fail "the replay buffer stopped with the recording's start"
SESSION=$(session_file "from the command line")
[ -n "$SESSION" ] && [ "$(dirname "$SESSION")" = "$ROOT/clips" ] || fail "the session recording's file: '$SESSION'"
wait_for 10 "the start's sound" sh -c "[ \$(cat $LOG/reel-desktop.log* | grep -c 'cue session played') -gt $cues ]"
wait_for 10 "the tray's line" log_has "line=recording, under a minute"
ok "started from the command line: OBS records into $(basename "$SESSION") beside the running replay buffer, on the buffer's encoder (its own log starts no second x264), the start's sound played, the tray's line says it"
sleep 8
own_frames
xdotool key --clearmodifiers alt+F10
wait_for 30 "a replay saved during the session recording" sh -c "[ \$(cat $LOG/reel-desktop.log* | grep -c 'obs saved a replay') -gt $replays ]"
DURING=$(cat "$LOG"/reel-desktop.log* | grep "obs saved a replay" | tail -1 | sed -n 's/.*obs saved a replay path=\(.*\)$/\1/p')
[ -f "$DURING" ] && [ "$DURING" != "$SESSION" ] || fail "the replay saved during the recording: '$DURING'"
! in_ledger_as_recording "$DURING" || fail "the replay saved during the recording is marked as a recording"
rec_active || fail "the save stopped the recording"
ok "a replay saved during it: $(basename "$DURING"), a clip as any other; the recording goes on"
wait_for 80 "the reminder at a minute" log_has "session recording reminder: 1 min so far"
wait_for 10 "the reminder's notification" notified "Still recording a session"
grep -A1 'string "Still recording a session"' "$ROOT/notifications.txt" | grep -q "1 min so far. Alt+F9, the tray or the window stops it." || fail "the reminder's words: $(grep -A1 'Still recording a session' "$ROOT/notifications.txt" | tail -1)"
[ "$(log_n "cue session played")" -eq $((cues + 2)) ] || fail "the reminder's sound: $(( $(log_n "cue session played") - cues )) session cues"
ok "the reminder at 1 min, as the setting asks: its sound and its notification (\"Still recording a session\", \"1 min so far. Alt+F9, the tray or the window stops it.\")"
xdotool key --clearmodifiers alt+F9
wait_for 20 "the hotkey to stop it" log_has "session recording stopped by the hotkey after 1 min: $SESSION"
T1=$(date +%s)
wait_for 20 "the recording to be taken" in_ledger_as_recording "$SESSION"
rec_active && fail "OBS still records"
buffer_is true || fail "the replay buffer stopped with the recording"
LEN=$(seconds_of "$SESSION")
python3 -c 'import sys; d, t = float(sys.argv[1]), int(sys.argv[2]); assert t - 8 <= d <= t + 1, (d, t)' "$LEN" "$((T1 - T0))" || fail "the recording is $LEN s long, the session ran $((T1 - T0)) s"
cat "$LOG"/reel-desktop.log* | grep "clip found" | grep -F "$SESSION" | grep -q "recording=true" || fail "the recording was not found as one"
ok "stopped by the hotkey: $(basename "$SESSION"), $LEN s of the $((T1 - T0)) s it ran, in the app's ledger as a recording; the replay buffer runs on"

say "OBS killed: started again, connected again, no safe mode question; the session recording it made is kept"
"$APP" --start-session >>"$ROOT/app.out" 2>&1 || true
wait_for 20 "a session recording to start before OBS is killed" sh -c "[ \$(cat $LOG/reel-desktop.log* | grep -c 'session recording started from the command line') -ge 2 ]"
KILLED=$(session_file "from the command line")
sleep 6
c=$(log_n "obs connected")
kill -9 "$FIRST"
wait_for 30 "OBS to be started again" reel_obs_not "$FIRST"
SECOND=$(obs_pid)
ok "started again, pid $SECOND"
wait_for 60 "the app to connect again" sh -c "[ \$(cat $LOG/reel-desktop.log* | grep -c 'obs connected') -gt $c ]"
sleep 4
[ "$(visible_obs_windows)" = "0" ] || { shot obs-after-crash; fail "OBS shows a window after the crash (the safe mode question?)"; }
ok "connected again, nothing shows"
wait_for 30 "the replay buffer to run again after the crash" buffer_is true
log_has "the bundled OBS exited by itself (exit code -1); the end of OBS's own log:" || fail "OBS's own log is not in reel's log after it stopped"
ok "the replay buffer runs again, as before the crash; reel's log has the end of OBS's own log: $(cat "$LOG"/reel-desktop.log* | grep -A3 "the end of OBS's own log" | tail -1 | cut -c1-100)"
wait_for 40 "the session recording to end with OBS" log_has "session recording stopped by OBS ending after"
wait_for 10 "the notification that OBS stopped" notified "OBS stopped during a session recording"
wait_for 20 "what OBS recorded to be taken" in_ledger_as_recording "$KILLED"
KEPT=$(seconds_of "$KILLED")
python3 -c 'import sys; assert float(sys.argv[1]) >= 3' "$KEPT" || fail "the file OBS left: $KEPT s"
rec_active && fail "the OBS started again records by itself"
ok "OBS killed mid recording: the notification says so, $(basename "$KILLED") is kept ($KEPT s, read whole) and taken as a recording"

say "a crash loop after an encoder change: OBS stops right after each start until reel changes the encoder back"
ADV="$OBSCONF/basic/profiles/reel/basic.ini"
# Stands in for an encoder that crashes OBS: an OBS of reel's started with it is killed 2 s in.
(
  while :; do
    p=$(obs_pid)
    if [ -n "$p" ] && grep -q '^RecEncoder=ffmpeg_svt_av1$' "$ADV"; then
      sleep 2
      kill -9 "$p" 2>/dev/null && echo "killed $p" >>"$ROOT/killed.txt"
    fi
    sleep 0.2
  done
) &
KILLER=$!
# A crash loop changes back only an encoder no replay was saved with yet: SVT-AV1 is tested, and
# the last replay is x264's.
python3 -c 'import json,sys; k=json.load(open(sys.argv[1])); sys.exit(k.get("worked") != "obs_x264")' "$ROOT/data/encoders.json" || fail "the last replay is not x264's: $(cat "$ROOT/data/encoders.json")"
c=$(log_n "obs connected")
"$APP" --encoder=ffmpeg_svt_av1 >>"$ROOT/app.out" 2>&1 || true
wait_for 60 "OBS to start with SVT-AV1" grep -q '^RecEncoder=ffmpeg_svt_av1$' "$ADV"
wait_for 60 "reel to change the encoder back" log_has "OBS stopped right after it started; its encoder is changed back"
wait_for 60 "OBS's profile to have x264 again" grep -q '^RecEncoder=obs_x264$' "$ADV"
kill "$KILLER" 2>/dev/null || true
wait_for 60 "the app to connect to OBS with x264" sh -c "[ \$(cat $LOG/reel-desktop.log* | grep -c 'obs connected') -gt $c ]"
wait_for 30 "the replay buffer to run with x264" buffer_is true
python3 -c 'import json,sys; e=json.load(open(sys.argv[1]))["obs"]["setup"]["encoder"]; sys.exit(e != "obs_x264")' "$ROOT/config/settings.json" || fail "the app's settings do not have x264"
python3 -c 'import json,sys; k=json.load(open(sys.argv[1])); sys.exit(not any(v["id"] == "ffmpeg_svt_av1" and not v["ok"] for v in k["tested"]))' "$ROOT/data/encoders.json" || fail "SVT-AV1 is not refused: $(cat "$ROOT/data/encoders.json")"
WORDS="OBS stopped right after it started with SVT-AV1 (CPU), so reel records with x264 (CPU) again"
wait_for 20 "the notification" notified "Encoder changed back"
notified "$WORDS" || fail "the notification's words: $(grep -A1 'Encoder changed back' "$ROOT/notifications.txt" | tail -1)"
wait_for 20 "the tray's state line" log_has "line=encoder changed back"
ok "SVT-AV1, tested but no replay saved with it, stopped OBS $(wc -l <"$ROOT/killed.txt") time(s) right after its start; reel went back to x264, the encoder of the last replay, in its settings and OBS's, refused SVT-AV1 until the setup tests it, started OBS (the buffer runs) and said so in a notification (\"$WORDS\") and the tray's first line (\"encoder changed back\")"

say "the app quits while a session recording runs: it is stopped first and its file kept whole, then OBS stops"
# the encoder step leaves OBS starting again: a start is refused until the app is connected
for _ in $(seq 1 12); do
  [ "$(log_n "session recording started from the command line")" -ge 3 ] && break
  "$APP" --start-session >>"$ROOT/app.out" 2>&1 || true
  sleep 5
done
[ "$(log_n "session recording started from the command line")" -ge 3 ] || fail "no session recording before the quit: $(cat "$LOG"/reel-desktop.log* | grep 'session recording did not start' | tail -1)"
QUITTED=$(session_file "from the command line")
sleep 5
quit_app
wait_for 20 "the quit to stop the session recording" log_has "quit: the session recording is stopped and its file taken"
wait_for 20 "the stop by Quit" log_has "session recording stopped by reel's Quit after"
wait_for 20 "the app to stop OBS" log_has "stopping the bundled OBS"
wait_for 20 "OBS to exit" no_reel_obs
wait_for 20 "the app to exit" sh -c "! kill -0 $APP_PID"
log_has "the bundled OBS exited" || fail "the app did not see OBS exit"
in_ledger_as_recording "$QUITTED" || fail "the recording stopped by Quit is not in the ledger as one"
QL=$(seconds_of "$QUITTED")
python3 -c 'import sys; assert float(sys.argv[1]) >= 3' "$QL" || fail "the recording stopped by Quit: $QL s"
ok "Quit stopped the session recording before OBS ($(basename "$QUITTED"), $QL s, whole), took it as a recording, then OBS exited with the app"
trap - EXIT

say "an MP4 drops the tracks' names: the app gives them with the upload"
n=$(log_n "obs connected")
"$APP" --hidden >>"$ROOT/app.out" 2>&1 &
APP_PID=$!
trap 'kill -9 $APP_PID 2>/dev/null || true; pkill -9 -x obs 2>/dev/null || true; pkill -9 -x reel-capture 2>/dev/null || true' EXIT
wait_for 60 "the app to connect to OBS again" sh -c "[ \$(cat $LOG/reel-desktop.log* | grep -c 'obs connected') -gt $n ]"
n=$(log_n "the bundled OBS started")
"$APP" --format=hybrid_mp4 >>"$ROOT/app.out" 2>&1 || true
wait_for 60 "OBS to start again with the format changed in the app" sh -c "[ \$(cat $LOG/reel-desktop.log* | grep -c 'the bundled OBS started') -gt $n ]"
grep -q '^RecFormat2=hybrid_mp4$' "$OBSCONF/basic/profiles/reel/basic.ini" || fail "the format changed in the app was not written into OBS"
wait_for 60 "the app to connect to the OBS started again" sh -c "[ \$(cat $LOG/reel-desktop.log* | grep 'obs connected' | tail -1 | cut -c1-19 | tr -d 'T:-') -gt \$(cat $LOG/reel-desktop.log* | grep 'the bundled OBS started' | tail -1 | cut -c1-19 | tr -d 'T:-') ]"
sleep 22
n=$(log_n "obs saved a replay")
own_frames
xdotool key --clearmodifiers alt+F10
wait_for 30 "OBS to save the MP4 replay" sh -c "[ \$(cat $LOG/reel-desktop.log* | grep -c 'obs saved a replay') -gt $n ]"
MP4=$(cat "$LOG"/reel-desktop.log* | grep "obs saved a replay" | tail -1 | sed -n 's/.*path=\(.*\) obs saved a replay$/\1/p; s/.*obs saved a replay path=\(.*\)$/\1/p')
case "$MP4" in *.mp4) ;; *) fail "the replay is not an MP4: $MP4" ;; esac
STREAMS=$(ffprobe -v error -select_streams a -show_entries stream=index -of csv=p=0 "$MP4" | wc -l)
TITLES=$(ffprobe -v error -select_streams a -show_entries stream_tags=title -of csv=p=0 "$MP4" | tr -d '\n')
[ "$STREAMS" = 3 ] && [ -z "$TITLES" ] || fail "the MP4's audio: $STREAMS streams, titles '$TITLES'"
ok "the MP4 carries the three tracks, without their names (OBS's muxer writes them as titles, which MP4 drops)"
if [ -n "$TOKEN" ]; then
  wait_for 180 "the MP4's upload to be confirmed" sh -c "cat $LOG/reel-desktop.log* | grep 'upload confirmed' | grep -qF '$MP4'"
  MP4_CLIP=$(cat "$LOG"/reel-desktop.log* | grep 'upload confirmed' | grep -F "$MP4" | tail -1 | sed -n 's/.* clip=\([0-9A-Z]*\).*/\1/p')
  [ -n "$MP4_CLIP" ] || fail "no clip id for the MP4"
  ready_mp4() { curl -fsS -H "Authorization: Bearer $TOKEN" "$SERVER/api/device/clips/$MP4_CLIP" | grep -q '"ready":true'; }
  wait_for 120 "the server to publish the MP4" ready_mp4
  curl -fsS -b "$JAR" "$SERVER/clips/$MP4_CLIP" | grep -q '"tracks":\["Full mix","Microphone","Desktop"\]' || fail "the MP4's tracks on the server are not named"
  ok "the server names them as the app said: Full mix, Microphone, Desktop"
fi
quit_app
wait_for 20 "OBS to exit" no_reel_obs
wait_for 20 "the app to exit" sh -c "! kill -0 $APP_PID"
trap - EXIT

say "changed in OBS: shown in the app when OBS is hidden again, and kept over the next start"
PW=$(python3 -c 'import json, sys; print(json.load(open(sys.argv[1]))["obs"]["setup"]["password"])' "$ROOT/config/settings.json")
ws() { python3 "$HERE/obs-ws.py" 4466 "$PW" "$@"; }
n=$(log_n "obs connected")
"$APP" --hidden >>"$ROOT/app.out" 2>&1 &
APP_PID=$!
trap 'kill -9 $APP_PID 2>/dev/null || true; pkill -9 -x obs 2>/dev/null || true; pkill -9 -x reel-capture 2>/dev/null || true' EXIT
wait_for 60 "the app to connect to OBS again" sh -c "[ \$(cat $LOG/reel-desktop.log* | grep -c 'obs connected') -gt $n ]"
n=$(log_n "read from OBS")
ws SetProfileParameter '{"parameterCategory":"AdvOut","parameterName":"RecRBTime","parameterValue":"45"}' \
   SetProfileParameter '{"parameterCategory":"Video","parameterName":"FPSType","parameterValue":"2"}' \
   SetProfileParameter '{"parameterCategory":"Video","parameterName":"FPSNum","parameterValue":"30000"}' \
   SetProfileParameter '{"parameterCategory":"Video","parameterName":"FPSDen","parameterValue":"1001"}' \
   SetInputVolume '{"inputName":"Desktop audio","inputVolumeDb":-6}' \
   SetInputSettings '{"inputName":"Screen","inputSettings":{"show_cursor":false}}' >/dev/null || fail "OBS took no change"
ok "changed in OBS, as its Settings and its Audio Mixer would: the replay time 45 s, 29.97 fps, the desktop audio at -6 dB, the screen without the cursor"
"$APP" --hide-obs >>"$ROOT/app.out" 2>&1 || true
wait_for 20 "the app to read what was changed in OBS" sh -c "[ \$(cat $LOG/reel-desktop.log* | grep -c 'read from OBS') -gt $n ]"
python3 - "$ROOT/config/settings.json" <<'PY' || fail "the app's settings do not have what was changed in OBS"
import json, sys
s = json.load(open(sys.argv[1]))["obs"]["setup"]
assert s["clip_seconds"] == 45, s["clip_seconds"]
assert s["quality"] == "custom" and s["custom_video"]["fps"] == [30000, 1001], (s["quality"], s["custom_video"])
assert s["volumes"].get("Desktop audio") == -6.0, s["volumes"]
PY
ok "Hide OBS read them into the app's settings, which its page shows: $(cat "$LOG"/reel-desktop.log* | grep 'read from OBS' | tail -1 | sed 's/.*read=//; s/ read from OBS$//')"
ws SetInputVolume '{"inputName":"Microphone","inputVolumeDb":-3}' >/dev/null || fail "OBS took no volume"
quit_app
wait_for 20 "OBS to exit" no_reel_obs
wait_for 20 "the app to exit" sh -c "! kill -0 $APP_PID"
ok "the microphone at -3 dB in OBS's mixer, then the app quits; OBS saves its mixer as it exits"
n=$(log_n "obs connected")
"$APP" --hidden >>"$ROOT/app.out" 2>&1 &
APP_PID=$!
wait_for 60 "the app to connect to OBS again" sh -c "[ \$(cat $LOG/reel-desktop.log* | grep -c 'obs connected') -gt $n ]"
PROFILE="$OBSCONF/basic/profiles/reel/basic.ini"
grep -q '^RecRBTime=45$' "$PROFILE" && grep -q '^FPSNum=30000$' "$PROFILE" && grep -q '^FPSDen=1001$' "$PROFILE" || fail "reel wrote over what was changed in OBS: $(grep -E '^(RecRBTime|FPS)' "$PROFILE" | tr '\n' ' ')"
python3 - "$OBSCONF/basic/scenes/reel.json" <<'PY' || fail "the scene collection lost what was changed in OBS"
import json, math, sys
c = json.load(open(sys.argv[1]))
src = {s["name"]: s for s in c["sources"]}
for k in ("DesktopAudioDevice1", "AuxAudioDevice1"):
    if isinstance(c.get(k), dict):
        src.setdefault(c[k]["name"], c[k])
assert src["Screen"]["settings"]["show_cursor"] is False, src["Screen"]["settings"]
assert abs(20 * math.log10(src["Desktop audio"]["volume"]) + 6) < 0.1, src["Desktop audio"]["volume"]
assert abs(20 * math.log10(src["Microphone"]["volume"]) + 3) < 0.1, src["Microphone"]["volume"]
PY
wait_for 30 "OBS to log its video at 29.97" sh -c "ls -t '$OBSCONF'/logs/*.txt | head -1 | xargs -d '\n' grep -q '30000/1001'"
python3 - "$ROOT/config/settings.json" <<'PY' || fail "the app does not show the microphone's level from OBS"
import json, sys
s = json.load(open(sys.argv[1]))["obs"]["setup"]
assert s["clip_seconds"] == 45 and s["volumes"].get("Microphone") == -3.0, (s["clip_seconds"], s["volumes"])
PY
ok "the next start: OBS has 45 s and 29.97 fps (its own log: $(ls -t "$OBSCONF"/logs/*.txt | head -1 | xargs -d '\n' grep -h -m1 '30000/1001' | sed 's/^[0-9:. ]*//; s/  */ /g')), the cursor off, both levels; the app took the microphone's level at the start"

quit_app
wait_for 20 "OBS to exit" no_reel_obs
wait_for 20 "the app to exit" sh -c "! kill -0 $APP_PID"
trap - EXIT

say "OBS's simple output mode set in OBS: it stands, reel turns the replay buffer on, and its clip length reaches that mode"
PROFILE="$OBSCONF/basic/profiles/reel/basic.ini"
python3 - "$PROFILE" "$ROOT/clips" <<'PY'
import sys
p, clips = sys.argv[1], sys.argv[2]
lines = open(p, encoding="utf-8-sig").read().splitlines()
def put(section, key, value):
    sec = None
    for i, line in enumerate(lines):
        if line.startswith("["):
            if sec == section:
                lines.insert(i, f"{key}={value}")
                return
            sec = line.strip()[1:-1]
        elif sec == section and line.split("=", 1)[0] == key:
            lines[i] = f"{key}={value}"
            return
    if sec != section:
        lines.extend(["", f"[{section}]"])
    lines.append(f"{key}={value}")
put("Output", "Mode", "Simple")
for k, v in (("RecQuality", "Small"), ("RecFormat2", "mkv"), ("RecRBTime", "10"), ("RecRB", "false"), ("FilePath", clips)):
    put("SimpleOutput", k, v)
open(p, "w", encoding="utf-8").write("\n".join(lines) + "\n")
PY
simple() { python3 - "$PROFILE" "$1" <<'PY'
import sys
p, key = sys.argv[1], sys.argv[2]
sec, out = None, {}
for line in open(p, encoding="utf-8-sig"):
    line = line.strip()
    if line.startswith("["):
        sec = line[1:-1]
    elif "=" in line and sec == "SimpleOutput":
        k, v = line.split("=", 1)
        out[k] = v
print(out.get(key, ""))
PY
}
n=$(log_n "obs connected")
"$APP" --hidden >>"$ROOT/app.out" 2>&1 &
APP_PID=$!
trap 'kill -9 $APP_PID 2>/dev/null || true; pkill -9 -x obs 2>/dev/null || true; pkill -9 -x reel-capture 2>/dev/null || true' EXIT
wait_for 60 "the app to connect to OBS in its simple output mode" sh -c "[ \$(cat $LOG/reel-desktop.log* | grep -c 'obs connected') -gt $n ]"
grep -q '^Mode=Simple$' "$PROFILE" && grep -q '^RecQuality=Small$' "$PROFILE" || fail "OBS's output settings were written over"
[ "$(simple RecRB)" = true ] && [ "$(simple RecRBTime)" = 10 ] || fail "the start did more or less than the replay buffer on: RecRB=$(simple RecRB) RecRBTime=$(simple RecRBTime)"
wait_for 20 "the app to show OBS's clip length" python3 -c "import json,sys; sys.exit(json.load(open('$ROOT/config/settings.json'))['obs']['setup']['clip_seconds'] != 10)"
ok "OBS's simple output mode and its quality stand, its clip length too (10 s, which the app shows); the start only turned the replay buffer on"
wait_for 30 "OBS's replay buffer to start with its own settings" sh -c "ls -t '$OBSCONF'/logs/*.txt | head -1 | xargs -d '\n' grep -q 'Replay Buffer Start'"
ok "OBS's own log: $(newest_obs_log | xargs -d '\n' grep -h -m1 'simple_video_recording' | sed 's/^[0-9:. ]*//')"

say "what else reel reads and asks of OBS: a recording stopped, the setup's device lists, the microphone's filters"
n=$(log_n "obs saved a file")
ws StartRecord '{}' >/dev/null || fail "OBS did not start recording"
sleep 3
ws StopRecord '{}' >/dev/null || fail "OBS did not stop recording"
wait_for 20 "the app to hear the recording stop" sh -c "[ \$(cat $LOG/reel-desktop.log* | grep -c 'obs saved a file') -gt $n ]"
REC=$(cat "$LOG"/reel-desktop.log* | grep "obs saved a file" | tail -1 | sed -n 's/.*obs saved a file path=\(.*\)$/\1/p')
[ -f "$REC" ] && [ "$(dirname "$REC")" = "$ROOT/clips" ] || fail "the recording's file: '$REC'"
wait_for 20 "the app to take the recording as a clip" sh -c "cat $LOG/reel-desktop.log* | grep 'clip found' | grep -F '$REC' | grep -q 'recording=true'"
log_has "session recording started in OBS: $REC" && log_has "session recording stopped in OBS after" || fail "a recording made in OBS was not followed as a session recording started there"
ok "a recording started and stopped in OBS: the app followed it as a session recording started in OBS, heard it stop from OBS's RecordStateChanged, and took $(basename "$REC") as a recording"
ws GetInputPropertiesListPropertyItems '{"inputName":"Desktop audio","propertyName":"device_id"}' | grep -q '"itemValue"' || fail "OBS lists no device for Desktop audio"
ws GetInputPropertiesListPropertyItems '{"inputName":"Microphone","propertyName":"device_id"}' >/dev/null || fail "OBS has no device list for Microphone"
ok "OBS lists the devices of Desktop audio and answers for Microphone's (none here, with no microphone), as the setup asks for them"
filters() { # filters <noise> <gate|no-gate>: the requests the app builds for them, sent to OBS
  ws GetSourceFilterList '{"sourceName":"Microphone"}' | cut -d' ' -f2- | /target/debug/examples/mic_filters "$1" "$2" > "$ROOT/filters.req"
  set --
  while IFS= read -r kind && IFS= read -r data; do set -- "$@" "$kind" "$data"; done < "$ROOT/filters.req"
  ws "$@" >/dev/null
  ws GetSourceFilterList '{"sourceName":"Microphone"}' | cut -d' ' -f2- | python3 -c 'import json, sys; print(" ".join("%s:%s:%s" % (f["filterKind"], f["filterSettings"].get("method", ""), f["filterEnabled"]) for f in json.load(sys.stdin)["filters"]))'
}
[ "$(filters speex no-gate)" = "noise_suppress_filter_v2:speex:True" ] || fail "Speex without the gate, as the app asks for it: $(filters speex no-gate)"
[ "$(filters off no-gate)" = "" ] || fail "no filter, as the app asks for it: $(filters off no-gate)"
[ "$(filters rnnoise gate)" = "noise_suppress_filter_v2:rnnoise:True noise_gate_filter::True" ] || fail "RNNoise and the gate, as the app asks for them: $(filters rnnoise gate)"
ok "the microphone's filters as the app's requests set them in OBS: Speex alone, none, then RNNoise and the gate again"

say "Pause clips stops OBS's replay buffer and a save while paused saves nothing; Resume clips starts it"
wait_for 20 "the replay buffer to run before the pause" buffer_is true
"$APP" --pause-recording >>"$ROOT/app.out" 2>&1 || true
wait_for 20 "the replay buffer to stop" buffer_is false
log_has "the replay buffer was stopped: clips are paused" || fail "the app did not say why the buffer stopped"
n=$(log_n "obs saved a replay")
xdotool key --clearmodifiers alt+F10
wait_for 10 "the Save hotkey to say that clips are paused" log_has "no replay saved: clips are paused"
sleep 3
[ "$(log_n "obs saved a replay")" -eq "$n" ] || fail "a save while recording was paused saved a replay"
buffer_is false || fail "the buffer runs again while paused: $(buffer)"
P=$(obs_pid)
c=$(log_n "obs connected")
kill -9 "$P"
wait_for 30 "OBS to be started again while clips are paused" reel_obs_not "$P"
P=$(obs_pid)
! tr '\0' ' ' <"/proc/$P/cmdline" | grep -q -- --startreplaybuffer || fail "OBS was started with its replay buffer while clips are paused: $(tr '\0' ' ' <"/proc/$P/cmdline")"
wait_for 60 "the app to connect again while paused" sh -c "[ \$(cat $LOG/reel-desktop.log* | grep -c 'obs connected') -gt $c ]"
sleep 5
buffer_is false || fail "the replay buffer runs after OBS was started again while paused: $(buffer)"
! newest_obs_log | xargs -d '\n' grep -q 'Replay Buffer Start' || fail "OBS's own log has its replay buffer starting while paused"
ok "killed while paused: started again without --startreplaybuffer, the buffer stayed stopped (OBS's own log has no Replay Buffer Start)"
"$APP" --resume-recording >>"$ROOT/app.out" 2>&1 || true
wait_for 20 "the replay buffer to run again" buffer_is true
ok "Pause clips: OBS's replay buffer stopped (outputActive false), the Save hotkey saved nothing and said why; Resume clips: it runs again"

say "a game with its replay buffer off stops it while it runs, and a game that records by itself records until it closes"
wait_for 20 "the replay buffer to run before the games" buffer_is true
"$ROOT/games/heavy/heavygame" -c 'import time; time.sleep(600)' &
HEAVY=$!
wait_for 15 "the heavy game to stop the replay buffer" buffer_is false
log_has "game: Heavy Game started ($ROOT/games/heavy/heavygame), a Game" || fail "the running check did not see the heavy game"
log_has "replay buffer stopped: Heavy Game runs, its own setting says off" || fail "the Log does not say why the buffer stopped"
n=$(log_n "obs saved a replay")
xdotool key --clearmodifiers alt+F10
wait_for 10 "the Save hotkey to be refused" log_has "save refused: no replay buffer while Heavy Game runs"
wait_for 10 "the No clip notification" notified "No clip saved"
sleep 2
[ "$(log_n "obs saved a replay")" -eq "$n" ] || fail "a save while the heavy game ran saved a replay"
r=$(log_n "clips paused by the user paused=false")
"$APP" --pause-recording >>"$ROOT/app.out" 2>&1 || true
"$APP" --resume-recording >>"$ROOT/app.out" 2>&1 || true
wait_for 10 "Resume clips" sh -c "[ \$(cat $LOG/reel-desktop.log* | grep -c 'clips paused by the user paused=false') -gt $r ]"
sleep 4
buffer_is false || fail "Resume clips started the replay buffer while the heavy game holds it: $(buffer)"
T0=$(date +%s)
kill "$HEAVY"
wait_for 30 "the replay buffer to run again once the heavy game closed" buffer_is true
T1=$(date +%s)
[ $((T1 - T0)) -ge 5 ] || fail "the buffer ran again $((T1 - T0)) s after the heavy game closed, inside the grace period of 5 s"
ok "the heavy game: the buffer stopped while it ran, the Save hotkey was refused with the No clip notification, Pause and Resume clips left it stopped, and the buffer ran again $((T1 - T0)) s after it closed (the grace period, 5 s)"
c=$(log_n "session recording started")
"$ROOT/games/ember/emberpass" -c 'import time; time.sleep(600)' &
EMBER=$!
wait_for 20 "Ember Pass to start a session recording" sh -c "[ \$(cat $LOG/reel-desktop.log* | grep -c 'session recording started') -gt $c ]"
log_has "session recording started by a game" || fail "the recording was not started by the game: $(cat "$LOG"/reel-desktop.log* | grep 'session recording started' | tail -1)"
wait_for 10 "its notification" notified "Session recording started"
sleep 4
kill "$EMBER"
wait_for 30 "the recording to stop as Ember Pass closed" log_has "session recording stopped as its game closed"
wait_for 10 "its notification" notified "Session recording stopped: Ember Pass closed"
log_has "game: Ember Pass closed; the session recording stops in 5 s unless it starts again" || fail "the Log does not say the grace period"
wait_for 30 "the recording to go into the ledger" python3 -c "import json,sys; sys.exit(not any(c.get('recording') and c.get('game') == 'Ember Pass' for c in json.load(open('$ROOT/data/ledger.json'))['clips']))"
buffer_is true || fail "the buffer does not run after the games: $(buffer)"
ok "Ember Pass started a session recording by itself, named after it, and it stopped once Ember Pass closed and the grace period passed; the buffer ran throughout"

n=$(log_n "the bundled OBS started")
"$APP" --clip-length=25 >>"$ROOT/app.out" 2>&1 || true
wait_for 60 "OBS to start again with the clip length changed in the app" sh -c "[ \$(cat $LOG/reel-desktop.log* | grep -c 'the bundled OBS started') -gt $n ]"
[ "$(simple RecRBTime)" = 25 ] && grep -q '^Mode=Simple$' "$PROFILE" && grep -q '^RecQuality=Small$' "$PROFILE" || fail "the clip length changed in the app did not reach the simple output mode alone: RecRBTime=$(simple RecRBTime)"
ok "the clip length changed in the app, 25 s, written where the simple output mode reads it; nothing else of OBS's changed"

say "an installer asks the app to quit: OBS stopped for good, then the app"
"$APP" --quit-for-install >>"$ROOT/app.out" 2>&1 || true
wait_for 20 "the app to hear the installer" log_has "an installer asks the app to quit"
wait_for 20 "OBS to exit" no_reel_obs
wait_for 20 "the app to exit" sh -c "! kill -0 $APP_PID"
sleep 3
no_reel_obs || fail "OBS was started again after the app quit for an installer"
ok "the app stopped OBS, did not start it again as after a crash, and quit"
trap - EXIT

REEL_E2E_DIR="$ROOT" bash "$HERE/obs-encoders.sh" || fail "the encoders"
REEL_E2E_DIR="$ROOT" REEL_E2E_MAIN_PID="$MAIN_PID" bash "$HERE/obs-on-demand.sh" || fail "reel's OBS while a game runs"

say "the user's OBS ran beside reel's all along, its settings the same to the byte"
main_alive || fail "the user's OBS stopped"
MAIN_AFTER=$(main_sum)
[ "$MAIN_BEFORE" = "$MAIN_AFTER" ] || { diff <(echo "$MAIN_BEFORE") <(echo "$MAIN_AFTER"); fail "the user's OBS settings changed"; }
ok "the user's OBS still runs, pid $MAIN_PID; its $(echo "$MAIN_AFTER" | wc -l) settings files are what they were"
kill -TERM "$MAIN_PID"
echo
echo "the app with the real OBS: all ok"
