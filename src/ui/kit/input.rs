//! Campos de texto, checkbox, toggle, combo estilizado e stepper.

use crate::ui::icons;
use crate::ui::theme::{self, font_body, font_body_semi, font_mono_bold};
use eframe::egui::{
    Align2, CursorIcon, Frame, Margin, Pos2, Rect, Response, RichText, Sense, Stroke, StrokeKind,
    TextEdit, Ui, Vec2,
};

const FIELD_H: f32 = 44.0;

struct FieldShell {
    rect: Rect,
    tid: egui::Id,
}

fn field_shell(
    ui: &mut Ui,
    id_salt: &str,
    label: &str,
    error: Option<&str>,
    icon: Option<&str>,
) -> FieldShell {
    let t = theme::current_ui(ui);
    if !label.is_empty() {
        super::card::field_label(ui, label);
        ui.add_space(2.0);
    }
    let width = ui.available_width();
    let tid = ui.scope_id().with(("tf", id_salt));
    let focused = ui.memory(|m| m.has_focus(tid));
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, FIELD_H), Sense::hover());
    let painter = ui.painter();
    if focused {
        painter.rect_filled(rect.translate(Vec2::new(4.0, 4.0)), 14, t.shadow_cyan);
    }
    painter.rect_filled(rect, 14, t.field);
    let border = if focused {
        t.cyan
    } else if error.is_some() {
        t.danger
    } else {
        t.line
    };
    painter.rect_stroke(rect, 14, Stroke::new(2.0, border), StrokeKind::Inside);
    if let Some(ic) = icon {
        let r = Rect::from_center_size(
            Pos2::new(rect.left() + 22.0, rect.center().y),
            Vec2::splat(17.0),
        );
        icons::paint_icon(ui, ic, r, if focused { t.cyan } else { t.faint });
    }
    if let Some(err) = error {
        ui.add_space(2.0);
        ui.label(RichText::new(err).font(font_body(12.5)).color(t.danger));
    }
    FieldShell { rect, tid }
}

fn edit_rect(shell: &FieldShell, left_pad: f32, right_pad: f32) -> Rect {
    Rect::from_min_size(
        Pos2::new(shell.rect.left() + left_pad, shell.rect.top() + 5.0),
        Vec2::new(shell.rect.width() - left_pad - right_pad, FIELD_H - 10.0),
    )
}

/// Campo de texto com label mono, foco ciano e sombra dura.
#[allow(clippy::too_many_arguments)]
pub(crate) fn text_field(
    ui: &mut Ui,
    id_salt: &str,
    label: &str,
    value: &mut String,
    hint: &str,
    error: Option<&str>,
    icon: Option<&str>,
    enabled: bool,
) -> Response {
    let t = theme::current_ui(ui);
    let shell = field_shell(ui, id_salt, label, error, icon);
    let pad_l = if icon.is_some() { 42.0 } else { 14.0 };
    let r = edit_rect(&shell, pad_l, 12.0);
    ui.put(
        r,
        TextEdit::singleline(value)
            .id(shell.tid)
            .frame(Frame::new())
            .hint_text(RichText::new(hint).font(font_body(14.0)).color(t.faint))
            .font(font_body(15.0))
            .text_color(t.text)
            .margin(Margin::symmetric(0, 8))
            .desired_width(f32::INFINITY)
            .interactive(enabled),
    )
}

/// Campo de password com botão olho (mostrar/ocultar).
pub(crate) fn password_field(
    ui: &mut Ui,
    id_salt: &str,
    label: &str,
    value: &mut String,
    hint: &str,
    shown: &mut bool,
) -> Response {
    let t = theme::current_ui(ui);
    let shell = field_shell(ui, id_salt, label, None, Some("key"));
    let r = edit_rect(&shell, 42.0, 46.0);
    let resp = ui.put(
        r,
        TextEdit::singleline(value)
            .id(shell.tid)
            .frame(Frame::new())
            .password(!*shown)
            .hint_text(RichText::new(hint).font(font_body(14.0)).color(t.faint))
            .font(font_body(15.0))
            .text_color(t.text)
            .margin(Margin::symmetric(0, 8))
            .desired_width(f32::INFINITY),
    );
    let eye_rect = Rect::from_center_size(
        Pos2::new(shell.rect.right() - 24.0, shell.rect.center().y),
        Vec2::splat(30.0),
    );
    let eye_resp = ui
        .interact(
            eye_rect,
            ui.scope_id().with(("eye", id_salt)),
            Sense::click(),
        )
        .on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(if *shown {
            "Ocultar chave"
        } else {
            "Mostrar chave"
        });
    if eye_resp.clicked() {
        *shown = !*shown;
    }
    let ic = Rect::from_center_size(eye_rect.center(), Vec2::splat(18.0));
    icons::paint_icon(
        ui,
        if *shown { "eye-off" } else { "eye" },
        ic,
        if eye_resp.hovered() { t.cyan } else { t.muted },
    );
    resp
}

