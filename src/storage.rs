//! Sauvegarde locale : un fichier JSON dans le dossier privé de l'application.
//!
//! La sauvegarde est atomique (fichier temporaire puis remplacement) et garde
//! une copie de secours (`abonnements.json.bak`). Un fichier illisible n'est
//! jamais écrasé : il est mis de côté, puis la copie de secours est utilisée.

use std::collections::HashSet;
use std::io::Write;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::model::Abonnement;

pub const FICHIER: &str = "abonnements.json";
/// Taille maximale lue : un fichier plus gros est refusé.
const TAILLE_MAX: u64 = 2 * 1024 * 1024;
/// Longueur maximale d'un nom d'abonnement.
pub const NOM_MAX: usize = 60;
/// Nombre maximal d'abonnements enregistrés.
pub const MAX_ABONNEMENTS: usize = 500;
/// Prix maximal d'un abonnement, en centimes (100 000,00 €).
pub const PRIX_MAX_CENTS: i64 = 10_000_000;
/// Limite des identifiants : au-delà, la valeur est remplacée.
const ID_MAX: u64 = u32::MAX as u64;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Reglages {
    pub rappels_actifs: bool,
    /// Nombre de jours avant le renouvellement (1 à 365).
    pub jours_avant: u16,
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

    /// Après lecture, on remet les données dans une plage valide :
    /// identifiants uniques, noms propres, prix bornés, liste limitée.
    pub fn corriger(&mut self) {
        self.reglages.jours_avant = self.reglages.jours_avant.clamp(1, 365);
        if self.abonnements.len() > MAX_ABONNEMENTS {
            self.abonnements.truncate(MAX_ABONNEMENTS);
        }

        let mut vus = HashSet::new();
        let mut maxi = 0u64;
        let mut a_renumeroter = Vec::new();
        for (i, a) in self.abonnements.iter_mut().enumerate() {
            a.nom = a
                .nom
                .chars()
                .filter(|c| !c.is_control())
                .take(NOM_MAX)
                .collect::<String>()
                .trim()
                .to_string();
            if a.nom.is_empty() {
                a.nom = "Abonnement".to_string();
            }
            a.prix_cents = a.prix_cents.clamp(0, PRIX_MAX_CENTS);
            // Marge sous ID_MAX : les identifiants réattribués restent tous dans la borne.
            if a.id == 0 || a.id > ID_MAX - MAX_ABONNEMENTS as u64 || !vus.insert(a.id) {
                a_renumeroter.push(i);
            } else {
                maxi = maxi.max(a.id);
            }
        }

        let mut prochain = self.prochain_id.clamp(1, ID_MAX).max(maxi + 1);
        for i in a_renumeroter {
            self.abonnements[i].id = prochain;
            prochain += 1;
        }
        self.prochain_id = prochain;
    }
}

enum Lecture {
    Ok(Donnees),
    Absent,
    Illisible,
    Erreur(String),
}

fn secours(chemin: &Path) -> PathBuf {
    chemin.with_extension("json.bak")
}

fn lire(chemin: &Path) -> Lecture {
    let meta = match std::fs::metadata(chemin) {
        Ok(meta) => meta,
        Err(erreur) if erreur.kind() == std::io::ErrorKind::NotFound => return Lecture::Absent,
        Err(erreur) => {
            return Lecture::Erreur(format!(
                "Impossible de lire les abonnements enregistrés : {erreur}"
            ))
        }
    };
    if !meta.is_file() || meta.len() > TAILLE_MAX {
        return Lecture::Illisible;
    }
    let texte = match std::fs::read_to_string(chemin) {
        Ok(texte) => texte,
        Err(_) => return Lecture::Illisible,
    };
    match serde_json::from_str::<Donnees>(&texte) {
        Ok(mut donnees) => {
            donnees.corriger();
            Lecture::Ok(donnees)
        }
        Err(_) => Lecture::Illisible,
    }
}

