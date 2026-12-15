use std::path::PathBuf;

use analyzer::{LoadError, load_track};

/// Écrit un WAV flottant dans le dossier temporaire et renvoie son chemin.
fn write_test_wav(name: &str, channels: u16, frames: &[[f32; 2]]) -> PathBuf {
    let path = std::env::temp_dir().join(name);
    let spec = hound::WavSpec {
        channels,
        sample_rate: 44_100,
        bits_per_sample: 32,
        sample_format: hound::SampleFormat::Float,
    };
    let mut writer = hound::WavWriter::create(&path, spec).unwrap();
    for frame in frames {
        for &s in &frame[..channels as usize] {
            writer.write_sample(s).unwrap();
        }
    }
    writer.finalize().unwrap();
    path
}

#[test]
fn loads_stereo_wav() {
    let path = write_test_wav("hardforge_stereo.wav", 2, &[[0.5, -0.5]; 1000]);

    let track = load_track(&path).unwrap();

    assert_eq!(track.sample_rate, 44_100.0);
    assert_eq!(track.left.len(), 1000);
    assert_eq!(track.left[10], 0.5);
    assert_eq!(track.right[10], -0.5);
}

#[test]
fn mono_wav_is_duplicated_on_both_channels() {
    let path = write_test_wav("hardforge_mono.wav", 1, &[[0.25, 0.0]; 500]);

    let track = load_track(&path).unwrap();

    assert_eq!(track.left, track.right);
    assert_eq!(track.right[0], 0.25);
}

#[test]
fn missing_file_gives_io_error() {
    let result = load_track(std::path::Path::new("n_existe_pas.wav"));
    assert!(matches!(result, Err(LoadError::Io(_))));
}
