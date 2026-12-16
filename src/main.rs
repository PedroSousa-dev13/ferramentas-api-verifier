#![windows_subsystem = "windows"] // GUI pura: sem janela de console ao abrir o .exe

mod app;
mod app_loop;
mod core;
mod notify;
mod store;
mod tray;
mod ui;
mod window;

use crate::core::brand::APP_NAME;
use eframe::egui;

fn main() -> eframe::Result<()> {
    // atribui os toasts Windows a Farol (nome + ícone) em vez de "Windows PowerShell"
    notify::register_aumid();

    // ícone da bandeja numa thread própria
    let rx = tray::spawn();

    // icon da janela (barra de titulo/taskbar da app): image.png
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../image.png"))
        .expect("falha ao carregar image.png");

    // o splash arranca numa janela pequena sem decorações e depois cresce para a principal
    let show_splash = store::db::load_setting("show_splash")
        .map(|v| v != "0")
        .unwrap_or(true);
    let m = window::window_metrics(show_splash);
    let mut viewport = egui::ViewportBuilder::default()
        .with_icon(icon)
        .with_title(APP_NAME)
        .with_inner_size(m.size)
        .with_min_inner_size(m.min);
    if let Some(pos) = m.pos {
        viewport = viewport.with_position(pos);
    }
    if show_splash {
        viewport = viewport.with_decorations(false).with_resizable(false);
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        APP_NAME,
        options,
        Box::new(move |_cc| {
            let app = app::ApiVerifierApp {
                tray_rx: Some(rx),
                ..Default::default()
            };
            Ok(Box::new(app))
        }),
    )
}
