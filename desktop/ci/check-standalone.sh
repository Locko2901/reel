#!/bin/sh
# Under xvfb.sh with XVFB_SCREEN=1280x900.
set -eu
APP="${1:-/target/debug/reel-desktop}"
SHOTS="${REEL_SHOTS_OUT:-}"
W=$(mktemp -d)
FFMPEG=/work/desktop/app/binaries/ffmpeg-x86_64-unknown-linux-gnu
[ -x /target/debug/examples/fake_obs ] || { echo "FAIL no stand-in OBS: make desktop-linux builds it"; exit 1; }
PIDS=""
fail() {
  echo "FAIL $*"
  grep -m1 -A1 "panicked" "$W"/app*.out 2>/dev/null || tail -n 20 "$W"/app*.out 2>/dev/null
  tail -n 20 "$L"/reel-desktop.log* 2>/dev/null
  [ -z "$SHOTS" ] || cp "$L"/reel-desktop.log* "$SHOTS"/ 2>/dev/null || true
  exit 1
}
ok() { echo "ok   $*"; }
cleanup() { for p in $PIDS; do kill "$p" 2>/dev/null || true; done; pkill -f fake_obs 2>/dev/null || true; }
trap cleanup EXIT
logged() { cat "$L"/reel-desktop.log* 2>/dev/null | grep -c -- "$1" || true; }
waitlog() { # waitlog <words> <seconds> <what>
  for _ in $(seq 1 $(($2 * 2))); do [ "$(logged "$1")" -gt 0 ] && return 0; sleep 0.5; done
  fail "$3"
}
waitmore() { # waitmore <words> <seconds> <what> <count before>
  for _ in $(seq 1 $(($2 * 2))); do [ "$(logged "$1")" -gt "$4" ] && return 0; sleep 0.5; done
  fail "$3"
}
said() { grep -c -- "$1" "$W/notifications.txt" || true; }
wait_said() { # wait_said <words> <seconds> <what> <count before>
  for _ in $(seq 1 $(($2 * 2))); do [ "$(said "$1")" -gt "$4" ] && return 0; sleep 0.5; done
  fail "$3"
}
start() { "$APP" "$@" > "$W/app$(date +%s%N).out" 2>&1 & PIDS="$PIDS $!"; APP_PID=$!; }
stop() { kill "$APP_PID" 2>/dev/null || true; for _ in $(seq 1 40); do kill -0 "$APP_PID" 2>/dev/null || break; sleep 0.25; done; }
window() { xdotool search --onlyvisible --name '^reel$' 2>/dev/null | head -1; }
# The bar at the window's foot, from the window's size as reel.css lays it out: 30 px high, its
# words from 12 px, "..." 26 px wide 20 px from the right edge, Record right before it.
bar() { # bar <words|record|more>: where to click, x and y on the screen
  eval "$(xdotool getwindowgeometry --shell "$(window)")"
  case $1 in
    words) echo "$((X + 40)) $((Y + HEIGHT - 15))" ;;
    record) echo "$((X + WIDTH - 62)) $((Y + HEIGHT - 15))" ;;
    more) echo "$((X + WIDTH - 33)) $((Y + HEIGHT - 15))" ;;
  esac
}
shot() { # shot <name>: the window, or the screen
  [ -n "$SHOTS" ] || return 0
  win=$(window)
  if [ -n "$win" ]; then import -display "$DISPLAY" -window "$win" "$SHOTS/$1.png"; else import -display "$DISPLAY" -window root "$SHOTS/$1.png"; fi
}
[ -z "$SHOTS" ] || mkdir -p "$SHOTS"
"$FFMPEG" -v error -f lavfi -i "testsrc2=duration=3:size=1280x720:rate=30" -f lavfi -i "sine=frequency=440:sample_rate=48000:duration=3" \
  -c:v libx264 -pix_fmt yuv420p -c:a aac -shortest "$W/clip.mp4"
FAKE_NOTIFY_ACTIONS=1 python3 /work/desktop/ci/fake-notifications.py > "$W/notifications.txt" 2>&1 &
PIDS="$PIDS $!"
# Open hands a file to xdg-open: this one writes down what it was handed
mkdir -p "$W/bin"
printf '#!/bin/sh\nprintf "%%s\\n" "$*" >> "%s/opened.txt"\n' "$W" > "$W/bin/xdg-open"
chmod +x "$W/bin/xdg-open"
export PATH="$W/bin:$PATH"
opened() { grep -c . "$W/opened.txt" 2>/dev/null || true; }
# A made up Steam with two libraries: 7 games, an application and a program added by hand, a
# runtime, a soundtrack and a Proton build that stay out, and one still installing.
python3 /work/desktop/ci/made-up-steam.py "$W/steam" "$W/lib2"
STEAM_READ="Steam read in $W/steam: 2 libraries, the types from appinfo.vdf version 41; 7 as Game, 2 as Not sorted yet (1 of them added to Steam by hand), 3 stayed out, 1 still installing"
programs() { # programs <python condition on p, the list's file>: whether it holds
  python3 -c 'import json,sys; p=json.load(open(sys.argv[1])); e={x["id"]: x for x in p["entries"]}; sys.exit(0 if eval(sys.argv[2]) else 1)' "$D/config/programs.json" "$1" 2>/dev/null
}
wait_programs() { # wait_programs <condition> <seconds> <what>
  for _ in $(seq 1 $(($2 * 2))); do programs "$1" && return 0; sleep 0.5; done
  fail "$3: $(cat "$D/config/programs.json" 2>/dev/null | tr -d '\n ' | cut -c1-400)"
}

