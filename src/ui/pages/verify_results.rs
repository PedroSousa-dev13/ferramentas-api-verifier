//! Componentes de resultados da página Verificar: estatísticas, progresso, lista e exportação.

use crate::app::ApiVerifierApp;
use crate::core::i18n::{fmt1, fmt2, status_label, tr};
use crate::core::provider::ProbeStatus;
use crate::ui::kit::{
    card, card_title, chip, progress_bar, stat_card, sticker_button, text_field, ButtonSize,
    CardTone, Variant,
};
use crate::ui::theme::{self, font_body, font_display, font_mono, font_mono_bold};
use eframe::egui::{self, Align, Frame, Label, Layout, Margin, RichText, Ui};

pub(crate) fn stats_row(app: &ApiVerifierApp, ui: &mut Ui) {
    let t = theme::current_ui(ui);
    let total = app.probe_results.len();
    let ok = app
        .probe_results
        .iter()
        .filter(|r| r.status == ProbeStatus::Ok)
        .count();
    let fail = app
        .probe_results
        .iter()
        .filter(|r| {
            matches!(
                r.status,
                ProbeStatus::Deprecated | ProbeStatus::ProviderError | ProbeStatus::NoPermission
            )
        })
        .count();
    let rl = app
        .probe_results
        .iter()
        .filter(|r| r.status == ProbeStatus::RateLimited)
        .count();
    let done: Vec<_> = app
        .probe_results
        .iter()
        .filter(|r| r.status != ProbeStatus::Pending)
        .collect();
    let avg = if done.is_empty() {
        0
    } else {
        done.iter().map(|r| r.latency_ms).sum::<u128>() / done.len() as u128
    };
    ui.columns(5, |cols| {
        stat_card(
            &mut cols[0],
            tr(app.lang, "stat_total"),
            &total.to_string(),
            t.text,
        );
        stat_card(
            &mut cols[1],
            tr(app.lang, "stat_ok"),
            &ok.to_string(),
            t.success,
        );
        stat_card(
            &mut cols[2],
            tr(app.lang, "stat_fail"),
            &fail.to_string(),
            t.pink_ink,
        );
        stat_card(
            &mut cols[3],
            tr(app.lang, "stat_ratelimit"),
            &rl.to_string(),
            t.accent_text,
        );
        stat_card(
            &mut cols[4],
            tr(app.lang, "stat_latency"),
            &format!("{avg} ms"),
            t.cyan,
        );
    });
}

pub(crate) fn progress_section(app: &ApiVerifierApp, ui: &mut Ui) {
    let t = theme::current_ui(ui);
    let total = app.probe_results.len();
    let done = app
        .probe_results
        .iter()
        .filter(|r| r.status != ProbeStatus::Pending)
        .count();
    let label = fmt2(app.lang, "progress_label", done, total);
    progress_bar(ui, done as f32, total as f32, &label);
    let rl = app
        .probe_results
        .iter()
        .filter(|r| r.status == ProbeStatus::RateLimited)
        .count();
    if rl > 0 {
        ui.add_space(4.0);
        crate::ui::kit::annotation(
            ui,
            &format!("⚠ {}", fmt1(app.lang, "rate_limit_note", rl)),
            t.pink_ink,
        );
    }
}

