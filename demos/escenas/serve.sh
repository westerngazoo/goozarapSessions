#!/usr/bin/env bash
# Rebuild the scenes and serve them on ONE fixed port, replacing any server already there.
# Usage: demos/escenas/serve.sh [port]     (default 8792; Ctrl+C stops it)
# Only a python http.server listening on that port is stopped; anything else makes it refuse.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
port="${1:-8792}"

# Several servers can share a port (e.g. one on 127.0.0.1 and one on 0.0.0.0): handle every listener.
pids="$(lsof -ti "tcp:${port}" -sTCP:LISTEN 2>/dev/null || true)"
for pid in $pids; do
  cmd="$(ps -p "$pid" -o command= 2>/dev/null || true)"
  case "$cmd" in
    *http.server*) echo "stopping old server on :${port} (pid ${pid})"; kill "$pid" ;;
    *) echo "port ${port} is used by something else (pid ${pid}): ${cmd}" >&2; exit 1 ;;
  esac
done
[ -n "$pids" ] && sleep 0.5

"$here/build.sh" >/dev/null
echo "serving $here/dist at http://127.0.0.1:${port}/  (foco.html, nave.html, ...)"
exec python3 -m http.server "$port" --bind 127.0.0.1 --directory "$here/dist"
