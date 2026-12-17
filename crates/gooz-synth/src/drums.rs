//! One-shot drum voices for the beat builder (R-0009).

/// Which synthesized drum voice to play.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrumKind {
    /// Low 808-style kick.
    Kick,
    /// Noise + body snare.
    Snare,
    /// Short noise hi-hat.
    HiHat,
}

const KICK_SEED: u64 = 0xA5A5_A5A5_A5A5_A5A5;
const SNARE_SEED: u64 = 0x5A5A_5A5A_5A5A_5A5A;
const HAT_SEED: u64 = 0xDEAD_BEEF_CAFE_BABE;

/// One drum hit on its own: the kit's one-shot exactly as [`render_beat`]
/// places it, unscaled — a kick of 0.20 s, a snare of 0.15 s, a hi-hat of
/// 0.05 s, each starting at full level (`|x| ≤ 1`) and decaying. Lets a caller
/// place hits anywhere (swung, laid back), where `render_beat` renders only
/// whole bars on the straight grid. Realizes R-0057 / SPEC-0057 §2.6.
///
/// Deterministic (each voice has a fixed seed). A zero `sample_rate` gives an
/// empty buffer.
///
/// [`render_beat`]: crate::render_beat
///
/// ```
/// use gooz_synth::{DrumKind, render_hit};
///
/// let kick = render_hit(DrumKind::Kick, 48_000);
/// assert_eq!(kick.len(), 9_600); // 0.20 s
/// assert!(kick.iter().all(|s| s.abs() <= 1.0));
/// assert!(render_hit(DrumKind::HiHat, 0).is_empty());
/// ```
pub fn render_hit(kind: DrumKind, sample_rate: u32) -> Vec<f32> {
    if sample_rate == 0 {
        return Vec::new();
    }
    match kind {
        DrumKind::Kick => synthesize_kick(sample_rate, KICK_SEED),
        DrumKind::Snare => synthesize_snare(sample_rate, SNARE_SEED),
        DrumKind::HiHat => synthesize_hat(sample_rate, HAT_SEED),
    }
}

/// Renders a single drum hit into `out` starting at `offset`.
pub(crate) fn mix_hit(
    kind: DrumKind,
    sample_rate: u32,
    level: f32,
    out: &mut [f32],
    offset: usize,
) {
    if sample_rate == 0 || level <= 0.0 {
        return;
    }
    let hit = render_hit(kind, sample_rate);
    let gain = level.clamp(0.0, 1.0);
    let end = offset.saturating_add(hit.len()).min(out.len());
    for (dst, &sample) in out[offset..end].iter_mut().zip(&hit[..end - offset]) {
        *dst += sample * gain;
    }
}

/// The kick's voice as numbers, so the soft kick is a parameter of the same
/// synthesis and not a filter after it (SPEC-0070 §2).
#[derive(Clone, Copy)]
struct KickVoice {
    /// Linear fade-in, s: 0 is the hard attack.
    attack_secs: f64,
    /// Start of the pitch sweep above the 45 Hz body, Hz: the beater's click.
    sweep_hz: f64,
    /// Overall level.
    gain: f32,
}

const KICK_NORMAL: KickVoice = KickVoice {
    attack_secs: 0.0,
    sweep_hz: 150.0,
    gain: 1.0,
};

/// The normal kick's body and pitch drop (the round thump Akademos' loop is
/// built on), with the fade-in taking the edge off and 60 % of the level. A
/// lower sweep start was tried first and sounded like a dry «tock».
const KICK_SOFT: KickVoice = KickVoice {
    attack_secs: 0.010,
    sweep_hz: 150.0,
    gain: 0.6,
};

/// The rounded kick of the study loop's `Soft` level: a slower attack, at most 60 % of [`render_hit`]'s kick peak. Deterministic.
pub(crate) fn render_soft_kick(sample_rate: u32) -> Vec<f32> {
    if sample_rate == 0 {
        return Vec::new();
    }
    kick(sample_rate, KICK_SOFT)
}

fn synthesize_kick(sample_rate: u32, seed: u64) -> Vec<f32> {
    let _ = seed;
    kick(sample_rate, KICK_NORMAL)
}

fn kick(sample_rate: u32, voice: KickVoice) -> Vec<f32> {
    let len = (0.20 * f64::from(sample_rate)).round() as usize;
    let mut out = Vec::with_capacity(len);
    let mut phase = 0.0f64;
    for i in 0..len {
        let t = i as f64 / f64::from(sample_rate);
        let freq = voice.sweep_hz * (-t * 12.0).exp() + 45.0;
        phase += std::f64::consts::TAU * freq / f64::from(sample_rate);
        let mut env = (-t * 10.0).exp() as f32;
        if voice.attack_secs > 0.0 {
            env *= (t / voice.attack_secs).min(1.0) as f32;
        }
        out.push(phase.sin() as f32 * env * voice.gain);
    }
    out
}

fn synthesize_snare(sample_rate: u32, seed: u64) -> Vec<f32> {
    let len = (0.15 * f64::from(sample_rate)).round() as usize;
    let mut state = seed;
    let mut out = Vec::with_capacity(len);
    for i in 0..len {
        let t = i as f64 / f64::from(sample_rate);
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let noise = ((state >> 40) as f32 / (1u64 << 24) as f32) * 2.0 - 1.0;
        let body = (std::f64::consts::TAU * 180.0 * t).sin() as f32;
        let env = (-t * 18.0).exp() as f32;
        out.push((0.7 * noise + 0.3 * body) * env);
    }
    out
}

fn synthesize_hat(sample_rate: u32, seed: u64) -> Vec<f32> {
    let len = (0.05 * f64::from(sample_rate)).round().max(1.0) as usize;
    let mut state = seed;
    let mut out = Vec::with_capacity(len);
    for i in 0..len {
        let t = i as f64 / f64::from(sample_rate);
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let noise = ((state >> 40) as f32 / (1u64 << 24) as f32) * 2.0 - 1.0;
        let env = (-t * 40.0).exp() as f32;
        // High-frequency emphasis via alternating sign.
        let accent = if i % 2 == 0 { 1.0 } else { -1.0 };
        out.push(noise * accent * env);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn peak(v: &[f32]) -> f32 {
        v.iter().fold(0.0, |m, x| m.max(x.abs()))
    }

    #[test]
    fn soft_kick_is_at_most_sixty_percent_of_the_normal_peak() {
        let rate = 22_050;
        assert!(peak(&render_soft_kick(rate)) <= 0.6 * peak(&render_hit(DrumKind::Kick, rate)));
    }

    #[test]
    fn soft_kick_attack_is_at_least_eight_milliseconds() {
        let rate = 48_000;
        let hit = render_soft_kick(rate);
        let top = peak(&hit);
        // First sample at 90 % of the peak.
        let at = hit
            .iter()
            .position(|x| x.abs() >= 0.9 * top)
            .expect("has a peak");
        assert!(at as f64 / f64::from(rate) >= 0.008, "attack {at} samples");
        // The normal kick reaches full level within a millisecond.
        let hard = render_hit(DrumKind::Kick, rate);
        assert!(
            hard.iter()
                .take(rate as usize / 1000)
                .any(|x| x.abs() > 0.5)
        );
    }

    #[test]
    fn soft_kick_rejects_a_zero_rate_with_silence() {
        assert!(render_soft_kick(0).is_empty());
    }
}
