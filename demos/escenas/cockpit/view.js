/* One concern: render the cockpit deck from declarations, and wire it to the state and the store (R-0071 / SPEC-0071 §1-4).
   The only cockpit file that touches the DOM. Logic lives in schema.js / state.js / store.js; this file is the shell.
   Migration bridge (SPEC-0071 §2): each control may name a `legacy` element of the old panel (a CSS selector). The deck then drives
   that element (sets its value and fires its event), so the engine's audio and drawing code is unchanged, and the old panel stays
   in the page, hidden, until every scene has moved to the deck. Text is only ever inserted with textContent.
   Prior art for the look: a ship's console (SPEC-0071 §1); for the pattern: Elm-style view = f(state). */
const { createState } = require("./state.js");
const { createStore } = require("./store.js");

const CSS = `
.ck{--hull:#0e1218;--panel:#121923;--panel2:#171f2b;--line:#243042;--fg:#dbe4ef;--mut:#8b9aaf;--amber:#ffb23e;--cyan:#52d6e6;--green:#5be3a0;--red:#ff5a5a;display:grid;gap:12px;color:var(--fg);font:14px/1.45 Inter,system-ui,sans-serif}
.ck *{box-sizing:border-box}
.ck-cfg{display:flex;flex-wrap:wrap;gap:8px;align-items:center;background:linear-gradient(var(--panel2),var(--panel));border:1px solid var(--line);border-radius:14px;padding:10px 14px}
.ck-sub{font-size:11px;letter-spacing:.16em;text-transform:uppercase;color:var(--mut)}
.ck-chip{display:inline-flex;align-items:center;gap:4px;border:1px solid var(--line);background:#0b1017;border-radius:999px;padding:0 4px 0 12px;font-size:13px;color:var(--fg)}
.ck-chip button{all:unset;cursor:pointer;padding:8px 6px;color:var(--mut);min-height:24px}
.ck-chip button.ck-load{padding:8px 4px;color:var(--fg)}
.ck-chip button:hover,.ck-chip button:focus-visible{color:var(--amber)}.ck-chip button.ck-del:hover{color:var(--red)}
.ck-cfg input[type=text]{background:#05080c;border:1px solid var(--line);color:var(--fg);border-radius:10px;padding:9px 10px;font:inherit;min-width:0;width:180px}
.ck-hint{font-size:12px;color:var(--mut);margin-left:auto}
.ck-deck{display:grid;grid-template-columns:1.1fr 1.5fr 1.1fr;gap:12px}
@media(max-width:900px){.ck-deck{grid-template-columns:1fr}}
.ck-mod{background:linear-gradient(var(--panel2),var(--panel));border:1px solid var(--line);border-radius:14px;padding:12px 14px;display:grid;gap:10px;align-content:start;min-width:0}
.ck-mod>h3{margin:0;font-size:11px;letter-spacing:.2em;text-transform:uppercase;color:var(--mut)}
.ck-btns{display:flex;flex-wrap:wrap;gap:6px}
.ck-b{font:inherit;font-size:13px;min-height:40px;border:1px solid var(--line);background:#0b1017;color:var(--mut);border-radius:10px;padding:8px 12px;cursor:pointer}
.ck-b:hover{color:var(--fg);border-color:#3a4b63}
.ck-b[aria-pressed=true]{color:#06121a;background:var(--cyan);border-color:var(--cyan);box-shadow:0 0 0 1px #0007 inset,0 0 10px #52d6e655}
.ck-b.ck-amber[aria-pressed=true]{background:var(--amber);border-color:var(--amber);box-shadow:0 0 10px #ffb23e55}
.ck-b.ck-go{background:linear-gradient(#ffc467,#e7922a);color:#1b1004;border:0;font-weight:600}
.ck-b:focus-visible,.ck input:focus-visible{outline:2px solid var(--amber);outline-offset:2px}
.ck-row{display:grid;gap:6px}
.ck-knob{display:flex;gap:14px;align-items:center}
.ck-dial{width:84px;height:84px;border-radius:50%;flex:none;background:conic-gradient(from 220deg,var(--amber) calc(var(--p,.5)*280deg),#1a2330 0 280deg,transparent 0);display:grid;place-items:center;position:relative}
.ck-dial::after{content:"";position:absolute;inset:9px;border-radius:50%;background:radial-gradient(circle at 35% 30%,#2b3647,#0c1118)}
.ck-dial output{position:relative;z-index:1;font:13px ui-monospace,monospace;margin-top:30px}
.ck input[type=range]{width:100%;accent-color:var(--amber);min-height:32px}
.ck-faders{display:grid;grid-template-columns:repeat(4,1fr);gap:8px;text-align:center}
.ck-fader{display:grid;justify-items:center;gap:6px;font-size:12px;color:var(--mut)}
.ck-fader input{writing-mode:vertical-lr;direction:rtl;width:34px;height:120px;min-height:0}
.ck-fader output{color:var(--fg);font:12px ui-monospace,monospace}
.ck-steps{display:grid;grid-template-columns:repeat(5,1fr);gap:4px}
.ck-steps .ck-b{min-height:30px;padding:0}
.ck-steps .ck-b[aria-pressed=true]{background:linear-gradient(var(--green),#2a9d6a);border-color:var(--green);box-shadow:0 0 10px #5be3a066}
.ck-ends{display:flex;justify-content:space-between;font-size:11px;color:var(--mut)}
.ck-bay{background:linear-gradient(var(--panel2),var(--panel));border:1px solid var(--line);border-radius:14px;padding:10px 14px;display:grid;gap:10px}
.ck-tabs{display:flex;flex-wrap:wrap;gap:4px;border-bottom:1px solid var(--line);padding-bottom:8px}
.ck-tab{font:inherit;font-size:13px;min-height:36px;padding:6px 12px;border-radius:8px;border:1px solid transparent;background:none;color:var(--mut);cursor:pointer}
.ck-tab[aria-selected=true]{background:#0b1017;color:var(--fg);border-color:var(--line)}
.ck-bay .box{border:0;background:none;padding:0}
[hidden]{display:none!important}
@media(prefers-reduced-motion:reduce){.ck *{transition:none!important}}
body.ck-on .ck-legacy{display:none!important}
.ck-drawer{border:1px solid var(--line);border-radius:10px;background:#0b1017;padding:0 10px}
.ck-drawer>summary{cursor:pointer;min-height:40px;display:flex;align-items:center;font-size:11px;letter-spacing:.2em;text-transform:uppercase;color:var(--mut)}
.ck-drawer>summary:focus-visible,.ck select:focus-visible{outline:2px solid var(--amber);outline-offset:2px}
.ck-drawer[open]{padding-bottom:10px;display:grid;gap:10px}
.ck-sel{display:grid;gap:4px;font-size:12px;color:var(--mut)}
.ck select{font:inherit;min-height:40px;background:#05080c;color:var(--fg);border:1px solid var(--line);border-radius:10px;padding:6px 8px}
.ck-notice{margin:0;font-size:12px;color:var(--mut);border-top:1px solid var(--line);padding-top:8px}
`;

