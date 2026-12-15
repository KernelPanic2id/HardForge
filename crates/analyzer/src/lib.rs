//! Analyse de masters et comparaison aux références.

mod loader;
mod track;

pub use loader::{LoadError, load_track};
pub use track::AudioTrack;
