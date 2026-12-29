//! Página Definições: probe, rede, agendamento, cache, aparência e alertas.

use crate::app::ApiVerifierApp;
use crate::core::i18n::{tr, Lang};
use crate::core::provider::ProbeType;
use crate::ui::kit::card::{card_title, field_label};
use crate::ui::kit::{card, section_heading, select_chip, stepper, toggle, CardTone};
use crate::ui::theme::{self, font_body, font_hand, font_mono};
use eframe::egui::{RichText, ScrollArea, Ui};

pub(crate) fn show(app: &mut ApiVerifierApp, ui: &mut Ui) {
    let t = theme::current_ui(ui);
    let lang = app.lang;
    section_heading(
        ui,
        tr(lang, "kicker_settings"),
        tr(lang, "nav_settings"),
        None,
    );
    ui.add_space(12.0);
    ScrollArea::vertical()
        .id_salt("settings_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.columns(2, |cols| {
                // ---- Coluna esquerda ----
                card(&mut cols[0], CardTone::Night, |ui| {
                    ui.set_min_width(ui.available_width());
                    card_title(ui, "flask-conical", tr(lang, "group_probe"));
                    ui.add_space(10.0);
                    field_label(ui, tr(lang, "probe_type"));
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        if select_chip(
                            ui,
                            app.probe_type == ProbeType::Chat,
                            tr(lang, "probe_chat"),
                        )
                        .clicked()
                        {
                            app.probe_type = ProbeType::Chat;
                        }
                        if select_chip(
                            ui,
                            app.probe_type == ProbeType::Embeddings,
                            tr(lang, "probe_embeddings"),
                        )
                        .clicked()
                        {
                            app.probe_type = ProbeType::Embeddings;
                        }
                    });
                });
                cols[0].add_space(18.0);

                card(&mut cols[0], CardTone::Night, |ui| {
                    ui.set_min_width(ui.available_width());
                    card_title(ui, "wifi", tr(lang, "group_network"));
                    ui.add_space(10.0);
                    let mut v = app.concurrency as u64;
                    if stepper(ui, tr(lang, "concurrency"), &mut v, 1, 10, 1, "") {
                        app.concurrency = v as usize;
                        app.concurrency_auto = false;
                        app.settings_dirty = true;
                    }
                    ui.label(
                        RichText::new(tr(lang, "concurrency_hint"))
                            .font(font_body(12.0))
                            .color(t.faint),
                    );
                    ui.add_space(6.0);
                    let mut v = app.timeout_secs;
                    if stepper(ui, tr(lang, "timeout"), &mut v, 5, 120, 5, "s") {
                        app.timeout_secs = v;
                        app.settings_dirty = true;
                    }
                    let mut v = app.retries as u64;
                    if stepper(ui, tr(lang, "retries"), &mut v, 0, 5, 1, "") {
                        app.retries = v as usize;
                        app.settings_dirty = true;
                    }
                });
                cols[0].add_space(18.0);

                card(&mut cols[0], CardTone::Night, |ui| {
                    ui.set_min_width(ui.available_width());
                    card_title(ui, "timer", tr(lang, "group_schedule"));
                    ui.add_space(8.0);
                    if toggle(ui, &mut app.schedule_enabled, tr(lang, "auto_validate"), "")
                        .changed()
                    {
                        app.settings_dirty = true;
                        if app.schedule_enabled {
                            app.last_scheduled = Some(std::time::Instant::now());
                        }
                    }
                    if app.schedule_enabled {
                        ui.add_space(6.0);
                        let mut v = app.schedule_interval_min;
                        if stepper(ui, tr(lang, "interval"), &mut v, 1, 240, 5, " min") {
                            app.schedule_interval_min = v;
                            app.settings_dirty = true;
                        }
                        let last = match app.last_scheduled {
                            Some(inst) => {
                                format!("{}: {}s", tr(lang, "last_run"), inst.elapsed().as_secs())
                            }
                            None => tr(lang, "schedule_never").to_string(),
                        };
                        ui.label(RichText::new(last).font(font_hand(15.0)).color(t.cyan));
                    }
                });

                // ---- Coluna direita ----
                card(&mut cols[1], CardTone::Cyan, |ui| {
                    ui.set_min_width(ui.available_width());
                    card_title(ui, "database", tr(lang, "group_cache"));
                    ui.add_space(8.0);
                    if toggle(ui, &mut app.cache_enabled, tr(lang, "skip_recent"), "").changed() {
                        app.settings_dirty = true;
                    }
                    if app.cache_enabled {
                        ui.add_space(6.0);
                        let mut v = app.cache_hours;
                        if stepper(ui, tr(lang, "hours"), &mut v, 1, 168, 1, "h") {
                            app.cache_hours = v;
                            app.settings_dirty = true;
                        }
                    }
                });
                cols[1].add_space(18.0);

                card(&mut cols[1], CardTone::Yellow, |ui| {
                    ui.set_min_width(ui.available_width());
                    card_title(ui, "palette", tr(lang, "group_appearance"));
                    ui.add_space(10.0);
                    field_label(ui, tr(lang, "theme"));
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        if select_chip(ui, app.dark_mode, tr(lang, "theme_night")).clicked()
                            && !app.dark_mode
                        {
                            app.dark_mode = true;
                            app.settings_dirty = true;
                        }
                        if select_chip(ui, !app.dark_mode, tr(lang, "theme_papel")).clicked()
                            && app.dark_mode
                        {
                            app.dark_mode = false;
                            app.settings_dirty = true;
                        }
                    });
                    ui.add_space(10.0);
                    field_label(ui, tr(lang, "language"));
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        for l in [Lang::Pt, Lang::En] {
                            if select_chip(ui, app.lang == l, l.label()).clicked() && app.lang != l
                            {
                                app.lang = l;
                                app.settings_dirty = true;
                            }
                        }
                    });
                    ui.add_space(10.0);
                    if toggle(
                        ui,
                        &mut app.animations,
                        tr(lang, "animations"),
                        tr(lang, "animations_hint"),
                    )
                    .changed()
                    {
                        app.settings_dirty = true;
                    }
                    ui.add_space(4.0);
                    if toggle(
                        ui,
                        &mut app.show_splash,
                        tr(lang, "show_splash"),
                        tr(lang, "show_splash_hint"),
                    )
                    .changed()
                    {
                        app.settings_dirty = true;
                    }
                });
                cols[1].add_space(18.0);

                card(&mut cols[1], CardTone::Night, |ui| {
                    ui.set_min_width(ui.available_width());
                    card_title(ui, "bell", tr(lang, "group_alerts"));
                    ui.add_space(8.0);
                    if toggle(
                        ui,
                        &mut app.alert_sound,
                        tr(lang, "alert_sound"),
                        tr(lang, "alert_sound_hint"),
                    )
                    .changed()
                    {
                        app.settings_dirty = true;
                    }
                });
            });
            ui.add_space(18.0);
            let _ = (font_body(12.0), font_mono(11.0));
        });
}
