#!/bin/sh
# Plays a skirmish without graphics as fast as it goes, with the same players and seeds as
# play.sh, and the samscout trigger logging the fighting every ten game seconds; the visual run
# then starts where it is worth watching.
#   scout.sh <name> <map> <seconds of real time> [seed] [extra options...]
# Runs inside the games image (games.Dockerfile); leaves the log in /raw/0ad-scout-<name>.txt.
set -eu
name=$1 map=$2 secs=$3 seed=${4:-1}
shift 3; [ $# -gt 0 ] && shift
export XDG_CONFIG_HOME=/home/sam/0ad/config XDG_DATA_HOME=/home/sam/0ad/data XDG_CACHE_HOME=/home/sam/0ad/cache
D=$XDG_DATA_HOME/0ad/mods
mkdir -p "$D"; rm -rf "$D/samscout"; cp -R /scripts/0ad/samscout "$D/samscout"
timeout "$secs" /usr/games/0ad -mod=public -mod=samscout -autostart-nonvisual -autostart-disable-replay \
  -autostart-victory=conquest -autostart-victory=samscout \
  -autostart="$map" -autostart-seed="$seed" -autostart-aiseed="$seed" -autostart-player=1 -autostart-playername=sam \
  -autostart-ai=1:petra -autostart-ai=2:petra -autostart-aidiff=1:5 -autostart-aidiff=2:3 \
  "$@" >"/raw/0ad-scout-$name.out" 2>&1 || true
grep samscout "/raw/0ad-scout-$name.out" > "/raw/0ad-scout-$name.txt" || true
tail -3 "/raw/0ad-scout-$name.txt"