D="$W/new"
L="$D/data/logs"
export REEL_DESKTOP_DIR="$D" RUST_BACKTRACE=1 REEL_STEAM_DIR="$W/steam"
export REEL_OBS_EXE=/work/desktop/ci/standin-obs-slow.sh STANDIN_DIR="$W/rec-new" STANDIN_CLIP="$W/clip.mp4" STANDIN_CLOSE_S=0
mkdir -p "$W/rec-new"
start
waitlog "a new install, no settings file yet: standalone" 30 "a new install did not start standalone"
for _ in $(seq 1 20); do [ -f "$D/config/settings.json" ] && break; sleep 0.5; done
grep -q '"mode": "standalone"' "$D/config/settings.json" || fail "the new install's settings do not say standalone"
waitlog 'window shows view="setup"' 30 "the setup did not open"
waitlog "standalone: reel serves on the loopback" 60 "reel on this PC did not start"
ok "a new install starts standalone: its settings say so, reel on this PC runs, the setup opens"
sleep 3
shot "1-new-install-choose"
# shellcheck disable=SC2086
xdotool mousemove ${REEL_SETUP_GO:-967 305} click 1
sleep 2
shot "2-new-install-setup"
grep -q '"bundled": true' "$D/config/settings.json" && grep -q '"mode": "standalone"' "$D/config/settings.json" || fail "Set it up did not keep standalone"
waitlog "$STEAM_READ" 30 "the made up Steam was not read as it is: $(cat "$L"/reel-desktop.log* | grep -m1 'Steam read in')"
waitlog "Steam read: nothing added until the setup is finished" 10 "Steam's games went into the list before the setup was finished"
# shellcheck disable=SC2086
xdotool mousemove ${REEL_SETUP_GAMES:-233 273} click 1
sleep 2
shot "3-new-install-games"
! programs 'len(p["entries"]) > 0' || fail "the list has programs before the setup was finished"
ok "the setup's step Games, Steam found: Steam's files read as they are (the types from appinfo.vdf), nothing in the list before Finish (shot)"
# shellcheck disable=SC2086
xdotool mousemove ${REEL_SETUP_WHERE:-233 305} click 1
sleep 2
shot "3-new-install-where"
# shellcheck disable=SC2086
xdotool mousemove ${REEL_SETUP_NEW_VERSIONS:-233 337} click 1
sleep 2
shot "4-new-install-new-versions"
stop
unset REEL_OBS_EXE
ok "Set it up keeps standalone, the default of Where clips go (shots: the choice, the first step, Where clips go, New versions)"

# reel light: no OBS here, so a new install opens the setup for an OBS of one's own, against
# the stand-in OBS with a password on a port of its own; a start after Finish opens no setup.
D="$W/light"
L="$D/data/logs"
export REEL_DESKTOP_DIR="$D" REEL_STEAM_DIR="$W/no-steam"
mkdir -p "$W/rec-light"
/target/debug/examples/fake_obs --port 4496 --dir "$W/rec-light" --clip "$W/clip.mp4" --password standin-pass --profile Gaming > "$W/fake-obs-light.out" 2>&1 &
LIGHT_OBS=$!
PIDS="$PIDS $LIGHT_OBS"
python3 /work/desktop/ci/fake-sni.py > "$W/sni-light.txt" 2>&1 &
SNI_LIGHT=$!
PIDS="$PIDS $SNI_LIGHT"
start
waitlog "no OBS installed here" 30 "the app found an OBS to run: no reel light path"
waitlog 'window shows view="setup"' 30 "reel light's setup did not open on a new install"
sleep 3
shot "light-1-obs-nothing-answers"
grep -q '"own_setup_due": true' "$D/config/settings.json" || fail "the new install's settings do not hold its setup as still to come"
# shellcheck disable=SC2086
xdotool mousemove ${REEL_LIGHT_PORT:-1070 319} click 1 key ctrl+a type 4496
xdotool key Tab
# shellcheck disable=SC2086
xdotool mousemove ${REEL_LIGHT_PASSWORD:-987 401} click 1 type standin-pass
xdotool key Tab
for _ in $(seq 1 20); do grep -q "GetProfileList" "$W/fake-obs-light.out" && break; sleep 0.5; done
grep -q "GetProfileList" "$W/fake-obs-light.out" || fail "the setup's test did not read the stand-in OBS's profile ($(tail -n 3 "$W/fake-obs-light.out" | tr '\n' '|'))"
sleep 1
shot "light-1-obs"
[ "$(logged 'obs connected')" -eq 0 ] || fail "the app connected before the step was left"
ok "reel light, a new install: its setup opens on Your OBS; the test reads the stand-in OBS with its password and profile (shots)"
for at in "113:light-2-needs" "145:light-3-hotkeys" "177:light-4-games" "209:light-5-where" "241:light-6-new-versions" "273:light-7-done"; do
  xdotool mousemove 233 "${at%%:*}" click 1
  [ "${at#*:}" != light-2-needs ] || waitlog "obs connected" 30 "leaving Your OBS did not connect the app to the stand-in OBS"
  sleep 2
  shot "${at#*:}"
  if [ "${at#*:}" = light-4-games ]; then
    # shellcheck disable=SC2086
    xdotool mousemove ${REEL_LIGHT_ONLY_GAMES:-563 286} click 1
    sleep 1
    shot "light-4-games-only-while-a-game-runs"
  fi
done
grep -q '"port": 4496' "$D/config/settings.json" && grep -q '"password": "standin-pass"' "$D/config/settings.json" || fail "the connection was not saved as the step was left"
waitlog "Steam read: Steam is not installed on this PC, or reel did not find it" 10 "a PC without Steam was not said to have none"
ok "the connection is saved as Your OBS is left, and the app connects; The replay buffer, Hotkeys, Games without Steam, Where clips go, New versions and Done (shots)"
# shellcheck disable=SC2086
xdotool mousemove ${REEL_LIGHT_FINISH:-495 483} click 1
waitlog 'window shows view="library"' 30 "Finish did not open the library"
grep -q '"own_setup_due": false' "$D/config/settings.json" || fail "Finish did not mark reel light's setup finished"
grep -q '"save": "Alt+F10"' "$D/config/settings.json" || fail "Finish did not save Save a clip on Alt+F10"
grep -q '"record": "Alt+F9"' "$D/config/settings.json" || fail "Finish did not keep Record a session on Alt+F9"
grep -q '"done": false' "$D/config/settings.json" || fail "reel light's setup marked the setup of the package with OBS done"
python3 -c 'import json,sys; sys.exit(0 if json.load(open(sys.argv[1]))["games"]["steam"] else 1)' "$D/config/settings.json" || fail "Finish did not keep Add my Steam games to the list on"
python3 -c 'import json,sys; o=json.load(open(sys.argv[1]))["obs"]; sys.exit(0 if o["replay_buffer"] == "games" and o["start_replay"] else 1)' "$D/config/settings.json" \
  || fail "Finish did not save the replay buffer only while a game runs, with Start the replay buffer on: $(python3 -c 'import json,sys; o=json.load(open(sys.argv[1]))["obs"]; print(o.get("replay_buffer"), o.get("start_replay"))' "$D/config/settings.json")"
