#!/bin/sh
# SPDX-License-Identifier: LicenseRef-FlahMusic
# The sound bench (bench.c), from the same single-precision copy the FM-1 gets. -> ~/fm1w/slimehedron/bench[-wild]
set -eu
HERE="$(cd "$(dirname "$0")" && pwd)"; APP="$HERE/.."; W="${W:-$HOME/fm1w/slimehedron}"; N="bench${1:+-$1}"
S="$W/$N.src"; rm -rf "$S"; mkdir -p "$S/tests" "$S/core"
cp "$APP"/*.c "$APP"/*.h "$S/"; cp "$APP"/../core/*.c "$APP"/../core/*.h "$S/core/"; cp "$HERE/bench.c" "$S/tests/"
python3 "$APP/../firmware/floatify.py" "$S/core"; python3 "$APP/../firmware/floatify.py" "$S"
F="-O2 -Wall -Wno-unused -DSH_GOO_LIGHT -DSH_GOO_DIV=16 -DSH_GOO_NONE -DSH_MAXHITS=32 -I$S/core -I$S ${BENCH_FLAGS:-}"
[ "${1:-}" != wild ] || F="$F -DSL_WILD=1"
gcc $F "$S/tests/bench.c" "$S/sound.c" "$S"/core/*.c -o "$W/$N" -lm
rm -rf "$S"