/// Lit le fichier. Un fichier absent donne une liste vide.
/// Si le fichier est illisible, la copie de secours est utilisée.
pub fn charger(chemin: &Path) -> Result<Donnees, String> {
    match lire(chemin) {
        Lecture::Ok(donnees) => Ok(donnees),
        Lecture::Absent => match lire(&secours(chemin)) {
            Lecture::Ok(donnees) => Ok(donnees),
            _ => Ok(Donnees::default()),
        },
        Lecture::Erreur(probleme) => Err(probleme),
        Lecture::Illisible => {
            let copie = secours(chemin);
            if let Lecture::Ok(donnees) = lire(&copie) {
                let _ = std::fs::copy(&copie, chemin);
                restreindre_fichier(chemin);
                return Ok(donnees);
            }
            // On garde le fichier illisible à part : la prochaine sauvegarde ne l'écrase pas.
            let garde = chemin.with_extension("json.corrompu");
            let _ = std::fs::remove_file(&garde);
            let _ = std::fs::rename(chemin, &garde);
            Err(format!(
                "Le fichier des abonnements est illisible. Il a été mis de côté dans {}.",
                garde
                    .file_name()
                    .map(|nom| nom.to_string_lossy().into_owned())
                    .unwrap_or_else(|| "abonnements.json.corrompu".to_string())
            ))
        }
    }
}

/// Écrit le fichier de façon sûre : fichier temporaire, copie de secours, puis remplacement.
pub fn sauver(chemin: &Path, donnees: &Donnees) -> Result<(), String> {
    if let Some(dossier) = chemin.parent() {
        if !dossier.as_os_str().is_empty() {
            std::fs::create_dir_all(dossier).map_err(|erreur| {
                format!("Impossible de créer le dossier de sauvegarde : {erreur}")
            })?;
            restreindre_dossier(dossier);
        }
    }
    let texte = serde_json::to_string_pretty(donnees)
        .map_err(|erreur| format!("Impossible de préparer la sauvegarde : {erreur}"))?;
    let temporaire = chemin.with_extension("json.tmp");
    ecrire_prive(&temporaire, texte.as_bytes())
        .map_err(|erreur| format!("Impossible d'écrire la sauvegarde : {erreur}"))?;
    if chemin.is_file() {
        let copie = secours(chemin);
        if std::fs::copy(chemin, &copie).is_ok() {
            restreindre_fichier(&copie);
        }
    }
    std::fs::rename(&temporaire, chemin)
        .map_err(|erreur| format!("Impossible de terminer la sauvegarde : {erreur}"))?;
    Ok(())
}

fn ecrire_prive(chemin: &Path, contenu: &[u8]) -> std::io::Result<()> {
    let mut fichier = std::fs::File::create(chemin)?;
    restreindre_fichier(chemin);
    fichier.write_all(contenu)?;
    fichier.sync_all()
}

/// Sur PC et Android, le fichier n'est lisible que par son propriétaire.
#[cfg(unix)]
fn restreindre_fichier(chemin: &Path) {
    use std::os::unix::fs::PermissionsExt;
    let _ = std::fs::set_permissions(chemin, std::fs::Permissions::from_mode(0o600));
}

#[cfg(not(unix))]
fn restreindre_fichier(_chemin: &Path) {}

#[cfg(unix)]
fn restreindre_dossier(dossier: &Path) {
    use std::os::unix::fs::PermissionsExt;
    let _ = std::fs::set_permissions(dossier, std::fs::Permissions::from_mode(0o700));
}