waitlog "replay buffer stopped: it runs only while a game runs, and none runs" 15 "no game runs and the rule did not hold the replay buffer"
n=$(said "No clip saved")
xdotool key --clearmodifiers alt+F10
waitlog "save refused: the replay buffer runs only while a game runs" 15 "the Save hotkey was not refused while no game runs"
wait_said "No clip saved" 15 "no No clip saved notification" "$n"
grep "No clip saved" "$W/notifications.txt" | tail -1 | grep -q "Alt+F9 records a session instead" || fail "No clip saved's words: $(grep 'No clip saved' "$W/notifications.txt" | tail -1)"
grep "No clip saved" "$W/notifications.txt" | tail -1 | grep -q "Open Games and apps" || fail "No clip saved has no Open Games and apps: $(grep 'No clip saved' "$W/notifications.txt" | tail -1)"
ok "the setup's Replay buffer, only while a game runs: saved at Finish with Start the replay buffer on; no game runs, so the Save hotkey is refused with No clip saved and Open Games and apps"
sleep 3
shot "light-8-library"
for _ in $(seq 1 20); do python3 /work/desktop/ci/fake-sni.py menu > "$W/menu-light.txt" 2>/dev/null; grep -qx -- "- waiting for a game" "$W/menu-light.txt" && break; sleep 0.5; done
grep -qx -- "- waiting for a game" "$W/menu-light.txt" || fail "reel light's tray with its OBS and no game: $(tr '\n' '|' < "$W/menu-light.txt")"
b=$(logged "OBS disconnected")
kill "$LIGHT_OBS"
waitmore "OBS disconnected" 20 "the app did not see the stand-in OBS close" "$b"
for _ in $(seq 1 20); do python3 /work/desktop/ci/fake-sni.py menu > "$W/menu-light.txt" 2>/dev/null; grep -qx -- "- OBS not connected" "$W/menu-light.txt" && break; sleep 0.5; done
grep -qx -- "- OBS not connected" "$W/menu-light.txt" || fail "reel light's tray with its OBS closed: $(tr '\n' '|' < "$W/menu-light.txt")"
sleep 3
shot "light-9-obs-not-connected"
ok "reel light with its OBS closed: the tray says OBS not connected, as the bar does, where it said waiting for a game (shot)"
stop
kill "$SNI_LIGHT" 2>/dev/null || true
wait "$SNI_LIGHT" 2>/dev/null || true
# as a settings file of a version before the setup for an OBS of one's own reads
python3 -c 'import json,sys; f=sys.argv[1]; s=json.load(open(f)); del s["obs"]["own_setup_due"]; json.dump(s, open(f, "w"), indent=2)' "$D/config/settings.json"
b=$(logged 'window shows view="library"')
s=$(logged 'window shows view="setup"')
start
waitmore 'window shows view="library"' 30 "a start after the setup showed no library" "$b"
sleep 2
[ "$(logged 'window shows view="setup"')" -eq "$s" ] || fail "a start of reel light set up before opened the setup"
stop
ok "Finish: the setup finished, Save a clip on Alt+F10, Record a session on Alt+F9, the library; a start of an install set up before opens no setup"

D="$W/here"
L="$D/data/logs"
mkdir -p "$D/config" "$W/rec"
cat > "$D/config/settings.json" <<JSON
{
  "mode": "standalone",
  "standalone": { "hwaccel": "none", "cap_gb": 0, "cap_keeps_unsent": true, "copies_on_hardware": false },
  "obs": { "enabled": true, "host": "127.0.0.1", "port": 4498, "password": "", "start_replay": false },
  "clips_follow_obs": true,
  "clips_dir": "$W/rec",
  "stable_seconds": 2,
  "hotkeys": { "share_last": "Ctrl+Alt+S", "save_share": "Ctrl+Alt+Shift+S", "upload_last": "Ctrl+Alt+U", "save": "Alt+F10" },
  "startup": { "autostart": false, "elevated": false },
  "log_level": "debug"
}
JSON
/target/debug/examples/fake_obs --port 4498 --dir "$W/rec" --clip "$W/clip.mp4" > "$W/fake-obs.out" 2>&1 &
PIDS="$PIDS $!"
python3 /work/desktop/ci/fake-sni.py > "$W/sni.txt" 2>&1 &
SNI=$!
PIDS="$PIDS $SNI"
export REEL_DESKTOP_DIR="$D" REEL_STEAM_DIR="$W/steam"
start --hidden
waitlog "standalone: reel serves on the loopback" 60 "reel on this PC did not start"
waitlog "obs connected" 30 "the app did not connect to the stand-in OBS"
sleep 2
[ "$(logged 'window shows')" -eq 0 ] && [ -z "$(window)" ] || fail "a start at logon showed the window ($(logged 'window shows view'))"
ok "a start at logon stays in the tray: no window"
for _ in $(seq 1 20); do grep -q "^item " "$W/sni.txt" && break; sleep 0.5; done
python3 /work/desktop/ci/fake-sni.py menu > "$W/menu.txt" || fail "no tray menu"
echo "     the tray: $(tr '\n' '|' < "$W/menu.txt")"
grep -qx "Save clip" "$W/menu.txt" && grep -qx "Open library" "$W/menu.txt" && grep -qx "Open settings" "$W/menu.txt" || fail "the tray has no Save clip, Open library or Open settings"
! grep -q "Save and share\|Share the last clip\|Copy link\|Pause uploads" "$W/menu.txt" || fail "the tray has a link's or an upload's entry"
ok "the tray: Save clip, Open library (on), no Save and share, Share the last clip, Copy link or Pause uploads"
python3 /work/desktop/ci/fake-sni.py click "Save clip" | grep -q "enabled" || fail "Save clip is not clickable"
waitlog "standalone: the clip is published" 90 "the saved clip did not go into the library"
wait_said "Clip in the library" 20 "no Clip in the library notification" 0
grep "Clip in the library" "$W/notifications.txt" | tail -1 | grep -q "\[open=Open\]" || fail "Clip in the library's buttons: $(grep 'Clip in the library' "$W/notifications.txt" | tail -1)"
! grep "Clip in the library" "$W/notifications.txt" | grep -q "copy=" || fail "Clip in the library has Copy link"
LOCAL=$(cat "$L"/reel-desktop.log* | sed -n 's/.*standalone: the clip is published.* clip=\([0-9A-Z]*\).*/\1/p' | head -1)
[ -n "$LOCAL" ] || fail "no clip id in the log"
ok "the tray's Save clip: the clip went into the library; Clip in the library has Open alone"
python3 /work/desktop/ci/fake-sni.py menu > "$W/menu2.txt"
grep -q "^Open$" "$W/menu2.txt" && ! grep -q "Copy link" "$W/menu2.txt" || fail "the tray's last clips: $(tr '\n' '|' < "$W/menu2.txt")"
ok "the tray's Last clips: the library's clip with Open alone"
for how in "--save-and-share:Save and share" "--share-last:Share the last clip" "--upload-last:Upload the last clip" "reel-desktop://copy/$LOCAL:Copy link"; do
  arg=${how%:*}; what=${how##*:}
  b=$(said "$what is not part of standalone")
  "$APP" "$arg" > /dev/null 2>&1 || true
  wait_said "$what is not part of standalone" 20 "$arg was not refused with a word" "$b"
done
[ "$(logged 'save and share: the replay is saved')" -eq 0 ] || fail "Save and share saved something"
ok "Save and share, Share the last clip, Upload the last clip and an old notification's Copy link: refused with a word"
"$APP" > /dev/null 2>&1 || true
waitlog "the server's page reached the app" 30 "the window did not open on the library"
sleep 2
WIN=$(window)
[ -n "$WIN" ] || fail "no window"
xdotool windowmove "$WIN" 0 0 windowsize "$WIN" 1280 820 2>/dev/null || true
sleep 2
shot "4-library"
b=$(logged "a library file shown from its page")
n=$(opened)
# the card's menu, then Open, Star and Open the file with the keys
# shellcheck disable=SC2086
xdotool mousemove ${REEL_CARD_MORE:-305 353} click 1
sleep 1
shot "4-card-menu"
xdotool key Down Down Down Return
waitmore "a library file shown from its page" 15 "a card's Open the file did nothing" "$b"
for _ in $(seq 1 20); do [ "$(opened)" -gt "$n" ] && break; sleep 0.5; done
case "$(tail -n 1 "$W/opened.txt" 2>/dev/null)" in
  */library/"$LOCAL"/master.mp4) ;;
  *) fail "a card's Open the file handed \"$(tail -n 1 "$W/opened.txt" 2>/dev/null)\" to the system" ;;
