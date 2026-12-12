use eframe::egui;
use kick_gen::{DistortionStage, KickParams, render};

use crate::audio::{AudioOutput, TriggeredPlayer};
use crate::ui::{distortion_panel, kick_panel, waveform};

/// Hauteur de la forme d'onde, en points.
const WAVEFORM_HEIGHT: f32 = 140.0;

/// L'état complet de l'application.
pub struct HardForgeApp {
    output_name: String,
    sample_rate: f32,
    player: TriggeredPlayer,
    params: KickParams,
    /// Le dernier kick calculé (pour l'afficher)
    kick: Vec<f32>,
}

impl HardForgeApp {
    pub fn new() -> Self {
        let output = AudioOutput::open_default();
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
        }
    }

    /// Recalcule le kick après un changement de réglage et l'envoie au thread audio.
    fn rerender(&mut self) {
        self.kick = render(&self.params, self.sample_rate);
        self.player.set_sample(self.kick.clone());
    }
}

impl eframe::App for HardForgeApp {
    /// Appelée à chaque frame : on redessine toute l'interface.
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if ctx.input(|i| i.key_pressed(egui::Key::Space)) {
            self.player.trigger();
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("HardForge — Kick");
            ui.label(format!(
                "Sortie : {} ({} Hz)",
                self.output_name, self.sample_rate
            ));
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
        });
    }
}
