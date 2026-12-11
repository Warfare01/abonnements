//! Les données d'un abonnement et les listes fermées (périodicité, catégorie).

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Periodicite {
    Mensuel,
    Annuel,
}

impl Periodicite {
    pub const TOUTES: [Periodicite; 2] = [Periodicite::Mensuel, Periodicite::Annuel];

    pub fn libelle(self) -> &'static str {
        match self {
            Periodicite::Mensuel => "Par mois",
            Periodicite::Annuel => "Par an",
        }
    }

    /// Forme courte utilisée dans les cartes : « / mois ».
    pub fn court(self) -> &'static str {
        match self {
            Periodicite::Mensuel => "/ mois",
            Periodicite::Annuel => "/ an",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Categorie {
    Streaming,
    Musique,
    Sport,
    Logiciel,
    Telephone,
    Autre,
}

impl Categorie {
    pub const TOUTES: [Categorie; 6] = [
        Categorie::Streaming,
        Categorie::Musique,
        Categorie::Sport,
        Categorie::Logiciel,
        Categorie::Telephone,
        Categorie::Autre,
    ];

    pub fn libelle(self) -> &'static str {
        match self {
            Categorie::Streaming => "Streaming",
            Categorie::Musique => "Musique",
            Categorie::Sport => "Sport",
            Categorie::Logiciel => "Logiciel",
            Categorie::Telephone => "Téléphone",
            Categorie::Autre => "Autre",
        }
    }

    /// Lettre affichée dans la pastille colorée de la carte.
    pub fn lettre(self) -> &'static str {
        match self {
            Categorie::Streaming => "S",
            Categorie::Musique => "M",
            Categorie::Sport => "Sp",
            Categorie::Logiciel => "L",
            Categorie::Telephone => "T",
            Categorie::Autre => "A",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Abonnement {
    pub id: u64,
    pub nom: String,
    /// Prix en centimes, pour éviter les erreurs d'arrondi.
    pub prix_cents: i64,
    pub periodicite: Periodicite,
    /// Date du prochain renouvellement.
    pub prochaine: NaiveDate,
    pub categorie: Categorie,
}

impl Abonnement {
    pub fn nouveau(nom: String, prix_cents: i64, periodicite: Periodicite, prochaine: NaiveDate, categorie: Categorie) -> Self {
        Self {
            id: 0,
            nom,
            prix_cents,
            periodicite,
            prochaine,
            categorie,
        }
    }
}
