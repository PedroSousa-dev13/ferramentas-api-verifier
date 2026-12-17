//! Página Alertas: lista cronológica de mudanças de estado (de → para).

use crate::app::ApiVerifierApp;
use crate::core::i18n::{status_label, tr};
use crate::core::provider::ProbeStatus;
use crate::store::db::AlertRecord;
use crate::ui::kit::{badge, empty_state, section_heading, status_badge, Doodle, Tone};
use crate::ui::pages::history::format_ts;
use crate::ui::theme::{self, font_body, font_mono, font_mono_bold};
use eframe::egui::{self, Align, Frame, Layout, Margin, RichText, ScrollArea, Ui};

fn label_badge(ui: &mut Ui, stored: &str, lang: crate::core::i18n::Lang) {
    match ProbeStatus::from_label(stored) {
        Some(s) => {
            status_badge(ui, s, status_label(lang, s));
        }
        None => {
            badge(ui, Tone::Muted, stored);
        }
    }
}

pub(crate) fn show(app: &mut ApiVerifierApp, ui: &mut Ui) {
    let t = theme::current_ui(ui);
    let lang = app.lang;
    section_heading(ui, tr(lang, "kicker_alerts"), tr(lang, "nav_alerts"), None);
    ui.add_space(12.0);
    if app.alerts.is_empty() {
        empty_state(
            ui,
            tr(lang, "alerts_empty_title"),
            tr(lang, "alerts_empty_body"),
            Doodle::Wave,
        );
        return;
    }
    let alerts: Vec<AlertRecord> = app.alerts.clone();
    ScrollArea::vertical()
        .id_salt("alerts_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            for (idx, a) in alerts.iter().enumerate() {
                let bg = if idx % 2 == 0 { t.surface } else { t.bg };
                Frame::new()
                    .fill(bg)
                    .stroke(egui::Stroke::new(1.5, t.line))
                    .corner_radius(14)
                    .inner_margin(Margin::symmetric(14, 9))
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(format_ts(&a.ts))
                                    .font(font_mono(11.5))
                                    .color(t.faint),
                            );
                            ui.add_space(6.0);
                            ui.add(
                                egui::Label::new(
                                    RichText::new(&a.model).font(font_mono(13.0)).color(t.text),
                                )
                                .truncate(),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                label_badge(ui, &a.to_status, lang);
                                ui.label(
                                    RichText::new("→").font(font_mono_bold(13.0)).color(t.faint),
                                );
                                label_badge(ui, &a.from_status, lang);
                            });
                        });
                    });
                ui.add_space(6.0);
            }
        });
    let _ = font_body(12.0);
}
