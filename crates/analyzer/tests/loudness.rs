use std::f32::consts::TAU;

use analyzer::{AudioTrack, measure_loudness};

const SR: f32 = 48_000.0;

/// Une sinusoïde stéréo de 997 Hz, crête à `peak_db` dB, pendant `secs` secondes.
/// D'après la norme, à -23 dB de crête elle doit mesurer exactement -23 LUFS.
fn sine(peak_db: f32, secs: f32) -> AudioTrack {
    let amp = 10f32.powf(peak_db / 20.0);
    let n = (secs * SR) as usize;
    let wave: Vec<f32> = (0..n)
        .map(|i| amp * (TAU * 997.0 * i as f32 / SR).sin())
        .collect();
    AudioTrack {
        sample_rate: SR,
        left: wave.clone(),
        right: wave,
    }
}

#[test]
fn calibration_sine_reads_minus_23_lufs() {
    let l = measure_loudness(&sine(-23.0, 10.0)).unwrap();
    assert!((l.integrated_lufs - -23.0).abs() < 0.2, "{l:?}");
    assert!((l.max_short_term_lufs - -23.0).abs() < 0.2, "{l:?}");
}

#[test]
fn true_peak_matches_sine_peak() {
    let l = measure_loudness(&sine(-6.0, 5.0)).unwrap();
    assert!((l.true_peak_db - -6.0).abs() < 0.2, "{l:?}");
}

#[test]
fn six_db_louder_reads_six_lu_more() {
    let quiet = measure_loudness(&sine(-20.0, 5.0)).unwrap();
    let loud = measure_loudness(&sine(-14.0, 5.0)).unwrap();
    let diff = loud.integrated_lufs - quiet.integrated_lufs;
    assert!((diff - 6.0).abs() < 0.1, "diff = {diff}");
}
