//! Couleurs et style : mode sombre, cartes arrondies, texte lisible.

use std::collections::BTreeMap;

use eframe::egui::{self, Color32, CornerRadius, FontFamily, FontId, Stroke, TextStyle};

use crate::model::Categorie;

pub const FOND: Color32 = Color32::from_rgb(0x0C, 0x0F, 0x15);
pub const CARTE: Color32 = Color32::from_rgb(0x15, 0x1A, 0x23);
pub const CARTE2: Color32 = Color32::from_rgb(0x1E, 0x25, 0x31);
pub const BORDURE: Color32 = Color32::from_rgb(0x28, 0x31, 0x42);
pub const TEXTE: Color32 = Color32::from_rgb(0xF4, 0xF7, 0xFB);
pub const TEXTE_DOUX: Color32 = Color32::from_rgb(0x99, 0xA4, 0xB7);
pub const ACCENT: Color32 = Color32::from_rgb(0x5B, 0x95, 0xFF);
pub const VERT: Color32 = Color32::from_rgb(0x3D, 0xD6, 0x8C);
pub const ORANGE: Color32 = Color32::from_rgb(0xFF, 0xB0, 0x20);
pub const ROUGE: Color32 = Color32::from_rgb(0xFF, 0x5C, 0x5C);
/// Texte foncé posé sur un fond clair (bandeau de confirmation).
pub const TEXTE_SUR_VERT: Color32 = Color32::from_rgb(0x05, 0x1F, 0x14);
/// Fond du bouton « Annuler » posé sur le bandeau vert.
pub const VERT_FONCE: Color32 = Color32::from_rgb(0x0A, 0x4A, 0x2F);

pub fn couleur_categorie(categorie: Categorie) -> Color32 {
    match categorie {
        Categorie::Streaming => Color32::from_rgb(0xF0, 0x4A, 0x4A),
        Categorie::Musique => Color32::from_rgb(0x22, 0xC5, 0x5E),
        Categorie::Sport => Color32::from_rgb(0xFF, 0x93, 0x2B),
        Categorie::Logiciel => Color32::from_rgb(0x5B, 0x95, 0xFF),
        Categorie::Telephone => Color32::from_rgb(0xA8, 0x7B, 0xFF),
        Categorie::Autre => Color32::from_rgb(0x8A, 0x96, 0xAA),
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

/// Mélange deux couleurs : `t = 0` donne `a`, `t = 1` donne `b`.
pub fn melange(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let canal = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgb(canal(a.r(), b.r()), canal(a.g(), b.g()), canal(a.b(), b.b()))
}

fn visuels_sombres() -> egui::Visuals {
    let mut v = egui::Visuals::dark();
    v.override_text_color = Some(TEXTE);
    v.panel_fill = FOND;
    v.window_fill = CARTE;
    v.extreme_bg_color = Color32::from_rgb(0x10, 0x14, 0x1C);
    v.faint_bg_color = CARTE2;
    v.window_stroke = Stroke::new(1.0_f32, BORDURE);
    v.window_corner_radius = CornerRadius::same(18);
    v.menu_corner_radius = CornerRadius::same(14);
    v.hyperlink_color = ACCENT;
    v.selection.bg_fill = ACCENT.gamma_multiply(0.5);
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

    v.widgets.hovered.bg_fill = Color32::from_rgb(0x2A, 0x33, 0x43);
    v.widgets.hovered.weak_bg_fill = Color32::from_rgb(0x2A, 0x33, 0x43);
    v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, ACCENT.gamma_multiply(0.7));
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
    // Sur téléphone, un texte sélectionné par erreur gêne : les étiquettes ne se sélectionnent pas.
    style.interaction.selectable_labels = false;
    ctx.set_style(style);
}
