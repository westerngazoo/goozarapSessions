//! Renders the trench's blues motif on a physical-model instrument to a
//! 24-bit stereo WAV, for the R-0054 and R-0056 listening runs.
//!
//! ```text
//! cargo run -p gooz-physical --release --example physical -- --instrument violin --out violin.wav
//! cargo run -p gooz-physical --release --example physical -- --instrument clarinet --repeat 3 --out clarinet.wav
//! cargo run -p gooz-physical --release --example physical -- --instrument harp --out harp.wav
//! ```
//!
//! The motif is on the 7-limit blues scale (`1:1 7:6 4:3 7:5→3:2 7:4 3:2 4:3 1:1`),
//! legato, with a 0.25 s glide on the `7:5 → 3:2` bend. Cello and contrabass
//! play it one and two octaves down, the flute one octave up; the harp, which
//! cannot bend, plucks the `3:2` instead. The mono voice is copied to both channels.

use std::path::PathBuf;
use std::process::ExitCode;

use gooz_physical::{
    BowedParams, BowedString, Clarinet, ClarinetParams, Flute, FluteParams, Note, Pitch,
    PluckedParams, PluckedPreset, PluckedString, Ratio, StringPreset, Voice,
};
use gooz_session::write_stereo_wav;

const SAMPLE_RATE: u32 = 48_000;
const USAGE: &str = "usage: physical --instrument violin|cello|contrabass|clarinet|flute|harp|guitar [--dynamics 0..1] [--repeat n] --out <file.wav>";

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {message}\n{USAGE}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let (mut instrument, mut out, mut dynamics, mut repeat) = (None, None, 0.7, 1u32);
    let mut args = std::env::args().skip(1);
    while let Some(flag) = args.next() {
        let mut value = || args.next().ok_or(format!("{flag} needs a value"));
        match flag.as_str() {
            "--instrument" => instrument = Some(value()?),
            "--out" => out = Some(PathBuf::from(value()?)),
            "--dynamics" => dynamics = value()?.parse().map_err(|_| "--dynamics takes a number")?,
            "--repeat" => {
                repeat = value()?
                    .parse()
                    .map_err(|_| "--repeat takes a whole number")?
            }
            other => return Err(format!("unknown flag {other}")),
        }
    }
    let instrument = instrument.ok_or("--instrument is required")?;
    let out = out.ok_or("--out is required")?;

    let root = match instrument.as_str() {
        "violin" | "clarinet" | "harp" => 220.0,
        "flute" => 440.0,
        "guitar" => 196.0,
        "cello" => 110.0,
        "contrabass" => 55.0,
        other => return Err(format!("unknown instrument {other}")),
    };
    let mut phrase = Vec::new();
    for i in 0..repeat {
        phrase.extend(motif(root, 12.0 * f64::from(i), dynamics)?);
    }
    if instrument == "harp" {
        phrase.iter_mut().for_each(|n| n.glide_secs = 0.0);
    }
    let mut voice: Box<dyn Voice> = match instrument.as_str() {
        "clarinet" => Box::new(
            Clarinet::new(&phrase, &ClarinetParams::new(), SAMPLE_RATE)
                .map_err(|e| e.to_string())?,
        ),
        "flute" => Box::new(
            Flute::new(&phrase, &FluteParams::new(), SAMPLE_RATE).map_err(|e| e.to_string())?,
        ),
        "harp" | "guitar" => {
            let preset = if instrument == "harp" {
                PluckedPreset::Harp
            } else {
                PluckedPreset::NylonGuitar
            };
            Box::new(
                PluckedString::new(&phrase, &PluckedParams::new(preset), SAMPLE_RATE)
                    .map_err(|e| e.to_string())?,
            )
        }
        name => {
            let preset = match name {
                "violin" => StringPreset::Violin,
                "cello" => StringPreset::Cello,
                _ => StringPreset::Contrabass,
            };
            Box::new(
                BowedString::new(&phrase, &BowedParams::new(preset), SAMPLE_RATE)
                    .map_err(|e| e.to_string())?,
            )
        }
    };

    let frames = write_stereo_wav(&out, SAMPLE_RATE, |l, r| {
        let n = voice.fill(l);
        r[..n].copy_from_slice(&l[..n]);
        n
    })
    .map_err(|e| e.to_string())?;
    println!(
        "wrote {} ({instrument}, {:.1} s, {SAMPLE_RATE} Hz, 24-bit)",
        out.display(),
        frames as f64 / f64::from(SAMPLE_RATE)
    );
    Ok(())
}

/// The blues motif starting at `start` seconds, over `root` Hz.
fn motif(root: f64, start: f64, dynamics: f64) -> Result<Vec<Note>, String> {
    let steps: [(u64, u64, f64, f64); 9] = [
        (1, 1, 1.0, 0.0),
        (7, 6, 1.0, 0.0),
        (4, 3, 1.0, 0.0),
        (7, 5, 1.2, 0.0),
        (3, 2, 1.2, 0.25),
        (7, 4, 1.4, 0.0),
        (3, 2, 1.0, 0.0),
        (4, 3, 1.0, 0.0),
        (1, 1, 2.0, 0.0),
    ];
    let mut t = start;
    steps
        .iter()
        .map(|&(n, d, dur, glide)| {
            let ratio = Ratio::new(n, d).map_err(|e| e.to_string())?;
            let note = Note {
                pitch: Pitch::Ratio {
                    ratio,
                    root_hz: root,
                },
                start_secs: t,
                duration_secs: dur,
                dynamics,
                glide_secs: glide,
            };
            t += dur;
            Ok(note)
        })
        .collect()
}
