//! The output stage: a soft clip that guarantees `|y| < 1` (SPEC-0054 §Output, INV-4).

/// Identity up to 0.8; above it, `sign(x) · (0.8 + 0.199 · tanh((|x| − 0.8) / 0.199))`,
/// which never exceeds 0.999 (in `f64`, `tanh` saturates to exactly 1, so the
/// ceiling must sit below 1 by construction). Normal playing stays below the knee.
pub(crate) fn soft_clip(x: f64) -> f64 {
    let m = x.abs();
    if m <= 0.8 {
        x
    } else {
        x.signum() * (0.8 + 0.199 * ((m - 0.8) / 0.199).tanh())
    }
}

/// Below this level a resting voice is considered silent (≈ −180 dBFS).
const GATE_LEVEL: f64 = 1e-9;
/// Consecutive quiet samples (with no effort) before the gate closes.
const GATE_SAMPLES: u32 = 4096;

/// Ring-out gate: once a voice has had no bow or breath and stayed below
/// [`GATE_LEVEL`] for [`GATE_SAMPLES`] samples, it outputs exact zeros until
/// the player touches it again. Without it a live voice would emit an
/// exponentially decaying tail of tiny values for minutes (R-0055 AC4).
#[derive(Debug, Clone, Default)]
pub(crate) struct Gate {
    quiet: u32,
}

impl Gate {
    pub(crate) fn process(&mut self, y: f64, effort: f64) -> f64 {
        if effort > 0.0 || y.abs() >= GATE_LEVEL {
            self.quiet = 0;
            return y;
        }
        self.quiet = self.quiet.saturating_add(1);
        if self.quiet >= GATE_SAMPLES { 0.0 } else { y }
    }
}

#[cfg(test)]
mod tests {
    use super::soft_clip;

    #[test]
    fn identity_below_the_knee_and_bounded_above() {
        assert_eq!(soft_clip(0.5), 0.5);
        assert_eq!(soft_clip(-0.8), -0.8);
        for x in [0.81, 1.0, 3.0, 1e6, -1e6] {
            let y = soft_clip(x);
            assert!(y.abs() < 1.0 && y.signum() == x.signum(), "{x} → {y}");
        }
    }
}
