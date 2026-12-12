mod fx;
mod params;
mod synth;

pub use fx::apply_distortion;
pub use params::{DistortionStage, KickParams};
pub use synth::render;
