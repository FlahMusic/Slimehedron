#!/bin/sh
# SPDX-License-Identifier: LicenseRef-FlahMusic
# THE SOUND FINGERPRINT of the FM-1: a list of fixed patches (fingerprint.list) rendered by the sound bench, each twice, every sample
# hashed, held to fingerprint.txt. A red line names the patch a change reached; see vst/slimehedron-core/tests/fingerprint.rs.
#   sh fm1/app/tests/fingerprint.sh           the check (needs build-bench.sh first)
#   BLESS=1 sh fm1/app/tests/fingerprint.sh   writes the new numbers, after a change that was MEANT to change the sound
# FOR ANOTHER FIRMWARE: BENCH=/your/program LIST=your.list GOLD=your.txt. A line of the list is "name | settings=values | arguments";
# the program writes the sound to stdout, or to the file that stands for OUT in its arguments. Nothing is left on the disk.
set -u
HERE="$(cd "$(dirname "$0")" && pwd)"
BENCH="${BENCH:-$HOME/fm1w/slimehedron/bench}"; LIST="${LIST:-$HERE/fingerprint.list}"; GOLD="${GOLD:-$HERE/fingerprint.txt}"
[ -x "$BENCH" ] || { echo "FAIL  no bench at $BENCH (sh fm1/app/tests/build-bench.sh)"; exit 1; }
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT; trap 'exit 130' INT TERM
[ -f "$GOLD" ] || GOLD_IN=/dev/null; GOLD_IN="${GOLD_IN:-$GOLD}"
one() { # settings, arguments, a file to write in
    a="$(printf '%s' "$2" | sed "s#OUT#$3.wav#")"
    env $1 "$BENCH" $a > "$3" 2>/dev/null || { echo broken; return; }
    [ ! -f "$3.wav" ] || mv "$3.wav" "$3"
    # a sound that is one value from start to end is silence, whatever its hash says
    [ "$(tail -c +45 "$3" | tr -d '\000' | head -c 2000 | wc -c)" -ge 2000 ] || { echo silent; rm -f "$3"; return; }
    sha1sum < "$3" | cut -c1-16; rm -f "$3"
}
bad=0; n=0; : > "$T/new"
tr -d '\r' < "$LIST" | grep -v '^#' | grep . > "$T/list"
while IFS='|' read -r name set args; do
    n=$((n + 1)); name="$(echo "$name" | sed 's/ *$//')"
    a="$(one "$set" "$args" "$T/a")"; b="$(one "$set" "$args" "$T/b")"
    case "$a" in broken|silent) echo "FAIL  $name: $a"; bad=$((bad + 1));; esac
    [ "$a" = "$b" ] || { echo "FAIL  $name: two renders in a row differ"; bad=$((bad + 1)); }
    echo "$a  $name" >> "$T/new"
    was="$(tr -d '\r' < "$GOLD_IN" | grep "^[0-9a-f]*  $name\$" | cut -d' ' -f1)"
    [ "$a" = "$was" ] || { [ -n "${BLESS:-}" ] || { echo "FAIL  $name: was ${was:-not in the list}, is $a"; bad=$((bad + 1)); }; }
done < "$T/list"
if [ -n "${BLESS:-}" ]; then [ $bad = 0 ] && cp "$T/new" "$GOLD" && echo "wrote $n fingerprints"; else [ $bad = 0 ] && echo "PASS  $n patches sound as they did, bit for bit"; fi
[ $bad = 0 ]
