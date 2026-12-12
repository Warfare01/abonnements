//! Couleurs et style : mode sombre, cartes arrondies, texte lisible.

use std::collections::BTreeMap;

use eframe::egui::{self, Color32, FontFamily, FontId, CornerRadius, Stroke, TextStyle};

use crate::model::Categorie;

pub const FOND: Color32 = Color32::from_rgb(0x10, 0x12, 0x18);
pub const CARTE: Color32 = Color32::from_rgb(0x1A, 0x1E, 0x26);
pub const CARTE2: Color32 = Color32::from_rgb(0x24, 0x2A, 0x36);
pub const BORDURE: Color32 = Color32::from_rgb(0x2C, 0x33, 0x40);
pub const TEXTE: Color32 = Color32::from_rgb(0xF3, 0xF5, 0xF9);
pub const TEXTE_DOUX: Color32 = Color32::from_rgb(0x9B, 0xA4, 0xB4);
pub const ACCENT: Color32 = Color32::from_rgb(0x4D, 0x8B, 0xFF);
pub const VERT: Color32 = Color32::from_rgb(0x3D, 0xC9, 0x74);
pub const ORANGE: Color32 = Color32::from_rgb(0xF5, 0xA6, 0x2A);
pub const ROUGE: Color32 = Color32::from_rgb(0xEF, 0x4F, 0x4F);

pub fn couleur_categorie(categorie: Categorie) -> Color32 {
    match categorie {
        Categorie::Streaming => Color32::from_rgb(0xE5, 0x3E, 0x3E),
        Categorie::Musique => Color32::from_rgb(0x1D, 0xB9, 0x54),
        Categorie::Sport => Color32::from_rgb(0xF5, 0x8A, 0x1F),
        Categorie::Logiciel => Color32::from_rgb(0x4D, 0x8B, 0xFF),
        Categorie::Telephone => Color32::from_rgb(0x9B, 0x6C, 0xF5),
        Categorie::Autre => Color32::from_rgb(0x7A, 0x85, 0x96),
    }
}

/// Vert loin, orange sous 7 jours, rouge sous 3 jours.
pub fn couleur_urgence(jours: i64) -> Color32 {
    if jours <= 3 {
        ROUGE
    } else if jours <= 7 {
        ORANGE
    } else {
        VERT
    }
}

fn visuels_sombres() -> egui::Visuals {
    let mut v = egui::Visuals::dark();
    v.override_text_color = Some(TEXTE);
    v.panel_fill = FOND;
    v.window_fill = CARTE;
    v.extreme_bg_color = Color32::from_rgb(0x15, 0x19, 0x20);
    v.faint_bg_color = CARTE2;
    v.window_stroke = Stroke::new(1.0_f32, BORDURE);
    v.window_corner_radius = CornerRadius::same(18);
    v.menu_corner_radius = CornerRadius::same(14);
    v.hyperlink_color = ACCENT;
    v.selection.bg_fill = ACCENT.gamma_multiply(0.55);
    v.selection.stroke = Stroke::new(1.0_f32, Color32::WHITE);

    for widget in [
        &mut v.widgets.noninteractive,
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.open,
    ] {
        widget.corner_radius = CornerRadius::same(12);
    }
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDURE);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXTE);

    v.widgets.inactive.bg_fill = CARTE2;
    v.widgets.inactive.weak_bg_fill = CARTE2;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, BORDURE);
    v.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXTE);

    v.widgets.hovered.bg_fill = Color32::from_rgb(0x2F, 0x37, 0x46);
    v.widgets.hovered.weak_bg_fill = Color32::from_rgb(0x2F, 0x37, 0x46);
    v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, ACCENT.gamma_multiply(0.6));
    v.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, TEXTE);

    v.widgets.active.bg_fill = ACCENT;
    v.widgets.active.weak_bg_fill = ACCENT;
    v.widgets.active.bg_stroke = Stroke::new(1.0_f32, ACCENT);
    v.widgets.active.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);

    v
}

pub fn appliquer(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();
    style.visuals = visuels_sombres();
    style.text_styles = BTreeMap::from([
        (
            TextStyle::Heading,
            FontId::new(24.0, FontFamily::Proportional),
        ),
        (TextStyle::Body, FontId::new(16.0, FontFamily::Proportional)),
        (TextStyle::Button, FontId::new(16.0, FontFamily::Proportional)),
        (TextStyle::Small, FontId::new(13.0, FontFamily::Proportional)),
        (
            TextStyle::Monospace,
            FontId::new(15.0, FontFamily::Monospace),
        ),
    ]);
    style.spacing.item_spacing = egui::vec2(8.0, 8.0);
    style.spacing.button_padding = egui::vec2(14.0, 10.0);
    style.spacing.scroll = egui::style::ScrollStyle::thin();
    ctx.set_style(style);
}
