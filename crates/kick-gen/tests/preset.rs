use kick_gen::{DistortionStage, KickParams, load_preset, save_preset};

#[test]
fn preset_roundtrip_keeps_everything() {
    let params = KickParams {
        tail_note: 33.0,
        distortion: vec![
            DistortionStage::SoftClip { drive: 8.0 },
            DistortionStage::Bitcrush { bits: 6.0 },
        ],
        ..KickParams::default()
    };
    let path = std::env::temp_dir().join("hardforge_test_preset.json");

    save_preset(&path, &params).unwrap();
    assert_eq!(load_preset(&path).unwrap(), params);
}

#[test]
fn old_preset_with_missing_fields_still_loads() {
    let path = std::env::temp_dir().join("hardforge_test_old_preset.json");
    std::fs::write(&path, r#"{ "tail_note": 35.0 }"#).unwrap();

    let params = load_preset(&path).unwrap();
    assert_eq!(params.tail_note, 35.0);
    assert_eq!(params.length, KickParams::default().length);
}
