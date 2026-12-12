/// exponentielle décroissante
pub fn exp_decay(t: f32, tau: f32) -> f32 {
    (-t / tau).exp()
}

/// Fondu linéaire vers 0
///Evite le clic quand on coupe un son qui n'est pas silencieux
pub fn fade_out(buffer: &mut [f32], len: usize) {
    let len = len.min(buffer.len());
    for (k, s) in buffer.iter_mut().rev().take(len).enumerate() {
        *s *= k as f32 / len as f32
    }
}
