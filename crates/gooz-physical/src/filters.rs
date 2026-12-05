//! Loop loss filters and their phase delay (SPEC-0054 §Loss filter).
//!
//! A waveguide loop's pitch is set by its total phase delay. The loss filter
//! adds its own, so the delay lines are tuned to the period *minus* the
//! filter's phase delay at the note's frequency; otherwise every note would
//! be flat by a pitch-dependent amount.

/// One-pole low-pass `H(z) = g (1 − a) / (1 − a z⁻¹)`: a string's
/// frequency-dependent damping. `0 ≤ a < 1`, `0 < g < 1`.
#[derive(Debug, Clone)]
pub(crate) struct OnePole {
    a: f64,
    b: f64,
    y1: f64,
}

impl OnePole {
    pub(crate) fn new(a: f64, g: f64) -> OnePole {
        OnePole {
            a,
            b: g * (1.0 - a),
            y1: 0.0,
        }
    }

    /// Changes the pole and gain (for a cut-off that follows the pitch).
    pub(crate) fn set(&mut self, a: f64, g: f64) {
        self.a = a;
        self.b = g * (1.0 - a);
    }

    /// Magnitude of `(1 − a) / (1 − a e^(−jω))` at `omega`, without the gain.
    pub(crate) fn unit_gain(&self, omega: f64) -> f64 {
        (1.0 - self.a) / (1.0 - 2.0 * self.a * omega.cos() + self.a * self.a).sqrt()
    }

    pub(crate) fn process(&mut self, x: f64) -> f64 {
        self.y1 = self.b * x + self.a * self.y1;
        self.y1
    }

    /// Phase delay in samples at `omega` rad/sample:
    /// `τ(ω) = atan2(a sin ω, 1 − a cos ω) / ω`.
    pub(crate) fn phase_delay(&self, omega: f64) -> f64 {
        (self.a * omega.sin()).atan2(1.0 - self.a * omega.cos()) / omega
    }
}

/// Symmetric three-tap FIR `H(z) = g (b + (1 − 2b) z⁻¹ + b z⁻²)`: linear
/// phase, so its delay is exactly one sample at every frequency. A string loop
/// built on it stays harmonic: a dispersive (one-pole) loss lets the upper
/// partials circulate faster, and the self-sustained bowed oscillation, which
/// locks every partial to one period, then runs sharp — measured at +14 cents
/// at 1.3 kHz with STK's one-pole. `0 ≤ b ≤ 0.25` keeps `|H|` monotonic.
#[derive(Debug, Clone)]
pub(crate) struct LinearPhase3 {
    b: f64,
    g: f64,
    x1: f64,
    x2: f64,
}

impl LinearPhase3 {
    pub(crate) fn new(b: f64, g: f64) -> LinearPhase3 {
        LinearPhase3 {
            b,
            g,
            x1: 0.0,
            x2: 0.0,
        }
    }

    /// Changes the spread `b` (clamped to `[0, 0.25]`); the delay stays one sample.
    pub(crate) fn set_b(&mut self, b: f64) {
        self.b = b.clamp(0.0, 0.25);
    }

    pub(crate) fn process(&mut self, x: f64) -> f64 {
        let y = self.g * (self.b * (x + self.x2) + (1.0 - 2.0 * self.b) * self.x1);
        self.x2 = self.x1;
        self.x1 = x;
        y
    }

    /// Phase delay in samples: exactly 1 at every frequency.
    pub(crate) fn phase_delay(&self) -> f64 {
        1.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The closed-form phase delay matches the delay a slow sine actually sees.
    #[test]
    fn one_pole_phase_delay_matches_a_measured_sine() {
        let (a, sr, f) = (0.6, 48_000.0, 440.0);
        let omega = std::f64::consts::TAU * f / sr;
        let mut lp = OnePole::new(a, 1.0);
        let (mut prev_x, mut prev_y) = (0.0, 0.0);
        let (mut cross_x, mut cross_y) = (None, None);
        for n in 0..48_000 {
            let x = (omega * n as f64).sin();
            let y = lp.process(x);
            if n > 24_000 {
                if cross_x.is_none() && prev_x < 0.0 && x >= 0.0 {
                    cross_x = Some(n as f64 - x / (x - prev_x));
                }
                if cross_x.is_some() && cross_y.is_none() && prev_y < 0.0 && y >= 0.0 {
                    cross_y = Some(n as f64 - y / (y - prev_y));
                }
            }
            prev_x = x;
            prev_y = y;
        }
        let measured = cross_y.unwrap_or(0.0) - cross_x.unwrap_or(0.0);
        assert!(
            (measured - lp.phase_delay(omega)).abs() < 0.01,
            "measured {measured}"
        );
    }
}
