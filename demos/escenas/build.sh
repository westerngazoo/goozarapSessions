#!/usr/bin/env bash
# Builds the refuge scenes with the physical instruments inlined (R-0055 / SPEC-0055; SPEC-0061).
#
# 1. compiles crates/gooz-physical-wasm for wasm32-unknown-unknown (release);
# 2. checks the module's exports (when Node is installed) against the documented list;
# 3. for every scene file <name>.js next to engine.html, writes dist/<name>.html: the engine with
#    the scene inserted inside its closure, the module (base64) and the AudioWorklet source inlined,
#    so each page works from file:// and from a published link, with no fetch.
#
# Usage: demos/escenas/build.sh   →   demos/escenas/dist/<scene>.html
set -euo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
WASM="$ROOT/target/wasm32-unknown-unknown/release/gooz_physical_wasm.wasm"
WORKLET="$ROOT/crates/gooz-physical-wasm/js/worklet.js"

(cd "$ROOT" && cargo build -q -p gooz-physical-wasm --release --target wasm32-unknown-unknown)

if command -v node >/dev/null 2>&1; then
  node -e '
    const fs = require("fs");
    const names = WebAssembly.Module.exports(new WebAssembly.Module(fs.readFileSync(process.argv[1]))).map((e) => e.name);
    const allowed = ["memory", "gp_init", "gp_add_voice", "gp_schedule", "gp_render", "gp_output", "gp_now", "__data_end", "__heap_base"];
    const extra = names.filter((n) => !allowed.includes(n)), missing = allowed.slice(0, 7).filter((n) => !names.includes(n));
    if (extra.length || missing.length) { console.error("unexpected exports", { extra, missing }); process.exit(1); }
  ' "$WASM"
else
  echo "node not found: skipping the export check" >&2
fi

mkdir -p "$HERE/dist"
for SCENE in "$HERE"/*.js; do
  NAME="$(basename "$SCENE" .js)"
  python3 - "$HERE/engine.html" "$SCENE" "$WASM" "$WORKLET" "$HERE/dist/$NAME.html" <<'PY'
import base64, json, re, sys
page, scene, wasm, worklet, out = sys.argv[1:]
html = open(page, encoding="utf-8").read()
code = open(scene, encoding="utf-8").read()
for marker in ('"__GOOZ_WASM_B64__"', '"__GOOZ_WORKLET_SRC__"', "/*__SCENE__*/", "__SCENE_TITLE__"):
    if html.count(marker) != 1:
        sys.exit(f"marker {marker} must appear exactly once in {page}")
name = re.search(r'^\s*name:\s*"([^"]+)"', code, re.M)
if not name:
    sys.exit(f"{scene}: SCENE.name not found")
html = html.replace("__SCENE_TITLE__", name.group(1))
html = html.replace("/*__SCENE__*/", code)
html = html.replace('"__GOOZ_WASM_B64__"', json.dumps(base64.b64encode(open(wasm, "rb").read()).decode()))
html = html.replace('"__GOOZ_WORKLET_SRC__"', json.dumps(open(worklet, encoding="utf-8").read()))
open(out, "w", encoding="utf-8").write(html)
print(f"wrote {out} ({len(html) // 1024} KiB)")
PY
done
