//! Écran de détail : toutes les informations, puis modification ou suppression.

use eframe::egui::{self, Align, CornerRadius, Layout, Margin, RichText, Stroke};
use egui::{Color32, Vec2};

use super::theme;
use super::{bouton_danger, bouton_principal, carte, pastille, App};
use crate::calc;

impl App {
    pub(crate) fn ecran_detail(&mut self, ui: &mut egui::Ui, id: u64) {
        let mut modifier = false;
        let mut supprimer = false;
        let mut existe = true;

        if let Some(abonnement) = self.donnees.abonnements.iter().find(|a| a.id == id) {
            let aujourd_hui = self.aujourd_hui;
            let jours = calc::jours_restants(abonnement.prochaine, aujourd_hui);
            let couleur = theme::couleur_urgence(jours);
            let couleur_categorie = theme::couleur_categorie(abonnement.categorie);

            // En-tête teinté par la catégorie : la fiche se distingue au premier regard.
            let fond = theme::melange(theme::CARTE, couleur_categorie, 0.10);
            let bord = theme::melange(theme::BORDURE, couleur_categorie, 0.40);
            egui::Frame::new()
                .fill(fond)
                .stroke(Stroke::new(1.0_f32, bord))
                .corner_radius(CornerRadius::same(18))
                .inner_margin(Margin::symmetric(16, 14))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        let (rect, _) =
                            ui.allocate_exact_size(Vec2::splat(44.0), egui::Sense::hover());
                        ui.painter().rect_filled(
                            rect,
                            CornerRadius::same(14),
                            couleur_categorie.gamma_multiply(0.24),
                        );
                        ui.painter().text(
                            rect.center(),
                            egui::Align2::CENTER_CENTER,
                            abonnement.categorie.lettre(),
                            egui::FontId::proportional(18.0),
                            couleur_categorie,
                        );
                        ui.add_space(4.0);
                        ui.vertical(|ui| {
                            ui.add(
                                egui::Label::new(
                                    RichText::new(&abonnement.nom)
                                        .size(22.0)
                                        .strong()
                                        .color(theme::TEXTE),
                                )
                                .truncate(),
                            );
                            ui.label(
                                RichText::new(abonnement.categorie.libelle())
                                    .size(13.0)
                                    .color(couleur_categorie),
                            );
                        });
                    });

                    ui.add_space(14.0);
                    let taille_prix = if ui.available_width() < 260.0 {
                        24.0
                    } else {
                        28.0
                    };
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(calc::euros(abonnement.prix_cents))
                                .size(taille_prix)
                                .strong()
                                .color(theme::TEXTE),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            pastille(ui, &calc::texte_jours(jours), couleur);
                        });
                    });

                    ui.add_space(12.0);
                    ligne(
                        ui,
                        "Périodicité",
                        abonnement.periodicite.libelle(),
                        theme::TEXTE,
                    );
                    ligne(
                        ui,
                        "Prochain renouvellement",
                        &calc::date_longue(abonnement.prochaine),
                        theme::TEXTE,
                    );
                });

            ui.add_space(12.0);
            carte(ui, |ui| {
                ui.columns(2, |colonnes| {
                    cout(
                        &mut colonnes[0],
                        "Coût par mois",
                        &calc::euros(calc::equivalent_mensuel(
                            abonnement.prix_cents,
                            abonnement.periodicite,
                        )),
                    );
                    cout(
                        &mut colonnes[1],
                        "Coût par an",
                        &calc::euros(calc::equivalent_annuel(
                            abonnement.prix_cents,
                            abonnement.periodicite,
                        )),
                    );
                });
            });

            ui.add_space(18.0);
            if bouton_principal(ui, "Modifier") {
                modifier = true;
            }
            ui.add_space(6.0);
            if bouton_danger(ui, "Supprimer") {
                supprimer = true;
            }
            ui.add_space(10.0);
        } else {
            existe = false;
        }

        if !existe {
            self.ecran = super::Ecran::Accueil;
        } else if modifier {
            self.ouvrir_formulaire(Some(id));
        } else if supprimer {
            self.confirmation = Some(id);
        }
    }
}

fn cout(ui: &mut egui::Ui, etiquette: &str, valeur: &str) {
    ui.label(
        RichText::new(etiquette)
            .size(12.0)
            .color(theme::TEXTE_DOUX),
    );
    ui.add_space(2.0);
    ui.label(
        RichText::new(valeur)
            .size(20.0)
            .strong()
            .color(theme::TEXTE),
    );
}

fn ligne(ui: &mut egui::Ui, etiquette: &str, valeur: &str, couleur: Color32) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(etiquette)
                .size(13.0)
                .color(theme::TEXTE_DOUX),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(RichText::new(valeur).size(14.0).strong().color(couleur));
        });
    });
    ui.add_space(4.0);
    ui.painter().line_segment(
        [
            egui::pos2(ui.max_rect().left(), ui.cursor().top()),
            egui::pos2(ui.max_rect().right(), ui.cursor().top()),
        ],
        Stroke::new(1.0_f32, theme::BORDURE),
    );
    ui.add_space(4.0);
}
