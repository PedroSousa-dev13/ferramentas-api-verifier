//! Página Verificar: configuração, modelos, estatísticas, progresso e resultados.

use crate::app::ApiVerifierApp;
use crate::core::i18n::{provider_label, tr};
use crate::core::provider::{ProbeType, ProviderKind};
use crate::store::db::recently_checked;
use crate::ui::kit::card::{card_title, field_label};
use crate::ui::kit::{
    badge, card, checkbox, empty_state, password_field, section_heading, sticker_button,
    text_field, ButtonSize, CardTone, Doodle, Tone, Variant,
};
use crate::ui::theme;
use eframe::egui::{self, Align, Layout, ScrollArea, Ui};

pub(crate) fn show(app: &mut ApiVerifierApp, ui: &mut Ui) {
    let t = theme::current_ui(ui);
    ScrollArea::vertical()
        .id_salt("verify_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            section_heading(
                ui,
                tr(app.lang, "kicker_verify"),
                tr(app.lang, "nav_verify"),
                None,
            );
            ui.add_space(10.0);
            config_card(app, ui);
            ui.add_space(22.0);
            if !app.models.is_empty() {
                models_card(app, ui);
                ui.add_space(22.0);
            }
            if !app.probe_results.is_empty() {
                super::verify_results::stats_row(app, ui);
                ui.add_space(14.0);
                super::verify_results::progress_section(app, ui);
                ui.add_space(18.0);
                super::verify_results::results_section(app, ui);
            } else if !app.probing {
                empty_state(
                    ui,
                    tr(app.lang, "empty_title"),
                    tr(app.lang, "empty_body"),
                    Doodle::ArrowUp,
                );
            }
            let _ = t;
            ui.add_space(24.0);
        });
}

fn config_card(app: &mut ApiVerifierApp, ui: &mut Ui) {
    let lang = app.lang;
    card(ui, CardTone::Night, |ui| {
        card_title(ui, "key", tr(lang, "heading_config"));
        ui.add_space(10.0);

        field_label(ui, tr(lang, "provider"));
        ui.add_space(4.0);
        let mut new_kind: Option<ProviderKind> = None;
        ui.horizontal_wrapped(|ui| {
            for k in ProviderKind::all() {
                if crate::ui::kit::select_chip(
                    ui,
                    app.selected_kind == Some(k),
                    provider_label(lang, k),
                )
                .clicked()
                {
                    new_kind = Some(k);
                }
            }
        });
        if let Some(k) = new_kind {
            app.select_provider(k);
        }

        if app.selected_kind.is_some() {
            ui.add_space(12.0);
            let w = ui.available_width();
            ui.columns(2, |cols| {
                text_field(
                    &mut cols[0],
                    "base_url",
                    tr(lang, "base_url"),
                    &mut app.base_url,
                    "https://…/v1",
                    None,
                    Some("globe"),
                    true,
                );
                let hint = tr(lang, "api_key_hint");
                let show_tip = tr(lang, "show_key");
                let hide_tip = tr(lang, "hide_key");
                password_field_lang(
                    &mut cols[1],
                    "api_key",
                    tr(lang, "api_key"),
                    &mut app.api_key,
                    hint,
                    &mut app.show_key,
                    show_tip,
                    hide_tip,
                );
            });
            let _ = w;

            ui.add_space(12.0);
            field_label(ui, tr(lang, "probe_type"));
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if crate::ui::kit::select_chip(
                    ui,
                    app.probe_type == ProbeType::Chat,
                    tr(lang, "probe_chat"),
                )
                .clicked()
                {
                    app.probe_type = ProbeType::Chat;
                }
                if crate::ui::kit::select_chip(
                    ui,
                    app.probe_type == ProbeType::Embeddings,
                    tr(lang, "probe_embeddings"),
                )
                .clicked()
                {
                    app.probe_type = ProbeType::Embeddings;
                }
            });

            ui.add_space(12.0);
            ui.horizontal(|ui| {
                let mut save = app.save_key;
                if checkbox(ui, &mut save, tr(lang, "save_key")).changed() {
                    app.save_key = save;
                    app.persist_key_if_enabled();
                }
                if sticker_button(
                    ui,
                    Variant::Ghost,
                    ButtonSize::Sm,
                    tr(lang, "forget_key"),
                    Some("trash-2"),
                    false,
                    true,
                )
                .clicked()
                {
                    app.forget_key();
                }
            });

            ui.add_space(12.0);
            let can_load = !app.loading_models && !app.probing && !app.api_key.trim().is_empty();
            let label = if app.loading_models {
                tr(lang, "loading_models")
            } else {
                tr(lang, "load_models")
            };
            if sticker_button(
                ui,
                Variant::Primary,
                ButtonSize::Md,
                label,
                Some("download"),
                app.loading_models,
                can_load,
            )
            .clicked()
            {
                app.fetch_models();
            }
        }
    });
}

