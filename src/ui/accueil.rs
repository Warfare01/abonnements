//! Écran d'accueil : résumé, dépenses par catégorie, recherche, tri et liste.

use chrono::NaiveDate;
use eframe::egui::{self, Align, CornerRadius, Layout, RichText, Stroke};
use egui::{Color32, Margin, Vec2};

use super::theme;
use super::{carte, pastille, App, Ecran, Tri};
use crate::calc;
use crate::model::{Abonnement, Categorie};

impl App {
    pub(crate) fn ecran_accueil(&mut self, ui: &mut egui::Ui) {
        if self.donnees.abonnements.is_empty() {
            etat_vide(ui);
            return;
        }

        self.resume(ui);
        ui.add_space(12.0);
        self.repartition(ui);
        ui.add_space(16.0);

        let aujourd_hui = self.aujourd_hui;
        let mut ouvrir: Option<u64> = None;
        let mut tout_afficher = false;

        {
            // La liste emprunte les abonnements : aucune copie de la liste à chaque image.
            let abonnements = &self.donnees.abonnements;

            // Recherche par nom (sans tenir compte des accents ni des majuscules).
            ui.add_sized(
                [ui.available_width(), 44.0],
                egui::TextEdit::singleline(&mut self.recherche)
                    .hint_text("Rechercher un abonnement…")
                    .font(egui::FontId::proportional(15.0)),
            );
            ui.add_space(8.0);

            // Filtre par catégorie.
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                if puce(ui, "Toutes", theme::ACCENT, self.filtre.is_none()) {
                    self.filtre = None;
                }
                for categorie in Categorie::TOUTES {
                    let choisi = self.filtre == Some(categorie);
                    if puce(
                        ui,
                        categorie.libelle(),
                        theme::couleur_categorie(categorie),
                        choisi,
                    ) {
                        self.filtre = if choisi { None } else { Some(categorie) };
                    }
                }
            });
            ui.add_space(8.0);

