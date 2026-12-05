//! The engine behind the exports: up to sixteen live voices and one output
//! buffer, allocated at setup and never resized (R-0055 AC3).

use gooz_physical::{
    BowedParams, BowedString, Clarinet, ClarinetParams, Flute, FluteParams, Note, PhysicalError,
    Pitch, PluckedParams, PluckedPreset, PluckedString, StringPreset, Voice,
};

/// Most voices an engine holds (R-0056: 16, so harp or guitar arpeggios can ring over each other).
pub const MAX_VOICES: usize = 16;
/// Frames per render call: one Web Audio render quantum.
pub const BLOCK: usize = 128;
/// Notes each live voice can hold queued.
const QUEUE: usize = 64;

/// Error codes returned across the WASM boundary (negative; 0 is success).
pub mod code {
    /// `gp_init` has not been called.
    pub const NOT_INITIALISED: i32 = -1;
    /// `gp_init` was called twice.
    pub const ALREADY_INITIALISED: i32 = -2;
    /// The sample rate was 0 or above 192 kHz.
    pub const INVALID_SAMPLE_RATE: i32 = -3;
    /// No such voice, or the engine already has [`super::MAX_VOICES`].
    pub const NO_SUCH_VOICE: i32 = -4;
    /// The voice kind is not 0–6.
    pub const UNKNOWN_KIND: i32 = -5;
    /// More than [`super::BLOCK`] frames were requested.
    pub const TOO_MANY_FRAMES: i32 = -6;
    /// A note value was NaN or infinite.
    pub const NON_FINITE: i32 = -10;
    /// A pitch outside the instrument's range.
    pub const PITCH_OUT_OF_RANGE: i32 = -11;
    /// A negative start or a non-positive duration.
    pub const BAD_TIMING: i32 = -12;
    /// The note starts before the previous one ends.
    pub const OVERLAP: i32 = -13;
    /// The note starts before the voice's current time.
    pub const LATE: i32 = -14;
    /// The voice's queue is full.
    pub const QUEUE_FULL: i32 = -15;
    /// Dynamics outside `[0, 1]`.
    pub const DYNAMICS: i32 = -16;
    /// A glide that is negative or longer than its note.
    pub const GLIDE: i32 = -17;
    /// Any other rejection (ratio, parameter, length).
    pub const OTHER: i32 = -18;
    /// A glide on an instrument that cannot bend (the harp).
    pub const GLIDE_NOT_SUPPORTED: i32 = -19;
}

/// Maps a typed error onto its code.
pub fn error_code(e: &PhysicalError) -> i32 {
    match e {
        PhysicalError::InvalidSampleRate(_) => code::INVALID_SAMPLE_RATE,
        PhysicalError::NonFinite { .. } => code::NON_FINITE,
        PhysicalError::PitchOutOfRange { .. } => code::PITCH_OUT_OF_RANGE,
        PhysicalError::BadTiming { .. } => code::BAD_TIMING,
        PhysicalError::Overlap { .. } => code::OVERLAP,
        PhysicalError::Late { .. } => code::LATE,
        PhysicalError::QueueFull => code::QUEUE_FULL,
        PhysicalError::DynamicsOutOfRange { .. } => code::DYNAMICS,
        PhysicalError::GlideTooLong { .. } => code::GLIDE,
        PhysicalError::GlideNotSupported { .. } => code::GLIDE_NOT_SUPPORTED,
        _ => code::OTHER,
    }
}

/// One live instrument (boxed: the voices differ a lot in size, and they are built at setup).
enum LiveVoice {
    Bowed(Box<BowedString>),
    Clarinet(Box<Clarinet>),
    Flute(Box<Flute>),
    Plucked(Box<PluckedString>),
}

impl LiveVoice {
    fn schedule(&mut self, note: &Note) -> Result<(), PhysicalError> {
        match self {
            LiveVoice::Bowed(v) => v.schedule(note),
            LiveVoice::Clarinet(v) => v.schedule(note),
            LiveVoice::Flute(v) => v.schedule(note),
            LiveVoice::Plucked(v) => v.schedule(note),
        }
    }

    fn fill(&mut self, out: &mut [f32]) {
        match self {
            LiveVoice::Bowed(v) => v.fill(out),
            LiveVoice::Clarinet(v) => v.fill(out),
            LiveVoice::Flute(v) => v.fill(out),
            LiveVoice::Plucked(v) => v.fill(out),
        };
    }
}