esac
ok "a card's menu in the library: Open the file opens the current version where it is (shot)"
# shellcheck disable=SC2086
xdotool mousemove ${REEL_BAR_MORE:-$(bar more)} click 1
sleep 1
shot "5-bar-menu"
xdotool key Escape
python3 /work/desktop/ci/fake-sni.py click "Pause clips" > /dev/null || fail "the tray has no Pause clips"
waitlog "clips paused by the user paused=true" 10 "Pause clips did not pause"
sleep 3
shot "5-bar-clips-paused"
python3 /work/desktop/ci/fake-sni.py menu > "$W/menu-paused.txt"
grep -qx -- "- clips paused" "$W/menu-paused.txt" || fail "the tray's first line while clips are paused: $(tr '\n' '|' < "$W/menu-paused.txt")"
# the words open the same menu; Esc closes it and leaves the focus on the words, and the next
# button is the state's fix, Resume
# shellcheck disable=SC2086
xdotool mousemove ${REEL_BAR_WORDS:-$(bar words)} click 1
sleep 1
shot "5-bar-clips-paused-menu"
xdotool key Escape
sleep 0.3
xdotool key Tab Return
waitlog "clips paused by the user paused=false" 10 "the bar's Resume did not resume clips"
ok "the bar: its \"...\" and its words open its menu, Esc closes it, and Resume after the words resumes clips (shots)"
# A session recording from the window's Record: the tray and the chip say so, Stop in the window
# ends it, and the recording is in the library as one.
for _ in $(seq 1 20); do python3 /work/desktop/ci/fake-sni.py menu > "$W/menu-rec.txt"; grep -qx -- "- ready, last 3 min" "$W/menu-rec.txt" && break; sleep 0.5; done
grep -qx -- "- ready, last 3 min" "$W/menu-rec.txt" || fail "the tray's first line is not ready with the stand-in's 180 s: $(tr '\n' '|' < "$W/menu-rec.txt")"
grep -qx "Record a session" "$W/menu-rec.txt" || fail "the tray has no Record a session: $(tr '\n' '|' < "$W/menu-rec.txt")"
# the page reads the state every 2 s: the bar as it is once ready again
sleep 3
"$FFMPEG" -v error -f lavfi -i "testsrc2=duration=6:size=1280x720:rate=30" -f lavfi -i "sine=frequency=550:sample_rate=48000:duration=6" \
  -c:v libx264 -pix_fmt yuv420p -c:a aac -shortest "$W/session.mp4"
