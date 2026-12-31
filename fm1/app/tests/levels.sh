#!/bin/sh
# SPDX-License-Identifier: LicenseRef-FlahMusic
# Every sound alone, the same song: its loudness (LUFS). levels.sh [bars]
B="$HOME/fm1w/slimehedron/bench"; N="${1:-24}"
one() { printf '%s %s %s\n' "$1" "$3" "$(env SL_ONLY=$1 SL_$2=$3 SL_WALLHP=0 "$B" song - "$N" major 6 100 7 | awk '{print $2, $4}')"; }
{ for i in $(seq 0 13); do one mel MELI $i & done; for i in $(seq 0 10); do one bass BASSI $i & done; for i in $(seq 0 9); do one comp COMPI $i & done; wait; } | sort -k1,1 -k2,2n
