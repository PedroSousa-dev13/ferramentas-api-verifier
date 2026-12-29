//! Sistema visual: tokens do tema (Night / Papel), fontes embutidas e estilos egui.
//! Regra: nenhuma cor hex fora deste ficheiro — os widgets usam apenas os campos do `Theme`.

use crate::core::provider::ProbeStatus;
use eframe::egui::{self, Color32, Context, Stroke, ThemePreference, Visuals};

mod fonts;
pub(crate) use fonts::{
    build_fonts, font_body, font_body_semi, font_display, font_hand, font_logo, font_mono,
    font_mono_bold, font_mono_italic, text_styles,
};

// ---------- Tokens ----------

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ThemeKind {
    Night,
    Papel,
}

#[allow(dead_code)]
#[derive(Clone, Copy)]
pub(crate) struct Theme {
    pub kind: ThemeKind,
    pub bg: Color32,
    pub surface: Color32,
    pub surface_hi: Color32,
    pub field: Color32,
    pub line: Color32,
    pub line_strong: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub faint: Color32,
    pub yellow: Color32,
    pub yellow_deep: Color32,
    /// Amarelo seguro para texto sobre superfícies (mais fundo no Papel).
    pub accent_text: Color32,
    pub cyan: Color32,
    pub cyan_deep: Color32,
    pub pink: Color32,
    pub pink_ink: Color32,
    pub violet: Color32,
    pub violet_ink: Color32,
    pub palm: Color32,
    pub success: Color32,
    pub danger: Color32,
    pub danger_fill: Color32,
    /// Cor de texto sobre preenchimentos claros (amarelo/ciano/rosa).
    pub on_ink: Color32,
    /// Sombra dura principal (rosa no Night; tinta no Papel).
    pub shadow_pink: Color32,
    pub shadow_cyan: Color32,
    /// Contorno escuro do wordmark/logo (tinta).
    pub shadow_ink: Color32,
    /// Sombra dura de superfícies neutras (cartões, botões Outline/Danger, popups).
    /// No Night é escura; no Papel é um tom de papel, para não parecer uma borda preta.
    pub shadow_neutral: Color32,
}

fn rgb(hex: u32) -> Color32 {
    Color32::from_rgb(
        ((hex >> 16) & 0xff) as u8,
        ((hex >> 8) & 0xff) as u8,
        (hex & 0xff) as u8,
    )
}

pub(crate) const NIGHT: Theme = Theme {
    kind: ThemeKind::Night,
    bg: Color32::from_rgb(3, 42, 57),             // #032a39
    surface: Color32::from_rgb(6, 56, 75),        // #06384b
    surface_hi: Color32::from_rgb(11, 74, 97),    // #0b4a61
    field: Color32::from_rgb(2, 29, 40),          // #021d28
    line: Color32::from_rgb(26, 89, 112),         // #1a5970
    line_strong: Color32::from_rgb(44, 117, 145), // #2c7591
    text: Color32::from_rgb(244, 251, 251),       // #f4fbfb
    muted: Color32::from_rgb(166, 201, 210),      // #a6c9d2
    faint: Color32::from_rgb(127, 169, 181),      // #7fa9b5
    yellow: Color32::from_rgb(247, 239, 110),     // #f7ef6e
    yellow_deep: Color32::from_rgb(233, 220, 53),
    accent_text: Color32::from_rgb(247, 239, 110),
    cyan: Color32::from_rgb(34, 236, 234), // #22ecea
    cyan_deep: Color32::from_rgb(18, 196, 194),
    pink: Color32::from_rgb(255, 45, 120),        // #ff2d78
    pink_ink: Color32::from_rgb(255, 107, 158),   // #ff6b9e
    violet: Color32::from_rgb(166, 108, 242),     // #a66cf2
    violet_ink: Color32::from_rgb(195, 156, 255), // #c39cff
    palm: Color32::from_rgb(79, 214, 92),         // #4fd65c
    success: Color32::from_rgb(111, 240, 138),    // #6ff08a
    danger: Color32::from_rgb(255, 122, 143),     // #ff7a8f
    danger_fill: Color32::from_rgb(255, 77, 106), // #ff4d6a
    on_ink: Color32::from_rgb(3, 42, 57),
    shadow_pink: Color32::from_rgb(255, 45, 120),
    shadow_cyan: Color32::from_rgb(34, 236, 234),
    shadow_ink: Color32::from_rgb(2, 29, 40),
    shadow_neutral: Color32::from_rgb(2, 29, 40),
};

