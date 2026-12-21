#!/bin/sh
# The pictures of the app's Status page alone (its Queue, Last clips and Log), from the real
# Linux app paired with a fresh server: build.sh app first when the app changed. About 2 minutes.
set -eu
. "$(dirname "$0")/lib.sh"
# shellcheck disable=SC2086
exec sh "$HERE/settings.sh" $STATUS_PICTURES
