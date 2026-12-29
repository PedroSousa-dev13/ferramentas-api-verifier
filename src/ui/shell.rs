//! Shell da aplicação: header (56px), rail de navegação (216px), router de páginas e toasts.

use crate::app::{ApiVerifierApp, Page};
use crate::core::i18n::{tr, Lang};
use crate::store::db::{load_alerts, load_run_details, load_runs};
use crate::ui::icons;
use crate::ui::kit::card::outlined_text;
use crate::ui::kit::{feedback, icon_button, select_chip, Variant};
use crate::ui::pages;
use crate::ui::theme::{self, font_logo, font_mono, font_mono_bold, font_mono_italic};
use eframe::egui::{
    self, Align, Align2, Color32, CursorIcon, Frame, Id, Layout, Margin, Order, Pos2, Rect,
    RichText, Sense, Stroke, StrokeKind, Ui, Vec2,
};

const RAIL_W: f32 = 216.0;
const HEADER_H: f32 = 56.0;

pub(crate) fn show(app: &mut ApiVerifierApp, ui: &mut Ui) {
    let t = theme::current_ui(ui);

    // ---- Header ----
    egui::Panel::top("av_header")
        .exact_size(HEADER_H)
        .frame(
            Frame::new()
                .fill(t.bg)
                .inner_margin(Margin::symmetric(18, 8)),
        )
        .show(ui, |ui| header(app, ui));

    // ---- Rail ----
    egui::Panel::left("av_rail")
        .exact_size(RAIL_W)
        .frame(
            Frame::new()
                .fill(t.surface)
                .inner_margin(Margin::symmetric(14, 18)),
        )
        .show(ui, |ui| rail(app, ui));

    // ---- Página ativa ----
    egui::CentralPanel::default()
        .frame(
            Frame::new()
                .fill(t.bg)
                .inner_margin(Margin::symmetric(26, 16)),
        )
        .show(ui, |ui| match app.page {
            Page::Verify => pages::verify::show(app, ui),
            Page::History => pages::history::show(app, ui),
            Page::Compare => pages::compare::show(app, ui),
            Page::Alerts => pages::alerts::show(app, ui),
            Page::Settings => pages::settings::show(app, ui),
        });

    toasts(app, ui.ctx());
}

fn header(app: &mut ApiVerifierApp, ui: &mut Ui) {
    let t = theme::current_ui(ui);
    ui.horizontal_centered(|ui| {
        // Wordmark
        let (logo_rect, _) = ui.allocate_exact_size(Vec2::new(176.0, 38.0), Sense::hover());
        outlined_text(
            ui.painter(),
            Pos2::new(logo_rect.left(), logo_rect.center().y),
            Align2::LEFT_CENTER,
            tr(app.lang, "title"),
            font_logo(27.0),
            t.yellow,
            t.shadow_ink,
        );

        let right_w = 250.0;
        let pill_w = (ui.available_width() - right_w).clamp(140.0, 560.0);
        status_pill(app, ui, pill_w);

        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(
                RichText::new(format!("v{}", env!("CARGO_PKG_VERSION")))
                    .font(font_mono(11.5))
                    .color(t.faint),
            );
            let tip = match (app.dark_mode, app.lang) {
                (true, Lang::Pt) => "Mudar para tema Papel",
                (true, Lang::En) => "Switch to Paper theme",
                (false, Lang::Pt) => "Mudar para tema Night",
                (false, Lang::En) => "Switch to Night theme",
            };
            if icon_button(
                ui,
                if app.dark_mode { "sun" } else { "moon" },
                tip,
                Variant::Ghost,
                true,
            )
            .clicked()
            {
                app.dark_mode = !app.dark_mode;
                app.settings_dirty = true;
            }
            for l in [Lang::En, Lang::Pt] {
                if select_chip(ui, app.lang == l, l.short()).clicked() && app.lang != l {
                    app.lang = l;
                    app.settings_dirty = true;
                }
            }
        });
    });
}

fn status_pill(app: &ApiVerifierApp, ui: &mut Ui, width: f32) {
    let t = theme::current_ui(ui);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 32.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, 16, t.surface);
    p.rect_stroke(rect, 16, Stroke::new(2.0, t.line), StrokeKind::Inside);
    let busy = app.loading_models || app.probing;
    let dot = if busy { t.yellow } else { t.cyan };
    let dot_c = Pos2::new(rect.left() + 16.0, rect.center().y);
    if busy {
        crate::ui::kit::button::spinner(ui, dot_c, 5.0, dot, 2.0);
    } else {
        p.circle_filled(dot_c, 4.5, dot);
    }
    let max_w = rect.width() - 38.0;
    let font = font_mono(12.0);
    let mut text = app.status.clone();
    if p.layout_no_wrap(text.clone(), font.clone(), t.muted)
        .size()
        .x
        > max_w
    {
        while text.chars().count() > 4
            && p.layout_no_wrap(format!("{text}…"), font.clone(), t.muted)
                .size()
                .x
                > max_w
        {
            text.pop();
        }
        text.push('…');
    }
    p.text(
        Pos2::new(rect.left() + 28.0, rect.center().y),
        Align2::LEFT_CENTER,
        text,
        font,
        t.muted,
    );
}

struct NavItem {
    page: Page,
    icon: &'static str,
    label_key: &'static str,
    key: &'static str,
}

