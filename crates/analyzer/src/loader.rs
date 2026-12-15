//! Le chargement des fichiers audio, avec la crate `symphonia`.

use std::path::Path;

use symphonia::core::audio::SampleBuffer;
use symphonia::core::codecs::{CODEC_TYPE_NULL, DecoderOptions};
use symphonia::core::errors::Error as SymphoniaError;
use symphonia::core::formats::FormatOptions;
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;

use crate::track::AudioTrack;

/// Tout ce qui peut mal se passer au chargement d'un morceau.
///
/// Le message affiché (en français) est défini par l'attribut `#[error]` de chaque cas.
#[derive(Debug, thiserror::Error)]
pub enum LoadError {
    /// Le fichier n'existe pas ou ne peut pas être lu
    #[error("impossible d'ouvrir le fichier : {0}")]
    Io(#[from] std::io::Error),

    /// Le format n'est pas reconnu, ou le fichier est abîmé
    #[error("format non pris en charge ou fichier abîmé : {0}")]
    Decode(#[from] SymphoniaError),

    /// Le fichier ne contient aucune piste audio exploitable
    #[error("aucune piste audio dans ce fichier")]
    NoAudioTrack,
}

/// Ouvre un fichier audio (WAV, MP3, FLAC, OGG, M4A) et le décode en entier.
/// Un fichier mono est dupliqué sur les deux canaux.
///
/// Les paquets abîmés sont sautés plutôt que de faire échouer tout le chargement.
pub fn load_track(path: &Path) -> Result<AudioTrack, LoadError> {
    let file = std::fs::File::open(path)?;
    let stream = MediaSourceStream::new(Box::new(file), Default::default());

    let mut hint = Hint::new();
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        hint.with_extension(ext);
    }

    let probed = symphonia::default::get_probe().format(
        &hint,
        stream,
        &FormatOptions::default(),
        &MetadataOptions::default(),
    )?;

    let mut format = probed.format;

    let track = format
        .tracks()
        .iter()
        .find(|t| t.codec_params.codec != CODEC_TYPE_NULL)
        .ok_or(LoadError::NoAudioTrack)?;
    let track_id = track.id;
    let sample_rate = track
        .codec_params
        .sample_rate
        .ok_or(LoadError::NoAudioTrack)? as f32;
    let mut decoder =
        symphonia::default::get_codecs().make(&track.codec_params, &DecoderOptions::default())?;

    let mut left = Vec::new();
    let mut right = Vec::new();
    let mut buffer: Option<SampleBuffer<f32>> = None;

    loop {
        let packet = match format.next_packet() {
            Ok(packet) => packet,
            // Fin du fichier : symphonia la signale par cette erreur-là
            Err(SymphoniaError::IoError(e)) if e.kind() == std::io::ErrorKind::UnexpectedEof => {
                break;
            }
            Err(e) => return Err(e.into()),
        };
        if packet.track_id() != track_id {
            continue;
        }

        let decoded = match decoder.decode(&packet) {
            Ok(decoded) => decoded,
            // Un paquet abîmé : on le saute plutôt que d'abandonner tout le morceau
            Err(SymphoniaError::DecodeError(_)) => continue,
            Err(e) => return Err(e.into()),
        };

        let spec = *decoded.spec();
        let channels = spec.channels.count();
        let buf = buffer.get_or_insert_with(|| SampleBuffer::new(decoded.capacity() as u64, spec));
        buf.copy_interleaved_ref(decoded);

        for frame in buf.samples().chunks(channels) {
            left.push(frame[0]);
            right.push(*frame.get(1).unwrap_or(&frame[0])); // mono → on duplique
        }
    }

    Ok(AudioTrack {
        sample_rate,
        left,
        right,
    })
}
