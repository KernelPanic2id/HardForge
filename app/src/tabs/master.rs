//! L'onglet Master : comparer ton son à une référence.

use std::path::Path;

use analyzer::{AudioTrack, LoadError, Loudness, load_track, measure_loudness};
use eframe::egui;

use crate::ui::{comparison_panel, waveform};

/// Nombre de paires [min, max] gardées pour afficher la forme d'onde.
const OVERVIEW_POINTS: usize = 4000;

/// Hauteur de chaque forme d'onde, en points.
const WAVEFORM_HEIGHT: f32 = 90.0;

/// Un morceau chargé et ce qu'on a déjà calculé dessus.
/// Tout est calculé une seule fois au chargement (le spectre viendra s'ajouter ici).
struct LoadedTrack {
    /// Nom du fichier
    name: String,
    /// Les échantillons du morceau
    track: AudioTrack,
    /// Aperçu léger pour dessiner la forme d'onde
    overview: Vec<f32>,
    /// `None` si la mesure a échoué
    loudness: Option<Loudness>,
}

impl LoadedTrack {
    /// Ouvre un fichier et fait toutes les mesures.
    fn from_path(path: &Path) -> Result<Self, LoadError> {
        let track = load_track(path)?;
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let overview = track.overview(OVERVIEW_POINTS);
        // Une erreur de mesure n'empêche pas d'afficher le morceau.
        let loudness = measure_loudness(&track).ok();

        Ok(Self {
            name,
            track,
            overview,
            loudness,
        })
    }
}

/// Les deux emplacements de l'onglet.
#[derive(Clone, Copy)]
enum Slot {
    /// Ton son
    Mine,
    /// Le morceau de référence
    Reference,
}

/// L'onglet Master : comparer ton son à une référence.
#[derive(Default)]
pub struct MasterTab {
    /// Ton son, s'il est chargé
    mine: Option<LoadedTrack>,
    /// La référence, si elle est chargée
    reference: Option<LoadedTrack>,
    /// Dernier message d'erreur affiché en bas
    status: String,
}

impl MasterTab {
    /// Dessine l'onglet Master.
    pub fn show(&mut self, ui: &mut egui::Ui) {
        // On note quel bouton a été cliqué, et on ouvre la fenêtre de fichier
        // après avoir fini de dessiner.
        let mut to_open = None;

        egui::ScrollArea::vertical().show(ui, |ui| {
            if track_slot(ui, "🎧 Mon son", self.mine.as_ref()) {
                to_open = Some(Slot::Mine);
            }
            ui.add_space(6.0);
            if track_slot(ui, "🏆 Référence", self.reference.as_ref()) {
                to_open = Some(Slot::Reference);
            }

            ui.separator();
            comparison_panel::show(
                ui,
                self.mine.as_ref().and_then(|t| t.loudness.as_ref()),
                self.reference.as_ref().and_then(|t| t.loudness.as_ref()),
            );

            if !self.status.is_empty() {
                ui.add_space(6.0);
                ui.label(&self.status);
            }
        });

        if let Some(slot) = to_open {
            self.open_track(slot);
        }
    }

    /// Demande quel fichier ouvrir, puis le charge dans l'emplacement demandé.
    fn open_track(&mut self, slot: Slot) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Audio", &["wav", "mp3", "flac", "ogg", "m4a"])
            .pick_file()
        else {
            return; // l'utilisateur a annulé
        };

        match LoadedTrack::from_path(&path) {
            Ok(loaded) => {
                *self.slot_mut(slot) = Some(loaded);
                self.status.clear();
            }
            Err(e) => self.status = format!("Erreur : {e}"),
        }
    }

    /// Accès en écriture à un emplacement.
    fn slot_mut(&mut self, slot: Slot) -> &mut Option<LoadedTrack> {
        match slot {
            Slot::Mine => &mut self.mine,
            Slot::Reference => &mut self.reference,
        }
    }
}

/// Un emplacement : titre, bouton « Charger », infos et forme d'onde.
/// Renvoie `true` si on a cliqué sur « Charger ».
fn track_slot(ui: &mut egui::Ui, title: &str, loaded: Option<&LoadedTrack>) -> bool {
    let mut clicked = false;

    ui.group(|ui| {
        ui.horizontal(|ui| {
            ui.strong(title);
            clicked = ui.button("📂 Charger").clicked();
        });

        match loaded {
            Some(t) => {
                ui.label(format!(
                    "{} · {} · {} Hz",
                    t.name,
                    format_duration(t.track.duration_secs()),
                    t.track.sample_rate
                ));
                waveform::show(ui, &t.overview, WAVEFORM_HEIGHT);
            }
            None => {
                ui.weak("Aucun morceau chargé.");
            }
        }
    });

    clicked
}

/// Formate une durée en "m:ss", ex. 215.4 -> "3:35".
fn format_duration(secs: f32) -> String {
    let total = secs.round() as u32;
    format!("{}:{:02}", total / 60, total % 60)
}
