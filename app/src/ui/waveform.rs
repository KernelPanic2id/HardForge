use eframe::egui;

/// Dessine la forme d'onde d'un buffer mono (valeurs entre -1 et 1).
///
/// Il y a bien plus d'échantillons que de pixels : pour chaque colonne de
/// pixels, on trace une barre entre le min et le max des échantillons qu'elle
/// couvre, pour ne jamais perdre les crêtes.
pub fn show(ui: &mut egui::Ui, samples: &[f32], height: f32) {
    // 1. Réserver une zone de dessin de toute la largeur disponible
    let size = egui::vec2(ui.available_width(), height);
    let (response, painter) = ui.allocate_painter(size, egui::Sense::hover());
    let rect = response.rect;

    // 2. Le fond et la ligne du zéro
    painter.rect_filled(rect, 4.0, ui.visuals().extreme_bg_color);
    painter.hline(
        rect.x_range(),
        rect.center().y,
        ui.visuals().widgets.noninteractive.bg_stroke,
    );

    if samples.is_empty() {
        return;
    }

    // 3. Une barre verticale [min, max] par colonne de pixels
    let stroke = egui::Stroke::new(1.0, ui.visuals().selection.bg_fill);
    // En egui, y grandit vers le bas : un échantillon positif doit monter.
    let to_y = |v: f32| rect.center().y - v * rect.height() / 2.0;
    let cols = rect.width() as usize;

    for col in 0..cols {
        let start = col * samples.len() / cols;
        if start >= samples.len() {
            break;
        }
        let end = ((col + 1) * samples.len() / cols).clamp(start + 1, samples.len());

        let (lo, hi) = samples[start..end]
            .iter()
            .fold((f32::MAX, f32::MIN), |(lo, hi), &s| (lo.min(s), hi.max(s)));

        // + 0.5 : centre du pixel, sinon le trait d'1 px est flou
        let x = rect.left() + col as f32 + 0.5;
        painter.vline(x, to_y(hi)..=to_y(lo), stroke);
    }
}
