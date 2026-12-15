//! Le modèle : un morceau chargé en mémoire.

/// Un morceau chargé en mémoire, en stéréo.
///
/// Les deux canaux ont toujours la même longueur. Un fichier mono est
/// dupliqué sur les deux canaux au chargement.
#[derive(Debug, Clone)]
pub struct AudioTrack {
    /// Fréquence d'échantillonnage, en Hz (ex. 44 100 ou 48 000)
    pub sample_rate: f32,
    /// Canal gauche, échantillons entre -1 et 1
    pub left: Vec<f32>,
    /// Canal droit, échantillons entre -1 et 1
    pub right: Vec<f32>,
}

impl AudioTrack {
    /// Durée du morceau en secondes.
    pub fn duration_secs(&self) -> f32 {
        self.left.len() as f32 / self.sample_rate
    }

    /// Le morceau en mono (moyenne gauche/droite).
    pub fn mono(&self) -> Vec<f32> {
        self.left
            .iter()
            .zip(&self.right)
            .map(|(l, r)| (l + r) / 2.0)
            .collect()
    }

    /// Aperçu léger pour l'affichage : `points` paires [min, max] à la suite.
    ///
    /// Un morceau de 3 min contient ~8 millions d'échantillons : trop pour
    /// les redessiner à chaque frame. On les résume une seule fois au chargement,
    /// en gardant le min et le max de chaque paquet pour ne perdre aucun pic.
    pub fn overview(&self, points: usize) -> Vec<f32> {
        let mono = self.mono();
        if mono.is_empty() || points == 0 {
            return Vec::new();
        }

        let chunk = mono.len().div_ceil(points);
        mono.chunks(chunk)
            .flat_map(|c| {
                let lo = c.iter().copied().fold(f32::MAX, f32::min);
                let hi = c.iter().copied().fold(f32::MIN, f32::max);
                [lo, hi]
            })
            .collect()
    }
}
