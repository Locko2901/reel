#!/bin/sh
# What the pictures run, built from this checkout into $WORK/bin:
# - the server as the release builds it (cargo build --release --locked -p reel) with its commit
#   and the commit's date, so Status says "built <date> from <commit>", in the check image;
# - the Linux app and the stand-in OBS, a debug build as make desktop-linux makes it (with the
#   app's ffmpeg, which brings the shots to 256 colours).
# Both are copied out of the shared cargo volumes, so a later build there changes nothing here.
#   build.sh [server] [app]     (both when none is named)
set -eu
. "$(dirname "$0")/lib.sh"
want_server=1 want_app=1
if [ $# -gt 0 ]; then
  want_server="" want_app=""
  for a in "$@"; do case $a in server) want_server=1 ;; app) want_app=1 ;; *) die "unknown part $a" ;; esac; done
fi
mkdir -p "$WORK/bin"
if [ -n "$want_server" ]; then
  say "the server, release, $(git -C "$REPO" rev-parse --short HEAD)"
  docker run --rm -v reel-cargo-registry:/usr/local/cargo/registry -v reel-cargo-git:/usr/local/cargo/git \
    -v reel-target:/target -e CARGO_TARGET_DIR=/target -e CARGO_INCREMENTAL=0 \
    -e REEL_GIT_SHA="$(git -C "$REPO" rev-parse HEAD)" -e REEL_BUILD_DATE="$(git -C "$REPO" log -1 --format=%cs)" \
    -v "$REPO":/work:ro -v "$WORK/bin":/out -w /work "$CHECK_IMAGE" \
    sh -c "cargo build --release --locked -p reel 2>&1 | tail -2 && cp /target/release/reel /out/reel && chown $USER_ID /out/reel"
  [ -x "$WORK/bin/reel" ] || die "the server did not build"
fi
if [ -n "$want_app" ]; then
  say "the app and the stand-in OBS, debug"
  make -C "$REPO" desktop-linux
  docker run --rm --user "$USER_ID" -v reel-desktop-target:/target:ro -v "$WORK/bin":/out "$DESKTOP_IMAGE" \
    cp /target/debug/reel-desktop /target/debug/examples/fake_obs /out/
fi
ls -l "$WORK/bin"
