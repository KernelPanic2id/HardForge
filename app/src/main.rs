use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};

fn main() {
    // Need Audio Output
    let host = cpal::default_host();
    let device = host
        .default_output_device()
        .expect("no output device available");

    let supported = device
        .default_output_config()
        .expect("no supported output device format");

    println!("Output : {}", device.name().unwrap_or_default());
    println!("Config : {supported:?}");

    // ? f32 ? (norme windows/WASAPI)
    assert_eq!(supported.sample_format(), cpal::SampleFormat::F32);

    let sample_rate = supported.sample_rate().0 as f32;
    let channels = supported.channels() as usize;
    let config = supported.config();

    let freq = kick_gen::midi_to_hz(57.0);
    let mut phase = 0.0_f32;

    let stream = device
        .build_output_stream(
            &config,
            move | data: &mut [f32], _info| {
                for frame in data.chunks_mut(channels) {
                    let sample = (phase * std::f32::consts::TAU).sin() * 0.2;
                    phase = (phase + freq / sample_rate) % 1.0;
                    for out in frame.iter_mut() {
                        *out = sample;
                    }
                }
            },
            |err| eprintln!("erreur audio : {err}"),
            None,
        )
        .expect("can't create stream");

    stream.play().expect("can't play audio stream");
    std::thread::sleep(std::time::Duration::from_secs(2));
}
