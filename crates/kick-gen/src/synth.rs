//! La synthèse du kick.

use crate::fx::apply_distortion;
use crate::params::KickParams;
use dsp_core::{exp_decay, fade_out, midi_to_hz};
use std::f32::consts::TAU;

/// Durée du fondu de fin, en secondes.
const FADE_OUT_SECS: f32 = 0.005;

/// Génère le kick complet dans un buffer mono, au `sample_rate` demandé.
///
/// Étapes : sinusoïde avec enveloppes de hauteur et de volume, puis chaîne de
/// distorsion, puis un court fondu de fin pour éviter le clic.
pub fn render(params: &KickParams, sample_rate: f32) -> Vec<f32> {
    let n = (params.length * sample_rate) as usize;
    let tail_hz = midi_to_hz(params.tail_note);

    let mut out = Vec::with_capacity(n);
    let mut phase = 0.0_f32;

    for i in 0..n {
        let t = i as f32 / sample_rate;
        let freq = tail_hz + (params.start_hz - tail_hz) * exp_decay(t, params.pitch_decay);
        let amp = exp_decay(t, params.amp_decay);

        out.push((phase * TAU).sin() * amp);
        // On accumule la phase : c'est ce qui permet de faire varier la fréquence
        // sans « saut » dans la sinusoïde.
        phase = (phase + freq / sample_rate) % 1.0;
    }
    apply_distortion(&mut out, &params.distortion);
    fade_out(&mut out, (FADE_OUT_SECS * sample_rate) as usize);
    out
}
