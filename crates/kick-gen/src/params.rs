use serde::{Deserialize, Serialize};

/// Les réglages d'un kick. Sauvegardables en preset JSON.
///
/// `#[serde(default)]` : un champ absent du fichier prend sa valeur par défaut,
/// donc les anciens presets restent lisibles quand on ajoute un réglage.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct KickParams {
    /// Hauteur  au debut en Hz (le punch)
    pub start_hz: f32,

    ///Note Midi de la queu (tail) (30.0 = F#1)
    pub tail_note: f32,

    ///Constante de temps de la descente de hauteur, en secondes
    pub pitch_decay: f32,

    ///Constante de temps de la descente de volume, en secondes
    pub amp_decay: f32,

    ///Durée total en secondes
    pub length: f32,

    pub distortion: Vec<DistortionStage>,
}

/// Un étage de distorsion. En JSON : `{ "type": "SoftClip", "drive": 6.0 }`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum DistortionStage {
    SoftClip { drive: f32 },
    HardClip { drive: f32 },
    Bitcrush { bits: f32 },
}

impl Default for KickParams {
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
