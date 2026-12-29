//! Doodles desenhados à mão (rabiscos, setas, estrelas), estado vazio e anotações.

use crate::ui::theme::{self, font_body, font_display, font_hand};
use eframe::egui::{
    Color32, CornerRadius, Pos2, Rect, Response, RichText, Sense, Shape, Stroke, Ui, Vec2,
};

/// Rabisco sinusoidal horizontal.
pub(crate) fn squiggle(
    painter: &egui::Painter,
    start: Pos2,
    width: f32,
    color: Color32,
    stroke: f32,
) {
    let n = ((width / 4.0).max(8.0)) as usize;
    let pts: Vec<Pos2> = (0..=n)
        .map(|i| {
            let x = start.x + width * (i as f32 / n as f32);
            let y = start.y + (i as f32 * 0.9).sin() * 3.0;
            Pos2::new(x, y)
        })
        .collect();
    painter.add(Shape::line(pts, Stroke::new(stroke, color)));
}

/// Estrela de 4 pontas.
pub(crate) fn star(painter: &egui::Painter, center: Pos2, r: f32, color: Color32) {
    let s = Stroke::new(2.0, color);
    painter.line_segment([center - Vec2::new(r, 0.0), center + Vec2::new(r, 0.0)], s);
    painter.line_segment([center - Vec2::new(0.0, r), center + Vec2::new(0.0, r)], s);
    let d = r * 0.45;
    painter.line_segment(
        [center - Vec2::new(d, d), center + Vec2::new(d, d)],
        Stroke::new(1.4, color),
    );
    painter.line_segment(
        [center - Vec2::new(d, -d), center + Vec2::new(d, -d)],
        Stroke::new(1.4, color),
    );
}

/// Seta curva (bezier quadrática) com ponta.
pub(crate) fn curved_arrow(
    painter: &egui::Painter,
    from: Pos2,
    to: Pos2,
    bend: Vec2,
    color: Color32,
) {
    let ctrl = (from + to.to_vec2()) / 2.0 + bend;
    let n = 20;
    let pts: Vec<Pos2> = (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32;
            let a = from.to_vec2() * (1.0 - t) * (1.0 - t);
            let b = ctrl.to_vec2() * 2.0 * (1.0 - t) * t;
            let c = to.to_vec2() * t * t;
            (a + b + c).to_pos2()
        })
        .collect();
    painter.add(Shape::line(pts.clone(), Stroke::new(2.2, color)));
    if pts.len() >= 2 {
        let tip = pts[pts.len() - 1];
        let prev = pts[pts.len() - 3];
        let dir = (tip - prev).normalized();
        let rot = egui::emath::Rot2::from_angle(0.5);
        let len = 9.0;
        painter.line_segment([tip, tip - rot * dir * len], Stroke::new(2.2, color));
        painter.line_segment(
            [tip, tip - rot.inverse() * dir * len],
            Stroke::new(2.2, color),
        );
    }
}

/// Retângulo tracejado com cantos arredondados (para empty states).
pub(crate) fn dashed_rect(painter: &egui::Painter, rect: Rect, radius: f32, stroke: Stroke) {
    let r = radius.min(rect.width() / 2.0).min(rect.height() / 2.0);
    let mut pts: Vec<Pos2> = Vec::new();
    let arc = |cx: f32, cy: f32, start: f32, pts: &mut Vec<Pos2>| {
        let n = 6;
        for i in 0..=n {
            let a = start + (i as f32 / n as f32) * std::f32::consts::FRAC_PI_2;
            pts.push(Pos2::new(cx + a.cos() * r, cy + a.sin() * r));
        }
    };
    // começa no topo-esquerda (fim do arco) e percorre no sentido horário
    pts.push(Pos2::new(rect.left() + r, rect.top()));
    pts.push(Pos2::new(rect.right() - r, rect.top()));
    arc(
        rect.right() - r,
        rect.top() + r,
        -std::f32::consts::FRAC_PI_2,
        &mut pts,
    );
    pts.push(Pos2::new(rect.right(), rect.bottom() - r));
    arc(rect.right() - r, rect.bottom() - r, 0.0, &mut pts);
    pts.push(Pos2::new(rect.left() + r, rect.bottom()));
    arc(
        rect.left() + r,
        rect.bottom() - r,
        std::f32::consts::FRAC_PI_2,
        &mut pts,
    );
    pts.push(Pos2::new(rect.left(), rect.top() + r));
    arc(
        rect.left() + r,
        rect.top() + r,
        std::f32::consts::PI,
        &mut pts,
    );

    let dash = 10.0;
    let gap = 7.0;
    let mut draw = true;
    let mut remaining: f32 = dash;
    for w in pts.windows(2) {
        let (a, b) = (w[0], w[1]);
        let seg_len = (b - a).length();
        if seg_len <= f32::EPSILON {
            continue;
        }
        let dir = (b - a) / seg_len;
        let mut traveled = 0.0;
        while traveled < seg_len {
            let step = remaining.min(seg_len - traveled);
            if draw {
                painter.line_segment([a + dir * traveled, a + dir * (traveled + step)], stroke);
            }
            traveled += step;
            remaining -= step;
            if remaining <= 0.001 {
                draw = !draw;
                remaining = if draw { dash } else { gap };
            }
        }
    }
}