pub(crate) fn results_section(app: &mut ApiVerifierApp, ui: &mut Ui) {
    let lang = app.lang;
    let t = theme::current_ui(ui);
    card(ui, CardTone::Night, |ui| {
        ui.horizontal(|ui| {
            card_title(ui, "list-filter", tr(lang, "heading_results"));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if sticker_button(
                    ui,
                    Variant::Outline,
                    ButtonSize::Sm,
                    tr(lang, "export_json"),
                    Some("file-json"),
                    false,
                    true,
                )
                .clicked()
                {
                    export_json(app);
                }
                if sticker_button(
                    ui,
                    Variant::Outline,
                    ButtonSize::Sm,
                    tr(lang, "export_csv"),
                    Some("download"),
                    false,
                    true,
                )
                .clicked()
                {
                    export_csv(app);
                }
            });
        });
        ui.add_space(10.0);
        text_field(
            ui,
            "result_filter",
            "",
            &mut app.filter_text,
            tr(lang, "filter_hint"),
            None,
            Some("search"),
            true,
        );
        ui.add_space(8.0);

        // chips de estado com contagem
        ui.horizontal_wrapped(|ui| {
            let total = app.probe_results.len();
            if chip(
                ui,
                app.status_filter.is_none(),
                tr(lang, "filter_all"),
                Some(total),
            )
            .clicked()
            {
                app.status_filter = None;
            }
            for s in [
                ProbeStatus::Ok,
                ProbeStatus::RateLimited,
                ProbeStatus::Deprecated,
                ProbeStatus::NoPermission,
                ProbeStatus::ProviderError,
                ProbeStatus::Inconclusive,
            ] {
                let c = app.probe_results.iter().filter(|r| r.status == s).count();
                if chip(
                    ui,
                    app.status_filter == Some(s),
                    status_label(lang, s),
                    Some(c),
                )
                .clicked()
                {
                    app.status_filter = if app.status_filter == Some(s) {
                        None
                    } else {
                        Some(s)
                    };
                }
            }
        });
        ui.add_space(8.0);

        let needle = app.filter_text.to_lowercase();
        let rows: Vec<_> = app
            .probe_results
            .iter()
            .filter(|r| {
                let status_txt = status_label(lang, r.status).to_lowercase();
                (needle.is_empty()
                    || r.model.to_lowercase().contains(&needle)
                    || status_txt.contains(&needle)
                    || r.error.to_lowercase().contains(&needle))
                    && app.status_filter.map(|s| r.status == s).unwrap_or(true)
            })
            .cloned()
            .collect();

        if rows.is_empty() {
            ui.add_space(10.0);
            ui.label(RichText::new("—").font(font_mono(13.0)).color(t.faint));
        }
        for (idx, r) in rows.iter().enumerate() {
            let bg = if idx % 2 == 0 {
                t.surface_hi
            } else {
                t.surface
            };
            Frame::new()
                .fill(bg)
                .corner_radius(10)
                .inner_margin(Margin::symmetric(12, 6))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.set_min_height(28.0);
                        let model_w = (ui.available_width() * 0.42).clamp(160.0, 420.0);
                        ui.allocate_ui_with_layout(
                            egui::vec2(model_w, 24.0),
                            Layout::left_to_right(Align::Center),
                            |ui| {
                                ui.add(
                                    Label::new(
                                        RichText::new(&r.model).font(font_mono(13.0)).color(t.text),
                                    )
                                    .truncate(),
                                );
                            },
                        );
                        crate::ui::kit::status_badge(ui, r.status, status_label(lang, r.status));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(
                                RichText::new(format!("{} ms", r.latency_ms))
                                    .font(font_mono_bold(12.5))
                                    .color(t.muted),
                            );
                            if !r.error.is_empty() {
                                let er = ui.add(
                                    Label::new(
                                        RichText::new(&r.error)
                                            .font(font_body(12.5))
                                            .color(t.faint),
                                    )
                                    .truncate(),
                                );
                                er.on_hover_text(&r.error);
                            }
                        });
                    });
                });
        }
        let _ = font_display(12.0);
    });
}

fn export_json(app: &mut ApiVerifierApp) {
    let lang = app.lang;
    if let Some(path) = rfd::FileDialog::new()
        .set_file_name("results.json")
        .add_filter("JSON", &["json"])
        .save_file()
    {
        let mut arr = String::from("[\n");
        for (i, r) in app.probe_results.iter().enumerate() {
            arr.push_str(&format!(
                "  {{\"model\":\"{}\",\"status\":\"{}\",\"latency_ms\":{},\"error\":\"{}\"}}",
                json_escape(&r.model),
                r.status.label(),
                r.latency_ms,
                json_escape(&r.error)
            ));
            if i + 1 < app.probe_results.len() {
                arr.push(',');
            }
            arr.push('\n');
        }
        arr.push(']');
        match std::fs::write(&path, arr) {
            Ok(_) => {
                let msg = fmt1(lang, "exported", path.display());
                app.status = msg.clone();
                app.toast(msg);
            }
            Err(e) => {
                let msg = fmt1(lang, "export_error", e);
                app.status = msg.clone();
                app.toast(msg);
            }
        }
    }
}

fn export_csv(app: &mut ApiVerifierApp) {
    let lang = app.lang;
    if let Some(path) = rfd::FileDialog::new()
        .set_file_name("results.csv")
        .add_filter("CSV", &["csv"])
        .save_file()
    {
        let mut w = String::from("model,status,latency_ms,error\n");
        for r in &app.probe_results {
            w.push_str(&format!(
                "{},{},{},{}\n",
                csv_escape(&r.model),
                r.status.label(),
                r.latency_ms,
                csv_escape(&r.error)
            ));
        }
        match std::fs::write(&path, w) {
            Ok(_) => {
                let msg = fmt1(lang, "exported", path.display());
                app.status = msg.clone();
                app.toast(msg);
            }
            Err(e) => {
                let msg = fmt1(lang, "export_error", e);
                app.status = msg.clone();
                app.toast(msg);
            }
        }
    }
}

fn csv_escape(s: &str) -> String {
    if s.contains(',') || s.contains('"') || s.contains('\n') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

fn json_escape(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
}
