#!/bin/sh
# The sample library's clips made again from the games' official downloads, as SOURCES.md says each
# was made: the recordings (recordings.tsv), then cut.sh with clips.tsv's windows. Each game runs
# in the games image (games.Dockerfile) with no network, on the CPU (Mesa's software renderer),
# at a true 60 frames a second whatever the speed (stepclock, Xonotic's own capture).
#   rebuild.sh <clips dir> [clip name ...]      (all 17 when none is named)
# GAMES_WORK: downloads and recordings (default $DOCS_PICTURES_WORK/games); about 2 GB for the
#   games, 150 MB a minute of recording.
# XONOTIC_DEMOS: the folder with the three Xonotic demos the clips are played from
#   (dm-solarium.dem, ctf-catharsis.dem, insta-afterslime.dem); not in the repository.
set -eu
HERE=$(cd "$(dirname "$0")" && pwd)
REPO=$(cd "$HERE/../../.." && pwd)
OUT=${1:?the clips folder}
shift
G="${GAMES_WORK:-${DOCS_PICTURES_WORK:-$REPO/target/docs-pictures}/games}"
IMAGE="${GAMES_IMAGE:-reel-docs-games:local}"
mkdir -p "$OUT" "$G/rec/xonotic" "$G/rec/stk" "$G/rec/0ad" "$G/raw" "$G/xonuser/data/demos" "$G/stkhome" "$G/0adhome" "$G/xonotic/Xonotic"
say() { printf '== %s\n' "$*"; }
die() { printf 'FAIL %s\n' "$*" >&2; exit 1; }
NAMES=" $* "
wanted() { [ "$NAMES" = "  " ] || case $NAMES in *" $1 "*) ;; *) return 1 ;; esac; }
# the wanted clips' lines of clips.tsv: recording, start, seconds, name, ..., tracks, poster
clips() { grep -v '^#' "$HERE/clips.tsv" | while IFS= read -r l; do wanted "$(printf '%s' "$l" | cut -f4)" && printf '%s\n' "$l"; done; }
# fetch <url> <file> <sha256 or sha512>: once, checked against the digest of the file this library
# was made from
fetch() {
  [ -f "$2" ] || { curl -fsSL --retry 5 --retry-all-errors -o "$2.part" "$1" && mv "$2.part" "$2"; }
  sum=sha256sum
  [ ${#3} -eq 128 ] && sum=sha512sum
  [ "$($sum "$2" | cut -d' ' -f1)" = "$3" ] || { rm -f "$2"; die "$1: not the file SOURCES.md names"; }
}
# game <command...>: in the games image as uid 1000, no network; $G at /games, the clips at /out
game() {
  docker run --rm --network none --user "$(id -u):$(id -g)" --shm-size 1g -e HOME=/home/sam -e USER=sam \
    -v "$G/xonotic/Xonotic":/xonotic:ro -v "$G/xonuser":/xonuser -v "$G/stkhome":/home/sam/stk -v "$G/0adhome":/home/sam/0ad \
    -v "$HERE":/scripts:ro -v "$G/raw":/raw -v "$G":/games -v "$OUT":/out "$IMAGE" "$@"
}
# which recordings the wanted clips come from
RECS=$(clips | cut -f1 | sort -u)
[ -n "$RECS" ] || die "no clip of that name in clips.tsv"
say "the games image"
docker build -q -t "$IMAGE" -f "$HERE/games.Dockerfile" "$HERE" > /dev/null

for rec in $RECS; do
  [ -s "$G/rec/$rec" ] && continue
  line=$(grep "^$rec	" "$HERE/recordings.tsv") || die "recordings.tsv has no $rec: SOURCES.md, Made again, says why"
  how=$(printf '%s' "$line" | cut -f4)
  start=$(date +%s)
  say "$rec: $how"
  [ "$(printf '%s' "$line" | cut -f3)" = yes ] || echo "note: $rec is a new one of its kind; its clips show other moments than clips.tsv's titles say"
  case $rec in
    xonotic/*)
      if [ ! -x "$G/xonotic/Xonotic/xonotic-linux64-sdl" ]; then
        # the SHA-512 of xonotic-0.8.6.sha512 on the same server
        fetch https://dl.xonotic.org/xonotic-0.8.6.zip "$G/xonotic-0.8.6.zip" \
          cb39879e96f19abb2877588c2d50c5d3e64dd68153bec3dd1bebedf4d765e506afa419c28381d7005aed664cb1a042571c132b5b319e4308cab67745d996c2a6
        mkdir -p "$G/xonotic" && unzip -q "$G/xonotic-0.8.6.zip" -d "$G/xonotic"
      fi
      : "${XONOTIC_DEMOS:?the folder with the Xonotic demos}"
      cp "$XONOTIC_DEMOS"/*.dem "$G/xonuser/data/demos/"
      # shellcheck disable=SC2086
      game sh /scripts/xonotic/capture.sh $how
      mv "$G/xonuser/data/video/$(basename "$rec")" "$G/rec/$rec"
      ;;
    stk/*)
      game sh /scripts/stk/setup.sh
      # shellcheck disable=SC2086
      game sh /scripts/stk/race.sh $how
      n=$(basename "$rec" .mkv)
      game sh /scripts/mux.sh "/raw/stk-$n" "/raw/stk-$n.mkv"
      mv "$G/raw/stk-$n.mkv" "$G/rec/$rec" && rm -rf "$G/raw/stk-$n"
      ;;
    0ad/*)
      # shellcheck disable=SC2086
      game sh /scripts/0ad/play.sh $how
      n=$(basename "$rec" .mkv)
      game sh /scripts/mux.sh "/raw/0ad-$n" "/raw/0ad-$n.mkv"
      mv "$G/raw/0ad-$n.mkv" "$G/rec/$rec" && rm -rf "$G/raw/0ad-$n"
      ;;
  esac
  echo "$rec recorded in $(( $(date +%s) - start )) s"
done

say "the cuts"
if clips | cut -f8 | grep -qx 3; then
  fetch https://archive.org/download/importanceofbeingearnest_2012_librivox/importanceofbeingearnest_01_wilde_64kb.mp3 \
    "$G/earnest-act-1.mp3" 7ce0879ed61336680e7b7771b04fc897d849397c644eb1236efe111560a133a7
fi
clips | cut -f1,4 | while read -r rec name; do
  late=$(grep "^$rec	" "$HERE/recordings.tsv" | cut -f2)
  game env VOICE=/games/earnest-act-1.mp3 SHIFT="$late" sh /scripts/cut.sh /scripts/clips.tsv /games/rec /out "$name"
done
ls -l "$OUT"