pub(crate) const PAPEL: Theme = Theme {
    kind: ThemeKind::Papel,
    bg: Color32::from_rgb(251, 246, 233),         // #fbf6e9
    surface: Color32::from_rgb(255, 253, 246),    // #fffdf6
    surface_hi: Color32::from_rgb(243, 236, 216), // #f3ecd8
    field: Color32::from_rgb(255, 255, 255),
    line: Color32::from_rgb(217, 207, 174),        // #d9cfae
    line_strong: Color32::from_rgb(185, 171, 132), // #b9ab84
    text: Color32::from_rgb(3, 42, 57),            // night como tinta
    muted: Color32::from_rgb(76, 107, 118),        // #4c6b76
    faint: Color32::from_rgb(111, 143, 153),       // #6f8f99
    yellow: Color32::from_rgb(240, 217, 58),       // #f0d93a
    yellow_deep: Color32::from_rgb(214, 189, 34),
    accent_text: Color32::from_rgb(138, 92, 0),
    cyan: Color32::from_rgb(11, 143, 141), // #0b8f8d
    cyan_deep: Color32::from_rgb(8, 112, 111),
    pink: Color32::from_rgb(224, 22, 97), // #e01661
    pink_ink: Color32::from_rgb(190, 24, 84),
    violet: Color32::from_rgb(122, 72, 201), // #7a48c9
    violet_ink: Color32::from_rgb(103, 58, 180),
    palm: Color32::from_rgb(31, 143, 74),
    success: Color32::from_rgb(31, 143, 74), // #1f8f4a
    danger: Color32::from_rgb(201, 42, 74),  // #c92a4a
    danger_fill: Color32::from_rgb(201, 42, 74),
    on_ink: Color32::from_rgb(3, 42, 57),
    shadow_pink: Color32::from_rgb(224, 22, 97),
    shadow_cyan: Color32::from_rgb(15, 185, 183),
    shadow_ink: Color32::from_rgb(3, 42, 57),
    shadow_neutral: Color32::from_rgb(210, 197, 160), // #d2c5a0 — papel mais escuro, sem preto
};

pub(crate) fn theme(dark_mode: bool) -> Theme {
    if dark_mode {
        NIGHT
    } else {
        PAPEL
    }
}

impl Theme {
    /// Cor de texto legível sobre um preenchimento (contraste por luminância).
    pub(crate) fn ink_on(&self, bg: Color32) -> Color32 {
        let lum = 0.2126 * bg.r() as f32 + 0.7152 * bg.g() as f32 + 0.0722 * bg.b() as f32;
        if lum > 140.0 {
            self.on_ink
        } else {
            rgb(0xf4fbfb)
        }
    }

    pub(crate) fn dim(&self, color: Color32, opacity: f32) -> Color32 {
        color.gamma_multiply(opacity)
    }

    /// Contorno de botões/chips preenchidos ("sticker").
    /// No Night usa a tinta escura (funde-se com o fundo); no Papel usa um tom
    /// mais escuro do próprio preenchimento, para não parecer uma borda preta.
    pub(crate) fn sticker_stroke(&self, fill: Color32) -> Color32 {
        match self.kind {
            ThemeKind::Night => self.on_ink,
            ThemeKind::Papel => darken(fill, 0.72),
        }
    }
}

/// Escurece um RGB opaco mantendo o alpha (ao contrário de `gamma_multiply`,
/// que também reduz a opacidade).
fn darken(c: Color32, factor: f32) -> Color32 {
    let ch = |v: u8| (v as f32 * factor).round().clamp(0.0, 255.0) as u8;
    Color32::from_rgb(ch(c.r()), ch(c.g()), ch(c.b()))
}

/// Estilo visual de um badge de estado (preenchido ou contorno).
pub(crate) struct StatusStyle {
    pub fill: Color32,
    pub text: Color32,
    pub stroke: Option<Color32>,
}

pub(crate) fn status_style(t: &Theme, s: ProbeStatus) -> StatusStyle {
    match s {
        ProbeStatus::Ok => StatusStyle {
            fill: t.success,
            text: t.ink_on(t.success),
            stroke: None,
        },
        ProbeStatus::RateLimited => StatusStyle {
            fill: t.yellow,
            text: t.ink_on(t.yellow),
            stroke: None,
        },
        ProbeStatus::Deprecated => StatusStyle {
            fill: t.pink_ink,
            text: t.ink_on(t.pink_ink),
            stroke: None,
        },
        ProbeStatus::NoPermission => StatusStyle {
            fill: t.violet_ink,
            text: t.ink_on(t.violet_ink),
            stroke: None,
        },
        ProbeStatus::ProviderError => StatusStyle {
            fill: t.danger_fill,
            text: t.ink_on(t.danger_fill),
            stroke: None,
        },
        ProbeStatus::Inconclusive => StatusStyle {
            fill: t.surface,
            text: t.muted,
            stroke: Some(t.line_strong),
        },
        ProbeStatus::Pending => StatusStyle {
            fill: t.surface,
            text: t.faint,
            stroke: Some(t.line),
        },
    }
}

