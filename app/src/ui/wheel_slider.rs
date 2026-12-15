//! Un slider réglable aussi à la molette de la souris.

use std::ops::RangeInclusive;

use eframe::egui;

/// Part de la course du slider parcourue par cran de molette.
const WHEEL_FRACTION: f32 = 0.02;

/// Points de défilement envoyés par egui pour un cran de molette.
const POINTS_PER_NOTCH: f32 = 50.0;

/// Un slider réglable à la souris ET à la molette.
pub struct WheelSlider {
    /// Nom affiché à côté du slider
    label: &'static str,
    /// Valeurs min et max
    range: RangeInclusive<f32>,
    /// Échelle logarithmique (fréquences, durées)
    logarithmic: bool,
    /// Pas fixe (ex. un demi-ton), ou réglage continu si `None`
    step: Option<f32>,
    /// Unité affichée après la valeur
    suffix: &'static str,
    /// Affichage personnalisé de la valeur (ex. nom de note)
    format: Option<fn(f32) -> String>,
}

impl WheelSlider {
    /// Un slider linéaire et continu, sans unité. À compléter avec les autres méthodes.
    pub fn new(label: &'static str, range: RangeInclusive<f32>) -> Self {
        Self {
            label,
            range,
            logarithmic: false,
            step: None,
            suffix: "",
            format: None,
        }
    }

    /// Échelle logarithmique (fréquences, durées). La plage doit être > 0.
    pub fn logarithmic(mut self) -> Self {
        self.logarithmic = true;
        self
    }

    /// Pas fixe, ex. 1.0 pour avancer d'un demi-ton.
    pub fn step(mut self, step: f32) -> Self {
        self.step = Some(step);
        self
    }

    /// Unité affichée après la valeur, ex. " Hz".
    pub fn suffix(mut self, suffix: &'static str) -> Self {
        self.suffix = suffix;
        self
    }

    /// Affichage personnalisé de la valeur, ex. `note_name` pour "F#1".
    pub fn format(mut self, format: fn(f32) -> String) -> Self {
        self.format = Some(format);
        self
    }

    /// Dessine le slider. Renvoie `true` si la valeur a changé.
    pub fn show(&self, ui: &mut egui::Ui, value: &mut f32) -> bool {
        let mut slider = egui::Slider::new(value, self.range.clone())
            .text(self.label)
            .suffix(self.suffix)
            .logarithmic(self.logarithmic);
        if let Some(step) = self.step {
            slider = slider.step_by(step as f64);
        }
        if let Some(format) = self.format {
            slider = slider.custom_formatter(move |v, _| format(v as f32));
        }

        let response = ui.add(slider);
        let mut changed = response.changed();

        if response.hovered() {
            let notches = ui.input(|i| i.raw_scroll_delta.y) / POINTS_PER_NOTCH;
            if notches != 0.0 {
                *value = self.wheel_step(*value, notches);
                changed = true;
            }
        }

        changed
    }

    /// Nouvelle valeur après `notches` crans de molette (positif = vers le haut).
    pub fn wheel_step(&self, value: f32, notches: f32) -> f32 {
        let (min, max) = (*self.range.start(), *self.range.end());

        let new = if let Some(step) = self.step {
            value + notches.signum() * step
        } else if self.logarithmic {
            let t = (value / min).ln() / (max / min).ln();
            min * (max / min).powf(t + notches * WHEEL_FRACTION)
        } else {
            value + (max - min) * notches * WHEEL_FRACTION
        };

        new.clamp(min, max)
    }
}

#[cfg(test)]
mod tests;
