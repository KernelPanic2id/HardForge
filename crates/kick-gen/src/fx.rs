use dsp_core::{bitcrush, hard_clip, soft_clip};

use crate::params::DistortionStage;

pub fn apply_distortion(buffer: &mut [f32], chain: &[DistortionStage]) {
    for stage in chain {
        for s in buffer.iter_mut() {
            *s = match *stage {
                DistortionStage::SoftClip { drive } => soft_clip(*s, drive),
                DistortionStage::HardClip { drive } => hard_clip(*s, drive),
                DistortionStage::Bitcrush { bits } => bitcrush(*s, bits),
            }
        }
    }
}
