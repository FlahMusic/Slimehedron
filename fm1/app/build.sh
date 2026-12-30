#!/bin/sh
# SPDX-License-Identifier: LicenseRef-FlahMusic
# Slimehedron for the FM-1: the build (WSL / Linux). Everything happens in ~/fm1w/slimehedron; nothing else is touched.
#   sh fm1/app/build.sh          -> ~/fm1w/slimehedron/normal/build/slimehedron.fwsc
#   sh fm1/app/build.sh wild     -> ~/fm1w/slimehedron/wild/build/slimehedron-wild.fwsc  (ADR 0025)
#   ... host                     the same firmware as a program for this pc (the base's simulator, driven by a script)
#   ... ship                     a release build (VERSION), copied to downloads/FM-1 with their sources' hash in fm1/BUILT.txt
# Needs: JieLi's toolchain (~/.jieli/toolchain), the AC79 SDK (~/fw-AC79_AIoT_SDK), python3 with Pillow, and fm1-base
# (MPL-2.0), read from FM1BASE (the copy in the FM1 LYRA folder by default) and copied, never edited.
# NEVER install the result on a real FM-1 without Flah saying so.
set -eu
HERE="$(cd "$(dirname "$0")" && pwd)"; ROOT="$(cd "$HERE/../.." && pwd)"
V=normal; NAME=slimehedron; OUT=slimehedron-fm1-NEW; X="${SLIME_EXTRA:-}"; HOST=; SHIP=
for a in "$@"; do case "$a" in
  wild) V=wild; NAME=slimehedron-wild; OUT=slimehedron-fm1-NEW-WILD; X="-DSL_WILD=1 $X" ;;
  host) HOST=1 ;; ship) SHIP=1 ;; *) echo "build.sh [wild] [host] [ship]"; exit 2 ;; esac; done
FM1BASE="${FM1BASE:-$ROOT/../FM1 LYRA/vendor/fm1-base}"
W="${WORK:-$HOME/fm1w/slimehedron/$V}"; APP="$W/app"
export JIELI_TOOLCHAIN="${JIELI_TOOLCHAIN:-$HOME/.jieli/toolchain}" AC79_SDK="${AC79_SDK:-$HOME/fw-AC79_AIoT_SDK}"
mkdir -p "$W"
rsync -a --delete --exclude build/ "$FM1BASE/" "$W/fm1-base/"
rm -rf "$APP"; mkdir -p "$APP/core" "$APP/inc"
cp "$HERE"/*.c "$HERE"/*.h "$HERE/words.tsv" "$APP/"; cp "$HERE"/../core/*.h "$APP/core/"; for f in tank music melody goo drawtank band; do cp "$HERE/../core/$f.c" "$APP/core/"; done; cp "$HERE"/inc/*.h "$APP/inc/"
python3 "$HERE/../firmware/floatify.py" "$APP/core" >/dev/null; python3 "$HERE/../firmware/floatify.py" "$APP" >/dev/null
cp "$HERE/maths.c" "$APP/"        # (single precision as written, its own sqrtf)
# the switches every unit reads: the device's light goo, WILD, a sabotage build's (SLIME_EXTRA="-DSL_SAB_...=1")
D="-DSH_GOO_LIGHT -DSH_GOO_DIV=16 -DSH_GOO_NONE -DSH_MAXHITS=32 -DSL_DEVICE=1 $X"
{ echo "/* made by build.sh */"; for f in $D; do f="${f#-D}"; case "$f" in *=*) echo "#define ${f%%=*} ${f#*=}" ;; *) echo "#define $f 1" ;; esac; done; } > "$APP/build_flags.h"
sed -i '0,/#pragma once/s//#pragma once\n#include "build_flags.h"/' "$APP/app.h"
sed -e "s/^name = .*/name = \"$NAME\"/" "$HERE/fm1.toml" > "$APP/fm1.toml"
[ "$V" != wild ] || sed -i -e 's/^id_prefix = .*/id_prefix = "FM-1_52"/' -e 's/^usb_product = .*/usb_product = "Slimehedron WILD FM-1"/' "$APP/fm1.toml"
echo 'o2_include = ["build_flags.h", "device_mem.h"]' >> "$APP/fm1.toml"
cp "$HERE/screen.png" "$W/"
cd "$W/fm1-base"
VER="$(tr -d ' \r\n' < "$HERE/VERSION")"
python3 tools/build.py "$APP" ${HOST:+--host} ${SHIP:+--release "$VER"}
PKG="$APP/build/$NAME${SHIP:+-$VER}.fwsc"
[ -n "$HOST" ] || { mkdir -p "$W/../fw"; cp "$PKG" "$W/../fw/$V.fwsc"; cp "$APP/build/$NAME.elf" "$W/../fw/$V.elf"; }   # what tests/ runs
[ -n "$SHIP" ] || exit 0
mkdir -p "$ROOT/downloads/FM-1"; cp "$PKG" "$ROOT/downloads/FM-1/$OUT.fwsc"
SRC="$(cd "$HERE/.." && LC_ALL=C ls core/*.c core/*.h app/*.c app/*.h app/inc/*.h app/VERSION app/fm1.toml app/words.tsv app/build.sh firmware/floatify.py | LC_ALL=C sort | while read -r f; do echo "$f"; tr -d '\r' < "$f"; done | sha256sum | cut -d' ' -f1)"
B="$HERE/../BUILT.txt"; touch "$B"; { grep -v "^$OUT " "$B" || true; echo "$OUT $SRC $(sha256sum "$ROOT/downloads/FM-1/$OUT.fwsc" | cut -d' ' -f1)"; } | LC_ALL=C sort > "$B.new" && mv "$B.new" "$B"
echo "shipped -> downloads/FM-1/$OUT.fwsc"
