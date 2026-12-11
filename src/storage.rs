//! Sauvegarde locale : un fichier JSON dans le dossier privé de l'application.

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::model::Abonnement;

pub const FICHIER: &str = "abonnements.json";

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Reglages {
    pub rappels_actifs: bool,
    /// 1, 3 ou 7 jours avant le renouvellement.
    pub jours_avant: u8,
}

impl Default for Reglages {
    fn default() -> Self {
        Self {
            rappels_actifs: false,
            jours_avant: 3,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Donnees {
    #[serde(default)]
    pub abonnements: Vec<Abonnement>,
    #[serde(default)]
    pub reglages: Reglages,
    #[serde(default)]
    pub prochain_id: u64,
}

impl Default for Donnees {
    fn default() -> Self {
        Self {
            abonnements: Vec::new(),
            reglages: Reglages::default(),
            prochain_id: 1,
        }
    }
}

impl Donnees {
    pub fn nouvel_id(&mut self) -> u64 {
        let id = self.prochain_id.max(1);
        self.prochain_id = id + 1;
        id
    }

    /// Après lecture, on remet les réglages dans une plage valide.
    pub fn corriger(&mut self) {
        if !matches!(self.reglages.jours_avant, 1 | 3 | 7) {
            self.reglages.jours_avant = 3;
        }
        if self.prochain_id == 0 {
            self.prochain_id = 1;
        }
        let maxi = self.abonnements.iter().map(|a| a.id).max().unwrap_or(0);
        if self.prochain_id <= maxi {
            self.prochain_id = maxi + 1;
        }
    }
}

/// Lit le fichier. Un fichier absent donne une liste vide.
pub fn charger(chemin: &Path) -> Result<Donnees, String> {
    let texte = match std::fs::read_to_string(chemin) {
        Ok(texte) => texte,
        Err(erreur) if erreur.kind() == std::io::ErrorKind::NotFound => {
            return Ok(Donnees::default())
        }
        Err(erreur) => {
            return Err(format!(
                "Impossible de lire les abonnements enregistrés : {erreur}"
            ))
        }
    };
    let mut donnees: Donnees = serde_json::from_str(&texte)
        .map_err(|_| "Le fichier des abonnements est illisible. Il a été conservé.".to_string())?;
    donnees.corriger();
    Ok(donnees)
}

/// Écrit le fichier de façon sûre : fichier temporaire puis remplacement.
pub fn sauver(chemin: &Path, donnees: &Donnees) -> Result<(), String> {
    if let Some(dossier) = chemin.parent() {
        if !dossier.as_os_str().is_empty() {
            std::fs::create_dir_all(dossier).map_err(|erreur| {
                format!("Impossible de créer le dossier de sauvegarde : {erreur}")
            })?;
        }
    }
    let texte = serde_json::to_string_pretty(donnees)
        .map_err(|erreur| format!("Impossible de préparer la sauvegarde : {erreur}"))?;
    let temporaire = chemin.with_extension("json.tmp");
    std::fs::write(&temporaire, texte)
        .map_err(|erreur| format!("Impossible d'écrire la sauvegarde : {erreur}"))?;
    std::fs::rename(&temporaire, chemin)
        .map_err(|erreur| format!("Impossible de terminer la sauvegarde : {erreur}"))?;
    Ok(())
}
