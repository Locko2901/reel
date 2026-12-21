#!/bin/sh
# One SuperTuxKart race of AI karts at 1080p60 under stepclock, every frame to H.264 and the game's
# sound from OpenAL's wave writer. The race is the game's demo mode (the menu left idle for a
# second): all karts driven by the AI, the camera on the last kart of the grid, the configured
# default kart; unlike the profile mode it keeps the sound. The game ends after <seconds>.
#   race.sh <name> <track> <laps> <karts> <seconds> [seed] [difficulty] [extra options...]
# Runs inside the games image (games.Dockerfile), stepclock built in it, /raw the recordings.
set -eu
name=$1 track=$2 laps=$3 karts=$4 secs=$5 seed=${6:-1} diff=${7:-2}
shift 5; [ $# -gt 0 ] && shift; [ $# -gt 0 ] && shift
R=/raw/stk-$name
rm -rf "$R"; mkdir -p "$R"
mkfifo "$R/frames"
cat > "$R/alsoft.conf" <<EOF
[general]
drivers = wave
frequency = 48000
channels = stereo
sample-type = int16
[wave]
file = $R/sound.wav
EOF
Xvfb :5 -screen 0 1920x1080x24 -nolisten tcp >/dev/null 2>&1 &
xp=$!
sleep 2
ffmpeg -nostdin -loglevel error -f rawvideo -pix_fmt rgba -s 1920x1080 -r 60 -i "$R/frames" \
  -vf vflip -c:v libx264 -preset veryfast -crf 16 -pix_fmt yuv420p "$R/video.mkv" &
fp=$!
export XDG_CONFIG_HOME=/home/sam/stk/config XDG_DATA_HOME=/home/sam/stk/data XDG_CACHE_HOME=/home/sam/stk/cache
DISPLAY=:5 ALSOFT_CONF="$R/alsoft.conf" STEP_SLEEP=1 STEP_MAX_FRAMES=$((secs * 60)) LD_PRELOAD=/usr/local/lib/stepclock.so \
  STEP_OUT="$R/frames" STEP_LOG="$R/step.log" \
  /usr/games/supertuxkart --demo-mode=1 --demo-tracks="$track" --demo-laps="$laps" --demo-karts="$karts" \
  --seed="$seed" --difficulty="$diff" --screensize=1920x1080 -w "$@" >"$R/game.out" 2>&1 || echo "game exit $?"
wait $fp || true
kill $xp 2>/dev/null || true
grep -c '^frame' "$R/step.log" || true
grep '^sound' "$R/step.log" | head -1 || true
ls -la "$R"
