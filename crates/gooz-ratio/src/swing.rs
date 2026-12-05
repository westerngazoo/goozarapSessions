//! [`Swing`] — where the off-beat of each step pair lands (R-0057 / SPEC-0057 §2.2).

use crate::beat_error::BeatError;

/// The straight feel: the off-beat sits exactly halfway through its pair.
const STRAIGHT_FRACTION: f64 = 0.5;

/// The laziest swing accepted: three quarters of the pair. Roger Linn's MPC
/// swing, the prior art for swing as one number, spans 50–75 %.
const MAX_FRACTION: f64 = 0.75;

/// A swing feel: steps come in pairs, and the second (off-beat) step of each
/// pair is delayed so it lands at `fraction` of the pair instead of halfway.
///
/// With swing fraction `s`, step `i` of `n` lands at bar phase
/// `φ(i) = (i + δ(i)) / n`, where `δ(i) = 0` for an even `i` and
/// `δ(i) = 2s − 1` for an odd one. `s = 0.5` is straight, `s = 2/3` is the
/// triplet shuffle, and a lofi «lazy» sixteenth sits near `0.58`.
///
/// ```
/// use gooz_ratio::Swing;
///
/// let lazy = Swing::new(0.58)?;
/// // The second sixteenth of a 16-step bar lands late: (1 + 0.16) / 16.
/// assert!((lazy.phase(1, 16)? - 1.16 / 16.0).abs() < 1e-12);
/// // On-beat steps never move.
/// assert_eq!(lazy.phase(4, 16)?, 0.25);
/// # Ok::<(), gooz_ratio::BeatError>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Swing {
    fraction: f64,
}

impl Swing {
    /// No swing: every step on its straight grid position.
    pub const STRAIGHT: Swing = Swing {
        fraction: STRAIGHT_FRACTION,
    };

    /// Builds a swing whose off-beats land at `fraction` of their pair.
    ///
    /// Accepts `fraction ∈ [0.5, 0.75]`; anything else — below straight (that
    /// would rush the off-beat), past three quarters, or NaN — is
    /// [`BeatError::InvalidSwing`].
    ///
    /// ```
    /// use gooz_ratio::{BeatError, Swing};
    ///
    /// assert!(Swing::new(2.0 / 3.0).is_ok());
    /// assert_eq!(Swing::new(0.4), Err(BeatError::InvalidSwing));
    /// assert_eq!(Swing::new(f64::NAN), Err(BeatError::InvalidSwing));
    /// ```
    pub fn new(fraction: f64) -> Result<Swing, BeatError> {
        if !(STRAIGHT_FRACTION..=MAX_FRACTION).contains(&fraction) {
            return Err(BeatError::InvalidSwing);
        }
        Ok(Swing { fraction })
    }

    /// Where the off-beat lands inside its pair, in `[0.5, 0.75]`.
    ///
    /// ```
    /// # use gooz_ratio::Swing;
    /// assert_eq!(Swing::STRAIGHT.fraction(), 0.5);
    /// ```
    pub fn fraction(self) -> f64 {
        self.fraction
    }

    /// The bar phase of step `step` in a bar of `steps` steps:
    /// `(step + δ) / steps`, `δ = 2·fraction − 1` for an odd step, else 0.
    ///
    /// A step at or past `steps` continues into the following bars (its phase
    /// is ≥ 1). `steps == 0` → [`BeatError::EmptyGrid`].
    ///
    /// ```
    /// use gooz_ratio::{BeatError, Swing};
    ///
    /// assert_eq!(Swing::STRAIGHT.phase(3, 16)?, 3.0 / 16.0);
    /// assert_eq!(Swing::STRAIGHT.phase(0, 0), Err(BeatError::EmptyGrid));
    /// # Ok::<(), BeatError>(())
    /// ```
    pub fn phase(self, step: u32, steps: u32) -> Result<f64, BeatError> {
        if steps == 0 {
            return Err(BeatError::EmptyGrid);
        }
        let delay = if step % 2 == 1 {
            2.0 * self.fraction - 1.0
        } else {
            0.0
        };
        Ok((f64::from(step) + delay) / f64::from(steps))
    }
}
