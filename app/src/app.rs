//! La fenêtre principale : la barre d'onglets et l'onglet actif.

use eframe::egui;

use crate::audio::AudioOutput;
use crate::tabs::kick::KickTab;
use crate::tabs::master::MasterTab;

/// Les onglets de l'application.
#[derive(PartialEq)]
enum Tab {
    /// Le générateur de kicks
    Kick,
    /// L'assistant de mastering
    Master,
}

/// L'application : une barre d'onglets et le contenu de l'onglet actif.
/// Chaque onglet gère son propre état.
pub struct HardForgeApp {
    /// L'onglet affiché
    tab: Tab,
    /// État de l'onglet Kick (gardé même quand on est sur Master)
    kick: KickTab,
    /// État de l'onglet Master
    master: MasterTab,
}

impl HardForgeApp {
    /// Ouvre la sortie audio et crée les onglets.
    pub fn new() -> Self {
        let output = AudioOutput::open_default();
        Self {
            tab: Tab::Kick,
            kick: KickTab::new(&output),
            master: MasterTab::default(),
        }
    }
}

impl eframe::App for HardForgeApp {
    /// Appelée à chaque frame : on redessine toute l'interface.
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("tabs").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("HardForge");
                ui.separator();
                ui.selectable_value(&mut self.tab, Tab::Kick, "Kick");
                ui.selectable_value(&mut self.tab, Tab::Master, "Master");
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| match self.tab {
            Tab::Kick => self.kick.show(ui),
            Tab::Master => self.master.show(ui),
        });
    }
}
