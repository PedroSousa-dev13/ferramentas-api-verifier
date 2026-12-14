mod app;
mod core;
mod notify;
mod store;
mod tray;
mod ui;

use eframe::egui;

fn main() -> eframe::Result<()> {
    // ícone da bandeja numa thread própria
    let rx = tray::spawn();

    // icon da janela (barra de titulo/taskbar da app): image.png
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../image.png"))
        .expect("falha ao carregar image.png");
    let viewport = egui::ViewportBuilder::default().with_icon(icon);
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        "API Verifier",
        options,
        Box::new(move |_cc| {
            let mut app = app::ApiVerifierApp::default();
            app.tray_rx = Some(rx);
            Ok(Box::new(app))
        }),
    )
}
