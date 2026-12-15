use analyzer::{Loudness, Severity, compare_loudness};

/// Une référence typique de master hard : drop très fort, crête sous -1 dBTP.
fn reference() -> Loudness {
    Loudness {
        integrated_lufs: -7.0,
        max_short_term_lufs: -5.5,
        true_peak_db: -1.0,
        range_lu: 6.0,
    }
}

fn warnings(mine: &Loudness) -> Vec<String> {
    compare_loudness(mine, &reference())
        .into_iter()
        .filter(|a| a.severity == Severity::Warning)
        .map(|a| a.message)
        .collect()
}

#[test]
fn same_as_reference_gives_no_warning() {
    assert!(warnings(&reference()).is_empty());
}

#[test]
fn quieter_drop_is_flagged_with_the_gap() {
    let mine = Loudness {
        max_short_term_lufs: -7.7,
        ..reference()
    };
    let w = warnings(&mine);
    assert_eq!(w.len(), 1);
    assert!(w[0].contains("2.2 dB moins fort"), "{w:?}");
}

#[test]
fn louder_drop_is_flagged() {
    let mine = Loudness {
        max_short_term_lufs: -3.5,
        ..reference()
    };
    assert!(warnings(&mine)[0].contains("plus fort"));
}

#[test]
fn small_gap_is_tolerated() {
    let mine = Loudness {
        max_short_term_lufs: -6.0,
        ..reference()
    };
    assert!(warnings(&mine).is_empty());
}

#[test]
fn true_peak_above_limit_is_flagged_even_if_reference_does_it_too() {
    let hot = Loudness {
        true_peak_db: 0.2,
        ..reference()
    };
    let w = compare_loudness(&hot, &hot);
    assert!(
        w.iter()
            .any(|a| a.severity == Severity::Warning && a.message.contains("dBTP"))
    );
}

#[test]
fn flat_track_is_flagged() {
    let mine = Loudness {
        range_lu: 2.5,
        ..reference()
    };
    assert!(warnings(&mine)[0].contains("plat"));
}
