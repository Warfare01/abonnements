//! Tous les calculs : totaux, dates de renouvellement, jours restants, formats.

use chrono::{Datelike, Months, NaiveDate};

use crate::model::{Abonnement, Periodicite};

pub const MOIS_FR: [&str; 12] = [
    "janvier",
    "février",
    "mars",
    "avril",
    "mai",
    "juin",
    "juillet",
    "août",
    "septembre",
    "octobre",
    "novembre",
    "décembre",
];

/// Date du jour, selon l'horloge du téléphone ou du PC.
pub fn aujourd_hui() -> NaiveDate {
    chrono::Local::now().date_naive()
}

/// « 12,99 € »
pub fn euros(cents: i64) -> String {
    let negatif = cents < 0;
    let valeur = cents.unsigned_abs();
    let entier = valeur / 100;
    let decimales = valeur % 100;
    let mut texte = String::new();
    if negatif {
        texte.push('-');
    }
    texte.push_str(&groupe_milliers(entier));
    texte.push(',');
    texte.push_str(&format!("{decimales:02}"));
    texte.push_str(" €");
    texte
}

fn groupe_milliers(mut nombre: u64) -> String {
    if nombre < 1000 {
        return nombre.to_string();
    }
    let mut morceaux = Vec::new();
    while nombre > 0 {
        morceaux.push(format!("{:03}", nombre % 1000));
        nombre /= 1000;
    }
    morceaux.reverse();
    let mut texte = morceaux[0].trim_start_matches('0').to_string();
    if texte.is_empty() {
        texte.push('0');
    }
    for morceau in morceaux.iter().skip(1) {
        texte.push(' ');
        texte.push_str(morceau);
    }
    texte
}

/// Part d'un abonnement dans un total mensuel : un abonnement annuel compte pour un douzième.
pub fn equivalent_mensuel(prix_cents: i64, periodicite: Periodicite) -> i64 {
    match periodicite {
        Periodicite::Mensuel => prix_cents,
        Periodicite::Annuel => (prix_cents as f64 / 12.0).round() as i64,
    }
}

/// Part d'un abonnement dans un total annuel.
pub fn equivalent_annuel(prix_cents: i64, periodicite: Periodicite) -> i64 {
    match periodicite {
        Periodicite::Mensuel => prix_cents.saturating_mul(12),
        Periodicite::Annuel => prix_cents,
    }
}

/// Total par mois : un abonnement annuel compte pour un douzième.
pub fn total_mensuel(abonnements: &[Abonnement]) -> i64 {
    abonnements
        .iter()
        .map(|a| equivalent_mensuel(a.prix_cents, a.periodicite))
        .sum()
}

/// Total par an : douze fois un abonnement mensuel, une fois un abonnement annuel.
pub fn total_annuel(abonnements: &[Abonnement]) -> i64 {
    abonnements
        .iter()
        .map(|a| equivalent_annuel(a.prix_cents, a.periodicite))
        .sum()
}

/// Nombre de jours avant le renouvellement (négatif si la date est passée).
pub fn jours_restants(prochaine: NaiveDate, aujourd_hui: NaiveDate) -> i64 {
    (prochaine - aujourd_hui).num_days()
}

/// « Aujourd'hui », « Demain », « Dans 5 jours »…
pub fn texte_jours(jours: i64) -> String {
    match jours {
        j if j <= 0 => "Aujourd'hui".to_string(),
        1 => "Demain".to_string(),
        j => format!("Dans {j} jours"),
    }
}

/// « 12 mars 2027 »
pub fn date_longue(date: NaiveDate) -> String {
    format!(
        "{} {} {}",
        date.day(),
        MOIS_FR[(date.month0()) as usize],
        date.year()
    )
}

/// « 12/03/2027 »
pub fn date_courte(date: NaiveDate) -> String {
    format!("{:02}/{:02}/{}", date.day(), date.month(), date.year())
}

/// Date du renouvellement suivant, selon la périodicité.
pub fn prochaine_date(date: NaiveDate, periodicite: Periodicite) -> NaiveDate {
    let mois = match periodicite {
        Periodicite::Mensuel => 1,
        Periodicite::Annuel => 12,
    };
    date.checked_add_months(Months::new(mois)).unwrap_or(date)
}