#[cfg(not(unix))]
fn restreindre_dossier(_dossier: &Path) {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Categorie, Periodicite};
    use chrono::NaiveDate;

    fn dossier_test(nom: &str) -> PathBuf {
        let dossier = std::env::temp_dir().join(format!(
            "abonnements_test_{}_{}",
            nom,
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dossier);
        std::fs::create_dir_all(&dossier).expect("dossier de test");
        dossier
    }

    fn exemple(id: u64, nom: &str, prix: i64) -> Abonnement {
        Abonnement {
            id,
            nom: nom.to_string(),
            prix_cents: prix,
            periodicite: Periodicite::Mensuel,
            prochaine: NaiveDate::from_ymd_opt(2027, 3, 15).unwrap(),
            categorie: Categorie::Streaming,
        }
    }

    #[test]
    fn sauver_puis_charger_avec_copie_de_secours() {
        let dossier = dossier_test("aller_retour");
        let chemin = dossier.join(FICHIER);
        let mut donnees = Donnees::default();
        donnees.abonnements.push(exemple(1, "Netflix", 1399));
        sauver(&chemin, &donnees).expect("premiere sauvegarde");
        assert!(!secours(&chemin).exists());

        donnees.abonnements.push(exemple(2, "Spotify", 1099));
        sauver(&chemin, &donnees).expect("seconde sauvegarde");
        assert!(secours(&chemin).exists());

        let relu = charger(&chemin).expect("lecture");
        assert_eq!(relu.abonnements.len(), 2);
        // Le prochain identifiant passe au-dessus des identifiants déjà utilisés.
        assert_eq!(relu.prochain_id, 3);

        let _ = std::fs::remove_dir_all(&dossier);
    }

    #[test]
    fn fichier_illisible_recupere_la_copie_de_secours() {
        let dossier = dossier_test("secours");
        let chemin = dossier.join(FICHIER);
        let mut donnees = Donnees::default();
        donnees.abonnements.push(exemple(1, "Netflix", 1399));
        sauver(&chemin, &donnees).expect("premiere sauvegarde");
        donnees.abonnements.push(exemple(2, "Spotify", 1099));
        sauver(&chemin, &donnees).expect("seconde sauvegarde");

        std::fs::write(&chemin, b"ceci n'est pas du JSON").expect("fichier abime");
        let relu = charger(&chemin).expect("lecture de secours");
        assert_eq!(relu.abonnements.len(), 1);
        assert_eq!(relu.abonnements[0].nom, "Netflix");

        let _ = std::fs::remove_dir_all(&dossier);
    }

    #[test]
    fn fichier_illisible_sans_secours_est_mis_de_cote() {
        let dossier = dossier_test("corrompu");
        let chemin = dossier.join(FICHIER);
        std::fs::write(&chemin, b"{ pas du json").expect("fichier abime");

        assert!(charger(&chemin).is_err());
        assert!(!chemin.exists());
        assert!(chemin.with_extension("json.corrompu").exists());

        // Une nouvelle sauvegarde repart proprement.
        sauver(&chemin, &Donnees::default()).expect("sauvegarde");
        assert!(charger(&chemin).is_ok());

        let _ = std::fs::remove_dir_all(&dossier);
    }

    #[test]
    fn corriger_borne_et_renumerote() {
        let mut donnees = Donnees::default();
        donnees.reglages.jours_avant = 999;
        donnees.prochain_id = 2;
        let nom_long = format!("  Nom\u{0007} {}\u{0007}  ", "x".repeat(100));
        donnees.abonnements = vec![
            exemple(0, &nom_long, -500),
            exemple(2, "", 999_999_999),
            exemple(2, "Doublon", 1000),
            exemple(u64::MAX, "Trop grand identifiant", 1000),
            exemple(7, &"B".repeat(200), 1000),
        ];
        donnees.corriger();

        assert_eq!(donnees.reglages.jours_avant, 365);
        assert_eq!(donnees.abonnements[0].prix_cents, 0);
        assert!(donnees.abonnements[0].nom.chars().count() <= NOM_MAX);
        assert!(donnees.abonnements[0].nom.starts_with("Nom x"));
        assert!(!donnees.abonnements[0].nom.contains('\u{0007}'));
        assert_eq!(donnees.abonnements[1].nom, "Abonnement");
        assert_eq!(donnees.abonnements[1].prix_cents, PRIX_MAX_CENTS);
        assert_eq!(donnees.abonnements[4].nom.chars().count(), NOM_MAX);

        let ids: HashSet<u64> = donnees.abonnements.iter().map(|a| a.id).collect();
        assert_eq!(ids.len(), donnees.abonnements.len());
        assert!(ids.iter().all(|id| (1..=ID_MAX).contains(id)));
        assert!(donnees.prochain_id > *ids.iter().max().unwrap());
    }
}
