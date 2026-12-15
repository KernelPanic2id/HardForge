//! Sauvegarde et chargement des presets (fichiers JSON).

use std::io;
use std::path::Path;

use crate::params::KickParams;

/// Sauvegarde des réglages dans un fichier JSON.
pub fn save_preset(path: &Path, params: &KickParams) -> io::Result<()> {
    let json = serde_json::to_string_pretty(params)?;
    std::fs::write(path, json)
}

/// Charge des réglages depuis un fichier JSON.
pub fn load_preset(path: &Path) -> io::Result<KickParams> {
    let json = std::fs::read_to_string(path)?;
    Ok(serde_json::from_str(&json)?)
}
