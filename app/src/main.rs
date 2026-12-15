//! # HardForge (application)
//!
//! L'application de bureau : une fenêtre egui avec deux onglets.
//!
//! - **Kick** : le générateur de kicks (crate `kick-gen`), joué en direct à la barre Espace
//! - **Master** : l'assistant de mastering (crate `analyzer`), qui compare ton son à une référence
//!
//! Organisation :
//! - `app` : la barre d'onglets
//! - `tabs` : un module par onglet, chacun avec son propre état
//! - `ui` : les morceaux d'interface réutilisables (sliders, forme d'onde, tableaux…)
//! - `audio` : la sortie son, avec `cpal`

mod app;
mod audio;
mod tabs;
mod ui;

use eframe::egui;

/// Ouvre la fenêtre et lance la boucle de l'interface.
fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([640.0, 600.0]),
        ..Default::default()
    };

    eframe::run_native(
        "HardForge",
        options,
        Box::new(|_cc| Ok(Box::new(app::HardForgeApp::new()))),
    )
}
