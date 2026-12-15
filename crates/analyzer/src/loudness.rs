//! La mesure du volume (LUFS, true peak, LRA) avec la crate `ebur128`.

use ebur128::{EbuR128, Mode};

use crate::track::AudioTrack;

/// Les mesures de volume d'un morceau (norme EBU R128).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Loudness {
    /// Volume moyen perçu sur tout le morceau, en LUFS
    pub integrated_lufs: f64,
    /// Volume du passage le plus fort sur 3 s (≈ le drop), en LUFS
    pub max_short_term_lufs: f64,
    /// Plus haute crête réelle, entre les échantillons compris, en dBTP
    pub true_peak_db: f64,
    /// Écart entre passages calmes et forts, en LU
    pub range_lu: f64,
}

/// Mesure le volume d'un morceau.
pub fn measure_loudness(track: &AudioTrack) -> Result<Loudness, ebur128::Error> {
    let rate = track.sample_rate as u32;
    let mut meter = EbuR128::new(2, rate, Mode::I | Mode::S | Mode::LRA | Mode::TRUE_PEAK)?;

    // Envoie le morceau par tranches de 100 ms pour relever
    // le volume court terme au fil du temps et garder le plus fort.
    let step = (rate / 10) as usize;
    let mut max_short_term = f64::NEG_INFINITY;

    for (left, right) in track.left.chunks(step).zip(track.right.chunks(step)) {
        meter.add_frames_planar_f32(&[left, right])?;
        let short_term = meter.loudness_shortterm()?;
        if short_term.is_finite() {
            max_short_term = max_short_term.max(short_term);
        }
    }

    let peak = meter.true_peak(0)?.max(meter.true_peak(1)?);

    Ok(Loudness {
        integrated_lufs: meter.loudness_global()?,
        max_short_term_lufs: max_short_term,
        true_peak_db: 20.0 * peak.log10(), // crête linéaire → décibels
        range_lu: meter.loudness_range()?,
    })
}
