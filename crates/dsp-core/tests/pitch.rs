use dsp_core::{midi_to_hz, note_name};
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a4_is_440() {
        assert!((midi_to_hz(69.0) - 440.0).abs() < 1e-3);
    }

    #[test]
    fn octave_doubles() {
        assert!((midi_to_hz(81.0) - 880.0).abs() < 1e-3);
    }
}

#[test]
fn note_names() {
    assert_eq!(note_name(69.0), "A4");
    assert_eq!(note_name(60.0), "C4");
    assert_eq!(note_name(30.0), "F#1");
}

#[test]
fn note_name_rounds_to_nearest() {
    assert_eq!(note_name(29.6), "F#1");
}

#[test]
fn note_name_handles_lowest_octave() {
    assert_eq!(note_name(0.0), "C-1");
}