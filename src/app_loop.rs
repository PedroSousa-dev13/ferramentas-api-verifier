//! Implementação do ciclo de vida eframe: agendamento, tray, tema, polling de mensagens e shell.

use crate::app::{ApiVerifierApp, AppStage, Msg, Page};
use crate::core::i18n::{fmt1, tr};
use crate::tray::TrayEvent;
use crate::ui;
use eframe::egui;
use std::time::Instant;

impl eframe::App for ApiVerifierApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // scheduled run check
        if self.schedule_enabled
            && !self.probing
            && !self.loading_models
            && !self.models.is_empty()
            && !self.selected_models.is_empty()
        {
            let interval = std::time::Duration::from_secs(self.schedule_interval_min.max(1) * 60);
            let should_run = match self.last_scheduled {
                None => true,
                Some(t) => t.elapsed() >= interval,
            };
            if should_run {
                self.last_scheduled = Some(Instant::now());
                self.run_probes();
            }
        }

        // process tray events
        if let Some(rx) = &self.tray_rx {
            while let Ok(ev) = rx.try_recv() {
                match ev {
                    TrayEvent::Show => {
                        ui.ctx().send_viewport_cmd(egui::ViewportCommand::Visible(true));
                        ui.ctx().send_viewport_cmd(egui::ViewportCommand::Focus);
                        self.tray_hidden = false;
                    }
                    TrayEvent::Quit => {
                        std::process::exit(0);
                    }
                }
            }
        }

        // apply theme
        ui::theme::apply(ui.ctx(), self.dark_mode, self.animations);

        // splash stage
        if self.stage == AppStage::Splash {
            ui::splash::show(self, ui);
            if self.splash_started.elapsed().as_millis() >= 700 {
                let ctx = ui.ctx();
                ctx.send_viewport_cmd(egui::ViewportCommand::Decorations(true));
                ctx.send_viewport_cmd(egui::ViewportCommand::Resizable(true));
                let m = crate::window::window_metrics(false);
                ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(m.size));
                ctx.send_viewport_cmd(egui::ViewportCommand::MinInnerSize(m.min));
                // sem isto a janela cresce a partir do canto do splash e fica
                // deslocada (e parcialmente fora do ecrã): reposiciona no centro
                if let Some(pos) = m.pos {
                    ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(pos));
                }
                ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                self.stage = AppStage::Main;
            }
            return;
        }

        // poll channel
        let mut pending = Vec::new();
        if let Some(rx) = self.rx.as_mut() {
            while let Ok(m) = rx.try_recv() {
                pending.push(m);
            }
        }
        for msg in pending {
            match msg {
                Msg::Models(Ok(list)) => {
                    let n = list.len();
                    self.models = list;
                    self.selected_models.clear();
                    self.select_all = false;
                    self.model_filter.clear();
                    self.status = fmt1(self.lang, "status_models_found", n);
                    self.loading_models = false;
                    self.toast(fmt1(self.lang, "toast_models", n));
                }
                Msg::Models(Err(e)) => {
                    self.status = fmt1(self.lang, "status_error", e);
                    self.loading_models = false;
                }
                Msg::Probe(r) => {
                    if let Some(slot) = self.probe_results.iter_mut().find(|x| x.model == r.model) {
                        *slot = r;
                    }
                }
                Msg::ProbeDone => self.handle_probe_done(),
            }
        }

        // atalhos Ctrl+1..5
        ui.ctx().input(|i| {
            if i.modifiers.ctrl {
                let pages = [
                    (egui::Key::Num1, Page::Verify),
                    (egui::Key::Num2, Page::History),
                    (egui::Key::Num3, Page::Compare),
                    (egui::Key::Num4, Page::Alerts),
                    (egui::Key::Num5, Page::Settings),
                ];
                for (key, page) in pages {
                    if i.key_pressed(key) {
                        self.page = page;
                    }
                }
            }
        });

        ui::shell::show(self, ui);

        // persist settings if dirty
        if self.settings_dirty {
            self.save_settings();
            let throttle = self
                .last_saved_toast
                .map(|t| t.elapsed().as_secs_f32() > 1.2)
                .unwrap_or(true);
            if throttle {
                self.last_saved_toast = Some(Instant::now());
                self.toast(tr(self.lang, "saved").to_string());
            }
        }
    }
}
