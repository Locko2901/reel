#!/bin/sh
# The docs' and the README's loops from the seeded demo: save, editor and share, each recorded by
# loops.mjs and cut at its marks (the save loop without the upload's seconds and the wait for the
# preview, the share loop without the link page's loading), then made a loop: a steady 25 fps,
# the last 0.6 s fading back to the first frame. Each gives a muted H.264 MP4 at 1280 px (the
# site), a still PNG (its poster, 256 colours) and, for save, an animated WebP at 960 px and 15 fps
# (the README). About 4 minutes.
#   loops.sh [save] [editor] [share]
set -eu
. "$(dirname "$0")/lib.sh"
CLIPS="${DOCS_PICTURES_CLIPS:?the sample library clips folder}"
FF=$(ffmpeg_bin)
A="$WORK/loops"
RAW="$WORK/raw/loops"
rm -rf "$A" "$RAW" && mkdir -p "$A" "$RAW/img"
export REEL_DEMO_PASSWORD
REEL_DEMO_PASSWORD=$(password demo)
export REEL_DEMO_SESSION_FILE="$WORK/session.json"
sh "$HERE/demo.sh" up
[ $# -gt 0 ] || set -- save editor share

calc() { awk "BEGIN { printf \"%.2f\", $1 }"; }
mark() { python3 -c 'import json, sys; print(json.loads(open(sys.argv[1]).read().split(" ", 1)[1])[sys.argv[2]])' "$A/$1.marks" "$2"; }
duration() { "$FF" -nostdin -i "$1" 2>&1 | sed -n 's/.*Duration: \([0-9]*\):\([0-9]*\):\([0-9.]*\).*/\1 \2 \3/p' | awk '{printf "%.3f", $1 * 3600 + $2 * 60 + $3}'; }
# join <in> <out> <start-end>...: pieces of a recording end to end, cut where the page looks the
# same on both sides, into a lossless file
join() {
  in=$1 to=$2
  shift 2
  f="" c="" i=0
  for r in "$@"; do
    f="${f}[0:v]trim=start=${r%-*}:end=${r#*-},setpts=PTS-STARTPTS,fps=25[p$i];" c="${c}[p$i]" i=$((i + 1))
  done
  "$FF" -nostdin -v error -y -i "$in" -filter_complex "${f}${c}concat=n=$i:v=1:a=0,format=yuv420p[v]" -map "[v]" -c:v libx264 -qp 0 -preset veryfast "$to"
}
# loop <in> <name> <start> <end> <still>: the MP4, the still and, with a fourth argument, the WebP
loop() {
  in=$1 name=$2 a=$3 b=$4 still=$5
  x=$(calc "$b - $a - 0.6")
  l="[0:v]trim=start=$a:end=$b,setpts=PTS-STARTPTS,fps=25,format=yuv420p,split[m][f];[f]trim=end_frame=1,loop=loop=-1:size=1,trim=duration=0.6,setpts=PTS-STARTPTS[s];[m][s]xfade=transition=fade:duration=0.6:offset=$x"
  "$FF" -nostdin -v error -y -i "$in" -filter_complex "$l,scale=1280:-2:flags=lanczos[v]" -map "[v]" -an \
    -c:v libx264 -preset slow -crf 27 -pix_fmt yuv420p -movflags +faststart "$A/$name.mp4"
  "$FF" -nostdin -v error -y -ss "$still" -i "$in" -frames:v 1 -vf scale=1280:-2:flags=lanczos -update 1 "$RAW/img/$name.png"
  if [ -n "${6:-}" ]; then
    "$FF" -nostdin -v error -y -i "$in" -filter_complex "$l,fps=15,scale=960:-2:flags=lanczos[v]" -map "[v]" -an \
      -c:v libwebp_anim -loop 0 -q:v 62 -compression_level 6 "$A/$name.webp"
  fi
}
record() {
  sh "$HERE/demo.sh" tidy > /dev/null
  "$NODE" "$HERE/loops.mjs" "$DEMO" "$WORK/demo.json" "$A" "$CLIPS/xon-afterslime-five.mp4" "$1" | tee "$A/$1.marks"
}

for which in "$@"; do
  say "the $which loop"
  record "$which"
  case $which in
    save)
      # the library a moment, the card landing up to its poster, then the pointer on it
      s1=$(calc "$(mark save upload) - 1.5") s2=$(mark save upload) s3=$(calc "$(mark save card) - 0.2") s4=$(calc "$(mark save poster) + 0.3")
      join "$A/save.webm" "$A/save.mkv" "$s1-$s2" "$s3-$s4" "$(mark save idle)-$(mark save end)"
      loop "$A/save.mkv" save 0 "$(duration "$A/save.mkv")" "$(calc "$s2 - $s1 + $s4 - $s3 + 0.5")" webp
      ;;
    editor)
      # from the typing to the version that is ready
      loop "$A/editor.webm" editor "$(calc "$(mark editor start) - 0.5")" "$(mark editor end)" "$(calc "$(mark editor ready) + 0.5")"
      ;;
    share)
      # New link to the link made, then its page playing
      h1=$(calc "$(mark share start) - 0.5") h2=$(mark share made)
      join "$A/share.webm" "$A/share.mkv" "$h1-$h2" "$(mark share page)-$(mark share end)"
      loop "$A/share.mkv" share 0 "$(duration "$A/share.mkv")" "$(calc "$h2 - $h1 + 2.5")"
      ;;
    *) die "no loop $which" ;;
  esac
  cp "$A/$which.mp4" "$REPO/docs/img/$which.mp4"
  echo "put docs/img/$which.mp4 $(wc -c < "$A/$which.mp4") bytes, $(duration "$A/$which.mp4") s"
  if [ -f "$A/$which.webp" ]; then
    cp "$A/$which.webp" "$REPO/docs/img/$which.webp"
    echo "put docs/img/$which.webp $(wc -c < "$A/$which.webp") bytes"
  fi
done
sh "$HERE/demo.sh" tidy > /dev/null
put "$RAW"
