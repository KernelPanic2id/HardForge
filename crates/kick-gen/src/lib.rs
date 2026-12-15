//! # kick-gen
//!
//! Le générateur de kicks hard dance de HardForge.
//!
//! Un kick, c'est une sinusoïde dont la hauteur et le volume chutent très vite
//! (le punch), suivie d'une queue accordée sur une note, puis d'une chaîne de
//! distorsion qui écrase la queue et lui donne son caractère hardstyle ou rawstyle.
//!
//! - **Réglages** : [`KickParams`], [`DistortionStage`]
//! - **Synthèse** : [`render`], [`apply_distortion`]
//! - **Fichiers** : [`write_wav`] pour l'export vers FL Studio,
//!   [`save_preset`] / [`load_preset`] pour les presets JSON
//!
//! ```
//! use kick_gen::{DistortionStage, KickParams, render};
//!
//! let params = KickParams {
//!     distortion: vec![DistortionStage::SoftClip { drive: 6.0 }],
//!     ..KickParams::default()
//! };
//! let kick = render(&params, 48_000.0);
//! assert_eq!(kick.len(), 24_000); // 0.5 s à 48 kHz
//! ```

#![warn(missing_docs)]

mod export;
mod fx;
mod params;
mod preset;
mod synth;

pub use export::write_wav;
pub use fx::apply_distortion;
pub use params::{DistortionStage, KickParams};
pub use preset::{load_preset, save_preset};
pub use synth::render;
