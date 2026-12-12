mod audio;

use audio::AudioOutput;
use kick_gen::{KickParams, render};

fn main() {
    let output = AudioOutput::open_default();
    println!("Sortie : {} ({} Hz)", output.name, output.sample_rate);

    let kick = render(&KickParams::default(), output.sample_rate);
    let player = output.play_triggered(kick);

    println!("Entrée = BOUM | q + Entrée = quitter");
    for line in std::io::stdin().lines() {
        if line.expect("erreur de lecture clavier").trim() == "q" {
            break;
        }
        player.trigger();
    }
}