/// Checkbox gordo: caixa 26px, borda 2px, check amarelo quando marcada.
pub(crate) fn checkbox(ui: &mut Ui, checked: &mut bool, label: &str) -> Response {
    let t = theme::current_ui(ui);
    let font = font_body(15.0);
    let tw = ui
        .painter()
        .layout_no_wrap(label.to_string(), font.clone(), t.text)
        .size()
        .x;
    let w = 26.0 + 10.0 + tw;
    let (rect, mut resp) = ui.allocate_exact_size(Vec2::new(w, 28.0), Sense::click());
    let box_rect = Rect::from_min_size(
        Pos2::new(rect.left(), rect.center().y - 13.0),
        Vec2::splat(26.0),
    );
    let hover = resp.hovered();
    let p = ui.painter();
    p.rect_filled(box_rect, 8, t.field);
    let border = if *checked {
        t.accent_text
    } else if hover {
        t.line_strong
    } else {
        t.line
    };
    p.rect_stroke(box_rect, 8, Stroke::new(2.0, border), StrokeKind::Inside);
    if *checked {
        let ic = Rect::from_center_size(box_rect.center(), Vec2::splat(18.0));
        icons::paint_icon(ui, "check", ic, t.accent_text);
    }
    p.text(
        Pos2::new(box_rect.right() + 10.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        font,
        t.text,
    );
    if resp.clicked() {
        *checked = !*checked;
        resp.mark_changed();
    }
    resp.on_hover_cursor(CursorIcon::PointingHand)
}

/// Toggle (switch) com knob animado. Label à direita, hint opcional por baixo.
pub(crate) fn toggle(ui: &mut Ui, checked: &mut bool, label: &str, hint: &str) -> Response {
    let t = theme::current_ui(ui);
    let font = font_body_semi(14.0);
    let tw = ui
        .painter()
        .layout_no_wrap(label.to_string(), font.clone(), t.text)
        .size()
        .x;
    let has_hint = !hint.is_empty();
    let h = if has_hint { 40.0 } else { 30.0 };
    let w = 48.0 + 12.0 + tw.max(200.0);
    let (rect, mut resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click());
    let track = Rect::from_min_size(
        Pos2::new(rect.left(), rect.center().y - 13.0),
        Vec2::new(48.0, 26.0),
    );
    let anim = theme::animations_enabled(ui.ctx());
    let k = if anim {
        ui.ctx()
            .animate_bool_with_time(resp.id.with("tgl"), *checked, 0.16)
    } else if *checked {
        1.0
    } else {
        0.0
    };
    let track_fill = if *checked { t.cyan } else { t.field };
    let border = if *checked { t.cyan } else { t.line_strong };
    let p = ui.painter();
    p.rect_filled(track, 13, track_fill);
    p.rect_stroke(track, 13, Stroke::new(2.0, border), StrokeKind::Inside);
    let cx = track.left() + 13.0 + k * (48.0 - 26.0);
    let knob = if *checked { t.ink_on(t.cyan) } else { t.muted };
    p.circle_filled(Pos2::new(cx, track.center().y), 8.5, knob);
    p.text(
        Pos2::new(
            track.right() + 12.0,
            rect.center().y - if has_hint { 8.0 } else { 0.0 },
        ),
        Align2::LEFT_CENTER,
        label,
        font,
        t.text,
    );
    if has_hint {
        p.text(
            Pos2::new(track.right() + 12.0, rect.center().y + 10.0),
            Align2::LEFT_CENTER,
            hint,
            font_body(12.0),
            t.faint,
        );
    }
    if resp.clicked() {
        *checked = !*checked;
        resp.mark_changed();
    }
    resp.on_hover_cursor(CursorIcon::PointingHand)
}

/// ComboBox estilizado (usa os visuals do tema para o popup).
pub(crate) fn combo<R>(
    ui: &mut Ui,
    id_salt: &str,
    selected: &str,
    width: f32,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> egui::InnerResponse<Option<R>> {
    let t = theme::current_ui(ui);
    egui::ComboBox::from_id_salt(id_salt)
        .selected_text(
            RichText::new(selected)
                .font(font_body_semi(14.0))
                .color(t.text),
        )
        .width(width)
        .show_ui(ui, add_contents)
}

/// Stepper numérico: [-] valor [+] com label e sufixo.
pub(crate) fn stepper(
    ui: &mut Ui,
    label: &str,
    value: &mut u64,
    min: u64,
    max: u64,
    step: u64,
    suffix: &str,
) -> bool {
    let t = theme::current_ui(ui);
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(label)
                .font(font_body_semi(14.0))
                .color(t.text),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let can_inc = *value < max;
            let r_plus = super::button::icon_button(
                ui,
                "plus",
                "+",
                super::button::Variant::Outline,
                can_inc,
            );
            if r_plus.clicked() {
                *value = (*value + step).min(max);
                changed = true;
            }
            ui.allocate_ui_with_layout(
                Vec2::new(64.0, 32.0),
                egui::Layout::centered_and_justified(egui::Direction::LeftToRight),
                |ui| {
                    let txt = if suffix.is_empty() {
                        value.to_string()
                    } else {
                        format!("{value}{suffix}")
                    };
                    ui.label(
                        RichText::new(txt)
                            .font(font_mono_bold(14.0))
                            .color(t.accent_text),
                    );
                },
            );
            let can_dec = *value > min;
            let r_minus = super::button::icon_button(
                ui,
                "minus",
                "-",
                super::button::Variant::Outline,
                can_dec,
            );
            if r_minus.clicked() {
                *value = value.saturating_sub(step).max(min);
                changed = true;
            }
        });
    });
    changed
}
