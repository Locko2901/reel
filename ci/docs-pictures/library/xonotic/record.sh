#!/bin/sh
# Records one bots-only Xonotic match as a client demo, following the bot "sam": a dedicated server
# with the bots, and a client that records, connects over loopback and spectates sam.
#   record.sh <name> <gametype> <map> <bots> <minutes> <limit> [extra server cvars...]
# Runs inside the games image (games.Dockerfile) with the game at /xonotic and the user folder at /xonuser.
set -eu
name=$1 gt=$2 map=$3 bots=$4 mins=$5 limit=$6
shift 6
U=/xonuser/data
SU=/xonuser/srv/data
mkdir -p "$U/demos" "$SU"
{ head -1 /scripts/xonotic/sam-bots.txt; sed -n "2,$((bots + 1))p" /scripts/xonotic/sam-bots.txt; } > "$SU/sam-bots.txt"
cp /scripts/xonotic/record.cfg "$U/record.cfg"
cp /scripts/xonotic/server.cfg "$SU/server-base.cfg"
{
  echo "exec server-base.cfg"
  echo "log_file \"srv-$name.log\""
  echo "bot_number $bots"
  echo "fraglimit_override $limit"
  echo "timelimit_override $mins"
  for c in "$@"; do echo "$c"; done
  echo "gametype $gt"
  echo "map $map"
  echo "defer $((mins * 60 + 75)) quit"
} > "$SU/srv-$name.cfg"
cat > "$U/rec-$name.cfg" <<EOF
exec record.cfg
log_file "rec-$name.log"
record demos/$name
connect 127.0.0.1:26000
defer 12 "cmd spectate sam"
defer 18 "cmd spectate sam"
defer 26 "cmd spectate sam"
defer $((mins * 60 + 62)) "stop"
defer $((mins * 60 + 64)) "quit"
EOF
cd /xonotic
./xonotic-linux64-dedicated -userdir /xonuser/srv +exec "srv-$name.cfg" >"/xonuser/srv-$name.out" 2>&1 &
sp=$!
sleep 8
Xvfb :7 -screen 0 1280x720x24 -nolisten tcp >/dev/null 2>&1 &
xp=$!
sleep 2
DISPLAY=:7 SDL_AUDIODRIVER=dummy ./xonotic-linux64-sdl -userdir /xonuser -nosound \
  +vid_fullscreen 0 +vid_width 640 +vid_height 360 +r_render 0 +exec "rec-$name.cfg" >"/xonuser/rec-$name.out" 2>&1 || true
kill $sp $xp 2>/dev/null || true
ls -la "$U/demos/$name.dem"
