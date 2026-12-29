#!/usr/bin/env bash
# A stable non-Steam shortcut, following the Mosslight and FRACTURED layout.
set -euo pipefail
cd -- "$(dirname -- "$0")"
export LC_NUMERIC=C
if [[ ${1:-} == --offline ]]; then shift; fi
if [[ -n ${SteamGameId:-}${SteamAppId:-} && " $* " != *" --windowed "* ]]; then
    set -- --fullscreen "$@"
fi
exec ./featherman "$@"
