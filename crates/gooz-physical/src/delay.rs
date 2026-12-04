//! A delay line read at a fractional delay with third-order Lagrange
//! interpolation (Laakso, Välimäki, Karjalainen & Laine, "Splitting the unit
//! delay", IEEE Signal Processing Magazine, 1996).
//!
//! Lagrange is maximally flat at DC: its phase delay at musical pitches is the
//! requested delay to far under a cent, and it stays smooth while the delay
//! changes (glides, vibrato), where an allpass interpolator would ring.

/// Shortest delay the interpolator supports, in samples: the four taps sit at
/// `⌊D⌋ − 1 … ⌊D⌋ + 2`, and the nearest must be at least one sample old.
pub(crate) const MIN_DELAY: f64 = 2.0;

/// A circular buffer of past inputs. Allocation happens only in [`FracDelay::new`].
#[derive(Debug, Clone)]
pub(crate) struct FracDelay {
    buf: Vec<f64>,
    mask: usize,
    /// Index the next input is written to.
    write: usize,
    /// Current delay in samples, within `[MIN_DELAY, max]`.
    delay: f64,
    max: f64,
}

impl FracDelay {
    /// A line that can delay by up to `max_delay` samples (≥ [`MIN_DELAY`]).
    /// The buffer is rounded up to a power of two so wrapping is a mask.
    pub(crate) fn new(max_delay: f64) -> FracDelay {
        let max = max_delay.max(MIN_DELAY);
        // Bounded: max_delay comes from validated pitch ranges and sample rates.
        let len = (max.ceil() as usize + 4).next_power_of_two();
        FracDelay {
            buf: vec![0.0; len],
            mask: len - 1,
            write: 0,
            delay: MIN_DELAY,
            max,
        }
    }

    /// Sets the delay in samples. Values outside `[MIN_DELAY, max]` are held
    /// at the bound: callers size the line from validated ranges, so this only
    /// absorbs rounding at the extremes, never a caller's mistake.
    pub(crate) fn set_delay(&mut self, delay: f64) {
        self.delay = delay.clamp(MIN_DELAY, self.max);
    }

    /// The output for this tick, `x[n − D]`, read before this tick's [`FracDelay::push`].
    pub(crate) fn out(&self) -> f64 {
        let i = self.delay.floor();
        // Lagrange nodes at delays i−1, i, i+1, i+2, evaluated at t = D − (i − 1) ∈ [1, 2).
        let t = self.delay - i + 1.0;
        let h0 = -(t - 1.0) * (t - 2.0) * (t - 3.0) / 6.0;
        let h1 = t * (t - 2.0) * (t - 3.0) / 2.0;
        let h2 = -t * (t - 1.0) * (t - 3.0) / 2.0;
        let h3 = t * (t - 1.0) * (t - 2.0) / 6.0;
        let base = i as usize - 1; // ≥ 1 because delay ≥ MIN_DELAY
        let tap = |k: usize| self.buf[self.write.wrapping_sub(base + k) & self.mask];
        h0 * tap(0) + h1 * tap(1) + h2 * tap(2) + h3 * tap(3)
    }

    /// Writes this tick's input and advances.
    pub(crate) fn push(&mut self, x: f64) {
        self.buf[self.write] = x;
        self.write = (self.write + 1) & self.mask;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An impulse comes out after exactly the integer delay.
    #[test]
    fn integer_delay_is_exact() {
        let mut d = FracDelay::new(16.0);
        d.set_delay(5.0);
        let mut out = Vec::new();
        for n in 0..10 {
            out.push(d.out());
            d.push(if n == 0 { 1.0 } else { 0.0 });
        }
        assert_eq!(out[5], 1.0);
        assert!(
            out.iter()
                .enumerate()
                .all(|(n, &y)| n == 5 || y.abs() < 1e-12)
        );
    }

    /// A half-sample delay of a ramp lands halfway between samples (Lagrange is exact on polynomials ≤ 3).
    #[test]
    fn fractional_delay_is_exact_on_a_ramp() {
        let mut d = FracDelay::new(16.0);
        d.set_delay(4.5);
        let mut last = 0.0;
        for n in 0..20 {
            last = d.out();
            d.push(n as f64);
        }
        // At tick 19 the output is x[19 − 4.5] = 14.5.
        assert!((last - 14.5).abs() < 1e-9, "got {last}");
    }

    /// Requests outside the line's range are held at the bounds, never read out of the buffer.
    #[test]
    fn out_of_range_delays_are_held_at_the_bounds() {
        let mut d = FracDelay::new(8.0);
        d.set_delay(0.0);
        assert!(d.out().is_finite());
        d.set_delay(1e9);
        assert!(d.out().is_finite());
    }
}
