//! Renders a binaural beat to a 24-bit stereo WAV (R-0044 AC10).
//!
//! ```text
//! cargo run -p gooz-spectral --example binaural -- \
//!     --carrier 200 --beat 10:4 --minutes 20 --out binaural.wav
//! cargo run -p gooz-spectral --example binaural -- \
//!     --ratio 3/2 --root 220 --beat 6 --minutes 5 --fade 10 --level-db -18 --out fifth.wav
//! ```

use std::path::PathBuf;
use std::process::ExitCode;

use gooz_session::write_stereo_wav;
use gooz_spectral::{Beat, Binaural, BinauralParams, Carrier, Ratio};

const SAMPLE_RATE: u32 = 48_000;
const USAGE: &str = "usage: binaural (--carrier <hz> | --ratio <n/d> --root <hz>) \
--beat <hz>|<from>:<to> --minutes <m> [--fade <s>] [--level-db <dB>] --out <file.wav>";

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
    let args = Args::parse(std::env::args().skip(1))?;
    let mut params = BinauralParams::new(args.carrier, args.beat, args.minutes * 60.0);
    if let Some(fade) = args.fade {
        params.fade_secs = fade;
    }
    if let Some(db) = args.level_db {
        params.level = 10f32.powf(db / 20.0);
    }
    let mut render = Binaural::new(&params, SAMPLE_RATE).map_err(|e| e.to_string())?;

    println!("Binaural beats need headphones: each ear must hear only its own tone.");
    let frames = write_stereo_wav(&args.out, SAMPLE_RATE, |l, r| render.fill(l, r))
        .map_err(|e| e.to_string())?;
    println!(
        "wrote {} ({:.1} s, {SAMPLE_RATE} Hz, 24-bit stereo)",
        args.out.display(),
        frames as f64 / f64::from(SAMPLE_RATE)
    );
    Ok(())
}

struct Args {
    carrier: Carrier,
    beat: Beat,
    minutes: f64,
    fade: Option<f64>,
    level_db: Option<f32>,
    out: PathBuf,
}

impl Args {
    fn parse(mut it: impl Iterator<Item = String>) -> Result<Args, String> {
        let (mut hz, mut ratio, mut root) = (None, None, None);
        let (mut beat, mut minutes, mut fade, mut level_db, mut out) =
            (None, None, None, None, None);
        while let Some(flag) = it.next() {
            let value = it.next().ok_or_else(|| format!("{flag} needs a value"))?;
            match flag.as_str() {
                "--carrier" => hz = Some(number(&flag, &value)?),
                "--ratio" => ratio = Some(parse_ratio(&value)?),
                "--root" => root = Some(number(&flag, &value)?),
                "--beat" => beat = Some(parse_beat(&value)?),
                "--minutes" => minutes = Some(number(&flag, &value)?),
                "--fade" => fade = Some(number(&flag, &value)?),
                "--level-db" => level_db = Some(number::<f32>(&flag, &value)?),
                "--out" => out = Some(PathBuf::from(value)),
                other => return Err(format!("unknown flag {other}")),
            }
        }
        let carrier = match (hz, ratio, root) {
            (Some(hz), None, None) => Carrier::Hz(hz),
            (None, Some(ratio), Some(root_hz)) => Carrier::Ratio { ratio, root_hz },
            _ => return Err("give either --carrier, or --ratio with --root".into()),
        };
        Ok(Args {
            carrier,
            beat: beat.ok_or("--beat is required")?,
            minutes: minutes.ok_or("--minutes is required")?,
            fade,
            level_db,
            out: out.ok_or("--out is required")?,
        })
    }
}

fn number<T: std::str::FromStr>(flag: &str, value: &str) -> Result<T, String> {
    value
        .parse()
        .map_err(|_| format!("{flag}: '{value}' is not a number"))
}

/// `6` is a fixed beat; `10:4` glides from 10 Hz to 4 Hz.
fn parse_beat(value: &str) -> Result<Beat, String> {
    match value.split_once(':') {
        Some((from, to)) => Ok(Beat::Glide {
            from: number("--beat", from)?,
            to: number("--beat", to)?,
        }),
        None => Ok(Beat::Fixed(number("--beat", value)?)),
    }
}

/// `3/2` → the ratio 3:2.
fn parse_ratio(value: &str) -> Result<Ratio, String> {
    let (num, den) = value
        .split_once('/')
        .ok_or_else(|| format!("--ratio: '{value}' is not n/d"))?;
    Ratio::new(number("--ratio", num)?, number("--ratio", den)?).map_err(|e| e.to_string())
}
