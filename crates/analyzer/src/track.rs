#[derive(Debug, Clone)]
pub struct AudioTrack {
    pub sample_rate: f32,
    pub left: Vec<f32>,
    pub right: Vec<f32>,
}

impl AudioTrack {
    ///Durée dui morceau en secondes.
    pub fn duration_secs(&self) -> f32 {
        self.left.len() as f32 / self.sample_rate
    }

    /// Le morceau en mono (moyenne gauche/droite
    pub fn mono(&self) -> Vec<f32> {
        self.left
            .iter()
            .zip(&self.right)
            .map(|(l, r)| (l + r) / 2.0)
            .collect()
    }

    /// Aperçu léger pour l'affichage : `points` paires [min, max].
    ///
    /// Un morceau de 3 min contient ~8 millions d'échantillons : trop pour
    /// les redessiner à chaque frame. On les résume une seule fois au chargement.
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
