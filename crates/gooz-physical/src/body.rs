//! Instrument bodies as modal filter banks (SPEC-0054 §Body; SPEC-0056 adds
//! the nylon guitar and the harp's soundboard).
//!
//! The bridge force drives a direct path plus six resonators in parallel, one
//! per body mode (after Jansson, *Acoustics for Violin and Guitar Makers*,
//! 2002; Bissinger, "Structural acoustics of good and bad violins", JASA 2008).
//! Each resonator is the constant-0-dB-peak band-pass of R. Bristow-Johnson's
//! *Audio EQ Cookbook*, scaled by the mode's gain.

/// Violin body modes: frequency (Hz), Q, gain.
const VIOLIN_MODES: [(f64, f64, f64); 6] = [
    (275.0, 12.0, 1.0), // A0, the air mode
    (460.0, 18.0, 0.9), // B1−, corpus
    (540.0, 18.0, 0.9), // B1+, corpus
    (700.0, 8.0, 0.4),  // C, corpus
    (2500.0, 2.0, 0.6), // bridge hill
    (3500.0, 2.5, 0.3), // upper
];
/// Nylon-guitar body modes (after Rossing & Fletcher, *Principles of
/// Vibration and Sound*, and Fletcher & Rossing ch. 9): the air (Helmholtz)
/// mode A0, the top plate's T(1,1) and its coupled partner, then broad plate
/// regions.
const GUITAR_MODES: [(f64, f64, f64); 6] = [
    (100.0, 14.0, 1.0), // A0, air
    (200.0, 18.0, 0.9), // T(1,1), top plate
    (390.0, 14.0, 0.6), // T(1,1) coupled / back
    (560.0, 10.0, 0.4), // T(2,1)
    (1500.0, 3.0, 0.3), // upper plate region
    (3200.0, 2.5, 0.15),
];
/// Harp soundboard: a long, thin board with many weak, broad modes, so the
/// table is a gentle tilt rather than strong resonances (low Q throughout).
const HARP_MODES: [(f64, f64, f64); 6] = [
    (140.0, 4.0, 0.8),
    (330.0, 4.0, 0.7),
    (800.0, 3.0, 0.5),
    (1700.0, 2.5, 0.35),
    (3000.0, 2.0, 0.2),
    (5200.0, 2.0, 0.1),
];
/// Gain of the direct (unresonated) path.
const DIRECT: f64 = 0.25;

#[derive(Debug, Clone, Copy)]
struct Mode {
    b0: f64,
    a1: f64,
    a2: f64,
    gain: f64,
    x1: f64,
    x2: f64,
    y1: f64,
    y2: f64,
}

impl Mode {
    fn new(freq: f64, q: f64, gain: f64, sr: f64) -> Mode {
        // A mode above Nyquist would make the band-pass unstable at very low
        // sample rates; hold it just below.
        let w = std::f64::consts::TAU * freq.min(0.45 * sr) / sr;
        let alpha = w.sin() / (2.0 * q);
        let a0 = 1.0 + alpha;
        Mode {
            b0: alpha / a0,
            a1: -2.0 * w.cos() / a0,
            a2: (1.0 - alpha) / a0,
            gain,
            x1: 0.0,
            x2: 0.0,
            y1: 0.0,
            y2: 0.0,
        }
    }

    /// `y = b0 (x − x[n−2]) − a1 y[n−1] − a2 y[n−2]`.
    fn process(&mut self, x: f64) -> f64 {
        let y = self.b0 * (x - self.x2) - self.a1 * self.y1 - self.a2 * self.y2;
        self.x2 = self.x1;
        self.x1 = x;
        self.y2 = self.y1;
        self.y1 = y;
        y
    }
}

/// A body: direct path + six modes.
#[derive(Debug, Clone)]
pub(crate) struct Body {
    modes: [Mode; 6],
}

impl Body {
    /// The violin modes scaled by `scale` (cello ≈ 0.42, contrabass ≈ 0.27: a bigger body, lower modes).
    pub(crate) fn violin_family(scale: f64, sample_rate: f64) -> Body {
        Body {
            modes: VIOLIN_MODES.map(|(f, q, g)| Mode::new(f * scale, q, g, sample_rate)),
        }
    }

    /// The nylon guitar's body.
    pub(crate) fn guitar(sample_rate: f64) -> Body {
        Body {
            modes: GUITAR_MODES.map(|(f, q, g)| Mode::new(f, q, g, sample_rate)),
        }
    }

    /// The harp's soundboard.
    pub(crate) fn harp(sample_rate: f64) -> Body {
        Body {
            modes: HARP_MODES.map(|(f, q, g)| Mode::new(f, q, g, sample_rate)),
        }
    }

    pub(crate) fn process(&mut self, x: f64) -> f64 {
        DIRECT * x
            + self
                .modes
                .iter_mut()
                .map(|m| m.gain * m.process(x))
                .sum::<f64>()
    }
}
