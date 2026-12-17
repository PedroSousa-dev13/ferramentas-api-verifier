//! Página Comparar: dois runs lado a lado com destaque das mudanças de estado.

use crate::app::ApiVerifierApp;
use crate::core::i18n::{fmt1, status_label, tr};
use crate::core::provider::ProbeStatus;
use crate::store::db::{load_run_details, RunDetail, RunRecord};
use crate::ui::kit::{
    badge, card, card_title, empty_state, section_heading, status_badge, CardTone, Doodle, Tone,
};
use crate::ui::pages::history::format_ts;
use crate::ui::theme::{self, font_body, font_mono, font_mono_bold};
use eframe::egui::{self, Align, Frame, Layout, Margin, RichText, ScrollArea, Ui};

pub(crate) fn show(app: &mut ApiVerifierApp, ui: &mut Ui) {
    let t = theme::current_ui(ui);
    let lang = app.lang;
    section_heading(
        ui,
        tr(lang, "kicker_compare"),
        tr(lang, "nav_compare"),
        None,
    );
    ui.add_space(12.0);
    if app.runs.len() < 2 {
        empty_state(
            ui,
            tr(lang, "compare_empty_title"),
            tr(lang, "compare_empty_body"),
            Doodle::Sparkles,
        );
        return;
    }
    let runs: Vec<RunRecord> = app.runs.clone();
    ui.columns(2, |cols| {
        picker(app, &mut cols[0], "a", tr(lang, "run_a"), &runs);
        picker(app, &mut cols[1], "b", tr(lang, "run_b"), &runs);
    });
    ui.add_space(16.0);

    if app.diff_details_a.is_empty() || app.diff_details_b.is_empty() {
        crate::ui::kit::annotation(ui, tr(lang, "compare_pick"), t.cyan);
        return;
    }
    let a: Vec<RunDetail> = app.diff_details_a.clone();
    let b: Vec<RunDetail> = app.diff_details_b.clone();
    let mut models: Vec<String> = a.iter().map(|d| d.model.clone()).collect();
    for d in &b {
        if !models.contains(&d.model) {
            models.push(d.model.clone());
        }
    }
    let changes = models
        .iter()
        .filter(|m| {
            let x = a.iter().find(|d| d.model == **m);
            let y = b.iter().find(|d| d.model == **m);
            match (x, y) {
                (Some(x), Some(y)) => x.status != y.status,
                _ => true,
            }
        })
        .count();

    card(ui, CardTone::Yellow, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal(|ui| {
            card_title(ui, "git-compare", tr(lang, "nav_compare"));
            badge(ui, Tone::Yellow, &fmt1(lang, "compare_changes", changes));
        });
        ui.add_space(8.0);
        ScrollArea::vertical()
            .id_salt("compare_list")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                for (idx, m) in models.iter().enumerate() {
                    let x = a.iter().find(|d| d.model == *m);
                    let y = b.iter().find(|d| d.model == *m);
                    let (kind, changed) = match (x, y) {
                        (Some(x), Some(y)) if x.status != y.status => {
                            (Some(tr(lang, "compare_changed")), true)
                        }
                        (Some(_), Some(_)) => (None, false),
                        (None, Some(_)) => (Some(tr(lang, "compare_added")), true),
                        (Some(_), None) => (Some(tr(lang, "compare_removed")), true),
                        (None, None) => (None, false),
                    };
                    let bg = if idx % 2 == 0 {
                        t.surface_hi
                    } else {
                        t.surface
                    };
                    Frame::new()
                        .fill(bg)
                        .corner_radius(10)
                        .inner_margin(Margin::symmetric(10, 6))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.set_min_height(28.0);
                                let model_w = (ui.available_width() * 0.34).clamp(140.0, 340.0);
                                ui.allocate_ui_with_layout(
                                    egui::vec2(model_w, 24.0),
                                    Layout::left_to_right(Align::Center),
                                    |ui| {
                                        ui.add(
                                            egui::Label::new(
                                                RichText::new(m)
                                                    .font(font_mono(12.5))
                                                    .color(t.text),
                                            )
                                            .truncate(),
                                        );
                                    },
                                );
                                if let Some(s) = x {
                                    status_badge(ui, s.status, status_label(lang, s.status));
                                } else {
                                    ui.label(
                                        RichText::new("—").font(font_mono(12.0)).color(t.faint),
                                    );
                                }
                                ui.label(
                                    RichText::new("→").font(font_mono_bold(12.5)).color(t.faint),
                                );
                                if let Some(s) = y {
                                    status_badge(ui, s.status, status_label(lang, s.status));
                                } else {
                                    ui.label(
                                        RichText::new("—").font(font_mono(12.0)).color(t.faint),
                                    );
                                }
                                if let Some(k) = kind {
                                    if changed {
                                        badge(ui, Tone::Yellow, k);
                                    } else {
                                        badge(ui, Tone::Muted, k);
                                    }
                                }
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    let lb = y.map(|s| s.latency_ms).unwrap_or(0);
                                    let la = x.map(|s| s.latency_ms).unwrap_or(0);
                                    ui.label(
                                        RichText::new(format!("{la} / {lb} ms"))
                                            .font(font_mono(11.5))
                                            .color(t.muted),
                                    );
                                });
                            });
                        });
                }
            });
    });
    let _ = (font_body(12.0), ProbeStatus::Ok);
}

fn picker(app: &mut ApiVerifierApp, ui: &mut Ui, id: &str, title: &str, runs: &[RunRecord]) {
    let t = theme::current_ui(ui);
    card(ui, CardTone::Night, |ui| {
        ui.set_min_width(ui.available_width());
        crate::ui::kit::card::field_label(ui, title);
        ui.add_space(4.0);
        let current = if id == "a" {
            app.diff_run_a
        } else {
            app.diff_run_b
        };
        let selected = current
            .and_then(|cid| runs.iter().find(|r| r.id == cid))
            .map(|r| format!("#{} {} · {}", r.id, r.provider, format_ts(&r.started_at)))
            .unwrap_or_else(|| "—".to_string());
        let mut chosen: Option<i64> = None;
        let width = ui.available_width();
        crate::ui::kit::combo(ui, &format!("diff_{id}"), &selected, width, |ui| {
            for r in runs {
                let mut val = current;
                let text = format!("#{} {} · {}", r.id, r.provider, format_ts(&r.started_at));
                if ui.selectable_value(&mut val, Some(r.id), text).changed() {
                    chosen = Some(r.id);
                }
            }
        });
        if let Some(cid) = chosen {
            if id == "a" {
                app.diff_run_a = Some(cid);
                app.diff_details_a = load_run_details(cid).unwrap_or_default();
            } else {
                app.diff_run_b = Some(cid);
                app.diff_details_b = load_run_details(cid).unwrap_or_default();
            }
        }
        let _ = t;
    });
}
