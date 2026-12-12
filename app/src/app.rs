use eframe::egui;
use kick_gen::{DistortionStage, KickParams, render};

use crate::audio::{AudioOutput, TriggeredPlayer};
use crate::ui::kick_panel;

/// L'état complet de l'application.
pub struct HardForgeApp {
    output_name: String,
    sample_rate: f32,
    player: TriggeredPlayer,
    params: KickParams,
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
        let player = output.play_triggered(render(&params, output.sample_rate));

        Self {
            output_name: output.name.clone(),
            sample_rate: output.sample_rate,
            player,
            params,
        }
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

            // On ne recalcule le kick que si un slider a bougé.
            if kick_panel::show(ui, &mut self.params) {
                self.player
                    .set_sample(render(&self.params, self.sample_rate));
            }

            ui.separator();
            if ui.button("BOUM (Espace)").clicked() {
                self.player.trigger();
            }
        });
    }
}
