mod audio;

use audio::AudioOutput;
use kick_gen::{DistortionStage, KickParams, render};

fn main() {
    let output = AudioOutput::open_default();
    println!("Sortie : {} ({} Hz)", output.name, output.sample_rate);

    let params = KickParams {
        distortion: vec![
            DistortionStage::SoftClip { drive: 6.0 },
            DistortionStage::HardClip { drive: 1.5 },
        ],
        amp_decay: 0.4,
        ..KickParams::default()
    };
    let kick = render(&params, output.sample_rate);
    let player = output.play_triggered(kick);

    println!("Entrée = BOUM | q + Entrée = quitter");
    for line in std::io::stdin().lines() {
        if line.expect("erreur de lecture clavier").trim() == "q" {
            break;
        }
        player.trigger();
    }
}
