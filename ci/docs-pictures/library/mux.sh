#!/bin/sh
# Joins a stepclock recording's video and the game's sound into one file, both on the game's clock:
# the sound runs from when the game opened its sound device; the video's frames are 1/60 s apart
# except where the clock ran on without frames (loading). The sound is lined up with the frames
# after the last such gap, which is where the game itself is.
#   mux.sh <recording dir> <out.mkv>
set -eu
R=$1 OUT=$2
FF=${FFMPEG:-ffmpeg}
off=$(awk '
  /^context/ && s == "" { s = $2 }
  /^frame/ { if (n > 0 && $3 - prev > 1.5 / 60) { j = n; vj = $3 } if (n == 0) { vj = $3 } prev = $3; n++ }
  END { printf "%.6f", vj - s - j / 60 }' "$R/step.log")
echo "sound offset $off s"
case $off in
  -*) d=$(awk -v o="$off" 'BEGIN{printf "%d", -o * 1000}')
      "$FF" -nostdin -hide_banner -loglevel error -y -i "$R/video.mkv" -i "$R/sound.wav" \
        -filter_complex "[1:a]adelay=${d}|${d}[a]" -map 0:v -map "[a]" -c:v copy -c:a flac -shortest "$OUT" ;;
  *) "$FF" -nostdin -hide_banner -loglevel error -y -i "$R/video.mkv" -ss "$off" -i "$R/sound.wav" \
        -map 0:v -map 1:a -c:v copy -c:a flac -shortest "$OUT" ;;
esac
