//! Les effets appliqués au kick après la synthèse.

use dsp_core::{bitcrush, hard_clip, soft_clip};

use crate::params::DistortionStage;

/// Applique la chaîne de distorsion à tout le buffer, étage par étage, dans l'ordre.
///
/// L'ordre compte : un soft clip suivi d'un hard clip ne sonne pas comme l'inverse.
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
