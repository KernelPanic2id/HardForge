//! # analyzer
//!
//! L'assistant de mastering de HardForge : il charge un morceau, le mesure,
//! et le compare à une référence pour dire ce qui ne va pas.
//!
//! - **Chargement** : [`load_track`] → [`AudioTrack`] (WAV, MP3, FLAC, OGG, M4A)
//! - **Mesures** : [`measure_loudness`] → [`Loudness`] (LUFS, true peak, LRA)
//! - **Comparaison** : [`compare_loudness`] → liste d'[`Advice`] en français
//!
//! Il n'y a pas de cible codée en dur : la cible, c'est toujours la référence.
//! Seule exception, la limite de crête [`TRUE_PEAK_LIMIT_DB`], qui vient
//! des plateformes de streaming.

#![warn(missing_docs)]

mod compare;
mod loader;
mod loudness;
mod track;

pub use compare::{Advice, Severity, TRUE_PEAK_LIMIT_DB, compare_loudness};
pub use loader::{LoadError, load_track};
pub use loudness::{Loudness, measure_loudness};
pub use track::AudioTrack;
