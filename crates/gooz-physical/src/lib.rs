//! Physical-model instruments (R-0054 / SPEC-0054, ADR-004).
//!
//! Instead of drawing a spectrum, these voices simulate the mechanism: a
//! **digital waveguide** (travelling waves in delay lines with lossy
//! reflections) excited by a **nonlinear exciter** where the player touches
//! the instrument — a bow's stick–slip friction on a string, a reed beating
//! on a mouthpiece. The bow or breath supplies only steady effort; pitch and
//! waveform come out of the loop, so legato, glides, vibrato and the way the
//! tone brightens with effort all emerge from the physics.
//!
//! - [`BowedString`] — violin, cello, contrabass ([`StringPreset`]).
//! - [`Clarinet`].
//! - [`Flute`] (R-0056): a jet drive on an open tube.
//! - [`PluckedString`] (R-0056): harp and nylon guitar ([`PluckedPreset`]).
//!
//! Both play a phrase of [`Note`]s through the [`Voice`] trait: offline,
//! deterministic, allocation-free after construction, every sample finite
//! and `|x| < 1`. Pure: depends only on `gooz-ratio` (INV-6).
//!
//! Prior art: McIntyre, Schumacher & Woodhouse, "On the oscillations of
//! musical instruments", JASA 74(5), 1983; J. O. Smith, "Efficient simulation
//! of the reed-bore and bow-string mechanisms", ICMC 1986, and *Physical
//! Audio Signal Processing* (2010); Cook & Scavone's STK (`Bowed`,
//! `Clarinet`), used as a cross-check.

mod body;
mod bowed;
mod clarinet;
mod delay;
mod error;
mod filters;
mod flute;
mod output;
mod phrase;
mod plucked;
mod voice;

pub use bowed::{BowedParams, BowedString, StringPreset};
pub use clarinet::{CLARINET_RANGE, Clarinet, ClarinetParams};
pub use error::{Field, PhysicalError};
pub use flute::{FLUTE_RANGE, Flute, FluteParams};
pub use gooz_ratio::{Ratio, RatioError};
pub use phrase::{MAX_PHRASE_SECS, MAX_QUEUE, MAX_SAMPLE_RATE, Note, Pitch, Vibrato};
pub use plucked::{PluckedParams, PluckedPreset, PluckedString};
pub use voice::Voice;
