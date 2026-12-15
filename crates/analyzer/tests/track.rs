use analyzer::AudioTrack;

fn track(left: Vec<f32>, right: Vec<f32>) -> AudioTrack {
    AudioTrack {
        sample_rate: 100.0,
        left,
        right,
    }
}

#[test]
fn duration_in_seconds() {
    let t = track(vec![0.0; 250], vec![0.0; 250]);
    assert_eq!(t.duration_secs(), 2.5);
}

#[test]
fn mono_is_average_of_channels() {
    let t = track(vec![1.0, 0.0], vec![0.0, -1.0]);
    assert_eq!(t.mono(), vec![0.5, -0.5]);
}

#[test]
fn overview_keeps_the_peaks() {
    let mut left = vec![0.0; 10_000];
    left[1234] = 0.9;
    left[5678] = -0.8;
    let t = track(left.clone(), left);

    let ov = t.overview(100);

    assert_eq!(ov.len(), 200); // 100 paires [min, max]
    assert!(ov.contains(&0.9));
    assert!(ov.contains(&-0.8));
}