// ---------- Fontes ----------
// `build_fonts`, `text_styles` e os helpers de família vivem em `fonts.rs`.

fn visuals(t: &Theme) -> Visuals {
    let mut v = if t.kind == ThemeKind::Night {
        Visuals::dark()
    } else {
        Visuals::light()
    };
    let radius = egui::CornerRadius::same(14);
    v.dark_mode = t.kind == ThemeKind::Night;
    v.override_text_color = Some(t.text);
    v.weak_text_color = Some(t.muted);
    v.panel_fill = t.bg;
    v.window_fill = t.surface;
    v.window_stroke = Stroke::new(2.0, t.line);
    v.window_corner_radius = egui::CornerRadius::same(24);
    v.menu_corner_radius = egui::CornerRadius::same(14);
    v.window_shadow = egui::epaint::Shadow {
        offset: [6, 6],
        blur: 0,
        spread: 0,
        color: t.shadow_neutral,
    };
    v.popup_shadow = egui::epaint::Shadow {
        offset: [4, 4],
        blur: 0,
        spread: 0,
        color: t.shadow_neutral,
    };
    v.hyperlink_color = t.cyan;
    v.faint_bg_color = t.surface_hi;
    v.extreme_bg_color = t.field;
    v.text_edit_bg_color = Some(t.field);
    v.code_bg_color = t.field;
    v.warn_fg_color = t.yellow;
    v.error_fg_color = t.danger;
    v.selection.bg_fill = t.yellow;
    v.selection.stroke = Stroke::new(1.5, t.ink_on(t.yellow));
    v.text_cursor.stroke = Stroke::new(2.0, t.cyan);

    let inactive = egui::style::WidgetVisuals {
        bg_fill: t.field,
        weak_bg_fill: t.surface,
        bg_stroke: Stroke::new(2.0, t.line),
        corner_radius: radius,
        fg_stroke: Stroke::new(1.5, t.text),
        expansion: 0.0,
    };
    let hovered = egui::style::WidgetVisuals {
        bg_fill: t.surface_hi,
        weak_bg_fill: t.surface_hi,
        bg_stroke: Stroke::new(2.0, t.line_strong),
        corner_radius: radius,
        fg_stroke: Stroke::new(1.5, t.text),
        expansion: 0.0,
    };
    let active = egui::style::WidgetVisuals {
        bg_fill: t.surface_hi,
        weak_bg_fill: t.surface_hi,
        bg_stroke: Stroke::new(2.0, t.cyan),
        corner_radius: radius,
        fg_stroke: Stroke::new(1.5, t.text),
        expansion: 0.0,
    };
    let open = egui::style::WidgetVisuals {
        bg_fill: t.surface_hi,
        weak_bg_fill: t.surface_hi,
        bg_stroke: Stroke::new(2.0, t.cyan),
        corner_radius: radius,
        fg_stroke: Stroke::new(1.5, t.text),
        expansion: 0.0,
    };
    let noninteractive = egui::style::WidgetVisuals {
        bg_fill: t.surface,
        weak_bg_fill: t.surface,
        bg_stroke: Stroke::new(1.0, t.line),
        corner_radius: radius,
        fg_stroke: Stroke::new(1.5, t.text),
        expansion: 0.0,
    };
    v.widgets = egui::style::Widgets {
        noninteractive,
        inactive,
        hovered,
        active,
        open,
    };
    v
}

/// Tema ativo guardado no contexto (para widgets do kit).
pub(crate) fn current(ctx: &Context) -> Theme {
    let dark = ctx.data(|d| {
        d.get_temp::<bool>(egui::Id::unique("av_theme_dark"))
            .unwrap_or(true)
    });
    theme(dark)
}

pub(crate) fn animations_enabled(ctx: &Context) -> bool {
    ctx.data(|d| {
        d.get_temp::<bool>(egui::Id::unique("av_animations"))
            .unwrap_or(true)
    })
}

/// Tema ativo a partir de um `Ui`.
pub(crate) fn current_ui(ui: &egui::Ui) -> Theme {
    current(ui.ctx())
}

/// Instala fontes e ícones uma única vez por contexto.
pub(crate) fn ensure_installed(ctx: &Context) {
    let id = egui::Id::unique("av_theme_installed");
    let done = ctx.data(|d| d.get_temp::<bool>(id).unwrap_or(false));
    if done {
        return;
    }
    ctx.set_fonts(build_fonts());
    crate::ui::icons::install(ctx);
    ctx.data_mut(|d| d.insert_temp(id, true));
}