/// Nota manuscrita (texto em Gochi Hand).
pub(crate) fn annotation(ui: &mut Ui, text: &str, color: Color32) -> Response {
    ui.label(RichText::new(text).font(font_hand(16.0)).color(color))
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Doodle {
    ArrowUp,
    Sparkles,
    Wave,
}

/// Painel tracejado com título display, nota manuscrita e doodle.
pub(crate) fn empty_state(ui: &mut Ui, title: &str, body: &str, doodle: Doodle) {
    let t = theme::current_ui(ui);
    let width = ui.available_width();
    let height = 196.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    let p = ui.painter();
    dashed_rect(p, rect.shrink(2.0), 24.0, Stroke::new(2.0, t.line_strong));
    let cx = rect.center().x;
    match doodle {
        Doodle::Sparkles => {
            star(p, Pos2::new(cx - 120.0, rect.top() + 46.0), 9.0, t.pink_ink);
            star(p, Pos2::new(cx + 130.0, rect.top() + 62.0), 7.0, t.cyan);
            star(p, Pos2::new(cx + 90.0, rect.bottom() - 42.0), 6.0, t.yellow);
        }
        Doodle::Wave => {
            squiggle(
                p,
                Pos2::new(cx - 70.0, rect.bottom() - 38.0),
                140.0,
                t.cyan,
                2.5,
            );
        }
        Doodle::ArrowUp => {
            curved_arrow(
                p,
                Pos2::new(cx + 130.0, rect.top() + 44.0),
                Pos2::new(cx + 60.0, rect.top() + 14.0),
                Vec2::new(10.0, -26.0),
                t.pink_ink,
            );
            star(p, Pos2::new(cx - 130.0, rect.top() + 50.0), 8.0, t.yellow);
        }
    }
    let title_galley = p.layout_no_wrap(title.to_string(), font_display(22.0), t.accent_text);
    let tw = title_galley.size().x;
    let ty = rect.center().y - 28.0;
    p.galley(
        Pos2::new(cx - tw / 2.0, ty - title_galley.size().y / 2.0),
        title_galley,
        t.accent_text,
    );
    let body_galley = p.layout(
        body.to_string(),
        font_hand(16.5),
        t.cyan,
        (width - 80.0).max(120.0),
    );
    let bw = body_galley.size().x;
    let bh = body_galley.size().y;
    p.galley(
        Pos2::new(cx - bw / 2.0, ty + 22.0 - bh / 2.0 + 8.0),
        body_galley,
        t.cyan,
    );
}

/// Carta de toast (usado pelo shell): fundo amarelo, sombra rosa, texto escuro.
pub(crate) fn toast_card(ui: &mut Ui, text: &str, accent: Color32) {
    let t = theme::current_ui(ui);
    let frame = egui::Frame::new()
        .fill(t.yellow)
        .stroke(Stroke::new(2.0, t.sticker_stroke(t.yellow)))
        .corner_radius(CornerRadius::same(14))
        .inner_margin(egui::Margin::symmetric(16, 12))
        .shadow(egui::epaint::Shadow {
            offset: [5, 5],
            blur: 0,
            spread: 0,
            color: t.shadow_pink,
        });
    frame.show(ui, |ui| {
        ui.set_max_width(360.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            let (r, _) = ui.allocate_exact_size(Vec2::splat(18.0), Sense::hover());
            crate::ui::icons::paint_icon(ui, "sparkles", r, accent);
            ui.add(
                egui::Label::new(
                    RichText::new(text)
                        .font(font_body(14.0))
                        .color(t.ink_on(t.yellow)),
                )
                .wrap(),
            );
        });
    });
}
