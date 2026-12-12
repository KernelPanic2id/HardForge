use kick_gen::{DistortionStage, KickParams, render};
const SR: f32 = 48_000.0;

#[test]
fn length_matches_params() {
    let kick = render(&KickParams::default(), SR);
    assert_eq!(kick.len(), 24_000); // 0.5 s à 48 kHz
}

#[test]
fn stays_in_range() {
    let kick = render(&KickParams::default(), SR);
    assert!(kick.iter().all(|s| s.abs() <= 1.0));
}

#[test]
fn ends_silent() {
    let kick = render(&KickParams::default(), SR);
    assert_eq!(*kick.last().unwrap(), 0.0);
}

/// Énergie moyenne (RMS) d'un morceau de signal.
fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|s| s * s).sum::<f32>() / x.len() as f32).sqrt()
}

fn distorted_params() -> KickParams {
    KickParams {
        distortion: vec![
            DistortionStage::SoftClip { drive: 6.0 },
            DistortionStage::HardClip { drive: 1.5 },
        ],
        ..KickParams::default()
    }
}

#[test]
fn distorted_kick_stays_in_range() {
    let kick = render(&distorted_params(), SR);
    assert!(kick.iter().all(|s| s.abs() <= 1.0));
}

#[test]
fn distortion_makes_tail_louder() {
    let clean = render(&KickParams::default(), SR);
    let dirty = render(&distorted_params(), SR);
    let half = clean.len() / 2;
    assert!(rms(&dirty[half..]) > rms(&clean[half..]) * 2.0);
}
