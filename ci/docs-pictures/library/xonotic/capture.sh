#!/bin/sh
# Plays one window of a recorded Xonotic demo into a 1080p60 Ogg video (Theora and Vorbis, the
# game's own sound). The demo is copied with commands at server times: it plays at <rate> times
# speed up to 8 s before <on>, at speed from there, captures from <on> to <off>, then quits.
#   capture.sh <demo> <out name> <on> <off> [rate] [effects preset]
# Runs inside the games image (games.Dockerfile) with the game at /xonotic and the user folder at /xonuser.
set -eu
demo=$1 out=$2 on=$3 off=$4 rate=${5:-20} fx=${6:-high}
U=/xonuser/data
mkdir -p "$U/video"
cp /scripts/xonotic/capture.cfg "$U/capture.cfg"
slow=$(awk -v a="$on" 'BEGIN{print a-8}')
python3 /scripts/xonotic/demo_mark.py "$U/demos/$demo.dem" "$U/demos/cut-$out.dem" \
  "$slow=slowmo 1" "$on=cl_capturevideo 1" "$off=cl_capturevideo 0;quit"
cat > "$U/cap-$out.cfg" <<EOF
exec effects-$fx.cfg
exec capture.cfg
log_file "cap-$out.log"
cl_capturevideo_nameformat "$out-"
cl_capturevideo_number 1
slowmo $rate
playdemo demos/cut-$out
EOF
Xvfb :8 -screen 0 1920x1080x24 -nolisten tcp >/dev/null 2>&1 &
xp=$!
sleep 2
cd /xonotic
DISPLAY=:8 SDL_AUDIODRIVER=dummy ./xonotic-linux64-sdl -userdir /xonuser \
  +vid_fullscreen 0 +vid_width 1920 +vid_height 1080 +vid_borderless 1 +exec "cap-$out.cfg" \
  >"/xonuser/cap-$out.out" 2>&1 || true
kill $xp 2>/dev/null || true
rm -f "$U/demos/cut-$out.dem"
grep -h 'Finishing capture' "/xonuser/cap-$out.out" || true
ls -la "$U/video/"