            // Tri de la liste.
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Trier par")
                        .size(12.0)
                        .color(theme::TEXTE_DOUX),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    for tri in Tri::TOUS.iter().rev() {
                        if bouton_tri(ui, tri.libelle(), self.tri == *tri) {
                            self.tri = *tri;
                        }
                    }
                });
            });
            ui.add_space(10.0);

            let recherche = texte_normalise(self.recherche.trim());
            let mut tries: Vec<&Abonnement> = abonnements
                .iter()
                .filter(|a| self.filtre.map_or(true, |c| a.categorie == c))
                .filter(|a| recherche.is_empty() || texte_normalise(&a.nom).contains(&recherche))
                .collect();

            match self.tri {
                Tri::Date => tries.sort_by(|a, b| {
                    a.prochaine
                        .cmp(&b.prochaine)
                        .then_with(|| a.nom.cmp(&b.nom))
                }),
                Tri::Prix => tries.sort_by(|a, b| {
                    calc::equivalent_mensuel(b.prix_cents, b.periodicite)
                        .cmp(&calc::equivalent_mensuel(a.prix_cents, a.periodicite))
                        .then_with(|| a.nom.cmp(&b.nom))
                }),
                Tri::Nom => tries.sort_by_cached_key(|a| texte_normalise(&a.nom)),
            }

            let filtre_actif = !recherche.is_empty() || self.filtre.is_some();
            let titre = match self.tri {
                Tri::Date => "Prochains renouvellements",
                Tri::Prix => "Abonnements par prix",
                Tri::Nom => "Abonnements par nom",
            };
            ui.horizontal(|ui| {
                super::titre_section(ui, titre);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let nombre = if filtre_actif {
                        format!("{} sur {}", tries.len(), abonnements.len())
                    } else if tries.len() > 1 {
                        format!("{} abonnements", tries.len())
                    } else {
                        "1 abonnement".to_string()
                    };
                    ui.label(RichText::new(nombre).size(12.0).color(theme::TEXTE_DOUX));
                });
            });
            ui.add_space(2.0);

            if tries.is_empty() {
                carte(ui, |ui| {
                    ui.label(
                        RichText::new("Aucun abonnement ne correspond à ces critères.")
                            .size(14.0)
                            .color(theme::TEXTE_DOUX),
                    );
                    ui.add_space(8.0);
                    if bouton_large_secondaire(ui, "Tout afficher") {
                        tout_afficher = true;
                    }
                });
            } else {
                for abonnement in tries {
                    if carte_abonnement(ui, abonnement, aujourd_hui).clicked() {
                        ouvrir = Some(abonnement.id);
                    }
                    ui.add_space(8.0);
                }
            }
        }

        if tout_afficher {
            self.recherche.clear();
            self.filtre = None;
        }
        if let Some(id) = ouvrir {
            self.ecran = Ecran::Detail(id);
        }
    }

    fn resume(&self, ui: &mut egui::Ui) {
        let abonnements = &self.donnees.abonnements;
        let total_mois = calc::total_mensuel(abonnements);
        let total_an = calc::total_annuel(abonnements);
        let nombre = abonnements.len();

        let disponible = ui.available_width();
        let espace = 8.0;
        // Trois tuiles de largeur fixe : sur un téléphone, la dernière doit rester dans l'écran.
        let largeur = ((disponible - 2.0 * espace) / 3.0 - 1.0).max(72.0);
        let taille_valeur = if disponible < 380.0 { 15.0 } else { 20.0 };

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = espace;
            tuile(
                ui,
                largeur,
                "Par mois",
                &calc::euros(total_mois),
                theme::ACCENT,
                taille_valeur,
            );
            tuile(
                ui,
                largeur,
                "Par an",
                &calc::euros(total_an),
                theme::TEXTE,
                taille_valeur,
            );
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

    /// Barres de dépense mensuelle par catégorie (seulement s'il y a plusieurs catégories).
    fn repartition(&self, ui: &mut egui::Ui) {
        let abonnements = &self.donnees.abonnements;
        let mut montants: Vec<(Categorie, i64)> = Vec::new();
        for categorie in Categorie::TOUTES {
            let total: i64 = abonnements
                .iter()
                .filter(|a| a.categorie == categorie)
                .map(|a| calc::equivalent_mensuel(a.prix_cents, a.periodicite))
                .sum();
            if total > 0 {
                montants.push((categorie, total));
            }
        }
        if montants.len() < 2 {
            return;
        }
        montants.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.libelle().cmp(b.0.libelle())));
        let somme: i64 = montants.iter().map(|(_, montant)| *montant).sum();
        let maxi = montants[0].1.max(1) as f32;

        carte(ui, |ui| {
            ui.label(
                RichText::new("Dépenses par catégorie, par mois")
                    .size(13.0)
                    .strong()
                    .color(theme::TEXTE),
            );
            ui.add_space(6.0);
            for (categorie, montant) in &montants {
                let couleur = theme::couleur_categorie(*categorie);
                let part = if somme > 0 {
                    (*montant as f64 * 100.0 / somme as f64).round() as i64
                } else {
                    0
                };
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(10.0), egui::Sense::hover());
                    ui.painter().circle_filled(rect.center(), 5.0, couleur);
                    ui.label(
                        RichText::new(categorie.libelle())
                            .size(13.0)
                            .color(theme::TEXTE),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(format!("{} · {} %", calc::euros(*montant), part))
                                .size(13.0)
                                .color(theme::TEXTE_DOUX),
                        );
                    });
                });
                let largeur = ui.available_width();
                let (rect, _) =
                    ui.allocate_exact_size(Vec2::new(largeur, 6.0), egui::Sense::hover());
                ui.painter()
                    .rect_filled(rect, CornerRadius::same(3), theme::CARTE2);
                let rempli = (largeur * (*montant as f32 / maxi)).clamp(6.0, largeur);
                let barre = egui::Rect::from_min_size(rect.min, Vec2::new(rempli, rect.height()));
                ui.painter()
                    .rect_filled(barre, CornerRadius::same(3), couleur);
                ui.add_space(7.0);
            }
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
            // Colonne : dans une rangée horizontale, le contenu d'un cadre suit la même
            // direction. Sans cela, les deux textes s'alignent sur une ligne et la tuile déborde.
            ui.vertical(|ui| {
                ui.set_width(interieur);
                ui.label(
                    RichText::new(etiquette)
                        .size(12.0)
                        .color(theme::TEXTE_DOUX),
                );
                ui.add_space(2.0);
                ui.label(
                    RichText::new(valeur)
                        .size(taille_valeur)
                        .strong()
                        .color(couleur),
                );
            });
        });
}

