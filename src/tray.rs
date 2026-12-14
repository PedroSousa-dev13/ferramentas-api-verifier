#[derive(Clone, Copy)]
pub(crate) enum TrayEvent {
    Show,
    Quit,
}

/// Arranca o ícone da bandeja numa thread própria e devolve o recetor de eventos.
pub(crate) fn spawn() -> std::sync::mpsc::Receiver<TrayEvent> {
    let (tx, rx) = std::sync::mpsc::channel::<TrayEvent>();
    std::thread::spawn(move || {
        use tray_icon::menu::{Menu, MenuEvent, MenuItem};
        use tray_icon::TrayIconBuilder;
        let menu = Menu::new();
        let show_item = MenuItem::new("Mostrar", true, None);
        let quit_item = MenuItem::new("Sair", true, None);
        let show_id = show_item.id().clone();
        let quit_id = quit_item.id().clone();
        let _ = menu.append(&show_item);
        let _ = menu.append(&quit_item);
        // icon do tray: carregado de image.png (fonte) — o .ico é para o .exe
        let icon_png = eframe::icon_data::from_png_bytes(include_bytes!("../image.png"))
            .expect("falha ao carregar image.png");
        let tray_icon = tray_icon::Icon::from_rgba(
            icon_png.rgba.clone(),
            icon_png.width,
            icon_png.height,
        )
        .expect("falha ao criar o icon do tray");
        let _tray = TrayIconBuilder::new()
            .with_icon(tray_icon)
            .with_menu(Box::new(menu))
            .with_tooltip(crate::core::brand::APP_NAME)
            .build();
        let rx_menu = MenuEvent::receiver();
        loop {
            if let Ok(ev) = rx_menu.try_recv() {
                if ev.id == show_id {
                    let _ = tx.send(TrayEvent::Show);
                }
                if ev.id == quit_id {
                    let _ = tx.send(TrayEvent::Quit);
                    break;
                }
            }
            std::thread::sleep(std::time::Duration::from_millis(200));
        }
    });
    rx
}
