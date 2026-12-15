//! Export du kick en fichier WAV.

use std::path::Path;

/// Écrit un buffer mono dans un fichier WAV 32 bits flottant (lu tel quel par FL Studio).
pub fn write_wav(path: &Path, samples: &[f32], sample_rate: f32) -> Result<(), hound::Error> {
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: sample_rate as u32,
        bits_per_sample: 32,
        sample_format: hound::SampleFormat::Float,
    };

    let mut writer = hound::WavWriter::create(path, spec)?;
    for &s in samples {
        writer.write_sample(s)?;
    }
    writer.finalize()
}
