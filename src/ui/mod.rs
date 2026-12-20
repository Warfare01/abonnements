//! Fenêtre principale : navigation entre les quatre écrans.

pub mod theme;

mod accueil;
mod detail;
mod formulaire;
mod rappels;

use std::path::PathBuf;

use chrono::NaiveDate;
use eframe::egui::{self, Align, Align2, Layout, RichText, CornerRadius, Stroke};
use egui::{Color32, Margin, Response, Vec2};

use crate::calc;
use crate::model::{Abonnement, Categorie};
use crate::notify;
use crate::storage::{self, Donnees};

pub use formulaire::Formulaire;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Ecran {
    Accueil,
    Formulaire,
    Detail(u64),
    Rappels,
}

/// Ordre d'affichage de la liste d'accueil.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tri {
    Date,
    Prix,
    Nom,
}

impl Tri {
    pub const TOUS: [Tri; 3] = [Tri::Date, Tri::Prix, Tri::Nom];

    pub fn libelle(self) -> &'static str {
        match self {
            Tri::Date => "Date",
            Tri::Prix => "Prix",
            Tri::Nom => "Nom",
        }
    }
}

const LARGEUR_MAX: f32 = 680.0;

pub struct App {
    pub donnees: Donnees,
    pub ecran: Ecran,
    pub form: Formulaire,
    pub chemin: PathBuf,
    pub aujourd_hui: NaiveDate,
    pub erreur: Option<String>,
    pub message: Option<String>,
    message_jusqua: f64,
    pub confirmation: Option<u64>,
    pub notifs_bloquees: bool,
    pub notifs_disponibles: bool,
    /// Nombre de jours saisi dans le champ libre de l'écran Rappels.
    pub delai_texte: String,
    /// Texte cherché dans la liste d'accueil.
    pub recherche: String,
    pub tri: Tri,
    pub filtre: Option<Categorie>,
    /// Dernier abonnement supprimé : il peut être remis tout de suite.
    pub suppression_annulable: Option<Abonnement>,
    /// Hauteur des barres système (téléphone), en points.
    pub marge_haut: f32,
    pub marge_bas: f32,
    derniere_verif: f64,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, chemin: PathBuf) -> Self {
        theme::appliquer(&cc.egui_ctx);

        let (mut donnees, erreur) = match storage::charger(&chemin) {
            Ok(donnees) => (donnees, None),
            Err(probleme) => (Donnees::default(), Some(probleme)),
        };
        let aujourd_hui = calc::aujourd_hui();
        let dates_changees = calc::mettre_a_jour_dates(&mut donnees.abonnements, aujourd_hui);
        let delai_texte = donnees.reglages.jours_avant.to_string();

        let mut app = Self {
            donnees,
            ecran: Ecran::Accueil,
            form: Formulaire::vide(aujourd_hui),
            chemin,
            aujourd_hui,
            erreur,
            message: None,
            message_jusqua: 0.0,
            confirmation: None,
            notifs_bloquees: notify::bloquees(),
            notifs_disponibles: notify::disponibles(),
            delai_texte,
            recherche: String::new(),
            tri: Tri::Date,
            filtre: None,
            suppression_annulable: None,
            marge_haut: 0.0,
            marge_bas: 0.0,
            derniere_verif: 0.0,
        };

        if dates_changees {
            app.enregistrer();
        }
        notify::synchroniser(&app.donnees);
        app
    }

    /// Écrit les données et remet les rappels à jour.
    pub fn enregistrer(&mut self) {
        if let Err(probleme) = storage::sauver(&self.chemin, &self.donnees) {
            self.erreur = Some(probleme);
        }
        notify::synchroniser(&self.donnees);
        self.notifs_bloquees = notify::bloquees();
    }

    pub fn annoncer(&mut self, message: impl Into<String>, instant: f64) {
        self.message = Some(message.into());
        self.message_jusqua = instant + 2.5;
        self.suppression_annulable = None;
    }

    pub fn ouvrir_formulaire(&mut self, id: Option<u64>) {
        self.form = match id {
            Some(id) => match self.donnees.abonnements.iter().find(|a| a.id == id) {
                Some(a) => Formulaire::depuis(a),
                None => Formulaire::vide(self.aujourd_hui),
            },
            None => Formulaire::vide(self.aujourd_hui),
        };
        self.ecran = Ecran::Formulaire;
    }

    fn retour(&mut self) {
        self.ecran = match self.ecran {
            Ecran::Formulaire => match self.form.id {
                Some(id) => Ecran::Detail(id),
                None => Ecran::Accueil,
            },
            Ecran::Detail(_) | Ecran::Rappels => Ecran::Accueil,
            Ecran::Accueil => Ecran::Accueil,
        };
    }

    /// Chaque seconde : changement de date, notifications, fiche ouverte par un rappel.
    /// Entre deux vérifications, l'application ne se redessine pas : moins de travail et de batterie.
    fn tick(&mut self, ctx: &egui::Context) {
        let instant = ctx.input(|i| i.time);
        let manque = 1.0 - (instant - self.derniere_verif);
        if manque > 0.05 {
            ctx.request_repaint_after(std::time::Duration::from_secs_f64(manque));
            return;
        }
        self.derniere_verif = instant;

        let aujourd_hui = calc::aujourd_hui();
        if aujourd_hui != self.aujourd_hui {
            self.aujourd_hui = aujourd_hui;
            if calc::mettre_a_jour_dates(&mut self.donnees.abonnements, aujourd_hui) {
                self.enregistrer();
            }
            notify::synchroniser(&self.donnees);
        }

        // L'état des notifications ne sert que sur l'écran Rappels.
        if self.ecran == Ecran::Rappels && self.notifs_disponibles {
            self.notifs_bloquees = notify::bloquees();
        }

        // Barres système du téléphone : l'interface ne doit pas passer dessous.
        let (haut, bas) = notify::insets();
        let echelle = ctx.pixels_per_point().max(0.1);
        self.marge_haut = haut / echelle;
        self.marge_bas = bas / echelle;
        if let Some(id) = notify::id_depuis_notification() {
            if self.donnees.abonnements.iter().any(|a| a.id == id) {
                self.ecran = Ecran::Detail(id);
            }
        }

        ctx.request_repaint_after(std::time::Duration::from_secs(1));
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Texture des polices limitée en taille : moins de mémoire (voir theme.rs).
        theme::limiter_texture_polices(ctx);

        self.tick(ctx);

        let largeur_fenetre = ctx.screen_rect().width();
        let marge = if largeur_fenetre > 760.0 {
            24
        } else if largeur_fenetre < 380.0 {
            14
        } else {
            16
        };
        let haut = (12.0 + self.marge_haut) as i8;
        let pied = (14.0 + self.marge_bas) as i8;
        let bas = (8.0 + self.marge_bas) as i8;

        egui::TopBottomPanel::top("entete")
            .frame(
                egui::Frame::new()
                    .fill(theme::FOND)
                    .inner_margin(Margin {
                        left: marge,
                        right: marge,
                        top: haut,
                        bottom: 6,
                    }),
            )
            .show(ctx, |ui| self.entete(ui));

        if self.ecran == Ecran::Accueil {
            egui::TopBottomPanel::bottom("pied")
                .frame(
                    egui::Frame::new()
                        .fill(theme::FOND)
                        .inner_margin(Margin {
                            left: marge,
                            right: marge,
                            top: 8,
                            bottom: pied,
                        }),
                )
                .show(ctx, |ui| {
                    cadre(ui, |ui| {
                        if bouton_principal(ui, "+ Ajouter un abonnement") {
                            self.ouvrir_formulaire(None);
                        }
                    });
                });
        }

        let ecran = self.ecran;
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(theme::FOND)
                    .inner_margin(Margin {
                        left: marge,
                        right: marge,
                        top: 4,
                        bottom: bas,
                    }),
            )
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        cadre(ui, |ui| {
                            self.bandeau_erreur(ui);
                            match ecran {
                                Ecran::Accueil => self.ecran_accueil(ui),
                                Ecran::Formulaire => self.ecran_formulaire(ui),
                                Ecran::Detail(id) => self.ecran_detail(ui, id),
                                Ecran::Rappels => self.ecran_rappels(ui),
                            }
                        });
                    });
            });

        self.boite_confirmation(ctx);
        self.bandeau_message(ctx);
    }
}

