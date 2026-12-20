//! Écran d'ajout et de modification, avec vérification des champs.

use chrono::{Datelike, NaiveDate};
use eframe::egui::{self, CornerRadius, Margin, RichText, Stroke};
use egui::{Color32, Vec2};

use super::theme;
use super::{bouton_principal, bouton_secondaire, carte, etiquette, App, Ecran};
use crate::calc;
use crate::model::{Abonnement, Categorie, Periodicite};
use crate::storage;

pub struct Formulaire {
    pub id: Option<u64>,
    pub nom: String,
    pub prix: String,
    pub periodicite: Periodicite,
    pub date: String,
    pub categorie: Categorie,
    pub erreurs: Vec<String>,
}

impl Formulaire {
    pub fn vide(aujourd_hui: NaiveDate) -> Self {
        let defaut = calc::prochaine_date(aujourd_hui, Periodicite::Mensuel);
        Self {
            id: None,
            nom: String::new(),
            prix: String::new(),
            periodicite: Periodicite::Mensuel,
            date: calc::date_courte(defaut),
            categorie: Categorie::Streaming,
            erreurs: Vec::new(),
        }
    }

    pub fn depuis(abonnement: &Abonnement) -> Self {
        Self {
            id: Some(abonnement.id),
            nom: abonnement.nom.clone(),
            prix: format!(
                "{},{:02}",
                abonnement.prix_cents / 100,
                abonnement.prix_cents % 100
            ),
            periodicite: abonnement.periodicite,
            date: calc::date_courte(abonnement.prochaine),
            categorie: abonnement.categorie,
            erreurs: Vec::new(),
        }
    }

    /// Vérifie les champs et renvoie l'abonnement prêt à enregistrer.
    pub fn valider(&self) -> Result<Abonnement, Vec<String>> {
        let mut erreurs = Vec::new();

        let nom: String = self
            .nom
            .trim()
            .chars()
            .filter(|c| !c.is_control())
            .take(storage::NOM_MAX)
            .collect();
        let nom = nom.trim().to_string();
        if nom.is_empty() {
            erreurs.push("Le nom du service est obligatoire.".to_string());
        }

        let prix = analyser_prix(&self.prix);
        if self.prix.trim().is_empty() {
            erreurs.push("Le prix est obligatoire.".to_string());
        } else if prix.is_none() {
            erreurs.push(
                "Le prix doit être un nombre positif. Exemple : 12,99.".to_string(),
            );
        }

        let date = analyser_date(&self.date);
        if self.date.trim().is_empty() {
            erreurs.push("La date de renouvellement est obligatoire.".to_string());
        } else if date.is_none() {
            erreurs.push(
                "La date n'est pas valide. Utilisez le format JJ/MM/AAAA, par exemple 15/03/2027."
                    .to_string(),
            );
        }

        if !erreurs.is_empty() {
            return Err(erreurs);
        }

        let Ok(prix) = prix.ok_or(()) else {
            return Err(vec!["Le prix est obligatoire.".to_string()]);
        };
        let Ok(date) = date.ok_or(()) else {
            return Err(vec![
                "La date de renouvellement est obligatoire.".to_string()
            ]);
        };

        Ok(Abonnement {
            id: self.id.unwrap_or(0),
            nom,
            prix_cents: prix,
            periodicite: self.periodicite,
            prochaine: date,
            categorie: self.categorie,
        })
    }
}

fn analyser_prix(texte: &str) -> Option<i64> {
    let propre: String = texte
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '€' && *c != '+')
        .collect();
    if propre.is_empty() || propre.len() > 14 {
        return None;
    }
    let normalise = propre.replace(',', ".");
    let valeur: f64 = normalise.parse().ok()?;
    if !valeur.is_finite() || valeur <= 0.0 || valeur > 100_000.0 {
        return None;
    }
    let centimes = (valeur * 100.0).round() as i64;
    if centimes <= 0 {
        return None;
    }
    Some(centimes)
}

fn analyser_date(texte: &str) -> Option<NaiveDate> {
    let propre = texte.trim();
    for format in ["%d/%m/%Y", "%d-%m-%Y", "%d.%m.%Y"] {
        if let Ok(date) = NaiveDate::parse_from_str(propre, format) {
            if (1900..=2200).contains(&date.year()) {
                return Some(date);
            }
        }
    }
    None
}

