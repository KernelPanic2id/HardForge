//! Tests de la logique de molette de [`super::WheelSlider`].

use super::*;

#[test]
fn linear_notch_moves_two_percent() {
    let s = WheelSlider::new("x", 0.0..=10.0);
    assert!((s.wheel_step(5.0, 1.0) - 5.2).abs() < 1e-5);
}

#[test]
fn wheel_never_leaves_range() {
    let s = WheelSlider::new("x", 0.0..=10.0);
    assert_eq!(s.wheel_step(9.9, 10.0), 10.0);
    assert_eq!(s.wheel_step(0.1, -10.0), 0.0);
}

#[test]
fn log_notch_is_same_ratio_everywhere() {
    let s = WheelSlider::new("x", 10.0..=1000.0).logarithmic();
    let low = s.wheel_step(20.0, 1.0) / 20.0;
    let high = s.wheel_step(500.0, 1.0) / 500.0;
    assert!((low - high).abs() < 1e-4);
}

#[test]
fn stepped_notch_moves_exactly_one_step() {
    let s = WheelSlider::new("note", 24.0..=48.0).step(1.0);
    assert_eq!(s.wheel_step(30.0, 1.0), 31.0);
    assert_eq!(s.wheel_step(30.0, -0.3), 29.0);
}