impl App {
    fn entete(&mut self, ui: &mut egui::Ui) {
        let ecran = self.ecran;
        cadre(ui, |ui| {
            if ecran == Ecran::Accueil {
                ui.horizontal(|ui| {
                    let taille_titre = if ui.available_width() < 340.0 { 22.0 } else { 24.0 };
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new("Mes abonnements")
                                .size(taille_titre)
                                .strong()
                                .color(theme::TEXTE),
                        );
                        ui.label(
                            RichText::new(calc::date_longue(self.aujourd_hui))
                                .size(13.0)
                                .color(theme::TEXTE_DOUX),
                        );
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if bouton_petit(ui, "Rappels") {
                            self.ecran = Ecran::Rappels;
                        }
                    });
                });
            } else {
                if bouton_petit(ui, "Retour") {
                    self.retour();
                }
                ui.add_space(8.0);
                let titre = match ecran {
                    Ecran::Formulaire => {
                        if self.form.id.is_some() {
                            "Modifier l'abonnement"
                        } else {
                            "Nouvel abonnement"
                        }
                    }
                    Ecran::Detail(_) => "Détail de l'abonnement",
                    Ecran::Rappels => "Rappels",
                    Ecran::Accueil => "",
                };
                let taille_titre = if ui.available_width() < 340.0 { 22.0 } else { 24.0 };
                ui.label(
                    RichText::new(titre)
                        .size(taille_titre)
                        .strong()
                        .color(theme::TEXTE),
                );
            }
        });
    }

    fn bandeau_erreur(&mut self, ui: &mut egui::Ui) {
        let Some(probleme) = self.erreur.clone() else {
            return;
        };
        let mut fermer = false;
        egui::Frame::new()
            .fill(theme::ROUGE.gamma_multiply(0.16))
            .stroke(Stroke::new(1.0_f32, theme::ROUGE.gamma_multiply(0.6)))
            .corner_radius(CornerRadius::same(14))
            .inner_margin(Margin::symmetric(14, 12))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Une erreur est survenue")
                            .strong()
                            .color(theme::ROUGE),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.small_button("Fermer").clicked() {
                            fermer = true;
                        }
                    });
                });
                ui.label(RichText::new(probleme).color(theme::TEXTE));
            });
        if fermer {
            self.erreur = None;
        }
        ui.add_space(10.0);
    }

    fn bandeau_message(&mut self, ctx: &egui::Context) {
        let Some(message) = self.message.clone() else {
            return;
        };
        let instant = ctx.input(|i| i.time);
        if instant > self.message_jusqua {
            self.message = None;
            self.suppression_annulable = None;
            return;
        }
        let mut annuler = false;
        let propose_annulation = self.suppression_annulable.is_some();
        // Bandeau en bas : il ne cache ni le titre, ni le bouton « Rappels », ni le bouton du bas.
        egui::Area::new(egui::Id::new("bandeau_message"))
            .anchor(Align2::CENTER_BOTTOM, [0.0, -(86.0 + self.marge_bas)])
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                egui::Frame::new()
                    .fill(theme::VERT)
                    .corner_radius(CornerRadius::same(12))
                    .inner_margin(Margin::symmetric(16, 8))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(message)
                                    .strong()
                                    .color(theme::TEXTE_SUR_VERT),
                            );
                            if propose_annulation {
                                ui.add_space(6.0);
                                let bouton = egui::Button::new(
                                    RichText::new("Annuler")
                                        .size(13.0)
                                        .strong()
                                        .color(Color32::WHITE),
                                )
                                .fill(theme::VERT_FONCE)
                                .stroke(Stroke::new(1.0_f32, theme::VERT_FONCE))
                                .corner_radius(CornerRadius::same(9))
                                .min_size(Vec2::new(72.0, 32.0));
                                if ui.add(bouton).clicked() {
                                    annuler = true;
                                }
                            }
                        });
                    });
            });
        if annuler {
            if let Some(abonnement) = self.suppression_annulable.take() {
                if !self.donnees.abonnements.iter().any(|a| a.id == abonnement.id) {
                    self.donnees.abonnements.push(abonnement);
                }
                self.enregistrer();
                self.annoncer("Abonnement restauré.", instant);
            }
        }
        ctx.request_repaint_after(std::time::Duration::from_secs_f64(
            (self.message_jusqua - instant).max(0.05),
        ));
    }

    fn boite_confirmation(&mut self, ctx: &egui::Context) {
        let Some(id) = self.confirmation else {
            return;
        };
        let nom = self
            .donnees
            .abonnements
            .iter()
            .find(|a| a.id == id)
            .map(|a| a.nom.clone())
            .unwrap_or_default();
        let mut supprimer = false;
        let mut annuler = false;

        egui::Window::new("Supprimer l'abonnement ?")
            .id(egui::Id::new("confirmation_suppression"))
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.set_max_width(320.0);
                ui.label(
                    RichText::new(format!("« {nom} » sera supprimé de la liste."))
                        .size(15.0)
                        .color(theme::TEXTE),
                );
                ui.label(
                    RichText::new("Vous pourrez annuler pendant 6 secondes.")
                        .size(13.0)
                        .color(theme::TEXTE_DOUX),
                );
                ui.add_space(12.0);
                if bouton_danger(ui, "Supprimer") {
                    supprimer = true;
                }
                ui.add_space(6.0);
                if bouton_secondaire(ui, "Annuler") {
                    annuler = true;
                }
            });

        if supprimer {
            if let Some(pos) = self.donnees.abonnements.iter().position(|a| a.id == id) {
                self.suppression_annulable = Some(self.donnees.abonnements.remove(pos));
            }
            self.confirmation = None;
            self.ecran = Ecran::Accueil;
            self.enregistrer();
            let instant = ctx.input(|i| i.time);
            self.message = Some("Abonnement supprimé.".to_string());
            self.message_jusqua = instant + 6.0;
        } else if annuler {
            self.confirmation = None;
        }
    }
}

