use eframe::egui;

/// Ce que l'utilisateur a demandé dans la barre de fichiers.
pub enum FileAction {
    ExportWav,
    SavePreset,
    LoadPreset,
}

/// Affiche les boutons de fichiers. Renvoie l'action cliquée, s'il y en a une.
///
/// L'interface ne fait rien elle-même : c'est `app.rs` qui ouvre les fenêtres
/// de fichier et appelle kick-gen.
pub fn show(ui: &mut egui::Ui) -> Option<FileAction> {
    let mut action = None;
    ui.horizontal(|ui| {
        if ui.button("💾 Exporter WAV").clicked() {
            action = Some(FileAction::ExportWav);
        }
        if ui.button("Sauver preset").clicked() {
            action = Some(FileAction::SavePreset);
        }
        if ui.button("Charger preset").clicked() {
            action = Some(FileAction::LoadPreset);
        }
    });
    action
}
