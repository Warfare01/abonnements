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

    /// Pas de barre système sur le PC.
    pub fn insets() -> (f32, f32) {
        (0.0, 0.0)
    }
}

#[cfg(target_os = "android")]
mod plateforme_android {
    use std::sync::OnceLock;

    use jni::objects::{GlobalRef, JObject, JString, JValue};
    use jni::{JNIEnv, JavaVM};

    use crate::calc;
    use crate::storage::Donnees;

    const CLASSE_POINT: &str = "com.abonnements.Reminders";
    static MACHINE_VIRTUELLE: OnceLock<JavaVM> = OnceLock::new();
    /// Référence permanente vers la classe Java des rappels.
    static CLASSE_RAPPELS: OnceLock<GlobalRef> = OnceLock::new();

    /// Appelé depuis le fil principal Java, pendant `Activity.onCreate` : à ce
    /// moment-là nos classes sont visibles. On garde une référence permanente
    /// vers `Reminders`, utilisable ensuite depuis le fil de l'interface.
    pub fn preparer(state: &android_activity::OnCreateState<'_>) {
        if CLASSE_RAPPELS.get().is_some() {
            return;
        }
        let Ok(machine) = (unsafe { JavaVM::from_raw(state.vm_as_ptr().cast()) }) else {
            return;
        };
        let activite = state.activity_as_ptr() as jni::sys::jobject;
        let Ok(mut env) = machine.get_env() else {
            return;
        };
        let resultat = (|| -> jni::errors::Result<()> {
            let activite = unsafe { JObject::from_raw(activite) };
            let classe_activite = env
                .call_method(&activite, "getClass", "()Ljava/lang/Class;", &[])?
                .l()?;
            let chargeur = env
                .call_method(
                    &classe_activite,
                    "getClassLoader",
                    "()Ljava/lang/ClassLoader;",
                    &[],
                )?
                .l()?;
            let nom = env.new_string(CLASSE_POINT)?;
            let classe = env
                .call_method(
                    &chargeur,
                    "loadClass",
                    "(Ljava/lang/String;)Ljava/lang/Class;",
                    &[JValue::Object(&nom)],
                )?
                .l()?;
            let reference = env.new_global_ref(classe)?;
            let _ = CLASSE_RAPPELS.set(reference);
            Ok(())
        })();
        if resultat.is_err() {
            let _ = env.exception_clear();
        }
        drop(env);
        let _ = MACHINE_VIRTUELLE.set(machine);
    }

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

    /// Exécute un appel Java. Une exception Java est toujours retirée : sans cela,
    /// l'appel suivant sur le même fil fait tomber l'application.
    fn avec_env<F, R>(action: F) -> Option<R>
    where
        F: FnOnce(&mut JNIEnv<'_>, &GlobalRef) -> jni::errors::Result<R>,
    {
        let machine = MACHINE_VIRTUELLE.get()?;
        let classe = CLASSE_RAPPELS.get()?;
        let mut env = machine.attach_current_thread_permanently().ok()?;
        let resultat = action(&mut env, classe);
        if env.exception_check().unwrap_or(false) {
            let _ = env.exception_clear();
            return None;
        }
        resultat.ok()
    }

    pub fn disponibles() -> bool {
        MACHINE_VIRTUELLE.get().is_some() && CLASSE_RAPPELS.get().is_some()
    }

    /// Vrai si Android refuse d'afficher les notifications de l'application.
    pub fn bloquees() -> bool {
        avec_env(|env, classe| {
            let autorisees = env
                .call_static_method(classe, "canNotify", "()Z", &[])?
                .z()?;
            Ok(!autorisees)
        })
        .unwrap_or(false)
    }

    pub fn demander_autorisation() {
        let _ = avec_env(|env, classe| {
            env.call_static_method(classe, "requestPermission", "()V", &[])?;
            Ok(())
        });
    }

    pub fn ouvrir_reglages() {
        let _ = avec_env(|env, classe| {
            env.call_static_method(classe, "openSettings", "()V", &[])?;
            Ok(())
        });
    }

    /// Hauteur des barres système Android, en pixels : (haut, bas).
    pub fn insets() -> (f32, f32) {
        avec_env(|env, classe| {
            let tableau = env
                .call_static_method(classe, "insets", "()[I", &[])?
                .l()?;
            if tableau.is_null() {
                return Ok((0, 0));
            }
            let tableau = jni::objects::JIntArray::from(tableau);
            let mut valeurs = [0i32; 2];
            env.get_int_array_region(&tableau, 0, &mut valeurs)?;
            Ok((valeurs[0], valeurs[1]))
        })
        .map(|(haut, bas)| (haut.max(0) as f32, bas.max(0) as f32))
        .unwrap_or((0.0, 0.0))
    }

    /// Identifiant de l'abonnement ouvert depuis une notification, une seule fois.
    pub fn id_depuis_notification() -> Option<u64> {
        avec_env(|env, classe| {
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
        let _ = avec_env(|env, classe| {
            env.call_static_method(classe, "cancelAll", "()V", &[])?;
            Ok(())
        });
    }

    fn planifier(id: u64, titre: &str, corps: &str, quand_ms: i64) -> bool {
        avec_env(|env, classe| {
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
