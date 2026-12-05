//! One-pole [`LowPass`] and [`HighPass`] filters, with a looped mode for
//! seamless loops (R-0057 / SPEC-0057 §2.3).
//!
//! The low-pass is the classic one-pole recurrence
//! `y[n] = y[n−1] + a·(x[n] − y[n−1])`, `a = 1 − e^(−2π f_c / f_s)`
//! (J. O. Smith III, *Introduction to Digital Filters*, "One-pole"); the
//! high-pass is its complement `x − lowpass(x)`. Each rolls off at 6 dB/oct;
//! cascade two for 12 dB/oct.

use std::f64::consts::TAU;

use crate::error::DspError;

/// A one-pole low-pass filter whose state carries across calls.
///
/// ```
/// use gooz_dsp::LowPass;
///
/// let mut lp = LowPass::new(1_000.0, 48_000)?;
/// let mut dc = vec![0.5f32; 48_000];
/// lp.process(&mut dc)?;
/// assert!((dc[47_999] - 0.5).abs() < 1e-6); // DC passes at unity gain
/// # Ok::<(), gooz_dsp::DspError>(())
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct LowPass {
    /// The smoothing coefficient `a ∈ (0, 1)`.
    a: f64,
    /// `−ln(1 − a) = 2π f_c / f_s`, kept for the looped steady state.
    log_pole: f64,
    /// The previous output `y[n−1]`.
    y: f64,
}

impl LowPass {
    /// Builds a low-pass at `cutoff_hz` for audio at `sample_rate`, at rest.
    ///
    /// # Errors
    ///
    /// [`DspError::InvalidSampleRate`] for a zero rate;
    /// [`DspError::InvalidCutoff`] for a cutoff that is not finite, not
    /// positive, at or above Nyquist (`sample_rate / 2`, R6), or so low the
    /// coefficient rounds to zero.
    ///
    /// ```
    /// use gooz_dsp::{DspError, LowPass};
    ///
    /// assert!(LowPass::new(3_300.0, 22_050).is_ok());
    /// assert_eq!(LowPass::new(11_025.0, 22_050), Err(DspError::InvalidCutoff));
    /// ```
    pub fn new(cutoff_hz: f64, sample_rate: u32) -> Result<LowPass, DspError> {
        if sample_rate == 0 {
            return Err(DspError::InvalidSampleRate);
        }
        let nyquist = f64::from(sample_rate) / 2.0;
        if !(cutoff_hz.is_finite() && cutoff_hz > 0.0 && cutoff_hz < nyquist) {
            return Err(DspError::InvalidCutoff);
        }
        let log_pole = TAU * cutoff_hz / f64::from(sample_rate);
        // `1 − e^(−x)` via `expm1`: exact even when `x` is tiny.
        let a = -(-log_pole).exp_m1();
        if !(a > 0.0 && a < 1.0) {
            return Err(DspError::InvalidCutoff);
        }
        Ok(LowPass {
            a,
            log_pole,
            y: 0.0,
        })
    }

    /// Filters `buf` in place, continuing from the state the previous call
    /// left, so filtering block by block equals filtering in one call.
    ///
    /// # Errors
    ///
    /// [`DspError::NonFiniteSample`] if any sample is NaN or infinite; the
    /// buffer and the state are then left untouched.
    ///
    /// ```
    /// use gooz_dsp::{DspError, LowPass};
    ///
    /// let mut lp = LowPass::new(500.0, 48_000)?;
    /// let mut bad = [0.0, f32::NAN];
    /// assert_eq!(lp.process(&mut bad), Err(DspError::NonFiniteSample));
    /// # Ok::<(), DspError>(())
    /// ```
    pub fn process(&mut self, buf: &mut [f32]) -> Result<(), DspError> {
        finite(buf)?;
        self.run(buf);
        Ok(())
    }

    /// Filters `buf` in place **as one period of a periodic signal**, so the
    /// output loops with no seam: its state is first set to the periodic
    /// steady state, in closed form (SPEC-0057 §2.3). After the call the state
    /// is the one at the loop's end, which is also the one at its start.
    ///
    /// # Errors
    ///
    /// As [`LowPass::process`]. An empty buffer is a no-op.
    ///
    /// ```
    /// use gooz_dsp::LowPass;
    ///
    /// // One period of a square wave; filtered looped, it joins itself smoothly.
    /// let mut period: Vec<f32> = (0..100).map(|i| if i < 50 { 1.0 } else { -1.0 }).collect();
    /// LowPass::new(400.0, 48_000)?.process_looped(&mut period)?;
    /// let seam = (period[0] - period[99]).abs();
    /// let inner = period.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f32::max);
    /// assert!(seam <= inner);
    /// # Ok::<(), gooz_dsp::DspError>(())
    /// ```
    pub fn process_looped(&mut self, buf: &mut [f32]) -> Result<(), DspError> {
        finite(buf)?;
        self.settle_looped(buf);
        self.run(buf);
        Ok(())
    }

