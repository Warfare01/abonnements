//! Rappels par notification.
//!
//! Sur Android, les alarmes sont posées dans le système (classe Java `Reminders`)
//! pour fonctionner même quand l'application est fermée. Sur PC, il n'y a pas de
//! notification système : les réglages restent visibles et sauvegardés.

#[cfg(target_os = "android")]
pub use plateforme_android::*;

#[cfg(not(target_os = "android"))]
pub use plateforme_pc::*;

#[cfg(not(target_os = "android"))]
mod plateforme_pc {
    use crate::storage::Donnees;

    pub fn disponibles() -> bool {
        false
    }

    pub fn bloquees() -> bool {
        false
    }

    pub fn synchroniser(_donnees: &Donnees) {}

    pub fn demander_autorisation() {}

    pub fn ouvrir_reglages() {}

    pub fn id_depuis_notification() -> Option<u64> {
        None
    }
}

#[cfg(target_os = "android")]
mod plateforme_android {
    use std::sync::OnceLock;

    use jni::objects::{JString, JValue};
    use jni::{JNIEnv, JavaVM};

    use crate::calc;
    use crate::storage::Donnees;

    const CLASSE: &str = "com/abonnements/Reminders";
    static MACHINE_VIRTUELLE: OnceLock<JavaVM> = OnceLock::new();

    /// Récupère la machine virtuelle Java au démarrage de l'application.
    pub fn initialiser(app: &android_activity::AndroidApp) {
        let pointeur = app.vm_as_ptr();
        if pointeur.is_null() {
            return;
        }
        if let Ok(machine) = unsafe { JavaVM::from_raw(pointeur.cast()) } {
            let _ = MACHINE_VIRTUELLE.set(machine);
        }
    }

    fn avec_env<F, R>(action: F) -> Option<R>
    where
        F: FnOnce(&mut JNIEnv<'_>) -> jni::errors::Result<R>,
    {
        let machine = MACHINE_VIRTUELLE.get()?;
        let mut env = machine.attach_current_thread().ok()?;
        action(&mut env).ok()
    }

    pub fn disponibles() -> bool {
        MACHINE_VIRTUELLE.get().is_some()
    }

    /// Vrai si Android refuse d'afficher les notifications de l'application.
    pub fn bloquees() -> bool {
        avec_env(|env| {
            let classe = env.find_class(CLASSE)?;
            let autorisees = env
                .call_static_method(classe, "canNotify", "()Z", &[])?
                .z()?;
            Ok(!autorisees)
        })
        .unwrap_or(false)
    }

    pub fn demander_autorisation() {
        let _ = avec_env(|env| {
            let classe = env.find_class(CLASSE)?;
            env.call_static_method(classe, "requestPermission", "()V", &[])?;
            Ok(())
        });
    }

    pub fn ouvrir_reglages() {
        let _ = avec_env(|env| {
            let classe = env.find_class(CLASSE)?;
            env.call_static_method(classe, "openSettings", "()V", &[])?;
            Ok(())
        });
    }

    /// Identifiant de l'abonnement ouvert depuis une notification, une seule fois.
    pub fn id_depuis_notification() -> Option<u64> {
        avec_env(|env| {
            let classe = env.find_class(CLASSE)?;
            let objet = env
                .call_static_method(classe, "takePendingId", "()Ljava/lang/String;", &[])?
                .l()?;
            if objet.is_null() {
                return Ok(None);
            }
            let texte: String = env.get_string(&JString::from(objet))?.into();
            Ok(texte.trim().parse::<u64>().ok())
        })
        .flatten()
    }

    fn annuler_tout() {
        let _ = avec_env(|env| {
            let classe = env.find_class(CLASSE)?;
            env.call_static_method(classe, "cancelAll", "()V", &[])?;
            Ok(())
        });
    }

    fn planifier(id: u64, titre: &str, corps: &str, quand_ms: i64) -> bool {
        avec_env(|env| {
            let classe = env.find_class(CLASSE)?;
            let titre_java = env.new_string(titre)?;
            let corps_java = env.new_string(corps)?;
            env.call_static_method(
                classe,
                "schedule",
                "(JLjava/lang/String;Ljava/lang/String;J)V",
                &[
                    JValue::Long(id as i64),
                    JValue::Object(&titre_java),
                    JValue::Object(&corps_java),
                    JValue::Long(quand_ms),
                ],
            )?;
            Ok(())
        })
        .is_some()
    }

    /// Pose une alarme par abonnement, ou retire tout si les rappels sont coupés.
    pub fn synchroniser(donnees: &Donnees) {
        annuler_tout();
        if !donnees.reglages.rappels_actifs {
            return;
        }
        let aujourd_hui = calc::aujourd_hui();
        let maintenant = chrono::Local::now().timestamp_millis();
        let jours = donnees.reglages.jours_avant;

        for abonnement in &donnees.abonnements {
            let Some(jour) = calc::date_rappel_effective(abonnement, jours, aujourd_hui) else {
                continue;
            };
            let quand = if jour == aujourd_hui {
                maintenant + 60_000
            } else {
                match millis_a_9h(jour) {
                    Some(moment) => moment,
                    None => continue,
                }
            };
            if quand <= maintenant {
                continue;
            }

            let titre = format!(
                "{} se renouvelle {} : {}",
                abonnement.nom,
                calc::texte_echeance(abonnement.prochaine, aujourd_hui),
                calc::euros(abonnement.prix_cents)
            );
            let corps = format!(
                "Renouvellement le {} · {}",
                calc::date_longue(abonnement.prochaine),
                abonnement.periodicite.libelle()
            );
            let _ = planifier(abonnement.id, &titre, &corps, quand);
        }
    }

    fn millis_a_9h(jour: chrono::NaiveDate) -> Option<i64> {
        use chrono::TimeZone;
        let naif = jour.and_hms_opt(9, 0, 0)?;
        chrono::Local
            .from_local_datetime(&naif)
            .earliest()
            .map(|moment| moment.timestamp_millis())
    }
}
