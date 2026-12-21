# Sourced by app-settings.sh and app-library.sh, in the desktop image under Xvfb: the app's log
# and waiting on it, its window, a shot of it, pairing with a server and signing in in the window.
# The caller sets W (its scratch folder, with the password in $W/pw), L (the app's log folder),
# OUT (where the shots go) and PIDS.
# shellcheck shell=sh
fail() { echo "FAIL $*"; tail -n 30 "$L"/reel-desktop.log* 2>/dev/null; exit 1; }
cleanup() { for p in $PIDS; do kill "$p" 2>/dev/null || true; done; rm -rf "$W"; }
logged() { cat "$L"/reel-desktop.log* 2>/dev/null | grep -c -- "$1" || true; }
waitlog() { # waitlog <words> <seconds> <what> [count before]
  for _ in $(seq 1 $(($2 * 2))); do [ "$(logged "$1")" -gt "${4:-0}" ] && return 0; sleep 0.5; done
  fail "$3"
}
window() { xdotool search --onlyvisible --name '^reel$' 2>/dev/null | head -1; }
shot() { # shot <path under docs>: the window as it is, the pointer off it
  win=$(window)
  [ -n "$win" ] || fail "no window for $1"
  xdotool mousemove 1919 1079
  sleep 0.3
  mkdir -p "$(dirname "$OUT/$1")"
  import -display "$DISPLAY" -window "$win" "$OUT/$1"
  echo "shot $1"
}
# the host of a server's address, as the app's log names it (without the port)
host_of() { echo "$1" | sed -E 's#https?://([^:/]+).*#\1#'; }
pair() { # pair <server> <token file>: sam signs in, makes a pairing code, and GAMING-PC pairs with it
  j="$W/cookies"
  curl -fsS -c "$j" -o /dev/null "$1/signin"
  curl -fsS -b "$j" -c "$j" -o /dev/null -H 'Sec-Fetch-Site: same-origin' \
    --data-urlencode name=sam --data-urlencode "password@$W/pw" --data-urlencode remember=on "$1/signin"
  code=$(curl -fsS -b "$j" -H 'Sec-Fetch-Site: same-origin' -X POST "$1/api/devices/pair-code" | sed -n 's/.*"code":"\([^"]*\)".*/\1/p')
  token=$(curl -fsS -X POST -H 'content-type: application/json' -d "{\"code\":\"$code\",\"name\":\"GAMING-PC\"}" "$1/api/device/pair" | sed -n 's/.*"token":"\([^"]*\)".*/\1/p')
  [ ${#token} -eq 43 ] || fail "no token"
  printf '%s' "$token" > "$2"
  chmod 600 "$2"
}
sign_in() { # sign_in <server> <width> <height>: the sign-in page in the window, at that size, then the library
  h=$(host_of "$1")
  waitlog "library loaded at=$h/signin" 60 "the sign-in page in the window"
  waitlog "obs connected" 30 "the app did not connect to the stand-in OBS"
  sleep 2
  win=$(window)
  [ -n "$win" ] || fail "no window"
  xdotool windowmove "$win" 0 0 windowsize "$win" "$2" "$3" 2>/dev/null || true
  sleep 1.5
  xdotool mousemove 640 328 click 1
  xdotool type --delay 30 sam
  xdotool key Tab
  xdotool type --delay 30 --file "$W/pw"
  b=$(logged "library loaded at=$h/$")
  xdotool key Return
  waitlog "library loaded at=$h/$" 30 "the library after the sign-in" "$b"
}
