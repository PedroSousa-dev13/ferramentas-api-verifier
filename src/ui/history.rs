use crate::app::ApiVerifierApp;
use crate::store::db::load_run_details;
use crate::ui::theme::status_color;
use eframe::egui;

pub(crate) fn show(app: &mut ApiVerifierApp, ctx: &egui::Context) {
    if !app.show_history {
        return;
    }
    egui::Window::new("Histórico de runs")
        .open(&mut app.show_history)
        .default_size([700.0, 400.0])
        .show(ctx, |ui| {
            ui.label("Runs anteriores (clique para ver detalhes):");
            egui::ScrollArea::vertical()
                .id_salt("hist_runs_scroll")
                .max_height(180.0)
                .show(ui, |ui| {
                    for r in &app.runs.clone() {
                        if ui
                            .selectable_label(
                                app.selected_run == Some(r.id),
                                format!(
                                    "#{} {} — {}/{} OK — {}",
                                    r.id, r.provider, r.ok_count, r.total, r.started_at
                                ),
                            )
                            .clicked()
                        {
                            app.selected_run = Some(r.id);
                            app.run_details = load_run_details(r.id).unwrap_or_default();
                        }
                    }
                });
            if !app.run_details.is_empty() {
                ui.separator();
                ui.label("Detalhes do run selecionado:");
                egui::ScrollArea::vertical()
                    .id_salt("hist_details_scroll")
                    .max_height(200.0)
                    .show(ui, |ui| {
                        egui::Grid::new("hist_grid")
                            .num_columns(4)
                            .striped(true)
                            .spacing([12.0, 6.0])
                            .show(ui, |ui| {
                                ui.label(egui::RichText::new("Modelo").strong());
                                ui.label(egui::RichText::new("Status").strong());
                                ui.label(egui::RichText::new("Latência (ms)").strong());
                                ui.label(egui::RichText::new("Erro").strong());
                                ui.end_row();
                                for d in &app.run_details {
                                    ui.label(&d.model);
                                    ui.colored_label(status_color(d.status), d.status.label());
                                    ui.label(d.latency_ms.to_string());
                                    ui.label(&d.error);
                                    ui.end_row();
                                }
                            });
                    });
            }
        });
}
