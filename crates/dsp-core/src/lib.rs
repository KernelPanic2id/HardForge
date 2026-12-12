mod distortion;
mod envelope;
mod pitch;

pub use distortion::{bitcrush, hard_clip, soft_clip};
pub use envelope::{exp_decay, fade_out};
pub use pitch::{midi_to_hz, note_name};
