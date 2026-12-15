//! La sortie son, avec `cpal`.
//!
//! Le son est produit par un *callback* appelé par la carte son sur un thread
//! temps réel. Ce callback ne doit jamais bloquer : l'interface lui parle par
//! un `AtomicBool` (« rejoue ») et un channel (« voici un nouveau son »).

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Sender};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};

/// La sortie audio choisie, pas encore en train de jouer.
pub struct AudioOutput {
    /// Le périphérique de sortie (casque, enceintes…)
    device: cpal::Device,
    /// La configuration du flux (fréquence, nombre de canaux…)
    config: cpal::StreamConfig,
    /// Nombre de canaux de la sortie (2 en stéréo)
    channels: usize,
    /// Nom du périphérique, pour l'affichage
    pub name: String,
    /// Fréquence d'échantillonnage de la sortie, en Hz
    pub sample_rate: f32,
}

/// Un son prêt à être rejoué à la demande.
/// Le son s'arrête quand cette valeur est détruite.
pub struct TriggeredPlayer {
    /// Le flux audio : gardé vivant tant que le player existe
    _stream: cpal::Stream,
    /// Signal « rejoue depuis le début », lu par le callback audio
    trigger: Arc<AtomicBool>,
    /// Envoie un nouveau son au callback audio
    new_sample: Sender<Vec<f32>>,
}

impl AudioOutput {
    /// Ouvre la sortie audio par défaut du système.
    pub fn open_default() -> Self {
        let device = cpal::default_host()
            .default_output_device()
            .expect("aucune sortie audio trouvée");
        let supported = device
            .default_output_config()
            .expect("impossible de lire la config audio");
        assert_eq!(supported.sample_format(), cpal::SampleFormat::F32);

        Self {
            name: device.name().unwrap_or_default(),
            sample_rate: supported.sample_rate().0 as f32,
            channels: supported.channels() as usize,
            config: supported.config(),
            device,
        }
    }

    /// Lance un stream qui rejoue `sample` à chaque appel de `trigger()`.
    pub fn play_triggered(&self, mut sample: Vec<f32>) -> TriggeredPlayer {
        let trigger = Arc::new(AtomicBool::new(false));
        let trigger_audio = Arc::clone(&trigger);
        let (sample_tx, sample_rx) = mpsc::channel::<Vec<f32>>();
        let channels = self.channels;
        let mut pos = sample.len(); // à la fin = silence

        let stream = self
            .device
            .build_output_stream(
                &self.config,
                move |data: &mut [f32], _info| {
                    while let Ok(new) = sample_rx.try_recv() {
                        sample = new;
                    }
                    if trigger_audio.swap(false, Ordering::Relaxed) {
                        pos = 0;
                    }
                    for frame in data.chunks_mut(channels) {
                        let s = if pos < sample.len() {
                            pos += 1;
                            sample[pos - 1] * 0.5
                        } else {
                            0.0
                        };
                        frame.fill(s);
                    }
                },
                |err| eprintln!("erreur audio : {err}"),
                None,
            )
            .expect("impossible de créer le stream");
        stream.play().expect("impossible de lancer le stream");

        TriggeredPlayer {
            _stream: stream,
            trigger,
            new_sample: sample_tx,
        }
    }
}

impl TriggeredPlayer {
    /// Rejoue le son depuis le début.
    pub fn trigger(&self) {
        self.trigger.store(true, Ordering::Relaxed);
    }
    /// Remplace le son joué (prend effet au prochain buffer audio).
    ///
    /// Si le thread audio est arrêté, l'envoi échoue et on l'ignore.
    pub fn set_sample(&self, sample: Vec<f32>) {
        let _ = self.new_sample.send(sample);
    }
}