const pct = (v) => Math.round(v * 100) + "%";
const fmtOf = (c, v) => (c.fmt === "pct" ? pct(v) : String(v));
const labelOf = (c, v) => (c.optionLabels && c.optionLabels[v]) || String(v);

/* Reads the legacy element's current value as the control's default, when it is a valid one. */
function readLegacy(doc, c) {
  if (!c.legacy) return c.def;
  const els = [...doc.querySelectorAll(c.legacy)];
  if (!els.length) return c.def;
  const first = els[0];
  if (first.type === "radio") { const on = els.find((e) => e.checked); return on ? on.value : c.def; }
  if (first.type === "checkbox") return first.checked;
  if (c.kind === "range") return Number(first.value);
  return first.value;
}
/* Drives the legacy element so the engine's own handler runs. */
function writeLegacy(doc, c, v) {
  if (!c.legacy) return;
  const els = [...doc.querySelectorAll(c.legacy)];
  if (!els.length) return;
  const first = els[0], fire = (el, type) => el.dispatchEvent(new doc.defaultView.Event(type, { bubbles: true }));
  if (first.type === "radio") { const t = els.find((e) => e.value === v); if (t && !t.checked) t.click(); return; }
  if (first.type === "checkbox") { first.checked = v; fire(first, "change"); return; }
  first.value = String(v); fire(first, c.kind === "range" ? "input" : "change");
}

