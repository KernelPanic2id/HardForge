//! Analyse de masters et comparaison aux références.

mod compare;
mod loader;
mod loudness;
mod track;

pub use compare::{Advice, Severity, TRUE_PEAK_LIMIT_DB, compare_loudness};
pub use loader::{LoadError, load_track};
pub use loudness::{Loudness, measure_loudness};
pub use track::AudioTrack;
