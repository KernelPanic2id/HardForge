//! La comparaison avec une référence et les conseils qui en découlent.

use crate::loudness::Loudness;

/// Au-dessus de ce true peak, risque de grésillement après encodage (MP3, AAC…).
/// C'est la seule limite fixe : elle vient des plateformes, pas du style.
pub const TRUE_PEAK_LIMIT_DB: f64 = -1.0;

/// Écart de volume (en dB) à partir duquel on le signale.
/// Ce n'est pas une cible : la cible, c'est toujours la référence.
const LOUDNESS_TOLERANCE_DB: f64 = 1.0;

/// Écart de contraste (en LU) à partir duquel on le signale.
const RANGE_TOLERANCE_LU: f64 = 2.0;

/// Gravité d'un conseil.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    /// Rien à corriger
    Ok,
    /// À regarder
    Warning,
}

/// Un conseil en français, issu de la comparaison avec la référence.
#[derive(Debug, Clone, PartialEq)]
pub struct Advice {
    /// Rien à faire, ou à regarder
    pub severity: Severity,
    /// Le conseil, prêt à afficher
    pub message: String,
}

impl Advice {
    /// Un conseil « tout va bien ».
    fn ok(message: impl Into<String>) -> Self {
        Self {
            severity: Severity::Ok,
            message: message.into(),
        }
    }

    /// Un conseil « à regarder ».
    fn warning(message: impl Into<String>) -> Self {
        Self {
            severity: Severity::Warning,
            message: message.into(),
        }
    }
}

/// Compare le volume de ton son à celui de la référence et renvoie des conseils.
pub fn compare_loudness(mine: &Loudness, reference: &Loudness) -> Vec<Advice> {
    let mut advice = Vec::new();

    let drop_diff = mine.max_short_term_lufs - reference.max_short_term_lufs;
    if drop_diff.is_finite() {
        advice.push(if drop_diff < -LOUDNESS_TOLERANCE_DB {
            Advice::warning(format!(
                "Ton drop est {:.1} dB moins fort que la référence. \
                 Pousse un peu plus ton clipper ou ton limiteur.",
                -drop_diff
            ))
        } else if drop_diff > LOUDNESS_TOLERANCE_DB {
            Advice::warning(format!(
                "Ton drop est {drop_diff:.1} dB plus fort que la référence. \
                 Vérifie à volume égal que le kick n'est pas écrasé.",
            ))
        } else {
            Advice::ok("Volume du drop proche de la référence.")
        });
    }

    if mine.true_peak_db > TRUE_PEAK_LIMIT_DB {
        advice.push(Advice::warning(format!(
            "Ta crête réelle ({:.1} dBTP) dépasse {TRUE_PEAK_LIMIT_DB:.0} dBTP : risque de \
             grésillement sur Spotify ou YouTube. Baisse le plafond de ton limiteur.",
            mine.true_peak_db
        )));
    } else {
        advice.push(Advice::ok(format!(
            "Crête réelle sous {TRUE_PEAK_LIMIT_DB:.0} dBTP."
        )));
    }

    let range_diff = mine.range_lu - reference.range_lu;
    if range_diff.is_finite() {
        advice.push(if range_diff > RANGE_TOLERANCE_LU {
            Advice::warning(
                "Ton morceau a bien plus de contraste que la référence : \
                 breaks beaucoup plus calmes, ou drop pas assez compressé.",
            )
        } else if range_diff < -RANGE_TOLERANCE_LU {
            Advice::warning(
                "Ton morceau est plus « plat » que la référence : \
                 peu de différence entre les breaks et les drops.",
            )
        } else {
            Advice::ok("Contraste breaks / drops proche de la référence.")
        });
    }

    advice
}