/// Sincroniza a barra de título nativa com o tema ativo (Night = escura,
/// Papel = clara). Sem isto a barra do Windows fica sempre preta no arranque.
/// Só reenvia o comando quando o tema muda.
fn sync_titlebar(ctx: &Context, dark_mode: bool) {
    let id = egui::Id::unique("av_titlebar_dark");
    let current = ctx.data(|d| d.get_temp::<bool>(id));
    if current == Some(dark_mode) {
        return;
    }
    ctx.send_viewport_cmd(egui::ViewportCommand::SetTheme(if dark_mode {
        egui::SystemTheme::Dark
    } else {
        egui::SystemTheme::Light
    }));
    ctx.data_mut(|d| d.insert_temp(id, dark_mode));
}

/// Força o reenvio do tema à barra de título nativa (ex.: depois de voltar a
/// mostrar as decorações da janela no fim do splash).
pub(crate) fn resync_titlebar(ctx: &Context) {
    ctx.data_mut(|d| d.remove::<bool>(egui::Id::unique("av_titlebar_dark")));
}

/// Aplica o tema e estilos. Barato o suficiente para chamar a cada frame.
pub(crate) fn apply(ctx: &Context, dark_mode: bool, animations: bool) {
    ensure_installed(ctx);
    let t = theme(dark_mode);
    ctx.data_mut(|d| {
        d.insert_temp(egui::Id::unique("av_theme_dark"), dark_mode);
        d.insert_temp(egui::Id::unique("av_animations"), animations);
    });
    let theme_pref = if dark_mode {
        ThemePreference::Dark
    } else {
        ThemePreference::Light
    };
    ctx.set_theme(theme_pref);
    sync_titlebar(ctx, dark_mode);
    let egui_theme = if dark_mode {
        egui::Theme::Dark
    } else {
        egui::Theme::Light
    };
    ctx.set_visuals_of(egui_theme, visuals(&t));
    let styles = text_styles();
    ctx.all_styles_mut(|s| {
        s.text_styles = styles.clone();
        s.spacing.item_spacing = egui::vec2(10.0, 10.0);
        s.spacing.button_padding = egui::vec2(12.0, 8.0);
        s.spacing.interact_size = egui::vec2(44.0, 36.0);
        s.spacing.scroll.bar_width = 10.0;
        s.spacing.scroll.handle_min_length = 32.0;
        s.spacing.scroll.bar_inner_margin = 4.0;
        s.spacing.scroll.floating = true;
        s.animation_time = if animations { 0.24 } else { 0.0 };
    });
}

#[cfg(test)]
mod tests {
    use super::fonts::{fam, F_BODY, F_DISPLAY, F_HAND, F_LOGO, F_MONO};
    use super::*;

    #[test]
    fn ink_on_picks_contrast() {
        assert_eq!(NIGHT.ink_on(NIGHT.yellow), NIGHT.on_ink);
        assert_eq!(NIGHT.ink_on(NIGHT.danger_fill), rgb(0xf4fbfb));
        assert_eq!(PAPEL.ink_on(PAPEL.success), rgb(0xf4fbfb));
    }

    #[test]
    fn sticker_stroke_keeps_papel_free_of_black_borders() {
        assert_eq!(NIGHT.sticker_stroke(NIGHT.yellow), NIGHT.on_ink);
        let s = PAPEL.sticker_stroke(PAPEL.yellow);
        assert_ne!(s, PAPEL.on_ink);
        assert_eq!(s.a(), 255);
        assert!(s.r() < PAPEL.yellow.r() && s.r() > s.b());
    }

    #[test]
    fn papel_neutral_shadow_is_warm_not_black() {
        let lum =
            |c: Color32| 0.2126 * c.r() as f32 + 0.7152 * c.g() as f32 + 0.0722 * c.b() as f32;
        assert!(lum(PAPEL.shadow_neutral) > 160.0);
        assert_ne!(PAPEL.shadow_neutral, PAPEL.shadow_ink);
        // o contorno do wordmark continua a tinta escura
        assert_eq!(PAPEL.shadow_ink, PAPEL.on_ink);
        // no Night a sombra neutra mantém-se igual à sombra de tinta
        assert_eq!(NIGHT.shadow_neutral, NIGHT.shadow_ink);
    }

    #[test]
    fn fonts_build_with_all_families() {
        let fd = build_fonts();
        for name in [F_DISPLAY, F_HAND, F_MONO, F_BODY, F_LOGO] {
            assert!(
                fd.families.contains_key(&fam(name)),
                "missing family {name}"
            );
        }
    }
}