echo "$W/session.mp4" > "$W/rec/record-clip"
b=$(logged "standalone: the clip is published")
# shellcheck disable=SC2086
xdotool mousemove ${REEL_RECORD:-$(bar record)} click 1
waitlog "session recording started from the window" 20 "the window's Record did not start a session recording"
sleep 4
shot "16-recording"
python3 /work/desktop/ci/fake-sni.py menu > "$W/menu-rec.txt"
grep -qx -- "- recording, under a minute" "$W/menu-rec.txt" && grep -qx "Stop the session recording (under a minute)" "$W/menu-rec.txt" || fail "the tray while recording: $(tr '\n' '|' < "$W/menu-rec.txt")"
grep -qx "Save clip" "$W/menu-rec.txt" || fail "Save clip is greyed while recording"
# shellcheck disable=SC2086
xdotool mousemove ${REEL_BAR_WORDS:-$(bar words)} click 1
sleep 1
shot "16-recording-menu"
xdotool key Escape
xdotool windowsize "$WIN" 720 820 2>/dev/null || true
sleep 2
shot "16-recording-720"
xdotool windowsize "$WIN" 1280 820 2>/dev/null || true
sleep 2
ok "Record in the window: OBS records; the button shows the clock and Stop, the tray says \"recording\" and offers Stop (shots)"
# shellcheck disable=SC2086
xdotool mousemove ${REEL_RECORD_STOP:-$(bar record)} click 1
waitlog "session recording stopped from the window after" 20 "Stop in the window did not stop the session recording"
for _ in $(seq 1 180); do [ "$(logged 'standalone: the clip is published')" -gt "$b" ] && break; sleep 0.5; done
[ "$(logged 'standalone: the clip is published')" -gt "$b" ] || fail "the session recording did not go into the library"
wait_said "Session recording in the library" 20 "no Session recording in the library notification" 0
cat "$L"/reel-desktop.log* | grep "clip found" | grep "Session fake" | grep -q "recording=true" || fail "the session recording was not found as one"
"$APP" --page=/ > /dev/null 2>&1 || true
sleep 4
shot "17-library-recording"
ok "Stop in the window: the recording goes into the library as a session recording (shot)"
b=$(logged "session recording started by the hotkey")
xdotool key --clearmodifiers alt+F9
waitmore "session recording started by the hotkey" 20 "Alt+F9 did not start a session recording" "$b"
sleep 2
xdotool key --clearmodifiers alt+F9
waitlog "session recording stopped by the hotkey after" 20 "Alt+F9 did not stop the session recording"
ok "Record a session's hotkey, Alt+F9 by default: starts one and stops it"
sleep 2
touch "$W/rec/fail-record"
b=$(logged "session recording did not start")
# shellcheck disable=SC2086
xdotool mousemove ${REEL_RECORD:-$(bar record)} click 1
waitmore "session recording did not start" 20 "a start OBS refused said nothing" "$b"
cat "$L"/reel-desktop.log* | grep "session recording did not start" | tail -1 | grep -q "(asked from the window): OBS did not start recording: OBS answered but refused the request." || fail "the refusal's words: $(cat "$L"/reel-desktop.log* | grep 'session recording did not start' | tail -1)"
sleep 1
shot "18-record-refused"
ok "a start OBS refuses: the window says why, in a toast (shot)"
"$APP" "reel-desktop://open/$LOCAL" > /dev/null 2>&1 || true
waitlog "library loaded at=127.0.0.1/clips/$LOCAL" 20 "Open did not open the clip"
sleep 3
shot "6-clip"
# Open and Show in folder on the clip's page: the current version, the file in the library
VERSION=$(find "$D" -path "*/library/$LOCAL/master.mp4" | head -1)
[ -f "$VERSION" ] || fail "no version of the clip in the library: $(find "$D" -path "*$LOCAL*" | head -5)"
python3 /work/desktop/ci/fake-filemanager.py > "$W/files.txt" 2>&1 &
FM=$!
PIDS="$PIDS $FM"
for _ in $(seq 1 20); do grep -q "file manager up" "$W/files.txt" && break; sleep 0.5; done
b=$(logged "a library file shown from its page")
n=$(opened)
xdotool key d
waitmore "a library file shown from its page" 15 "d on the clip page did not open its file" "$b"
for _ in $(seq 1 20); do [ "$(opened)" -gt "$n" ] && break; sleep 0.5; done
[ "$(tail -n 1 "$W/opened.txt")" = "$VERSION" ] || fail "Open handed \"$(tail -n 1 "$W/opened.txt" 2>/dev/null)\" to the system, not $VERSION"
ok "d on the clip page: the current version opens in the PC's player, the file in the library itself"
b=$(logged "a library file shown from its page")
# shellcheck disable=SC2086
xdotool mousemove ${REEL_SHOW_IN_FOLDER:-1150 369} click 1
waitmore "a library file shown from its page" 15 "Show in folder did nothing" "$b"
for _ in $(seq 1 20); do grep -q "^show " "$W/files.txt" && break; sleep 0.5; done
grep -qx "show file://$VERSION" "$W/files.txt" || fail "the file manager was asked: $(grep -v 'up$' "$W/files.txt" | tr '\n' ' ')"
shot "6-clip-open"
ok "Show in folder: the file manager selects the file (ShowItems)"
kill "$FM" 2>/dev/null || true
sleep 1
b=$(logged "a library file shown from its page")
n=$(opened)
# shellcheck disable=SC2086
xdotool mousemove ${REEL_SHOW_IN_FOLDER:-1150 369} click 1
waitmore "a library file shown from its page" 15 "Show in folder without a file manager did nothing" "$b"
for _ in $(seq 1 20); do [ "$(opened)" -gt "$n" ] && break; sleep 0.5; done
[ "$(tail -n 1 "$W/opened.txt")" = "$(dirname "$VERSION")" ] || fail "without a file manager, Show in folder handed \"$(tail -n 1 "$W/opened.txt" 2>/dev/null)\" to the system"
ok "Show in folder without a file manager: its folder opens"
mv "$VERSION" "$W/away.mp4"
b=$(logged "a library file did not open")
xdotool key d
waitmore "a library file did not open" 15 "a missing file was not refused" "$b"
cat "$L"/reel-desktop.log* | grep "a library file did not open" | tail -1 | grep -q "moved or deleted outside reel" || fail "a missing file's words: $(cat "$L"/reel-desktop.log* | grep 'a library file did not open' | tail -1)"
sleep 1
shot "6-clip-missing"
mv "$W/away.mp4" "$VERSION"
xdotool mousemove 1000 700 click --repeat 8 5
sleep 1
shot "6-clip-below"
ok "a file moved away outside reel: refused with words, in the page's toast (shot)"
"$APP" --section=status > /dev/null 2>&1 || true
sleep 2
shot "7-this-app-status"
ok "the window: the library on this PC, the bar, a clip's page, Settings, Status (shots)"
# Settings history: The replay buffer changed on Essentials shows on Advanced as this PC's change,
# among the library's, and its Revert puts it back
b=$(logged "app page section=first")
"$APP" --section=first > /dev/null 2>&1 || true
waitmore "app page section=first" 20 "Essentials did not open" "$b"
sleep 2
# shellcheck disable=SC2086
xdotool mousemove ${REEL_BUFFER_GAMES:-930 320} click 1
for _ in $(seq 1 20); do grep -q '"replay_buffer": "games"' "$D/config/settings.json" && break; sleep 0.5; done
grep -q '"replay_buffer": "games"' "$D/config/settings.json" || fail "a click on While a game runs did not save it"
grep -q '"key":"obs.replay_buffer","old":"always","new":"games","from":"settings"' "$D/config/settings-history.jsonl" \
  || fail "the change is not in this PC's settings history: $(cat "$D/config/settings-history.jsonl" 2>/dev/null)"
# the page turns Start it in OBS on with it, for an OBS of one's own: the newest row
for _ in $(seq 1 20); do grep -q '"key":"obs.start_replay"' "$D/config/settings-history.jsonl" && break; sleep 0.5; done
tail -1 "$D/config/settings-history.jsonl" | grep -q '"key":"obs.start_replay","old":false,"new":true,"from":"settings"' \
  || fail "Start it in OBS, turned on with it, is not the newest change: $(tail -1 "$D/config/settings-history.jsonl")"
