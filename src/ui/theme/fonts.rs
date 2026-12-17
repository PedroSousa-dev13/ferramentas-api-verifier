//! Fontes embutidas e estilos de texto do sistema visual.

use eframe::egui::{FontData, FontDefinitions, FontFamily, FontId, TextStyle};
use std::collections::BTreeMap;
use std::sync::Arc;

// ---------- Famílias tipográficas ----------

pub(crate) const F_DISPLAY: &str = "display";
pub(crate) const F_HAND: &str = "hand";
pub(crate) const F_MONO: &str = "mono";
pub(crate) const F_MONO_BOLD: &str = "mono_bold";
pub(crate) const F_MONO_ITALIC: &str = "mono_italic";
pub(crate) const F_BODY: &str = "body";
pub(crate) const F_BODY_SEMI: &str = "body_semi";
pub(crate) const F_BODY_BOLD: &str = "body_bold";
pub(crate) const F_LOGO: &str = "logo";

pub(crate) fn fam(name: &str) -> FontFamily {
    FontFamily::Name(name.into())
}

pub(crate) fn font_display(size: f32) -> FontId {
    FontId::new(size, fam(F_DISPLAY))
}
pub(crate) fn font_hand(size: f32) -> FontId {
    FontId::new(size, fam(F_HAND))
}
pub(crate) fn font_mono(size: f32) -> FontId {
    FontId::new(size, fam(F_MONO))
}
pub(crate) fn font_mono_bold(size: f32) -> FontId {
    FontId::new(size, fam(F_MONO_BOLD))
}
pub(crate) fn font_mono_italic(size: f32) -> FontId {
    FontId::new(size, fam(F_MONO_ITALIC))
}
pub(crate) fn font_body(size: f32) -> FontId {
    FontId::new(size, fam(F_BODY))
}
pub(crate) fn font_body_semi(size: f32) -> FontId {
    FontId::new(size, fam(F_BODY_SEMI))
}
#[allow(dead_code)]
pub(crate) fn font_body_bold(size: f32) -> FontId {
    FontId::new(size, fam(F_BODY_BOLD))
}
pub(crate) fn font_logo(size: f32) -> FontId {
    FontId::new(size, fam(F_LOGO))
}

pub(crate) fn build_fonts() -> FontDefinitions {
    let mut fd = FontDefinitions::default();
    let fallback_prop = fd
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    let fallback_mono = fd
        .families
        .get(&FontFamily::Monospace)
        .cloned()
        .unwrap_or_default();

    let mut add = |name: &str, bytes: &'static [u8]| {
        fd.font_data
            .insert(name.to_string(), Arc::new(FontData::from_static(bytes)));
    };
    add(
        "sniglet",
        include_bytes!("../../../assets/fonts/Sniglet-ExtraBold.ttf"),
    );
    add(
        "gochi",
        include_bytes!("../../../assets/fonts/GochiHand-Regular.ttf"),
    );
    add(
        "spacemono",
        include_bytes!("../../../assets/fonts/SpaceMono-Regular.ttf"),
    );
    add(
        "spacemono_bold",
        include_bytes!("../../../assets/fonts/SpaceMono-Bold.ttf"),
    );
    add(
        "spacemono_italic",
        include_bytes!("../../../assets/fonts/SpaceMono-BoldItalic.ttf"),
    );
    add(
        "nunito",
        include_bytes!("../../../assets/fonts/Nunito-Regular.ttf"),
    );
    add(
        "nunito_semi",
        include_bytes!("../../../assets/fonts/Nunito-SemiBold.ttf"),
    );
    add(
        "nunito_bold",
        include_bytes!("../../../assets/fonts/Nunito-Bold.ttf"),
    );
    add(
        "chewy",
        include_bytes!("../../../assets/fonts/Chewy-Regular.ttf"),
    );

    let chain = |primary: &str, fallback: &Vec<String>| -> Vec<String> {
        let mut v = vec![primary.to_string()];
        for f in fallback {
            if !v.contains(f) {
                v.push(f.clone());
            }
        }
        v
    };

    fd.families
        .insert(fam(F_DISPLAY), chain("sniglet", &fallback_prop));
    fd.families
        .insert(fam(F_HAND), chain("gochi", &fallback_prop));
    fd.families
        .insert(fam(F_MONO), chain("spacemono", &fallback_mono));
    fd.families
        .insert(fam(F_MONO_BOLD), chain("spacemono_bold", &fallback_mono));
    fd.families.insert(
        fam(F_MONO_ITALIC),
        chain("spacemono_italic", &fallback_mono),
    );
    fd.families
        .insert(fam(F_BODY), chain("nunito", &fallback_prop));
    fd.families
        .insert(fam(F_BODY_SEMI), chain("nunito_semi", &fallback_prop));
    fd.families
        .insert(fam(F_BODY_BOLD), chain("nunito_bold", &fallback_prop));
    fd.families
        .insert(fam(F_LOGO), chain("chewy", &fallback_prop));

    // Famílias por omissão do egui também usam Nunito/Space Mono.
    fd.families
        .insert(FontFamily::Proportional, chain("nunito", &fallback_prop));
    fd.families
        .insert(FontFamily::Monospace, chain("spacemono", &fallback_mono));
    fd
}

pub(crate) fn text_styles() -> BTreeMap<TextStyle, FontId> {
    let mut m = BTreeMap::new();
    m.insert(TextStyle::Small, font_body(13.5));
    m.insert(TextStyle::Body, font_body(15.0));
    m.insert(TextStyle::Monospace, font_mono(13.5));
    m.insert(TextStyle::Button, font_display(15.0));
    m.insert(TextStyle::Heading, font_display(26.0));
    m.insert(TextStyle::Name("Display".into()), font_display(34.0));
    m.insert(TextStyle::Name("Hand".into()), font_hand(15.0));
    m.insert(TextStyle::Name("MonoLabel".into()), font_mono(12.5));
    m.insert(TextStyle::Name("MonoBadge".into()), font_mono(12.0));
    m.insert(TextStyle::Name("Logo".into()), font_logo(26.0));
    m
}
