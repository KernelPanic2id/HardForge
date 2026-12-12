#[derive(Debug, Clone)]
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

#[derive(Debug, Clone, Copy, PartialEq)]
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
