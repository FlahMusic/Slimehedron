# SPDX-License-Identifier: LicenseRef-FlahMusic
# Slimehedron for the FM-1: a check deletes its own recordings when it ends, passed, failed or stopped (Flah 2026-12-29:
# 28 GB of them had piled up in WSL). Sourced with the paths to tidy: a folder loses its screen frames, raw audio and
# memory dumps (the logs, sheet.png and session.wav stay), a file goes. KEEP_REC=1 keeps them for a closer look.
#   . "$(dirname "$0")/tidy.sh"; tidy "$O"
tidy() {
  TIDY="$*"
  [ "${KEEP_REC:-0}" = 1 ] || trap 'for t in $TIDY; do
    if [ -d "$t" ]; then find "$t" -type f \( -name "*.ppm" -o -name "*.raw" -o -name "*.ram" \) -delete; else rm -f -- "$t"; fi; done' EXIT
  trap 'exit 130' INT TERM HUP
}