shot "18-history-essentials"
b=$(logged "library loaded at=127.0.0.1/settings/advanced")
"$APP" --page=/settings/advanced > /dev/null 2>&1 || true
waitmore "library loaded at=127.0.0.1/settings/advanced" 20 "Advanced did not open" "$b"
sleep 3
# to the table once the page has filled: WebKit keeps no place while a part above it grows
"$APP" "--page=/settings/advanced#history" > /dev/null 2>&1 || true
sleep 1.5
xdotool mousemove 1279 819
import -display "$DISPLAY" -window "$(window)" "$W/history.png"
at=$(python3 /work/desktop/ci/this-pc-row.py "$W/history.png" 2)
shot "18-history-advanced"
[ -n "$at" ] || fail "Advanced's Settings history does not show this PC's two rows (shot 18-history-advanced)"
# shellcheck disable=SC2086
xdotool mousemove $at click 1
sleep 0.6
# shellcheck disable=SC2086
xdotool mousemove $at click 1
waitlog "settings history: a change reverted.*key=obs.replay_buffer back=true" 10 "Revert did not put The replay buffer back"
grep -q '"replay_buffer": "always"' "$D/config/settings.json" || fail "Revert did not save The replay buffer as Always"
tail -1 "$D/config/settings-history.jsonl" | grep -q '"key":"obs.replay_buffer","old":"games","new":"always","from":"revert"' \
  || fail "the revert is not a change of its own: $(tail -1 "$D/config/settings-history.jsonl")"
sleep 1
shot "18-history-reverted"
b=$(logged "app page section=first")
"$APP" --section=first > /dev/null 2>&1 || true
waitmore "app page section=first" 20 "Essentials did not open again" "$b"
sleep 2
shot "18-history-back-on-essentials"
ok "The replay buffer changed on Essentials: on Advanced as this PC's change, and its Revert put it back (shots)"
# Settings, Games and apps: Steam's games came in at the start; one sorted, taken out, added
# back by Steam, and renamed
waitlog "$STEAM_READ" 30 "the made up Steam was not read as it is"
waitlog "Steam read: 9 new in the list" 10 "Steam's games did not come into the list: $(cat "$L"/reel-desktop.log* | grep 'Steam read:' | tail -1)"
programs 'len(p["entries"]) == 9 and e["steam-1957780"]["class"] == "game" and e["steam-2391820"]["class"] == "not_sorted" and e["steam-1957780"]["folder"] and not e["steam-2610450"]["fresh"]' \
  || fail "the list after Steam's first read: $(tr -d '\n ' < "$D/config/programs.json" | cut -c1-400)"
"$APP" --section=games > /dev/null 2>&1 || true
waitlog "app page section=games" 20 "Games and apps did not open"
sleep 2
shot "8-games-and-apps"
ok "Steam's 7 games came in as Games, the application and the program added to Steam by hand as Not sorted yet; Games and apps lists them (shot)"
"$APP" --section=games/steam-1957780 > /dev/null 2>&1 || true
sleep 2
shot "8-games-cinder-road"
# shellcheck disable=SC2086
xdotool mousemove ${REEL_GAMES_NOT_A_GAME:-654 600} click 1
wait_programs 'e["steam-1957780"]["class"] == "not_a_game"' 10 "a click on Not a game did not sort Cinder Road"
sleep 1
shot "8-games-not-a-game"
# Remove is at the page's foot, under This program's rows: the wheel takes the page to its end
xdotool mousemove 740 400 click --repeat 30 --delay 30 5
sleep 1
shot "8-games-remove"
# shellcheck disable=SC2086
xdotool mousemove ${REEL_GAMES_REMOVE:-434 730} click 1
wait_programs '"steam-1957780" not in e and [n["app"] for n in p["not_again"]] == [1957780]' 10 "Remove did not take Cinder Road out and keep it from Steam"
waitlog "games and apps: removed from the list" 10 "the Log does not say Cinder Road was removed"
sleep 2
shot "8-games-not-added-again"
ok "a Steam game sorted as Not a game in one click, then taken out: Steam does not add it again (shots)"
b=$(logged "Steam read in")
# shellcheck disable=SC2086
xdotool mousemove ${REEL_GAMES_ADD_BACK:-1078 343} click 1
waitlog "games and apps: Steam may add it again" 10 "Add back did nothing"
waitmore "Steam read in" 20 "Add back did not read Steam again" "$b"
wait_programs '"steam-1957780" in e and not p["not_again"] and e["steam-1957780"]["class"] == "game"' 10 "Cinder Road did not come back from Steam as a Game"
ok "Add back: Steam's next read adds it again, as a Game"
"$APP" --section=games/steam-1957780 > /dev/null 2>&1 || true
sleep 2
# shellcheck disable=SC2086
xdotool mousemove ${REEL_GAMES_NAME:-984 266} click 1 key ctrl+a type "Cinder Road Deluxe"
xdotool key Return
wait_programs 'e["steam-1957780"]["name"] == "Cinder Road Deluxe" and e["steam-1957780"]["name_from"] == "hand"' 10 "the rename was not kept"
waitlog "games and apps: renamed" 10 "the Log does not say the rename"
sleep 1
shot "8-games-renamed"
b=$(logged "Steam read in")
"$APP" --section=games > /dev/null 2>&1 || true
touch "$W/lib2/steamapps/appmanifest_2610450.acf"
waitmore "Steam read in" 20 "a change in a Steam library was not read" "$b"
programs 'e["steam-1957780"]["name"] == "Cinder Road Deluxe"' || fail "Steam's read took back the name given by hand"
ok "a rename without older clips is kept, and Steam's read after a change in its library keeps it (shot)"
# Hotkeys, every key in one place
"$APP" --section=hotkeys > /dev/null 2>&1 || true
waitlog "app page section=hotkeys" 20 "Settings, Hotkeys did not open"
sleep 2
shot "9-save-a-clip"
b=$(logged "hotkeys off while a field listens")
# Save a clip's field, the first row of Hotkeys
# shellcheck disable=SC2086
xdotool mousemove ${REEL_SAVE_FIELD:-1003 218} click 1
for _ in $(seq 1 20); do [ "$(logged 'hotkeys off while a field listens')" -gt "$b" ] && break; sleep 0.5; done
[ "$(logged 'hotkeys off while a field listens')" -gt "$b" ] || fail "Save a clip's field did not listen"
xdotool key --clearmodifiers alt+F8
waitlog "hotkey free.*Alt+F8" 10 "Alt+F8 was not taken for Save a clip: $(cat "$L"/reel-desktop.log* | grep -m1 'hotkey refused' || true)"
for _ in $(seq 1 20); do grep -q '"save": "Alt+F8"' "$D/config/settings.json" && break; sleep 0.5; done
grep -q '"save": "Alt+F8"' "$D/config/settings.json" || fail "Alt+F8 was not saved for Save a clip"
shot "10-hotkey-recorded"
sleep 1
# Another clip than the tray's: the library drops a file it has already
"$FFMPEG" -v error -f lavfi -i "testsrc2=duration=2:size=1280x720:rate=30" -f lavfi -i "sine=frequency=660:sample_rate=48000:duration=2" \
  -c:v libx264 -pix_fmt yuv420p -c:a aac -shortest "$W/clip2.mp4"
