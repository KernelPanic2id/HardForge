//! Le tableau de comparaison « mon son / référence » et les conseils.

use analyzer::{Advice, Loudness, Severity, TRUE_PEAK_LIMIT_DB, compare_loudness};
use eframe::egui;

/// Couleur des avertissements.
const WARNING_COLOR: egui::Color32 = egui::Color32::ORANGE;

/// Tableau « mon son / référence / écart », puis les conseils.
/// Chaque côté peut être absent tant que le morceau n'est pas chargé.
pub fn show(ui: &mut egui::Ui, mine: Option<&Loudness>, reference: Option<&Loudness>) {
    egui::Grid::new("comparison")
        .num_columns(4)
        .striped(true)
        .show(ui, |ui| {
            ui.strong("Mesure");
            ui.strong("Mon son");
            ui.strong("Référence");
            ui.strong("Écart");
            ui.end_row();

            row(
                ui,
                "Drop (3 s max)",
                "Le passage le plus fort, en général ton drop. Le chiffre clé en hard dance.",
                "LUFS",
                mine.map(|l| l.max_short_term_lufs),
                reference.map(|l| l.max_short_term_lufs),
            );
            row(
                ui,
                "Volume moyen",
                "Le volume perçu sur tout le morceau. Dépend aussi de l'arrangement \
                 (longueur et calme des breaks).",
                "LUFS",
                mine.map(|l| l.integrated_lufs),
                reference.map(|l| l.integrated_lufs),
            );
            row(
                ui,
                "Crête réelle",
                "Au-dessus de -1 dBTP, risque de grésillement sur Spotify ou YouTube.",
                "dBTP",
                mine.map(|l| l.true_peak_db),
                reference.map(|l| l.true_peak_db),
            );
            row(
                ui,
                "Contraste (LRA)",
                "L'écart entre les passages calmes et forts. \
                 Grand écart = gros contraste breaks / drops.",
                "LU",
                mine.map(|l| l.range_lu),
                reference.map(|l| l.range_lu),
            );
        });

    ui.add_space(8.0);
    match (mine, reference) {
        (Some(m), Some(r)) => {
            ui.strong("Conseils");
            for advice in compare_loudness(m, r) {
                advice_label(ui, &advice);
            }
        }
        (Some(_), None) => {
            ui.weak("Charge une référence pour comparer ton son.");
        }
        _ => {
            ui.weak("Charge ton son et une référence pour les comparer.");
        }
    }
}

/// Une ligne du tableau : nom (avec info-bulle), mes valeurs, l'écart.
fn row(
    ui: &mut egui::Ui,
    label: &str,
    hint: &str,
    unit: &str,
    mine: Option<f64>,
    reference: Option<f64>,
) {
    // La crête réelle a une limite fixe : on la signale même sans référence.
    let mine_too_hot = unit == "dBTP" && mine.is_some_and(|v| v > TRUE_PEAK_LIMIT_DB);

    ui.label(label).on_hover_text(hint);
    value_cell(ui, mine, unit, mine_too_hot);
    value_cell(ui, reference, unit, false);
    match (mine, reference) {
        (Some(m), Some(r)) if (m - r).is_finite() => {
            ui.label(format!("{:+.1}", m - r));
        }
        _ => {
            ui.label("—");
        }
    }
    ui.end_row();
}

/// Une valeur avec son unité, en orange si `warn`. « — » si absente.
fn value_cell(ui: &mut egui::Ui, value: Option<f64>, unit: &str, warn: bool) {
    match value {
        Some(v) if v.is_finite() => {
            let text = format!("{v:.1} {unit}");
            if warn {
                ui.colored_label(WARNING_COLOR, format!("{text} ⚠"));
            } else {
                ui.label(text);
            }
        }
        _ => {
            ui.label("—");
        }
    }
}

/// Un conseil : ✔ s'il n'y a rien à faire, ⚠ en orange sinon.
fn advice_label(ui: &mut egui::Ui, advice: &Advice) {
    match advice.severity {
        Severity::Ok => ui.label(format!("✔ {}", advice.message)),
        Severity::Warning => ui.colored_label(WARNING_COLOR, format!("⚠ {}", advice.message)),
    };
}
