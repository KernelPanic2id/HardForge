use dsp_core::{bitcrush, hard_clip, soft_clip};

#[test]
fn soft_clip_never_exceeds_one() {
    for x in [-100.0, -1.0, 0.5, 3.0, 100.0] {
        assert!(soft_clip(x, 10.0).abs() <= 1.0);
    }
}

#[test]
fn soft_clip_is_symmetric() {
    assert_eq!(soft_clip(-0.7, 3.0), -soft_clip(0.7, 3.0));
}

#[test]
fn hard_clip_cuts_at_one() {
    assert_eq!(hard_clip(0.8, 2.0), 1.0);
    assert_eq!(hard_clip(-0.8, 2.0), -1.0);
    assert_eq!(hard_clip(0.2, 2.0), 0.4);
}

#[test]
fn bitcrush_snaps_to_steps() {
    // 2 bits -> paliers de 0.5
    assert_eq!(bitcrush(0.3, 2.0), 0.5);
    assert_eq!(bitcrush(0.1, 2.0), 0.0);
}
