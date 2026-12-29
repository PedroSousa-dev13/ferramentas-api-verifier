//! Badges de estado, badges genéricos e chips de filtro.

use crate::core::provider::ProbeStatus;
use crate::ui::theme::{self, status_style, Theme};
use eframe::egui::{Align2, Color32, CursorIcon, Response, Sense, Stroke, StrokeKind, Ui, Vec2};

#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Tone {
    Yellow,
    Cyan,
    Pink,
    Violet,
    Success,
    Danger,
    Muted,
    Outline,
}

fn tone_colors(t: &Theme, tone: Tone) -> (Color32, Color32, Option<Color32>) {
    match tone {
        Tone::Yellow => (t.yellow, t.ink_on(t.yellow), None),
        Tone::Cyan => (t.cyan, t.ink_on(t.cyan), None),
        Tone::Pink => (t.pink_ink, t.ink_on(t.pink_ink), None),
        Tone::Violet => (t.violet_ink, t.ink_on(t.violet_ink), None),
        Tone::Success => (t.success, t.ink_on(t.success), None),
        Tone::Danger => (t.danger_fill, t.ink_on(t.danger_fill), None),
        Tone::Muted => (t.surface, t.muted, Some(t.line_strong)),
        Tone::Outline => (Color32::TRANSPARENT, t.muted, Some(t.line)),
    }
}

/// Badge mono pequeno (altura 26, raio 8).
pub(crate) fn badge(ui: &mut Ui, tone: Tone, text: &str) -> Response {
    let t = theme::current_ui(ui);
    let (fill, fg, outline) = tone_colors(&t, tone);
    let font = theme::font_mono_bold(12.0);
    let tw = ui
        .painter()
        .layout_no_wrap(text.to_string(), font.clone(), fg)
        .size()
        .x;
    let w = tw + 18.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 26.0), Sense::hover());
    let p = ui.painter();
    if fill != Color32::TRANSPARENT {
        p.rect_filled(rect, 8, fill);
    }
    if let Some(stroke) = outline {
        p.rect_stroke(rect, 8, Stroke::new(1.5, stroke), StrokeKind::Inside);
    }
    p.text(rect.center(), Align2::CENTER_CENTER, text, font, fg);
    resp
}

/// Badge de estado do probe com as cores definidas no tema.
pub(crate) fn status_badge(ui: &mut Ui, status: ProbeStatus, label: &str) -> Response {
    let t = theme::current_ui(ui);
    let st = status_style(&t, status);
    let font = theme::font_mono_bold(12.0);
    let tw = ui
        .painter()
        .layout_no_wrap(label.to_string(), font.clone(), st.text)
        .size()
        .x;
    let w = tw + 20.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 26.0), Sense::hover());
    let p = ui.painter();
    if st.fill != Color32::TRANSPARENT {
        p.rect_filled(rect, 8, st.fill);
    }
    if let Some(sc) = st.stroke {
        p.rect_stroke(rect, 8, Stroke::new(1.5, sc), StrokeKind::Inside);
    }
    p.text(rect.center(), Align2::CENTER_CENTER, label, font, st.text);
    resp
}

/// Chip de filtro (pill): selecionado = amarelo + texto escuro.
pub(crate) fn chip(ui: &mut Ui, selected: bool, text: &str, count: Option<usize>) -> Response {
    let t = theme::current_ui(ui);
    let label = match count {
        Some(c) => format!("{text} {c}"),
        None => text.to_string(),
    };
    let font = theme::font_mono_bold(12.5);
    let (fg_idle, fg_sel) = (t.muted, t.ink_on(t.yellow));
    let tw = ui
        .painter()
        .layout_no_wrap(label.clone(), font.clone(), fg_idle)
        .size()
        .x;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(tw + 26.0, 32.0), Sense::click());
    let hover = resp.hovered();
    let p = ui.painter();
    let (fill, stroke, fg) = if selected {
        (t.yellow, t.sticker_stroke(t.yellow), fg_sel)
    } else if hover {
        (t.surface_hi, t.line_strong, t.text)
    } else {
        (t.surface, t.line, fg_idle)
    };
    p.rect_filled(rect, 16, fill);
    p.rect_stroke(rect, 16, Stroke::new(2.0, stroke), StrokeKind::Inside);
    p.text(rect.center(), Align2::CENTER_CENTER, label, font, fg);
    resp.on_hover_cursor(CursorIcon::PointingHand)
}

/// Chip de seleção (ex.: provider, tipo de probe, tema). Mesmo visual do filtro.
pub(crate) fn select_chip(ui: &mut Ui, selected: bool, text: &str) -> Response {
    let t = theme::current_ui(ui);
    let font = theme::font_body_semi(13.5);
    let tw = ui
        .painter()
        .layout_no_wrap(text.to_string(), font.clone(), t.muted)
        .size()
        .x;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(tw + 28.0, 34.0), Sense::click());
    let hover = resp.hovered();
    let p = ui.painter();
    let (fill, stroke, fg) = if selected {
        (t.yellow, t.sticker_stroke(t.yellow), t.ink_on(t.yellow))
    } else if hover {
        (t.surface_hi, t.line_strong, t.text)
    } else {
        (t.surface, t.line, t.muted)
    };
    p.rect_filled(rect, 12, fill);
    p.rect_stroke(rect, 12, Stroke::new(2.0, stroke), StrokeKind::Inside);
    p.text(rect.center(), Align2::CENTER_CENTER, text, font, fg);
    resp.on_hover_cursor(CursorIcon::PointingHand)
}
