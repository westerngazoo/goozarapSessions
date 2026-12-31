#!/usr/bin/env bash
# Builds the refuge scenes with the physical instruments inlined (R-0055 / SPEC-0055; SPEC-0061),
# the 3-D rocks in the scenes that ask for them (R-0064 / SPEC-0064), and the study loop in the scenes that ask for it (R-0069 / SPEC-0069).
#
# 1. compiles crates/gooz-physical-wasm, gooz-facets-wasm and gooz-study-wasm for wasm32-unknown-unknown (release);
# 2. checks the modules' exports (when Node is installed) against the documented lists;
# 3. for every scene file <name>.js next to engine.html, writes dist/<name>.html: the engine with
#    the scene inserted inside its closure, the module (base64) and the AudioWorklet source inlined,
#    so each page works from file:// and from a published link, with no fetch. A scene that contains
#    the "__GOOZ_FACETS_B64__" marker gets the 3-D module there, and one with "__GOOZ_STUDY_B64__" the
#    study loop; other scenes are written as before.
#
# A scene that contains the "/*__PIECES__*/" marker gets the piece parser and piezas/*.txt there (R-0068).
#
# Usage: demos/escenas/build.sh   →   demos/escenas/dist/<scene>.html
set -euo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
WASM="$ROOT/target/wasm32-unknown-unknown/release/gooz_physical_wasm.wasm"
WORKLET="$ROOT/crates/gooz-physical-wasm/js/worklet.js"
FACETS="$ROOT/target/wasm32-unknown-unknown/release/gooz_facets_wasm.wasm"
STUDY="$ROOT/target/wasm32-unknown-unknown/release/gooz_study_wasm.wasm"

(cd "$ROOT" && cargo build -q -p gooz-physical-wasm -p gooz-facets-wasm -p gooz-study-wasm --release --target wasm32-unknown-unknown)

if command -v node >/dev/null 2>&1; then
  node -e '
    const fs = require("fs");
    const check = (file, required) => {
      const names = WebAssembly.Module.exports(new WebAssembly.Module(fs.readFileSync(file))).map((e) => e.name);
      const allowed = ["memory", ...required, "__data_end", "__heap_base"];
      const extra = names.filter((n) => !allowed.includes(n)), missing = required.filter((n) => !names.includes(n));
      if (extra.length || missing.length) { console.error("unexpected exports", file, { extra, missing }); process.exit(1); }
    };
    check(process.argv[1], ["gp_init", "gp_add_voice", "gp_schedule", "gp_render", "gp_output", "gp_now"]);
    check(process.argv[2], ["gf_init", "gf_spawn", "gf_clear", "gf_poses", "gf_render", "gf_polygons", "gf_polygons_len"]);
    check(process.argv[3], ["gs_loop", "gs_error", "gs_output"]);
  ' "$WASM" "$FACETS" "$STUDY"
  node --test "$HERE"/cockpit/*.test.js >/dev/null || { echo "cockpit tests failed: run node --test demos/escenas/cockpit/" >&2; exit 1; }
  node --test "$HERE/piezas/parser.test.js" >/dev/null || { echo "piece tests failed: run node --test demos/escenas/piezas/parser.test.js" >&2; exit 1; }
else
  echo "node not found: skipping the export and piece checks" >&2
fi

mkdir -p "$HERE/dist"
for SCENE in "$HERE"/*.js; do
  NAME="$(basename "$SCENE" .js)"
  python3 - "$HERE/engine.html" "$SCENE" "$WASM" "$WORKLET" "$HERE/dist/$NAME.html" "$FACETS" "$STUDY" <<'PY'
import base64, json, pathlib, re, sys
page, scene, wasm, worklet, out, facets, study = sys.argv[1:]
html = open(page, encoding="utf-8").read()
code = open(scene, encoding="utf-8").read()
for marker in ('"__GOOZ_WASM_B64__"', '"__GOOZ_WORKLET_SRC__"', "/*__SCENE__*/", "/*__COCKPIT__*/", "__SCENE_TITLE__"):
    if html.count(marker) != 1:
        sys.exit(f"marker {marker} must appear exactly once in {page}")
facets_marker = '"__GOOZ_FACETS_B64__"'
if code.count(facets_marker) > 1:
    sys.exit(f"marker {facets_marker} may appear at most once in {scene}")
if facets_marker in code:
    code = code.replace(facets_marker, json.dumps(base64.b64encode(open(facets, "rb").read()).decode()))
study_marker = '"__GOOZ_STUDY_B64__"'
if code.count(study_marker) > 1:
    sys.exit(f"marker {study_marker} may appear at most once in {scene}")
if study_marker in code:
    code = code.replace(study_marker, json.dumps(base64.b64encode(open(study, "rb").read()).decode()))
if "/*__PIECES__*/" in code:  # R-0068: the pure parser and every piece's text, inlined
    here = pathlib.Path(page).parent / "piezas"
    texts = {f.stem: f.read_text(encoding="utf-8") for f in sorted(here.glob("*.txt"))}
    code = code.replace("/*__PIECES__*/", (here / "parser.js").read_text(encoding="utf-8") + "\nconst PIECE_TEXTS = " + json.dumps(texts) + ";")
name = re.search(r'^\s*name:\s*"([^"]+)"', code, re.M)
if not name:
    sys.exit(f"{scene}: SCENE.name not found")
html = html.replace("__SCENE_TITLE__", name.group(1))
# R-0071: the cockpit's files, each wrapped so its CommonJS require/module work inside the page (the tests run them under node).
cockpit = pathlib.Path(page).parent / "cockpit"
parts = ["const COCKPIT = {};"]
for f in ("schema", "state", "store", "safety", "presets", "refuge", "view"):
    src = (cockpit / f"{f}.js").read_text(encoding="utf-8")
    parts.append(f'COCKPIT["./{f}.js"] = (() => {{ const module = {{ exports: {{}} }}; const require = (p) => COCKPIT[p]; {src}\nreturn module.exports; }})();')
parts.append('const { mountCockpit } = COCKPIT["./view.js"]; const { refugeConfig } = COCKPIT["./refuge.js"]; const { browserStorage } = COCKPIT["./store.js"];')
parts.append('const SAFETY = COCKPIT["./safety.js"];')
parts.append('const MELODY_PRESETS = COCKPIT["./presets.js"];')   # R-0071 phase 4: the engine and the scenes read the safety constants
html = html.replace("/*__COCKPIT__*/", "\n".join(parts))
html = html.replace("/*__SCENE__*/", code)
html = html.replace('"__GOOZ_WASM_B64__"', json.dumps(base64.b64encode(open(wasm, "rb").read()).decode()))
html = html.replace('"__GOOZ_WORKLET_SRC__"', json.dumps(open(worklet, encoding="utf-8").read()))
open(out, "w", encoding="utf-8").write(html)
print(f"wrote {out} ({len(html) // 1024} KiB)")
PY
done