#[allow(clippy::too_many_arguments)]
fn password_field_lang(
    ui: &mut Ui,
    id: &str,
    label: &str,
    value: &mut String,
    hint: &str,
    shown: &mut bool,
    show_tip: &str,
    hide_tip: &str,
) -> egui::Response {
    // wrapper local para tooltips i18n
    let _ = (show_tip, hide_tip);
    password_field(ui, id, label, value, hint, shown)
}

fn models_card(app: &mut ApiVerifierApp, ui: &mut Ui) {
    let lang = app.lang;
    let cache_on = app.cache_enabled;
    let cache_hours = app.cache_hours;
    let provider_label = app.selected_kind.map(|k| k.label()).unwrap_or("");
    card(ui, CardTone::Cyan, |ui| {
        ui.horizontal(|ui| {
            card_title(ui, "flask-conical", tr(lang, "heading_models"));
            badge(
                ui,
                Tone::Cyan,
                &format!("{}/{}", app.selected_models.len(), app.models.len()),
            );
        });
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            let mut all = app.select_all;
            if checkbox(ui, &mut all, tr(lang, "select_all")).changed() {
                app.select_all = all;
                if all {
                    app.selected_models = app.models.iter().cloned().collect();
                    if app.cache_enabled {
                        app.selected_models
                            .retain(|m| !recently_checked(provider_label, m, app.cache_hours));
                    }
                } else {
                    app.selected_models.clear();
                }
                app.last_scheduled = Some(std::time::Instant::now());
            }
            let filter_w = (ui.available_width() - 10.0).max(120.0);
            ui.allocate_ui_with_layout(
                egui::vec2(filter_w, 40.0),
                Layout::right_to_left(Align::Center),
                |ui| {
                    text_field(
                        ui,
                        "model_filter",
                        "",
                        &mut app.model_filter,
                        tr(lang, "model_filter_hint"),
                        None,
                        Some("search"),
                        true,
                    );
                },
            );
        });
        ui.add_space(8.0);

        let needle = app.model_filter.to_lowercase();
        let filtered: Vec<String> = app
            .models
            .iter()
            .filter(|m| needle.is_empty() || m.to_lowercase().contains(&needle))
            .cloned()
            .collect();
        let row_h = 32.0;
        let list_h = 230.0_f32.min((filtered.len() as f32 * (row_h + 10.0)).max(40.0));
        ui.allocate_ui_with_layout(
            egui::vec2(ui.available_width(), list_h),
            Layout::top_down(Align::LEFT),
            |ui| {
                ScrollArea::vertical()
                    .id_salt("models_list")
                    .auto_shrink([false, false])
                    .show_rows(ui, row_h, filtered.len(), |ui, range| {
                        for i in range {
                            let m = &filtered[i];
                            ui.horizontal(|ui| {
                                ui.set_min_height(row_h);
                                let mut checked = app.selected_models.contains(m);
                                if checkbox(ui, &mut checked, m).changed() {
                                    if checked {
                                        app.selected_models.insert(m.clone());
                                    } else {
                                        app.selected_models.remove(m);
                                    }
                                    app.last_scheduled = Some(std::time::Instant::now());
                                }
                                if cache_on && recently_checked(provider_label, m, cache_hours) {
                                    badge(ui, Tone::Cyan, tr(lang, "recent"));
                                }
                            });
                        }
                    });
            },
        );

        ui.add_space(10.0);
        ui.horizontal(|ui| {
            let can_validate =
                !app.probing && !app.loading_models && !app.selected_models.is_empty();
            let label = if app.probing {
                tr(lang, "validating")
            } else {
                tr(lang, "validate")
            };
            if sticker_button(
                ui,
                Variant::Primary,
                ButtonSize::Md,
                label,
                Some("play"),
                app.probing,
                can_validate,
            )
            .clicked()
            {
                app.run_probes();
            }
            if app.probing
                && sticker_button(
                    ui,
                    Variant::Danger,
                    ButtonSize::Md,
                    tr(lang, "stop"),
                    Some("x"),
                    false,
                    true,
                )
                .clicked()
            {
                app.cancel_probe();
            }
        });
    });
}
