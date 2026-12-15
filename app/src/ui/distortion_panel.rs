//! L'éditeur de la chaîne de distorsion (ajouter, régler, réordonner, retirer).

use eframe::egui;
use kick_gen::DistortionStage;

use super::wheel_slider::WheelSlider;

/// Une modification de la chaîne, appliquée après la boucle d'affichage.
///
/// On ne peut pas modifier un `Vec` pendant qu'on le parcourt (le borrow
/// checker l'interdit) : on note l'action, puis on l'applique après.
enum Action {
    /// Monter l'étage à cet index d'un cran
    MoveUp(usize),
    /// Descendre l'étage à cet index d'un cran
    MoveDown(usize),
    /// Retirer l'étage à cet index
    Remove(usize),
}

/// Éditeur de la chaîne de distorsion. Renvoie `true` si la chaîne a changé.
pub fn show(ui: &mut egui::Ui, chain: &mut Vec<DistortionStage>) -> bool {
    let mut changed = false;
    let mut action = None;
    let len = chain.len();

    for (i, stage) in chain.iter_mut().enumerate() {
        ui.horizontal(|ui| {
            ui.label(format!("{}.", i + 1));
            changed |= stage_editor(ui, stage);

            if ui
                .add_enabled(i > 0, egui::Button::new("↑").small())
                .clicked()
            {
                action = Some(Action::MoveUp(i));
            }
            if ui
                .add_enabled(i + 1 < len, egui::Button::new("↓").small())
                .clicked()
            {
                action = Some(Action::MoveDown(i));
            }
            if ui.add(egui::Button::new("✖").small()).clicked() {
                action = Some(Action::Remove(i));
            }
        });
    }

    if let Some(action) = action {
        match action {
            Action::MoveUp(i) => chain.swap(i, i - 1),
            Action::MoveDown(i) => chain.swap(i, i + 1),
            Action::Remove(i) => {
                chain.remove(i);
            }
        }
        changed = true;
    }

    ui.horizontal(|ui| {
        ui.label("Ajouter :");
        if ui.button("Soft clip").clicked() {
            chain.push(DistortionStage::SoftClip { drive: 4.0 });
            changed = true;
        }
        if ui.button("Hard clip").clicked() {
            chain.push(DistortionStage::HardClip { drive: 2.0 });
            changed = true;
        }
        if ui.button("Bitcrush").clicked() {
            chain.push(DistortionStage::Bitcrush { bits: 8.0 });
            changed = true;
        }
    });

    changed
}

/// Le nom et le slider d'un étage. Renvoie `true` si le réglage a changé.
fn stage_editor(ui: &mut egui::Ui, stage: &mut DistortionStage) -> bool {
    match stage {
        DistortionStage::SoftClip { drive } => {
            ui.label("Soft clip");
            WheelSlider::new("drive", 1.0..=30.0)
                .logarithmic()
                .show(ui, drive)
        }
        DistortionStage::HardClip { drive } => {
            ui.label("Hard clip");
            WheelSlider::new("drive", 1.0..=10.0)
                .logarithmic()
                .show(ui, drive)
        }
        DistortionStage::Bitcrush { bits } => {
            ui.label("Bitcrush");
            WheelSlider::new("bits", 2.0..=16.0).show(ui, bits)
        }
    }
}