echo "$W/clip2.mp4" > "$W/rec/next-clip"
b=$(logged "standalone: the clip is published")
asked=$(logged "save: OBS saves the replay")
xdotool key --clearmodifiers alt+F8
for _ in $(seq 1 20); do [ "$(logged 'save: OBS saves the replay')" -gt "$asked" ] && break; sleep 0.5; done
[ "$(logged 'save: OBS saves the replay')" -gt "$asked" ] || fail "Alt+F8 did nothing: $(cat "$L"/reel-desktop.log* | grep -i 'hotkey' | tail -5)"
for _ in $(seq 1 180); do [ "$(logged 'standalone: the clip is published')" -gt "$b" ] && break; sleep 0.5; done
[ "$(logged 'standalone: the clip is published')" -gt "$b" ] || fail "Alt+F8 did not save a clip"
ok "Save a clip's hotkey changed on Settings, Hotkeys, from the setup's Alt+F10 to Alt+F8: saved, and it saves a clip"
# Too quiet to measure: a peak, and a loudness under the gate all through
"$FFMPEG" -v error -f lavfi -i "testsrc2=duration=3:size=1280x720:rate=30" -f lavfi -i "anoisesrc=color=pink:amplitude=0.0008:r=48000:duration=3" \
  -c:v libx264 -pix_fmt yuv420p -c:a aac -b:a 160k -ac 2 -shortest "$W/quiet.mp4"
echo "$W/quiet.mp4" > "$W/rec/next-clip"
b=$(logged "standalone: the clip is published")
# a press within a second of the last save is a double tap, and saves nothing
sleep 1.2
xdotool key --clearmodifiers alt+F8
for _ in $(seq 1 180); do [ "$(logged 'standalone: the clip is published')" -gt "$b" ] && break; sleep 0.5; done
[ "$(logged 'standalone: the clip is published')" -gt "$b" ] || fail "the quiet clip was not saved"
QUIET=$(cat "$L"/reel-desktop.log* | sed -n 's/.*standalone: the clip is published.* clip=\([0-9A-Z]*\).*/\1/p' | sed -n "$((b + 1))p")
[ -n "$QUIET" ] || fail "no id of the quiet clip in the log"
lifeless=$(logged "no sign of life from the page")
"$APP" "reel-desktop://open/$QUIET" > /dev/null 2>&1 || true
waitlog "library loaded at=127.0.0.1/clips/$QUIET" 20 "Open did not open the quiet clip"
sleep 12
# the editor's audio line, under the player
xdotool mousemove 400 600 click 5 click 5 click 5 click 5 click 5 click 5
sleep 1
shot "6b-quiet-clip"
[ "$(logged 'no sign of life from the page')" -eq "$lifeless" ] || fail "the quiet clip's page never called the app"
[ "$(logged "page error path=/clips/$QUIET")" -eq 0 ] || fail "the quiet clip's page had an error: $(cat "$L"/reel-desktop.log* | grep -m1 "page error path=/clips/$QUIET")"
ok "a clip too quiet to measure: its page calls the app, no page error in the Log"
echo "     page errors in the Log of the standalone pages: $(logged 'page error')"
CLIP_AT="library loaded at=127.0.0.1/clips/$LOCAL"
b=$(logged "$CLIP_AT")
"$APP" "reel-desktop://open/$LOCAL" > /dev/null 2>&1 || true
waitmore "$CLIP_AT" 20 "Open did not open the clip again" "$b"
sleep 3
b=$(logged "app page section=status")
"$APP" --section=status > /dev/null 2>&1 || true
waitmore "app page section=status" 20 "Status did not open" "$b"
sleep 2
b=$(logged "$CLIP_AT")
stalls=$(logged "the page stopped answering")
lifeless=$(logged "no sign of life from the page")
xdotool mousemove 640 500 click 8
waitmore "$CLIP_AT" 15 "the mouse's back button did not go from Status to the clip" "$b"
sleep 16
[ "$(logged 'the page stopped answering')" -eq "$stalls" ] || fail "the clip page, back from Status, stopped calling the app and was taken for stalled"
[ "$(logged 'no sign of life from the page')" -eq "$lifeless" ] || fail "the clip page, back from Status, never called the app"
ok "back from Status to the clip page WebKit kept: it calls the app again, no stall in 16 s"
b=$(logged "$CLIP_AT")
stalls=$(logged "the page stopped answering")
pkill -STOP -f WebKitWebProcess || fail "no web process to stop"
for _ in $(seq 1 60); do [ "$(logged 'the page stopped answering')" -gt "$stalls" ] && break; sleep 0.5; done
pkill -CONT -f WebKitWebProcess || true
[ "$(logged 'the page stopped answering')" -gt "$stalls" ] || fail "a web process that stopped answering was not taken for stalled"
for _ in $(seq 1 40); do [ "$(logged "$CLIP_AT")" -gt "$b" ] && break; sleep 0.5; done
sleep 2
last=$(cat "$L"/reel-desktop.log* | grep "library loaded" | tail -1)
printf '%s\n' "$last" | grep -q -- "$CLIP_AT" || fail "the stalled clip page loaded again elsewhere: $(cat "$L"/reel-desktop.log* | grep 'the page loads again' | tail -1 | sed 's/.*INFO //'); $last"
ok "a clip page whose web process stopped answering loads again on the clip"
kill "$SNI" 2>/dev/null || true
stop

# No StatusNotifier host now: the tray as a desktop with an XEmbed tray draws it.
rm -f "$W/sni.txt"
start --hidden
waitlog "standalone: reel serves on the loopback" 60 "reel on this PC did not start again"
sleep 4
# shellcheck disable=SC2086
xdotool mousemove ${REEL_TRAY:-1266 14} click 3 2>/dev/null || true
sleep 1
[ -z "$SHOTS" ] || import -display "$DISPLAY" -window root "$SHOTS/8-tray-menu.png"
xdotool key Escape 2>/dev/null || true
stop
ok "the tray's menu drawn (shot)"

