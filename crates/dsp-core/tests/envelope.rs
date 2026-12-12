use dsp_core::{exp_decay, fade_out};

#[test]
fn exp_decay_starts_at_one() {
    assert_eq!(exp_decay(0.0, 0.1), 1.0);
}

#[test]
fn exp_decay_at_tau_is_about_37_percent() {
    assert!((exp_decay(0.1, 0.1) - (-1.0_f32).exp()).abs() < 1e-6);
}

#[test]
fn fade_out_keeps_start_and_ends_at_zero() {
    let mut buf = vec![1.0; 10];
    fade_out(&mut buf, 4);
    assert_eq!(buf[..6], [1.0; 6]);
    assert_eq!(buf[9], 0.0);
}

#[test]
fn fade_out_longer_than_buffer_does_not_panic() {
    let mut buf = vec![1.0; 3];
    fade_out(&mut buf, 100);
    assert_eq!(buf[2], 0.0);
}