/// Colonne centrée, largeur maximale : lisible sur téléphone et sur grand écran.
pub fn cadre(ui: &mut egui::Ui, contenu: impl FnOnce(&mut egui::Ui)) {
    let disponible = ui.available_width();
    let largeur = disponible.min(LARGEUR_MAX);
    let retrait = ((disponible - largeur) * 0.5).max(0.0);
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.add_space(retrait);
        ui.vertical(|ui| {
            ui.set_width(largeur);
            ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
            contenu(ui);
        });
    });
}

pub fn bouton_principal(ui: &mut egui::Ui, texte: &str) -> bool {
    let largeur = ui.available_width();
    ui.add_sized(
        [largeur, 52.0],
        egui::Button::new(
            RichText::new(texte)
                .size(16.0)
                .strong()
                .color(Color32::WHITE),
        )
        .fill(theme::ACCENT)
        .corner_radius(CornerRadius::same(14)),
    )
    .clicked()
}

pub fn bouton_secondaire(ui: &mut egui::Ui, texte: &str) -> bool {
    let largeur = ui.available_width();
    ui.add_sized(
        [largeur, 50.0],
        egui::Button::new(RichText::new(texte).size(16.0).color(theme::TEXTE))
            .fill(theme::CARTE2)
            .stroke(Stroke::new(1.0_f32, theme::BORDURE))
            .corner_radius(CornerRadius::same(14)),
    )
    .clicked()
}

