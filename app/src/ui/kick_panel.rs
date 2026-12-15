//! Les réglages principaux du kick (punch, note, enveloppes, durée).

use dsp_core::note_name;
use eframe::egui;
use kick_gen::KickParams;

use super::wheel_slider::WheelSlider;

/// Affiche les réglages du kick. Renvoie `true` si un réglage a changé.
pub fn show(ui: &mut egui::Ui, p: &mut KickParams) -> bool {
    let mut changed = false;

    // `|=` et pas `||` : `||` court-circuiterait et les sliders suivants
    // ne seraient plus dessinés dès qu'un slider a changé.
    changed |= WheelSlider::new("Punch (départ)", 50.0..=2000.0)
        .logarithmic()
        .suffix(" Hz")
        .show(ui, &mut p.start_hz);

    changed |= WheelSlider::new("Note de la queue", 24.0..=48.0)
        .step(1.0)
        .format(note_name)
        .show(ui, &mut p.tail_note);

    changed |= WheelSlider::new("Descente hauteur", 0.005..=0.2)
        .logarithmic()
        .suffix(" s")
        .show(ui, &mut p.pitch_decay);

    changed |= WheelSlider::new("Descente volume", 0.05..=2.0)
        .logarithmic()
        .suffix(" s")
        .show(ui, &mut p.amp_decay);

    changed |= WheelSlider::new("Durée", 0.1..=2.0)
        .suffix(" s")
        .show(ui, &mut p.length);

    changed
}
