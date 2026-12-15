//! L'onglet Kick : le générateur de kicks.

use dsp_core::note_name;
use eframe::egui;
use kick_gen::{DistortionStage, KickParams, load_preset, render, save_preset, write_wav};

use crate::audio::{AudioOutput, TriggeredPlayer};
use crate::ui::file_bar::{self, FileAction};
use crate::ui::{distortion_panel, kick_panel, waveform};

/// Hauteur de la forme d'onde, en points.
const WAVEFORM_HEIGHT: f32 = 140.0;

/// L'onglet Kick : le générateur de kicks et son état.
pub struct KickTab {
    /// Nom de la sortie audio, pour l'affichage
    output_name: String,
    /// Fréquence de la sortie audio : le kick est calculé à cette fréquence
    sample_rate: f32,
    /// Joue le kick sur la sortie audio
    player: TriggeredPlayer,
    /// Les réglages actuels
    params: KickParams,
    /// Le dernier kick calculé (pour l'afficher)
    kick: Vec<f32>,
    /// Dernier message affiché en bas (export réussi, erreur…)
    status: String,
}

impl KickTab {
    /// Crée l'onglet et lance la lecture sur la sortie audio fournie par l'app.
    pub fn new(output: &AudioOutput) -> Self {
        let params = KickParams {
            distortion: vec![
                DistortionStage::SoftClip { drive: 6.0 },
                DistortionStage::HardClip { drive: 1.5 },
            ],
            amp_decay: 0.4,
            ..KickParams::default()
        };
        // Un exemplaire part dans le thread audio, l'autre sert à l'affichage.
        let kick = render(&params, output.sample_rate);
        let player = output.play_triggered(kick.clone());

        Self {
            output_name: output.name.clone(),
            sample_rate: output.sample_rate,
            player,
            params,
            kick,
            status: String::new(),
        }
    }

    /// Dessine l'onglet Kick.
    pub fn show(&mut self, ui: &mut egui::Ui) {
        if ui.input(|i| i.key_pressed(egui::Key::Space)) {
            self.player.trigger();
        }

        ui.label(format!(
            "Sortie : {} ({} Hz)",
            self.output_name, self.sample_rate
        ));
        ui.separator();

        if let Some(action) = file_bar::show(ui) {
            self.handle_file_action(action);
        }
        ui.separator();

        let mut changed = kick_panel::show(ui, &mut self.params);

        ui.separator();
        ui.strong("Distorsion");
        changed |= distortion_panel::show(ui, &mut self.params.distortion);

        // Un seul recalcul par frame, même si plusieurs réglages ont bougé.
        if changed {
            self.rerender();
        }

        ui.separator();
        waveform::show(ui, &self.kick, WAVEFORM_HEIGHT);

        if ui.button("BOUM (Espace)").clicked() {
            self.player.trigger();
        }

        if !self.status.is_empty() {
            ui.label(&self.status);
        }
    }

    /// Recalcule le kick après un changement de réglage et l'envoie au thread audio.
    fn rerender(&mut self) {
        self.kick = render(&self.params, self.sample_rate);
        self.player.set_sample(self.kick.clone());
    }

    /// Exécute une action de la barre de fichiers.
    fn handle_file_action(&mut self, action: FileAction) {
        match action {
            FileAction::ExportWav => self.export_wav(),
            FileAction::SavePreset => self.save_preset(),
            FileAction::LoadPreset => self.load_preset(),
        }
    }

    /// Demande où enregistrer, puis exporte le kick en WAV.
    fn export_wav(&mut self) {
        // Nom par défaut avec la note, ex. "kick_F#1.wav"
        let name = format!("kick_{}.wav", note_name(self.params.tail_note));
        let Some(path) = rfd::FileDialog::new()
            .add_filter("WAV", &["wav"])
            .set_file_name(&name)
            .save_file()
        else {
            return; // l'utilisateur a annulé
        };

        self.status = match write_wav(&path, &self.kick, self.sample_rate) {
            Ok(()) => format!("Exporté : {}", path.display()),
            Err(e) => format!("Erreur d'export : {e}"),
        };
    }

    /// Demande où enregistrer, puis sauvegarde les réglages en preset JSON.
    fn save_preset(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Preset HardForge", &["json"])
            .set_file_name("mon_kick.json")
            .save_file()
        else {
            return;
        };

        self.status = match save_preset(&path, &self.params) {
            Ok(()) => format!("Preset sauvé : {}", path.display()),
            Err(e) => format!("Erreur de sauvegarde : {e}"),
        };
    }

    /// Demande quel preset ouvrir, puis le charge et recalcule le kick.
    fn load_preset(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Preset HardForge", &["json"])
            .pick_file()
        else {
            return;
        };

        match load_preset(&path) {
            Ok(params) => {
                self.params = params;
                self.rerender();
                self.status = format!("Preset chargé : {}", path.display());
            }
            Err(e) => self.status = format!("Erreur de chargement : {e}"),
        }
    }
}
