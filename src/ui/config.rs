use crate::app::ApiVerifierApp;
use crate::core::i18n::tr;
use crate::core::provider::{ProbeStatus, ProbeType, ProviderKind};
use crate::store::db::recently_checked;
use eframe::egui;

pub(crate) fn show(app: &mut ApiVerifierApp, ui: &mut egui::Ui) {
    egui::Panel::left("config_panel")
        .resizable(true)
        .default_size(360.0)
        .show(ui, |ui| {
            egui::ScrollArea::vertical().id_salt("config_scroll").show(ui, |ui| {
                ui.add_space(8.0);
                ui.label(egui::RichText::new("1. Provider").strong());
                ui.separator();
                egui::ComboBox::from_id_salt("provider_kind")
                    .selected_text(app.selected_kind.map(|k| k.label()).unwrap_or("— escolha —"))
                    .width(ui.available_width())
                    .show_ui(ui, |ui| {
                        for k in ProviderKind::all() {
                            if ui
                                .selectable_value(&mut app.selected_kind, Some(k), k.label())
                                .changed()
                            {
                                app.base_url = k.default_base().to_string();
                                app.models.clear();
                                app.selected_models.clear();
                                app.probe_results.clear();
                                // tenta carregar a chave guardada no keyring do SO
                                app.load_saved_key(k);
                            }
                        }
                    });

                if app.selected_kind.is_some() {
                    ui.add_space(6.0);
                    ui.label("Base URL");
                    ui.text_edit_singleline(&mut app.base_url);
                    ui.add_space(6.0);
                    ui.label("API Key");
                    let key_resp = ui.add(egui::TextEdit::singleline(&mut app.api_key).password(true));
                    if key_resp.lost_focus() {
                        app.persist_key_if_enabled();
                    }
                    ui.add_space(4.0);
                    ui.label("Tipo de probe");
                    egui::ComboBox::from_id_salt("probe_type")
                        .selected_text(app.probe_type.label())
                        .show_ui(ui, |ui| {
                            for pt in [ProbeType::Chat, ProbeType::Embeddings] {
                                ui.selectable_value(&mut app.probe_type, pt, pt.label());
                            }
                        });
                    ui.horizontal(|ui| {
                        if ui.checkbox(&mut app.save_key, tr(app.lang, "save_key")).changed() {
                            app.persist_key_if_enabled();
                        }
                        if ui.button(tr(app.lang, "forget_key")).clicked() {
                            app.forget_key();
                        }
                    });
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if ui
                            .add_enabled(
                                !app.loading_models && !app.probing && !app.api_key.trim().is_empty(),
                                egui::Button::new(tr(app.lang, "load_models")),
                            )
                            .clicked()
                        {
                            app.fetch_models();
                        }
                        if app.loading_models {
                            ui.spinner();
                        }
                    });
                }

                if !app.models.is_empty() {
                    ui.add_space(10.0);
                    ui.label(egui::RichText::new("2. Modelos").strong());
                    ui.separator();
                    ui.horizontal(|ui| {
                        if ui.checkbox(&mut app.select_all, tr(app.lang, "select_all")).changed() {
                            if app.select_all {
                                app.selected_models = app.models.iter().cloned().collect();
                                if app.cache_enabled {
                                    if let Some(k) = app.selected_kind {
                                        app.selected_models.retain(|m| {
                                            !recently_checked(k.label(), m, app.cache_hours)
                                        });
                                    }
                                }
                            } else {
                                app.selected_models.clear();
                            }
                        }
                        ui.label(format!("{}/{}", app.selected_models.len(), app.models.len()));
                    });
                    egui::ScrollArea::vertical()
                        .id_salt("models_scroll")
                        .max_height(220.0)
                        .show(ui, |ui| {
                            for m in &app.models {
                                let mut checked = app.selected_models.contains(m);
                                let recent = app.cache_enabled
                                    && app
                                        .selected_kind
                                        .map(|k| recently_checked(k.label(), m, app.cache_hours))
                                        .unwrap_or(false);
                                ui.horizontal(|ui| {
                                    if ui.checkbox(&mut checked, m).changed() {
                                        if checked {
                                            app.selected_models.insert(m.clone());
                                        } else {
                                            app.selected_models.remove(m);
                                        }
                                    }
                                    if recent {
                                        ui.colored_label(egui::Color32::from_rgb(100, 180, 220), "✓ recente");
                                    }
                                });
                            }
                        });
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if ui
                            .add_enabled(
                                !app.probing && !app.selected_models.is_empty(),
                                egui::Button::new(tr(app.lang, "validate")),
                            )
                            .clicked()
                        {
                            app.run_probes();
                        }
                        if app.probing {
                            ui.spinner();
                        }
                    });
                }

                ui.add_space(10.0);
                ui.label(egui::RichText::new(tr(app.lang, "settings")).strong());
                ui.separator();
                if ui.add(egui::Slider::new(&mut app.concurrency, 1..=10)).changed() {
                    app.settings_dirty = true;
                }
                ui.label("Concorrência");
                if ui.add(egui::Slider::new(&mut app.timeout_secs, 5..=120)).changed() {
                    app.settings_dirty = true;
                }
                ui.label("Timeout (s)");
                if ui.add(egui::Slider::new(&mut app.retries, 0..=5)).changed() {
                    app.settings_dirty = true;
                }
                ui.label("Retries");
                ui.separator();
                ui.label(egui::RichText::new("Agendamento").strong());
                if ui.checkbox(&mut app.schedule_enabled, "Validar automaticamente").changed() {
                    app.settings_dirty = true;
                }
                if app.schedule_enabled {
                    if ui.add(egui::Slider::new(&mut app.schedule_interval_min, 1..=240)).changed() {
                        app.settings_dirty = true;
                    }
                    ui.label("Intervalo (min)");
                    if let Some(t) = app.last_scheduled {
                        ui.label(format!("Última run: há {}s", t.elapsed().as_secs()));
                    }
                }
                ui.separator();
                ui.label(egui::RichText::new("Cache").strong());
                if ui.checkbox(&mut app.cache_enabled, "Pular modelos checados recentemente").changed() {
                    app.settings_dirty = true;
                }
                if app.cache_enabled {
                    if ui.add(egui::Slider::new(&mut app.cache_hours, 1..=168)).changed() {
                        app.settings_dirty = true;
                    }
                    ui.label("Horas");
                }

                // Aviso de falsos negativos
                let rl = app.probe_results.iter().filter(|r| r.status == ProbeStatus::RateLimited).count();
                if rl > 0 {
                    ui.add_space(6.0);
                    ui.colored_label(
                        egui::Color32::from_rgb(200, 180, 40),
                        format!("⚠ {} em rate limit — não são necessariamente mortos.", rl),
                    );
                }
                ui.add_space(8.0);
            });
        });
}