pub fn bouton_danger(ui: &mut egui::Ui, texte: &str) -> bool {
    let largeur = ui.available_width();
    ui.add_sized(
        [largeur, 50.0],
        egui::Button::new(
            RichText::new(texte)
                .size(16.0)
                .strong()
                .color(Color32::WHITE),
        )
        .fill(theme::ROUGE)
        .corner_radius(CornerRadius::same(14)),
    )
    .clicked()
}

pub fn bouton_petit(ui: &mut egui::Ui, texte: &str) -> bool {
    ui.add(
        egui::Button::new(RichText::new(texte).size(14.0).color(theme::TEXTE))
            .fill(theme::CARTE2)
            .stroke(Stroke::new(1.0_f32, theme::BORDURE))
            .corner_radius(CornerRadius::same(255))
            .min_size(Vec2::new(74.0, 38.0)),
    )
    .clicked()
}

/// Pastille colorée arrondie, utilisée pour les jours restants et le choix des rappels.
pub fn pastille(ui: &mut egui::Ui, texte: &str, couleur: Color32) -> Response {
    let police = egui::FontId::proportional(13.0);
    let galerie = ui
        .painter()
        .layout_no_wrap(texte.to_owned(), police, couleur);
    let taille = Vec2::new(galerie.size().x + 20.0, galerie.size().y + 8.0);
    let (rect, reponse) = ui.allocate_exact_size(taille, egui::Sense::hover());
    if ui.is_rect_visible(rect) {
        ui.painter()
            .rect_filled(rect, CornerRadius::same(255), couleur.gamma_multiply(0.18));
        let position = rect.center() - galerie.size() * 0.5;
        ui.painter().galley(position, galerie, couleur);
    }
    reponse
}

/// Carte sombre arrondie, base de tous les blocs de l'interface.
pub fn carte(ui: &mut egui::Ui, ajout: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::new()
        .fill(theme::CARTE)
        .stroke(Stroke::new(1.0_f32, theme::BORDURE))
        .corner_radius(CornerRadius::same(18))
        .inner_margin(Margin::symmetric(16, 14))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ajout(ui);
        });
}

pub fn titre_section(ui: &mut egui::Ui, texte: &str) {
    ui.label(
        RichText::new(texte)
            .size(16.0)
            .strong()
            .color(theme::TEXTE),
    );
}

pub fn etiquette(ui: &mut egui::Ui, texte: &str) {
    ui.label(
        RichText::new(texte)
            .size(13.0)
            .color(theme::TEXTE_DOUX),
    );
}