# A start with the window, the setup done, while reel on this PC is not up yet: its library is on
# a drive that is not there. The window shows the library once reel answers, without a click.
D="$W/late"
L="$D/data/logs"
mkdir -p "$D/config" "$W/drive" "$W/rec-late"
cp -a "$W/here/data/library" "$W/drive/library"
cat > "$D/config/settings.json" <<JSON
{
  "mode": "standalone",
  "standalone": { "hwaccel": "none", "cap_gb": 0, "cap_keeps_unsent": true, "copies_on_hardware": false, "library_dir": "$W/drive/library" },
  "obs": { "enabled": false },
  "clips_dir": "$W/rec-late",
  "startup": { "autostart": false, "elevated": false },
  "log_level": "debug"
}
JSON
mv "$W/drive" "$W/drive-away"
export REEL_DESKTOP_DIR="$D"
start
waitlog "standalone: reel on this PC waits for its library" 30 "reel on this PC did not wait for its library"
waitlog 'window shows view="library"' 30 "a start with the window showed no window"
waitlog "the library is asked for: it waits for reel on this PC" 10 "the start did not ask for the library"
waitlog "library loaded at=localhost/offline.html" 20 "the start did not wait on the library's own page"
sleep 3
[ "$(logged "the server's page reached the app")" -eq 0 ] || fail "the library opened while reel on this PC was not up"
[ "$(logged "app page section=")" -eq 0 ] || fail "the start showed Settings as the window's page, not the library's"
shot "12-start-waits"
mv "$W/drive-away" "$W/drive"
waitlog "standalone: reel serves on the loopback" 60 "reel on this PC did not start once its library was back"
waitlog "the server's page reached the app" 30 "the window stayed on the app's page after reel on this PC answered"
sleep 1
shot "13-start-library"
stop
ok "a start with the window while reel on this PC is not up: the library's own page, then the library once it answers, no click (shots)"
mv "$W/drive" "$W/drive-away"
b=$(logged 'window shows view="library"')
w=$(logged "library loaded at=localhost/offline.html")
r=$(logged "the server's page reached the app")
up=$(logged "standalone: reel serves on the loopback")
opens=$(logged "settings sheet opens")
closes=$(logged "settings sheet closes")
start
waitmore 'window shows view="library"' 30 "the second start with the window showed no window" "$b"
waitmore "library loaded at=localhost/offline.html" 20 "the second start did not wait on the library's own page" "$w"
sleep 2
WIN=$(window)
[ -n "$WIN" ] || fail "no window"
xdotool windowmove "$WIN" 0 0 windowsize "$WIN" 1280 820 2>/dev/null || true
sleep 1
"$APP" --section=first > /dev/null 2>&1 || true
waitmore "settings sheet opens" 20 "Settings did not open as the sheet over the page the library waits on" "$opens"
waitlog "app page section=first" 10 "the sheet did not open on Essentials"
sleep 1
shot "14-start-settings"
mv "$W/drive-away" "$W/drive"
waitmore "standalone: reel serves on the loopback" 60 "reel on this PC did not start once its library was back" "$up"
waitmore "the server's page reached the app" 30 "the library did not come under the sheet once reel on this PC answered" "$r"
sleep 2
[ "$(logged "settings sheet closes")" -eq "$closes" ] || fail "reel on this PC coming up closed Settings, opened by hand"
shot "15-start-settings-kept"
stop
ok "Settings opened while reel on this PC is not up: the sheet over the library's own page, kept open when it answers, the library under it (shots)"

# A server's pages in the window: a part that throws, then a page whose script is missing.
D="$W/pages"
L="$D/data/logs"
mkdir -p "$D/config"
PAGES_PORT=4497
python3 /work/desktop/ci/standin-pages.py "$PAGES_PORT" /work/web/assets > "$W/pages.out" 2>&1 &
PIDS="$PIDS $!"
printf '{"mode":"connected","server_url":"http://127.0.0.1:%s","obs":{"enabled":false},"startup":{"autostart":false},"log_level":"debug"}' "$PAGES_PORT" > "$D/config/settings.json"
export REEL_DESKTOP_DIR="$D"
start --hidden
waitlog "reel desktop starts" 30 "the app set to the stand-in server did not start"
"$APP" > /dev/null 2>&1 || true
waitlog "the server's page reached the app" 30 "a page with a part that throws did not reach the app"
waitlog "page error path=/ error=.*a part that throws, on purpose" 20 "the part that threw is not in the Log"
for _ in $(seq 1 20); do grep -q "the-last-part-ran" "$W/pages.out" && break; sleep 0.5; done
grep -q "the-last-part-ran" "$W/pages.out" || fail "the parts after the one that threw did not start"
echo "     the Log: $(cat "$L"/reel-desktop.log* | grep -m1 'page error' | sed 's/.*WARN //')"
ok "a page with a part that throws: it reaches the app, the part's error is in the Log, the last part ran"
"$APP" --page=/broken > /dev/null 2>&1 || true
waitlog "page error path=/broken error=a script did not load: /assets/missing.js" 20 "the script that did not load is not in the Log"
waitlog "cannot reach the server title=The page stopped at an error code=a script did not load: /assets/missing.js" 30 \
  "the offline page does not say the page had an error: $(cat "$L"/reel-desktop.log* | grep "WARN cannot reach the server" | tail -1)"
waitlog "the tray's state line line=page error" 10 \
  "the tray does not say page error: $(cat "$L"/reel-desktop.log* | grep "the tray's state line" | tail -1)"
sleep 2
shot "11-page-error"
stop
ok "a page whose script did not load: the Log has it; the offline page says the page had an error, with its line, and the tray says page error"

D="$W/old"
L="$D/data/logs"
mkdir -p "$D/config"
printf '{"server_url":"http://127.0.0.1:9","obs":{"enabled":false},"startup":{"autostart":false},"log_level":"debug"}' > "$D/config/settings.json"
export REEL_DESKTOP_DIR="$D"
start --hidden
waitlog "reel desktop starts" 30 "the old app did not start"
sleep 4
[ "$(logged 'a new install')" -eq 0 ] && [ "$(logged 'standalone: reel serves')" -eq 0 ] || fail "an app set to a server turned standalone"
! grep -q '"mode": "standalone"' "$D/config/settings.json" || fail "the old settings were made standalone"
stop
ok "a settings file without a mode, set to a server: connected as it was"
! grep -q "panicked" "$W"/app*.out || fail "a thread panicked"
echo "all ok"
