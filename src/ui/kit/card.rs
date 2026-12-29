//! Cartões sticker, cabeçalhos de secção e cartões de estatística.

use crate::ui::theme::{self, font_body, font_display, font_hand, font_mono_bold};
use eframe::egui::{
    self, Align2, Color32, CornerRadius, Frame, Margin, Pos2, Response, RichText, Shadow, Stroke,
    Ui, Vec2,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum CardTone {
    /// Superfície normal com sombra tinta.
    Night,
    /// Borda amarela + sombra rosa.
    Yellow,
    /// Borda ciano + sombra violeta.
    Cyan,
}

/// Cartão sticker com sombra dura. A closure recebe o `Ui` interior.
pub(crate) fn card<R>(
    ui: &mut Ui,
    tone: CardTone,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> egui::InnerResponse<R> {
    let t = theme::current_ui(ui);
    let (stroke_col, shadow_col, off) = match tone {
        CardTone::Night => (t.line, t.shadow_neutral, 4),
        CardTone::Yellow => (t.yellow, t.shadow_pink, 6),
        CardTone::Cyan => (t.cyan, t.violet, 6),
    };
    let frame = Frame::new()
        .fill(t.surface)
        .stroke(Stroke::new(2.0, stroke_col))
        .corner_radius(CornerRadius::same(24))
        .inner_margin(Margin::same(20))
        .outer_margin(Margin {
            left: 0,
            right: off as i8,
            top: 0,
            bottom: off as i8,
        })
        .shadow(Shadow {
            offset: [off as i8, off as i8],
            blur: 0,
            spread: 0,
            color: shadow_col,
        });
    frame.show(ui, add_contents)
}

/// Título de página/secção: kicker manuscrito ciano + título display amarelo + corpo opcional.
pub(crate) fn section_heading(
    ui: &mut Ui,
    kicker: &str,
    title: &str,
    body: Option<&str>,
) -> Response {
    let t = theme::current_ui(ui);
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        if !kicker.is_empty() {
            ui.label(RichText::new(kicker).font(font_hand(16.0)).color(t.cyan));
        }
        let title_resp = ui.label(
            RichText::new(title)
                .font(font_display(34.0))
                .color(t.accent_text),
        );
        if let Some(b) = body {
            ui.add_space(2.0);
            ui.label(RichText::new(b).font(font_body(13.5)).color(t.muted));
        }
        title_resp
    })
    .inner
}

/// Cabeçalho de cartão: ícone + título display 20.
pub(crate) fn card_title(ui: &mut Ui, icon: &str, title: &str) {
    let t = theme::current_ui(ui);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        let (r, _) = ui.allocate_exact_size(Vec2::splat(20.0), egui::Sense::hover());
        crate::ui::icons::paint_icon(ui, icon, r, t.yellow);
        ui.label(
            RichText::new(title)
                .font(font_display(20.0))
                .color(t.accent_text),
        );
    });
}

/// Cartão de estatística (valor grande + label mono).
pub(crate) fn stat_card(ui: &mut Ui, label: &str, value: &str, color: Color32) {
    let t = theme::current_ui(ui);
    let frame = Frame::new()
        .fill(t.surface)
        .stroke(Stroke::new(2.0, t.line))
        .corner_radius(CornerRadius::same(18))
        .inner_margin(Margin::symmetric(14, 12))
        .shadow(Shadow {
            offset: [3, 3],
            blur: 0,
            spread: 0,
            color: t.shadow_neutral,
        });
    frame.show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.label(RichText::new(value).font(font_display(28.0)).color(color));
            ui.label(
                RichText::new(label.to_uppercase())
                    .font(font_mono_bold(11.0))
                    .color(t.muted),
            );
        });
    });
}

/// Label mono amarelo (para campos e grupos).
pub(crate) fn field_label(ui: &mut Ui, text: &str) {
    let t = theme::current_ui(ui);
    ui.label(
        RichText::new(text.to_uppercase())
            .font(font_mono_bold(11.5))
            .color(t.accent_text),
    );
}

/// Texto com contorno (wordmark): pinta o contorno em 8 direções e o preenchimento por cima.
pub(crate) fn outlined_text(
    painter: &egui::Painter,
    pos: Pos2,
    anchor: Align2,
    text: &str,
    font: egui::FontId,
    fill: Color32,
    outline: Color32,
) {
    for (dx, dy) in [
        (-2.0, 0.0),
        (2.0, 0.0),
        (0.0, -2.0),
        (0.0, 2.0),
        (-1.5, -1.5),
        (1.5, -1.5),
        (-1.5, 1.5),
        (1.5, 1.5),
    ] {
        painter.text(pos + Vec2::new(dx, dy), anchor, text, font.clone(), outline);
    }
    painter.text(pos, anchor, text, font, fill);
}
