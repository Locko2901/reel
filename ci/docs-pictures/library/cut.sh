#!/bin/sh
# Cuts the sample clips from the recordings, as a player's recorder saves them: 1920x1080 H.264 at
# 60 fps with a keyframe every 2 s, AAC at 48 kHz, one audio track or three (Game, Microphone,
# Voice chat). The Game track is the game's own sound. Microphone is quiet room tone (pink noise
# at about -56 dBFS); Voice chat is a LibriVox recording (public domain), band limited like a
# headset, heard in bursts.
#   cut.sh <clips.tsv> <recordings dir> <out dir> [name]
# clips.tsv: recording, start (s), seconds, name, game, title, recorded at, tracks, poster (s)
set -eu
TSV=$1 REC=$2 OUT=$3 ONLY=${4:-}
FF="nice -n 19 ${FFMPEG:-ffmpeg}"
# LibriVox's act I (rebuild.sh fetches it), for the clips with three tracks
VOICE=${VOICE:-}
# seconds to add to the window's start: where it is in a recording made again (recordings.tsv)
SHIFT=${SHIFT:-0}
mkdir -p "$OUT"
grep -v '^#' "$TSV" | tr '\t' '|' | while IFS='|' read -r rec at dur name _game _title _when tracks _poster; do
  [ -n "$ONLY" ] && [ "$ONLY" != "$name" ] && continue
  out=$OUT/$name.mp4
  [ -s "$out" ] && continue
  in=$REC/$rec
  at=$(awk -v a="$at" -v s="$SHIFT" 'BEGIN { print a + s }')
  v="[0:v]scale=1920:1080:flags=lanczos,fps=60,format=yuv420p[v]"
  enc="-threads 4 -c:v libx264 -preset medium -crf 19 -profile:v high -g 120 -keyint_min 120 -sc_threshold 0 -c:a aac -b:a 160k -ar 48000"
  # shellcheck disable=SC2086
  if [ "$tracks" = 3 ]; then
    [ -f "$VOICE" ] || { echo "cut.sh: $name needs VOICE, the LibriVox recording" >&2; exit 1; }
    vat=$(( $(printf %s "$name" | cksum | cut -d' ' -f1) % 1800 + 400 ))
    $FF -nostdin -hide_banner -loglevel error -y -ss "$at" -t "$dur" -i "$in" \
      -f lavfi -t "$dur" -i "anoisesrc=color=pink:amplitude=0.0035:sample_rate=48000:seed=7" \
      -ss "$vat" -t "$dur" -i "$VOICE" \
      -filter_complex "$v;[0:a]aresample=48000,aformat=channel_layouts=stereo[g];[1:a]lowpass=f=2500,aformat=channel_layouts=stereo[m];[2:a]aresample=48000,highpass=f=300,lowpass=f=3400,volume='if(lt(mod(t,11),4.5),1,0)':eval=frame,volume=-9dB,aformat=channel_layouts=stereo[c]" \
      -map "[v]" -map "[g]" -map "[m]" -map "[c]" $enc -map_metadata -1 \
      -metadata:s:a:0 title=Game -metadata:s:a:1 title=Microphone -metadata:s:a:2 title="Voice chat" \
      -movflags +faststart "$out"
  else
    $FF -nostdin -hide_banner -loglevel error -y -ss "$at" -t "$dur" -i "$in" \
      -filter_complex "$v;[0:a]aresample=48000,aformat=channel_layouts=stereo[g]" \
      -map "[v]" -map "[g]" $enc -map_metadata -1 -movflags +faststart "$out"
  fi
  echo "made $name"
done
