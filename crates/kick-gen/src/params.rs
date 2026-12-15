//! Le modèle : les réglages d'un kick, sans aucune logique.

use serde::{Deserialize, Serialize};

/// Les réglages d'un kick. Sauvegardables en preset JSON.
///
/// `#[serde(default)]` : un champ absent du fichier prend sa valeur par défaut,
/// donc les anciens presets restent lisibles quand on ajoute un réglage.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct KickParams {
    /// Hauteur au tout début, en Hz (le punch)
    pub start_hz: f32,

    /// Note MIDI de la queue (30.0 = F#1)
    pub tail_note: f32,

    /// Constante de temps de la descente de hauteur, en secondes
    pub pitch_decay: f32,

    /// Constante de temps de la descente de volume, en secondes
    pub amp_decay: f32,

    /// Durée totale, en secondes
    pub length: f32,

    /// Chaîne de distorsion, appliquée dans l'ordre
    pub distortion: Vec<DistortionStage>,
}

/// Un étage de distorsion et ses réglages.
///
/// En JSON : `{ "type": "SoftClip", "drive": 6.0 }`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum DistortionStage {
    /// Saturation douce, voir [`dsp_core::soft_clip`]
    SoftClip {
        /// Gain avant saturation (1.0 = léger, 30.0 = presque carré)
        drive: f32,
    },
    /// Écrêtage dur, voir [`dsp_core::hard_clip`]
    HardClip {
        /// Gain avant écrêtage
        drive: f32,
    },
    /// Réduction de résolution, voir [`dsp_core::bitcrush`]
    Bitcrush {
        /// Nombre de bits (16 = propre, 3 = très crade)
        bits: f32,
    },
}

impl Default for KickParams {
    /// Un kick propre (sans distorsion), queue en F#1.
    fn default() -> Self {
        Self {
            start_hz: 300.0,
            tail_note: 30.0,
            pitch_decay: 0.03,
            amp_decay: 0.25,
            length: 0.5,
            distortion: Vec::new(),
        }
    }
}
