//! Botão "sticker": borda 2px, raio 14, sombra dura deslocada; hover levanta, pressed achata.

use crate::ui::icons;
use crate::ui::theme::{self, font_display, Theme};
use eframe::egui::{
    self, Align2, Color32, CursorIcon, Pos2, Rect, Response, Sense, Shape, Stroke, StrokeKind, Ui,
    Vec2,
};

#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Variant {
    Primary,
    Cyan,
    Outline,
    Ghost,
    Danger,
}

#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Size {
    Sm,
    Md,
    Lg,
}

impl Size {
    fn height(self) -> f32 {
        match self {
            Size::Sm => 34.0,
            Size::Md => 44.0,
            Size::Lg => 52.0,
        }
    }
    fn font(self) -> f32 {
        match self {
            Size::Sm => 13.0,
            Size::Md => 15.0,
            Size::Lg => 17.0,
        }
    }
    fn pad(self) -> f32 {
        match self {
            Size::Sm => 12.0,
            Size::Md => 18.0,
            Size::Lg => 22.0,
        }
    }
}

struct Look {
    fill: Color32,
    text: Color32,
    stroke: Color32,
    shadow: Color32,
}

fn look(t: &Theme, v: Variant) -> Look {
    match v {
        Variant::Primary => Look {
            fill: t.yellow,
            text: t.ink_on(t.yellow),
            stroke: t.sticker_stroke(t.yellow),
            shadow: t.shadow_pink,
        },
        Variant::Cyan => Look {
            fill: t.cyan,
            text: t.ink_on(t.cyan),
            stroke: t.sticker_stroke(t.cyan),
            shadow: t.violet,
        },
        Variant::Outline => Look {
            fill: t.surface,
            text: t.text,
            stroke: t.line_strong,
            shadow: t.shadow_neutral,
        },
        Variant::Ghost => Look {
            fill: Color32::TRANSPARENT,
            text: t.muted,
            stroke: Color32::TRANSPARENT,
            shadow: Color32::TRANSPARENT,
        },
        Variant::Danger => Look {
            fill: t.danger_fill,
            text: t.ink_on(t.danger_fill),
            stroke: t.sticker_stroke(t.danger_fill),
            shadow: t.shadow_neutral,
        },
    }
}

/// Desenha um pequeno spinner em arco (para botões e estados de loading).
pub(crate) fn spinner(ui: &Ui, center: Pos2, radius: f32, color: Color32, width: f32) {
    let time = ui.input(|i| i.time) as f32;
    let start = (time * 5.0) % std::f32::consts::TAU;
    let n = 20;
    let pts: Vec<Pos2> = (0..=n)
        .map(|i| {
            let a = start + (i as f32 / n as f32) * (std::f32::consts::TAU * 0.72);
            center + egui::vec2(a.cos(), a.sin()) * radius
        })
        .collect();
    ui.painter()
        .add(Shape::line(pts, Stroke::new(width, color)));
    ui.ctx().request_repaint();
}

