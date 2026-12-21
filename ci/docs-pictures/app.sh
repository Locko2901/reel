#!/bin/sh
# The app's window on a library, in the real Linux app under Xvfb (app-library.sh): paired with
# the seeded demo, and standalone with eight clips of the sample library imported, as Settings,
# Imports does (a server run on the app's own library folder imports them first). About 4
# minutes. Into docs/ in 256 colours.
#   app.sh [name ...]
set -eu
. "$(dirname "$0")/lib.sh"
CLIPS="${DOCS_PICTURES_CLIPS:?the sample library clips folder}"
RAW="$WORK/raw/app"
rm -rf "$RAW" && mkdir -p "$RAW"
run_app() {
  docker run --rm --network "container:$NET" --user "$USER_ID" -v "$REPO":/work:ro -v "$WORK/bin":/bin-docs:ro \
    -v "$CLIPS":/clips:ro -v "$RAW":/raw -v "$WORK/home-sam":/home/sam -v /etc/passwd:/etc/passwd:ro -v /etc/group:/etc/group:ro \
    -e HOME=/tmp/home -e XVFB_SCREEN=1920x1080 -e REEL_E2E_APP=/bin-docs/reel-desktop -e REEL_FAKE_OBS=/bin-docs/fake_obs \
    -e REEL_DOCS_OUT=/raw -e REEL_E2E_PASSWORD -w /work "$DESKTOP_IMAGE" /work/desktop/ci/xvfb.sh run sh /work/ci/docs-pictures/app-library.sh "$@"
}
if wanted setup/img/app-library.png "$@"; then
  say "paired with the demo"
  # the app's window keeps the session cookie of an https name over https alone
  sh "$HERE/demo.sh" up http
  sh "$HERE/demo.sh" tidy > /dev/null
  rm -rf "$WORK/home-sam" && mkdir -p "$WORK/home-sam"
  REEL_E2E_PASSWORD=$(password demo) && export REEL_E2E_PASSWORD
  run_app paired "$DEMO"
  sh "$HERE/demo.sh" up
  sh "$HERE/demo.sh" tidy > /dev/null
fi
if wanted setup/img/app-standalone-library.png "$@"; then
  say "standalone, eight clips imported"
  rm -rf "$WORK/home-sam" "$WORK/library" && mkdir -p "$WORK/home-sam/import"
  # each under an OBS replay's name, with that time as the file's
  set -- xon-catharsis-cap "2026-11-02 21:14:03" stk-bf-lead "2026-11-02 21:30:40" 0ad-battle "2026-11-02 22:02:11" \
    xon-solarium-run "2026-11-01 19:40:51" xon-afterslime-massacre "2026-11-01 20:45:58" stk-bf-start "2026-11-01 20:05:09" \
    0ad-city "2026-10-31 21:40:12" xon-catharsis-return "2026-10-31 19:12:27"
  while [ $# -gt 0 ]; do
    f="$WORK/home-sam/import/Replay $(echo "$2" | tr ':' '-').mp4"
    cp "$CLIPS/$1.mp4" "$f"
    touch -d "$2" "$f"
    shift 2
  done
  LIB=/home/sam/.local/share/reel/library
  OPTS="-v $WORK/home-sam:/home/sam -e REEL_DATA_DIR=$LIB -e REEL_INCOMING_DIR=$LIB/incoming -e REEL_ORIGINALS_DIR=$LIB/originals -e REEL_KEEP_ORIGINALS=none"
  # shellcheck disable=SC2086
  server_admin library $OPTS > /dev/null
  # shellcheck disable=SC2086
  server_up library "$FRESH_PORT" "$FRESH" $OPTS
  python3 "$HERE/seed.py" "$FRESH" "$WORK/library.pw" "$WORK/library.json" import /home/sam/import
  server_down library
  rm -rf "$WORK/home-sam/import"
  # The library as reel on this PC makes it: a server makes each clip a preview video for link
  # previews, reel on this PC none, and the size beside Refresh counts them, so the import's go.
  # Its one user is signed in by the name "you": the import's admin becomes that user, so the
  # cards name no owner. The disk warning at 2 GB, as on the servers: it reads it from its library.
  python3 - "$WORK/home-sam/.local/share/reel/library" <<'EOF'
import os, sqlite3, sys
lib = sys.argv[1]
db = sqlite3.connect(os.path.join(lib, "reel.db"))
for rid, path in db.execute("SELECT id, path FROM rendition WHERE kind = 'embed'").fetchall():
    if path and os.path.exists(os.path.join(lib, path)):
        os.remove(os.path.join(lib, path))
    db.execute("DELETE FROM rendition WHERE id = ?", (rid,))
db.execute("UPDATE user SET name = 'you' WHERE name = 'sam'")
db.execute("INSERT OR REPLACE INTO setting (key, value) VALUES ('storage.disk_warn_gb', '2')")
db.commit()
EOF
  run_app standalone
fi
put "$RAW"
