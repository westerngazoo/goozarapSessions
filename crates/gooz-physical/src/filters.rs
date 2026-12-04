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

/// Two-tap average `H(z) = g (1 + z⁻¹) / 2`: a bore's damping at the bell
/// (after STK `Clarinet`). Its phase delay is exactly half a sample.
#[derive(Debug, Clone)]
pub(crate) struct Average {
    g: f64,
    x1: f64,
}

impl Average {
    pub(crate) fn new(g: f64) -> Average {
        Average { g, x1: 0.0 }
    }

    pub(crate) fn process(&mut self, x: f64) -> f64 {
        let y = 0.5 * self.g * (x + self.x1);
        self.x1 = x;
        y
    }

    /// Phase delay in samples: ½ at every frequency below Nyquist.
    pub(crate) fn phase_delay(&self) -> f64 {
        0.5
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