/* Mounts the deck right after `afterEl`.
   config = { scene, controls: [declaration + label/legacy/fmt/optionLabels], modules: [{ title, items }], bay: [{ label, section }] }
   Items: { type: "knob"|"faders"|"buttons"|"steps"|"toggles"|"selects"|"drawer"|"actions", control(s), showWhen?: { control, equals } | [..] (all must hold) }.
   A drawer item holds `items` (it nests). `config.notice` is a short text shown under the deck.
   Returns { state, store }. Contract: never throws on a missing legacy element or a missing bay section (it skips them). */
function mountCockpit({ doc, storage, config, afterEl }) {
  const controls = config.controls.map((c) => ({ ...c, def: readLegacy(doc, c) }));
  let state;
  try { state = createState(controls); } catch (e) { controls.forEach((c, i) => { c.def = config.controls[i].def; }); state = createState(controls); }
  const store = createStore(storage, config.scene), byId = Object.fromEntries(controls.map((c) => [c.id, c]));
  const el = (tag, cls, text) => { const n = doc.createElement(tag); if (cls) n.className = cls; if (text !== undefined) n.textContent = text; return n; };
  const updates = [];   /* each widget registers a function that reflects the state */
  const style = doc.createElement("style"); style.textContent = CSS; doc.head.append(style);

  const root = el("div", "ck"); root.setAttribute("role", "region"); root.setAttribute("aria-label", "Cabina de mando");

  /* ----- widgets ----- */
  const rangeInput = (c) => { const i = el("input"); i.type = "range"; i.min = c.min; i.max = c.max; i.step = c.step || 0.01; i.setAttribute("aria-label", c.label); i.addEventListener("input", () => state.set(c.id, Number(i.value))); return i; };
  const groupOf = (c, vals) => {
    const g = el("div", "ck-btns"); g.setAttribute("role", "group"); g.setAttribute("aria-label", c.label);
    const btns = vals.map((v) => { const b = el("button", "ck-b", labelOf(c, v)); b.type = "button"; b.addEventListener("click", () => state.set(c.id, v)); g.append(b); return [v, b]; });
    updates.push(() => btns.forEach(([v, b]) => b.setAttribute("aria-pressed", String(state.get(c.id) === v))));
    return g;
  };
  const widgets = {
    knob(item) {
      const c = byId[item.control], w = el("div", "ck-knob"), dial = el("div", "ck-dial"), out = el("output"), i = rangeInput(c), side = el("div", "ck-row");
      dial.append(out); side.append(el("div", "ck-sub", c.label), i);
      w.append(dial, side);
      updates.push(() => { const v = state.get(c.id); i.value = v; out.textContent = fmtOf(c, v); dial.style.setProperty("--p", (v - c.min) / (c.max - c.min)); });
      return w;
    },
    faders(item) {
      const w = el("div", "ck-faders");
      for (const id of item.controls) {
        const c = byId[id], f = el("div", "ck-fader"), i = rangeInput(c), out = el("output");
        f.append(i, el("span", "", c.label), out); w.append(f);
        updates.push(() => { const v = state.get(c.id); i.value = v; out.textContent = fmtOf(c, v); });
      }
      return w;
    },
    buttons(item) {
      const c = byId[item.control], w = el("div", "ck-row");
      if (item.title) w.append(el("div", "ck-sub", item.title));
      w.append(groupOf(c, c.options)); return w;
    },
    steps(item) {
      const c = byId[item.control], w = el("div", "ck-row"), g = el("div", "ck-steps"), vals = []; g.setAttribute("role", "group"); g.setAttribute("aria-label", c.label);
      for (let v = c.min; v <= c.max; v++) { const b = el("button", "ck-b"); b.type = "button"; b.setAttribute("aria-label", `${c.label}: ${v + 1} de ${c.max - c.min + 1}`); b.addEventListener("click", () => state.set(c.id, v)); g.append(b); vals.push([v, b]); }
      w.append(el("div", "ck-sub", c.label), g);
      if (item.ends) { const e = el("div", "ck-ends"); e.append(el("span", "", item.ends[0]), el("span", "", item.ends[1])); w.append(e); }
      updates.push(() => vals.forEach(([v, b]) => b.setAttribute("aria-pressed", String(state.get(c.id) === v))));
      return w;
    },
    toggles(item) {
      const w = el("div", "ck-btns");
      for (const id of item.controls) {
        const c = byId[id], b = el("button", "ck-b ck-amber", c.label); b.type = "button";
        b.addEventListener("click", () => state.set(c.id, !state.get(c.id))); w.append(b);
        updates.push(() => b.setAttribute("aria-pressed", String(state.get(c.id))));
      }
      return w;
    },
    /* R-0071 phase 4: one labelled <select> per control (granular choices, e.g. an instrument per role). */
    selects(item) {
      const w = el("div", "ck-row");
      for (const id of item.controls) {
        const c = byId[id], l = el("label", "ck-sel", c.label), sel = el("select");
        sel.setAttribute("aria-label", c.label);
        for (const v of c.options) { const o = el("option", "", labelOf(c, v)); o.value = v; sel.append(o); }
        sel.addEventListener("change", () => state.set(c.id, sel.value));
        l.append(sel); w.append(l);
        updates.push(() => { sel.value = state.get(c.id); });
      }
      return w;
    },
    /* A collapsed <details> holding more items (the «Avanzado» drawer). */
    drawer(item) {
      const d = el("details", "ck-drawer"); d.append(el("summary", "", item.title));
      for (const child of item.items) d.append(build(child));
      return d;
    },
    actions(item) {
      const w = el("div", "ck-btns");
      for (const a of item.actions) {
        const b = el("button", "ck-b" + (a.primary ? " ck-go" : ""), a.label); b.type = "button";
        b.addEventListener("click", () => {
          const t = doc.querySelector(a.target); if (!t) return; t.click();
          setTimeout(() => { if (a.mirror && t.textContent) b.textContent = t.textContent; }, 50);   /* the engine renames Pausar / Empezar bloque */
        });
        w.append(b);
      }
      return w;
    },
  };

  /* ----- configurations bar ----- */
  const cfg = el("div", "ck-cfg"), chips = el("span"), name = el("input"), save = el("button", "ck-b ck-go", "★ Guardar"), msg = el("span", "ck-hint", "Guarda mezcla, música, estilo y tiempos");
  name.type = "text"; name.maxLength = 32; name.placeholder = "Nombre de la config…"; name.setAttribute("aria-label", "Nombre de la config"); save.type = "button";
  let current = "";
  const drawChips = () => {
    chips.replaceChildren();
    const names = store.list();
    if (!names.length) chips.append(el("span", "ck-hint", "aún ninguna"));
    for (const n of names) {
      const chip = el("span", "ck-chip"), load = el("button", "ck-load", n), del = el("button", "ck-del", "✕");
      load.type = "button"; del.type = "button"; del.setAttribute("aria-label", `Borrar ${n}`); load.setAttribute("aria-pressed", String(n === current));
      load.addEventListener("click", () => { const v = store.load(n); if (!v) return; const r = state.restore(v); current = n; msg.textContent = r.rejected.length ? `Cargada (se ignoró ${r.rejected.length})` : "Cargada"; drawChips(); });
      del.addEventListener("click", () => { store.remove(n); if (current === n) current = ""; drawChips(); });
      chip.append(load, del); chips.append(chip);
    }
  };
  const doSave = () => {
    const r = store.save(name.value, state.snapshot());
    msg.textContent = r.ok ? "Guardada" : { name: "Escribe un nombre (hasta 32 letras)", full: "Ya hay 24 configs: borra alguna", storage: "No se pudo guardar en este navegador", values: "Nada que guardar" }[r.reason];
    if (r.ok) { current = name.value.trim(); name.value = ""; drawChips(); } else name.focus();
  };
  save.addEventListener("click", doSave); name.addEventListener("keydown", (e) => { if (e.key === "Enter") doSave(); });
  cfg.append(el("span", "ck-sub", "Mis configs"), chips, name, save, msg);
  root.append(cfg);

  /* ----- modules ----- */
  /* One item -> its widget, shown only while every `showWhen` condition (one or a list) holds. */
  function build(item) {
    const node = widgets[item.type](item);
    if (item.showWhen) { const conds = [].concat(item.showWhen); updates.push(() => { node.hidden = !conds.every((c) => state.get(c.control) === c.equals); }); }
    return node;
  }
  const deck = el("div", "ck-deck");
  for (const m of config.modules) {
    const sec = el("section", "ck-mod"); sec.setAttribute("aria-label", m.title); sec.append(el("h3", "", m.title));
    for (const item of m.items) sec.append(build(item));
    deck.append(sec);
  }
  root.append(deck);
  if (config.notice) { const n = el("p", "ck-notice", config.notice); n.setAttribute("role", "note"); root.append(n); }   /* text only */

  /* ----- the bay: the old sections, moved (not copied) into tabs, so their ids and handlers keep working ----- */
  const sections = config.bay.map((t) => ({ t, node: doc.querySelector(`section[aria-labelledby="${t.section}"]`) })).filter((x) => x.node);
  if (sections.length) {
    const bay = el("section", "ck-bay"), tabs = el("div", "ck-tabs"), panes = [];
    tabs.setAttribute("role", "tablist");
    sections.forEach(({ t, node }, i) => {
      const tab = el("button", "ck-tab", t.label); tab.type = "button"; tab.setAttribute("role", "tab");
      const pane = el("div"); pane.setAttribute("role", "tabpanel"); pane.append(node); pane.hidden = i !== 0;
      const select = () => { panes.forEach((p, j) => { p.pane.hidden = j !== i; p.tab.setAttribute("aria-selected", String(j === i)); }); };
      tab.addEventListener("click", select); tab.setAttribute("aria-selected", String(i === 0));
      panes.push({ tab, pane }); tabs.append(tab);
    });
    bay.append(tabs, ...panes.map((p) => p.pane)); root.append(bay);
  }

  /* ----- state → view and → legacy ----- */
  state.subscribe((id, v) => { writeLegacy(doc, byId[id], v); refresh(); });
  const refresh = () => updates.forEach((u) => u());
  refresh(); drawChips();

  afterEl.insertAdjacentElement("afterend", root);
  doc.body.classList.add("ck-on");
  /* legacy → state, for a control the old element also changes (a bay tab). Runs once the deck is in the page: the bay's sections are only findable then.
     A radio group with none checked (the engine clears it after a custom instrument) leaves the state as it was. */
  for (const c of controls) if (c.legacy) for (const e of doc.querySelectorAll(c.legacy)) for (const t of ["input", "change"]) e.addEventListener(t, () => {
    const v = readLegacy(doc, c);
    if (e.type === "radio" && ![...doc.querySelectorAll(c.legacy)].some((x) => x.checked)) return;
    state.set(c.id, v);
  });
  for (const sel of config.hide || []) doc.querySelectorAll(sel).forEach((n) => n.classList.add("ck-legacy"));
  return { state, store };
}

if (typeof module !== "undefined") module.exports = { mountCockpit };
