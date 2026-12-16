#!/usr/bin/env bash
# Rebuild the scenes and serve them on ONE fixed port, replacing any server already there.
# Usage: demos/escenas/serve.sh [port]     (default 8792; Ctrl+C stops it)
# Only a python http.server listening on that port is stopped; anything else makes it refuse.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
port="${1:-8792}"

pid="$(lsof -ti "tcp:${port}" -sTCP:LISTEN 2>/dev/null || true)"
if [ -n "$pid" ]; then
  cmd="$(ps -p "$pid" -o command= || true)"
  case "$cmd" in
    *http.server*) echo "stopping old server on :${port} (pid ${pid})"; kill "$pid"; sleep 0.5 ;;
    *) echo "port ${port} is used by something else: ${cmd}" >&2; exit 1 ;;
  esac
fi

"$here/build.sh" >/dev/null
echo "serving $here/dist at http://127.0.0.1:${port}/  (foco.html, nave.html, ...)"
exec python3 -m http.server "$port" --bind 127.0.0.1 --directory "$here/dist"
