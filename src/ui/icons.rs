//! Ícones lucide (SVG embutidos, stroke branco para serem tingidos com `Image::tint`).

use eframe::egui::{self, Color32, Context, Image, Rect, Ui};

const ICONS: &[(&str, &str)] = &[
    ("activity", include_str!("../../assets/icons/activity.svg")),
    (
        "arrow-right",
        include_str!("../../assets/icons/arrow-right.svg"),
    ),
    ("bell", include_str!("../../assets/icons/bell.svg")),
    ("check", include_str!("../../assets/icons/check.svg")),
    (
        "chevron-down",
        include_str!("../../assets/icons/chevron-down.svg"),
    ),
    (
        "chevron-right",
        include_str!("../../assets/icons/chevron-right.svg"),
    ),
    (
        "circle-check",
        include_str!("../../assets/icons/circle-check.svg"),
    ),
    ("circle", include_str!("../../assets/icons/circle.svg")),
    ("clock", include_str!("../../assets/icons/clock.svg")),
    ("database", include_str!("../../assets/icons/database.svg")),
    ("download", include_str!("../../assets/icons/download.svg")),
    ("eye", include_str!("../../assets/icons/eye.svg")),
    ("eye-off", include_str!("../../assets/icons/eye-off.svg")),
    (
        "file-json",
        include_str!("../../assets/icons/file-json.svg"),
    ),
    (
        "flask-conical",
        include_str!("../../assets/icons/flask-conical.svg"),
    ),
    (
        "folder-open",
        include_str!("../../assets/icons/folder-open.svg"),
    ),
    ("gauge", include_str!("../../assets/icons/gauge.svg")),
    (
        "git-compare",
        include_str!("../../assets/icons/git-compare.svg"),
    ),
    ("globe", include_str!("../../assets/icons/globe.svg")),
    ("history", include_str!("../../assets/icons/history.svg")),
    ("info", include_str!("../../assets/icons/info.svg")),
    ("key", include_str!("../../assets/icons/key.svg")),
    (
        "list-filter",
        include_str!("../../assets/icons/list-filter.svg"),
    ),
    ("loader", include_str!("../../assets/icons/loader.svg")),
    ("minus", include_str!("../../assets/icons/minus.svg")),
    ("moon", include_str!("../../assets/icons/moon.svg")),
    ("palette", include_str!("../../assets/icons/palette.svg")),
    ("play", include_str!("../../assets/icons/play.svg")),
    ("plus", include_str!("../../assets/icons/plus.svg")),
    (
        "refresh-cw",
        include_str!("../../assets/icons/refresh-cw.svg"),
    ),
    (
        "rotate-ccw",
        include_str!("../../assets/icons/rotate-ccw.svg"),
    ),
    ("save", include_str!("../../assets/icons/save.svg")),
    ("search", include_str!("../../assets/icons/search.svg")),
    ("settings", include_str!("../../assets/icons/settings.svg")),
    (
        "shield-check",
        include_str!("../../assets/icons/shield-check.svg"),
    ),
    (
        "sliders-horizontal",
        include_str!("../../assets/icons/sliders-horizontal.svg"),
    ),
    ("sparkles", include_str!("../../assets/icons/sparkles.svg")),
    ("sun", include_str!("../../assets/icons/sun.svg")),
    ("timer", include_str!("../../assets/icons/timer.svg")),
    ("trash-2", include_str!("../../assets/icons/trash-2.svg")),
    (
        "triangle-alert",
        include_str!("../../assets/icons/triangle-alert.svg"),
    ),
    ("volume-2", include_str!("../../assets/icons/volume-2.svg")),
    ("wifi", include_str!("../../assets/icons/wifi.svg")),
    ("x", include_str!("../../assets/icons/x.svg")),
    ("zap", include_str!("../../assets/icons/zap.svg")),
];

/// Regista o loader de SVG e os bytes dos ícones no contexto.
pub(crate) fn install(ctx: &Context) {
    egui_extras::install_image_loaders(ctx);
    for (name, svg) in ICONS {
        ctx.include_bytes(format!("bytes://icons/{name}.svg"), svg.as_bytes().to_vec());
    }
}

fn image(name: &str, size: f32, color: Color32) -> Image<'static> {
    Image::from_uri(format!("bytes://icons/{name}.svg"))
        .fit_to_exact_size(egui::vec2(size, size))
        .tint(color)
}

/// Pinta um ícone num rectângulo específico (para widgets custom).
pub(crate) fn paint_icon(ui: &Ui, name: &str, rect: Rect, color: Color32) {
    image(name, rect.width().min(rect.height()), color).paint_at(ui, rect);
}
