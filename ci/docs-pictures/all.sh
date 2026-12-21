#!/bin/sh
# Every picture and loop of the docs and the README, from this checkout: the builds, a new demo
# with the sample library, then each group, the pictures of the app's Status page last. About
# 45 minutes; the installers' download or build not counted. DOCS_PICTURES_CLIPS: the sample
# library's clips (library/SOURCES.md). Without --no-build and --no-seed it builds and seeds.
#   all.sh [--no-build] [--no-seed]
set -eu
. "$(dirname "$0")/lib.sh"
build=1 seed=1
for a in "$@"; do case $a in --no-build) build="" ;; --no-seed) seed="" ;; *) die "unknown option $a" ;; esac; done
[ -z "$build" ] || sh "$HERE/build.sh"
[ -z "$seed" ] || sh "$HERE/demo.sh" seed
sh "$HERE/browser.sh"
sh "$HERE/social.sh"
sh "$HERE/phone.sh"
sh "$HERE/app.sh"
sh "$HERE/settings.sh" --without-status
sh "$HERE/loops.sh"
sh "$HERE/installer.sh"
sh "$HERE/status.sh"
sh "$HERE/demo.sh" down
docker rm -f "$NET" > /dev/null 2>&1 || true
say "every picture taken; git status docs README.md shows what changed"
