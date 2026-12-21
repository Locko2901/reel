#!/bin/sh
# The Windows installers' pages under Wine (make desktop-installer-shots) at 150 %: reel's and
# reel light's first page, Closing reel while it installs over a running reel, the end, the small
# window of an update, the uninstaller's choices and its end. From the installers of this
# checkout's version in DESKTOP_OUT (make desktop-windows builds them), or else that version's
# from its GitHub release, checked against the release's SHA-256 files. About 6 minutes, the
# Windows stand-ins built first (make desktop-stop-helper). Into docs/ in 256 colours, not dithered.
#   installer.sh [name ...]
set -eu
. "$(dirname "$0")/lib.sh"
VERSION="${DESKTOP_VERSION:-$(sed -n 's/^ *"version": *"\([^"]*\)".*/\1/p' "$REPO/desktop/app/tauri.conf.json" | head -1)}"
IN="${DESKTOP_OUT:-$HOME/reel-desktop-out}"
SHOTS="$WORK/installer"
RAW="$WORK/raw/installer"
rm -rf "$SHOTS" "$RAW" && mkdir -p "$SHOTS" "$RAW/setup/img" "$IN"
for f in reel reel-light; do
  exe="${f}_${VERSION}_x64-setup.exe"
  [ -f "$IN/$exe" ] && continue
  say "$exe from the v$VERSION release"
  url="https://github.com/Locko2901/reel/releases/download/v$VERSION/$exe"
  curl -fsSL --retry 5 --retry-all-errors -o "$IN/$exe" "$url"
  want=$(curl -fsSL --retry 5 --retry-all-errors "$url.sha256" | cut -c1-64)
  have=$(sha256sum "$IN/$exe" | cut -c1-64)
  [ "$want" = "$have" ] || { rm -f "$IN/$exe"; die "$exe: its SHA-256 is not the release's"; }
done
make -C "$REPO" desktop-stop-helper
# at 150 %, as the docs show them
make -C "$REPO" desktop-installer-shots DESKTOP_VERSION="$VERSION" DESKTOP_OUT="$IN" INSTALLER_DPI=144 \
  INSTALLER_SHOTS="$(realpath --relative-to="$REPO" "$SHOTS")"
# the docs' names for installer-shots.sh's
while read -r shot picture; do
  wanted "setup/img/$picture" "$@" || continue
  [ -f "$SHOTS/$shot" ] || die "installer-shots.sh made no $shot"
  # the window's content without Wine's frame: 3 px on each side and below, 42 px of title at 144 dpi
  "$(ffmpeg_bin)" -nostdin -v error -y -i "$SHOTS/$shot" -vf crop=iw-6:ih-45:3:42 "$RAW/setup/img/$picture"
done <<EOF
reel-install-1-ready.png installer-reel-first.png
reel-light-install-1-ready.png installer-reel-light-first.png
reel-over-2-closing-reel.png installer-progress.png
reel-install-3-done.png installer-end.png
reel-update-1-small.png update-small.png
reel-remove-1-choices.png installer-remove.png
reel-remove-4-removed.png installer-removed.png
EOF
put "$RAW" none