/// Botão sticker. Devolve o `Response` (já com hover cursor quando ativo).
pub(crate) fn sticker_button(
    ui: &mut Ui,
    variant: Variant,
    size: Size,
    label: &str,
    icon: Option<&str>,
    loading: bool,
    enabled: bool,
) -> Response {
    let t = theme::current_ui(ui);
    let lk = look(&t, variant);
    let h = size.height();
    let font = font_display(size.font());
    let text_w = ui
        .painter()
        .layout_no_wrap(label.to_string(), font.clone(), lk.text)
        .size()
        .x;
    let icon_sz = if icon.is_some() || loading {
        h * 0.42
    } else {
        0.0
    };
    let gap = if icon_sz > 0.0 && !label.is_empty() {
        8.0
    } else {
        0.0
    };
    let w = (text_w + icon_sz + gap + size.pad() * 2.0).max(h);

    let extra = 7.0;
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (alloc, mut resp) = ui.allocate_exact_size(Vec2::new(w, h + extra), sense);
    let id = resp.id;

    let anim = theme::animations_enabled(ui.ctx());
    let hover = if anim {
        ui.ctx()
            .animate_bool_with_time(id.with("hov"), resp.hovered() && enabled, 0.14)
    } else if resp.hovered() && enabled {
        1.0
    } else {
        0.0
    };
    let pressed = enabled && resp.is_pointer_button_down_on();
    let lift = if pressed { 1.0 } else { -hover };
    let shadow_off = if pressed { 1.0 } else { 4.0 + 2.0 * hover };
    let body = Rect::from_min_size(alloc.min + egui::vec2(0.0, lift), Vec2::new(w, h));

    let opacity = if enabled { 1.0 } else { 0.45 };
    let fill = t.dim(lk.fill, opacity);
    let text_col = t.dim(lk.text, opacity);
    let stroke_col = t.dim(lk.stroke, opacity);
    let shadow_col = t.dim(lk.shadow, opacity);

    let painter = ui.painter();
    if variant != Variant::Ghost && enabled {
        let sh = body.translate(Vec2::new(shadow_off, shadow_off));
        painter.rect_filled(sh, 14, shadow_col);
    }
    if variant != Variant::Ghost {
        painter.rect_filled(body, 14, fill);
        if stroke_col != Color32::TRANSPARENT {
            painter.rect_stroke(body, 14, Stroke::new(2.0, stroke_col), StrokeKind::Inside);
        }
    } else if hover > 0.0 {
        painter.rect_filled(body, 14, t.dim(t.surface_hi, hover * 0.8));
    }
    if resp.has_focus() && enabled {
        painter.rect_stroke(
            body.expand(2.0),
            16,
            Stroke::new(2.5, t.cyan),
            StrokeKind::Outside,
        );
    }

    // Conteúdo centrado: [ícone/spinner] + label
    let content_w = icon_sz + gap + text_w;
    let mut x = body.center().x - content_w / 2.0;
    if loading {
        spinner(
            ui,
            Pos2::new(x + icon_sz / 2.0, body.center().y),
            icon_sz * 0.38,
            text_col,
            2.2,
        );
        x += icon_sz + gap;
    } else if let Some(name) = icon {
        let r = Rect::from_min_size(
            Pos2::new(x, body.center().y - icon_sz / 2.0),
            Vec2::splat(icon_sz),
        );
        icons::paint_icon(ui, name, r, text_col);
        x += icon_sz + gap;
    }
    if !label.is_empty() {
        ui.painter().text(
            Pos2::new(x, body.center().y),
            Align2::LEFT_CENTER,
            label,
            font,
            text_col,
        );
    }
    if enabled {
        resp = resp.on_hover_cursor(CursorIcon::PointingHand);
    }
    resp
}

/// Botão só com ícone (quadrado), usado no header/rail.
pub(crate) fn icon_button(
    ui: &mut Ui,
    icon: &str,
    tooltip: &str,
    variant: Variant,
    enabled: bool,
) -> Response {
    let t = theme::current_ui(ui);
    let lk = look(&t, variant);
    let size = 36.0;
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), sense);
    let hover = resp.hovered() && enabled;
    let painter = ui.painter();
    let fill = match variant {
        Variant::Ghost => {
            if hover {
                t.surface_hi
            } else {
                Color32::TRANSPARENT
            }
        }
        _ => lk.fill,
    };
    painter.rect_filled(rect, 10, fill);
    if variant != Variant::Ghost && variant != Variant::Primary {
        painter.rect_stroke(
            rect,
            10,
            Stroke::new(2.0, if hover { t.line_strong } else { lk.stroke }),
            StrokeKind::Inside,
        );
    }
    let ic = Rect::from_center_size(rect.center(), Vec2::splat(18.0));
    icons::paint_icon(ui, icon, ic, lk.text);
    let resp = if enabled {
        resp.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        resp
    };
    resp.on_hover_text(tooltip)
}
