//! Renders the R-0057 listening run: three study loops — calma (0), media
//! (0.5), energía (1) — as 16-bit mono WAVs at Akademos' 22.05 kHz, each an
//! 8-bar loop played three times (so the seam is heard twice), with a short
//! fade at the very start and end only. Prints, per loop, the knobs, the level,
//! the seam against the largest inner step, and how long one bar takes to
//! render (R-0125 §7's slice budget).
//!
//! ```text
//! cargo run --release -p gooz-synth --example study_loop -- <out dir> [seed]
//! ```

use std::f64::consts::FRAC_PI_2;
use std::io::Write;
use std::time::Instant;

use gooz_synth::{StudyLoop, study_loop};

/// Akademos plays at 22.05 kHz (R-0125 P7).
const RATE: u32 = 22_050;
/// Akademos' default loop (R-0125 P9).
const BARS: u32 = 8;
/// How many times the loop is written back to back.
const REPEATS: usize = 3;
const FADE_IN_SECS: f64 = 1.0;
const FADE_OUT_SECS: f64 = 3.0;
const DEFAULT_SEED: u64 = 3;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let out_dir = args.next().unwrap_or_else(|| ".".into());
    let seed = match args.next() {
        Some(s) => s.parse()?,
        None => DEFAULT_SEED,
    };
    for (name, energy) in [("calma", 0.0f32), ("media", 0.5), ("energia", 1.0)] {
        // Time it the way the browser will run it: one bar per slice.
        let mut sliced = StudyLoop::new(energy, seed, BARS, RATE)?;
        let knobs = *sliced.knobs();
        let mut worst_bar_ms = 0.0f64;
        let started = Instant::now();
        loop {
            let t = Instant::now();
            if !sliced.render_bar()? {
                break;
            }
            worst_bar_ms = worst_bar_ms.max(t.elapsed().as_secs_f64() * 1e3);
        }
        let t = Instant::now();
        let lp = sliced.finish()?;
        let finish_ms = t.elapsed().as_secs_f64() * 1e3;
        let total_ms = started.elapsed().as_secs_f64() * 1e3;
        if lp != study_loop(energy, seed, BARS, RATE)? {
            return Err("the sliced render differs from the one-call render".into());
        }

        let peak = lp.iter().fold(0.0f32, |m, x| m.max(x.abs()));
        let rms = (lp.iter().map(|&x| f64::from(x).powi(2)).sum::<f64>() / lp.len() as f64).sqrt();
        let seam = (lp[0] - lp[lp.len() - 1]).abs();
        let inner = lp
            .windows(2)
            .map(|w| (w[1] - w[0]).abs())
            .fold(0.0, f32::max);

        let mut out: Vec<f32> = lp
            .iter()
            .copied()
            .cycle()
            .take(REPEATS * lp.len())
            .collect();
        fade(&mut out);
        let path = format!("{out_dir}/studyloop-{name}.wav");
        write_wav(&path, &out)?;
        println!(
            "{name:8} seed {seed}: {:.1} BPM, swing {:.3}, tension ≤ {:.1}, kick/hat {}/{}, \
             chords·melody·bass {}·{}·{}, low-pass {:.0} Hz",
            knobs.bpm,
            knobs.swing,
            knobs.max_complexity,
            knobs.kick_onsets,
            knobs.hat_onsets,
            knobs.chord_hits,
            knobs.melody_notes,
            knobs.bass_notes,
            knobs.brightness_hz,
        );
        println!(
            "{:8} loop {:.2} s, peak {:.1} dBFS, RMS {:.1} dBFS, seam {seam:.4} < inner {inner:.4}; \
             render {total_ms:.0} ms (worst bar {worst_bar_ms:.1} ms, finish {finish_ms:.1} ms) → {path}",
            "",
            lp.len() as f64 / f64::from(RATE),
            20.0 * peak.log10(),
            20.0 * rms.log10(),
        );
    }
    Ok(())
}

/// A raised-sine fade in at the start and out at the end; the seams in the
/// middle are left as they are, so they can be heard.
fn fade(buf: &mut [f32]) {
    let rate = f64::from(RATE);
    let secs = buf.len() as f64 / rate;
    for (i, x) in buf.iter_mut().enumerate() {
        let t = i as f64 / rate;
        let g = (t / FADE_IN_SECS)
            .min((secs - t) / FADE_OUT_SECS)
            .clamp(0.0, 1.0);
        *x *= ((g * FRAC_PI_2).sin().powi(2)) as f32;
    }
}

/// 16-bit PCM mono WAV, written by hand (RIFF header + samples). Duplicates
/// what `gooz-session`'s exporter does, deliberately: using it would add a
/// dev-dependency to `gooz-synth` for 44 bytes of header (R-0057 adds none).
fn write_wav(path: &str, samples: &[f32]) -> std::io::Result<()> {
    const BYTES_PER_SAMPLE: u32 = 2;
    let data_len = samples.len() as u32 * BYTES_PER_SAMPLE;
    let mut f = std::io::BufWriter::new(std::fs::File::create(path)?);
    f.write_all(b"RIFF")?;
    f.write_all(&(36 + data_len).to_le_bytes())?;
    f.write_all(b"WAVEfmt ")?;
    f.write_all(&16u32.to_le_bytes())?; // fmt chunk size
    f.write_all(&1u16.to_le_bytes())?; // PCM
    f.write_all(&1u16.to_le_bytes())?; // mono
    f.write_all(&RATE.to_le_bytes())?;
    f.write_all(&(RATE * BYTES_PER_SAMPLE).to_le_bytes())?; // byte rate
    f.write_all(&(BYTES_PER_SAMPLE as u16).to_le_bytes())?; // block align
    f.write_all(&16u16.to_le_bytes())?; // bits per sample
    f.write_all(b"data")?;
    f.write_all(&data_len.to_le_bytes())?;
    for s in samples {
        let v = (s.clamp(-1.0, 1.0) * f32::from(i16::MAX)).round() as i16;
        f.write_all(&v.to_le_bytes())?;
    }
    f.flush()
}
