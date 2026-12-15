use analyzer::{AudioTrack, load_track};
use eframe::egui;

use crate::ui::waveform;

/// Nombre de paires [min, max] gardées pour afficher la forme d'onde.
const OVERVIEW_POINTS: usize = 4000;

/// Hauteur de la forme d'onde, en points.
const WAVEFORM_HEIGHT: f32 = 160.0;

/// Un morceau chargé et ce qu'on a déjà calculé dessus.
/// (LUFS, spectre… viendront s'ajouter ici, calculés une seule fois au chargement.)
struct LoadedTrack {
    name: String,
    track: AudioTrack,
    overview: Vec<f32>,
}

/// L'onglet Master : charger un morceau et l'analyser.
#[derive(Default)]
pub struct MasterTab {
    loaded: Option<LoadedTrack>,
    status: String,
}

impl MasterTab {
    /// Dessine l'onglet Master.
    pub fn show(&mut self, ui: &mut egui::Ui) {
        if ui.button("📂 Charger un morceau").clicked() {
            self.open_track();
        }
        ui.separator();

        match &self.loaded {
            Some(loaded) => {
                ui.strong(&loaded.name);
                ui.label(format!(
                    "{} · {} Hz",
                    format_duration(loaded.track.duration_secs()),
                    loaded.track.sample_rate
                ));
                waveform::show(ui, &loaded.overview, WAVEFORM_HEIGHT);
            }
            None => {
                ui.label("Aucun morceau chargé. Ouvre un de tes masters ou une référence.");
            }
        }

        if !self.status.is_empty() {
            ui.label(&self.status);
        }
    }

    fn open_track(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Audio", &["wav", "mp3", "flac", "ogg", "m4a"])
            .pick_file()
        else {
            return; // l'utilisateur a annulé
        };

        match load_track(&path) {
            Ok(track) => {
                let name = path
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default();
                let overview = track.overview(OVERVIEW_POINTS);
                self.loaded = Some(LoadedTrack {
                    name,
                    track,
                    overview,
                });
                self.status.clear();
            }
            Err(e) => self.status = format!("Erreur : {e}"),
        }
    }
}

/// Formate une durée en "m:ss", ex. 215.4 -> "3:35".
fn format_duration(secs: f32) -> String {
    let total = secs.round() as u32;
    format!("{}:{:02}", total / 60, total % 60)
}
