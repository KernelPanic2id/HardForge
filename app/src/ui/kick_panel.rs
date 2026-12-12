use dsp_core::note_name;
use eframe::egui;
use kick_gen::KickParams;

/// Affiche les réglages du kick. Renvoie `true` si un réglage a changé.
pub fn show(ui: &mut egui::Ui, p: &mut KickParams) -> bool {
    let mut changed = false;

    // `|=` et pas `||` : `||` court-circuiterait et les sliders suivants
    // ne seraient plus dessinés dès qu'un slider a changé.
    changed |= ui
        .add(
            egui::Slider::new(&mut p.start_hz, 50.0..=2000.0)
                .logarithmic(true)
                .suffix(" Hz")
                .text("Punch (départ)"),
        )
        .changed();

    changed |= ui
        .add(
            egui::Slider::new(&mut p.tail_note, 24.0..=48.0)
                .step_by(1.0)
                .custom_formatter(|v, _| note_name(v as f32))
                .text("Note de la queue"),
        )
        .changed();

    changed |= ui
        .add(
            egui::Slider::new(&mut p.pitch_decay, 0.005..=0.2)
                .logarithmic(true)
                .suffix(" s")
                .text("Descente hauteur"),
        )
        .changed();

    changed |= ui
        .add(
            egui::Slider::new(&mut p.amp_decay, 0.05..=2.0)
                .logarithmic(true)
                .suffix(" s")
                .text("Descente volume"),
        )
        .changed();

    changed |= ui
        .add(
            egui::Slider::new(&mut p.length, 0.1..=2.0)
                .suffix(" s")
                .text("Durée"),
        )
        .changed();

    changed
}
