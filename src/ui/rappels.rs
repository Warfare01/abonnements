//! Écran des rappels : interrupteur, délai avant le renouvellement, liste prévue.

use chrono::NaiveDate;
use eframe::egui::{self, Align, Layout, RichText, CornerRadius, Stroke};
use egui::{Color32, Margin, Vec2};

use super::theme;
use super::{bouton_principal, carte, etiquette, App};
use crate::calc;
use crate::notify;

pub const DELAIS: [u16; 4] = [1, 3, 7, 30];

/// Texte d'un délai : « 1 jour », « 1 mois », « 12 jours ».
fn texte_delai(delai: u16) -> String {
    match delai {
        1 => "1 jour".to_string(),
        30 => "1 mois".to_string(),
        j => format!("{j} jours"),
    }
}

impl App {
    pub(crate) fn ecran_rappels(&mut self, ui: &mut egui::Ui) {
        let mut actifs = self.donnees.reglages.rappels_actifs;
        let mut jours_avant = self.donnees.reglages.jours_avant;
        let mut changer = false;

        carte(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new("Activer les rappels")
                            .size(16.0)
                            .strong()
                            .color(theme::TEXTE),
                    );
                    ui.label(
                        RichText::new("Une notification avant chaque renouvellement.")
                            .size(12.5)
                            .color(theme::TEXTE_DOUX),
                    );
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if interrupteur(ui, &mut actifs).changed() {
                        changer = true;
                    }
                });
            });
        });

        if changer {
            self.donnees.reglages.rappels_actifs = actifs;
            if actifs && self.notifs_disponibles {
                notify::demander_autorisation();
            }
            self.enregistrer();
        }

        let actifs = self.donnees.reglages.rappels_actifs;

        ui.add_space(12.0);
        ui.add_enabled_ui(actifs, |ui| {
            carte(ui, |ui| {
                ui.label(
                    RichText::new("Me prévenir")
                        .size(15.0)
                        .strong()
                        .color(if actifs { theme::TEXTE } else { theme::TEXTE_DOUX }),
                );
                ui.label(
                    RichText::new("Nombre de jours avant le renouvellement.")
                        .size(12.5)
                        .color(theme::TEXTE_DOUX),
                );
                ui.add_space(8.0);
                // Sur un téléphone, deux boutons par ligne : plus grands et plus faciles à toucher.
                let colonnes = if ui.available_width() >= 360.0 { 4.0 } else { 2.0 };
                let largeur = ((ui.available_width() - (colonnes - 1.0) * 8.0) / colonnes).max(70.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
                    for delai in DELAIS {
                        let choisi = jours_avant == delai;
                        let bouton = egui::Button::new(
                            RichText::new(texte_delai(delai)).size(14.5).color(if choisi {
                                Color32::WHITE
                            } else {
                                theme::TEXTE
                            }),
                        )
                        .fill(if choisi { theme::ACCENT } else { theme::CARTE2 })
                        .stroke(Stroke::new(1.0_f32, theme::BORDURE))
                        .corner_radius(CornerRadius::same(12));
                        if ui.add_sized([largeur, 46.0], bouton).clicked() && !choisi {
                            jours_avant = delai;
                            self.donnees.reglages.jours_avant = delai;
                            self.delai_texte = delai.to_string();
                            self.enregistrer();
                        }
                    }
                });

                ui.add_space(12.0);
                ui.label(
                    RichText::new("Ou indiquez le délai que vous voulez :")
                        .size(13.0)
                        .color(theme::TEXTE_DOUX),
                );
                let mut valider = false;
                ui.horizontal(|ui| {
                    let reponse = ui.add_sized(
                        [110.0, 44.0],
                        egui::TextEdit::singleline(&mut self.delai_texte)
                            .hint_text("12")
                            .font(egui::FontId::proportional(16.0)),
                    );
                    if reponse.lost_focus() {
                        valider = true;
                    }
                    ui.label(RichText::new("jours").size(14.0).color(theme::TEXTE_DOUX));
                });
                ui.label(
                    RichText::new("De 1 à 365 jours. Validez avec la touche Entrée.")
                        .size(12.0)
                        .color(theme::TEXTE_DOUX),
                );

                if valider {
                    match self.delai_texte.trim().parse::<u16>() {
                        Ok(valeur) if (1..=365).contains(&valeur) => {
                            self.donnees.reglages.jours_avant = valeur;
                            self.delai_texte = valeur.to_string();
                            self.enregistrer();
                        }
                        _ => {
                            self.delai_texte = self.donnees.reglages.jours_avant.to_string();
                        }
                    }
                }
            });
        });

        ui.add_space(12.0);

        if self.notifs_disponibles && self.notifs_bloquees {
            egui::Frame::new()
                .fill(theme::ROUGE.gamma_multiply(0.16))
                .stroke(Stroke::new(1.0_f32, theme::ROUGE.gamma_multiply(0.6)))
                .corner_radius(CornerRadius::same(16))
                .inner_margin(Margin::symmetric(14, 12))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        RichText::new("Les notifications sont bloquées")
                            .size(15.0)
                            .strong()
                            .color(theme::ROUGE),
                    );
                    ui.label(
                        RichText::new(
                            "Android empêche l'application d'afficher les rappels. Autorisez les notifications pour les recevoir.",
                        )
                        .size(13.5)
                        .color(theme::TEXTE),
                    );
                    ui.add_space(10.0);
                    if bouton_principal(ui, "Ouvrir les réglages des notifications") {
                        notify::ouvrir_reglages();
                    }
                });
            ui.add_space(12.0);
        }

        if !self.notifs_disponibles {
            carte(ui, |ui| {
                ui.label(
                    RichText::new("Rappels par notification : disponibles dans la version Android.")
                        .size(13.5)
                        .color(theme::TEXTE_DOUX),
                );
            });
            ui.add_space(12.0);
        }

        let abonnements = self.donnees.abonnements.clone();
        if abonnements.is_empty() {
            carte(ui, |ui| {
                ui.label(
                    RichText::new(
                        "Ajoutez un abonnement pour voir ici les rappels prévus.",
                    )
                    .size(14.0)
                    .color(theme::TEXTE_DOUX),
                );
            });
            return;
        }

        crate::ui::titre_section(ui, "Prochains rappels prévus");
        ui.add_space(2.0);

        if !actifs {
            carte(ui, |ui| {
                ui.label(
                    RichText::new("Les rappels sont désactivés. Aucune notification ne sera envoyée.")
                        .size(14.0)
                        .color(theme::TEXTE_DOUX),
                );
            });
            return;
        }

        let jours_avant = self.donnees.reglages.jours_avant;
        let aujourd_hui = self.aujourd_hui;
        let mut lignes: Vec<(NaiveDate, String, i64, NaiveDate)> = abonnements
            .iter()
            .filter_map(|a| {
                calc::date_rappel_effective(a, jours_avant, aujourd_hui).map(|jour| {
                    (jour, a.nom.clone(), a.prix_cents, a.prochaine)
                })
            })
            .collect();
        lignes.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));

        if lignes.is_empty() {
            carte(ui, |ui| {
                ui.label(
                    RichText::new("Aucun rappel prévu pour le moment.")
                        .size(14.0)
                        .color(theme::TEXTE_DOUX),
                );
            });
            return;
        }

        for (jour_rappel, nom, prix, prochaine) in lignes {
            carte(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new(format!("Rappel le {}", calc::date_longue(jour_rappel)))
                                .size(14.5)
                                .strong()
                                .color(theme::TEXTE),
                        );
                        ui.label(
                            RichText::new(format!(
                                "{nom} · {}, renouvellement le {}",
                                calc::euros(prix),
                                calc::date_courte(prochaine)
                            ))
                            .size(12.5)
                            .color(theme::TEXTE_DOUX),
                        );
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let jours = calc::jours_restants(jour_rappel, self.aujourd_hui);
                        super::pastille(ui, &calc::texte_jours(jours), theme::ACCENT);
                    });
                });
            });
            ui.add_space(8.0);
        }

        ui.add_space(6.0);
        etiquette(
            ui,
            "Les rappels restent actifs après la fermeture de l'application et après un redémarrage du téléphone.",
        );
        ui.add_space(10.0);
    }
}

/// Interrupteur rond, dessiné à la main pour rester lisible sur téléphone.
fn interrupteur(ui: &mut egui::Ui, actif: &mut bool) -> egui::Response {
    let (rect, mut reponse) =
        ui.allocate_exact_size(Vec2::new(52.0, 30.0), egui::Sense::click());
    if reponse.clicked() {
        *actif = !*actif;
        reponse.mark_changed();
    }
    let animation = ui.ctx().animate_bool(reponse.id, *actif);
    let fond = melange(theme::CARTE2, theme::VERT, animation);
    ui.painter().rect_filled(rect, CornerRadius::same(255), fond);
    let rayon = rect.height() * 0.5;
    let centre_x = rect.left() + rayon + (rect.width() - 2.0 * rayon) * animation;
    ui.painter().circle_filled(
        egui::pos2(centre_x, rect.center().y),
        rayon - 4.0,
        Color32::WHITE,
    );
    if reponse.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    reponse
}

fn melange(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let canal = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgb(canal(a.r(), b.r()), canal(a.g(), b.g()), canal(a.b(), b.b()))
}
