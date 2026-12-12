use kick_gen::{KickParams, render, write_wav};

#[test]
fn wav_has_same_length_and_rate() {
    let kick = render(&KickParams::default(), 48_000.0);
    let path = std::env::temp_dir().join("hardforge_test_export.wav");

    write_wav(&path, &kick, 48_000.0).unwrap();

    let reader = hound::WavReader::open(&path).unwrap();
    assert_eq!(reader.spec().sample_rate, 48_000);
    assert_eq!(reader.spec().channels, 1);
    assert_eq!(reader.len() as usize, kick.len());
}
