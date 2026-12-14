use crate::app::ApiVerifierApp;
use crate::store::db::load_run_details;
use crate::ui::theme::status_color;
use eframe::egui;

pub(crate) fn show(app: &mut ApiVerifierApp, ctx: &egui::Context) {
    if !app.show_diff {
        return;
    }
    egui::Window::new("Comparar runs")
        .open(&mut app.show_diff)
        .default_size([800.0, 450.0])
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label("Run A:");
                egui::ComboBox::from_id_salt("diff_a")
                    .selected_text(app.diff_run_a.map(|id| format!("#{}", id)).unwrap_or("—".to_string()))
                    .show_ui(ui, |ui| {
                        for r in &app.runs {
                            if ui
                                .selectable_value(
                                    &mut app.diff_run_a,
                                    Some(r.id),
                                    format!("#{} {} {}", r.id, r.provider, r.started_at),
                                )
                                .changed()
                            {
                                app.diff_details_a = load_run_details(r.id).unwrap_or_default();
                            }
                        }
                    });
                ui.label("Run B:");
                egui::ComboBox::from_id_salt("diff_b")
                    .selected_text(app.diff_run_b.map(|id| format!("#{}", id)).unwrap_or("—".to_string()))
                    .show_ui(ui, |ui| {
                        for r in &app.runs {
                            if ui
                                .selectable_value(
                                    &mut app.diff_run_b,
                                    Some(r.id),
                                    format!("#{} {} {}", r.id, r.provider, r.started_at),
                                )
                                .changed()
                            {
                                app.diff_details_b = load_run_details(r.id).unwrap_or_default();
                            }
                        }
                    });
            });
            if !app.diff_details_a.is_empty() && !app.diff_details_b.is_empty() {
                ui.separator();
                egui::ScrollArea::vertical().id_salt("diff_scroll").show(ui, |ui| {
                    egui::Grid::new("diff_grid")
                        .num_columns(5)
                        .striped(true)
                        .spacing([12.0, 6.0])
                        .show(ui, |ui| {
                            ui.label(egui::RichText::new("Modelo").strong());
                            ui.label(egui::RichText::new("Status A").strong());
                            ui.label(egui::RichText::new("Status B").strong());
                            ui.label(egui::RichText::new("Lat A").strong());
                            ui.label(egui::RichText::new("Lat B").strong());
                            ui.end_row();
                            // union of models
                            let mut models: Vec<String> =
                                app.diff_details_a.iter().map(|d| d.model.clone()).collect();
                            for d in &app.diff_details_b {
                                if !models.contains(&d.model) {
                                    models.push(d.model.clone());
                                }
                            }
                            for m in &models {
                                let a = app.diff_details_a.iter().find(|d| d.model == *m);
                                let b = app.diff_details_b.iter().find(|d| d.model == *m);
                                ui.label(m);
                                if let Some(x) = a {
                                    ui.colored_label(status_color(x.status), x.status.label());
                                } else {
                                    ui.label("—");
                                }
                                if let Some(x) = b {
                                    let color = if a.map(|y| y.status != x.status).unwrap_or(true) {
                                        egui::Color32::from_rgb(220, 180, 40)
                                    } else {
                                        status_color(x.status)
                                    };
                                    ui.colored_label(color, x.status.label());
                                } else {
                                    ui.label("—");
                                }
                                ui.label(a.map(|x| x.latency_ms.to_string()).unwrap_or_else(|| "—".to_string()));
                                ui.label(b.map(|x| x.latency_ms.to_string()).unwrap_or_else(|| "—".to_string()));
                                ui.end_row();
                            }
                        });
                });
            } else {
                ui.label("Selecione dois runs para comparar.");
            }
        });
}
