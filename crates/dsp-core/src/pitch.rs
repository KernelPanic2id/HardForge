///Convert Midi note to frequencies (Hz)
pub fn midi_to_hz(note: f32) -> f32 {
    440.0 * 2f32.powf((note - 69.0) / 12.0)
}

const NOTE_NAMES: [&str; 12] = [
    "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
];

/// Nom de la note MIDI la plus proche, ex. 30.0 -> "F#1", 69.0 -> "A4".
pub fn note_name(note: f32) -> String {
    let n = note.round() as i32;
    let name = NOTE_NAMES[n.rem_euclid(12) as usize];
    let octave = n.div_euclid(12) - 1;
    format!("{name}{octave}")
}