/// Pastille de filtre par catégorie. Renvoie vrai si elle est touchée.
fn puce(ui: &mut egui::Ui, texte: &str, couleur: Color32, choisi: bool) -> bool {
    let couleur_texte = if choisi {
        Color32::WHITE
    } else {
        theme::melange(theme::TEXTE_DOUX, couleur, 0.5)
    };
    let bouton = egui::Button::new(
        RichText::new(texte)
            .size(13.0)
            .strong()
            .color(couleur_texte),
    )
    .fill(if choisi { couleur } else { theme::CARTE })
    .stroke(Stroke::new(
        1.0_f32,
        if choisi { couleur } else { theme::BORDURE },
    ))
    .corner_radius(CornerRadius::same(255))
    .min_size(Vec2::new(0.0, 34.0));
    ui.add(bouton).clicked()
}

fn bouton_tri(ui: &mut egui::Ui, texte: &str, choisi: bool) -> bool {
    let bouton = egui::Button::new(
        RichText::new(texte)
            .size(13.0)
            .strong()
            .color(if choisi {
                Color32::WHITE
            } else {
                theme::TEXTE_DOUX
            }),
    )
    .fill(if choisi { theme::ACCENT } else { theme::CARTE })
    .stroke(Stroke::new(
        1.0_f32,
        if choisi { theme::ACCENT } else { theme::BORDURE },
    ))
    .corner_radius(CornerRadius::same(255))
    .min_size(Vec2::new(58.0, 34.0));
    ui.add(bouton).clicked()
}

fn bouton_large_secondaire(ui: &mut egui::Ui, texte: &str) -> bool {
    ui.add_sized(
        [ui.available_width(), 42.0],
        egui::Button::new(
            RichText::new(texte)
                .size(14.0)
                .strong()
                .color(theme::ACCENT),
        )
        .fill(theme::CARTE2)
        .stroke(Stroke::new(1.0_f32, theme::BORDURE))
        .corner_radius(CornerRadius::same(12)),
    )
    .clicked()
}

fn carte_abonnement(
    ui: &mut egui::Ui,
    abonnement: &Abonnement,
    aujourd_hui: NaiveDate,
) -> egui::Response {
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
                                .size(18.0)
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
                            .size(13.0)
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
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(38.0), egui::Sense::hover());
    ui.painter()
        .rect_filled(rect, CornerRadius::same(12), couleur.gamma_multiply(0.22));
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        abonnement.categorie.lettre(),
        egui::FontId::proportional(15.0),
        couleur,
    );
}

/// Minuscules sans accents : « tele » trouve « Téléphone ».
fn texte_normalise(texte: &str) -> String {
    let mut sortie = String::with_capacity(texte.len());
    for c in texte.chars() {
        for minuscule in c.to_lowercase() {
            match minuscule {
                'à' | 'â' | 'ä' => sortie.push('a'),
                'é' | 'è' | 'ê' | 'ë' => sortie.push('e'),
                'î' | 'ï' => sortie.push('i'),
                'ô' | 'ö' => sortie.push('o'),
                'ù' | 'û' | 'ü' => sortie.push('u'),
                'ç' => sortie.push('c'),
                'ÿ' => sortie.push('y'),
                'œ' => sortie.push_str("oe"),
                autre => sortie.push(autre),
            }
        }
    }
    sortie
}

fn etat_vide(ui: &mut egui::Ui) {
    ui.add_space(24.0);
    carte(ui, |ui| {
        ui.vertical_centered(|ui| {
            ui.add_space(12.0);
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(60.0), egui::Sense::hover());
            ui.painter()
                .circle_filled(rect.center(), 30.0, theme::ACCENT.gamma_multiply(0.18));
            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                "+",
                egui::FontId::proportional(28.0),
                theme::ACCENT,
            );
            ui.add_space(12.0);
            ui.label(
                RichText::new("Aucun abonnement pour le moment")
                    .size(18.0)
                    .strong()
                    .color(theme::TEXTE),
            );
            ui.add_space(4.0);
            ui.label(
                RichText::new(
                    "Ajoutez vos abonnements pour voir le total par mois, le total par an et les dates de renouvellement.",
                )
                .size(14.0)
                .color(theme::TEXTE_DOUX),
            );
            ui.add_space(12.0);
            ui.label(
                RichText::new("Utilisez le bouton « + Ajouter un abonnement » en bas de l'écran.")
                    .size(13.0)
                    .color(theme::TEXTE_DOUX),
            );
            ui.add_space(12.0);
        });
    });
}
