#!/usr/bin/env bash
# Records a refuge scene to a 1080p video, unattended, in real time (60 minutes takes 60 minutes).
#
# Usage: ./grabar-video.sh [minutes] [output-dir]
#   minutes     length of the video (default 60; use 1 for a test)
#   output-dir  where the file lands (default ~/Movies/goozarap)
# Scene settings come from the environment (all optional):
#   ESCENA=trinchera|cueva|nave|agujero|foco (default trinchera)
#   PRESET=orquesta|camara|sueno|espacio|chip  CAOS=0..1  MURO=0..1 (PARAPETO also works)  RUIDO=off|white|pink|brown  NIVELRUIDO=0..1
#   ORQ=1 (melody changes instrument)  FOURIER=0 (hide the Fourier view)
#
# It starts a separate Chrome profile (your normal Chrome is untouched), lets the page record itself,
# waits for the download to finish, then closes that Chrome. Ctrl-C stops it without saving.
set -euo pipefail

MINUTES="${1:-60}"
OUT="${2:-$HOME/Movies/goozarap}"
CHROME="/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"
HERE="$(cd "$(dirname "$0")" && pwd)"
ESCENA="${ESCENA:-trinchera}"
# The built page (run build.sh first; next to this script when copied out of the repo).
PAGE="$HERE/dist/$ESCENA.html"
[[ -f "$PAGE" ]] || PAGE="$HERE/$ESCENA.html"

[[ -x "$CHROME" ]] || { echo "Google Chrome not found at $CHROME" >&2; exit 1; }
[[ -f "$PAGE" ]] || { echo "Page not found: $PAGE" >&2; exit 1; }
[[ "$MINUTES" =~ ^[0-9]+([.][0-9]+)?$ ]] || { echo "minutes must be a number, got: $MINUTES" >&2; exit 1; }

mkdir -p "$OUT"
PROFILE="$(mktemp -d -t goozarap-chrome)"
mkdir -p "$PROFILE/Default"
# Send downloads straight to OUT without asking.
printf '{"download":{"default_directory":"%s","prompt_for_download":false,"directory_upgrade":true}}\n' "$OUT" > "$PROFILE/Default/Preferences"

QUERY="auto=1&grabar=${MINUTES}&caos=${CAOS:-0.35}&ruido=${RUIDO:-off}&fourier=${FOURIER:-1}&orq=${ORQ:-0}"
[[ -n "${PRESET:-}" ]] && QUERY="$QUERY&preset=$PRESET"
MURO="${MURO:-${PARAPETO:-}}"
[[ -n "$MURO" ]] && QUERY="$QUERY&muro=$MURO"
[[ -n "${NIVELRUIDO:-}" ]] && QUERY="$QUERY&nivelruido=$NIVELRUIDO"

MARKER="$PROFILE/started"
touch "$MARKER"

# Flags: autoplay without a click; never throttle the page, even when its window is covered or minimised.
"$CHROME" --user-data-dir="$PROFILE" --no-first-run --no-default-browser-check \
  --autoplay-policy=no-user-gesture-required \
  --disable-background-timer-throttling --disable-renderer-backgrounding --disable-backgrounding-occluded-windows \
  --window-size=1400,1000 "file://$PAGE?$QUERY" >/dev/null 2>&1 &
CHROME_PID=$!

cleanup() { kill "$CHROME_PID" 2>/dev/null || true; wait "$CHROME_PID" 2>/dev/null || true; rm -rf "$PROFILE"; }
trap cleanup EXIT

echo "Recording ${MINUTES} min into $OUT (started $(date '+%H:%M'))…"
# Wait for a finished file newer than the marker (Chrome writes *.crdownload until it is done).
while :; do
  sleep 5
  kill -0 "$CHROME_PID" 2>/dev/null || { echo "Chrome closed before the recording finished." >&2; exit 1; }
  FILE="$(find "$OUT" -maxdepth 1 -newer "$MARKER" \( -name "$ESCENA-*.mp4" -o -name "$ESCENA-*.webm" \) | head -1)"
  if [[ -n "$FILE" ]] && ! ls "$OUT"/*.crdownload >/dev/null 2>&1; then
    sleep 3
    echo "Done: $FILE ($(du -h "$FILE" | cut -f1))"
    break
  fi
done