impl App {
    pub(crate) fn ecran_formulaire(&mut self, ui: &mut egui::Ui) {
        let mut enregistrer = false;
        let mut annuler = false;

        {
            let form = &mut self.form;
            ui.add_space(2.0);

            carte(ui, |ui| {
                ui.spacing_mut().item_spacing = Vec2::new(8.0, 6.0);

                etiquette(ui, "Nom du service");
                ui.add_sized(
                    [ui.available_width(), 44.0],
                    egui::TextEdit::singleline(&mut form.nom)
                        .hint_text("Netflix, Spotify, salle de sport…")
                        .font(egui::FontId::proportional(16.0))
                        .char_limit(storage::NOM_MAX),
                );

                ui.add_space(2.0);
                etiquette(ui, "Prix");
                ui.horizontal(|ui| {
                    let largeur = (ui.available_width() - 26.0).max(80.0);
                    ui.add_sized(
                        [largeur, 44.0],
                        egui::TextEdit::singleline(&mut form.prix)
                            .hint_text("12,99")
                            .font(egui::FontId::proportional(16.0))
                            .char_limit(14),
                    );
                    ui.label(RichText::new("€").size(18.0).color(theme::TEXTE_DOUX));
                });

                ui.add_space(2.0);
                etiquette(ui, "Périodicité");
                let largeur = ui.available_width();
                let demie = ((largeur - 8.0) / 2.0).max(80.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    for periodicite in Periodicite::TOUTES {
                        let choisi = form.periodicite == periodicite;
                        let bouton = egui::Button::new(
                            RichText::new(periodicite.libelle())
                                .size(15.0)
                                .strong()
                                .color(if choisi { Color32::WHITE } else { theme::TEXTE }),
                        )
                        .fill(if choisi { theme::ACCENT } else { theme::CARTE2 })
                        .stroke(Stroke::new(
                            1.0_f32,
                            if choisi { theme::ACCENT } else { theme::BORDURE },
                        ))
                        .corner_radius(CornerRadius::same(12));
                        if ui.add_sized([demie, 42.0], bouton).clicked() {
                            form.periodicite = periodicite;
                        }
                    }
                });

                ui.add_space(2.0);
                etiquette(ui, "Prochain renouvellement");
                ui.add_sized(
                    [ui.available_width(), 44.0],
                    egui::TextEdit::singleline(&mut form.date)
                        .hint_text("JJ/MM/AAAA")
                        .font(egui::FontId::proportional(16.0))
                        .char_limit(10),
                );
                ui.label(
                    RichText::new("Format : JJ/MM/AAAA. Une date passée avance automatiquement.")
                        .size(12.0)
                        .color(theme::TEXTE_DOUX),
                );

                ui.add_space(2.0);
                etiquette(ui, "Catégorie");
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
                    for categorie in Categorie::TOUTES {
                        let choisi = form.categorie == categorie;
                        let couleur = theme::couleur_categorie(categorie);
                        let bouton = egui::Button::new(
                            RichText::new(categorie.libelle()).size(14.0).color(if choisi {
                                Color32::WHITE
                            } else {
                                theme::TEXTE
                            }),
                        )
                        .fill(if choisi { couleur } else { theme::CARTE2 })
                        .stroke(Stroke::new(
                            1.0_f32,
                            if choisi { couleur } else { theme::BORDURE },
                        ))
                        .corner_radius(CornerRadius::same(255))
                        .min_size(Vec2::new(96.0, 40.0));
                        if ui.add(bouton).clicked() {
                            form.categorie = categorie;
                        }
                    }
                });

                if !form.erreurs.is_empty() {
                    ui.add_space(6.0);
                    egui::Frame::new()
                        .fill(theme::ROUGE.gamma_multiply(0.16))
                        .stroke(Stroke::new(1.0_f32, theme::ROUGE.gamma_multiply(0.6)))
                        .corner_radius(CornerRadius::same(14))
                        .inner_margin(Margin::symmetric(14, 12))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(
                                RichText::new("Vérifiez les informations :")
                                    .strong()
                                    .color(theme::ROUGE),
                            );
                            for erreur in &form.erreurs {
                                ui.label(RichText::new(format!("• {erreur}")).color(theme::TEXTE));
                            }
                        });
                }
            });
        }

        ui.add_space(16.0);
        if bouton_principal(ui, "Enregistrer") {
            enregistrer = true;
        }
        ui.add_space(6.0);
        if bouton_secondaire(ui, "Annuler") {
            annuler = true;
        }
        ui.add_space(10.0);

        if enregistrer {
            self.enregistrer_saisie(ui);
        }
        if annuler {
            self.ecran = match self.form.id {
                Some(id) => Ecran::Detail(id),
                None => Ecran::Accueil,
            };
        }
    }

    fn enregistrer_saisie(&mut self, ui: &egui::Ui) {
        let resultat = self.form.valider();
        let mut abonnement = match resultat {
            Ok(abonnement) => abonnement,
            Err(erreurs) => {
                self.form.erreurs = erreurs;
                return;
            }
        };

        let existant = self.form.id;
        let id = match existant {
            Some(id) => id,
            None => self.donnees.nouvel_id(),
        };
        abonnement.id = id;
        calc::avancer_si_passe(&mut abonnement, self.aujourd_hui);

        match existant {
            Some(_) => {
                if let Some(place) = self.donnees.abonnements.iter_mut().find(|a| a.id == id) {
                    *place = abonnement;
                }
            }
            None => self.donnees.abonnements.push(abonnement),
        }

        self.form.erreurs.clear();
        self.ecran = Ecran::Detail(id);
        let instant = ui.ctx().input(|i| i.time);
        self.annoncer("Abonnement enregistré.", instant);
        self.enregistrer();
    }
}