/// Avance la date tant qu'elle est passée. Renvoie vrai si la date a changé.
pub fn avancer_si_passe(abonnement: &mut Abonnement, aujourd_hui: NaiveDate) -> bool {
    let mut change = false;
    let mut securite = 0;
    while abonnement.prochaine < aujourd_hui && securite < 2400 {
        let suivante = prochaine_date(abonnement.prochaine, abonnement.periodicite);
        if suivante <= abonnement.prochaine {
            break;
        }
        abonnement.prochaine = suivante;
        change = true;
        securite += 1;
    }
    change
}

/// Met à jour toute la liste. Renvoie vrai si au moins une date a changé.
pub fn mettre_a_jour_dates(abonnements: &mut [Abonnement], aujourd_hui: NaiveDate) -> bool {
    let mut change = false;
    for a in abonnements.iter_mut() {
        if avancer_si_passe(a, aujourd_hui) {
            change = true;
        }
    }
    change
}

/// Date à laquelle envoyer le rappel pour un abonnement.
pub fn date_rappel(abonnement: &Abonnement, jours_avant: u16) -> NaiveDate {
    abonnement
        .prochaine
        .checked_sub_days(chrono::Days::new(jours_avant as u64))
        .unwrap_or(abonnement.prochaine)
}

/// Date réelle du rappel : jamais dans le passé.
/// `None` si le renouvellement est déjà passé (il sera avancé au prochain démarrage).
pub fn date_rappel_effective(
    abonnement: &Abonnement,
    jours_avant: u16,
    aujourd_hui: NaiveDate,
) -> Option<NaiveDate> {
    if abonnement.prochaine < aujourd_hui {
        return None;
    }
    Some(date_rappel(abonnement, jours_avant).max(aujourd_hui))
}

/// « aujourd'hui », « demain », « dans 3 jours ».
pub fn texte_echeance(prochaine: NaiveDate, aujourd_hui: NaiveDate) -> String {
    match jours_restants(prochaine, aujourd_hui) {
        j if j <= 0 => "aujourd'hui".to_string(),
        1 => "demain".to_string(),
        j => format!("dans {j} jours"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Categorie;

    fn abonnement(prix: i64, periodicite: Periodicite, date: &str) -> Abonnement {
        Abonnement::nouveau(
            "Test".into(),
            prix,
            periodicite,
            NaiveDate::parse_from_str(date, "%Y-%m-%d").expect("date valide"),
            Categorie::Autre,
        )
    }

    #[test]
    fn total_mois_avec_annuel() {
        let liste = vec![
            abonnement(1339, Periodicite::Mensuel, "2026-12-20"),
            abonnement(12000, Periodicite::Annuel, "2027-01-05"),
        ];
        assert_eq!(total_mensuel(&liste), 1339 + 1000);
        assert_eq!(total_annuel(&liste), 1339 * 12 + 12000);
    }

    #[test]
    fn arrondi_annuel_au_centime() {
        let liste = vec![abonnement(1000, Periodicite::Annuel, "2027-01-05")];
        assert_eq!(total_mensuel(&liste), 83);
        assert_eq!(total_annuel(&liste), 1000);
    }

    #[test]
    fn euros_francais() {
        assert_eq!(euros(1299), "12,99 €");
        assert_eq!(euros(120000), "1 200,00 €");
        assert_eq!(euros(5), "0,05 €");
    }

    #[test]
    fn date_avance_apres_echeance() {
        let mut a = abonnement(1000, Periodicite::Mensuel, "2026-01-31");
        avancer_si_passe(&mut a, NaiveDate::from_ymd_opt(2026, 3, 5).unwrap());
        assert_eq!(a.prochaine, NaiveDate::from_ymd_opt(2026, 3, 28).unwrap());
    }

    #[test]
    fn date_annuelle_avance() {
        let mut a = abonnement(1000, Periodicite::Annuel, "2024-06-15");
        avancer_si_passe(&mut a, NaiveDate::from_ymd_opt(2026, 12, 11).unwrap());
        assert_eq!(a.prochaine, NaiveDate::from_ymd_opt(2027, 6, 15).unwrap());
    }
}