    /// Sets the state to the periodic steady state for one period `buf`:
    /// `y = y₀ₑ / (1 − pᴺ)`, where `y₀ₑ` is the end output from rest and
    /// `p = 1 − a`. Reads `buf`, never writes it. `buf` is finite (checked by
    /// the caller); an empty one leaves the state alone.
    fn settle_looped(&mut self, buf: &[f32]) {
        if buf.is_empty() {
            return;
        }
        self.y = 0.0;
        for &x in buf {
            self.tick(f64::from(x));
        }
        // 1 − pᴺ = 1 − e^(−N·2π f_c / f_s), via expm1. Positive for N ≥ 1.
        let gain = -(-(buf.len() as f64) * self.log_pole).exp_m1();
        self.y /= gain;
    }

    /// Filters a buffer already checked finite.
    fn run(&mut self, buf: &mut [f32]) {
        for x in buf.iter_mut() {
            *x = self.tick(f64::from(*x)) as f32;
        }
    }

    /// One step of the recurrence.
    fn tick(&mut self, x: f64) -> f64 {
        self.y += self.a * (x - self.y);
        self.y
    }
}

/// A one-pole high-pass, `x − lowpass(x)`: the complement of [`LowPass`] at
/// the same cutoff, sharing its state and its looped mode.
///
/// ```
/// use gooz_dsp::HighPass;
///
/// let mut hp = HighPass::new(40.0, 22_050)?;
/// let mut dc = vec![0.5f32; 22_050];
/// hp.process(&mut dc)?;
/// assert!(dc[22_049].abs() < 1e-6); // DC is removed
/// # Ok::<(), gooz_dsp::DspError>(())
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct HighPass {
    low: LowPass,
}

impl HighPass {
    /// Builds a high-pass at `cutoff_hz`, at rest.
    ///
    /// # Errors
    ///
    /// As [`LowPass::new`].
    ///
    /// ```
    /// use gooz_dsp::{DspError, HighPass};
    ///
    /// assert_eq!(HighPass::new(-40.0, 22_050), Err(DspError::InvalidCutoff));
    /// ```
    pub fn new(cutoff_hz: f64, sample_rate: u32) -> Result<HighPass, DspError> {
        LowPass::new(cutoff_hz, sample_rate).map(|low| HighPass { low })
    }

    /// Filters `buf` in place, continuing from the previous call's state.
    ///
    /// # Errors
    ///
    /// As [`LowPass::process`].
    ///
    /// ```
    /// use gooz_dsp::{DspError, HighPass};
    ///
    /// let mut hp = HighPass::new(40.0, 22_050)?;
    /// assert_eq!(hp.process(&mut [f32::INFINITY]), Err(DspError::NonFiniteSample));
    /// # Ok::<(), DspError>(())
    /// ```
    pub fn process(&mut self, buf: &mut [f32]) -> Result<(), DspError> {
        finite(buf)?;
        self.run(buf);
        Ok(())
    }

    /// Filters `buf` as one period of a periodic signal, seamlessly, as
    /// [`LowPass::process_looped`].
    ///
    /// # Errors
    ///
    /// As [`LowPass::process`].
    ///
    /// ```
    /// use gooz_dsp::HighPass;
    ///
    /// let mut period = vec![0.25f32; 64];
    /// HighPass::new(40.0, 22_050)?.process_looped(&mut period)?;
    /// assert!(period.iter().all(|x| x.abs() < 1e-6)); // a constant loop is pure DC
    /// # Ok::<(), gooz_dsp::DspError>(())
    /// ```
    pub fn process_looped(&mut self, buf: &mut [f32]) -> Result<(), DspError> {
        finite(buf)?;
        self.low.settle_looped(buf);
        self.run(buf);
        Ok(())
    }

    /// Filters a buffer already checked finite.
    fn run(&mut self, buf: &mut [f32]) {
        for x in buf.iter_mut() {
            let input = f64::from(*x);
            *x = (input - self.low.tick(input)) as f32;
        }
    }
}

/// Rejects a buffer holding a NaN or infinite sample.
fn finite(buf: &[f32]) -> Result<(), DspError> {
    if buf.iter().all(|x| x.is_finite()) {
        Ok(())
    } else {
        Err(DspError::NonFiniteSample)
    }
}
