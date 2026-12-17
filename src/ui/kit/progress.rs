//! Barra de progresso às riscas.

use crate::ui::theme::{self, font_mono, font_mono_bold};
use eframe::egui::{self, Align2, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, Vec2};

pub(crate) fn progress_bar(ui: &mut Ui, value: f32, max: f32, label: &str) {
    let t = theme::current_ui(ui);
    if !label.is_empty() {
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new(label)
                    .font(font_mono(12.5))
                    .color(t.muted),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let txt = format!("{:.0} / {:.0}", value, max);
                ui.label(
                    egui::RichText::new(txt)
                        .font(font_mono_bold(12.5))
                        .color(t.accent_text),
                );
            });
        });
    }
    let width = ui.available_width();
    let (track, _) = ui.allocate_exact_size(Vec2::new(width, 20.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(track, 10, t.field);
    p.rect_stroke(track, 10, Stroke::new(2.0, t.line), StrokeKind::Inside);
    let frac = if max > 0.0 {
        (value / max).clamp(0.0, 1.0)
    } else {
        0.0
    };
    if frac > 0.0 {
        let inner = track.shrink(3.0);
        let fill = Rect::from_min_size(
            inner.min,
            Vec2::new((inner.width() * frac).max(4.0), inner.height()),
        );
        p.rect_filled(fill, 7, t.yellow);
        let clipped = p.with_clip_rect(fill.intersect(inner));
        let h = fill.height();
        let step = 14.0;
        let mut x = fill.left() - h;
        while x < fill.right() + h {
            clipped.line_segment(
                [Pos2::new(x, fill.bottom()), Pos2::new(x + h, fill.top())],
                Stroke::new(3.5, t.pink_ink),
            );
            x += step;
        }
    }
    // pequena marca central (decorativa)
    let _ = Align2::CENTER_CENTER;
}
