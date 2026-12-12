use kick_gen::{KickParams, render};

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