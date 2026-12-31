#!/bin/sh
# SPDX-License-Identifier: LicenseRef-FlahMusic
# Slimehedron for the FM-1: every check, side by side (J at a time, 6). After build.sh, build.sh wild, tests/build-bench.sh.
#   sh fm1/app/tests/all.sh [check ...]     each one's log: ~/fm1w/slimehedron/out/logs/ ; prints the reds and a count
set -u
cd "$(dirname "$0")"; L="$HOME/fm1w/slimehedron/out/logs"; mkdir -p "$L"
# a copy of its own: a build made meanwhile does not change what is being checked
F="$HOME/fm1w/slimehedron/fw-checked"; mkdir -p "$F"; cp "$HOME"/fm1w/slimehedron/fw/* "$F/"; export FW="${FW:-$F/normal.fwsc}"
[ $# -gt 0 ] || set -- text stress boot midi project learn liquid shape toggle vibes wild autonotes rand arp auto tones session
printf '%s\n' "$@" | xargs -P "${J:-6}" -I{} sh -c 'f={}-check.sh; [ -f $f ] || f={}.sh; s=$(date +%s); sh $f > "'"$L"'/{}.log" 2>&1; echo "$? {} $(( $(date +%s) - s ))s"' | sort > "$L/summary"
while read -r c n t; do [ "$c" = 0 ] && echo "ok   $n $t" || { echo "RED  $n $t"; grep -E "FAIL|rror" "$L/$n.log" | head -8 || true; }; done < "$L/summary"
! grep -qv "^0 " "$L/summary"
