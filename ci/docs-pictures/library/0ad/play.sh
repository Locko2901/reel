#!/bin/sh
# One 0 A.D. skirmish at 1080p60 under stepclock: Petra plays for sam (player 1, whose screen this
# is) against Petra, the samcam mod fast forwards to <from> game seconds and points the camera
# (mode base or army), every frame from there to H.264 and the game's sound from OpenAL's wave
# writer. The game quits <secs> game seconds after <from>.
#   play.sh <name> <map> <from> <secs> <mode> [seed] [extra options...]
# Runs inside the games image (games.Dockerfile), stepclock built in it, /raw the recordings.
set -eu
name=$1 map=$2 from=$3 secs=$4 mode=$5 seed=${6:-1}
shift 5; [ $# -gt 0 ] && shift
R=/raw/0ad-$name
rm -rf "$R"; mkdir -p "$R"
mkfifo "$R/frames"
D=/home/sam/0ad/data/0ad/mods
mkdir -p "$D" /home/sam/0ad/config /home/sam/0ad/cache
rm -rf "$D/samcam" "$D/samscout"; cp -R /scripts/0ad/samcam /scripts/0ad/samscout "$D/"
cat > "$R/alsoft.conf" <<EOF
[general]
drivers = wave
frequency = 48000
channels = stereo
sample-type = int16
[wave]
file = $R/sound.wav
EOF
Xvfb :6 -screen 0 1920x1080x24 -nolisten tcp >/dev/null 2>&1 &
xp=$!
sleep 2
ffmpeg -nostdin -loglevel error -f rawvideo -pix_fmt rgba -s 1920x1080 -r 60 -i "$R/frames" \
  -vf vflip -c:v libx264 -preset veryfast -crf 16 -pix_fmt yuv420p "$R/video.mkv" &
fp=$!
end=$((from + secs))
export XDG_CONFIG_HOME=/home/sam/0ad/config XDG_DATA_HOME=/home/sam/0ad/data XDG_CACHE_HOME=/home/sam/0ad/cache
DISPLAY=:6 ALSOFT_CONF="$R/alsoft.conf" STEP_SLEEP=1 LD_PRELOAD=/usr/local/lib/stepclock.so STEP_OUT="$R/frames" STEP_LOG="$R/step.log" \
  timeout "${LIMIT:-7200}" /usr/games/0ad -mod=public -mod=samscout -mod=samcam -xres=1920 -yres=1080 -conf=windowed:true \
  -autostart="$map" -autostart-seed="$seed" -autostart-aiseed="$seed" -autostart-player=1 -autostart-playername=sam \
  -autostart-ai=1:petra -autostart-ai=2:petra -autostart-aidiff=1:5 -autostart-aidiff=2:3 \
  -autostart-victory=conquest -autostart-victory=samscout -autostart-disable-replay \
  -conf=samcam.from:"$from" -conf=samcam.end:"$end" -conf=samcam.mode:"$mode" -conf=samcam.log:true \
  "$@" >"$R/game.out" 2>&1 || echo "game exit $?"
wait $fp || true
kill $xp 2>/dev/null || true
grep -c '^frame' "$R/step.log" || true
grep '^sound' "$R/step.log" | head -1 || true
grep samcam "$R/game.out" | tail -5 || true
ls -la "$R"
