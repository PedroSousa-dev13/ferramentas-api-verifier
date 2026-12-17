//! Página Histórico: lista de runs + detalhe do run selecionado.

use crate::app::ApiVerifierApp;
use crate::core::i18n::{status_label, tr};
use crate::store::db::{load_run_details, RunRecord};
use crate::ui::kit::{
    badge, card, card_title, empty_state, section_heading, status_badge, CardTone, Doodle, Tone,
};
use crate::ui::theme::{self, font_body, font_display, font_mono, font_mono_bold};
use eframe::egui::{
    self, Align, Align2, CursorIcon, Frame, Layout, Margin, Pos2, RichText, ScrollArea, Sense,
    Stroke, Ui, Vec2,
};

pub(crate) fn format_ts(ts: &str) -> String {
    if let Ok(secs) = ts.parse::<i64>() {
        if let Some(dt) = chrono::DateTime::from_timestamp(secs, 0) {
            return dt
                .with_timezone(&chrono::Local)
                .format("%d/%m/%Y %H:%M")
                .to_string();
        }
    }
    ts.to_string()
}

pub(crate) fn mini_progress(ui: &mut Ui, ok: i64, total: i64, width: f32) {
    let t = theme::current_ui(ui);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 8.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, 4, t.field);
    p.rect_stroke(rect, 4, Stroke::new(1.5, t.line), egui::StrokeKind::Inside);
    let frac = if total > 0 {
        (ok as f32 / total as f32).clamp(0.0, 1.0)
    } else {
        0.0
    };
    if frac > 0.0 {
        let fill = egui::Rect::from_min_size(
            rect.min + Vec2::splat(2.0),
            Vec2::new((rect.width() - 4.0) * frac, rect.height() - 4.0),
        );
        p.rect_filled(fill, 3, t.success);
    }
}

pub(crate) fn show(app: &mut ApiVerifierApp, ui: &mut Ui) {
    let t = theme::current_ui(ui);
    let lang = app.lang;
    section_heading(
        ui,
        tr(lang, "kicker_history"),
        tr(lang, "nav_history"),
        None,
    );
    ui.add_space(12.0);
    if app.runs.is_empty() {
        empty_state(
            ui,
            tr(lang, "history_empty_title"),
            tr(lang, "history_empty_body"),
            Doodle::Sparkles,
        );
        return;
    }
    let runs: Vec<RunRecord> = app.runs.clone();
    ui.columns(2, |cols| {
        ScrollArea::vertical()
            .id_salt("history_runs")
            .auto_shrink([false, false])
            .show(&mut cols[0], |ui| {
                for r in &runs {
                    let selected = app.selected_run == Some(r.id);
                    let stroke = if selected { t.yellow } else { t.line };
                    let fill = if selected { t.surface_hi } else { t.surface };
                    let ir = Frame::new()
                        .fill(fill)
                        .stroke(Stroke::new(2.0, stroke))
                        .corner_radius(16)
                        .inner_margin(Margin::symmetric(14, 10))
                        .show(ui, |ui| {
                            ui.set_min_width(ui.available_width());
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(&r.provider)
                                        .font(font_display(16.0))
                                        .color(t.accent_text),
                                );
                                ui.label(
                                    RichText::new(format!("#{}", r.id))
                                        .font(font_mono(11.5))
                                        .color(t.faint),
                                );
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    ui.label(
                                        RichText::new(format_ts(&r.started_at))
                                            .font(font_mono(11.0))
                                            .color(t.faint),
                                    );
                                });
                            });
                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                let tone = if r.ok_count == r.total && r.total > 0 {
                                    Tone::Success
                                } else {
                                    Tone::Pink
                                };
                                badge(ui, tone, &format!("{}/{} OK", r.ok_count, r.total));
                                mini_progress(ui, r.ok_count, r.total, 110.0);
                            });
                        });
                    let resp = ui.interact(
                        ir.response.rect,
                        ui.scope_id().with(("run_row", r.id)),
                        Sense::click(),
                    );
                    if resp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    if resp.clicked() {
                        app.selected_run = Some(r.id);
                        app.run_details = load_run_details(r.id).unwrap_or_default();
                    }
                    ui.add_space(8.0);
                }
            });

        // detalhe
        let details = app.run_details.clone();
        ScrollArea::vertical()
            .id_salt("history_details")
            .auto_shrink([false, false])
            .show(&mut cols[1], |ui| {
                card(ui, CardTone::Night, |ui| {
                    ui.set_min_width(ui.available_width());
                    let title = match app.selected_run {
                        Some(id) => format!("{} #{}", tr(lang, "history_detail"), id),
                        None => tr(lang, "history_detail").to_string(),
                    };
                    card_title(ui, "clock", &title);
                    ui.add_space(8.0);
                    if details.is_empty() {
                        crate::ui::kit::annotation(ui, tr(lang, "history_select_hint"), t.cyan);
                    } else {
                        for (idx, d) in details.iter().enumerate() {
                            let bg = if idx % 2 == 0 {
                                t.surface_hi
                            } else {
                                t.surface
                            };
                            Frame::new()
                                .fill(bg)
                                .corner_radius(10)
                                .inner_margin(Margin::symmetric(10, 5))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        let mr = ui.add(
                                            egui::Label::new(
                                                RichText::new(&d.model)
                                                    .font(font_mono(12.5))
                                                    .color(t.text),
                                            )
                                            .truncate(),
                                        );
                                        if !d.error.is_empty() {
                                            mr.on_hover_text(&d.error);
                                        }
                                        ui.with_layout(
                                            Layout::right_to_left(Align::Center),
                                            |ui| {
                                                ui.label(
                                                    RichText::new(format!("{} ms", d.latency_ms))
                                                        .font(font_mono_bold(11.5))
                                                        .color(t.muted),
                                                );
                                                status_badge(
                                                    ui,
                                                    d.status,
                                                    status_label(lang, d.status),
                                                );
                                            },
                                        );
                                    });
                                });
                        }
                        let _ = font_body(12.0);
                    }
                });
            });
    });
    let _ = (Align2::CENTER_CENTER, Pos2::ZERO);
}
