use crate::app::ApiVerifierApp;
use crate::core::i18n::{tr, Lang};
use crate::store::db::load_alerts;
use crate::store::db::load_runs;
use eframe::egui;

pub(crate) fn show(app: &mut ApiVerifierApp, ui: &mut egui::Ui) {
    egui::Panel::top("top_bar").show(ui, |ui| {
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.heading("API Verifier");
            ui.separator();
            ui.label(&app.status);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.checkbox(&mut app.dark_mode, tr(app.lang, "dark_theme")).changed() {
                    app.settings_dirty = true;
                }
                ui.horizontal(|ui| {
                    ui.label(tr(app.lang, "language"));
                    egui::ComboBox::from_id_salt("lang")
                        .selected_text(app.lang.label())
                        .show_ui(ui, |ui| {
                            for l in [Lang::Pt, Lang::En] {
                                if ui.selectable_value(&mut app.lang, l, l.label()).changed() {
                                    app.settings_dirty = true;
                                }
                            }
                        });
                });
                if ui.button(tr(app.lang, "compare")).clicked() {
                    app.show_diff = !app.show_diff;
                    app.runs = load_runs().unwrap_or_default();
                }
                if ui.button("Alertas").clicked() {
                    app.show_alerts = !app.show_alerts;
                    app.alerts = load_alerts().unwrap_or_default();
                }
                if ui.button(tr(app.lang, "history")).clicked() {
                    app.show_history = !app.show_history;
                    app.runs = load_runs().unwrap_or_default();
                }
            });
        });
        ui.add_space(4.0);
    });
}