fn rail(app: &mut ApiVerifierApp, ui: &mut Ui) {
    let t = theme::current_ui(ui);
    let items = [
        NavItem {
            page: Page::Verify,
            icon: "zap",
            label_key: "nav_verify",
            key: "1",
        },
        NavItem {
            page: Page::History,
            icon: "history",
            label_key: "nav_history",
            key: "2",
        },
        NavItem {
            page: Page::Compare,
            icon: "git-compare",
            label_key: "nav_compare",
            key: "3",
        },
        NavItem {
            page: Page::Alerts,
            icon: "bell",
            label_key: "nav_alerts",
            key: "4",
        },
        NavItem {
            page: Page::Settings,
            icon: "settings",
            label_key: "nav_settings",
            key: "5",
        },
    ];
    ui.label(
        RichText::new(tr(app.lang, "title").to_uppercase() + " /")
            .font(font_mono(10.5))
            .color(t.faint),
    );
    ui.add_space(8.0);
    for item in items {
        let resp = rail_item(
            ui,
            app.page == item.page,
            item.icon,
            tr(app.lang, item.label_key),
            item.key,
        );
        if resp.clicked() && app.page != item.page {
            app.page = item.page;
            match item.page {
                Page::History => {
                    app.runs = load_runs().unwrap_or_default();
                    if let Some(id) = app.selected_run {
                        app.run_details = load_run_details(id).unwrap_or_default();
                    }
                }
                Page::Compare => {
                    app.runs = load_runs().unwrap_or_default();
                    if let Some(id) = app.diff_run_a {
                        app.diff_details_a = load_run_details(id).unwrap_or_default();
                    }
                    if let Some(id) = app.diff_run_b {
                        app.diff_details_b = load_run_details(id).unwrap_or_default();
                    }
                }
                Page::Alerts => {
                    app.alerts = load_alerts().unwrap_or_default();
                }
                _ => {}
            }
        }
        ui.add_space(4.0);
    }

    let remaining = (ui.available_height() - 72.0).max(0.0);
    ui.add_space(remaining);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 62.0), Sense::hover());
    feedback::squiggle(
        ui.painter(),
        Pos2::new(rect.left(), rect.top() + 8.0),
        70.0,
        t.line_strong,
        2.0,
    );
    ui.label(
        RichText::new(format!("v{}", env!("CARGO_PKG_VERSION")))
            .font(font_mono_bold(12.0))
            .color(t.accent_text),
    );
    ui.label(
        RichText::new(if app.lang == Lang::Pt {
            "atalhos: ctrl + 1…5"
        } else {
            "shortcuts: ctrl + 1…5"
        })
        .font(font_mono(10.5))
        .color(t.faint),
    );
}

fn rail_item(ui: &mut Ui, active: bool, icon: &str, label: &str, key: &str) -> egui::Response {
    let t = theme::current_ui(ui);
    let w = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 44.0), Sense::click());
    let hover = resp.hovered();
    let p = ui.painter();
    let (fill, fg) = if active {
        (t.yellow, t.ink_on(t.yellow))
    } else if hover {
        (t.surface_hi, t.text)
    } else {
        (Color32::TRANSPARENT, t.muted)
    };
    if fill != Color32::TRANSPARENT {
        p.rect_filled(rect, 14, fill);
        p.rect_stroke(
            rect,
            14,
            Stroke::new(
                2.0,
                if active {
                    t.sticker_stroke(t.yellow)
                } else {
                    t.line_strong
                },
            ),
            StrokeKind::Inside,
        );
    }
    if active {
        feedback::squiggle(
            p,
            Pos2::new(rect.left() + 14.0, rect.bottom() - 7.0),
            rect.width() - 28.0,
            t.pink_ink,
            2.5,
        );
    }
    let ic = Rect::from_center_size(
        Pos2::new(rect.left() + 26.0, rect.center().y),
        Vec2::splat(19.0),
    );
    icons::paint_icon(ui, icon, ic, fg);
    p.text(
        Pos2::new(rect.left() + 46.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        font_mono_italic(13.5),
        fg,
    );
    p.text(
        Pos2::new(rect.right() - 14.0, rect.center().y),
        Align2::RIGHT_CENTER,
        key,
        font_mono(10.5),
        if active {
            t.ink_on(t.yellow).gamma_multiply(0.6)
        } else {
            t.faint
        },
    );
    resp.on_hover_cursor(CursorIcon::PointingHand)
}

fn toasts(app: &mut ApiVerifierApp, ctx: &egui::Context) {
    app.toasts.retain(|t| t.born.elapsed().as_secs_f32() < 4.0);
    if app.toasts.is_empty() {
        return;
    }
    let t = theme::current(ctx);
    let anim = theme::animations_enabled(ctx);
    let list: Vec<(String, f32)> = app
        .toasts
        .iter()
        .rev()
        .map(|t| (t.text.clone(), t.born.elapsed().as_secs_f32()))
        .collect();
    egui::Area::new(Id::unique("av_toasts"))
        .anchor(Align2::RIGHT_BOTTOM, [-26.0, -26.0])
        .order(Order::Foreground)
        .interactable(false)
        .show(ctx, |ui| {
            ui.with_layout(Layout::bottom_up(Align::RIGHT), |ui| {
                for (text, age) in list {
                    let appear = if anim {
                        (age / 0.25).clamp(0.0, 1.0)
                    } else {
                        1.0
                    };
                    let ease = 1.0 - (1.0 - appear).powi(3);
                    let fade = ((4.0 - age) / 0.35).clamp(0.0, 1.0);
                    ui.set_opacity(ease * fade);
                    ui.add_space((1.0 - ease) * 10.0);
                    feedback::toast_card(ui, &text, t.pink);
                    ui.add_space(10.0);
                }
            });
        });
    ctx.request_repaint_after(std::time::Duration::from_millis(80));
}
