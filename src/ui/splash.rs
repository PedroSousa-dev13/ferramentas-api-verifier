//! Ecrã de arranque (splash) no visual novo: logo, versão, tagline e spinner.

use crate::app::ApiVerifierApp;
use crate::core::brand::APP_NAME;
use crate::core::i18n::tr;
use crate::ui::kit::button::spinner;
use crate::ui::kit::feedback::{squiggle, star};
use crate::ui::theme::{self, font_hand, font_logo, font_mono};
use eframe::egui::{self, Align2, Pos2, Rect, Sense, Ui, Vec2};

pub(crate) fn show(app: &ApiVerifierApp, ui: &mut Ui) {
    let t = theme::current_ui(ui);
    let full = ui.max_rect();
    let painter = ui.painter().clone();
    painter.rect_filled(full, 0.0, t.bg);
    let c = full.center();

    // ícone (PNG descodificado uma vez e guardado como textura no contexto)
    let icon_rect = Rect::from_center_size(Pos2::new(c.x, c.y - 62.0), Vec2::splat(64.0));
    let tex_id = {
        let key = egui::Id::unique("av_splash_icon");
        if let Some(h) = ui.ctx().data(|d| d.get_temp::<egui::TextureHandle>(key)) {
            h.id()
        } else {
            let data = eframe::icon_data::from_png_bytes(include_bytes!("../../image.png"))
                .expect("falha ao carregar image.png");
            let img = egui::ColorImage::from_rgba_unmultiplied(
                [data.width as usize, data.height as usize],
                &data.rgba,
            );
            let handle = ui
                .ctx()
                .load_texture("av-splash-icon", img, egui::TextureOptions::LINEAR);
            let id = handle.id();
            ui.ctx().data_mut(|d| d.insert_temp(key, handle));
            id
        }
    };
    painter.image(
        tex_id,
        icon_rect,
        Rect::from_min_max(Pos2::new(0.0, 0.0), Pos2::new(1.0, 1.0)),
        egui::Color32::WHITE,
    );

    // wordmark
    let title_pos = Pos2::new(c.x, c.y - 4.0);
    let font = font_logo(38.0);
    for (dx, dy) in [(-2.5, 0.0), (2.5, 0.0), (0.0, -2.5), (0.0, 2.5)] {
        painter.text(
            title_pos + Vec2::new(dx, dy),
            Align2::CENTER_CENTER,
            APP_NAME,
            font.clone(),
            t.shadow_ink,
        );
    }
    painter.text(title_pos, Align2::CENTER_CENTER, APP_NAME, font, t.yellow);

    // tagline manuscrita
    painter.text(
        Pos2::new(c.x, c.y + 34.0),
        Align2::CENTER_CENTER,
        tr(app.lang, "splash_tagline"),
        font_hand(16.0),
        t.cyan,
    );

    // versão
    painter.text(
        Pos2::new(c.x, c.y + 60.0),
        Align2::CENTER_CENTER,
        format!("v{}", env!("CARGO_PKG_VERSION")),
        font_mono(11.5),
        t.faint,
    );

    // spinner
    spinner(ui, Pos2::new(c.x, c.y + 92.0), 10.0, t.accent_text, 3.0);

    // doodles decorativos
    star(
        &painter,
        Pos2::new(full.left() + 52.0, full.top() + 48.0),
        9.0,
        t.pink_ink,
    );
    star(
        &painter,
        Pos2::new(full.right() - 58.0, full.top() + 70.0),
        7.0,
        t.cyan,
    );
    star(
        &painter,
        Pos2::new(full.right() - 90.0, full.bottom() - 46.0),
        6.0,
        t.yellow,
    );
    squiggle(
        &painter,
        Pos2::new(full.left() + 40.0, full.bottom() - 40.0),
        90.0,
        t.line_strong,
        2.5,
    );

    let _ = ui.allocate_exact_size(Vec2::ZERO, Sense::hover());
    ui.ctx().request_repaint();
}
