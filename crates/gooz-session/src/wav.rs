//! WAV writing: the mono 16-bit export and the streaming 24-bit stereo writer.

use std::fs;
use std::path::{Path, PathBuf};

use crate::error::SessionError;

/// Frames pulled from the producer per block; memory stays constant.
const BLOCK_FRAMES: usize = 4096;
/// Bit depth of the stereo writer (SPEC-0044 decision: no dither needed).
const STEREO_BITS: u16 = 24;
/// Bit depth of the mono export (SPEC-0012).
const MONO_BITS: u16 = 16;

/// Converts a sample to signed PCM at `bits`, clamping to `[-1, 1]` first.
fn to_pcm(sample: f32, bits: u16) -> i32 {
    let full_scale = f64::from((1i32 << (bits - 1)) - 1);
    (f64::from(sample.clamp(-1.0, 1.0)) * full_scale).round() as i32
}

fn export_err(e: impl std::fmt::Display) -> SessionError {
    SessionError::Export(e.to_string())
}

/// Writes mono samples as a 16-bit PCM WAV.
pub(crate) fn write_wav(
    path: &Path,
    sample_rate: u32,
    samples: &[f32],
) -> Result<(), SessionError> {
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate,
        bits_per_sample: MONO_BITS,
        sample_format: hound::SampleFormat::Int,
    };
    let mut writer = hound::WavWriter::create(path, spec).map_err(export_err)?;
    for &s in samples {
        // Fits i16: to_pcm at 16 bits is bounded by ±i16::MAX.
        let value = to_pcm(s, MONO_BITS) as i16;
        writer.write_sample(value).map_err(export_err)?;
    }
    writer.finalize().map_err(export_err)
}

/// Writes a 24-bit PCM stereo WAV by pulling blocks from `fill` until it
/// returns 0, and returns the number of frames written.
///
/// `fill(left, right)` writes up to `left.len()` frames into the two
/// equal-length slices and returns how many it wrote. Channel 0 is `left`,
/// channel 1 is `right`. Memory is constant: blocks of 4096 frames.
///
/// The file is written to `<path>.partial` and renamed to `path` only on
/// success (write-then-rename, POSIX `rename(2)`), so a failure never leaves
/// a truncated file under `path` and never leaves the `.partial` behind.
///
/// # Errors
///
/// [`SessionError::Export`] when the file cannot be created, written,
/// finalized or renamed, or when `sample_rate` is 0.
pub fn write_stereo_wav<F>(path: &Path, sample_rate: u32, fill: F) -> Result<u64, SessionError>
where
    F: FnMut(&mut [f32], &mut [f32]) -> usize,
{
    if sample_rate == 0 {
        return Err(SessionError::Export("sample rate must be positive".into()));
    }
    let partial = partial_path(path);
    let result = write_stereo_to(&partial, sample_rate, fill).and_then(|frames| {
        fs::rename(&partial, path)
            .map(|()| frames)
            .map_err(export_err)
    });
    if result.is_err() {
        // Best effort: the partial may never have been created.
        let _ = fs::remove_file(&partial);
    }
    result
}

/// Streams interleaved `[left, right]` frames into a new WAV at `path`.
fn write_stereo_to<F>(path: &Path, sample_rate: u32, mut fill: F) -> Result<u64, SessionError>
where
    F: FnMut(&mut [f32], &mut [f32]) -> usize,
{
    let spec = hound::WavSpec {
        channels: 2,
        sample_rate,
        bits_per_sample: STEREO_BITS,
        sample_format: hound::SampleFormat::Int,
    };
    let mut writer = hound::WavWriter::create(path, spec).map_err(export_err)?;
    let (mut left, mut right) = (vec![0.0f32; BLOCK_FRAMES], vec![0.0f32; BLOCK_FRAMES]);
    let mut frames = 0u64;
    loop {
        let n = fill(&mut left, &mut right).min(BLOCK_FRAMES);
        if n == 0 {
            break;
        }
        // The one place L/R order is decided: channel 0 left, channel 1 right.
        for (&l, &r) in left[..n].iter().zip(&right[..n]) {
            writer
                .write_sample(to_pcm(l, STEREO_BITS))
                .map_err(export_err)?;
            writer
                .write_sample(to_pcm(r, STEREO_BITS))
                .map_err(export_err)?;
        }
        frames += n as u64;
    }
    writer.finalize().map_err(export_err)?;
    Ok(frames)
}

/// `<path>.partial`, beside the requested file.
fn partial_path(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(".partial");
    PathBuf::from(name)
}

#[cfg(test)]
mod tests {
    use super::to_pcm;

    #[test]
    fn pcm_conversion_matches_the_previous_16_bit_rule_and_clamps() {
        for s in [-1.5f32, -1.0, -0.25, 0.0, 0.3, 1.0, 2.0] {
            let old = (s.clamp(-1.0, 1.0) * f32::from(i16::MAX)).round() as i16;
            assert_eq!(to_pcm(s, 16) as i16, old, "sample {s}");
        }
        assert_eq!(to_pcm(1.0, 24), (1 << 23) - 1);
        assert_eq!(to_pcm(-3.0, 24), -((1 << 23) - 1));
    }
}
