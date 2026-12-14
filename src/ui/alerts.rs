use crate::app::ApiVerifierApp;
use eframe::egui;

pub(crate) fn show(app: &mut ApiVerifierApp, ctx: &egui::Context) {
    if !app.show_alerts {
        return;
    }
    egui::Window::new("Alertas")
        .open(&mut app.show_alerts)
        .default_size([600.0, 350.0])
        .show(ctx, |ui| {
            ui.label("Mudanças de status registradas:");
            egui::ScrollArea::vertical().id_salt("alerts_scroll").show(ui, |ui| {
                egui::Grid::new("alerts_grid")
                    .num_columns(4)
                    .striped(true)
                    .spacing([12.0, 6.0])
                    .show(ui, |ui| {
                        ui.label(egui::RichText::new("Quando").strong());
                        ui.label(egui::RichText::new("Modelo").strong());
                        ui.label(egui::RichText::new("De").strong());
                        ui.label(egui::RichText::new("Para").strong());
                        ui.end_row();
                        for a in &app.alerts {
                            ui.label(&a.ts);
                            ui.label(&a.model);
                            ui.label(&a.from_status);
                            ui.label(&a.to_status);
                            ui.end_row();
                        }
                    });
            });
            if app.alerts.is_empty() {
                ui.label("Nenhum alerta registrado.");
            }
        });
}
