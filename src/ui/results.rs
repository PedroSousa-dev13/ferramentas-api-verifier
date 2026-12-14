use crate::app::ApiVerifierApp;
use crate::core::i18n::tr;
use crate::core::provider::ProbeStatus;
use crate::ui::theme::status_color;
use eframe::egui;

pub(crate) fn show(app: &mut ApiVerifierApp, ui: &mut egui::Ui) {
    egui::CentralPanel::default().show(ui, |ui| {
        ui.add_space(8.0);
        ui.label(egui::RichText::new(tr(app.lang, "results")).strong().size(16.0));
        ui.separator();
        if app.probe_results.is_empty() {
            ui.add_space(20.0);
            ui.label(
                egui::RichText::new(tr(app.lang, "no_results"))
                    .italics()
                    .color(egui::Color32::GRAY),
            );
        } else {
            ui.horizontal(|ui| {
                ui.label(format!("{}:", tr(app.lang, "filter")));
                ui.text_edit_singleline(&mut app.filter_text);
                if ui.button(tr(app.lang, "clear")).clicked() {
                    app.filter_text.clear();
                }
                ui.label("Status:");
                egui::ComboBox::from_id_salt("status_filter")
                    .selected_text(app.status_filter.map(|s| s.label()).unwrap_or("Todos"))
                    .show_ui(ui, |ui| {
                        if ui.selectable_value(&mut app.status_filter, None, "Todos").clicked() {}
                        for s in [
                            ProbeStatus::Ok,
                            ProbeStatus::RateLimited,
                            ProbeStatus::Deprecated,
                            ProbeStatus::NoPermission,
                            ProbeStatus::Inconclusive,
                            ProbeStatus::ProviderError,
                        ] {
                            ui.selectable_value(&mut app.status_filter, Some(s), s.label());
                        }
                    });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button(tr(app.lang, "export_json")).clicked() {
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
                                Ok(_) => app.status = format!("Exportado: {}", path.display()),
                                Err(e) => app.status = format!("Erro ao exportar: {e}"),
                            }
                        }
                    }
                    if ui.button(tr(app.lang, "export_csv")).clicked() {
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
                                Ok(_) => app.status = format!("Exportado: {}", path.display()),
                                Err(e) => app.status = format!("Erro ao exportar: {e}"),
                            }
                        }
                    }
                });
            });
            ui.add_space(4.0);
            let filter = app.filter_text.to_lowercase();
            let status_filter = app.status_filter;
            let filtered: Vec<&crate::core::provider::ProbeResult> = app
                .probe_results
                .iter()
                .filter(|r| {
                    (filter.is_empty()
                        || r.model.to_lowercase().contains(&filter)
                        || r.status.label().to_lowercase().contains(&filter))
                        && status_filter.map(|s| r.status == s).unwrap_or(true)
                })
                .collect();
            egui::ScrollArea::vertical()
                .id_salt("results_scroll")
                .show(ui, |ui| {
                    egui::Grid::new("results_grid")
                        .num_columns(4)
                        .striped(true)
                        .spacing([12.0, 6.0])
                        .show(ui, |ui| {
                            ui.label(egui::RichText::new("Modelo").strong());
                            ui.label(egui::RichText::new("Status").strong());
                            ui.label(egui::RichText::new("Latência (ms)").strong());
                            ui.label(egui::RichText::new("Erro").strong());
                            ui.end_row();
                            for r in &filtered {
                                ui.label(&r.model);
                                ui.colored_label(status_color(r.status), r.status.label());
                                ui.label(r.latency_ms.to_string());
                                ui.label(&r.error);
                                ui.end_row();
                            }
                        });
                });
        }
        ui.add_space(8.0);
    });
}

fn csv_escape(s: &str) -> String {
    if s.contains(',') || s.contains('"') || s.contains('\n') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

fn json_escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n").replace('\r', "\\r")
}
