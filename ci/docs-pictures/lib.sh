# Sourced by the entry points of ci/docs-pictures: where things are, the network the servers and
# the app share, the servers, and the step that puts a shot into docs/ in 256 colours.
# shellcheck shell=sh disable=SC2034
REPO=$(cd "$(dirname "$0")/../.." && pwd)
HERE="$REPO/ci/docs-pictures"
WORK="${DOCS_PICTURES_WORK:-$REPO/target/docs-pictures}"
CHECK_IMAGE="${CHECK_IMAGE:-reel-check:local}"
DESKTOP_IMAGE="${DESKTOP_IMAGE:-reel-desktop:local}"
NODE="${NODE:-node}"
# Every container joins this one's network: the servers, the app under Xvfb, and nothing of the
# host's (an Xvfb or an OBS stand-in of another run on the host keeps its own display and port).
NET="${DOCS_PICTURES_NET:-reel-docs-pictures}"
DEMO_PORT="${DOCS_PICTURES_PORT:-8790}"
FRESH_PORT=$((DEMO_PORT + 1))
DEMO="http://127.0.0.1:$DEMO_PORT"
FRESH="http://127.0.0.1:$FRESH_PORT"
# The name the pictures give the server; the browsers route it to the demo.
PUBLIC=https://clips.example.com
# The pictures of the app's Status page (its Queue, Last clips and Log): status.sh takes them.
STATUS_PICTURES="img/app-status.png img/app-log.png"
USER_ID="$(id -u):$(id -g)"
mkdir -p "$WORK"

say() { printf '== %s\n' "$*"; }
die() { printf 'FAIL %s\n' "$*" >&2; exit 1; }

ffmpeg_bin() {
  for f in "${FFMPEG:-}" "$REPO/desktop/app/binaries/ffmpeg-x86_64-unknown-linux-gnu" "$(command -v ffmpeg || true)"; do
    [ -n "$f" ] && [ -x "$f" ] && { echo "$f"; return 0; }
  done
  die "no ffmpeg: set FFMPEG, or build the app first (build.sh fetches its ffmpeg)"
}

net_up() {
  [ -n "$(docker ps -q --filter "name=^$NET\$")" ] && return 0
  docker rm -f "$NET" > /dev/null 2>&1 || true
  docker run -d --name "$NET" -p "127.0.0.1:$DEMO_PORT:$DEMO_PORT" -p "127.0.0.1:$FRESH_PORT:$FRESH_PORT" \
    "$CHECK_IMAGE" sleep infinity > /dev/null
}

# server_up <name> <port> <public URL> [docker run options]: the server built by build.sh, its data
# under $WORK/<name>, in the network above. REEL_APP_UPDATES off: it would fetch the app's
# installers from GitHub. The disk warning at 2 GB, so a full disk does not paint the bar amber.
server_up() {
  name=$1 port=$2 url=$3
  shift 3
  [ -x "$WORK/bin/reel" ] || die "no server at $WORK/bin/reel: run build.sh first"
  net_up
  d="$WORK/$name"
  mkdir -p "$d/data" "$d/incoming" "$d/originals"
  docker rm -f "reel-docs-$name" > /dev/null 2>&1 || true
  docker run -d --name "reel-docs-$name" --network "container:$NET" --user "$USER_ID" \
    -v "$d":/srv -v "$WORK/bin":/bin-docs:ro \
    -e REEL_LISTEN="0.0.0.0:$port" -e REEL_PUBLIC_URL="$url" -e REEL_AUTH_MODE=local \
    -e REEL_DATA_DIR=/srv/data -e REEL_INCOMING_DIR=/srv/incoming -e REEL_ORIGINALS_DIR=/srv/originals \
    -e REEL_FFMPEG=ffmpeg -e REEL_FFPROBE=ffprobe -e REEL_HWACCEL=none -e REEL_POLL_SECONDS=2 \
    -e REEL_APP_UPDATES=false -e REEL_DISK_WARN_GB=2 -e TZ=UTC -e HOME=/tmp \
    -e RUST_LOG=info,sqlx=warn,tower_http=warn "$@" "$CHECK_IMAGE" /bin-docs/reel serve > /dev/null
  for _ in $(seq 1 60); do curl -fsS -o /dev/null "http://127.0.0.1:$port/healthz" 2>/dev/null && return 0; sleep 0.5; done
  docker logs --tail 20 "reel-docs-$name" >&2
  die "the $name server did not answer"
}

# server_admin <name> [docker run options]: makes sam the admin with the password of that name
# (sessions end with it).
server_admin() {
  d="$WORK/$1"
  REEL_PASSWORD=$(password "$1")
  export REEL_PASSWORD
  shift
  mkdir -p "$d/data"
  docker run --rm --network none --user "$USER_ID" -v "$d":/srv -v "$WORK/bin":/bin-docs:ro \
    -e REEL_DATA_DIR=/srv/data -e REEL_INCOMING_DIR=/srv/incoming -e REEL_ORIGINALS_DIR=/srv/originals \
    -e REEL_AUTH_MODE=local -e REEL_PASSWORD -e HOME=/tmp "$@" "$CHECK_IMAGE" /bin-docs/reel passwd --make-admin sam | tail -1
  unset REEL_PASSWORD
}

server_down() { docker rm -f "reel-docs-$1" > /dev/null 2>&1 || true; }

# The password of a server, made once and kept beside its data in $WORK/<name>.pw; never on a
# command line: the tools read the file, or take it from the environment.
password() {
  f="$WORK/$1.pw"
  [ -s "$f" ] || { (umask 077; head -c 18 /dev/urandom | base64 | tr -d '/+=\n' > "$f"); }
  cat "$f"
}

# put <raw dir> [dither]: every shot under <raw dir>, at its path under docs/, in 256 colours as
# the docs keep them: dithered (sierra2_4a) for the pictures with game footage in them, flat
# (none) for the app's pages. Says where a picture's size differs from the one it replaces.
put() {
  raw=$1 dither=${2:-sierra2_4a}
  ff=$(ffmpeg_bin)
  find "$raw" -name '*.png' | sort | while read -r src; do
    rel=${src#"$raw"/}
    dst="$REPO/docs/$rel"
    mkdir -p "$(dirname "$dst")"
    before=$( [ -f "$dst" ] && png_size "$dst" || echo new)
    if [ "$dither" = none ]; then
      pal='palettegen=max_colors=256:reserve_transparent=0[p];[b][p]paletteuse=dither=none'
    else
      pal="palettegen=max_colors=256:stats_mode=full[p];[b][p]paletteuse=dither=$dither"
    fi
    "$ff" -nostdin -v error -y -i "$src" -filter_complex "[0]split[a][b];[a]$pal" "$dst"
    now=$(png_size "$dst")
    [ "$before" = "$now" ] || [ "$before" = new ] || echo "SIZE docs/$rel: $before before, $now now"
    echo "put docs/$rel $(wc -c < "$dst") bytes"
  done
}

png_size() { od -An -tu1 -j16 -N8 "$1" | awk '{printf "%dx%d", $1*16777216+$2*65536+$3*256+$4, $5*16777216+$6*65536+$7*256+$8}'; }

# wanted <path under docs> [names...]: true when no names were given or one names that picture,
# by its path under docs/ or by its file name alone (as common.mjs).
wanted() {
  n=$1
  shift
  [ $# -eq 0 ] && return 0
  for w in "$@"; do [ "$w" = "$n" ] || [ "$w" = "docs/$n" ] || [ "$w" = "${n##*/}" ] && return 0; done
  return 1
}
