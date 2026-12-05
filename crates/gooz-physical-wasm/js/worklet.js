// AudioWorklet processor for gooz-physical's live voices (R-0055 / SPEC-0055; R-0056 kinds 4–6).
//
// The page compiles the WebAssembly module on the main thread and passes the
// compiled Module in processorOptions as { module, kinds } (kinds: 0 violin,
// 1 cello, 2 contrabass, 3 clarinet, 4 flute, 5 harp, 6 nylon guitar; up to
// MAX_VOICES of them). The processor instantiates it, creates
// one voice per kind and renders one mono output per voice. Notes arrive on
// the port as { voice, hz, start, duration, dynamics, glide } with `start` in
// AudioContext seconds. Errors go back on the port; process() never throws.

const BLOCK = 128;
const MAX_VOICES = 16; // engine.rs MAX_VOICES
const ERRORS = {
  [-1]: "not initialised", [-2]: "already initialised", [-3]: "invalid sample rate",
  [-4]: "no such voice", [-5]: "unknown kind", [-6]: "too many frames",
  [-10]: "non-finite value", [-11]: "pitch out of range", [-12]: "bad timing",
  [-13]: "overlap", [-14]: "late", [-15]: "queue full", [-16]: "dynamics", [-17]: "glide",
  [-18]: "rejected", [-19]: "glide not supported",
};

class GoozPhysicalProcessor extends AudioWorkletProcessor {
  constructor(options) {
    super();
    const { module, kinds } = options.processorOptions;
    this.wasm = new WebAssembly.Instance(module, {}).exports;
    const init = this.wasm.gp_init(sampleRate);
    this.voices = kinds.map((k) => this.wasm.gp_add_voice(k));
    this.ready = init === 0 && this.voices.every((v) => v >= 0);
    // Warm-up: render one silent second so the engine's optimising compiler kicks in now,
    // not in the middle of the first notes (measured: a one-off ~70 ms tier-up stall in V8).
    if (this.ready) for (let i = 0; i < Math.ceil(sampleRate / BLOCK); i++) this.wasm.gp_render(BLOCK);
    this.offset = 0;
    this.view = null;
    this.t0 = -1;
    this.pending = [];
    this.port.onmessage = (e) => this.note(e.data);
    this.port.postMessage({ type: this.ready ? "ready" : "error", code: init, name: ERRORS[init] || "setup" });
  }

  note(n) {
    if (this.t0 < 0) { this.pending.push(n); return; }
    const r = this.wasm.gp_schedule(n.voice, n.hz, n.start - this.t0 + this.offset, n.duration, n.dynamics, n.glide);
    if (r !== 0) this.port.postMessage({ type: "error", code: r, name: ERRORS[r] || "unknown", note: n });
  }

  process(_inputs, outputs) {
    if (!this.ready) return true;
    if (this.t0 < 0) {
      this.t0 = currentTime;
      this.offset = this.wasm.gp_now(); // engine time already spent warming up
      for (const n of this.pending) this.note(n);
      this.pending = [];
    }
    const frames = outputs[0][0].length;
    this.wasm.gp_render(frames);
    // The engine never allocates after setup, so memory does not grow and the view stays valid;
    // rebuild it only if the buffer was replaced.
    if (!this.view || this.view.buffer !== this.wasm.memory.buffer) {
      this.view = new Float32Array(this.wasm.memory.buffer, this.wasm.gp_output(), MAX_VOICES * BLOCK);
    }
    for (let v = 0; v < this.voices.length && v < outputs.length; v++) {
      const out = outputs[v][0], base = v * BLOCK;
      for (let i = 0; i < frames; i++) out[i] = this.view[base + i];
    }
    return true;
  }
}

registerProcessor("gooz-physical", GoozPhysicalProcessor);
