//! Écran de détail : toutes les informations, puis modification ou suppression.

use eframe::egui::{self, Align, Layout, RichText, CornerRadius, Stroke};
use egui::{Color32, Vec2};

use super::theme;
use super::{bouton_danger, bouton_principal, carte, pastille, App};
use crate::calc;

impl App {
    pub(crate) fn ecran_detail(&mut self, ui: &mut egui::Ui, id: u64) {
        let Some(abonnement) = self
            .donnees
            .abonnements
            .iter()
            .find(|a| a.id == id)
            .cloned()
        else {
            self.ecran = super::Ecran::Accueil;
            return;
        };

        let jours = calc::jours_restants(abonnement.prochaine, self.aujourd_hui);
        let couleur = theme::couleur_urgence(jours);
        let couleur_categorie = theme::couleur_categorie(abonnement.categorie);
        let mut modifier = false;
        let mut supprimer = false;

        carte(ui, |ui| {
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(40.0), egui::Sense::hover());
                ui.painter()
                    .rect_filled(rect, CornerRadius::same(13), couleur_categorie.gamma_multiply(0.22));
                ui.painter().text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    abonnement.categorie.lettre(),
                    egui::FontId::proportional(16.0),
                    couleur_categorie,
                );
                ui.add_space(2.0);
                ui.vertical(|ui| {
                    ui.add(
                        egui::Label::new(
                            RichText::new(&abonnement.nom)
                                .size(21.0)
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
            ligne(ui, "Prix", &calc::euros(abonnement.prix_cents), theme::TEXTE);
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
            ligne(ui, "Catégorie", abonnement.categorie.libelle(), theme::TEXTE);

            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Temps restant")
                        .size(13.5)
                        .color(theme::TEXTE_DOUX),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    pastille(ui, &calc::texte_jours(jours), couleur);
                });
            });
        });

        ui.add_space(12.0);
        carte(ui, |ui| {
            ui.label(
                RichText::new(format!(
                    "Soit {} par mois et {} par an.",
                    calc::euros(apport_mensuel(abonnement.prix_cents, abonnement.periodicite)),
                    calc::euros(apport_annuel(abonnement.prix_cents, abonnement.periodicite))
                ))
                .size(13.5)
                .color(theme::TEXTE_DOUX),
            );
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

        if modifier {
            self.ouvrir_formulaire(Some(id));
        } else if supprimer {
            self.confirmation = Some(id);
        }
    }
}

fn apport_mensuel(prix_cents: i64, periodicite: crate::model::Periodicite) -> i64 {
    match periodicite {
        crate::model::Periodicite::Mensuel => prix_cents,
        crate::model::Periodicite::Annuel => (prix_cents as f64 / 12.0).round() as i64,
    }
}

fn apport_annuel(prix_cents: i64, periodicite: crate::model::Periodicite) -> i64 {
    match periodicite {
        crate::model::Periodicite::Mensuel => prix_cents * 12,
        crate::model::Periodicite::Annuel => prix_cents,
    }
}

fn ligne(ui: &mut egui::Ui, etiquette: &str, valeur: &str, couleur: Color32) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(etiquette)
                .size(13.5)
                .color(theme::TEXTE_DOUX),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(
                RichText::new(valeur)
                    .size(14.5)
                    .strong()
                    .color(couleur),
            );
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
