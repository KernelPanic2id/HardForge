///Saturation douce (tanh). Son chaud, harmonique impaires.
/// @drive = gain avant saturation : 1.0 = léger, 10.0 = très saturé.
pub fn soft_clip(x: f32, drive: f32) -> f32 {
    (x * drive).tanh()
}

///Ecrêtage dur: tout ce qui depassse +1 est coupé net. Son agressif
pub fn hard_clip(x: f32, drive: f32) -> f32 {
    (x * drive).clamp(-1.0, 1.0)
}

///Réduction de resolution : arrondit le signal sur 2^(bits-1) paliers par coté.
/// bits en f32 pour pouvoir le régler en continu
pub fn bitcrush(x: f32, bits: f32) -> f32 {
    let steps = 2f32.powf(bits - 1.0);
    (x * steps).round() / steps
}