/// The voices and their output buffer.
pub struct Engine {
    sample_rate: u32,
    voices: Vec<LiveVoice>,
    out: Vec<f32>,
    frames: u64,
}

impl Engine {
    /// A new engine at `sample_rate`; validated by the first voice's constructor.
    pub fn new(sample_rate: u32) -> Result<Engine, i32> {
        if sample_rate == 0 || sample_rate > gooz_physical::MAX_SAMPLE_RATE {
            return Err(code::INVALID_SAMPLE_RATE);
        }
        Ok(Engine {
            sample_rate,
            voices: Vec::with_capacity(MAX_VOICES),
            out: vec![0.0; MAX_VOICES * BLOCK],
            frames: 0,
        })
    }

    /// Adds a voice: 0 violin, 1 cello, 2 contrabass, 3 clarinet, 4 flute,
    /// 5 harp, 6 nylon guitar. Returns its index.
    pub fn add_voice(&mut self, kind: u32) -> Result<usize, i32> {
        if self.voices.len() == MAX_VOICES {
            return Err(code::NO_SUCH_VOICE);
        }
        let bowed = |preset| {
            BowedString::live(&BowedParams::new(preset), self.sample_rate, QUEUE)
                .map(|v| LiveVoice::Bowed(Box::new(v)))
        };
        let plucked = |preset| {
            PluckedString::live(&PluckedParams::new(preset), self.sample_rate, QUEUE)
                .map(|v| LiveVoice::Plucked(Box::new(v)))
        };
        let voice = match kind {
            0 => bowed(StringPreset::Violin),
            1 => bowed(StringPreset::Cello),
            2 => bowed(StringPreset::Contrabass),
            3 => Clarinet::live(&ClarinetParams::new(), self.sample_rate, QUEUE)
                .map(|v| LiveVoice::Clarinet(Box::new(v))),
            4 => Flute::live(&FluteParams::new(), self.sample_rate, QUEUE)
                .map(|v| LiveVoice::Flute(Box::new(v))),
            5 => plucked(PluckedPreset::Harp),
            6 => plucked(PluckedPreset::NylonGuitar),
            _ => return Err(code::UNKNOWN_KIND),
        }
        .map_err(|e| error_code(&e))?;
        self.voices.push(voice);
        Ok(self.voices.len() - 1)
    }

    /// Queues a note on `voice`; times in seconds since the engine started.
    pub fn schedule(&mut self, voice: u32, note: &Note) -> Result<(), i32> {
        let v = self
            .voices
            .get_mut(voice as usize)
            .ok_or(code::NO_SUCH_VOICE)?;
        v.schedule(note).map_err(|e| error_code(&e))
    }

    /// Renders `frames ≤ BLOCK` for every voice into its slot of the output buffer.
    pub fn render(&mut self, frames: u32) -> Result<(), i32> {
        let frames = frames as usize;
        if frames > BLOCK {
            return Err(code::TOO_MANY_FRAMES);
        }
        for (i, v) in self.voices.iter_mut().enumerate() {
            v.fill(&mut self.out[i * BLOCK..i * BLOCK + frames]);
        }
        self.frames += frames as u64;
        Ok(())
    }

    /// Start of the output buffer (stable for the engine's life).
    pub fn output_ptr(&self) -> *const f32 {
        self.out.as_ptr()
    }

    /// Copies `voice`'s last block into `dst` (host tests; the browser reads the buffer directly).
    pub fn output(&self, voice: usize, dst: &mut [f32]) -> Result<(), i32> {
        if voice >= self.voices.len() {
            return Err(code::NO_SUCH_VOICE);
        }
        let n = dst.len().min(BLOCK);
        dst[..n].copy_from_slice(&self.out[voice * BLOCK..voice * BLOCK + n]);
        Ok(())
    }

    /// Seconds rendered so far.
    pub fn now(&self) -> f64 {
        self.frames as f64 / f64::from(self.sample_rate)
    }
}

/// Builds the note the exports describe.
pub fn note(hz: f64, start_secs: f64, duration_secs: f64, dynamics: f64, glide_secs: f64) -> Note {
    Note {
        pitch: Pitch::Hz(hz),
        start_secs,
        duration_secs,
        dynamics,
        glide_secs,
    }
}
