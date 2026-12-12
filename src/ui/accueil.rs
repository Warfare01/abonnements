//! Écran d'accueil : résumé, liste triée par date, message si la liste est vide.

use chrono::NaiveDate;
use eframe::egui::{self, Align, Layout, RichText, CornerRadius, Stroke};
use egui::{Color32, Margin, Vec2};

use super::theme;
use super::{carte, pastille, App, Ecran};
use crate::calc;
use crate::model::Abonnement;

impl App {
    pub(crate) fn ecran_accueil(&mut self, ui: &mut egui::Ui) {
        let abonnements = self.donnees.abonnements.clone();
        let aujourd_hui = self.aujourd_hui;
        let mut ouvrir: Option<u64> = None;

        if abonnements.is_empty() {
            etat_vide(ui);
            return;
        }

        self.resume(ui, &abonnements);
        ui.add_space(16.0);
        super::titre_section(ui, "Prochains renouvellements");
        ui.add_space(2.0);

        let mut tries: Vec<&Abonnement> = abonnements.iter().collect();
        tries.sort_by(|a, b| a.prochaine.cmp(&b.prochaine).then_with(|| a.nom.cmp(&b.nom)));

        for abonnement in tries {
            if carte_abonnement(ui, abonnement, aujourd_hui).clicked() {
                ouvrir = Some(abonnement.id);
            }
            ui.add_space(8.0);
        }

        if let Some(id) = ouvrir {
            self.ecran = Ecran::Detail(id);
        }
    }

    fn resume(&self, ui: &mut egui::Ui, abonnements: &[Abonnement]) {
        let total_mois = calc::total_mensuel(abonnements);
        let total_an = calc::total_annuel(abonnements);
        let nombre = abonnements.len();

        let disponible = ui.available_width();
        let espace = 8.0;
        // Trois tuiles de largeur fixe : sur un téléphone, la dernière doit rester dans l'écran.
        let largeur = ((disponible - 2.0 * espace) / 3.0 - 1.0).max(72.0);
        let taille_valeur = if disponible < 380.0 { 15.0 } else { 19.0 };

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = espace;
            tuile(ui, largeur, "Par mois", &calc::euros(total_mois), theme::ACCENT, taille_valeur);
            tuile(ui, largeur, "Par an", &calc::euros(total_an), theme::TEXTE, taille_valeur);
            tuile(
                ui,
                largeur,
                "Actifs",
                &nombre.to_string(),
                theme::VERT,
                taille_valeur,
            );
        });
    }
}

fn tuile(
    ui: &mut egui::Ui,
    largeur: f32,
    etiquette: &str,
    valeur: &str,
    couleur: Color32,
    taille_valeur: f32,
) {
    let interieur = (largeur - 20.0).max(24.0);
    egui::Frame::new()
        .fill(theme::CARTE)
        .stroke(Stroke::new(1.0_f32, theme::BORDURE))
        .corner_radius(CornerRadius::same(16))
        .inner_margin(Margin::symmetric(10, 10))
        .show(ui, |ui| {
            ui.set_width(interieur);
            ui.label(RichText::new(etiquette).size(11.5).color(theme::TEXTE_DOUX));
            ui.add_space(2.0);
            ui.label(
                RichText::new(valeur)
                    .size(taille_valeur)
                    .strong()
                    .color(couleur),
            );
        });
}

fn carte_abonnement(ui: &mut egui::Ui, abonnement: &Abonnement, aujourd_hui: NaiveDate) -> egui::Response {
    let jours = calc::jours_restants(abonnement.prochaine, aujourd_hui);
    let couleur = theme::couleur_urgence(jours);
    let pleine_largeur = ui.available_width();

    let reponse = egui::Frame::new()
        .fill(theme::CARTE)
        .stroke(Stroke::new(1.0_f32, theme::BORDURE))
        .corner_radius(CornerRadius::same(18))
        .inner_margin(Margin::symmetric(16, 14))
        .show(ui, |ui| {
            ui.set_width((pleine_largeur - 32.0).max(60.0));
            ui.horizontal(|ui| {
                pastille_categorie(ui, abonnement);
                ui.add_space(10.0);
                ui.vertical(|ui| {
                    // Un nom long est coupé par « … » : il ne pousse plus la carte hors de l'écran.
                    ui.add(
                        egui::Label::new(
                            RichText::new(&abonnement.nom)
                                .size(17.5)
                                .strong()
                                .color(theme::TEXTE),
                        )
                        .truncate(),
                    );
                    ui.add_space(2.0);
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!(
                                "{} {}",
                                calc::euros(abonnement.prix_cents),
                                abonnement.periodicite.court()
                            ))
                            .size(13.5)
                            .color(theme::TEXTE_DOUX),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            pastille(ui, &calc::texte_jours(jours), couleur);
                        });
                    });
                });
            });

            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.add(
                    egui::Label::new(
                        RichText::new(format!(
                            "Renouvellement le {}",
                            calc::date_longue(abonnement.prochaine)
                        ))
                        .size(13.0)
                        .color(theme::TEXTE),
                    )
                    .truncate(),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new(abonnement.categorie.libelle())
                            .size(13.0)
                            .color(theme::couleur_categorie(abonnement.categorie)),
                    );
                });
            });
        })
        .response;

    // Barre de couleur à gauche : repère visuel rapide.
    let barre = egui::Rect::from_min_max(
        egui::pos2(reponse.rect.left(), reponse.rect.top() + 14.0),
        egui::pos2(reponse.rect.left() + 4.0, reponse.rect.bottom() - 14.0),
    );
    ui.painter().rect_filled(barre, CornerRadius::same(2), couleur);

    let interaction = ui.interact(
        reponse.rect,
        egui::Id::new(("carte_abonnement", abonnement.id)),
        egui::Sense::click(),
    );
    if interaction.hovered() {
        ui.painter().rect_stroke(
            reponse.rect,
            CornerRadius::same(18),
            Stroke::new(1.0_f32, theme::ACCENT.gamma_multiply(0.7)),
            egui::StrokeKind::Inside,
        );
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    interaction
}

fn pastille_categorie(ui: &mut egui::Ui, abonnement: &Abonnement) {
    let couleur = theme::couleur_categorie(abonnement.categorie);
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(34.0), egui::Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::same(11), couleur.gamma_multiply(0.22));
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        abonnement.categorie.lettre(),
        egui::FontId::proportional(14.0),
        couleur,
    );
}

fn etat_vide(ui: &mut egui::Ui) {
    ui.add_space(24.0);
    carte(ui, |ui| {
        ui.vertical_centered(|ui| {
            ui.add_space(10.0);
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(56.0), egui::Sense::hover());
            ui.painter()
                .circle_filled(rect.center(), 28.0, theme::ACCENT.gamma_multiply(0.18));
            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                "+",
                egui::FontId::proportional(30.0),
                theme::ACCENT,
            );
            ui.add_space(10.0);
            ui.label(
                RichText::new("Aucun abonnement pour le moment")
                    .size(18.0)
                    .strong()
                    .color(theme::TEXTE),
            );
            ui.add_space(4.0);
            ui.label(
                RichText::new(
                    "Ajoutez votre premier abonnement pour voir ce que vous payez chaque mois.",
                )
                .size(14.0)
                .color(theme::TEXTE_DOUX),
            );
            ui.add_space(12.0);
            ui.label(
                RichText::new("Utilisez le bouton « Ajouter un abonnement » en bas.")
                    .size(13.0)
                    .color(theme::TEXTE_DOUX),
            );
            ui.add_space(10.0);
        });
    });
}
